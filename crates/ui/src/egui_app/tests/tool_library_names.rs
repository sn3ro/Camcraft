//! #1119: the inputs of the tool library window that the name census
//! still found unnamed after #4481 - the component stack's turn and
//! stick-out spins, and the lathe orientation combo - carry a name, so
//! a screen reader says what each one sets.
//! Provenance: our own tests over our own tool library window; no
//! HSMWorks material involved.

use camcraft_app::schema::AssemblyLink;
use camcraft_app::tool_assembly as ta;
use egui::accesskit::Role;
use egui_kittest::kittest::NodeT;

use super::tool_library_components::{A, INSERT, lib_dir, shell, shop};
use super::tool_library_editor::{H, library_window, open_in_window};
use super::*;
use crate::egui_app::tool_library_dialog::stack;

/// The accessible names of the window's nodes of `role`.
fn names(h: &H, role: Role) -> Vec<String> {
    library_window(h)
        .query_all_by_role(role)
        .map(|n| n.accesskit_node().label().unwrap_or_default())
        .collect()
}

#[test]
fn the_stack_spins_name_their_column_and_component() {
    let dir = lib_dir("stack-names");
    let mut h = shell(&dir);
    shop(&mut h, false);
    open_in_window(&mut h, A);
    let table = ta::components(&h.state().state.world);
    let mut links: Vec<AssemblyLink> = Vec::new();
    for want in ["bt40-cyl20", "fly-25", INSERT] {
        let offer = stack::candidates(&links, &table);
        let Some((_, link)) = offer.iter().find(|(_, l)| l.component == want) else {
            panic!("{want} is offered: {offer:?}");
        };
        links.push(link.clone());
    }
    let doc = h.state().state.doc_version;
    if let Some(v) = h.state_mut().state.tool_library.as_mut() {
        v.stack = Some(crate::state::StackDraft { tool: A.to_owned(), synced: doc, links });
    }
    h.run_steps(2);
    let spins = names(&h, Role::SpinButton);
    let turns: Vec<&String> = spins.iter().filter(|n| n.starts_with("Turn (°) - ")).collect();
    let outs: Vec<&String> = spins.iter().filter(|n| n.starts_with("Stick-out (mm) - ")).collect();
    // The holder rides the spindle (no mount); the body and the insert
    // each sit in a port, with a turn and a stick-out.
    assert_eq!(turns.len(), 2, "one turn spin for each mounted row: {spins:?}");
    assert_eq!(outs.len(), 2, "one stick-out spin for each mounted row: {spins:?}");
    assert!(turns.iter().all(|n| n.len() > "Turn (°) - ".len()), "each turn names its component: {turns:?}");
    assert!(!spins.iter().any(String::is_empty), "no spin of the window is unnamed: {spins:?}");
}

#[test]
fn the_lathe_orientation_combo_takes_its_row_name() {
    const TURNING: &str = "TN-1600-0R8";
    let mut h = Harness::builder().with_size(egui::vec2(1280.0, 1400.0)).build_ui_state(super::frame, ShellUi::seeded());
    h.run_steps(2);
    super::rack(&mut h.state_mut().state, &[TURNING]);
    h.run_steps(2);
    open_in_window(&mut h, TURNING);
    let combos = names(&h, Role::ComboBox);
    assert!(combos.iter().any(|n| n == "Lathe orientation"), "the orientation combo is named by its row: {combos:?}");
}
