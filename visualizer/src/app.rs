//! The window: page selection and the scrolling content.

use eframe::egui::{Align, CentralPanel, Frame, Layout, Margin, ScrollArea, Ui};

use crate::numbers::Numbers;
use crate::palette;
use crate::plane::Plane;

/// The largest width of the content, in screen points.
const MAX_WIDTH: f32 = 1100.0;

/// The pages of the visualizer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    /// Sums of whole numbers, in every model.
    Numbers,
    /// The sum of two complex numbers.
    Plane,
}

/// The application state.
pub struct Visualizer {
    /// The page on the screen.
    page: Page,
    /// The state of the page for whole numbers.
    numbers: Numbers,
    /// The state of the page for complex numbers.
    plane: Plane,
}

impl Visualizer {
    /// Sets the style and creates the first page.
    #[must_use]
    pub fn new(context: &eframe::CreationContext<'_>) -> Self {
        palette::apply(&context.egui_ctx);

        Self {
            page: Page::Numbers,
            numbers: Numbers::default(),
            plane: Plane::default(),
        }
    }

    /// Shows the title, the page selection and the link to the source.
    fn header(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.heading("Pleccatives");
            ui.add_space(12.0);
            ui.selectable_value(&mut self.page, Page::Numbers, "Whole numbers");
            ui.selectable_value(&mut self.page, Page::Plane, "Complex numbers");
            ui.hyperlink_to("Source on GitHub", "https://github.com/sunsided/pleccative");
        });
    }

    /// Shows the header and the selected page.
    fn content(&mut self, ui: &mut Ui) {
        ui.set_max_width(ui.available_width().min(MAX_WIDTH));
        self.header(ui);
        ui.label(
            "5 − 5 is 0, but five pairs of +1 and −1 cancelled on the way. A pleccative is that \
             remembered zero: p5.",
        );
        ui.add_space(8.0);

        match self.page {
            Page::Numbers => self.numbers.show(ui),
            Page::Plane => self.plane.show(ui),
        }
    }
}

impl eframe::App for Visualizer {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let frame = Frame::new()
            .fill(palette::PAPER)
            .inner_margin(Margin::symmetric(20, 14));

        CentralPanel::default().frame(frame).show(ui, |ui| {
            ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| self.content(ui));
        });
    }
}

/// Shows two drawings side by side, or one below the other on a narrow screen.
pub fn side_by_side<S>(
    ui: &mut Ui,
    state: &mut S,
    left: fn(&mut S, &mut Ui),
    right: fn(&mut S, &mut Ui),
) {
    /// The smallest width for two columns, in screen points.
    const TWO_COLUMNS: f32 = 720.0;

    if ui.available_width() < TWO_COLUMNS {
        left(state, ui);
        ui.add_space(16.0);
        right(state, ui);
        return;
    }

    // `columns` justifies its text, so each column gets a plain layout.
    let layout = Layout::top_down(Align::LEFT);
    let spacing = ui.spacing().item_spacing;
    ui.spacing_mut().item_spacing.x = 28.0;
    ui.columns(2, |columns| {
        for column in &mut *columns {
            column.spacing_mut().item_spacing = spacing;
        }

        columns[0].with_layout(layout, |ui| left(state, ui));
        columns[1].with_layout(layout, |ui| right(state, ui));
    });
    ui.spacing_mut().item_spacing = spacing;
}
