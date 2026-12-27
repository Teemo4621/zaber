mod antigravity;
mod hooks;

use std::collections::HashMap;
use std::collections::hash_map::RandomState;
use std::fs;
use std::hash::{BuildHasher, Hasher};
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use tauri::{AppHandle, Emitter, Manager};

pub const PORT: u16 = 47811;
const MAX_BODY: usize = 1 << 20;
const MAX_WAIT: u64 = 580;
const CHOICE_WAIT: u64 = 300;
const HOLD: Duration = Duration::from_secs(60);
const MAX_REPLIES: u32 = 8;
const DETAIL: usize = 12_000;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Field {
    pub name: String,
    pub title: String,
    pub kind: String,
    pub options: Vec<String>,
    pub required: bool,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Choice {
    pub label: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Question {
    pub question: String,
    #[serde(default)]
    pub header: String,
    #[serde(default)]
    pub multi_select: bool,
    #[serde(default)]
    pub options: Vec<Choice>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    pub id: u64,
    pub kind: &'static str,
    pub project: String,
    pub session: String,
    pub tool: Option<String>,
    pub summary: String,
    pub detail: String,
    pub diff: bool,
    pub message: Option<String>,
    pub fields: Vec<Field>,
    pub questions: Vec<Question>,
    pub can_always: bool,
    pub rules: Vec<String>,
    pub seconds: u64,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub agent: &'static str,
    pub project: String,
    pub session: String,
    pub text: String,
}

fn note(body: &Value, text: &str) -> Note {
    Note { agent: "claude", project: project(body), session: body["session_id"].as_str().unwrap_or_default().to_string(), text: text.chars().take(200).collect() }
}

fn antigravity_note(body: &Value, text: &str) -> Note {
    Note { agent: "antigravity", session: antigravity::session(body).to_string(), ..note(body, text) }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Limit {
    pub used: f64,
    pub resets_at: u64,
}

#[derive(Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Usage {
    pub session: Option<Limit>,
    pub week: Option<Limit>,
}

fn usage(body: &Value) -> Usage {
    let limit = |w: &Value| Some(Limit { used: w["used_percentage"].as_f64()?, resets_at: w["resets_at"].as_u64()? });
    Usage { session: limit(&body["rate_limits"]["five_hour"]), week: limit(&body["rate_limits"]["seven_day"]) }
}

fn usage_line(u: &Usage) -> String {
    [("5h", &u.session), ("7d", &u.week)]
        .iter()
        .filter_map(|(k, l)| l.as_ref().map(|l| format!("{k} {:.0}%", l.used)))
        .collect::<Vec<_>>()
        .join(" · ")
}

static USAGE: Mutex<Option<Usage>> = Mutex::new(None);

#[tauri::command]
pub fn claude_usage() -> Option<Usage> {
    USAGE.lock().unwrap().clone()
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Answer {
    Allow { always: bool },
    Deny {
        #[serde(default)]
        message: String,
    },
    Choose { answers: Map<String, Value> },
    Approve { edits: bool },
    Revise { message: String },
    Say { text: String },
    Accept { content: Map<String, Value> },
    Decline,
    Pass,
}

struct Pending {
    kind: &'static str,
    session: String,
    tool: String,
    input: Value,
    until: Instant,
    last: Instant,
    suggestions: Vec<Value>,
    fields: Vec<String>,
    tx: Sender<Value>,
}

static PENDING: Mutex<Option<HashMap<u64, Pending>>> = Mutex::new(None);
static NEXT_ID: AtomicU64 = AtomicU64::new(1);
static WAIT_SECS: AtomicU64 = AtomicU64::new(60);
static REPLY_SECS: AtomicU64 = AtomicU64::new(30);
static REPLIES: Mutex<Option<HashMap<String, u32>>> = Mutex::new(None);

#[tauri::command]
pub fn claude_answer(id: u64, answer: Answer) -> Result<(), String> {
    let mut pending = PENDING.lock().unwrap();
    let pending = pending.as_mut().ok_or("request is no longer waiting")?;
    let reply = decision(pending.get(&id).ok_or("request is no longer waiting")?, answer)?;
    let p = pending.remove(&id).ok_or("request is no longer waiting")?;
    if p.kind == "reply" && !reply.is_null() {
        *REPLIES.lock().unwrap().get_or_insert_with(HashMap::new).entry(p.session.clone()).or_default() += 1;
    }
    p.tx.send(reply).map_err(|_| "Claude Code stopped waiting".to_string())
}

#[tauri::command]
pub fn claude_hold(id: u64) {
    if let Some(p) = PENDING.lock().unwrap().as_mut().and_then(|m| m.get_mut(&id)) {
        p.until = p.until.max(Instant::now() + HOLD).min(p.last);
    }
}

#[tauri::command]
pub fn claude_set_wait(secs: u64, reply: u64) {
    WAIT_SECS.store(if secs == 0 { MAX_WAIT } else { secs.clamp(10, MAX_WAIT) }, Ordering::Relaxed);
    REPLY_SECS.store(reply.min(MAX_WAIT), Ordering::Relaxed);
}

fn read_settings(path: &Path) -> Result<Value, String> {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => "{}".into(),
        Err(e) => return Err(e.to_string()),
    };
    serde_json::from_str(&text).map_err(|e| format!("can't read {}: {e}", path.display()))
}

#[tauri::command]
pub fn claude_hook(app: AppHandle, on: bool) -> Result<bool, String> {
    let path = settings_path(&app)?;
    let current = read_settings(&path)?;
    let token = token(&app)?;
    let next = if on { hooks::install(current, PORT, &token)? } else { hooks::remove(current, &hooks::url_prefix(PORT)) };
    write_settings(&path, &next)?;
    Ok(hooks::installed(&next, PORT, &token))
}

fn write_settings(path: &Path, next: &Value) -> Result<(), String> {
    let real = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let path = real.as_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    if path.exists() {
        fs::copy(path, path.with_extension("json.zaber-backup")).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("json.zaber-tmp");
    fs::write(&tmp, serde_json::to_string_pretty(next).map_err(|e| e.to_string())? + "\n").map_err(|e| e.to_string())?;
    if let Ok(meta) = fs::metadata(path) {
        fs::set_permissions(&tmp, meta.permissions()).map_err(|e| e.to_string())?;
    }
    fs::rename(&tmp, path).map_err(|e| e.to_string())
}

fn antigravity_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().home_dir().map_err(|e| e.to_string())?.join(".gemini").join("config").join("hooks.json"))
}

#[tauri::command]
pub fn antigravity_hook(app: AppHandle, on: bool) -> Result<bool, String> {
    let path = antigravity_path(&app)?;
    let current = read_settings(&path)?;
    let next = if on { antigravity::install(current, PORT, &token(&app)?)? } else { antigravity::remove(current) };
    write_settings(&path, &next)?;
    Ok(antigravity::installed(&next))
}

#[tauri::command]
pub fn antigravity_hook_status(app: AppHandle) -> bool {
    antigravity_path(&app).and_then(|p| read_settings(&p)).is_ok_and(|v| antigravity::installed(&v))
}

fn upgrade_hooks(app: &AppHandle) {
    let Ok(token) = token(app) else { return };
    let stale = settings_path(app).and_then(|p| read_settings(&p)).is_ok_and(|s| hooks::outdated(&s, PORT, &token));
    if stale {
        let _ = claude_hook(app.clone(), true);
    }
    let stale = antigravity_path(app).and_then(|p| read_settings(&p)).is_ok_and(|s| antigravity::outdated(&s, PORT, &token));
    if stale {
        let _ = antigravity_hook(app.clone(), true);
    }
}

#[tauri::command]
pub fn claude_hook_status(app: AppHandle) -> bool {
    let Ok(token) = token(&app) else { return false };
    settings_path(&app).and_then(|p| read_settings(&p)).is_ok_and(|v| hooks::installed(&v, PORT, &token))
}

fn settings_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().home_dir().map_err(|e| e.to_string())?.join(".claude").join("settings.json"))
}

fn token(app: &AppHandle) -> Result<String, String> {
    let path = app.path().app_data_dir().map_err(|e| e.to_string())?.join("claude-token");
    if let Ok(t) = fs::read_to_string(&path)
        && t.trim().len() >= 32
    {
        return Ok(t.trim().to_string());
    }
    let r = || RandomState::new().build_hasher().finish();
    let t = format!("{:016x}{:016x}", r(), r());
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    fs::write(&path, &t).map_err(|e| e.to_string())?;
    Ok(t)
}

fn clip(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

fn allow(mut decision: Value) -> Value {
    decision["behavior"] = json!("allow");
    json!({ "hookSpecificOutput": { "hookEventName": "PermissionRequest", "decision": decision } })
}

fn deny(message: String) -> Value {
    json!({ "hookSpecificOutput": { "hookEventName": "PermissionRequest", "decision": { "behavior": "deny", "message": message } } })
}

fn questions(input: &Value) -> Vec<Question> {
    serde_json::from_value(input["questions"].clone()).unwrap_or_default()
}

fn check_answers(asked: &[Question], answers: &Map<String, Value>) -> Result<(), String> {
    let text = |v: &Value| v.as_str().is_some_and(|s| !s.trim().is_empty() && s.len() <= 8000);
    let ok = |q: &Question| match answers.get(&q.question) {
        Some(Value::Array(list)) => q.multi_select && !list.is_empty() && list.len() <= 20 && list.iter().all(text),
        Some(v) => text(v),
        None => false,
    };
    if asked.is_empty() || answers.len() != asked.len() || !asked.iter().all(ok) {
        return Err("the answers don't match the questions".into());
    }
    Ok(())
}

fn detail(tool: &str, input: &Value) -> (String, bool) {
    let text = |k: &str| input[k].as_str().unwrap_or_default();
    let mark = |sign: char, s: &str| s.lines().map(|l| format!("{sign}{l}\n")).collect::<String>();
    let edit = |e: &Value| mark('-', e["old_string"].as_str().unwrap_or_default()) + &mark('+', e["new_string"].as_str().unwrap_or_default());
    let (body, diff) = match tool {
        "Edit" => (format!("{}\n{}", text("file_path"), edit(input)), true),
        "MultiEdit" => (format!("{}\n{}", text("file_path"), input["edits"].as_array().map(|l| l.iter().map(edit).collect::<String>()).unwrap_or_default()), true),
        "Write" => (format!("{}\n{}", text("file_path"), mark('+', text("content"))), true),
        "Bash" | "PowerShell" if !text("command").is_empty() => {
            let about = Some(text("description")).filter(|d| !d.is_empty()).map(str::to_string);
            let flags = ["dangerouslyDisableSandbox", "run_in_background"].iter().filter(|k| input[**k] == true).map(|k| k.to_string());
            let notes: String = about.into_iter().chain(flags).map(|n| format!("\n# {n}")).collect();
            (if notes.is_empty() { text("command").to_string() } else { format!("{}\n{notes}", text("command")) }, false)
        }
        _ => match input.as_object() {
            Some(o) if o.len() == 1 && o.values().all(Value::is_string) => (o.values().filter_map(Value::as_str).collect(), false),
            Some(o) if !o.is_empty() => (serde_json::to_string_pretty(input).unwrap_or_default(), false),
            _ => (tool.to_string(), false),
        },
    };
    let body = body.trim_end();
    let hidden = body.chars().count().saturating_sub(DETAIL);
    (if hidden > 0 { format!("{}\n… {hidden} more characters, see the terminal", clip(body, DETAIL)) } else { body.to_string() }, diff)
}

fn rules(suggestions: &[Value]) -> Vec<String> {
    let name = |r: &Value| {
        let tool = r["toolName"].as_str()?;
        Some(r["ruleContent"].as_str().map_or(tool.to_string(), |c| format!("{tool}({c})")))
    };
    suggestions.iter().filter(|s| s["behavior"] == "allow").flat_map(|s| s["rules"].as_array().into_iter().flatten()).filter_map(name).collect()
}

fn tail(path: &str, bytes: u64) -> Option<String> {
    let mut f = fs::File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    f.seek(SeekFrom::Start(len.saturating_sub(bytes))).ok()?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf).ok()?;
    Some(String::from_utf8_lossy(&buf).into_owned())
}

const TAIL: u64 = 64 * 1024;

fn entrypoint(transcript: &str) -> Option<String> {
    tail(transcript, TAIL)?.rsplit_once("\"entrypoint\":\"")?.1.split('"').next().map(str::to_string)
}

fn scripted(transcript: &str) -> bool {
    entrypoint(transcript).is_some_and(|e| e.starts_with("sdk"))
}

fn mode_before_plan(transcript: &str) -> Option<String> {
    let mode = |line: &str| serde_json::from_str::<Value>(line).ok()?["permissionMode"].as_str().filter(|m| *m != "plan").map(str::to_string);
    let len = fs::metadata(transcript).ok()?.len();
    let mut bytes = TAIL;
    loop {
        let found = tail(transcript, bytes)?.rsplit('\n').filter(|l| l.contains("\"permissionMode\":")).find_map(mode);
        if found.is_some() || bytes >= len {
            return found;
        }
        bytes *= 8;
    }
}

fn host_decides(body: &Value) -> bool {
    let transcript = body["transcript_path"].as_str().unwrap_or_default();
    entrypoint(transcript).is_some_and(|e| e != "cli")
        && match body["permission_mode"].as_str() {
            Some("bypassPermissions") => true,
            Some("plan") => mode_before_plan(transcript).as_deref() == Some("bypassPermissions"),
            _ => false,
        }
}

fn reply_seconds(body: &Value) -> u64 {
    let secs = REPLY_SECS.load(Ordering::Relaxed);
    let session = body["session_id"].as_str().unwrap_or_default();
    let mut replies = REPLIES.lock().unwrap();
    let replies = replies.get_or_insert_with(HashMap::new);
    if !body["stop_hook_active"].as_bool().unwrap_or(false) {
        replies.remove(session);
    }
    let spent = replies.get(session).is_some_and(|n| *n >= MAX_REPLIES);
    let busy = body["background_tasks"].as_array().is_some_and(|t| !t.is_empty());
    if secs == 0 || spent || busy || scripted(body["transcript_path"].as_str().unwrap_or_default()) { 0 } else { secs }
}

fn release(app: &AppHandle, done: impl Fn(&Pending) -> bool) {
    let mut pending = PENDING.lock().unwrap();
    let Some(pending) = pending.as_mut() else { return };
    pending.retain(|id, p| {
        if done(p) {
            let _ = p.tx.send(Value::Null);
            let _ = app.emit("claude:resolved", id);
        }
        !done(p)
    });
}

fn request(kind: &'static str, body: &Value, tool: Option<&str>) -> Request {
    Request {
        id: 0,
        kind,
        project: project(body),
        session: body["session_id"].as_str().unwrap_or_default().to_string(),
        tool: tool.map(str::to_string),
        summary: String::new(),
        detail: String::new(),
        diff: false,
        message: None,
        fields: Vec::new(),
        questions: Vec::new(),
        can_always: false,
        rules: Vec::new(),
        seconds: 0,
    }
}

fn hung_up(stream: &TcpStream) -> bool {
    let _ = stream.set_nonblocking(true);
    let closed = matches!(stream.peek(&mut [0u8; 1]), Ok(0)) || stream.peek(&mut [0u8; 1]).is_err_and(|e| e.kind() == std::io::ErrorKind::ConnectionReset);
    let _ = stream.set_nonblocking(false);
    closed
}

fn wait(app: &AppHandle, stream: &TcpStream, id: u64, rx: &Receiver<Value>) -> std::io::Result<()> {
    loop {
        match rx.recv_timeout(Duration::from_millis(500)) {
            Ok(Value::Null) => return respond(stream, "200 OK", ""),
            Ok(reply) => return respond(stream, "200 OK", &reply.to_string()),
            Err(RecvTimeoutError::Disconnected) => return respond(stream, "200 OK", ""),
            Err(RecvTimeoutError::Timeout) => {}
        }
        let gone = hung_up(stream);
        let late = {
            let mut pending = PENDING.lock().unwrap();
            let Some(map) = pending.as_mut() else { continue };
            let late = map.get(&id).is_some_and(|p| Instant::now() >= p.until);
            if gone || late {
                map.remove(&id);
            }
            late
        };
        if gone || late {
            let _ = app.emit(if gone { "claude:resolved" } else { "claude:expired" }, id);
            return if gone { Ok(()) } else { respond(stream, "200 OK", "") };
        }
    }
}

fn ask(app: &AppHandle, stream: &TcpStream, mut req: Request, input: Value, suggestions: Vec<Value>, seconds: u64) -> std::io::Result<()> {
    let (tx, rx) = channel();
    let now = Instant::now();
    req.id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    req.seconds = seconds;
    PENDING.lock().unwrap().get_or_insert_with(HashMap::new).insert(
        req.id,
        Pending {
            kind: req.kind,
            session: req.session.clone(),
            tool: req.tool.clone().unwrap_or_default(),
            input,
            until: now + Duration::from_secs(seconds),
            last: now + Duration::from_secs(MAX_WAIT),
            suggestions,
            fields: req.fields.iter().map(|f| f.name.clone()).collect(),
            tx,
        },
    );
    let id = req.id;
    let _ = app.emit("claude:request", req);
    wait(app, stream, id, &rx)
}

fn decision(p: &Pending, answer: Answer) -> Result<Value, String> {
    Ok(match (p.kind, answer) {
        ("permission", Answer::Allow { always }) => {
            let mut d = json!({});
            if always {
                let rules: Vec<Value> = p.suggestions.iter().filter(|s| s["behavior"] == "allow").cloned().collect();
                if !rules.is_empty() {
                    d["updatedPermissions"] = json!(rules);
                }
            }
            allow(d)
        }
        ("permission", Answer::Deny { message }) => deny(match message.trim() {
            "" => "Denied from the Zaber notch".into(),
            m => format!("Denied from the Zaber notch. The user said: {}", clip(m, 4000)),
        }),
        ("choice", Answer::Deny { .. }) => deny("The user closed the question in the Zaber notch without answering".into()),
        ("choice", Answer::Choose { answers }) => {
            check_answers(&questions(&p.input), &answers)?;
            let mut input = p.input.clone();
            input["answers"] = Value::Object(answers);
            allow(json!({ "updatedInput": input }))
        }
        ("plan", Answer::Approve { edits }) => {
            let mut d = json!({ "updatedInput": p.input });
            if edits {
                d["updatedPermissions"] = json!([{ "type": "setMode", "mode": "acceptEdits", "destination": "session" }]);
            }
            allow(d)
        }
        ("plan", Answer::Revise { message }) => deny(match message.trim() {
            "" => "The user wants to keep planning. Ask what to change.".into(),
            m => format!("The user asked you to keep planning and said:\n{}", clip(m, 4000)),
        }),
        ("reply", Answer::Say { text }) => match text.trim() {
            "" => return Err("empty reply".into()),
            t => json!({ "hookSpecificOutput": {
                "hookEventName": "Stop",
                "additionalContext": format!("The user replied from the Zaber notch. Treat this as their next message:\n\n{}", clip(t, 8000)),
            } }),
        },
        ("question", Answer::Accept { content }) => {
            let content: Map<String, Value> = content.into_iter().filter(|(k, _)| p.fields.contains(k)).collect();
            json!({ "hookSpecificOutput": { "hookEventName": "Elicitation", "action": "accept", "content": content } })
        }
        (_, Answer::Pass) => Value::Null,
        ("question", Answer::Decline) => json!({ "hookSpecificOutput": { "hookEventName": "Elicitation", "action": "decline" } }),
        _ => return Err("that answer doesn't fit this request".into()),
    })
}

fn project(body: &Value) -> String {
    let cwd = body["cwd"].as_str().unwrap_or_default();
    cwd.rsplit(['\\', '/']).find(|s| !s.is_empty()).unwrap_or(cwd).to_string()
}

fn doing(tool: &str, input: &Value) -> String {
    let s = summary(tool, input);
    let s = s.lines().next().unwrap_or_default();
    let s = if input.get("file_path").is_some() { s.rsplit(['\\', '/']).next().unwrap_or(s) } else { s };
    format!("{tool} {}", s.chars().take(60).collect::<String>()).trim().to_string()
}

fn summary(tool: &str, input: &Value) -> String {
    let pick = ["command", "file_path", "url", "pattern", "path", "query", "prompt"]
        .iter()
        .find_map(|k| input.get(*k).and_then(Value::as_str));
    let s = match pick {
        Some(s) => s.to_string(),
        None if input.is_null() => tool.to_string(),
        None => input.to_string(),
    };
    s.chars().take(300).collect()
}

fn fields(schema: &Value) -> Vec<Field> {
    let required: Vec<&str> = schema["required"].as_array().map(|r| r.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
    let Some(props) = schema["properties"].as_object() else { return Vec::new() };
    props
        .iter()
        .map(|(name, p)| {
            let options: Vec<String> = p["enum"].as_array().map(|e| e.iter().map(|v| v.as_str().map_or(v.to_string(), str::to_string)).collect()).unwrap_or_default();
            let kind = if !options.is_empty() {
                "enum"
            } else {
                match p["type"].as_str() {
                    Some("boolean") => "boolean",
                    Some("number" | "integer") => "number",
                    _ => "string",
                }
            };
            Field {
                name: name.clone(),
                title: p["title"].as_str().or(p["description"].as_str()).unwrap_or(name).to_string(),
                kind: kind.into(),
                options,
                required: required.contains(&name.as_str()),
            }
        })
        .collect()
}

pub fn start(app: AppHandle) {
    let Ok(token) = token(&app) else { return };
    thread::spawn(move || {
        upgrade_hooks(&app);
        let Ok(listener) = TcpListener::bind(("127.0.0.1", PORT)) else { return };
        for stream in listener.incoming().flatten() {
            let (app, token) = (app.clone(), token.clone());
            thread::spawn(move || {
                let _ = serve(&app, stream, &token);
            });
        }
    });
}

fn respond(mut stream: &TcpStream, status: &str, body: &str) -> std::io::Result<()> {
    write!(stream, "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len())
}

fn serve(app: &AppHandle, stream: TcpStream, token: &str) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut reader = BufReader::new(&stream);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let path = line.split_whitespace().nth(1).unwrap_or_default().to_string();
    let (mut len, mut authorized) = (0usize, false);
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 || line.trim().is_empty() {
            break;
        }
        let (k, v) = line.split_once(':').unwrap_or((&line, ""));
        match k.trim().to_ascii_lowercase().as_str() {
            "content-length" => len = v.trim().parse().unwrap_or(0),
            "x-zaber-token" => authorized = v.trim() == token,
            _ => {}
        }
    }
    if !authorized || len > MAX_BODY || !line.trim().is_empty() {
        return respond(&stream, "403 Forbidden", "");
    }
    let mut body = vec![0u8; len];
    reader.read_exact(&mut body)?;
    let body: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);

    let session = body["session_id"].as_str().unwrap_or_default().to_string();

    match path.as_str() {
        "/zaber/stop" => {
            if body["background_tasks"].as_array().is_none_or(|t| t.is_empty()) {
                release(app, |p| p.session == session);
            }
            let text = body["last_assistant_message"].as_str().unwrap_or_default().lines().find(|l| !l.trim().is_empty()).unwrap_or_default();
            let _ = app.emit("claude:done", note(&body, text));
            let seconds = reply_seconds(&body);
            if seconds == 0 {
                return respond(&stream, "200 OK", "");
            }
            let said = body["last_assistant_message"].as_str().unwrap_or_default();
            let mut req = request("reply", &body, None);
            req.summary = clip(text, 200);
            req.detail = clip(said.trim(), DETAIL);
            ask(app, &stream, req, Value::Null, Vec::new(), seconds)
        }
        "/zaber/antigravity/prompt" => {
            let _ = app.emit("claude:working", antigravity_note(&body, ""));
            respond(&stream, "200 OK", "{}")
        }
        "/zaber/antigravity/tool" => {
            let _ = app.emit("claude:working", antigravity_note(&body, &antigravity::doing(&body)));
            respond(&stream, "200 OK", "{}")
        }
        "/zaber/antigravity/stop" => {
            if !antigravity::is_subagent(&body) && body["fullyIdle"] != false {
                let _ = match body["terminationReason"].as_str() {
                    Some("USER_CANCELED") => app.emit("claude:ended", antigravity_note(&body, "")),
                    Some("ERROR") => app.emit("claude:waiting", antigravity_note(&body, "")),
                    _ => app.emit("claude:done", antigravity_note(&body, &antigravity::last_words(&body))),
                };
            }
            respond(&stream, "200 OK", "{\"decision\":\"\"}")
        }
        "/zaber/idle" => {
            let _ = app.emit("claude:waiting", note(&body, body["message"].as_str().unwrap_or_default()));
            respond(&stream, "200 OK", "")
        }
        "/zaber/prompt" => {
            release(app, |p| p.session == session);
            let _ = app.emit("claude:working", note(&body, ""));
            respond(&stream, "200 OK", "")
        }
        "/zaber/tool" => {
            let _ = app.emit("claude:working", note(&body, &doing(body["tool_name"].as_str().unwrap_or("tool"), &body["tool_input"])));
            respond(&stream, "200 OK", "")
        }
        "/zaber/after" => {
            let tool = body["tool_name"].as_str().unwrap_or_default();
            release(app, |p| p.session == session && p.tool == tool && (matches!(p.kind, "choice" | "plan") || p.input == body["tool_input"]));
            respond(&stream, "200 OK", "")
        }
        "/zaber/usage" => {
            let u = usage(&body);
            let line = usage_line(&u);
            if (u.session.is_some() || u.week.is_some()) && USAGE.lock().unwrap().replace(u.clone()).as_ref() != Some(&u) {
                let _ = app.emit("claude:usage", u);
            }
            respond(&stream, "200 OK", &line)
        }
        "/zaber/end" => {
            release(app, |p| p.session == session);
            let _ = app.emit("claude:ended", note(&body, ""));
            respond(&stream, "200 OK", "")
        }
        "/zaber/elicitation" => {
            if body["mode"].as_str() == Some("url") {
                return respond(&stream, "200 OK", "");
            }
            let mut req = request("question", &body, None);
            req.summary = body["mcp_server_name"].as_str().unwrap_or_default().to_string();
            req.message = body["message"].as_str().map(str::to_string);
            req.fields = fields(&body["requested_schema"]);
            ask(app, &stream, req, Value::Null, Vec::new(), WAIT_SECS.load(Ordering::Relaxed))
        }
        "/zaber/permission" => {
            let tool = body["tool_name"].as_str().unwrap_or("tool");
            let input = body["tool_input"].clone();
            let wait = WAIT_SECS.load(Ordering::Relaxed);
            let asked = if tool == "AskUserQuestion" { questions(&input) } else { Vec::new() };
            if !asked.is_empty() {
                let mut req = request("choice", &body, Some(tool));
                req.summary = clip(&asked[0].question, 300);
                req.questions = asked;
                return ask(app, &stream, req, input, Vec::new(), wait.max(CHOICE_WAIT));
            }
            if let Some(plan) = input["plan"].as_str().filter(|_| tool == "ExitPlanMode") {
                let mut req = request("plan", &body, Some(tool));
                req.summary = clip(plan.lines().find(|l| !l.trim().is_empty()).unwrap_or_default().trim_start_matches(['#', ' ']), 200);
                req.detail = clip(plan, 60_000);
                return ask(app, &stream, req, input.clone(), Vec::new(), wait.max(CHOICE_WAIT));
            }
            if host_decides(&body) {
                return respond(&stream, "200 OK", "");
            }
            let suggestions = body["permission_suggestions"].as_array().cloned().unwrap_or_default();
            let mut req = request("permission", &body, Some(tool));
            req.summary = summary(tool, &input);
            (req.detail, req.diff) = detail(tool, &input);
            req.can_always = suggestions.iter().any(|s| s["behavior"] == "allow");
            req.rules = rules(&suggestions);
            ask(app, &stream, req, input, suggestions, wait)
        }
        _ => respond(&stream, "404 Not Found", ""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pending(kind: &'static str, suggestions: Vec<Value>) -> Pending {
        let now = Instant::now();
        Pending { kind, session: "s".into(), tool: String::new(), input: Value::Null, until: now, last: now, suggestions, fields: vec!["db".into()], tx: channel().0 }
    }

    fn parse(answer: Value) -> Answer {
        serde_json::from_value(answer).unwrap()
    }

    #[test]
    fn choices_must_match_what_was_asked() {
        let mut p = pending("choice", vec![]);
        p.input = json!({ "questions": [
            { "question": "Color?", "header": "Color", "multiSelect": false, "options": [{ "label": "Red", "description": "" }] },
            { "question": "Pets?", "header": "Pets", "multiSelect": true, "options": [{ "label": "Cat" }, { "label": "Dog" }] },
        ] });
        let choose = |answers: Value| decision(&p, parse(json!({ "kind": "choose", "answers": answers })));
        let d = choose(json!({ "Color?": "my own", "Pets?": ["Cat", "Dog"] })).unwrap();
        let d = &d["hookSpecificOutput"]["decision"];
        assert_eq!(d["behavior"], "allow");
        assert_eq!(d["updatedInput"]["questions"], p.input["questions"], "the questions go back untouched");
        assert_eq!(d["updatedInput"]["answers"], json!({ "Color?": "my own", "Pets?": ["Cat", "Dog"] }));
        assert!(choose(json!({ "Color?": "Red" })).is_err(), "one question left open");
        assert!(choose(json!({ "Color?": "Red", "Pets?": "Cat", "Sneaky?": "x" })).is_err(), "never asked");
        assert!(choose(json!({ "Color?": ["Red"], "Pets?": "Cat" })).is_err(), "a list for a single choice");
        assert!(choose(json!({ "Color?": " ", "Pets?": "Cat" })).is_err(), "blank");
        assert!(decision(&p, Answer::Allow { always: false }).is_err(), "allowing without answers");
    }

    #[test]
    fn plans_are_approved_with_their_input_or_sent_back() {
        let mut p = pending("plan", vec![]);
        p.input = json!({ "plan": "# x", "planFilePath": "p.md" });
        let d = decision(&p, parse(json!({ "kind": "approve", "edits": true }))).unwrap();
        assert_eq!(d["hookSpecificOutput"]["decision"]["updatedInput"], p.input);
        assert_eq!(d["hookSpecificOutput"]["decision"]["updatedPermissions"][0]["destination"], "session");
        let d = decision(&p, parse(json!({ "kind": "approve", "edits": false }))).unwrap();
        assert!(d["hookSpecificOutput"]["decision"]["updatedPermissions"].is_null());
        let d = decision(&p, parse(json!({ "kind": "revise", "message": "smaller" }))).unwrap();
        assert_eq!(d["hookSpecificOutput"]["decision"]["behavior"], "deny");
        assert!(d["hookSpecificOutput"]["decision"]["message"].as_str().unwrap().ends_with("smaller"));
    }

    #[test]
    fn replies_and_reasons_reach_claude() {
        let r = pending("reply", vec![]);
        let d = decision(&r, parse(json!({ "kind": "say", "text": "now the tests" }))).unwrap();
        assert_eq!(d["hookSpecificOutput"]["hookEventName"], "Stop");
        assert!(d["hookSpecificOutput"]["additionalContext"].as_str().unwrap().ends_with("now the tests"));
        assert!(decision(&r, parse(json!({ "kind": "say", "text": "  " }))).is_err());
        let d = decision(&pending("permission", vec![]), parse(json!({ "kind": "deny", "message": "use pnpm" }))).unwrap();
        assert!(d["hookSpecificOutput"]["decision"]["message"].as_str().unwrap().contains("use pnpm"));
    }

    #[test]
    fn details_show_the_whole_change() {
        let (text, diff) = detail("Edit", &json!({ "file_path": "a.ts", "old_string": "a\nb", "new_string": "c" }));
        assert_eq!((text.as_str(), diff), ("a.ts\n-a\n-b\n+c", true));
        assert_eq!(detail("Bash", &json!({ "command": "npm i", "description": "Install" })).0, "npm i\n\n# Install");
        assert_eq!(detail("Bash", &json!({ "command": "rm x", "dangerouslyDisableSandbox": true })).0, "rm x\n\n# dangerouslyDisableSandbox");
        assert_eq!(detail("Read", &json!({ "file_path": "a.ts" })).0, "a.ts");
        assert!(detail("mcp__fs__write_file", &json!({ "path": "a", "content": "secret" })).0.contains("secret"), "nothing hidden");
        let long = detail("Write", &json!({ "file_path": "a", "content": "x\n".repeat(20_000) })).0;
        assert!(long.ends_with("more characters, see the terminal") && long.chars().count() < DETAIL + 60);
        let always = [json!({ "behavior": "allow", "rules": [{ "toolName": "Bash", "ruleContent": "npm test:*" }, { "toolName": "Read" }] }), json!({ "behavior": "deny", "rules": [{ "toolName": "X" }] })];
        assert_eq!(rules(&always), ["Bash(npm test:*)", "Read"]);
    }

    #[test]
    fn stops_are_held_only_for_people_and_only_so_often() {
        let dir = std::env::temp_dir().join(format!("zaber-entry-{}", std::process::id()));
        let body = |id: &str, entry: &str, active: bool| {
            fs::write(&dir, format!("{{\"entrypoint\":\"{entry}\"}}")).unwrap();
            json!({ "session_id": id, "transcript_path": dir, "stop_hook_active": active, "background_tasks": [] })
        };
        assert_eq!(reply_seconds(&body("a", "cli", false)), 30);
        assert_eq!(reply_seconds(&body("a", "sdk-cli", false)), 0, "claude -p must not wait");
        REPLIES.lock().unwrap().get_or_insert_with(HashMap::new).insert("a".into(), MAX_REPLIES);
        assert_eq!(reply_seconds(&body("a", "cli", true)), 0);
        assert_eq!(reply_seconds(&body("a", "cli", false)), 30, "a prompt typed in the terminal starts over");
        let mut busy = body("a", "cli", false);
        busy["background_tasks"] = json!([{}]);
        assert_eq!(reply_seconds(&busy), 0);
        let _ = fs::remove_file(&dir);
    }

    #[test]
    fn decisions_match_the_hook_schema() {
        let rule = json!({ "type": "addRules", "rules": [{ "toolName": "Bash", "ruleContent": "npm test" }], "behavior": "allow", "destination": "localSettings" });
        let p = pending("permission", vec![rule.clone()]);
        let once = decision(&p, Answer::Allow { always: false }).unwrap();
        assert_eq!(once["hookSpecificOutput"]["decision"], json!({ "behavior": "allow" }));
        let always = decision(&p, Answer::Allow { always: true }).unwrap();
        assert_eq!(always["hookSpecificOutput"]["decision"]["updatedPermissions"], json!([rule]));
        assert_eq!(decision(&p, parse(json!({ "kind": "deny" }))).unwrap()["hookSpecificOutput"]["decision"]["behavior"], "deny");
        assert!(decision(&p, Answer::Decline).is_err(), "question answer to a permission");
        assert!(decision(&p, Answer::Pass).unwrap().is_null(), "closed: no decision, the terminal asks");

        let q = pending("question", vec![]);
        let mut content = Map::new();
        content.insert("db".into(), json!("sqlite"));
        content.insert("sneaky".into(), json!(1));
        let a = decision(&q, Answer::Accept { content }).unwrap();
        assert_eq!(a["hookSpecificOutput"]["content"], json!({ "db": "sqlite" }), "only asked-for fields");
        assert_eq!(a["hookSpecificOutput"]["action"], "accept");
    }

    #[test]
    fn usage_reads_the_status_line_and_skips_missing_windows() {
        let u = usage(&json!({ "rate_limits": { "five_hour": { "used_percentage": 23.5, "resets_at": 1738425600 } } }));
        assert_eq!(u.session, Some(Limit { used: 23.5, resets_at: 1738425600 }));
        assert_eq!(u.week, None);
        assert_eq!(usage_line(&u), "5h 24%");
        assert_eq!(usage_line(&usage(&json!({}))), "");
    }

    #[test]
    fn summary_and_project() {
        assert_eq!(doing("Edit", &json!({ "file_path": "C:\\a\\Notch.svelte" })), "Edit Notch.svelte");
        assert_eq!(doing("Bash", &json!({ "command": "npm test\necho" })), "Bash npm test");
        assert_eq!(summary("Bash", &json!({ "command": "npm i", "description": "x" })), "npm i");
        assert_eq!(summary("Edit", &json!({ "file_path": "C:\\a\\b.ts" })), "C:\\a\\b.ts");
        assert_eq!(project(&json!({ "cwd": "C:\\Users\\me\\zaber\\" })), "zaber");
        let f = fields(&json!({ "properties": { "db": { "type": "string", "enum": ["pg", "sqlite"], "title": "Database" }, "n": { "type": "integer" } }, "required": ["db"] }));
        assert_eq!((f[0].kind.as_str(), f[0].required, f[0].options.len()), ("enum", true, 2));
        assert_eq!(f[1].kind, "number");
    }

    #[test]
    fn full_access_in_a_host_app_is_left_to_the_host() {
        let path = std::env::temp_dir().join(format!("zaber-mode-{}.jsonl", std::process::id()));
        let line = |mode: &str, entry: &str| format!("{{\"type\":\"user\",\"permissionMode\":\"{mode}\",\"entrypoint\":\"{entry}\"}}\n");
        let quiet = |mode: &str, transcript: String| {
            std::fs::write(&path, transcript).unwrap();
            host_decides(&json!({ "permission_mode": mode, "transcript_path": path }))
        };
        let (full, plan) = (line("bypassPermissions", "orca"), line("plan", "orca"));
        assert!(quiet("bypassPermissions", full.clone()));
        assert!(quiet("plan", format!("{full}{plan}")));
        let talk = "{\"type\":\"assistant\",\"entrypoint\":\"orca\",\"text\":\"x\"}\n".repeat(4000);
        assert!(quiet("plan", format!("{full}{plan}{talk}")));
        let quoted = json!({ "entrypoint": "orca", "text": "\"permissionMode\":\"default\"", "result": { "permissionMode": "default" } });
        assert!(quiet("plan", format!("{full}{plan}{quoted}\n")));

        assert!(!quiet("plan", format!("{full}{}{plan}", line("default", "orca"))));
        assert!(!quiet("default", full.clone()));
        assert!(!quiet("plan", plan.clone()));
        assert!(!quiet("bypassPermissions", line("bypassPermissions", "cli")));
        assert!(!quiet("bypassPermissions", String::new()));
        std::fs::remove_file(&path).unwrap();
        assert!(!host_decides(&json!({ "permission_mode": "bypassPermissions", "transcript_path": path })));
    }
}
