use gpui_kit::*;

use gpui_kit::component::{
    label::Label,
};

#[derive(IntoElement)]
pub(crate) struct CountDisplay {
    pub(crate) count: u8,
}

impl RenderOnce for CountDisplay {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        Label::new(format!("More Count: {}", self.count))
            .text_color(rgb(0x84f5c0))
    }
}