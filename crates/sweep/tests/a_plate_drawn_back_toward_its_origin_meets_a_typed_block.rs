//! **A plate drawn down from far up meets a block typed at its corner.**
//! The outline comes down hundreds of metres to near zero, runs along a
//! nearly level leg until a height, and goes up. Its corner is fixed by
//! those numbers, and a block typed there shares the plate's side: the two
//! unite into one solid. Were the corner moved by a rounding at the size of
//! the way down, which the level leg's slope multiplies, the union would
//! be two solids with no refusal (`profile`'s `path::pose`).
#![allow(clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::{AtY, ClosedLoop, ConstructedProfile, PathError, SketchPlane, Start, start};
use sweep::{ExtrudeSide, Extrusion, extrude};

fn tol() -> Tol {
    Tol::witness()
}

/// The outline `drawn`, two metres thick.
fn thick(drawn: ClosedLoop<f64>, what: &str) -> topo::AtRestBody<f64> {
    let profile = ConstructedProfile::new(SketchPlane::xy(), vec![drawn.loop_])
        .validate(tol())
        .unwrap_or_else(|e| panic!("{what}: {e:?}"));
    extrude(
        &profile,
        Extrusion::straight(2.0, ExtrudeSide::Along),
        tol(),
    )
    .unwrap_or_else(|e| panic!("{what}: {e:?}"))
    .body
}

/// Down from `far` by `down`, along `slope` until the height `to`, up to
/// 300 m and back.
fn plate(far: f64, down: f64, slope: f64, to: f64) -> Result<ClosedLoop<f64>, PathError<f64>> {
    start(Point2::new(0.0, far))
        .toward(0.0, -1.0, tol())?
        .line(down, tol())?
        .toward(1.0, slope, tol())?
        .line_to(AtY(to), tol())?
        .toward(0.0, 1.0, tol())?
        .line_to(AtY(300.0), tol())?
        .line_to(Point2::new(0.5, far), tol())?
        .line_to(Start, tol())
}

/// A block 10 m wide from the corner `(x, y)` up to 300 m.
fn block(x: f64, y: f64) -> Result<ClosedLoop<f64>, PathError<f64>> {
    start(Point2::new(x, y))
        .line_to(Point2::new(x + 10.0, y), tol())?
        .line_to(Point2::new(x + 10.0, 300.0), tol())?
        .line_to(Point2::new(x, 300.0), tol())?
        .line_to(Start, tol())
}

#[test]
fn a_plate_drawn_back_toward_its_origin_joins_a_block_typed_at_its_corner() {
    for far in [600.807, 950.065] {
        for (slope, run) in [
            (1e-2, 60.0),
            (1e-3, 60.0),
            (1e-4, 60.0),
            (1e-5, 60.0),
            (2e-6, 90.0),
            (5e-7, 90.0),
        ] {
            // A rise that the band can hardly tell is another question.
            if slope * run < 50.0 * tol().k() * tol().eps() {
                continue;
            }
            let down = far - 0.05;
            // Exact: the two are near each other.
            let low = far - down;
            let to = low + slope * run;
            let x = (to - low) / slope;
            let what = format!("from {far} along {slope}");
            let drawn =
                plate(far, down, slope, to).unwrap_or_else(|e| panic!("{what}: the plate: {e}"));
            let typed = block(x, to).unwrap_or_else(|e| panic!("{what}: the block: {e}"));
            let united = topo::union(&thick(drawn, &what), &thick(typed, &what), tol())
                .unwrap_or_else(|e| panic!("{what}: {e:?}"));
            let solids = united.body().expect("a body").body.solids().count();
            assert_eq!(solids, 1, "{what}: the block stands apart from the plate");
        }
    }
}
