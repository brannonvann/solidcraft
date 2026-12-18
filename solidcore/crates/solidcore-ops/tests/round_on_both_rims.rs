//! A concave round wider than both faces beside its edge, at the foot of a wall that stands on a
//! narrow ledge: its ball touches neither face, so it rolls on the wall's top edge and the
//! ledge's rim at once, a cylinder through both, and the wall's side and the ledge go. It was
//! refused as larger than its faces allow: each rim was tried alone, which leaves the other
//! side's contact off its face, and the plane solve between the two rims' pipes ran off them
//! from the middle of their fans.

#![allow(clippy::unwrap_used, clippy::panic, clippy::disallowed_methods)] // test: the closed form uses trigonometry

mod common;

use common::{all_fixes, edge_at, volume};
use solidcore_ops::boolean::boolean;
use solidcore_ops::{blend, make_box, Blend, Body, BooleanOp, CheckLevel, Corners};

/// The wall's height over the ledge.
const WALL: f64 = 23.0;
/// The ledge's width beside the wall.
const LEDGE: f64 = 7.0;
/// The length of the edge.
const LENGTH: f64 = 60.0;

/// A block 39 wide and 62 high with a wall 32 wide and 23 high on it: the ledge beside the wall
/// is 7 wide. The concave edge at the wall's foot runs along y at (32, y, 62).
fn ledge() -> Body {
    let base = make_box([0.0, 0.0, 0.0], [32.0 + LEDGE, LENGTH, 62.0]).unwrap();
    let wall = make_box([0.0, 0.0, 62.0], [32.0, LENGTH, WALL]).unwrap();
    boolean(base, wall, BooleanOp::Union).unwrap().unwrap()
}

/// What the round adds: the triangle between the edge and the two rims, less the circular
/// segment the arc of radius `r` cuts off it (the arc bows toward the edge), times the length.
fn added(r: f64) -> f64 {
    let chord = WALL.hypot(LEDGE);
    let angle = 2.0 * (chord / (2.0 * r)).asin();
    LENGTH * (0.5 * WALL * LEDGE - 0.5 * r * r * (angle - angle.sin()))
}

fn rounded(r: f64) -> (f64, usize) {
    let b = ledge();
    let before = volume(&b);
    blend(
        &b,
        Blend::Round,
        &[edge_at(&b, [32.0, 30.0, 62.0])],
        &[r],
        &[],
        Corners::Filled,
    )
    .unwrap_or_else(|e| panic!("r {r}: {e}"));
    let report = b.check(CheckLevel::All).unwrap();
    assert!(report.is_valid(), "r {r}: {report}");
    (volume(&b) - before, b.counts().unwrap()[0])
}

/// A ball that touches neither face runs from rim to rim: the wall's side and the ledge go, so
/// the body has 7 faces, and the volume is the closed form's. r 150 is a design's.
#[test]
fn a_round_wider_than_both_faces_runs_from_rim_to_rim() {
    all_fixes();
    for r in [100.0, 150.0, 300.0, 1000.0] {
        let (gained, faces) = rounded(r);
        assert!(
            (gained - added(r)).abs() <= 1e-7 * added(r),
            "r {r}: {gained}, expected {}",
            added(r)
        );
        assert_eq!(faces, 7, "r {r}");
    }
}

/// A round whose ball still touches the wall below its top keeps rolling on the wall, and ends
/// on the ledge's rim, as before: 8 faces, the wall's side kept above the round.
#[test]
fn a_round_that_touches_the_wall_is_unchanged() {
    all_fixes();
    for (r, expected) in [(40.0, 3_044.967_756_819_184), (41.0, 3_089.594_111_169_485)] {
        let (gained, faces) = rounded(r);
        assert!((gained - expected).abs() <= 1e-6, "r {r}: {gained}");
        assert_eq!(faces, 8, "r {r}");
    }
}

/// A ball through both rims that meets the wall's top within the tangency tolerance (10 degrees)
/// of the wall's side is still refused, as a ball rolled onto two edges at once was before
/// (`l_bracket_past_both_faces_refuses_round`): at r 50 it meets it at 3 degrees.
#[test]
fn a_ball_through_both_rims_nearly_along_the_wall_is_still_refused() {
    all_fixes();
    let b = ledge();
    let refused = blend(
        &b,
        Blend::Round,
        &[edge_at(&b, [32.0, 30.0, 62.0])],
        &[50.0],
        &[],
        Corners::Filled,
    );
    assert!(refused.is_err(), "r 50 built");
}
