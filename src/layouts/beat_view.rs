use gpui_kit::*;
use crate::backend::types::Beat;
use crate::components::beat_card::BeatCard;
use crate::layouts::top_bar::{TopBar, TopBarEvent};
use crate::state::player_state::PlayerState;

pub(crate) struct BeatView {
    top_bar: Entity<TopBar>,
    beats: Vec<Beat>,
    filtered: Vec<Beat>,
    player: Entity<PlayerState>,
    _subscriptions: Vec<Subscription>
}

impl BeatView {
    pub(crate) fn new(top_bar: Entity<TopBar>,
                      player: Entity<PlayerState>,
                      cx: &mut Context<Self>
    ) -> Self {
        // Placeholder catalog
        let beats = vec![
            Beat { id: 1, title: "Midnight Moon".into(), genere: "Pop".into() },
            Beat { id: 2, title: "Concrete Rain".into(), genere: "Trap".into() },
            Beat { id: 3, title: "Dusty Tape".into(), genere: "R&B".into() },
        ];

        let _subscriptions = vec![
            cx.subscribe(&top_bar, |this, top_bar, event: &TopBarEvent, cx| {
                match event {
                    TopBarEvent::FiltersChanged => {
                        let bar = top_bar.read(cx);
                        this.apply_filters(bar.query(cx), bar.genere(cx));
                        cx.notify();
                    },
                }
            }),
            // Re-render when playback changes from any component
            cx.observe(&player, |_this, _player, cx| {
                cx.notify();
            })
        ];


        Self{
            top_bar,
            filtered: beats.clone(),
            beats,
            player,
            _subscriptions
        }
    }

    fn apply_filters(&mut self, query: SharedString, _genere: Option<SharedString>) {
        let q = query.to_lowercase();
        self.filtered = self.beats.iter()
            .filter(|beat| {
                //let matches_genere = genere .as_ref() .is_none_or(|g| beat.genre.eq_ignore_ascii_case(g));
                let matches_query = q.is_empty() || beat.title.to_lowercase().contains(&q);
                matches_query // && matches_genere
            }).cloned().collect();
    }
}

impl Render for BeatView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let player_ref = self.player.read(cx);

        div()
            .flex_1()
            .size_full()
            .p_6()
            .flex()
            .flex_wrap()
            .gap_4()
            .children(self.filtered.iter().cloned().map(|beat| {
                let is_playing = player_ref.is_playing_beat(beat.id);
                let beat_for_click = beat.clone();

                BeatCard::new(beat.clone())
                    .playing(is_playing)
                    .on_play(cx.listener(move |this, _event, _window, cx| {
                        let beat = beat_for_click.clone();
                        this.player.update(cx, |player, cx| {
                            player.toggle_beat(beat, cx);
                        })
                    }))
            }))
    }
}