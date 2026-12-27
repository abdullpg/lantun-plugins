//! The permissions that reach outside the app, in their smallest honest use: ask one site, offer a
//! link, save a text file. Only the artist's name leaves the computer, and only when a command is
//! chosen.

use lantun_plugin_api::{export_plugin, Action, Command, Event, Plugin, Reply, Track};
use serde::{Deserialize, Serialize};

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Found {
    id: String,
    text: String,
}

pub struct ArtistInfo;

impl Plugin for ArtistInfo {
    fn handle(event: Event, state: &str) -> Reply {
        let found: Found = serde_json::from_str(state).unwrap_or_default();
        match event {
            Event::Load => Reply {
                commands: [
                    ("find", "Info artis: cari yang sedang diputar"),
                    ("open", "Info artis: buka halaman MusicBrainz"),
                    ("save", "Info artis: simpan sebagai berkas"),
                ]
                .map(|(id, title)| Command {
                    id: id.into(),
                    title: title.into(),
                })
                .into(),
                ..Reply::default()
            },
            Event::Run { command, track } => run(&command, track, found),
            Event::Fetched { status, body, .. } => answer(status, &body),
            _ => Reply::default(),
        }
    }
}

fn one(action: Action) -> Reply {
    Reply {
        actions: vec![action],
        ..Reply::default()
    }
}

fn say(message: impl Into<String>) -> Reply {
    one(Action::Toast {
        message: message.into(),
    })
}

fn run(command: &str, track: Option<Track>, found: Found) -> Reply {
    match command {
        "find" => match track
            .map(|t| first_artist(&t.artist))
            .filter(|a| !a.is_empty())
        {
            Some(artist) => one(Action::Fetch {
                id: "artist".into(),
                url: format!(
                    "https://musicbrainz.org/ws/2/artist?fmt=json&limit=1&query={}",
                    encode(&artist)
                ),
                method: "GET".into(),
                body: None,
                content_type: None,
            }),
            None => say("Belum ada lagu"),
        },
        _ if found.id.is_empty() => say("Cari artisnya dulu"),
        "open" => one(Action::OpenLink {
            url: format!("https://musicbrainz.org/artist/{}", found.id),
        }),
        "save" => one(Action::SaveFile {
            name: "info-artis.txt".into(),
            content: found.text,
        }),
        _ => Reply::default(),
    }
}

/// "A, B & C" is three artists; the first is the one to look up.
fn first_artist(names: &str) -> String {
    names
        .split([',', '&'])
        .next()
        .unwrap_or("")
        .trim()
        .to_string()
}

fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'.' | b'_' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[derive(Deserialize)]
struct Answer {
    artists: Vec<Artist>,
}

#[derive(Deserialize)]
#[serde(default, rename_all = "kebab-case")]
#[derive(Default)]
struct Artist {
    id: String,
    name: String,
    #[serde(rename = "type")]
    kind: String,
    country: String,
    disambiguation: String,
    life_span: Span,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Span {
    begin: Option<String>,
    end: Option<String>,
}

fn answer(status: u16, body: &str) -> Reply {
    if status != 200 {
        return say(format!("MusicBrainz tidak menjawab ({status})"));
    }
    let Some(a) = serde_json::from_str::<Answer>(body)
        .ok()
        .and_then(|x| x.artists.into_iter().next())
    else {
        return say("Artis tidak ditemukan");
    };
    let years = match (&a.life_span.begin, &a.life_span.end) {
        (Some(from), Some(to)) => format!("{from} sampai {to}"),
        (Some(from), None) => format!("sejak {from}"),
        _ => String::new(),
    };
    let text = [a.name.clone(), a.kind, a.country, years, a.disambiguation]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
    let kept = serde_json::to_string(&Found {
        id: a.id,
        text: text.clone(),
    })
    .ok();
    Reply {
        state: kept,
        ..say(text)
    }
}

export_plugin!(ArtistInfo);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_asks_for_the_first_artist_and_reads_the_answer() {
        let track = Track {
            artist: "Sigur Rós & Jónsi".into(),
            ..Track::default()
        };
        let asked = ArtistInfo::handle(
            Event::Run {
                command: "find".into(),
                track: Some(track),
            },
            "",
        );
        assert!(
            matches!(&asked.actions[..], [Action::Fetch { url, .. }] if url.ends_with("query=Sigur%20R%C3%B3s"))
        );
        let body = r#"{"artists":[{"id":"x1","name":"Sigur Rós","type":"Group","country":"IS","life-span":{"begin":"1994"}}]}"#;
        let got = ArtistInfo::handle(
            Event::Fetched {
                id: "artist".into(),
                status: 200,
                body: body.into(),
            },
            "",
        );
        assert!(
            matches!(&got.actions[..], [Action::Toast { message }] if message == "Sigur Rós · Group · IS · sejak 1994")
        );
        let open = ArtistInfo::handle(
            Event::Run {
                command: "open".into(),
                track: None,
            },
            &got.state.unwrap(),
        );
        assert!(
            matches!(&open.actions[..], [Action::OpenLink { url }] if url.ends_with("/artist/x1"))
        );
    }
}
