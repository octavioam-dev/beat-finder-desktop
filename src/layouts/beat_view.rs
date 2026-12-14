use gpui_kit::*;
use gpui_kit::component::label::Label;
use crate::layouts::top_bar::{TopBar, TopBarEvent};

pub(crate) struct BeatView {
    top_bar: Entity<TopBar>,
    beats: Vec<String>, // Change later to an actual beat struct
    filtered: Vec<String>,
    _subscription: Subscription
}

impl BeatView {
    pub(crate) fn new(top_bar: Entity<TopBar>, cx: &mut Context<Self>) -> Self {
        // Placeholder catalog
        let beats = vec!["Midnight 808".into(), "Concrete Rain".into(), "Dusty Tape".into()];

        let _subscription = cx.subscribe(&top_bar, |this, top_bar, event: &TopBarEvent, cx| {
            match event {
                TopBarEvent::FiltersChanged => {
                    let bar = top_bar.read(cx);
                    this.apply_filters(bar.query(cx), bar.genere(cx));
                    cx.notify();
                },
            }
        });


        Self{
            top_bar,
            filtered: beats.clone(),
            beats,
            _subscription
        }
    }

    fn apply_filters(&mut self, query: SharedString, genere: Option<SharedString>) {
        let q = query.to_lowercase();
        self.filtered = self.beats.iter()
            .filter(|beat| {
                //let matches_genere = genere .as_ref() .is_none_or(|g| beat.genre.eq_ignore_ascii_case(g));
                let matches_query = q.is_empty() || beat.to_lowercase().contains(&q);
                matches_query // && matches_genere
            }).cloned().collect();
    }
}

impl Render for BeatView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex_1()
            .size_full()
            .p_6()
            .flex()
            .flex_wrap()
            .gap_4()
            .children(self.filtered.iter().cloned().map(Label::new))
    }
}