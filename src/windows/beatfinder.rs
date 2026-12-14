use gpui_kit::*;
use gpui_kit::component::ActiveTheme;
use crate::layouts::{top_bar::TopBar};
use crate::layouts::beat_view::BeatView;

pub(crate) struct BeatFinder {
    focus_handle: FocusHandle,
    top_bar: Entity<TopBar>,
    beat_view: Entity<BeatView>
}

impl BeatFinder {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let top_bar = cx.new(|cx| TopBar::new(window, cx));
        let beat_view = cx.new(|cx| BeatView::new(top_bar.clone(), cx));
        Self {
            focus_handle: cx.focus_handle(),
            top_bar,
            beat_view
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
    }
}