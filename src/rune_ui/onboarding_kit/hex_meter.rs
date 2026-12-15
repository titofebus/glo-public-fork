//! The Gloam mark in the onboarding progress, permissions, and finish views.

use rune::{El, el, icon};

use super::super::{controls::Paint, glo_icons::MARK, glo_mascot::mark};

pub(crate) fn hex_meter(p: Paint, key: &str, size: f32, progress: f32, _closed: f32) -> El {
    let progress = progress.clamp(0.0, 1.0);
    el().key(key)
        .size(size, size)
        .label(format!("{}%", (progress * 100.0).round()))
        .child(mark(p, size).opacity(0.55 + 0.45 * progress))
}

/// Original cue timings for the finish page. The mark and chime share the sequence.
pub(crate) const BUILD_AT: [f64; 3] = [0.0, 0.15, 0.30];
pub(crate) const BUILD_SECS: f64 = 0.84;

pub(super) fn brand_logo(
    p: Paint,
    key: &str,
    size: f32,
    age: f64,
    reduced: bool,
    handed: bool,
) -> El {
    let opacity = if reduced || handed {
        1.0
    } else {
        (age / BUILD_SECS).clamp(0.0, 1.0) as f32
    };
    el().key(key).size(size + 24.0, size + 24.0).center().child(
        icon(&MARK, size)
            .color(p.text())
            .opacity(opacity)
            .a11y_hidden(),
    )
}
