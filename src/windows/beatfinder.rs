use gpui_kit::*;
use gpui_kit::component::ActiveTheme;
use crate::layouts::{top_bar::TopBar};
use crate::layouts::beat_view::BeatView;
use crate::layouts::bottom_bar::BottomBar;
use crate::state::player_state::PlayerState;

pub(crate) struct BeatFinder {
    // Helpers
    focus_handle: FocusHandle,
    // Layouts
    top_bar: Entity<TopBar>,
    beat_view: Entity<BeatView>,
    bottom_bar: Entity<BottomBar>,
    // State
    player: Entity<PlayerState>
}

impl BeatFinder {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let top_bar = cx.new(|cx| TopBar::new(window, cx));

        let player = cx.new(|_| PlayerState::new());

        let beat_view = cx.new(|cx| BeatView::new(top_bar.clone(), player.clone(), cx));
        let bottom_bar = cx.new(|cx| BottomBar::new(player.clone(), cx));

        Self {
            focus_handle: cx.focus_handle(),
            top_bar,
            beat_view,
            bottom_bar,
            player
        }
    }
}

impl Render for BeatFinder {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().id("beatfinder-root")
            .track_focus(&self.focus_handle)
            .bg(cx.theme().background)
            .flex()
            .flex_col()
            .size_full()
            .child(self.top_bar.clone())
            .child(self.beat_view.clone())
            .child(self.bottom_bar.clone())
    }
}