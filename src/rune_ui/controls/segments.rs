//! Filled Gloam editor tabs and segmented controls on Rune's shared input model.

use rune::{El, Tx, el, row, text};
use rune_kit::headless::{Acts, Segmented, SegmentedItem};

use super::{Paint, Ui};
use crate::rune_ui::glo_theme;

/// A few exclusive choices: equal segments sized for the longest label.
pub(in crate::rune_ui) fn segmented(
    p: Paint,
    key: &str,
    labels: &[&str],
    selected: usize,
    pick: impl Fn(&mut Ui, usize) + Clone + 'static,
) -> El {
    let choices = labels.iter().map(|label| (*label, None));
    filled_switch(
        p,
        row().key(key),
        choices,
        Some(selected),
        36.0,
        move |ui, index, _| pick(ui, index),
    )
    .build()
}

/// A view switch using Gloam's editor header tab strip.
pub(in crate::rune_ui) fn segmented_tx(
    p: Paint,
    key: &str,
    labels: &[&str],
    selected: usize,
    pick: impl Fn(&mut Ui, usize, &mut Tx) + Clone + 'static,
) -> El {
    let choices = labels.iter().map(|label| (*label, None));
    filled_switch(p, row().key(key), choices, Some(selected), 40.0, pick)
        .as_tabs()
        .build()
}

/// The same segmented styling in a shorter row for floating panels.
#[cfg(all(hex_capture, target_os = "macos"))]
pub(in crate::rune_ui) fn compact_segmented<'a, S: 'static>(
    p: Paint,
    track: El,
    choices: impl ExactSizeIterator<Item = (&'a str, Option<&'a str>)>,
    selected: Option<usize>,
    pick: impl Fn(&mut S, usize, &mut Tx) + Clone + 'static,
) -> Segmented {
    filled_switch(p, track, choices, selected, 28.0, pick)
}

fn filled_switch<'a, S: 'static>(
    p: Paint,
    track: El,
    choices: impl ExactSizeIterator<Item = (&'a str, Option<&'a str>)>,
    selected: Option<usize>,
    height: f32,
    pick: impl Fn(&mut S, usize, &mut Tx) + Clone + 'static,
) -> Segmented {
    let c = &p.k.c;
    let inset = 3.0;
    let item_height = height - 2.0 * inset;
    let track = track
        .h(height)
        .padding(inset)
        .center_y()
        .equal_columns(choices.len().max(1))
        .radius(p.k.radius.lg)
        .fill(glo_theme::header_chip(p.k))
        .children(selected.map(|index| {
            el().key("indicator")
                .grid_cell(index)
                .h(item_height)
                .radius(p.k.radius.md)
                .fill(c.bg_contrast)
                .token_motion(p.k.motion.control)
                .a11y_hidden()
        }));
    let items = choices.enumerate().map(|(index, (label, help))| {
        let active = Some(index) == selected;
        let ink = if active {
            glo_theme::primary_ink(p.k)
        } else {
            c.text_base
        };
        let key = format!("segment{index}");
        let mut segment = row()
            .key(&key)
            .grid_cell(index)
            .h(item_height)
            .px(8.0)
            .center()
            .radius(p.k.radius.md)
            .child(
                text(label)
                    .font(if height < 36.0 {
                        p.k.ty.ui_medium
                    } else {
                        p.k.ty.body_medium
                    })
                    .color(ink)
                    .truncate()
                    .a11y_hidden(),
            );
        if !active {
            segment = segment.hover(glo_theme::header_chip_hover(p.k));
        }
        if let Some(help) = help {
            segment = segment.help(help);
        }
        let mut acts = Acts::new();
        let pick = pick.clone();
        acts.press_tx(move |ui: &mut S, tx| pick(ui, index, tx));
        let mut item = SegmentedItem::new(key, label)
            .visual(p.k.focus_ring_state(segment, 2.0, -2.0, false))
            .with_acts(acts);
        if let Some(help) = help {
            item = item.description(help);
        }
        item
    });
    Segmented::new("")
        .selected_opt(selected)
        .container(track)
        .items(items)
}
