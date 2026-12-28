//! Word-timed lyrics from two free places. AMLL's database is filed by Netease song id, so Netease
//! is asked for the id first; Boidu is asked beside it and only answers when AMLL has nothing.

use lantun_plugin_api::{export_plugin, Action, Event, FoundLyrics, Plugin, Reply, Track};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// How far a match's length may sit from the song playing, in seconds.
const NEAR: f64 = 4.0;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Wanted {
    title: String,
    artist: String,
    duration: Option<f64>,
}

pub struct WordLyrics;

impl Plugin for WordLyrics {
    fn handle(event: Event, state: &str) -> Reply {
        let wanted: Wanted = serde_json::from_str(state).unwrap_or_default();
        match event {
            Event::FindLyrics { track, duration } => search(track, duration),
            Event::Fetched { id, status, body } => {
                let body = if status == 200 { body.as_str() } else { "" };
                match id.as_str() {
                    "ncm" => look_up(&wanted, body),
                    "amll" if body.contains("<tt") => found(body.to_owned(), "AMLL TTML DB"),
                    "boidu" => boidu(&wanted, body),
                    _ => Reply::default(),
                }
            }
            _ => Reply::default(),
        }
    }
}

fn found(text: String, source: &str) -> Reply {
    Reply {
        lyrics: Some(FoundLyrics {
            format: "ttml".into(),
            text,
            source: source.into(),
        }),
        ..Reply::default()
    }
}

fn get(id: &str, url: String) -> Action {
    Action::Fetch {
        id: id.into(),
        url,
        method: "GET".into(),
        body: None,
        content_type: None,
    }
}

/// The title without "(Official Video)" and the like, and the first artist only.
fn clean(track: &Track) -> (String, String) {
    let title = track
        .title
        .split(['(', '[', '|'])
        .next()
        .unwrap_or_default()
        .trim();
    let title = if title.is_empty() {
        track.title.trim()
    } else {
        title
    };
    let artist = track
        .artist
        .trim()
        .trim_end_matches(" - Topic")
        .split([',', '&'])
        .next()
        .unwrap_or_default()
        .trim();
    (title.to_owned(), artist.to_owned())
}

fn search(track: Track, duration: Option<f64>) -> Reply {
    let (title, artist) = clean(&track);
    if title.is_empty() {
        return Reply::default();
    }
    let body = format!(
        "s={}&type=1&limit=8&offset=0",
        encode(&format!("{title} {artist}"))
    );
    let state = serde_json::to_string(&Wanted {
        title,
        artist,
        duration,
    })
    .ok();
    Reply {
        actions: vec![Action::Fetch {
            id: "ncm".into(),
            url: "https://music.163.com/api/search/get".into(),
            method: "POST".into(),
            body: Some(body),
            content_type: Some("application/x-www-form-urlencoded".into()),
        }],
        state,
        ..Reply::default()
    }
}

/// Letters and digits only, so punctuation and spacing do not tell two names apart.
fn bare(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

fn same(a: &str, b: &str) -> bool {
    let (a, b) = (bare(a), bare(b));
    !a.is_empty() && !b.is_empty() && (a.contains(&b) || b.contains(&a))
}

fn pick(wanted: &Wanted, body: &str) -> Option<u64> {
    let answer: Value = serde_json::from_str(body).ok()?;
    let songs = answer.pointer("/result/songs")?.as_array()?;
    songs
        .iter()
        .filter(|s| same(&wanted.title, s["name"].as_str().unwrap_or_default()))
        .filter(|s| {
            wanted.artist.is_empty()
                || s["artists"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .any(|a| same(&wanted.artist, a["name"].as_str().unwrap_or_default()))
        })
        .filter_map(|s| {
            let off = match (wanted.duration, s["duration"].as_f64()) {
                (Some(ours), Some(ms)) => (ms / 1000.0 - ours).abs(),
                _ => 0.0,
            };
            (off <= NEAR).then_some((off, s["id"].as_u64()?))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, id)| id)
}

/// Both asked at once: the app answers them in this order, and the first with lyrics ends it.
fn look_up(wanted: &Wanted, body: &str) -> Reply {
    let mut actions = Vec::new();
    if let Some(id) = pick(wanted, body) {
        actions.push(get(
            "amll",
            format!("https://raw.githubusercontent.com/amll-dev/amll-ttml-db/main/ncm-lyrics/{id}.ttml"),
        ));
    }
    let length = wanted
        .duration
        .map(|d| format!("&d={}", d.round() as u64))
        .unwrap_or_default();
    actions.push(get(
        "boidu",
        format!(
            "https://lyrics-api.boidu.dev/getLyrics?s={}&a={}{length}",
            encode(&wanted.title),
            encode(&wanted.artist)
        ),
    ));
    Reply {
        actions,
        ..Reply::default()
    }
}

/// `3:14.571` or `14.571` into seconds.
fn seconds(clock: &str) -> Option<f64> {
    clock
        .trim_end_matches('s')
        .split(':')
        .try_fold(0.0, |all, part| Some(all * 60.0 + part.parse::<f64>().ok()?))
}

fn boidu(wanted: &Wanted, body: &str) -> Reply {
    let Some(ttml) = serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|v| v["ttml"].as_str().map(str::to_owned))
    else {
        return Reply::default();
    };
    // Its search strays to other songs: the length has to agree.
    let theirs = ttml
        .split_once("<body dur=\"")
        .and_then(|(_, rest)| seconds(rest.split('"').next()?));
    if let (Some(ours), Some(theirs)) = (wanted.duration, theirs) {
        if (ours - theirs).abs() > NEAR {
            return Reply::default();
        }
    }
    found(ttml, "Boidu")
}

fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'.' | b'_' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

export_plugin!(WordLyrics);

#[cfg(test)]
mod tests {
    use super::*;

    fn fetched(id: &str, body: &str, state: &str) -> Reply {
        WordLyrics::handle(
            Event::Fetched {
                id: id.into(),
                status: 200,
                body: body.into(),
            },
            state,
        )
    }

    fn urls(reply: &Reply) -> Vec<&str> {
        reply
            .actions
            .iter()
            .filter_map(|a| match a {
                Action::Fetch { url, .. } => Some(url.as_str()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn it_takes_the_netease_match_of_the_same_length_then_answers() {
        let asked = WordLyrics::handle(
            Event::FindLyrics {
                track: Track {
                    title: "Blinding Lights (Official Video)".into(),
                    artist: "The Weeknd".into(),
                    ..Track::default()
                },
                duration: Some(200.0),
            },
            "",
        );
        let state = asked.state.clone().unwrap();
        assert_eq!(urls(&asked), ["https://music.163.com/api/search/get"]);
        let body = r#"{"result":{"songs":[
            {"id":1,"name":"Blinding Lights","duration":262000,"artists":[{"name":"The Weeknd"}]},
            {"id":2,"name":"Blinding Lights","duration":200045,"artists":[{"name":"The Weeknd"}]},
            {"id":3,"name":"Blinding Lights","duration":200000,"artists":[{"name":"A Cover Band"}]}]}}"#;
        let next = fetched("ncm", body, &state);
        assert!(urls(&next)[0].ends_with("/ncm-lyrics/2.ttml"));
        assert!(urls(&next)[1].contains("s=Blinding%20Lights&a=The%20Weeknd&d=200"));
        assert_eq!(
            fetched("amll", "<tt/>", &state).lyrics.unwrap().source,
            "AMLL TTML DB"
        );
        assert!(fetched("amll", "404: Not Found", &state).lyrics.is_none());
        let strayed = r#"{"ttml":"<tt><body dur=\"2:26.000\"></body></tt>"}"#;
        assert!(fetched("boidu", strayed, &state).lyrics.is_none());
        let right = r#"{"ttml":"<tt><body dur=\"3:19.900\"></body></tt>"}"#;
        assert_eq!(
            fetched("boidu", right, &state).lyrics.unwrap().source,
            "Boidu"
        );
    }
}
