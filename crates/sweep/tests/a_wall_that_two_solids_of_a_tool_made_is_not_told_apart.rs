//! **A round wall that two overlapping solids of a cut's tool made, dropped
//! whole, is not said to be both solids'.** The part is a saddle that rests on
//! the wall. Its own inner face stays, and the tool's wall is dropped for it.
//! The cut that would divide that wall where the saddle ends closes a ring on a
//! round face, which it cannot place, so the wall is in an uncut row
//! ([`topo::BooleanNaming::uncut`]). No region of the result is there to read
//! against each solid's own wall, and [`topo::Holdings`] refuses the row.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use geom_core::{Band, Point2, Tol};
use sweep::test_support::{finished, prism_at};
use topo::{AtRestBody, Body, BooleanResult, Held, HeldRefusal};

// Gated to where a cut's uncut row is stated in its tool's faces.
test_utils::gated_to![
    "crates/topo/src/boolean/fate.rs",
    "crates/topo/src/boolean/holdings.rs",
    "crates/topo/src/boolean/material.rs",
];

fn tol() -> Tol {
    Tol::witness()
}

/// The point at `angle` on the circle of radius `r` about the z axis.
fn at(r: f64, angle: f64) -> Point2<f64> {
    Point2::new(r * angle.cos(), r * angle.sin())
}

/// A sector of the unit disc, `sweep` under half a turn, over `z`.
fn sector(from: f64, sweep: f64, z: (f64, f64)) -> Body<f64> {
    let outline = vec![
        (at(1.0, from), (sweep / 4.0).tan()),
        (at(1.0, from + sweep), 0.0),
        (Point2::new(0.0, 0.0), 0.0),
    ];
    prism_at(outline, z.0, z.1 - z.0, tol())
}

/// The two solids as one body, with the contacts that it has at rest.
fn both(a: Body<f64>, b: &Body<f64>) -> AtRestBody<f64> {
    let mut body = a;
    topo::graft_disjoint_all_keyed(&mut body, b).unwrap();
    let bare = finished("the tool", body, tol());
    let groups: BTreeMap<_, u32> = bare.solids().map(|(s, _)| s).zip(0..).collect();
    let recorded = topo::record_at_rest(
        &bare,
        &topo::ContactRecords::default(),
        |records| {
            topo::validate_pseudomanifold(&bare, records, tol())
                .err()
                .unwrap_or_default()
        },
        &|s| groups.get(&s).copied(),
        Band::linear(tol()).unwrap(),
    );
    let built = topo::Built::of(bare.into_body()).recording(recorded.records);
    <f64 as topo::AtRestPolicy>::finish(built, tol()).unwrap()
}

/// Red where the row is answered with every face that made the wall.
#[test]
fn a_dropped_wall_of_two_solids_is_unread_and_of_one_is_that_ones() {
    let (from, sweep) = (0.5_f64, 0.8_f64);
    let bulge = (sweep / 4.0).tan();
    let saddle = vec![
        (at(1.0, from + sweep), -bulge),
        (at(1.0, from), 0.0),
        (at(1.7, from), bulge),
        (at(1.7, from + sweep), 0.0),
    ];
    let saddle = finished("the saddle", prism_at(saddle, -0.8, 1.6, tol()), tol());
    let wide = || sector(0.0, 1.6, (-2.0, 2.0));
    let one = finished("a sector", wide(), tol());
    let two = both(wide(), &sector(0.9, 1.7, (-2.5, 2.3)));
    for (what, tool) in [("one", &one), ("two", &two)] {
        let Ok(BooleanResult::Body(out)) = topo::subtract(&saddle, tool, tol()) else {
            panic!("{what}: the cut builds")
        };
        let [row] = &out.naming.uncut[..] else {
            panic!("{what}: one wall is uncut: {:?}", out.naming.uncut)
        };
        assert_eq!(row.operand, topo::Operand::B, "{what}");
        let [held] = out.holdings.uncut_rows() else {
            panic!("{what}: a holding of each row")
        };
        match held {
            Held::Refused(HeldRefusal::UncutRemainder { face }) => {
                assert_eq!((what, *face), ("two", row.face));
            }
            Held::Faces(faces) => assert_eq!((what, faces.len()), ("one", 1)),
            other => panic!("{what}: {other:?}"),
        }
    }
}
