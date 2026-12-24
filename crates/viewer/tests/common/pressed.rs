//! What a press acts on in a driven window, and which of it is cut.

use std::collections::BTreeSet;

use eframe::egui;
use eframe::egui::accesskit::Role;
use viewer::app::drive::{Control, Driver};

/// What a press acts on, where it is one of the panes', a menu's or a
/// window's: not the toolbar, which scrolls as one line, nor the graph's
/// boxes, which pan. A number, an entry and a text that can be selected are
/// values, which a pane may cut.
pub fn pressables(driver: &mut Driver) -> Vec<Control> {
    let controls = driver.controls();
    let rect_of = |name: &str| controls.iter().find(|c| c.name == name).map(|c| c.rect);
    let bar = rect_of("Add").expect("the menu bar");
    let canvas = rect_of("Recipe graph").unwrap_or(egui::Rect::NOTHING);
    let mut controls = controls.clone();
    controls.retain(|control| {
        let unnamed = control.role == Role::Unknown;
        // What is dragged, not pressed: a pane, a divider and a scroll.
        let handle = unnamed && control.name.is_empty();
        let value = matches!(
            control.role,
            Role::SpinButton | Role::TextInput | Role::Label
        );
        let level = control.shown.height() > 0.0;
        let above = control.rect.bottom() < bar.top();
        let in_canvas = control.shown == control.shown.intersect(canvas);
        !(handle || value || above || in_canvas) && level
    });
    controls
}

/// Each control that `driver` draws cut: its frame goes on past the side
/// of what it is drawn in, or its words end in an ellipsis. And each that
/// lies over a number, or under one, of its own pane.
pub fn cut_controls(driver: &mut Driver, pressed: &mut BTreeSet<String>) -> Vec<String> {
    let mut bad = Vec::new();
    let mut numbers = driver.controls();
    numbers.retain(|control| control.role == Role::SpinButton);
    for control in pressables(driver) {
        let (rect, shown) = (control.rect, control.shown);
        pressed.insert(control.name.clone());
        let elided = driver.screen().iter().any(|run| {
            run.galley.elided && control.name == run.text && rect.contains(run.allocated.center())
        });
        for number in &numbers {
            let over = shown.intersect(number.shown);
            if over.width() > 1.0 && over.height() > 1.0 {
                let (name, on) = (&control.name, &number.name);
                bad.push(format!("{name:?} lies over {on:?} by {over:?}"));
            }
        }
        let past = (rect.right() - shown.right()).max(shown.left() - rect.left());
        if past > 1.0 || elided {
            bad.push(format!(
                "{:?} {:?} {past} past, {rect:?}",
                control.role, control.name
            ));
        }
    }
    bad
}
