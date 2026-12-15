//! Gloam's semantic colors mapped onto the Rune kit. Source: Gloam
//! styles/globals.css at the revision recorded in assets/gloam/README.md.
use std::sync::LazyLock;

use rune::{Color, Shadow};
use rune_kit::{
    BadgeMetrics, CheckboxColors, DialogMetrics, Elevation, Kit, MenuMetrics, Palette,
    PopoverMetrics, PopupBackdrop, PopupRowMetrics, StateColors,
};

use super::glo_icons as icons;

pub(crate) const CREAM: u32 = 0xf0eee6;
pub(crate) const CHARCOAL: u32 = 0x151514;
pub(crate) const DARK_PAGE: u32 = 0x141414;
pub(crate) const WHITE: u32 = 0xfafafa;
pub(crate) const OLIVE: u32 = 0x646e52;
pub(crate) const TERRACOTTA: u32 = 0xd97757;
pub(crate) const TEAL: u32 = 0xbcd1ca;
pub(crate) const TEAL_INK: u32 = 0x3a5f53;
pub(crate) const LAVENDER: u32 = 0xcccadc;
pub(crate) const LAVENDER_INK: u32 = 0x4f4a78;
pub(crate) const RADIUS_SM: f32 = 4.0;
pub(crate) const RADIUS_MD: f32 = 6.0;
pub(crate) const RADIUS_LG: f32 = 8.0;
pub(crate) const RADIUS_XL: f32 = 12.0;
pub(super) const MODAL_RADIUS: f32 = 16.0;

pub(crate) fn kit(dark: bool) -> &'static Kit {
    static LIGHT: LazyLock<Kit> = LazyLock::new(|| build(false));
    static DARK: LazyLock<Kit> = LazyLock::new(|| build(true));
    if dark { &DARK } else { &LIGHT }
}

fn build(dark: bool) -> Kit {
    let mut kit = rune_theme_opencode::kit(dark).clone();
    kit.c = palette(dark);
    kit.elevation = Elevation::default();
    let shadow = Color::srgb(if dark { 0x000000 } else { 0x141414 });
    kit.elevation.overlay = vec![
        Shadow {
            y: 24.0,
            blur: 64.0,
            spread: -16.0,
            color: shadow.alpha(if dark { 0.60 } else { 0.24 }),
            ..Shadow::default()
        },
        Shadow {
            y: 8.0,
            blur: 24.0,
            spread: -8.0,
            color: shadow.alpha(if dark { 0.40 } else { 0.16 }),
            ..Shadow::default()
        },
    ];
    kit.elevation.md = kit.elevation.overlay[1..].to_vec();
    kit.elevation.floating = kit.elevation.md.clone();
    kit.blend_over = None;
    kit.metrics = Default::default();
    kit.metrics.switch_look = Some(rune_kit::SwitchLook::flat(&kit));
    // Gloam's Tailwind radius scale uses an 8 px base.
    kit.radius = rune_kit::Radius {
        xs: 2.0,
        sm: RADIUS_SM,
        md: RADIUS_MD,
        lg: RADIUS_LG,
        xl: RADIUS_XL,
    };
    kit.metrics.dialog = Some(DialogMetrics {
        radius: MODAL_RADIUS,
        border_width: 0.0,
        ..DialogMetrics::kit(&kit)
    });
    kit.metrics.popover = Some(PopoverMetrics {
        border_width: 0.0,
        ..PopoverMetrics::kit(&kit)
    });
    kit.metrics.menu = Some(MenuMetrics {
        standard_inner_border: 0.0,
        ..MenuMetrics::kit(&kit)
    });
    kit.metrics.popup_row = Some(PopupRowMetrics {
        radius: RADIUS_SM,
        ..PopupRowMetrics::kit(&kit)
    });
    kit.metrics.popup_backdrop = Some(PopupBackdrop::tinted(0.0, kit.c.surface_float));
    kit.metrics.badge = Some(BadgeMetrics {
        border_width: 0.0,
        ..BadgeMetrics::kit(&kit)
    });
    kit.metrics.checkbox = Some(CheckboxColors {
        fill: kit.c.bg_accent,
        border: kit.c.bg_accent,
        mark: kit.c.page,
        unchecked_fill: Some(kit.c.bg_button_neutral),
        unchecked_border: Some(kit.c.std_border),
        ..CheckboxColors::kit(&kit)
    });
    kit.roles = Default::default();
    kit.forced = None;
    kit.glyph.check = &icons::CHECK;
    kit.glyph.check_small = &icons::CHECK;
    kit.glyph.chevron_down = &icons::CHEVRON_DOWN;
    kit.glyph.chevron_up = &icons::CHEVRON_UP;
    kit.glyph.caret_right = &icons::CHEVRON_RIGHT;
    kit.glyph.triangle_down = &icons::CHEVRON_DOWN;
    kit.glyph.triangle_right = &icons::CHEVRON_RIGHT;
    kit.glyph.close = &icons::CLOSE;
    kit.glyph.clear = &icons::CLOSE;
    kit.glyph.copy = &icons::COPY;
    kit.glyph.search = &icons::SEARCH;
    kit.glyph.lock = &icons::LOCK;
    kit.glyph.eye = &icons::EYE;
    kit.glyph.eye_off = &icons::EYE_OFF;
    kit.glyph.circle_x = &icons::CIRCLE_X;
    kit.glyph.dash = &icons::MINUS;
    kit
}

fn palette(dark: bool) -> Palette {
    let color = |light, night| Color::srgb(if dark { night } else { light });
    let charcoal = Color::srgb(CHARCOAL);
    let white = Color::srgb(WHITE);
    let page = color(CREAM, DARK_PAGE);
    let ink = color(CHARCOAL, WHITE);
    let muted_ink = color(0x595959, 0xd1d1d1);
    let card = color(0xebe6db, 0x333333);
    let control = color(0xe4dfd3, 0x4f4f4f);
    let muted = color(0xd8d1c0, 0x424242);
    let border = color(0xd8d1c0, 0x595959);
    let popover = color(0xfbfaf9, 0x454545);
    let focus = color(0x151514, 0xd4d4d4);
    let boundary = color(0x787468, 0xa6a6a6);
    let primary = color(CHARCOAL, OLIVE);
    let primary_hover = color(0x292928, 0x5d664c);
    let primary_text = color(0x151514, 0xced4c4);
    let control_on = color(0x151514, 0x899672);
    let danger = state(
        color(0xf9e4dc, 0x3e261e),
        color(0x923d21, 0xf1cdc1),
        Color::srgb(TERRACOTTA),
    );
    let warning = state(
        color(0xfef0d7, 0x40331c),
        color(0x895906, 0xf7b23b),
        color(0xf59f0a, 0xf7b23b),
    );
    let success = state(
        color(0xe0f5e7, 0x203c28),
        color(0x2e8a49, 0x64c481),
        color(0x2e8a49, 0x64c481),
    );
    let info = state(
        color(TEAL, 0x333333),
        color(TEAL_INK, TEAL),
        color(TEAL_INK, TEAL),
    );
    let clear = ink.alpha(0.0);
    Palette {
        page,
        bg_base: page,
        bg_deep: card,
        layer_01: card,
        layer_02: control,
        layer_03: muted,
        layer_04: color(0x787468, 0x919191),
        bg_inverse: ink,
        bg_contrast: primary,
        bg_button_neutral: control,
        bg_icon_button_contrast: primary,
        bg_accent: control_on,
        submit_highlight: clear,
        submit_hover: primary_hover,
        submit_fg: white,
        submit_icon: white,
        text_base: ink,
        text_muted: muted_ink,
        text_faint: muted_ink,
        text_inverse: page,
        text_contrast: white,
        text_accent: primary_text,
        icon_base: ink,
        icon_muted: muted_ink,
        icon_faint: muted_ink,
        icon_inverse: page,
        icon_contrast: white,
        icon_accent: primary_text,
        border_muted: border,
        border_base: border,
        border_strong: boundary,
        border_focus: focus,
        hover: muted,
        pressed: control,
        contrast_hover: primary_hover,
        contrast_pressed: primary_hover,
        scrim: charcoal.alpha(if dark { 0.68 } else { 0.48 }),
        depth_top: clear,
        depth_bottom: clear,
        white,
        black: charcoal,
        knob: page,
        knob_on: page,
        success,
        warning,
        danger,
        info,
        surface_base: page,
        surface_weak: card,
        surface_hover: muted,
        surface_raised: card,
        surface_raised_base: card,
        surface_raised_hover: control,
        surface_float: popover,
        surface_disabled: muted,
        border_weak: border,
        border_hover: boundary,
        border_active: focus,
        border_disabled: border,
        text_strong: ink,
        text_weak: muted_ink,
        text_invert_strong: page,
        icon_weaker: muted_ink,
        std_border: boundary,
        std_icon: muted_ink,
        std_icon_invert: page,
        std_icon_strong: ink,
        std_text: ink,
    }
}

fn state(bg: Color, fg: Color, icon: Color) -> StateColors {
    StateColors {
        bg,
        fg,
        border: icon,
        icon,
    }
}

/// The onboarding story names hue families for its participants and effects.
/// Resolve those roles through Gloam instead of retaining OpenCode scales.
pub(super) fn story_color(name: &str, dark: bool, step: u8) -> Color {
    let c = &kit(dark).c;
    match (name, step) {
        ("ember" | "red", 0..=7) => c.danger.bg,
        ("ember" | "red", 8..=10) => c.danger.icon,
        ("ember" | "red", _) => c.danger.fg,
        ("amber", 0..=7) => c.warning.bg,
        ("amber", 8..=10) => c.warning.icon,
        ("amber", _) => c.warning.fg,
        ("apple", 0..=7) => c.success.bg,
        ("apple", 8..=10) => c.success.icon,
        ("apple", _) => c.success.fg,
        ("lilac", 0..=7) => Color::srgb(if dark { 0x333333 } else { LAVENDER }),
        ("lilac", _) => Color::srgb(if dark { LAVENDER } else { LAVENDER_INK }),
        (_, 0..=7) => c.info.bg,
        (_, _) => c.info.fg,
    }
}

pub(super) fn editor_card(k: &Kit) -> Color {
    if k.dark { k.c.layer_01 } else { k.c.layer_03 }
}

pub(super) fn header_chip(k: &Kit) -> Color {
    editor_card(k)
}

pub(super) fn modal_surface(k: &Kit) -> Color {
    if k.dark {
        Color::srgb(0x262626)
    } else {
        k.c.surface_float
    }
}

pub(super) fn header_chip_hover(k: &Kit) -> Color {
    // Gloam --header-chip-hover is the muted fill in dark mode.
    if k.dark {
        k.c.layer_03
    } else {
        Color::srgb(0xc6bea9)
    }
}

pub(super) fn primary_ink(k: &Kit) -> Color {
    if k.dark { k.c.submit_fg } else { k.c.page }
}
