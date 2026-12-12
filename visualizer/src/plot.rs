//! A drawing area with a unit grid, the same scale on both axes and `y` up.

use std::f32::consts::FRAC_PI_2;
use std::iter::successors;

use eframe::egui::epaint::TextShape;
use eframe::egui::{
    Align2, Color32, FontId, Painter, Pos2, Rect, Sense, Shape, Stroke, Ui, Vec2, emath::Rot2,
    pos2, vec2,
};

use crate::palette;

/// Free space around the plotted region, in screen points.
const MARGIN: f32 = 46.0;
/// The smallest distance between grid lines, in screen points.
const MIN_GRID_SPACING: f32 = 7.0;
/// The smallest distance between axis numbers, in screen points.
const MIN_NUMBER_SPACING: f32 = 30.0;
/// Space for the numbers and the name of each axis, in screen points: left of
/// the plot, then below it.
const GUTTER: Vec2 = vec2(46.0, 42.0);
/// The largest size of one unit, in screen points.
const MAX_SCALE: f32 = 44.0;

/// A drawing area that converts between world units and screen points.
pub struct Plot {
    /// Draws on the area and clips at its edge.
    painter: Painter,
    /// The area on the screen.
    rect: Rect,
    /// The center of the visible region, in world units.
    center: Vec2,
    /// Screen points for each world unit. Always more than zero.
    scale: f32,
}

impl Plot {
    /// Allocates an area of the available width and the given `height`. Then
    /// draws the grid and the axes. The `names` are for the horizontal and the
    /// vertical axis.
    ///
    /// The region from `min` to `max` is always fully visible.
    pub fn new(ui: &mut Ui, height: f32, names: [&str; 2], min: Vec2, max: Vec2) -> Self {
        let size = vec2(ui.available_width(), height);
        let (response, outer) = ui.allocate_painter(size, Sense::hover());
        let mut rect = response.rect;
        rect.min.x += GUTTER.x;
        rect.max.y -= GUTTER.y;

        let span = (max - min).max(Vec2::splat(1.0));
        let room = (rect.size() - Vec2::splat(2.0 * MARGIN)).max(Vec2::splat(1.0));
        let scale = (room.x / span.x).min(room.y / span.y).min(MAX_SCALE);

        let plot = Self {
            painter: outer.with_clip_rect(rect),
            rect,
            center: (min + max) / 2.0,
            scale,
        };
        plot.draw_grid();
        plot.write_numbers(&outer);
        plot.write_names(&outer, names);

        plot
    }

    /// Converts world units to a screen position.
    #[must_use]
    pub fn to_screen(&self, point: Vec2) -> Pos2 {
        let offset = (point - self.center) * self.scale;

        self.rect.center() + vec2(offset.x, -offset.y)
    }

    /// Converts a screen position to world units.
    #[must_use]
    pub fn to_world(&self, position: Pos2) -> Vec2 {
        let offset = (position - self.rect.center()) / self.scale;

        self.center + vec2(offset.x, -offset.y)
    }

    /// Draws a straight line between two world points.
    pub fn line(&self, from: Vec2, to: Vec2, stroke: Stroke) {
        self.painter
            .line_segment([self.to_screen(from), self.to_screen(to)], stroke);
    }

    /// Draws a broken line through the world points.
    pub fn dashed_path(&self, points: &[Vec2], stroke: Stroke) {
        let path: Vec<Pos2> = points.iter().map(|&point| self.to_screen(point)).collect();

        self.painter
            .extend(Shape::dashed_line(&path, stroke, 7.0, 5.0));
    }

    /// Draws an arrow from one world point to a different one.
    pub fn arrow(&self, from: Vec2, to: Vec2, stroke: Stroke) {
        /// The length of the two head lines, in screen points.
        const HEAD: f32 = 11.0;

        let (start, tip) = (self.to_screen(from), self.to_screen(to));
        let back = (start - tip).normalized() * HEAD;
        let turn = Rot2::from_angle(0.5);

        self.painter.line_segment([start, tip], stroke);
        for side in [turn * back, turn.inverse() * back] {
            self.painter.line_segment([tip, tip + side], stroke);
        }
    }

    /// Draws a filled dot. The `radius` is in screen points.
    pub fn dot(&self, at: Vec2, radius: f32, color: Color32) {
        self.painter
            .circle_filled(self.to_screen(at), radius, color);
    }

    /// Draws a circle outline. The `radius` is in world units.
    pub fn circle(&self, center: Vec2, radius: f32, stroke: Stroke) {
        self.painter
            .circle_stroke(self.to_screen(center), radius * self.scale, stroke);
    }

    /// Fills a convex shape without an outline, so that neighbors do not show
    /// a seam.
    pub fn fill(&self, corners: &[Vec2; 4], color: Color32) {
        let mut mesh = eframe::egui::Mesh::default();
        for &corner in corners {
            mesh.colored_vertex(self.to_screen(corner), color);
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);

        self.painter.add(mesh);
    }

    /// Writes a label near a world point. The `offset` is in screen points,
    /// with `y` down. Its `x` sign selects the side of the text: zero puts the
    /// text in the middle.
    pub fn label(&self, at: Vec2, offset: Vec2, text: &str, color: Color32) {
        let anchor = if offset.x < 0.0 {
            Align2::RIGHT_CENTER
        } else if offset.x > 0.0 {
            Align2::LEFT_CENTER
        } else {
            Align2::CENTER_CENTER
        };

        let font = FontId::proportional(15.0);
        let galley = self.painter.layout_no_wrap(text.to_owned(), font, color);
        let area = anchor.anchor_size(self.to_screen(at) + offset, galley.size());

        // The paper below the text keeps it readable on top of lines.
        self.painter
            .rect_filled(area.expand2(vec2(3.0, 0.0)), 2.0, palette::PAPER);
        self.painter.galley(area.min, galley, color);
    }

    /// Draws the unit grid and the two axes. If the units are too small, each
    /// grid square is five or more units wide.
    fn draw_grid(&self) {
        let step = [1.0, 5.0, 10.0, 50.0]
            .into_iter()
            .find(|step| step * self.scale >= MIN_GRID_SPACING)
            .unwrap_or(100.0);
        let thin = Stroke::new(1.0, palette::GRID);
        let (low, high) = self.visible();

        for x in multiples(step, low.x, high.x) {
            self.vertical(x, thin);
        }

        for y in multiples(step, low.y, high.y) {
            self.horizontal(y, thin);
        }

        let axis = Stroke::new(1.0, palette::AXIS);
        self.vertical(0.0, axis);
        self.horizontal(0.0, axis);
    }

    /// Returns the lower left and the upper right corner in world units.
    fn visible(&self) -> (Vec2, Vec2) {
        (
            self.to_world(self.rect.left_bottom()),
            self.to_world(self.rect.right_top()),
        )
    }

    /// Writes the numbers of both axes along the edges of the plot.
    fn write_numbers(&self, outer: &Painter) {
        let step = [1.0, 2.0, 5.0, 10.0, 20.0, 50.0]
            .into_iter()
            .find(|step| step * self.scale >= MIN_NUMBER_SPACING)
            .unwrap_or(100.0);
        let (low, high) = self.visible();
        let font = FontId::proportional(13.0);

        for x in multiples(step, low.x, high.x) {
            let at = pos2(self.to_screen(vec2(x, 0.0)).x, self.rect.bottom() + 3.0);
            let number = format!("{x:.0}");
            outer.text(at, Align2::CENTER_TOP, number, font.clone(), palette::INK);
        }

        // A number at the upper or lower edge would lose half of its height.
        let edge = 8.0 / self.scale;
        for y in multiples(step, low.y + edge, high.y - edge) {
            let at = pos2(self.rect.left() - 5.0, self.to_screen(vec2(0.0, y)).y);
            let number = format!("{y:.0}");
            outer.text(at, Align2::RIGHT_CENTER, number, font.clone(), palette::INK);
        }
    }

    /// Writes the names of the horizontal and the vertical axis. The vertical
    /// name reads from bottom to top.
    fn write_names(&self, outer: &Painter, [horizontal, vertical]: [&str; 2]) {
        let font = FontId::proportional(14.0);
        let below = self.rect.center_bottom() + vec2(0.0, GUTTER.y);
        outer.text(
            below,
            Align2::CENTER_BOTTOM,
            horizontal,
            font.clone(),
            palette::INK,
        );

        let text = outer.layout_no_wrap(vertical.to_owned(), font, palette::INK);
        let start = pos2(
            self.rect.left() - GUTTER.x,
            self.rect.center().y + text.size().x / 2.0,
        );
        outer.add(TextShape::new(start, text, palette::INK).with_angle(-FRAC_PI_2));
    }

    /// Draws a line over the full height at world coordinate `x`.
    fn vertical(&self, x: f32, stroke: Stroke) {
        let x = self.to_screen(vec2(x, 0.0)).x;

        self.painter.line_segment(
            [pos2(x, self.rect.top()), pos2(x, self.rect.bottom())],
            stroke,
        );
    }

    /// Draws a line over the full width at world coordinate `y`.
    fn horizontal(&self, y: f32, stroke: Stroke) {
        let y = self.to_screen(vec2(0.0, y)).y;

        self.painter.line_segment(
            [pos2(self.rect.left(), y), pos2(self.rect.right(), y)],
            stroke,
        );
    }
}

/// Returns the multiples of `step` from `low` to `high`.
fn multiples(step: f32, low: f32, high: f32) -> impl Iterator<Item = f32> {
    // The sum with zero changes -0 to 0, so that the axis does not show "-0".
    let first = (low / step).ceil() * step + 0.0;

    successors(Some(first), move |value| Some(value + step)).take_while(move |&value| value <= high)
}
