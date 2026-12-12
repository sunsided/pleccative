//! The legend: each mark of a drawing with its meaning.

use eframe::egui::{Color32, Sense, Shape, Stroke, Ui, vec2};

use crate::palette;

/// A mark that a drawing uses.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    /// A solid line.
    Line(Color32),
    /// A broken line.
    Dashed(Color32),
    /// A shaded area, or a wide band.
    Fill(Color32),
    /// A filled dot.
    Dot(Color32),
    /// A circle outline.
    Ring(Color32),
}

/// Shows one row for each mark.
pub fn show(ui: &mut Ui, rows: &[(Mark, &str)]) {
    for &(mark, meaning) in rows {
        ui.horizontal_top(|ui| {
            draw(ui, mark);
            ui.add(eframe::egui::Label::new(meaning).wrap());
        });
    }
}

/// Draws a small sample of the mark.
fn draw(ui: &mut Ui, mark: Mark) {
    let (response, painter) = ui.allocate_painter(vec2(30.0, 20.0), Sense::hover());
    let area = response.rect;
    let ends = [area.left_center(), area.right_center()];

    match mark {
        Mark::Line(color) => {
            painter.line_segment(ends, Stroke::new(3.5, color));
        }
        Mark::Dashed(color) => {
            painter.extend(Shape::dashed_line(&ends, Stroke::new(1.5, color), 7.0, 5.0));
        }
        Mark::Fill(color) => {
            painter.rect_filled(area.shrink2(vec2(0.0, 3.0)), 0.0, color);
        }
        Mark::Dot(color) => {
            painter.circle_filled(area.center(), 6.0, color);
        }
        Mark::Ring(color) => {
            painter.circle(area.center(), 6.0, palette::PAPER, Stroke::new(2.5, color));
        }
    }
}
