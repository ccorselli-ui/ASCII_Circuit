//! Two interface languages: German (default) and English.

use std::sync::atomic::{AtomicBool, Ordering};

static GERMAN: AtomicBool = AtomicBool::new(true);

pub fn set_german(on: bool) {
    GERMAN.store(on, Ordering::Relaxed);
}

pub fn is_german() -> bool {
    GERMAN.load(Ordering::Relaxed)
}

/// Picks the German or English text.
pub fn tr(de: &'static str, en: &'static str) -> &'static str {
    if is_german() {
        de
    } else {
        en
    }
}
