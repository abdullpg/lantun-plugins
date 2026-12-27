//! Opens a search for the song playing: its chords, what its words mean, or its page on Genius.
//! The app shows the whole address and asks before anything opens.

use lantun_plugin_api::{export_plugin, Action, Command, Event, Plugin, Reply, Track};

/// Command id, its title in the palette, and the address the words are added to.
const SEARCHES: [(&str, &str, &str); 3] = [
    (
        "chord",
        "Cari chord lagu ini",
        "https://www.google.com/search?q=chord+",
    ),
    (
        "arti",
        "Cari arti lirik lagu ini",
        "https://www.google.com/search?q=arti+lirik+",
    ),
    (
        "genius",
        "Cari lagu ini di Genius",
        "https://genius.com/search?q=",
    ),
];

pub struct CariLagu;

impl Plugin for CariLagu {
    fn handle(event: Event, _state: &str) -> Reply {
        match event {
            Event::Load => Reply {
                commands: SEARCHES
                    .map(|s| Command {
                        id: s.0.into(),
                        title: s.1.into(),
                    })
                    .into(),
                ..Reply::default()
            },
            Event::Run { command, track } => {
                let Some(base) = SEARCHES.iter().find(|s| s.0 == command).map(|s| s.2) else {
                    return Reply::default();
                };
                let action = match track {
                    Some(t) => Action::OpenLink {
                        url: format!("{base}{}", encode(&words(&t))),
                    },
                    None => Action::Toast {
                        message: "Belum ada lagu".into(),
                    },
                };
                Reply {
                    actions: vec![action],
                    ..Reply::default()
                }
            }
            _ => Reply::default(),
        }
    }
}

/// The title without "(Official Video)" and the like, then the first artist.
fn words(t: &Track) -> String {
    let title = t.title.split(['(', '[']).next().unwrap_or("").trim();
    let title = if title.is_empty() {
        t.title.trim()
    } else {
        title
    };
    let artist = t.artist.split([',', '&']).next().unwrap_or("").trim();
    format!("{title} {artist}").trim().to_string()
}

fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'.' | b'_' => (b as char).to_string(),
            b' ' => "+".into(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

export_plugin!(CariLagu);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_search_is_for_the_song_and_not_its_video_label() {
        let track = Track {
            title: "Sorai (Official Video)".into(),
            artist: "Nadin & Teman".into(),
            ..Track::default()
        };
        let got = CariLagu::handle(
            Event::Run {
                command: "chord".into(),
                track: Some(track),
            },
            "",
        );
        assert!(
            matches!(&got.actions[..], [Action::OpenLink { url }] if url.ends_with("q=chord+Sorai+Nadin"))
        );
    }
}
