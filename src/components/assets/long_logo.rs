use crate::components::elements::svg_stack::*;
use gpui_kit::component::ActiveTheme;
use gpui_kit::*;
use crate::asset;

pub(crate) fn long_logo(cx: &App) -> impl IntoElement {
    svg_stack(192.0, 24.0)
        .layer(asset!("/logos/long_logo/bottom.svg"), cx.theme().secondary)
        .layer(asset!("/logos/long_logo/middle.svg"), cx.theme().border)
        .layer(asset!("/logos/long_logo/top.svg"), cx.theme().foreground)
}