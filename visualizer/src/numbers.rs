//! The page for whole numbers: an editable sum, its Heisenberg drawing and the
//! other models.

use eframe::egui::{Button, DragValue, RichText, Ui};
use pleccative::History;

use crate::app::side_by_side;
use crate::{brackets, pairs, palette, staircase};

/// The largest magnitude of one step.
const MAX_STEP: i16 = 9;
/// The largest number of steps. With [`MAX_STEP`] this keeps each total and
/// each area well inside [`i16`].
const MAX_STEPS: usize = 12;

/// Sums that show one property each.
const PRESETS: [(&str, &[i16]); 4] = [
    ("5 − 5", &[5, -5]),
    ("−5 + 5", &[-5, 5]),
    ("5 − 5 + 5", &[5, -5, 5]),
    ("7 − 5 + 3 − 8", &[7, -5, 3, -8]),
];

/// The state of the page.
pub struct Numbers {
    /// The steps in the order of the sum.
    steps: Vec<i16>,
}

impl Default for Numbers {
    fn default() -> Self {
        Self {
            steps: vec![7, -5, 3, -8],
        }
    }
}

impl Numbers {
    /// Shows the editor and the drawing of each model.
    pub fn show(&mut self, ui: &mut Ui) {
        self.presets(ui);
        self.editor(ui);
        ui.add_space(12.0);

        staircase::show(ui, &mut self.steps);
        ui.add_space(24.0);

        let mut history: History<i16> = self.steps.iter().copied().collect();
        ui.heading("The same steps in the other models");
        side_by_side(
            ui,
            &mut history,
            |history, ui| pairs::show(ui, history.ledger()),
            |history, ui| brackets::show(ui, history),
        );
    }

    /// Shows the buttons that replace or reverse the sum.
    fn presets(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label("Try");
            for (name, steps) in PRESETS {
                if ui.button(name).clicked() {
                    self.steps = steps.to_vec();
                }
            }

            if ui.button("Reverse the order").clicked() {
                self.steps.reverse();
            }
        });
    }

    /// Shows one number field for each step, with a button to remove it.
    fn editor(&mut self, ui: &mut Ui) {
        let mut removed = None;

        ui.horizontal_wrapped(|ui| {
            ui.label("Steps");
            for (index, step) in self.steps.iter_mut().enumerate() {
                ui.scope(|ui| {
                    ui.spacing_mut().item_spacing.x = 1.0;
                    ui.visuals_mut().override_text_color = Some(palette::ink_for(*step));
                    ui.add(DragValue::new(step).range(-MAX_STEP..=MAX_STEP).speed(0.08))
                        .on_hover_text("Drag, or click to type");

                    let remove = Button::new(RichText::new("×").color(palette::INK)).frame(false);
                    if ui.add(remove).on_hover_text("Remove this step").clicked() {
                        removed = Some(index);
                    }
                });
            }

            let has_room = self.steps.len() < MAX_STEPS;
            if ui
                .add_enabled(has_room, Button::new("Add a step"))
                .clicked()
            {
                self.steps.push(1);
            }
        });

        if let Some(index) = removed {
            self.steps.remove(index);
        }
    }
}

/// Shows the name of a model, its result and one short explanation.
pub fn caption(ui: &mut Ui, name: &str, result: &str, explanation: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(name).size(20.0));
        ui.label(RichText::new(result).size(20.0).strong());
    });
    ui.label(explanation);
}
