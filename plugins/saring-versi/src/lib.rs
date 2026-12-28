//! Skips the versions of a song you did not ask for. The title is all there is to go on, so each
//! kind is a few words looked for in it.

use std::collections::BTreeSet;

use lantun_plugin_api::{export_plugin, Action, Command, Event, Plugin, Reply, Widget};
use serde::{Deserialize, Serialize};

/// Id, label, the words that give it away, on from the start.
const KINDS: [(&str, &str, &[&str], bool); 10] = [
    (
        "cepat",
        "Sped up dan nightcore",
        &["sped up", "speed up", "nightcore"],
        true,
    ),
    ("lambat", "Slowed", &["slowed"], true),
    ("8d", "8D audio", &["8d audio", "(8d", "[8d"], true),
    // A bare "live" is in too many titles ("Live and Let Die").
    (
        "live",
        "Rekaman live",
        &["(live", "[live", "- live", "live at ", "live version"],
        false,
    ),
    (
        "karaoke",
        "Karaoke dan instrumental",
        &["karaoke", "instrumental"],
        false,
    ),
    ("remix", "Remix", &["remix"], false),
    // A bare "cover" is a word songs use for other things.
    (
        "cover",
        "Cover",
        &["(cover", "[cover", "- cover", "cover by", "cover version"],
        false,
    ),
    (
        "bass",
        "Bass boosted dan reverb",
        &["bass boost", "full bass", "reverb"],
        false,
    ),
    (
        "dj",
        "DJ dan versi TikTok",
        &[
            "dj remix",
            "dj tiktok",
            "versi tiktok",
            "tiktok version",
            "jedag jedug",
        ],
        false,
    ),
    (
        "panjang",
        "Diulang berjam-jam",
        &["1 hour", "1 jam", "10 hours"],
        false,
    ),
];

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    on: BTreeSet<String>,
    /// How many songs have been skipped, for the panel.
    skipped: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            on: KINDS
                .iter()
                .filter(|k| k.3)
                .map(|k| k.0.to_string())
                .collect(),
            skipped: 0,
        }
    }
}

pub struct SaringVersi;

impl Plugin for SaringVersi {
    fn handle(event: Event, state: &str) -> Reply {
        let mut s: Settings = serde_json::from_str(state).unwrap_or_default();
        let mut reply = match event {
            Event::Load => Reply {
                commands: vec![Command {
                    id: "atur".into(),
                    title: "Saring Versi: atur".into(),
                }],
                ..Reply::default()
            },
            Event::Run { command, .. } if command == "atur" => Reply {
                actions: vec![Action::OpenPanel],
                ..Reply::default()
            },
            Event::TrackChanged { track } if unwanted(&s, &track.title) => {
                s.skipped = s.skipped.saturating_add(1);
                Reply {
                    actions: vec![
                        Action::Toast {
                            message: format!("Dilewati: {}", track.title),
                        },
                        Action::Skip,
                    ],
                    ..Reply::default()
                }
            }
            Event::Panel { .. } => panel(&s),
            Event::Input { id, value, .. } => {
                if value == "true" {
                    s.on.insert(id);
                } else {
                    s.on.remove(&id);
                }
                panel(&s)
            }
            _ => Reply::default(),
        };
        reply.state = serde_json::to_string(&s).ok();
        reply
    }
}

fn unwanted(s: &Settings, title: &str) -> bool {
    let title = title.to_lowercase();
    KINDS
        .iter()
        .filter(|k| s.on.contains(k.0))
        .any(|k| k.2.iter().any(|w| title.contains(w)))
}

fn panel(s: &Settings) -> Reply {
    let mut rows = vec![Widget::Heading {
        text: "Lewati lagu kalau judulnya menyebut".into(),
    }];
    rows.extend(KINDS.iter().map(|k| Widget::Toggle {
        id: k.0.into(),
        label: k.1.into(),
        on: s.on.contains(k.0),
    }));
    rows.push(Widget::Divider);
    rows.push(Widget::Text {
        text: format!("Sudah dilewati: {} lagu", s.skipped),
    });
    Reply {
        panel: Some(rows),
        ..Reply::default()
    }
}

export_plugin!(SaringVersi);

#[cfg(test)]
mod tests {
    use super::*;
    use lantun_plugin_api::Track;

    fn skips(title: &str, state: &str) -> bool {
        let track = Track {
            title: title.into(),
            ..Track::default()
        };
        SaringVersi::handle(Event::TrackChanged { track }, state)
            .actions
            .contains(&Action::Skip)
    }

    #[test]
    fn what_is_switched_on_is_skipped_and_nothing_else() {
        assert!(skips("Halu (Sped Up)", ""));
        assert!(!skips("Live and Let Die", ""));
        assert!(!skips("Sorai (Live at Jakarta)", ""));
        let on = Event::Input {
            id: "live".into(),
            value: "true".into(),
            track: None,
        };
        let kept = SaringVersi::handle(on, "").state.unwrap();
        assert!(skips("Sorai (Live at Jakarta)", &kept));
        assert!(!skips("Live and Let Die", &kept));
    }

    #[test]
    fn new_kinds_start_off_and_skips_are_counted() {
        assert!(!skips("Sorai (Cover)", ""));
        assert!(!skips("Halu (Bass Boosted)", ""));
        let track = Track {
            title: "Halu (Sped Up)".into(),
            ..Track::default()
        };
        let kept = SaringVersi::handle(Event::TrackChanged { track }, "").state;
        assert!(kept.unwrap().contains("\"skipped\":1"));
    }
}
