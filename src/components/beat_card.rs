use gpui_kit::prelude::FluentBuilder;
use std::rc::Rc;
use std::time::Duration;
use gpui_kit::*;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, Icon, IconName, Sizable};
use crate::backend::types::Beat;

type PlayCallback = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

#[derive(IntoElement)]
pub(crate) struct BeatCard {
    beat: Beat,
    is_playing: bool,
    on_play: Option<PlayCallback>
}

impl BeatCard {
    pub(crate) fn new(beat: Beat) -> Self {
        Self {
            beat,
            is_playing: false,
            on_play: None
        }
    }

    pub(crate) fn playing(mut self, is_playing: bool) -> Self {
        self.is_playing = is_playing;
        self
    }

    pub(crate) fn on_play(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static
    ) -> Self {
        self.on_play = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for BeatCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let beat_id = self.beat.id;
        let is_playing = self.is_playing;

        let play_icon = if is_playing {
            IconName::Pause
        } else {
            IconName::Play
        };

        let mut play_button = Button::new(("beat-play-btn", beat_id))
            .icon(Icon::new(play_icon).small())
            .small();

        if is_playing {
            play_button = play_button.primary();
        } else {
            play_button = play_button.ghost();
        }

        if let Some(on_play) = self.on_play {
            play_button = play_button.on_click(move |event, window, cx| {
                on_play(event, window, cx);
            });
        }

        // Animation for the status
        let status_indicator = div()
            .size(px(8.0))
            .rounded_full()
            .map(|el| {
                if is_playing {
                    el.bg(cx.theme().primary)
                        .with_animation(
                            ("beat-playing-pulse", beat_id),
                            Animation::new(Duration::from_millis(900)).repeat(),
                            |el, delta| {
                                let wave = (delta * std::f32::consts::PI).sin();
                                el.opacity(0.35 + 0.65 * wave)
                            },
                        )
                        .into_any_element()
                } else {
                    el.into_any_element()
                }
            });

        div()
            .w(px(240.0))
            .h(px(240.0))
            .p_4()
            .rounded(cx.theme().radius)
            .border_1()
            .border_color(if is_playing {
                cx.theme().primary
            } else {
                cx.theme().border
            })
            .bg(cx.theme().secondary)
            .flex()
            .flex_col()
            .gap_3()
            // Top row: Title + animated playing dot
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(cx.theme().foreground)
                            .truncate()
                            .child(self.beat.title)
                    )
                    .child(status_indicator)
            )
            //Bottom row: Metadata + Play button
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child(format!("{}", self.beat.genere))
                    )
                    .child(play_button)
            )
    }
}