//! The fold drawing: the same steps with two bracketings.

use eframe::egui::{Stroke, Ui, Vec2, vec2};
use pleccative::{Fold, History};

use crate::legend::{self, Mark};
use crate::numbers::caption;
use crate::palette;
use crate::plot::Plot;

/// The height of the drawing, in screen points.
const HEIGHT: f32 = 380.0;

/// Shows the two bracketings as paths over value and pleccative.
pub fn show(ui: &mut Ui, history: &History<i16>) {
    let (left, right) = (history.fold_left(), history.fold_right());
    let result = if left == right {
        left.to_string()
    } else {
        format!("{left}  or  {right}")
    };
    caption(
        ui,
        "Fold",
        &result,
        "The same steps, added with two different brackets. Both ways get the same value, but not \
         always the same pleccative.",
    );

    let solid = left_path(history);
    let dashed = right_path(history);
    let (min, max) = bounds(solid.iter().chain(&dashed));
    let plot = Plot::new(ui, HEIGHT, ["Value", "Signed pleccative"], min, max);

    let (from, to) = (position(right), position(left));
    plot.line(from, to, Stroke::new(8.0, palette::GRID));
    plot.dashed_path(&dashed, Stroke::new(2.0, palette::INK));
    for pair in solid.windows(2) {
        if let &[from, to] = pair {
            plot.line(from, to, Stroke::new(2.5, palette::INK));
        }
    }

    write_steps(&plot, &solid, history.steps().iter());
    write_steps(&plot, &dashed, history.steps().iter().rev());
    plot.dot(Vec2::ZERO, 3.5, palette::INK);
    plot.label(Vec2::ZERO, vec2(0.0, 15.0), "start", palette::INK);
    if left != right {
        end_point(&plot, right, "from the right");
    }
    end_point(
        &plot,
        left,
        if left == right {
            "both"
        } else {
            "from the left"
        },
    );
    show_legend(ui);
}

/// Explains the paths and the colors of the results.
fn show_legend(ui: &mut Ui) {
    legend::show(
        ui,
        &[
            (
                Mark::Line(palette::INK),
                "From the left: add the first two steps first",
            ),
            (
                Mark::Dashed(palette::INK),
                "From the right: add the last two steps first",
            ),
            (
                Mark::Dot(palette::POSITIVE),
                "A result where the positive side came first",
            ),
            (
                Mark::Dot(palette::NEGATIVE),
                "A result where the negative side came first",
            ),
        ],
    );
}

/// Writes the size of each step next to its piece of the path.
fn write_steps<'a>(plot: &Plot, path: &[Vec2], steps: impl Iterator<Item = &'a i16>) {
    for (pair, &step) in path.windows(2).zip(steps) {
        let &[from, to] = pair else { continue };
        if step != 0 {
            let text = format!("{step:+}");
            plot.label((from + to) / 2.0, Vec2::ZERO, &text, palette::ink_for(step));
        }
    }
}

/// Draws the end of a path in the ink of its pleccative sign.
fn end_point(plot: &Plot, total: Fold<i16>, name: &str) {
    let ink = palette::ink_for(total.pleccative);

    plot.dot(position(total), 6.0, ink);
    plot.label(position(total), vec2(10.0, -12.0), name, ink);
}

/// Returns the position of an element: value to the right, pleccative up.
fn position(element: Fold<i16>) -> Vec2 {
    vec2(f32::from(element.value), f32::from(element.pleccative))
}

/// Returns the partial sums of [`History::fold_left`], from zero.
fn left_path(history: &History<i16>) -> Vec<Vec2> {
    let mut total = Fold::from(0);
    let mut path = vec![position(total)];
    for &step in history.steps() {
        total = total + Fold::from(step);
        path.push(position(total));
    }

    path
}

/// Returns the partial sums of [`History::fold_right`], from zero.
fn right_path(history: &History<i16>) -> Vec<Vec2> {
    let mut total = Fold::from(0);
    let mut path = vec![position(total)];
    for &step in history.steps().iter().rev() {
        total = Fold::from(step) + total;
        path.push(position(total));
    }

    path
}

/// Returns the smallest region that contains zero and all points.
fn bounds<'a>(points: impl Iterator<Item = &'a Vec2>) -> (Vec2, Vec2) {
    points.fold((Vec2::ZERO, Vec2::ZERO), |(min, max), &point| {
        (min.min(point), max.max(point))
    })
}
