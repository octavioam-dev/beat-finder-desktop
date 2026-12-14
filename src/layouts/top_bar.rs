use gpui_kit::*;
use gpui_kit::component::{input::{Input, InputState, InputEvent}, Icon, IconName, Sizable, select::{SearchableVec, Select, SelectEvent, SelectState}, ActiveTheme};
use crate::components::assets::long_logo::long_logo;
use crate::styling::classes::h_stack;

pub(crate) enum TopBarEvent {
    FiltersChanged {
        query: SharedString,
        genere: Option<SharedString>
    }
}

pub(crate) struct TopBar {
    search_input: Entity<InputState>,
    genere_select: Entity<SelectState<SearchableVec<SharedString>>>,
    _subscriptions: Vec<Subscription>
}

impl EventEmitter<TopBarEvent> for TopBar {}

impl TopBar {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Search beats")
        });

        // Will change later, using the DB
        let generes = SearchableVec::new(vec![
            "Trap".into(),
            "Drill".into(),
            "R&B".into(),
            "Pop".into()
        ]);

        // Could remove .searchable(true) for pure dropdown
        let genere_select = cx.new(|cx| SelectState::new(generes, None, window, cx).searchable(true));

        let _subscriptions = vec![
            cx.subscribe_in(&search_input, window, |this, state, event: &InputEvent, _window, cx| {
                if matches!(event, InputEvent::Change) {
                    this.emit_filters(cx);
                }
            }),
            cx.subscribe_in(&genere_select, window, |this, _select, event, _window, cx| {
                if matches!(event, SelectEvent::Confirm(_)) {
                    this.emit_filters(cx);
                }
            })
        ];

        Self {
            search_input,
            genere_select,
            _subscriptions
        }
    }

    fn emit_filters(&mut self, cx: &mut Context<Self>) {
        let query = self.search_input.read(cx).value();
        let genere = self.genere_select.read(cx).selected_value().cloned();

        cx.emit(TopBarEvent::FiltersChanged {query, genere});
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
            .border_color(cx.theme().border)
            // Left Side: App Title
            .child(long_logo(cx))
            // Right side: Search space
            .child(
                h_stack()
                    .gap_2()
                    .child(
                        div().w(px(150.0)).child(
                            Select::new(&self.genere_select)
                                .placeholder("Genere")
                                .cleanable(true)
                        )
                    )
                    .child(
                        div().w(px(220.0)).child(
                            Input::new(&self.search_input)
                                .prefix(Icon::new(IconName::Search).small())
                                .cleanable(true)
                        )
                    )
            )
    }
}