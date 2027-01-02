//! **A touch at a corner of a flat face is read the same with a round edge
//! elsewhere in the face**: a block at random poses, its corner, an edge or a
//! side on a corner of an L's top, once with the top as it is and once with a
//! round face set in it, away from the block. The first is read by the piece
//! of the polygon at the corner and the second by the disc that its edges
//! clear ([`crate::link::FaceSector::cleared`]); and where the second says
//! that the two solids are clear, points of the block are looked for in the L.

#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use geom_core::{Band, Point3, Tol};
use test_utils::fuzz::{self, Rng};

use crate::test_support_fixtures::{
    FaceGeometry, describe_as_intersections, plant_disc_face, prism_ops,
};
use crate::{Body, ContactRecords, EntityId, ValidationError};

type V = [f64; 3];

/// The L, a corner of it square, two obtuse beside a corner cut off, and one
/// turning inwards.
const ELL: [(f64, f64); 7] = [
    (0.0, 0.0),
    (4.0, 0.0),
    (4.0, 1.0),
    (3.0, 2.0),
    (1.5, 2.0),
    (1.5, 5.0),
    (0.0, 5.0),
];

fn in_ell([x, y, z]: V, deep: f64) -> bool {
    let foot = x < 4.0 - deep && y < 2.0 - deep && (5.0 - x - y) > 2.0 * deep;
    let leg = x < 1.5 - deep && y < 5.0 - deep;
    (foot || leg) && [x, y, z].iter().all(|&c| c > deep) && z < 1.0 - deep
}

/// A block, its three edge directions and lengths, from one corner.
#[derive(Clone, Copy, Debug)]
struct Block {
    from: V,
    along: [V; 3],
    long: V,
}

impl Block {
    fn at(&self, of: V) -> V {
        core::array::from_fn(|i| {
            self.from[i] + (0..3).map(|k| self.along[k][i] * of[k]).sum::<f64>()
        })
    }
}

/// A quarter turn or none about each axis, and now and then one by an angle.
fn turned(r: &mut Rng) -> [V; 3] {
    let mut along = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for axis in [0, 1, 2] {
        let (s, c) = match r.below(6) {
            0 | 1 => (0.0, 1.0),
            2 => (1.0, 0.0),
            3 => (0.0, -1.0),
            4 => (-1.0, 0.0),
            _ => libm::sincos(r.range(0.0, 6.0)),
        };
        let (i, j) = ((axis + 1) % 3, (axis + 2) % 3);
        for v in &mut along {
            (v[i], v[j]) = (c * v[i] - s * v[j], s * v[i] + c * v[j]);
        }
    }
    along
}

/// A block whose corner, a point of an edge or a point of a side is on a
/// corner of the L's top, or off it by a few or a few tens of ε along one
/// axis, and which reaches no farther than 0.8 from it; and whether it is off.
fn block(r: &mut Rng) -> (Block, bool) {
    let (x, y) = ELL[r.below(ELL.len())];
    let along = turned(r);
    let long = core::array::from_fn(|_| r.range(0.2, 0.45));
    let inner = r.below(3);
    let touch: V = core::array::from_fn(|k| match (k < inner, r.below(2)) {
        (true, _) => long[k] * r.range(0.2, 0.8),
        (false, 0) => 0.0,
        (false, _) => long[k],
    });
    let from = [0.0; 3];
    let to = Block { from, along, long }.at(touch);
    let mut from = [x - to[0], y - to[1], 1.0 - to[2]];
    let off = r.below(3) == 0;
    if off {
        let by = [3.0, -3.0, 30.0, -30.0][r.below(4)];
        from[r.below(3)] += by * Tol::witness().eps();
    }
    (Block { from, along, long }, off)
}

/// The L and the block in one body, a round face set in the L's top or not.
fn scene(b: Block, holed: bool) -> Body<f64> {
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    prism_ops(
        &mut body,
        &ELL,
        (0.0, 1.0),
        Point3::new,
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    if holed {
        let up = |f| {
            crate::face_normal::face_outward_normal(&body, f)
                .unwrap()
                .vec()
                .z
                > 0.5
        };
        let top = body.faces().map(|(f, _)| f).find(|&f| up(f)).unwrap();
        let on = |l| body.get_loop(l).unwrap().face == top;
        let mut sides = body.half_edges();
        let at = sides.find(|(_, h)| on(h.parent_loop)).unwrap().0;
        drop(sides);
        plant_disc_face(&mut body, at, Point3::new(0.75, 1.0, 1.0), 0.125, tol);
    }
    let mut other = Body::<f64>::new();
    let [w, d, h] = b.long;
    let map = move |x, y, z| {
        let [x, y, z] = b.at([x, y, z]);
        Point3::new(x, y, z)
    };
    let foot = [(0.0, 0.0), (w, 0.0), (w, d), (0.0, d)];
    prism_ops(
        &mut other,
        &foot,
        (0.0, h),
        map,
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut other, tol);
    crate::graft_disjoint_all_keyed(&mut body, &other).unwrap();
    body
}

/// What the census says of the two solids.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Said {
    Clear,
    Overlap,
    Undecided,
}

fn said(body: &Body<f64>) -> Said {
    let band = Band::linear(Tol::witness()).unwrap();
    let findings = super::census_and_certify(
        body,
        &ContactRecords::default(),
        band,
        Tol::witness(),
        <f64 as crate::props::AtRestPolicy>::region_lane(),
    );
    let mut said = Said::Clear;
    for e in &findings {
        match e {
            ValidationError::CensusUndecidable {
                a: EntityId::Solid(_),
                ..
            }
            | ValidationError::CensusUndecidable {
                a: EntityId::Face(_),
                ..
            } => {
                said = Said::Undecided;
            }
            ValidationError::InstanceInterference { .. }
            | ValidationError::TouchInterference { .. }
            | ValidationError::SameSideInterference { .. } => return Said::Overlap,
            e if super::census_interference_solids(body, e).is_some() => return Said::Overlap,
            _ => {}
        }
    }
    said
}

/// **The round face changes no answer about the two solids**, and what is
/// said to be clear is clear. Red where a corner's disc turns the wrong way
/// round, or runs from the wrong edge, or a corner still refuses.
#[test]
fn a_corner_of_a_face_with_a_round_edge_is_read_as_the_polygons() {
    let mut r = fuzz::pinned("holed_corners", 0x40E5);
    let (mut clear, mut overlap, mut lost) = (0, 0, 0);
    for i in 0..fuzz::scaled(40) {
        let (b, off) = block(&mut r);
        let [plain, holed] = [false, true].map(|holed| said(&scene(b, holed)));
        let what = format!("{i}: {plain:?} and {holed:?} of {b:?}");
        clear += usize::from(holed == Said::Clear);
        overlap += usize::from(holed == Said::Overlap);
        lost += usize::from(!off && holed == Said::Undecided && plain != Said::Undecided);
        let kept = holed == plain || Said::Undecided == holed || plain == Said::Undecided;
        assert!(kept, "{what}");
        if holed == Said::Clear {
            // What the band lets two solids at rest run into each other by.
            let deep = 11.0 * Tol::witness().eps();
            for _ in 0..400 {
                let of = b.long.map(|l| l * r.range(0.0, 1.0));
                assert!(!in_ell(b.at(of), deep), "{what}: {of:?} is in both");
            }
        }
    }
    println!("clear {clear}, overlap {overlap}, undecided with the round face alone {lost}");
    assert_eq!(lost, 0);
    assert!(clear > 5 && overlap > 5, "{clear} {overlap}");
}
