//! Halo. Every event comes in here; answer with what you want done. What has to be remembered
//! goes in `Reply::state` and comes back with the next event.

use lantun_plugin_api::{export_plugin, Action, Command, Event, Plugin, Reply, Widget};

pub struct Halo;

impl Plugin for Halo {
    fn handle(event: Event, state: &str) -> Reply {
        let mut loud = state == "on";
        let mut reply = match event {
            Event::Load => Reply {
                commands: vec![Command {
                    id: "hello".into(),
                    title: "Halo: sapa".into(),
                }],
                ..Reply::default()
            },
            Event::Run { command, track } if command == "hello" => {
                let title = track
                    .map(|t| t.title)
                    .unwrap_or_else(|| "tidak ada lagu".into());
                let message = if loud { title.to_uppercase() } else { title };
                Reply {
                    actions: vec![Action::Toast { message }],
                    ..Reply::default()
                }
            }
            Event::Panel { .. } => panel(loud),
            Event::Input { id, value, .. } if id == "loud" => {
                loud = value == "true";
                panel(loud)
            }
            _ => Reply::default(),
        };
        reply.state = Some(if loud { "on" } else { "off" }.into());
        reply
    }
}

fn panel(loud: bool) -> Reply {
    Reply {
        panel: Some(vec![Widget::Toggle {
            id: "loud".into(),
            label: "HURUF BESAR".into(),
            on: loud,
        }]),
        ..Reply::default()
    }
}

export_plugin!(Halo);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_switch_is_remembered() {
        let flip = Event::Input {
            id: "loud".into(),
            value: "true".into(),
            track: None,
        };
        assert_eq!(Halo::handle(flip, "").state.as_deref(), Some("on"));
    }
}
