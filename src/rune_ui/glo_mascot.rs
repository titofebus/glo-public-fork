use std::sync::LazyLock;

use rune::{El, Pixels, col, el, icon, row, text};

use super::{Ui, controls::Paint, glo_icons::MARK};
use crate::{app_settings::GloMascot, desktop::i18n::tr};

pub(super) fn mark(p: Paint, size: f32) -> El {
    icon(&MARK, size).color(p.text()).a11y_hidden()
}

pub(super) fn portrait(p: Paint, mascot: GloMascot, size: f32) -> El {
    let images = &*PORTRAITS;
    let image = images
        .iter()
        .find_map(|(id, pixels)| (*id == mascot).then_some(pixels.as_ref()).flatten());
    if let Some(pixels) = image {
        el().size(size, size).pixels(pixels).a11y_hidden()
    } else {
        mark(p, size)
    }
}

pub(super) fn chooser(p: Paint, selected: GloMascot) -> El {
    col()
        .key("mascot-chooser")
        .gap(6.0)
        .items_center()
        .child(text(tr("Mascot")).font(p.k.ty.small_medium).color(p.text()))
        .child(
            row()
                .key("mascot-options")
                .role("group")
                .label(tr("Mascot"))
                .gap(6.0)
                .align(rune::Align::Center)
                .flex_wrap()
                .children(GloMascot::ALL.into_iter().map(move |choice| {
                    let active = choice == selected;
                    let c = &p.k.c;
                    col()
                        .key(choice.name())
                        .role("radio")
                        .label(choice.name())
                        .checked(active)
                        .focusable(true)
                        .focus_ring(2.0, 1.0, c.border_focus)
                        .radius(p.k.radius.lg)
                        .fill(if active { c.bg_contrast } else { c.layer_03 })
                        .hover(if active {
                            c.contrast_hover
                        } else {
                            super::glo_theme::header_chip_hover(p.k)
                        })
                        .press(c.pressed)
                        .px(8.0)
                        .py(4.0)
                        .w(62.0)
                        .items_center()
                        .on_press(move |ui: &mut Ui| {
                            if ui.settings.glo_mascot != choice {
                                ui.update(|settings| settings.glo_mascot = choice);
                            }
                        })
                        .child(portrait(p, choice, 27.0))
                        .child(text(choice.name()).font(p.k.ty.small).color(if active {
                            super::glo_theme::primary_ink(p.k)
                        } else {
                            p.text()
                        }))
                })),
        )
}

static PORTRAITS: LazyLock<[(GloMascot, Option<Pixels>); 5]> = LazyLock::new(|| {
    use GloMascot::*;
    [
        (
            Panda,
            include_bytes!("../../assets/gloam/mascots/panda.png").as_slice(),
        ),
        (
            Fox,
            include_bytes!("../../assets/gloam/mascots/fox.png").as_slice(),
        ),
        (
            Otter,
            include_bytes!("../../assets/gloam/mascots/otter.png").as_slice(),
        ),
        (
            Owl,
            include_bytes!("../../assets/gloam/mascots/owl.png").as_slice(),
        ),
        (
            Bunny,
            include_bytes!("../../assets/gloam/mascots/bunny.png").as_slice(),
        ),
    ]
    .map(|(id, bytes)| (id, decode(bytes)))
});

fn decode(bytes: &[u8]) -> Option<Pixels> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().ok()?;
    let mut rgba = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut rgba).ok()?;
    if info.color_type != png::ColorType::Rgba {
        return None;
    }
    rgba.truncate(info.buffer_size());
    Some(Pixels::from_rgba(info.width, info.height, rgba))
}
