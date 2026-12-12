//! The ledger drawing: one square for each unit, with cancelled pairs joined.

use eframe::egui::{Color32, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use pleccative::Ledger;

use crate::numbers::caption;
use crate::palette;

/// The largest size of one unit square, in screen points.
const MAX_CELL: f32 = 30.0;

/// Shows the ledger with credits in the top row and debits in the bottom row.
pub fn show(ui: &mut Ui, ledger: Ledger<i16>) {
    let explanation = format!(
        "Each blue square is +1, each red square is −1. An outline joins a pair that cancels: {} \
         here. The order is lost.",
        ledger.pleccative_count()
    );
    caption(ui, "Ledger", &ledger.to_string(), &explanation);

    let width = ui.available_width();
    let longest = f32::from(ledger.credits.max(ledger.debits).max(1));
    let cell = (width / longest).min(MAX_CELL);
    let (response, painter) = ui.allocate_painter(vec2(width, 2.0 * cell), Sense::hover());
    let origin = response.rect.min;

    let unit = |column: i16, row: f32, height: f32| {
        let corner = pos2(origin.x + f32::from(column) * cell, origin.y + row * cell);
        Rect::from_min_size(corner, vec2(cell, height * cell))
    };
    let square = |column: i16, row: f32, color: Color32| {
        let tint = if column < ledger.pleccative_count() {
            color.gamma_multiply(0.45)
        } else {
            color
        };
        painter.rect_filled(unit(column, row, 1.0).shrink(cell * 0.16), 1.0, tint);
    };

    for column in 0..ledger.credits {
        square(column, 0.0, palette::POSITIVE);
    }

    for column in 0..ledger.debits {
        square(column, 1.0, palette::NEGATIVE);
    }

    for column in 0..ledger.pleccative_count() {
        let outline = Stroke::new(1.0, palette::INK);
        let pair = unit(column, 0.0, 2.0).shrink(cell * 0.06);
        painter.rect_stroke(pair, cell * 0.2, outline, StrokeKind::Inside);
    }
}
