use std::{
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use gpui::{App, Context, IntoElement, Render, Task, Window};
use serde::Deserialize;
use ui::{Tooltip, prelude::*};
use util::ResultExt as _;
use uuid::Uuid;

#[derive(Deserialize, PartialEq)]
struct Playback {
    title: String,
    artist: String,
    playing: bool,
    updated: u64,
}

pub(super) struct ZetxLink {
    state: Option<Playback>,
    directory: Option<PathBuf>,
    _poll: Task<()>,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_millis() as u64)
}

fn read_state(directory: &Path) -> Option<Playback> {
    let file = directory.join("state.json");
    if std::fs::metadata(&file).ok()?.len() > 4096 {
        return None;
    }
    let state: Playback = serde_json::from_slice(&std::fs::read(file).ok()?).log_err()?;
    (now_ms().abs_diff(state.updated) < 5000).then_some(state)
}

fn send(directory: &Path, action: &str) -> std::io::Result<()> {
    let name = format!("cmd-{}-{}", now_ms(), Uuid::new_v4());
    let pending = directory.join(format!("{name}.tmp"));
    std::fs::write(&pending, action)?;
    std::fs::rename(pending, directory.join(format!("{name}.json")))
}

impl ZetxLink {
    pub(super) fn new(cx: &mut Context<Self>) -> Self {
        let directory = std::env::var_os("LOCALAPPDATA")
            .map(|root| PathBuf::from(root).join("Zetsux").join("ZetX Link"));
        let poll = directory.clone().map_or_else(
            || Task::ready(()),
            |directory| {
                let executor = cx.background_executor().clone();
                cx.spawn(async move |view, cx| {
                    loop {
                        let directory = directory.clone();
                        let state = executor.spawn(async move { read_state(&directory) }).await;
                        if view
                            .update(cx, |view, cx| {
                                if view
                                    .state
                                    .as_ref()
                                    .map(|s| (&s.title, &s.artist, s.playing))
                                    != state.as_ref().map(|s| (&s.title, &s.artist, s.playing))
                                {
                                    view.state = state;
                                    cx.notify();
                                }
                            })
                            .is_err()
                        {
                            break;
                        }
                        executor.timer(Duration::from_millis(750)).await;
                    }
                })
            },
        );
        Self {
            state: None,
            directory,
            _poll: poll,
        }
    }
}

impl Render for ZetxLink {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w_full()
            .children(
                self.state
                    .as_ref()
                    .zip(self.directory.as_ref())
                    .map(|(state, directory)| {
                        let title = if state.artist.is_empty() {
                            state.title.clone()
                        } else {
                            format!("{} · {}", state.title, state.artist)
                        };
                        h_flex()
                            .w_full()
                            .px_2()
                            .gap_1()
                            .bg(cx.theme().colors().status_bar_background)
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .child(Label::new(title).size(LabelSize::Small).truncate()),
                            )
                            .children(
                                [
                                    ("prev", "Previous"),
                                    ("toggle", if state.playing { "Pause" } else { "Play" }),
                                    ("next", "Next"),
                                    ("back", "−10s"),
                                    ("forward", "+10s"),
                                    ("volume-down", "Vol −"),
                                    ("volume-up", "Vol +"),
                                    ("mute", "Mute"),
                                ]
                                .into_iter()
                                .map(|(action, label)| {
                                    let directory = directory.clone();
                                    Button::new(action, label)
                                        .label_size(LabelSize::Small)
                                        .tooltip(Tooltip::text(label))
                                        .on_click(move |_, _, cx: &mut App| {
                                            let directory = directory.clone();
                                            cx.background_executor()
                                                .spawn(async move {
                                                    send(&directory, action).log_err();
                                                })
                                                .detach();
                                        })
                                }),
                            )
                    }),
            )
    }
}
