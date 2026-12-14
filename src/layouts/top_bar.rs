use gpui_kit::*;
use gpui_kit::component::{input::{Input, InputState, InputEvent}, Icon, IconName, Sizable, select::{SearchableVec, Select, SelectEvent, SelectState}, ActiveTheme};
use crate::components::assets::long_logo::long_logo;
use crate::config::defaults::SEARCH_DEBOUNCE;
use crate::styling::classes::h_stack;

pub(crate) enum TopBarEvent {
    FiltersChanged
}

pub(crate) struct TopBar {
    search_input: Entity<InputState>,
    genere_select: Entity<SelectState<SearchableVec<SharedString>>>,
    debounce_task: Option<Task<()>>,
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
                match event {
                    InputEvent::Change => {
                        if state.read(cx).value().is_empty() {
                            this.emit_immediately(cx);
                        } else {
                            this.schedule_search(cx);
                        }
                    }
                    InputEvent::PressEnter { .. } => this.emit_immediately(cx),
                    _ => {}
                }
            }),
            cx.subscribe_in(&genere_select, window, |this, _select, event, _window, cx| {
                if matches!(event, SelectEvent::Confirm(_)) {
                    cx.emit(TopBarEvent::FiltersChanged);
                }
            })
        ];

        Self {
            search_input,
            genere_select,
            debounce_task: None,
            _subscriptions
        }
    }

    pub(crate) fn query(&self, cx: &App) -> SharedString {
        self.search_input.read(cx).value()
    }

    pub(crate) fn genere(&self, cx: &App) -> Option<SharedString> {
        self.genere_select.read(cx).selected_value().cloned()
    }

    fn schedule_search(&mut self, cx: &mut Context<Self>) {
        self.debounce_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SEARCH_DEBOUNCE).await;

            let _ = this.update(cx, |this, cx| {
                this.debounce_task = None;
                cx.emit(TopBarEvent::FiltersChanged);
            });
        }));
    }

    fn emit_immediately(&mut self, cx: &mut Context<Self>) {
        self.debounce_task = None;
        cx.emit(TopBarEvent::FiltersChanged);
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