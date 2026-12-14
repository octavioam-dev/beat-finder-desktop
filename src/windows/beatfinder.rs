use gpui_kit::*;
use gpui_kit::component::ActiveTheme;
use crate::layouts::{top_bar::TopBar};

pub(crate) struct BeatFinder {
    focus_handle: FocusHandle,
    top_bar: Entity<TopBar>
}

impl BeatFinder {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        //let top_bar = cx.new(|cx| TopBar::new(window, cx));
        Self {
            focus_handle: cx.focus_handle(),
            top_bar: cx.new(|cx| TopBar::new(window, cx))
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
    }
}