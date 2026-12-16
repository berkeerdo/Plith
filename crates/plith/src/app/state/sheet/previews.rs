//! The six resting pills the settings window previews.

use plith_core::draw::DisplayList;
use plith_core::pages::idle_pill::{IdleFacts, preview_pill};
use plith_core::settings::IdleLook;
use std::sync::Arc;

/// The six previews of `facts` while the weather switch is `weather`, with no running title
/// scroll: a scrolling title is a live node, which a preview skips, so the title would vanish
/// for the seconds the scroll runs.
pub(super) fn static_previews(facts: &IdleFacts, weather: bool) -> [Arc<DisplayList>; 6] {
    let still = IdleFacts {
        scroll_start: None,
        hint: None,
        brief: None,
        film: None,
        ..facts.clone()
    };
    IdleLook::ALL.map(|look| Arc::new(preview_pill(look, &still, weather)))
}
