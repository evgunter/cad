//! **Two coplanar corners' overlap, a box of it against its members**
//! ([`super::sector_overlap`], and the crescents it asks for where bounds
//! tie): corners of `z = 0` whose bounds stand about the axes, some of them
//! leaving on an arc.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{BoolSector, BoundSupport, Corner, sector_overlap};
use crate::boolean::ReductionContacts;
use crate::boolean::overlap::ladder_question_rows::sector;
use geom_brep::ConicBend;
use geom_core::test_support::members::{Draw, Tally, trial};
use geom_core::{Band, Decide, Tol, Vec3};

/// A bound: the quarter it leaves toward, its angle's `c + k p` off that,
/// and its bend's, an arc's, where it has one.
type Bound = (usize, (f64, f64), Option<(f64, f64)>);

fn corner<T: Decide>(p: T, [start, end]: [Bound; 2]) -> BoolSector<T> {
    let at = |(c, k): (f64, f64)| T::from_f64(c) + T::from_f64(k) * p;
    let lay = |turn: usize, along: T, over: T| match turn % 4 {
        0 => Vec3::new(along, over, T::zero()),
        1 => Vec3::new(-over, along, T::zero()),
        2 => Vec3::new(-along, -over, T::zero()),
        _ => Vec3::new(over, -along, T::zero()),
    };
    let way = |b: Bound| lay(b.0, T::one(), at(b.1)).normalize();
    let mut s = sector(way(start), way(end), Vec3::unit_z().map(T::from_f64));
    let bent = |b: Bound| {
        b.2.map(|bend| {
            let one = geom_core::test_support::fixture_lever(T::one());
            BoundSupport::Conic {
                extent: one,
                reach: geom_brep::LeverBounds::Exact(one),
                bend: ConicBend {
                    curvature: lay(b.0, T::zero(), at(bend)),
                    bounds: geom_brep::BendBounds::Planar {
                        least: T::one(),
                        reach: T::from_f64(core::f64::consts::FRAC_PI_2),
                        rise: T::one(),
                        arc: T::one(),
                        lifts_to: T::from_f64(core::f64::consts::PI),
                    },
                },
                arc: None,
            }
        })
    };
    if let Some(reach) = bent(start) {
        s.start_reach = reach;
    }
    if let Some(reach) = bent(end) {
        s.end_reach = reach;
    }
    s
}

fn read<T: geom_brep::ScalarLanes>(p: T, [a, b]: [[Bound; 2]; 2]) -> Option<bool> {
    let body = crate::Body::<T>::new();
    let (a, b) = (corner(p, a), corner(p, b));
    let of = |sector| Corner {
        body: &body,
        sectors: core::slice::from_ref(sector),
        sector,
    };
    let band = Band::linear(Tol::witness()).unwrap();
    sector_overlap(of(&a), of(&b), &ReductionContacts::default(), band).ok()
}

#[test]
fn a_corner_overlap_records_what_every_member_records() {
    let mut draw = Draw(0x1050_3001);
    let mut tally = Tally::default();
    let mut said = std::collections::BTreeMap::new();
    for _ in 0..12_000 {
        let pose = [(); 2].map(|()| {
            let first = draw.pick(&[0usize, 1, 2, 3]);
            [first, first + 1].map(|turn| {
                let off = (draw.near(Tol::witness()), draw.pick(&[0.0, 0.0, 1.0, -1.0]));
                let bend = draw.pick(&[None, None, Some(1.0), Some(-1.0), Some(0.0)]);
                (
                    turn,
                    off,
                    bend.map(|b| (b + draw.near(Tol::witness()), draw.pick(&[0.0, 1.0]))),
                )
            })
        });
        let half = draw.pick(&[1e-10, 1e-8, 1e-6, 1e-4]);
        trial(
            &mut tally,
            half,
            |p| {
                let got = read(p, pose);
                *said.entry(got).or_insert(0) += 1;
                got
            },
            |p| read(p, pose),
            || format!("{pose:?} ±{half:e}"),
        );
    }
    eprintln!("sector_overlap: {said:?} {tally:?}");
    tally.holds("sector_overlap", 1000);
}
