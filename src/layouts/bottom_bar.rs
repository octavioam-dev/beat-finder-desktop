use gpui_kit::*;
use gpui_kit::component::{ActiveTheme, Disableable, Icon, IconName, Sizable};
use gpui_kit::component::button::{Button, ButtonVariants};
use crate::state::player_state::PlayerState;
use crate::styling::classes::h_stack;

pub(crate) struct BottomBar {
    player: Entity<PlayerState>,
    _subscription: Subscription
}

impl BottomBar {
    pub(crate) fn new(player: Entity<PlayerState>, cx: &mut Context<Self>) -> Self {
        let _subscription = cx.observe(&player, |_this, _player, cx| {
            cx.notify();
        });

        Self {
            player,
            _subscription
        }
    }
}

impl Render for BottomBar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (current_beat, is_playing) = {
            let player = self.player.read(cx);
            (player.current_beat().cloned(), player.is_playing())
        };

        let has_beat = current_beat.is_some();

        let play_icon = if is_playing {
            IconName::Pause
        } else {
            IconName::Play
        };

        let track_info = if let Some(beat) = current_beat {
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(cx.theme().foreground)
                        .child(beat.title)
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(beat.genere)
                )
                .into_any_element()
        } else {
            div()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child("No beat selected")
                .into_any_element()
        };

        let play_button = Button::new("bottom-bar-play-btn")
            .icon(Icon::new(play_icon).small())
            .primary()
            .disabled(!has_beat)
            .on_click(cx.listener(|this, _event, _window, cx| {
                this.player.update(cx, |player, cx| {
                    player.toggle_play_pause(cx);
                })
            }));

        h_stack()
            .h(px(56.0))
            .w_full()
            .px_4()
            .justify_between()
            .border_t_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().secondary)
            .child(track_info)
            .child(play_button)
    }
}