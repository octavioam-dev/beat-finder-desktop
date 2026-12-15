use gpui_kit::*;
use crate::backend::types::Beat;

pub(crate) struct PlayerState {
    current_beat: Option<Beat>,
    is_playing: bool
}

impl PlayerState {
    pub(crate) fn new() -> Self {
        Self {
            current_beat: None,
            is_playing: false
        }
    }

    pub(crate) fn toggle_beat(&mut self, beat: Beat, cx: &mut Context<Self>) {
        if self.current_beat.as_ref().map(|b| b.id) == Some(beat.id) {
            self.is_playing = !self.is_playing;
            if self.is_playing {
                // Resume current track in audio engine
            } else {
                // Pause current track in audio engine
            }
        } else {
            // Load and start playing `beat` in audio engine
            self.current_beat = Some(beat);
            self.is_playing = true;
        }
        // Notifies every observing view
        cx.notify();
    }

    pub(crate) fn toggle_play_pause(&mut self, cx: &mut Context<Self>) {
        if self.current_beat.is_some() {
            self.is_playing = !self.is_playing;
            if self.is_playing {
                // Resume audio engine
            } else {
                // Pause audio engine
            }
            cx.notify();
        }
    }

    pub(crate) fn current_beat(&self) -> Option<&Beat> {
        self.current_beat.as_ref()
    }

    pub(crate) fn is_playing_beat(&self, beat_id: u64) -> bool {
        self.is_playing && self.current_beat.as_ref().map(|b| b.id) == Some(beat_id)
    }

    pub(crate) fn is_playing(&self) -> bool {
        self.is_playing
    }
}