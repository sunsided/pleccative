//! Colors and text sizes: ledger inks on graph paper.

use eframe::egui::{Color32, Context, FontId, Stroke, TextStyle, Theme};

/// The background of the page.
pub const PAPER: Color32 = Color32::from_rgb(0xf7, 0xf9, 0xfc);
/// The lines of the unit grid.
pub const GRID: Color32 = Color32::from_rgb(0xd6, 0xe0, 0xec);
/// The axes, and the lines that only help to read a drawing.
pub const AXIS: Color32 = Color32::from_rgb(0x8a, 0x9b, 0xb0);
/// Text and neutral paths.
pub const INK: Color32 = Color32::from_rgb(0x1b, 0x2a, 0x41);
/// Positive steps, and pleccatives that met the positive side first.
pub const POSITIVE: Color32 = Color32::from_rgb(0x1f, 0x5f, 0xbf);
/// Negative steps, and pleccatives that met the negative side first.
pub const NEGATIVE: Color32 = Color32::from_rgb(0xc2, 0x2f, 0x3a);

/// Returns the ink for a signed number.
#[must_use]
pub const fn ink_for(value: i16) -> Color32 {
    match value {
        1.. => POSITIVE,
        0 => INK,
        _ => NEGATIVE,
    }
}

/// Sets the light theme, the paper background and the text sizes.
pub fn apply(ctx: &Context) {
    ctx.set_theme(Theme::Light);
    ctx.style_mut_of(Theme::Light, |style| {
        let visuals = &mut style.visuals;
        visuals.panel_fill = PAPER;
        visuals.override_text_color = Some(INK);
        visuals.hyperlink_color = POSITIVE;
        visuals.selection.bg_fill = GRID;
        visuals.selection.stroke = Stroke::new(1.5, INK);

        for (text_style, size) in [
            (TextStyle::Heading, 28.0),
            (TextStyle::Body, 16.0),
            (TextStyle::Button, 16.0),
        ] {
            style
                .text_styles
                .insert(text_style, FontId::proportional(size));
        }

        style.spacing.item_spacing = [10.0, 8.0].into();
        style.spacing.button_padding = [10.0, 5.0].into();
        style.spacing.interact_size.y = 30.0;
    });
}
