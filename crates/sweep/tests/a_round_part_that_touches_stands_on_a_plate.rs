//! **A round part that touches a flat one, or another round one, along a line
//! stands on a plate** (`topo`'s `boolean::loop_touch`).
//!
//! A circle and a side touch inside both, where neither has a vertex, so the
//! record of the two walls' touch names two edges of the floor. Each gets a
//! vertex where they touch, and the floor is then joined and divided as between
//! flat parts, into regions that end in a cusp at the line.
//!
//! The parts hang under a lid, so each lump is one solid.

#![allow(clippy::unwrap_used, clippy::panic)]

use crate::a_face_whose_loops_touch_is_divided_there::over;
use crate::a_face_whose_loops_touch_is_divided_there::{
    At, CUT, FRAME, HOLE, PLATE, Pose, Solid, area, faces_up_at, holds, made, right_of_the_cut,
};
use crate::a_join_builds_one_body_in_every_order::tol;
use core::f64::consts::{FRAC_1_SQRT_2, PI, SQRT_2, TAU};
use geom_core::k_stats::{Bracket, Verdict};
use geom_core::{Affine3, Bounds, Decide, Point2, Point3, Real, Tol, Vec3};
use sweep::test_support::prism_at;
use topo::test_support::finished;
use topo::{AtRestBody, BooleanError, BooleanOp, BooleanResult};

/// A round part: its centre, its radius, and in how many arcs.
#[derive(Clone, Copy)]
struct Disc(At, f64, usize);

impl Disc {
    /// The area of it right of the line `x = 0.1`.
    fn right(self) -> f64 {
        let Self(c, r, _) = self;
        let d = (CUT - c.0).clamp(-r, r);
        r * r * (d / r).acos() - d * (r * r - d * d).sqrt()
    }

    fn solid(self, pose: Pose, z: At) -> Solid {
        let Self(c, r, arcs) = self;
        let turn = TAU / arcs as f64;
        // No arc ends where a disc below touches.
        let at = |i: usize| (0.3 + turn * i as f64).sin_cos();
        let corners: Vec<At> = (0..arcs)
            .map(|i| (c.0 + r * at(i).1, c.1 + r * at(i).0))
            .collect();
        pose.bulged(&corners, (turn / 4.0).tan(), z)
    }
}

/// Parts of height 1 under a lid.
struct Lump {
    name: &'static str,
    hole: Vec<At>,
    blocks: Vec<Vec<At>>,
    discs: Vec<Disc>,
    lids: Vec<Vec<At>>,
    /// How many regions the plate's top is in between the parts, the one round
    /// about them all with them.
    regions: usize,
}

impl Lump {
    fn build(&self, pose: Pose) -> Solid {
        let z = (1.0, 2.0);
        let unite = |lump: Solid, part: Solid| made(BooleanOp::Union, &lump, &part, self.name).body;
        let frame = (!self.hole.is_empty()).then(|| {
            let (all, hole) = (pose.prism(&FRAME, z), pose.prism(&self.hole, (0.5, 2.5)));
            made(BooleanOp::Subtract, &all, &hole, "the frame").body
        });
        let blocks = self.blocks.iter().map(|b| pose.prism(b, z));
        let lids = self.lids.iter().map(|lid| pose.prism(lid, (2.0, 3.0)));
        let discs = self.discs.iter().map(|disc| disc.solid(pose, z));
        let parts = frame.into_iter().chain(blocks).chain(lids).chain(discs);
        parts.reduce(unite).unwrap()
    }

    /// The areas of its section and of its lids, and what of each is right of
    /// the cut.
    fn areas(&self) -> [[f64; 2]; 2] {
        let of = |read: &dyn Fn(&[At]) -> f64, round: &dyn Fn(Disc) -> f64| {
            let blocks: f64 = self.blocks.iter().map(|b| read(b)).sum();
            let discs: f64 = self.discs.iter().map(|&d| round(d)).sum();
            let frame = match self.hole.is_empty() {
                true => 0.0,
                false => read(&FRAME) - read(&self.hole),
            };
            [
                blocks + discs + frame,
                self.lids.iter().map(|lid| read(lid)).sum(),
            ]
        };
        let all = of(&area, &|Disc(_, r, _)| PI * r * r);
        let right = of(&|p| area(&right_of_the_cut(p)), &Disc::right);
        [[all[0], right[0]], [all[1], right[1]]]
    }
}

/// How far each side of the frame's hole is from its middle.
const SIDE: f64 = 1.5 * FRAC_1_SQRT_2;

fn lumps() -> Vec<Lump> {
    let framed = |name, discs, regions| Lump {
        name,
        hole: HOLE.to_vec(),
        blocks: Vec::new(),
        discs,
        lids: vec![FRAME.to_vec()],
        regions,
    };
    let at = |d: f64| (d * FRAC_1_SQRT_2, d * FRAC_1_SQRT_2);
    let (r, s) = (0.4, 0.3);
    let corner = (0.0, SQRT_2 * (SIDE - r));
    let half = |lo: f64, hi: f64| vec![(lo, -1.0), (hi, -1.0), (hi, 1.0), (lo, 1.0)];
    vec![
        framed("no touch", vec![Disc((0.1, 0.1), r, 3)], 2),
        framed("a side", vec![Disc(at(SIDE - r), r, 2)], 2),
        framed("a corner's two sides", vec![Disc(corner, r, 3)], 3),
        Lump {
            hole: vec![(0.4, -1.0), (0.4, 0.4), (-0.4, 0.4), (-0.4, -1.0)],
            ..framed("three sides", vec![Disc((0.0, 0.0), r, 3)], 4)
        },
        framed("all four sides", vec![Disc((0.0, 0.0), SIDE, 3)], 5),
        framed(
            "two discs",
            vec![Disc((-0.2, 0.1), r, 3), Disc((-0.2 + r + s, 0.1), s, 2)],
            2,
        ),
        framed(
            "two discs and a side of each",
            vec![Disc(at(SIDE - r), r, 3), Disc(at(SIDE - 2.0 * r - s), s, 2)],
            2,
        ),
        Lump {
            lids: vec![half(-1.0, -0.2), half(0.3, 1.0)],
            ..framed("two lids", vec![Disc(corner, r, 3)], 3)
        },
        Lump {
            name: "from outside, no frame",
            hole: Vec::new(),
            blocks: vec![vec![(-1.0, -0.8), (-0.2, -0.8), (-0.2, 0.8), (-1.0, 0.8)]],
            discs: vec![Disc((r - 0.2, 0.05), r, 3)],
            lids: vec![half(-1.0, 1.0)],
            regions: 1,
        },
        Lump {
            name: "two discs, no frame",
            hole: Vec::new(),
            blocks: Vec::new(),
            discs: vec![Disc((-0.2, 0.1), r, 3), Disc((-0.2 + r + s, 0.1), s, 2)],
            lids: vec![half(-1.0, 1.0)],
            regions: 1,
        },
    ]
}

/// **On a plate, whichever operand comes first**: red where the step reads no
/// record of two edges, which refuses all but the disc that touches nothing.
#[test]
fn a_round_part_that_touches_stands_on_a_plate() {
    for pose in [Pose { turned: false }, Pose { turned: true }] {
        for lump in lumps() {
            let name = lump.name;
            let solid = lump.build(pose);
            let [[all, right], [lid, lid_right]] = lump.areas();
            let plate = [area(&PLATE), area(&right_of_the_cut(&PLATE))];
            let want = [plate[0] + all + lid, plate[1] + right + lid_right];
            let low = pose.prism(&PLATE, (0.0, 1.0));
            for (a, b) in [(&solid, &low), (&low, &solid)] {
                let on = made(BooleanOp::Union, a, b, name).body;
                holds(&on, pose, want, name);
                assert_eq!(faces_up_at(&on, 1.0), lump.regions, "{name}: the floor");
            }
        }
    }
}

/// The hole of a frame at `x = 1`, a disc of radius ½ in three arcs whose
/// centre is `out` past where it touches that side and `along` it, both under a
/// lid, on a plate: the verdicts of the union with the plate, the records and how
/// many faces, or `None` where a step is refused or a reading of that union escalates.
fn boxed<T>(out: T, along: T, swapped: bool) -> Option<(Vec<Verdict>, Vec<String>, usize)>
where
    T: topo::AtRestPolicy<Finished = AtRestBody<T>> + Decide + Bounds,
{
    let tol = Tol::witness();
    let k = T::from_f64;
    let prism = |sides: Vec<(Point2<T>, T)>, z: At| {
        let body = prism_at::<T>(sides, k(z.0), k(z.1 - z.0), tol);
        finished("a prism", body, tol)
    };
    let square = |h: f64| {
        let corners = [(-h, -h), (h, -h), (h, h), (-h, h)];
        corners
            .map(|(x, y)| (Point2::new(k(x), k(y)), k(0.0)))
            .to_vec()
    };
    let round = (0..3).map(|i| {
        let (y, x) = (0.4 + TAU * f64::from(i) / 3.0).sin_cos();
        let at = Point2::new(k(0.5 + 0.5 * x) + out, k(0.2 + 0.5 * y) + along);
        (at, k((TAU / 12.0).tan()))
    });
    let body = |r| match r {
        Ok(BooleanResult::Body(b)) => Some(b),
        _ => None,
    };
    let lump = || {
        let z = (1.0, 2.0);
        let hole = prism(square(1.0), (0.5, 2.5));
        let frame = body(topo::subtract(&prism(square(2.0), z), &hole, tol))?;
        let lid = prism(square(2.0), (2.0, 3.0));
        let hat = body(topo::union(&frame.body, &lid, tol))?;
        body(topo::union(&hat.body, &prism(round.collect(), z), tol))
    };
    let lump = lump()?;
    let plate = prism(square(3.0), (0.0, 1.0));
    // The lump's own union leaves the search for where the walls touch open.
    let bracket = Bracket::open();
    let built = body(if swapped {
        topo::union(&plate, &lump.body, tol)
    } else {
        topo::union(&lump.body, &plate, tol)
    });
    let log = bracket.finish();
    let built = built.filter(|_| log.escalations.is_empty())?;
    let records = built.contacts().rows();
    let records = records.iter().map(|r| format!("{:?}", r.record)).collect();
    Some((log.verdicts, records, built.body.faces().count()))
}

/// **A disc within the band of the side touches it, and is divided there; one off
/// it, or pressed in, by a few times the band is refused**, neither touching nor
/// clear.
#[test]
fn a_disc_a_hair_off_its_touch_builds_or_refuses() {
    let eps = tol().eps();
    let faces = |by: f64| boxed(by * eps, 0.0, false).map(|(_, _, faces)| faces);
    let touching = faces(0.0).unwrap();
    for by in [-0.3, 0.3] {
        assert_eq!(faces(by), Some(touching), "{by} of the band");
    }
    for by in [-3.0, 3.0] {
        assert_eq!(faces(by), None, "{by} of the band is not decided");
    }
}

/// **Over a box the touch is the record's verdict**: a disc that slides along
/// the side it touches is divided over the box as at each member, verdict for
/// verdict, and one that leaves the side at some members is not built over them
/// all.
#[test]
fn a_disc_that_slides_along_the_side_it_touches_is_divided_over_a_box() {
    let half = 1e-6 * (Tol::witness().eps() / 1e-9).sqrt().min(1.0);
    for swapped in [false, true] {
        let whole = over((-half, half), |along| {
            boxed(Real::from_f64(0.0), along, swapped)
        });
        let whole = whole.unwrap();
        for along in [-half, 0.0, half] {
            let member = boxed(0.0, along, swapped).unwrap();
            assert_eq!(member.1, whole.1, "at {along:e}: the records");
            assert_eq!(member.2, whole.2, "at {along:e}: the faces");
            let parts = member.0.iter().zip(&whole.0).position(|(a, b)| a != b);
            assert!(
                parts.is_none() && member.0.len() == whole.0.len(),
                "at {along:e}, swapped {swapped}: {} verdicts against {}, apart at {parts:?}: {:?}",
                member.0.len(),
                whole.0.len(),
                parts.map(|i| (&member.0[i], &whole.0[i]))
            );
        }
        let whole = over((-1e-2, 0.0), |out| boxed(out, Real::from_f64(0.0), swapped));
        assert!(whole.is_none(), "a box that leaves the side is not built");
    }
}

/// **On a round floor the two are refused, by the walls' record**: where the line
/// of touch ends on a curved floor is not read.
#[test]
fn a_disc_that_touches_on_a_round_floor_is_refused() {
    let pose = Pose { turned: false };
    let lump = &lumps()[1];
    let solid = lump.build(pose);
    // A rod of radius 3 along `y`, its crest at `z = 1.5`.
    let rod = Disc((0.0, -1.5), 3.0, 3).solid(pose, (-4.0, 4.0));
    let lie = Affine3::rotation_about_axis(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        core::f64::consts::FRAC_PI_2,
    );
    let rod = topo::transform_rigid(&rod, &geom_core::test_support::rigid(&lie, tol())).unwrap();
    let rod = finished("a rod", rod, tol());
    for (a, b) in [(&solid, &rod), (&rod, &solid)] {
        let got = topo::union(a, b, tol());
        assert!(
            matches!(got, Err(BooleanError::CarryRefused { .. })),
            "{got:?}"
        );
    }
}
