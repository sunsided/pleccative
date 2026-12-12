//! The page for complex numbers: one sum as a triangle, and its pleccative.

use eframe::egui::{CursorIcon, DragValue, Rect, Sense, Stroke, Ui, Vec2, vec2};
use num_complex::Complex64;
use pleccative::ComplexFold;

use crate::app::side_by_side;
use crate::legend::{self, Mark};
use crate::numbers::caption;
use crate::palette;
use crate::plot::Plot;

/// The height of each drawing, in screen points.
const HEIGHT: f32 = 440.0;
/// The largest coordinate of a handle.
const REACH: f64 = 6.0;
/// The strength of the bands that show the lost length.
const LOSS_SHADE: f32 = 0.45;
/// Handles stop at multiples of this distance.
const SNAP: f64 = 0.5;

/// Triangles that show one property each, as `z` and `z + w`.
const PRESETS: [(&str, Complex64, Complex64); 4] = [
    (
        "Right angle",
        Complex64::new(3.0, 0.0),
        Complex64::new(3.0, 4.0),
    ),
    (
        "Same direction",
        Complex64::new(2.0, 1.0),
        Complex64::new(6.0, 3.0),
    ),
    (
        "Opposite",
        Complex64::new(5.0, 0.0),
        Complex64::new(0.0, 0.0),
    ),
    (
        "Sharp turn",
        Complex64::new(4.0, 4.0),
        Complex64::new(1.0, -1.0),
    ),
];

/// The state of the page. The second operand `w` is `sum - first`.
pub struct Plane {
    /// The first operand, `z`.
    first: Complex64,
    /// The sum `z + w`.
    sum: Complex64,
}

impl Default for Plane {
    fn default() -> Self {
        let (_, first, sum) = PRESETS[0];

        Self { first, sum }
    }
}

impl Plane {
    /// Shows the editor, the triangle and the pleccative.
    pub fn show(&mut self, ui: &mut Ui) {
        self.presets(ui);
        ui.horizontal_wrapped(|ui| {
            coordinates(ui, "z", &mut self.first);
            ui.add_space(12.0);
            coordinates(ui, "z + w", &mut self.sum);
        });
        ui.add_space(12.0);

        side_by_side(ui, self, Self::triangle, |plane, ui| plane.pleccatives(ui));
    }

    /// Shows the buttons that replace the triangle.
    fn presets(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label("Try");
            for (name, first, sum) in PRESETS {
                if ui.button(name).clicked() {
                    (self.first, self.sum) = (first, sum);
                }
            }
        });
    }

    /// The second operand, `w`.
    fn second(&self) -> Complex64 {
        self.sum - self.first
    }

    /// Shows the walk along `z` and `w`, the direct way, and the lost length.
    fn triangle(&mut self, ui: &mut Ui) {
        let walked = self.first.norm() + self.second().norm();
        let away = self.sum.norm();
        let explanation = format!(
            "Walk along z, then along w. The walk is {walked:.2} long but ends only {away:.2} away, \
             so {:.2} is lost.",
            walked - away
        );
        caption(ui, "Value", &text(self.sum), &explanation);

        let reach = Vec2::splat(narrow(REACH));
        let plot = Plot::new(
            ui,
            HEIGHT,
            ["Real part of the value", "Imaginary part of the value"],
            -reach,
            reach,
        );
        self.first = handle(ui, &plot, "first", self.first);
        self.sum = handle(ui, &plot, "sum", self.sum);

        self.draw_loss(&plot);
        self.draw_walk(&plot);
        legend::show(
            ui,
            &[
                (Mark::Dot(palette::INK), "Drag the blue or the red dot"),
                (Mark::Dashed(palette::INK), "The direct way to the sum"),
                (
                    Mark::Fill(palette::POSITIVE.gamma_multiply(LOSS_SHADE)),
                    "Half of the lost length, on z",
                ),
                (
                    Mark::Fill(palette::NEGATIVE.gamma_multiply(LOSS_SHADE)),
                    "The other half, on w",
                ),
                (
                    Mark::Ring(palette::AXIS),
                    "The circle inside the triangle: it touches where both halves end",
                ),
            ],
        );
    }

    /// Draws the inscribed circle and the two lost lengths at the corner.
    fn draw_loss(&self, plot: &Plot) {
        let (first, second) = (self.first, self.second());
        let lost = pleccative(first, second).norm();
        if lost <= 0.0 {
            return;
        }

        let (center, radius) = inscribed_circle(first, self.sum);
        plot.circle(
            vector(center),
            narrow(radius),
            Stroke::new(1.5, palette::AXIS),
        );

        let corner = vector(first);
        let back = vector(first - first / first.norm() * lost);
        let ahead = vector(first + second / second.norm() * lost);
        plot.line(
            corner,
            back,
            Stroke::new(13.0, palette::POSITIVE.gamma_multiply(LOSS_SHADE)),
        );
        plot.line(
            corner,
            ahead,
            Stroke::new(13.0, palette::NEGATIVE.gamma_multiply(LOSS_SHADE)),
        );
    }

    /// Draws the lines `z` and `w`, the direct way and the handles.
    fn draw_walk(&self, plot: &Plot) {
        let (corner, end) = (vector(self.first), vector(self.sum));
        let beside = vec2(12.0, -14.0);

        plot.dashed_path(&[Vec2::ZERO, end], Stroke::new(1.5, palette::INK));
        plot.line(Vec2::ZERO, corner, Stroke::new(2.5, palette::POSITIVE));
        plot.line(corner, end, Stroke::new(2.5, palette::NEGATIVE));

        plot.dot(corner, 7.0, palette::POSITIVE);
        plot.dot(end, 7.0, palette::NEGATIVE);
        plot.label(corner / 2.0, beside, "z", palette::POSITIVE);
        plot.label((corner + end) / 2.0, beside, "w", palette::NEGATIVE);
        plot.label(Vec2::ZERO, vec2(-8.0, 14.0), "start", palette::INK);
        plot.label(end, beside, "z + w", palette::NEGATIVE);
    }

    /// Shows the pleccatives of `z + w` and `w + z` in their own plane.
    fn pleccatives(&self, ui: &mut Ui) {
        let forward = pleccative(self.first, self.second());
        let backward = pleccative(self.second(), self.first);
        caption(
            ui,
            "Pleccative",
            &format!("p({})", text(forward)),
            "The remembered loss. The arrow is as long as one wide band and points along the number \
             that came first. If w comes first, only the direction changes.",
        );

        let reach = Vec2::splat(narrow(REACH));
        let plot = Plot::new(
            ui,
            HEIGHT,
            [
                "Real part of the pleccative",
                "Imaginary part of the pleccative",
            ],
            -reach,
            reach,
        );
        if forward.norm() <= 0.0 {
            plot.dot(Vec2::ZERO, 5.0, palette::INK);
            plot.label(
                Vec2::ZERO,
                vec2(12.0, -14.0),
                "nothing is lost",
                palette::INK,
            );
            return;
        }

        for (loss, name, ink) in [
            (backward, "w first", palette::NEGATIVE),
            (forward, "z first", palette::POSITIVE),
        ] {
            let tip = vector(loss);
            let side = if tip.x < 0.0 { -10.0 } else { 10.0 };
            plot.arrow(Vec2::ZERO, tip, Stroke::new(3.0, ink));
            plot.label(tip, vec2(side, -12.0), name, ink);
        }
    }
}

/// Returns the pleccative of `first + second`.
fn pleccative(first: Complex64, second: Complex64) -> Complex64 {
    (ComplexFold::from(first) + ComplexFold::from(second)).pleccative
}

/// Returns the center and the radius of the circle inside the triangle with
/// the corners zero, `corner` and `end`. The perimeter must not be zero.
fn inscribed_circle(corner: Complex64, end: Complex64) -> (Complex64, f64) {
    let (to_corner, across, to_end) = (corner.norm(), (end - corner).norm(), end.norm());
    let perimeter = to_corner + across + to_end;
    let twice_area = (corner.conj() * end).im.abs();

    (
        (corner * to_end + end * to_corner) / perimeter,
        twice_area / perimeter,
    )
}

/// Lets the user drag a point of the plot. Returns its new position.
fn handle(ui: &Ui, plot: &Plot, name: &str, at: Complex64) -> Complex64 {
    let area = Rect::from_center_size(plot.to_screen(vector(at)), Vec2::splat(36.0));
    let response = ui
        .interact(area, ui.scope_id().with(name), Sense::drag())
        .on_hover_and_drag_cursor(CursorIcon::Grab);

    match response.interact_pointer_pos() {
        Some(pointer) if response.dragged() => {
            let target = plot.to_world(pointer);
            Complex64::new(snap(target.x), snap(target.y))
        }
        _ => at,
    }
}

/// Moves a coordinate to the nearest handle stop inside the plane.
fn snap(coordinate: f32) -> f64 {
    ((f64::from(coordinate) / SNAP).round() * SNAP).clamp(-REACH, REACH)
}

/// Shows number fields for the real and the imaginary part.
fn coordinates(ui: &mut Ui, name: &str, number: &mut Complex64) {
    let field = |part| DragValue::new(part).range(-REACH..=REACH).speed(0.05);

    ui.label(format!("{name} ="));
    ui.add(field(&mut number.re));
    ui.label("+");
    ui.add(field(&mut number.im).suffix(" i"));
}

/// Writes a complex number with two decimals.
fn text(number: Complex64) -> String {
    format!("{number:.2}")
}

/// Converts a complex number to a point of the plot.
fn vector(number: Complex64) -> Vec2 {
    vec2(narrow(number.re), narrow(number.im))
}

/// Rounds a coordinate to the precision of the screen.
#[expect(
    clippy::cast_possible_truncation,
    reason = "Coordinates are small. The error is far less than one pixel."
)]
const fn narrow(coordinate: f64) -> f32 {
    coordinate as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pleccative is as long as the tangent from the corner to the circle.
    #[test]
    fn loss_is_the_tangent_length() {
        for (name, first, sum) in PRESETS {
            let (center, radius) = inscribed_circle(first, sum);
            let tangent = ((center - first).norm_sqr() - radius * radius).sqrt();

            let error = tangent - pleccative(first, sum - first).norm();
            assert!(error.abs() < 1e-6, "{name} is wrong by {error}");
        }
    }
}
