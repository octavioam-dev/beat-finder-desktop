use gpui_kit::*;
use gpui_kit::component::{label::Label, input::{Input, InputState, InputEvent}, Icon, IconName, Sizable};
use crate::components::assets::long_logo::long_logo;
use crate::styling::classes::h_stack;

pub(crate) struct TopBar {
    search_input: Entity<InputState>,
    search_query: String
}

impl TopBar {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Search beats")
        });

        cx.subscribe_in(
            &search_input,
            window,
            |this, state, event: &InputEvent, _window, cx| {
                if let InputEvent::Change = event {
                    this.search_query = state.read(cx).value().to_string();
                    cx.notify();
                }
            }
        ).detach();

        Self {
            search_input,
            search_query: String::new(),
        }
    }
}

impl Render for TopBar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        h_stack()
            .h(px(48.0))
            .w_full()
            .px_4()
            .justify_between()
            .border_b_1()
            .border_color(rgb(0x313244))
            // Left Side: App Title
            .child(
                h_stack()
                    .gap_3()
                    .child(long_logo(cx))
                    // Genere filter here
            )
            // Right side: Search space
            .child(
                h_stack()
                    .gap_2()
                    .child(
                        div()
                            .w(px(260.0))
                            .child(Input::new(&self.search_input)
                                       .prefix(Icon::new(IconName::Search).small())
                                       .cleanable(true),),
                    )
            )
    }
}