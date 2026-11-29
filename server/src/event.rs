//! The current event (e.g. a party) and its links, shown on the welcome page after joining.
//! Read from EVENT_FILE (JSON) on each request, so editing the file needs no restart.

use std::{path::Path, time::SystemTime};

use serde::{Deserialize, Serialize};
use tracing::warn;

#[derive(Deserialize)]
struct EventFile {
    name: String,
    #[serde(default)]
    emoji: String,
    #[serde(default)]
    links: Vec<Link>,
    /// RFC 3339, e.g. "2026-11-27T12:00:00Z". Only shown from this time.
    #[serde(default)]
    start: Option<String>,
    /// RFC 3339. Not shown after this time.
    #[serde(default)]
    end: Option<String>,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Link {
    pub label: String,
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Serialize)]
pub struct Event {
    pub name: String,
    pub emoji: String,
    pub links: Vec<Link>,
}

/// The event to show right now, if any. Problems with the file are logged, not fatal.
pub async fn current(path: &Path, now: SystemTime) -> Option<Event> {
    let bytes = match tokio::fs::read(path).await {
        Ok(b) => b,
        Err(e) => {
            warn!(error = %e, path = %path.display(), "could not read event file");
            return None;
        }
    };
    let file: EventFile = match serde_json::from_slice(&bytes) {
        Ok(f) => f,
        Err(e) => {
            warn!(error = %e, path = %path.display(), "bad event file");
            return None;
        }
    };
    let time = |s: &Option<String>, which: &str| match s.as_deref().map(humantime::parse_rfc3339_weak) {
        Some(Ok(t)) => Some(Some(t)),
        Some(Err(e)) => {
            warn!(error = %e, which, "bad event time; ignoring the event");
            None
        }
        None => Some(None),
    };
    let (start, end) = (time(&file.start, "start")?, time(&file.end, "end")?);
    if start.is_some_and(|s| now < s) || end.is_some_and(|e| now >= e) {
        return None;
    }
    // Only plain web links; anything else is a typo or worse.
    let links = file
        .links
        .into_iter()
        .filter(|l| {
            let ok = l.url.starts_with("https://") || l.url.starts_with("http://");
            if !ok {
                warn!(url = %l.url, "event link must be http(s); skipping");
            }
            ok
        })
        .collect();
    Some(Event { name: file.name, emoji: file.emoji, links })
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    async fn with_file(json: &str, now: SystemTime) -> Option<Event> {
        let path = std::env::temp_dir().join(format!("umbilical-event-{}-{}.json", std::process::id(), json.len()));
        std::fs::write(&path, json).unwrap();
        let e = current(&path, now).await;
        std::fs::remove_file(path).unwrap();
        e
    }

    #[tokio::test]
    async fn shows_only_while_active_and_drops_bad_links() {
        let json = r#"{
            "name": "Wombsgiving", "emoji": "🦃",
            "start": "2026-11-27T12:00:00Z", "end": "2026-11-28T12:00:00Z",
            "links": [
                {"label": "Wombsgiving Hub", "url": "https://communalwomb.com/party"},
                {"label": "nope", "url": "javascript:alert(1)"}
            ]
        }"#;
        let at = |s| humantime::parse_rfc3339(s).unwrap();
        assert!(with_file(json, at("2026-11-27T11:59:59Z")).await.is_none());
        let e = with_file(json, at("2026-11-27T20:00:00Z")).await.unwrap();
        assert_eq!(e.name, "Wombsgiving");
        assert_eq!(e.links.len(), 1);
        assert_eq!(e.links[0].url, "https://communalwomb.com/party");
        assert!(with_file(json, at("2026-11-28T12:00:00Z")).await.is_none());
    }

    #[tokio::test]
    async fn no_times_means_always_and_missing_file_means_none() {
        let e = with_file(r#"{"name": "Party", "links": []}"#, SystemTime::now() + Duration::from_secs(1)).await;
        assert!(e.is_some());
        assert!(current(Path::new("/nonexistent/event.json"), SystemTime::now()).await.is_none());
    }
}
