use serde_json::{Value, json};

use super::{clip, tail};

const GROUP: &str = "zaber";

fn group(port: u16, token: &str) -> Value {
    let hook = |path: &str| {
        let command = format!(
            "curl -s -m 2 --connect-timeout 0.5 --data-binary @- -H \"Expect:\" -H \"X-Zaber-Token: {token}\" http://127.0.0.1:{port}/zaber/antigravity/{path} || echo {{}}"
        );
        json!({ "type": "command", "command": command, "timeout": 5 })
    };
    json!({
        "PreInvocation": [hook("prompt")],
        "PreToolUse": [{ "matcher": "*", "hooks": [hook("tool")] }],
        "Stop": [hook("stop")],
    })
}

pub fn remove(mut file: Value) -> Value {
    file.as_object_mut().map(|o| o.shift_remove(GROUP));
    file
}

pub fn install(mut file: Value, port: u16, token: &str) -> Result<Value, String> {
    file.as_object_mut().ok_or("hooks.json is not a JSON object")?.insert(GROUP.into(), group(port, token));
    Ok(file)
}

pub fn installed(file: &Value) -> bool {
    file[GROUP].is_object() && file[GROUP]["enabled"] != false
}

pub fn outdated(file: &Value, port: u16, token: &str) -> bool {
    installed(file) && file[GROUP] != group(port, token)
}

pub fn session(body: &Value) -> &str {
    body["rootConversationId"].as_str().or(body["conversationId"].as_str()).unwrap_or_default()
}

pub fn is_subagent(body: &Value) -> bool {
    body["conversationId"].as_str().is_some_and(|id| id != session(body))
}

pub fn doing(body: &Value) -> String {
    let call = &body["toolCall"];
    let args = &call["args"];
    if let Some(s) = args["toolSummary"].as_str().filter(|s| !s.trim().is_empty()) {
        return clip(s.trim(), 80);
    }
    let file = ["TargetFile", "AbsolutePath", "Path", "DirectoryPath"].iter().find_map(|k| args[*k].as_str());
    let text = ["CommandLine", "Query", "Pattern"].iter().find_map(|k| args[*k].as_str());
    let what = file.map(|f| f.rsplit(['\\', '/']).next().unwrap_or(f)).or(text).unwrap_or_default();
    let what = what.lines().next().unwrap_or_default();
    format!("{} {}", call["name"].as_str().unwrap_or("tool"), clip(what, 60)).trim().to_string()
}

pub fn last_words(body: &Value) -> String {
    let text = body["transcriptPath"].as_str().and_then(|p| tail(p, super::TAIL)).unwrap_or_default();
    let said = |line: &str| {
        let v: Value = serde_json::from_str(line).ok()?;
        (v["type"] == "PLANNER_RESPONSE").then(|| v["content"].as_str().map(str::to_string)).flatten()
    };
    let said = text.rsplit('\n').take_while(|l| !l.contains("\"type\":\"USER_INPUT\"")).find_map(said).unwrap_or_default();
    said.lines().find(|l| !l.trim().is_empty()).unwrap_or_default().trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn other_groups_survive_install_and_remove() {
        let before = json!({ "orca-status": { "Stop": [{ "command": "x" }] }, "last": {} });
        let after = install(before.clone(), 1, "t").unwrap();
        assert_eq!(after["orca-status"], before["orca-status"]);
        assert!(installed(&after) && !outdated(&after, 1, "t") && outdated(&after, 1, "new"));
        assert!(!installed(&before) && !outdated(&before, 1, "t"));
        assert_eq!(remove(after).to_string(), before.to_string());
        assert!(install(json!([]), 1, "t").is_err());
    }

    #[test]
    fn a_step_reads_like_a_step() {
        let call = |name: &str, args: Value| doing(&json!({ "toolCall": { "name": name, "args": args } }));
        assert_eq!(call("read_file", json!({ "Path": "C:\\a\\b.txt" })), "read_file b.txt");
        assert_eq!(call("run_command", json!({ "CommandLine": "npm test\nx" })), "run_command npm test");
        assert_eq!(call("grep_search", json!({ "Query": "x", "toolSummary": "Finding x" })), "Finding x");
        assert_eq!(doing(&Value::Null), "tool");
    }

    #[test]
    fn subagents_belong_to_their_root() {
        let body = json!({ "conversationId": "b", "rootConversationId": "a" });
        assert!(is_subagent(&body) && session(&body) == "a");
        assert!(!is_subagent(&json!({ "conversationId": "a" })));
    }

    #[test]
    fn last_words_come_from_this_turn_only() {
        let path = std::env::temp_dir().join(format!("zaber-agy-{}", std::process::id()));
        let body = json!({ "transcriptPath": path });
        let old = "{\"type\":\"PLANNER_RESPONSE\",\"content\":\"\\nHi\\nmore\"}\n";
        std::fs::write(&path, old).unwrap();
        assert_eq!(last_words(&body), "Hi");
        std::fs::write(&path, format!("{old}{{\"type\":\"USER_INPUT\",\"content\":\"q\"}}\n")).unwrap();
        assert_eq!(last_words(&body), "");
        let _ = std::fs::remove_file(path);
        assert_eq!(last_words(&Value::Null), "");
    }
}
