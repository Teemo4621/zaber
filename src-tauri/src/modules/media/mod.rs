#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;
#[cfg(target_os = "macos")]
use self::macos as platform;
#[cfg(windows)]
use self::windows as platform;

use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter};

#[derive(Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NowPlaying {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub playing: bool,
    pub position_ms: i64,
    pub duration_ms: i64,
    pub source_app: String,
    pub artwork: Option<String>,
}

#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Clone, Copy)]
pub enum Action {
    PlayPause,
    Next,
    Previous,
    Seek(i64),
}

#[cfg_attr(not(windows), allow(dead_code))]
pub fn choose(sessions: &[(String, bool)], shown: Option<&str>, current: Option<&str>) -> Option<usize> {
    let find = |id: Option<&str>| id.and_then(|id| sessions.iter().position(|(s, _)| s == id));
    let shown_i = find(shown);
    let current_i = find(current);
    if let Some(i) = shown_i.filter(|&i| sessions[i].1) {
        return Some(i);
    }
    if let Some(i) = current_i.filter(|&i| sessions[i].1) {
        return Some(i);
    }
    if let Some(i) = sessions.iter().position(|(_, playing)| *playing) {
        return Some(i);
    }
    shown_i.or(current_i).or(if sessions.is_empty() { None } else { Some(0) })
}

#[cfg_attr(not(windows), allow(dead_code))]
pub fn reread(age_ms: u64, found: bool, reads: u32) -> bool {
    if found { (age_ms >= 2_000 && reads < 2) || (age_ms >= 5_000 && reads < 3) } else { reads == 0 || age_ms <= 10_000 }
}

#[cfg_attr(not(windows), allow(dead_code))]
pub fn image_type(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [0x89, b'P', b'N', b'G', ..] => Some("image/png"),
        [0xFF, 0xD8, ..] => Some("image/jpeg"),
        [b'G', b'I', b'F', ..] => Some("image/gif"),
        [b'B', b'M', ..] => Some("image/bmp"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("image/webp"),
        _ => None,
    }
}

static PLAYER: Mutex<String> = Mutex::new(String::new());

#[tauri::command]
pub async fn media_icon() -> Option<String> {
    let app = PLAYER.lock().unwrap().clone();
    if app.is_empty() {
        return None;
    }
    crate::modules::shelf::shell_icon(crate::modules::notify::app_icon_path(&app)?).await
}

#[tauri::command]
pub async fn media_now() -> Option<NowPlaying> {
    let now = tauri::async_runtime::spawn_blocking(platform::now_playing).await.ok()?;
    remember(now.as_ref());
    now
}

fn remember(now: Option<&NowPlaying>) {
    *PLAYER.lock().unwrap() = now.map(|n| n.source_app.clone()).unwrap_or_default();
}

#[tauri::command]
pub async fn media_control(action: String, position_ms: Option<i64>) -> Result<(), String> {
    let action = match (action.as_str(), position_ms) {
        ("play_pause", _) => Action::PlayPause,
        ("next", _) => Action::Next,
        ("previous", _) => Action::Previous,
        ("seek", Some(ms)) if ms >= 0 => Action::Seek(ms),
        (other, _) => return Err(format!("invalid media action: {other}")),
    };
    tauri::async_runtime::spawn_blocking(move || platform::control(action)).await.map_err(|e| e.to_string())?
}

fn changed(last: Option<&NowPlaying>, now: Option<&NowPlaying>, elapsed_ms: i64) -> bool {
    match (last, now) {
        (Some(a), Some(b)) => {
            let expected = a.position_ms + if a.playing { elapsed_ms } else { 0 };
            NowPlaying { position_ms: 0, ..a.clone() } != NowPlaying { position_ms: 0, ..b.clone() }
                || (b.position_ms - expected).abs() > 1500
        }
        (a, b) => a.is_some() != b.is_some(),
    }
}

pub fn start(app: AppHandle) {
    thread::Builder::new().name("media".into()).spawn(move || {
        let mut last: Option<NowPlaying> = None;
        let mut sent = Instant::now();
        loop {
            let now = platform::now_playing();
            if changed(last.as_ref(), now.as_ref(), sent.elapsed().as_millis() as i64) {
                remember(now.as_ref());
                let _ = app.emit("media:update", &now);
                last = now;
                sent = Instant::now();
            }
            thread::sleep(Duration::from_secs(1));
        }
    }).ok();
}

#[cfg(test)]
mod tests {
    use super::{NowPlaying, changed, choose, image_type, reread};

    #[test]
    fn a_missing_cover_is_retried_then_left_alone() {
        assert!(reread(0, false, 0));
        assert!(reread(4_000, false, 4), "the player sent the title before the cover");
        assert!(!reread(11_000, false, 9));
        assert!(!reread(1_000, true, 1));
        assert!(reread(2_100, true, 1), "the first read may still be the previous track's cover");
        assert!(!reread(60_000, true, 9));
    }

    #[test]
    fn covers_are_recognised_by_their_bytes() {
        assert_eq!(image_type(&[0xFF, 0xD8, 0xFF]), Some("image/jpeg"));
        assert_eq!(image_type(b"RIFF\0\0\0\0WEBPVP8 "), Some("image/webp"));
        assert_eq!(image_type(b""), None);
        assert_eq!(image_type(b"<html>"), None);
    }

    fn track(position_ms: i64, playing: bool) -> NowPlaying {
        NowPlaying {
            title: "t".into(),
            artist: String::new(),
            album: String::new(),
            playing,
            position_ms,
            duration_ms: 200_000,
            source_app: "spotify".into(),
            artwork: None,
        }
    }

    #[test]
    fn position_ticking_on_is_not_a_change_but_a_seek_is() {
        let a = track(10_000, true);
        assert!(!changed(Some(&a), Some(&track(13_100, true)), 3_000));
        assert!(changed(Some(&a), Some(&track(60_000, true)), 3_000));
        assert!(changed(Some(&a), Some(&track(13_000, false)), 3_000));
        assert!(!changed(Some(&track(5_000, false)), Some(&track(5_000, false)), 9_000));
        assert!(changed(None, Some(&a), 0));
        assert!(!changed(None, None, 0));
    }

    fn s(list: &[(&str, bool)]) -> Vec<(String, bool)> {
        list.iter().map(|(id, p)| (id.to_string(), *p)).collect()
    }

    #[test]
    fn keeps_shown_while_it_plays_even_if_os_current_changes() {
        let list = s(&[("spotify", true), ("chrome", true)]);
        assert_eq!(choose(&list, Some("spotify"), Some("chrome")), Some(0));
    }

    #[test]
    fn switches_to_the_player_that_is_playing() {
        let list = s(&[("spotify", false), ("chrome", true)]);
        assert_eq!(choose(&list, Some("spotify"), Some("spotify")), Some(1));
    }

    #[test]
    fn stays_on_paused_shown_player_when_nothing_plays() {
        let list = s(&[("spotify", false), ("chrome", false)]);
        assert_eq!(choose(&list, Some("chrome"), Some("spotify")), Some(1));
    }

    #[test]
    fn falls_back_to_os_current_then_first() {
        let list = s(&[("a", false), ("b", false)]);
        assert_eq!(choose(&list, Some("gone"), Some("b")), Some(1));
        assert_eq!(choose(&list, None, None), Some(0));
        assert_eq!(choose(&[], None, None), None);
    }
}
