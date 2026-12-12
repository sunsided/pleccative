//! The Heisenberg drawing: the staircase of the history and its signed area.

use eframe::egui::{Align, CursorIcon, Layout, Rect, Sense, Stroke, Ui, Vec2, vec2};
use pleccative::{Heisenberg, History};

use crate::app::side_by_side;
use crate::numbers::caption;
use crate::palette;
use crate::plot::Plot;

/// The height of the drawing, in screen points.
const HEIGHT: f32 = 460.0;

/// A piece of the area between the staircase and its chord.
struct Strip {
    /// Two corners on the staircase, then their feet on the chord.
    corners: [Vec2; 4],
    /// The area in square units: positive below the chord, negative above it.
    signed_area: f32,
}

/// Shows the drawing and the numbers that it stands for. A click on a corner
/// swaps the two steps that meet there.
pub fn show(ui: &mut Ui, steps: &mut Vec<i16>) {
    let total = history(steps).heisenberg();
    caption(
        ui,
        "Heisenberg",
        &total.to_string(),
        "Positive steps go right, negative steps go up. The area between the steps and the \
         straight line remembers the order.",
    );

    side_by_side(
        ui,
        steps,
        |steps, ui| drawing(ui, steps),
        |steps, ui| reading(ui, history(steps).heisenberg()),
    );
}

/// Collects the steps into a [`History`].
fn history(steps: &[i16]) -> History<i16> {
    steps.iter().copied().collect()
}

/// Draws the staircase, the chord and the area between them.
fn drawing(ui: &mut Ui, steps: &mut [i16]) {
    let points = corners(steps);
    let end = points.last().copied().unwrap_or_default();
    let plot = Plot::new(ui, HEIGHT, Vec2::ZERO, end);

    for strip in strips(&points) {
        let ink = if strip.signed_area > 0.0 {
            palette::POSITIVE
        } else {
            palette::NEGATIVE
        };
        plot.fill(&strip.corners, ink.gamma_multiply(0.28));
    }

    draw_limits(&plot, end);
    plot.line(Vec2::ZERO, end, Stroke::new(1.5, palette::INK));
    for (pair, &step) in points.windows(2).zip(steps.iter()) {
        if let &[from, to] = pair {
            plot.line(from, to, Stroke::new(4.0, palette::ink_for(step)));
        }
    }

    plot.dot(Vec2::ZERO, 4.0, palette::INK);
    plot.dot(end, 4.0, palette::INK);
    if let Some(corner) = clicked_corner(ui, &plot, &points) {
        steps.swap(corner - 1, corner);
    }
}

/// Draws the rectangle of all possible orders. Its lower right corner has the
/// orientation 1, its upper left corner has the orientation -1.
fn draw_limits(plot: &Plot, end: Vec2) {
    let limit = Stroke::new(1.0, palette::AXIS);
    plot.dashed_path(&[Vec2::ZERO, vec2(end.x, 0.0), end], limit);
    plot.dashed_path(&[Vec2::ZERO, vec2(0.0, end.y), end], limit);
}

/// Draws a button on each point between two steps. Returns the index of the
/// clicked point, which is never the first or the last point.
fn clicked_corner(ui: &Ui, plot: &Plot, points: &[Vec2]) -> Option<usize> {
    let inner = 1..points.len().saturating_sub(1);
    let mut clicked = None;

    for (index, &point) in points.iter().enumerate() {
        if !inner.contains(&index) {
            continue;
        }

        let area = Rect::from_center_size(plot.to_screen(point), Vec2::splat(26.0));
        let response = ui
            .interact(area, ui.scope_id().with(index), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text("Swap the two steps that meet here");
        let is_active = response.hovered() || response.has_focus();

        plot.dot(point, if is_active { 9.0 } else { 7.0 }, palette::INK);
        plot.dot(point, if is_active { 6.0 } else { 4.5 }, palette::PAPER);
        if response.clicked() {
            clicked = Some(index);
        }
    }

    clicked
}

/// Writes the parts of the element, and shows its orientation on a scale.
fn reading(ui: &mut Ui, total: Heisenberg<i16>) {
    let Heisenberg {
        credits, debits, ..
    } = total;

    for line in [
        format!(
            "Value {}: {credits} right minus {debits} up.",
            total.value()
        ),
        format!(
            "Pleccative p{}: the smaller of {credits} and {debits}.",
            total.pleccative_count()
        ),
        format!(
            "Area {:+}: blue below the line minus red above it.",
            total.area()
        ),
        format!(
            "Orientation {:+.3}: the area divided by {}, half of the dashed rectangle.",
            total.orientation(),
            f64::from(credits) * f64::from(debits) / 2.0
        ),
    ] {
        ui.label(line);
    }

    ui.add_space(12.0);
    orientation_scale(ui, total.orientation());
    ui.add_space(12.0);
    ui.label(
        "Click a corner to swap the two steps that meet there. The value and the pleccative stay, \
         only the area changes.",
    );
}

/// Shows the orientation as a marker on a line from -1 to 1.
#[expect(
    clippy::cast_possible_truncation,
    reason = "The orientation is from -1 to 1. The error is far less than one pixel."
)]
fn orientation_scale(ui: &mut Ui, orientation: f64) {
    let size = vec2(ui.available_width().min(420.0), 22.0);
    let (response, painter) = ui.allocate_painter(size, Sense::hover());
    let line = response.rect.shrink2(vec2(11.0, 0.0));
    let middle = line.center();
    let marker = middle + vec2(orientation as f32 * line.width() / 2.0, 0.0);

    painter.line_segment(
        [line.left_center(), middle],
        Stroke::new(3.0, palette::NEGATIVE),
    );
    painter.line_segment(
        [middle, line.right_center()],
        Stroke::new(3.0, palette::POSITIVE),
    );
    painter.circle(marker, 9.0, palette::PAPER, Stroke::new(3.0, palette::INK));

    ui.allocate_ui(vec2(size.x, 20.0), |ui| {
        ui.horizontal(|ui| {
            ui.label("−1, negatives first");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label("+1, positives first");
            });
        });
    });
}

/// Returns the position of an element: credits to the right, debits up.
fn columns(element: Heisenberg<i16>) -> Vec2 {
    vec2(f32::from(element.credits), f32::from(element.debits))
}

/// Returns the start point and the point after each step.
fn corners(steps: &[i16]) -> Vec<Vec2> {
    let mut total = Heisenberg::from(0);
    let mut points = vec![columns(total)];
    for &step in steps {
        total = total + Heisenberg::from(step);
        points.push(columns(total));
    }

    points
}

/// Cuts the area between the staircase and its chord into strips that do not
/// overlap. Each strip is fully on one side of the chord.
fn strips(points: &[Vec2]) -> Vec<Strip> {
    let Some(&end) = points.last() else {
        return Vec::new();
    };
    let along = end.normalized();
    let depth = |point: Vec2| point.x * along.y - point.y * along.x;

    let mut strips = Vec::new();
    for pair in points.windows(2) {
        let &[from, to] = pair else { continue };
        let (start, stop) = (depth(from), depth(to));

        if start * stop < 0.0 {
            let crossing = from + (to - from) * (start / (start - stop));
            strips.push(strip(from, crossing, along));
            strips.push(strip(crossing, to, along));
        } else {
            strips.push(strip(from, to, along));
        }
    }

    strips
}

/// Returns the strip between a piece of the staircase and the chord. The unit
/// vector `along` is the direction of the chord.
fn strip(from: Vec2, to: Vec2, along: Vec2) -> Strip {
    let depth = |point: Vec2| point.x * along.y - point.y * along.x;
    let width = (to - from).dot(along);

    Strip {
        corners: [from, to, along * to.dot(along), along * from.dot(along)],
        signed_area: f32::midpoint(depth(from), depth(to)) * width,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The drawn area is the area that the library calculates.
    #[test]
    fn strips_add_up_to_the_area() {
        let sums: [&[i16]; 6] = [
            &[],
            &[4],
            &[5, -5],
            &[-5, 5],
            &[5, -5, 5],
            &[7, -5, 3, -8, 0, 9, -1],
        ];

        for steps in sums {
            let drawn: f32 = strips(&corners(steps))
                .iter()
                .map(|strip| strip.signed_area)
                .sum();

            let error = f64::from(drawn) - history(steps).heisenberg().area();
            assert!(error.abs() < 1e-3, "{steps:?} is wrong by {error}");
        }
    }
}
