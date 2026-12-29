//! A 2D Contour on a DXF sketch keeps the note of a held closed loop when an open chain follows (#9483).
//! Gate map: covers app::operation (contour_sketch, tab_stock), motion::machining2d (the held loop's note).
//! Provenance: synthetic ASCII DXF geometry from the issue's smallest job; no vendor material consulted.

use super::sketch_area_lost_loop::{rect_entity, world_with};
use super::*;

use camcraft_app::machining2d::TABS_HELD_NOTE;

/// An open run on `layer` along Y = `y`, from X 10 to X 30, off to the side of the square.
fn run_entity(layer: &str, y: f64) -> String {
    format!("0\nLINE\n8\n{layer}\n10\n10\n20\n{y}\n11\n30\n21\n{y}\n")
}

/// The contour's notes: a 2 x 2 mm square that four 5 mm tabs fill, a 10 mm mill, and two open runs at Y-25 and Y25.
fn notes() -> Vec<String> {
    let mut entities = vec![rect_entity("sq", (-1.0, -1.0, 1.0, 1.0))];
    entities.extend([run_entity("lo", -25.0), run_entity("hi", 25.0)]);
    let (world, mut history) = world_with(&entities);
    let tool = catalog().into_iter().find(|(n, _)| *n == "EM-1000-4FL").map(|(_, t)| t).expect("catalog tool");
    run(&world, &mut history, AddTool::new(&world, "EM-1000-4FL", tool), "tool");
    let mut params = stock_contour_params();
    if let OpParams::Contour { top_z, bottom_z, tab_count, tab_width, tab_height, .. } = &mut params {
        // The tab top (Z 10, with the 1 mm under the stock) is the stock top, so every level lies in the tab band and the held loop has no move.
        *top_z = Height::of(HeightReference::TopOfStock, 0.0);
        *bottom_z = Height::of(HeightReference::TopOfStock, -11.0);
        (*tab_count, *tab_width, *tab_height) = (4, 5.0, 10.0);
    }
    let (_, sk) = sketch::find(&world, "part").expect("profile sketch");
    let picks = ["sq", "lo", "hi"]
        .iter()
        .map(|l| {
            let chains = sk.data.chains().by_layer(l);
            let feature = if *l == "sq" { FeatureSel::SketchLayer((*l).into()) } else { FeatureSel::SketchChain(chains[0].id()) };
            GeoSel { entity: "part".into(), feature }
        })
        .collect();
    run(&world, &mut history, CreateOperation::new(&world, "Cut", "EM-1000-4FL", SrcRef::Selection(picks), params), "create");
    run(&world, &mut history, GenerateOperation::new(&world, "Cut"), "generate");
    let entity = model::find_by_name(&world, "Cut").expect("operation");
    assert_eq!(operation::status_of(&world, &entity), OpStatus::Ok, "the contour should generate");
    model::toolpath_of(&world, &entity).expect("cached toolpath").path.notes.clone()
}

fn held(notes: &[String]) -> Vec<&String> {
    notes.iter().filter(|n| n.starts_with("tabs:") && n.ends_with(TABS_HELD_NOTE)).collect()
}

#[test]
fn a_held_loop_keeps_its_tab_note_when_open_chains_follow() {
    let notes = notes();
    assert_eq!(held(&notes).len(), 1, "one held-loop note after the open chains: {notes:?}");
    assert_eq!(notes.iter().filter(|n| n.starts_with("Open chain")).count(), 2, "both open runs are cut: {notes:?}");
}
