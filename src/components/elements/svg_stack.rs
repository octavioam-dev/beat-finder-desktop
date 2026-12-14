use gpui::{div, px, svg, Div, Hsla, IntoElement, ParentElement, Styled};

pub struct SvgStack(Div);

/// Creates a stack of _svg_ elements overlayed on top of one another.
/// `w` and `h` represent the width and height of the svg canvas. Every element needs to share it.
///
/// Use it together with [`SvgStack::layer`] in the following manner:
/// ```ignore
/// svg_stack(192.0, 24.0)
///     .layer(asset!("/logo/bottom.svg"), cx.theme().background)
///     .layer(asset!("/logo/middle.svg"), cx.theme().border)
///     .layer(asset!("/logo/top.svg"), cx.theme().foreground)
/// ```
pub fn svg_stack(w: f32, h: f32) -> SvgStack {
    SvgStack(
        div()
            .relative()
            .w(px(w))
            .h(px(h))
    )
}

impl SvgStack {
    /// Use it with [`svg_stack`] as shown there to create an overlay stack of _svg_'s.
    /// For the asset, use the [`crate::asset!`] macro.
    pub fn layer(mut self, asset: &'static [u8], color:Hsla) -> Self {
        self.0 = self.0.child(
            svg()
                .data(asset)
                .absolute()
                .inset_0()
                .size_full()
                .text_color(color)
        );
        self
    }
}

impl IntoElement for SvgStack {
    type Element  = <Div as IntoElement>::Element;

    fn into_element(self) -> Self::Element {
        self.0.into_element()
    }
}