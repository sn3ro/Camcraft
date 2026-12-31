//! The depth of a block in the screw housing, with numbers worked out by hand (#10034).

use super::depth;
use crate::vise::{self, ViseParams};

fn vise() -> ViseParams {
    vise::size("100 mm").expect("the 100 mm vise").half_open()
}

/// The corners of a box with these ranges in the frame of the vise, in the order of
/// `seat_check_bed::corners`: bit 1 is X, bit 2 is Y, bit 4 is Z.
fn boxed([x, y, z]: [(f64, f64); 3]) -> [[f64; 3]; 8] {
    std::array::from_fn(|k| [[x.0, x.1][k & 1], [y.0, y.1][(k >> 1) & 1], [z.0, z.1][(k >> 2) & 1]])
}

/// A plate that goes past the housing on both sides, its front end and below its floor: the
/// way out is the whole way, and a clamp to the housing would read the width of the housing
/// for a side (125 mm) and the height of the housing for the top (20 mm).
#[test]
fn a_bar_that_goes_past_the_housing_has_further_to_go() {
    let p = vise();
    let front = p.jaw_body_depth - p.length;
    let half = 0.5 * p.width;
    assert!((p.width - 125.0).abs() < 1e-9 && (p.housing_length - 35.0).abs() < 1e-9 && (p.housing_height - 20.0).abs() < 1e-9, "{p:?}");
    let plate = boxed([(-half - 1.0, half + 1.0), (front - 300.0, front + p.housing_length + 300.0), (-200.0, 30.0)]);
    // Sides: 126 mm. Back and front: 335 mm. Up: 20 + 200 mm.
    let deep = depth(&p, &plate).expect("in the housing");
    assert!((deep - 126.0).abs() < 1e-9, "{deep}");
    // The same plate with its x ends inside the housing has the side way of its own part (120 mm).
    let inside = boxed([(-half + 5.0, half - 5.0), (front - 300.0, front + p.housing_length + 300.0), (-200.0, 30.0)]);
    let deep = depth(&p, &inside).expect("in the housing");
    assert!((deep - 120.0).abs() < 1e-9, "{deep}");
}
