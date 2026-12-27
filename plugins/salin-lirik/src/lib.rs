//! Copies the words of the song playing. The app hands the lines over when it shows them, so the
//! lyrics have to have been opened once for this song.

use lantun_plugin_api::{export_plugin, Action, Command, Event, Plugin, Reply};
use serde::{Deserialize, Serialize};

/// The app keeps 8 KB of state; this leaves room for the rest of the JSON around the text.
const MOST: usize = 6 * 1024;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    id: String,
    text: String,
}

pub struct SalinLirik;

impl Plugin for SalinLirik {
    fn handle(event: Event, state: &str) -> Reply {
        match event {
            Event::Load => Reply {
                commands: vec![Command {
                    id: "salin".into(),
                    title: "Salin lirik lagu ini".into(),
                }],
                ..Reply::default()
            },
            Event::Lyrics { track, lines } => Reply {
                state: serde_json::to_string(&Kept {
                    id: track.id,
                    text: joined(&lines),
                })
                .ok(),
                ..Reply::default()
            },
            Event::Run {
                command,
                track: Some(t),
            } if command == "salin" => {
                let kept: Kept = serde_json::from_str(state).unwrap_or_default();
                if kept.id != t.id || kept.text.is_empty() {
                    return say("Buka lirik lagu ini dulu, lalu coba lagi");
                }
                Reply {
                    actions: vec![
                        Action::Copy {
                            text: format!("{} - {}\n\n{}", t.title, t.artist, kept.text),
                        },
                        Action::Toast {
                            message: "Lirik disalin".into(),
                        },
                    ],
                    ..Reply::default()
                }
            }
            Event::Run { .. } => say("Belum ada lagu"),
            _ => Reply::default(),
        }
    }
}

fn say(message: &str) -> Reply {
    Reply {
        actions: vec![Action::Toast {
            message: message.into(),
        }],
        ..Reply::default()
    }
}

/// One line each, the music marks left out, cut at a line's end when the song is very long.
fn joined(lines: &[String]) -> String {
    let mut text = String::new();
    for line in lines.iter().map(|l| l.trim()).filter(|l| *l != "♪") {
        if text.len() + line.len() > MOST {
            text.push('…');
            break;
        }
        text.push_str(line);
        text.push('\n');
    }
    text.trim().to_string()
}

export_plugin!(SalinLirik);

#[cfg(test)]
mod tests {
    use super::*;
    use lantun_plugin_api::Track;

    fn track(id: &str) -> Track {
        Track {
            id: id.into(),
            title: "Sorai".into(),
            artist: "Nadin".into(),
            ..Track::default()
        }
    }

    #[test]
    fn only_the_song_that_is_playing_is_copied() {
        let lines = vec!["satu".into(), "♪".into(), "dua".into()];
        let kept = SalinLirik::handle(
            Event::Lyrics {
                track: track("a"),
                lines,
            },
            "",
        )
        .state
        .unwrap();
        let run = |id| Event::Run {
            command: "salin".into(),
            track: Some(track(id)),
        };
        let got = SalinLirik::handle(run("a"), &kept);
        assert!(
            matches!(&got.actions[..], [Action::Copy { text }, _] if text == "Sorai - Nadin\n\nsatu\ndua")
        );
        assert!(matches!(
            &SalinLirik::handle(run("b"), &kept).actions[..],
            [Action::Toast { .. }]
        ));
    }

    #[test]
    fn a_very_long_song_still_fits_what_the_app_keeps() {
        let lines = vec!["kata ".repeat(10); 400];
        let kept = SalinLirik::handle(
            Event::Lyrics {
                track: track("a"),
                lines,
            },
            "",
        )
        .state
        .unwrap();
        assert!(kept.len() <= 8 * 1024);
    }
}
