use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Emitter, Manager};

const STORES: [&str; 6] = ["settings", "todo", "water", "shelf", "notes", "events"];
const MAX_BYTES: usize = 1 << 20;

fn path(app: &AppHandle, name: &str) -> Result<PathBuf, String> {
    if !STORES.contains(&name) {
        return Err(format!("unknown store: {name}"));
    }
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join(format!("{name}.json")))
}

pub fn read(app: &AppHandle, name: &str) -> Result<Value, String> {
    read_file(&path(app, name)?)
}

fn read_file(file: &Path) -> Result<Value, String> {
    match fs::read_to_string(file) {
        Ok(text) => match serde_json::from_str(&text) {
            Ok(value) => Ok(value),
            Err(_) => fs::rename(file, file.with_extension("json.bad")).map(|_| Value::Null).map_err(|e| e.to_string()),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Value::Null),
        Err(e) => Err(e.to_string()),
    }
}

#[derive(Clone, Serialize)]
struct Update<'a> {
    name: &'a str,
    value: &'a Value,
}

#[tauri::command]
pub fn store_get(app: AppHandle, name: &str) -> Result<Value, String> {
    read(&app, name)
}

#[tauri::command]
pub fn store_set(app: AppHandle, name: &str, value: Value) -> Result<(), String> {
    let file = path(&app, name)?;
    let text = serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?;
    if text.len() > MAX_BYTES {
        return Err(format!("{name} is too large ({} bytes)", text.len()));
    }
    write_file(&file, &text).map_err(|e| e.to_string())?;
    let _ = app.emit("store:update", Update { name, value: &value });
    Ok(())
}

fn write_file(file: &Path, text: &str) -> std::io::Result<()> {
    let tmp = file.with_extension("json.tmp");
    let mut out = fs::File::create(&tmp)?;
    out.write_all(text.as_bytes())?;
    out.sync_all()?;
    drop(out);
    fs::rename(&tmp, file)
}

#[tauri::command]
pub fn store_open_dir(app: AppHandle) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    app.opener().open_path(dir.to_string_lossy(), None::<&str>).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_broken_file_is_set_aside_instead_of_lost() {
        let dir = std::env::temp_dir().join(format!("zaber-store-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("todo.json");
        assert_eq!(read_file(&file), Ok(Value::Null));
        write_file(&file, "[1]").unwrap();
        assert_eq!(read_file(&file), Ok(serde_json::json!([1])));
        fs::write(&file, "[1, ").unwrap();
        assert_eq!(read_file(&file), Ok(Value::Null));
        assert_eq!(fs::read_to_string(dir.join("todo.json.bad")).unwrap(), "[1, ");
        fs::remove_dir_all(dir).unwrap();
    }
}
