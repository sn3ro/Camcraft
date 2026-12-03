//! #1122: the seam helpers that the common operation tabs added keep the
//! behaviour of the raw calls that they replace: a wrapped row and a
//! read-out keep their text, a read-out takes no selection, and a choice
//! button shows its state and takes a click only while it is enabled.
//! Provenance: our own tests over our own wrappers; no vendor material.

#[derive(Default)]
struct OpsProbe {
    on_hits: usize,
    off_hits: usize,
}

#[test]
fn the_operation_tab_seam_helpers_keep_clicks_text_and_state() {
    use egui::accesskit::{Role, Toggled};
    use crate::egui_app::test_harness::Harness;
    use egui_kittest::kittest::{NodeT, Queryable};

    let mut h = Harness::builder().with_size(egui::Vec2::new(480.0, 240.0)).build_ui_state(
        |ui, p: &mut OpsProbe| {
            super::list_row_wrapped(ui, "Boundary settings do not apply to it: the kind cuts holes.");
            super::readout(ui, "Setup 1 offset: X 0.000 Y 0.000 Z 0.000");
            if super::choice_button_enabled(ui, true, true, "Include").clicked() {
                p.on_hits += 1;
            }
            if super::choice_button_enabled(ui, false, false, "Exclude").clicked() {
                p.off_hits += 1;
            }
        },
        OpsProbe::default(),
    );
    h.run();

    for text in ["Boundary settings do not apply to it: the kind cuts holes.", "Setup 1 offset: X 0.000 Y 0.000 Z 0.000"] {
        assert!(h.query_by_label(text).is_some(), "{text} is on the page");
    }
    let toggled = |label: &str| {
        h.root()
            .children_recursive()
            .find(|n| n.accesskit_node().role() == Role::Button && n.accesskit_node().label().as_deref() == Some(label))
            .and_then(|n| n.accesskit_node().toggled())
    };
    assert_eq!(toggled("Include"), Some(Toggled::True), "the selected choice says so");
    assert_eq!(toggled("Exclude"), Some(Toggled::False), "the other choice says so");

    h.get_by_label("Include").click();
    h.get_by_label("Exclude").click();
    h.run();
    assert_eq!(h.state().on_hits, 1, "an enabled choice takes a click");
    assert_eq!(h.state().off_hits, 0, "a greyed-out choice takes no click");
}

/// An optional group's switch has no visible caption: the seam names it
/// "Use {title}", so a screen reader reads more than "check box".
#[test]
fn an_optional_groups_switch_is_named_by_its_group() {
    use egui::accesskit::Role;
    use crate::egui_app::test_harness::Harness;
    use egui_kittest::kittest::{NodeT, Queryable};

    let mut h = Harness::builder().with_size(egui::Vec2::new(480.0, 200.0)).build_ui_state(
        |ui, on: &mut bool| {
            super::group(ui, "Retract Z", Some(on), |ui| super::list_row(ui, "Offset 10.0 mm"));
        },
        false,
    );
    h.run();
    let unnamed = h.root().children_recursive().any(|n| {
        let a = n.accesskit_node();
        a.role() == Role::CheckBox && a.label().is_none_or(|l| l.is_empty())
    });
    assert!(!unnamed, "no check box without a name");
    h.get_by_role_and_label(Role::CheckBox, "Use Retract Z").click();
    h.run();
    assert!(*h.state(), "the named switch is the group's switch");
}

#[derive(Default)]
struct MachineProbe {
    text: String,
    slots: u32,
    sized_hits: usize,
    filled_hits: usize,
    off_hits: usize,
}

/// The helpers that the machine pages added draw what `ui.add` drew: a
/// text field and a number field (the seam's numeric field, #5038) take input, a sized button keeps its
/// size, and a filled button takes a click only while it is enabled.
#[test]
fn the_machine_seam_helpers_keep_input_size_and_clicks() {
    use egui::accesskit::Role;
    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT, Queryable};

    let mut h = Harness::builder().with_size(egui::Vec2::new(480.0, 240.0)).build_ui_state(
        |ui, p: &mut MachineProbe| {
            let t = super::text_field(ui, egui::TextEdit::singleline(&mut p.text).desired_width(120.0));
            crate::egui_app::fields::named(t, "Machine model");
            // #5038: a number field outside a row is the seam's numeric field.
            let field = crate::egui_app::fields::numeric::Field { suffix: " slots", ..crate::egui_app::fields::numeric::Field::new(1.0) };
            let d = crate::egui_app::fields::numeric::add(ui, &mut p.slots, 0..=u32::MAX, field);
            crate::egui_app::fields::named(d, "Tool changer slots");
            if super::button_sized(ui, egui::Vec2::new(150.0, 24.0), "Load machine (.mch)").clicked() {
                p.sized_hits += 1;
            }
            if super::button_enabled_fill(ui, true, "New blank", Some(egui::Color32::from_rgb(40, 90, 160))).clicked() {
                p.filled_hits += 1;
            }
            if super::button_enabled_fill(ui, false, "Edit machine", None).clicked() {
                p.off_hits += 1;
            }
        },
        MachineProbe::default(),
    );
    h.run();

    let sized = h.get_by_label("Load machine (.mch)").rect();
    assert!((sized.width() - 150.0).abs() < 1.0, "the sized button keeps its width: {sized:?}");
    h.get_by_role_and_label(Role::TextInput, "Machine model").click();
    h.run();
    h.get_by_role_and_label(Role::TextInput, "Machine model").type_text("VMC-1");
    h.run();
    assert_eq!(h.state().text, "VMC-1", "the text field takes input");
    assert!(
        h.root().children_recursive().any(|n| n.accesskit_node().role() == Role::SpinButton
            && n.accesskit_node().label().as_deref() == Some("Tool changer slots")),
        "the number field is drawn and named"
    );
    h.get_by_label("Load machine (.mch)").click();
    h.get_by_label("New blank").click();
    h.get_by_label("Edit machine").click();
    h.run();
    assert_eq!(h.state().sized_hits, 1);
    assert_eq!(h.state().filled_hits, 1, "an enabled filled button takes a click");
    assert_eq!(h.state().off_hits, 0, "a greyed-out button takes no click");
}

#[derive(Default)]
struct ToolLibraryProbe {
    on: bool,
    off: bool,
    row_hits: usize,
    glyph_hits: usize,
}

/// The helpers that the tool library added draw what `ui.add` drew: a
/// tick takes a click only while it is enabled, a pick-list row and a
/// frameless glyph take clicks, and a rule draws between two columns.
#[test]
fn the_tool_library_seam_helpers_keep_ticks_rows_and_glyphs() {
    use egui::accesskit::Role;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    let mut h = Harness::builder().with_size(egui::Vec2::new(480.0, 240.0)).build_ui_state(
        |ui, p: &mut ToolLibraryProbe| {
            super::checkbox_enabled(ui, true, &mut p.on, "Convert T1");
            super::checkbox_enabled(ui, false, &mut p.off, "Convert T2");
            if super::selectable_row(ui, false, "BT40 holder").clicked() {
                p.row_hits += 1;
            }
            ui.horizontal(|ui| {
                super::list_row(ui, "left");
                super::vertical_rule(ui, 40.0);
                super::list_row(ui, "right");
            });
            let g = super::glyph_button(ui, "×");
            g.widget_info(|| egui::WidgetInfo::labeled(Role::Button, true, "Close window"));
            if g.clicked() {
                p.glyph_hits += 1;
            }
        },
        ToolLibraryProbe::default(),
    );
    h.run();

    h.get_by_role_and_label(Role::CheckBox, "Convert T1").click();
    h.get_by_role_and_label(Role::CheckBox, "Convert T2").click();
    h.get_by_label("BT40 holder").click();
    h.get_by_role_and_label(Role::Button, "Close window").click();
    h.run();
    let p = h.state();
    assert!(p.on, "an enabled tick takes a click");
    assert!(!p.off, "a greyed-out tick takes no click");
    assert_eq!(p.row_hits, 1, "a pick-list row takes a click");
    assert_eq!(p.glyph_hits, 1, "the glyph button takes a click");
    let (l, r) = (h.get_by_label("left").rect(), h.get_by_label("right").rect());
    assert!(r.left() - l.right() >= 8.0, "the rule keeps its width between the columns: {l:?} {r:?}");
}

/// The fixtures added `list_row_enabled`: a choice that does not apply
/// is drawn greyed out, and an enabled one as a plain row.
#[test]
fn the_fixture_seam_helper_greys_out_a_row_that_does_not_apply() {
    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT, Queryable};

    let mut h = Harness::builder().with_size(egui::Vec2::new(320.0, 120.0)).build_ui(|ui| {
        super::list_row_enabled(ui, false, "Fit to the vise");
        super::list_row_enabled(ui, true, "Fit to the stock");
    });
    h.run();
    assert!(h.get_by_label("Fit to the vise").accesskit_node().is_disabled(), "a row that does not apply is greyed out");
    assert!(!h.get_by_label("Fit to the stock").accesskit_node().is_disabled(), "an enabled row is a plain row");
}
