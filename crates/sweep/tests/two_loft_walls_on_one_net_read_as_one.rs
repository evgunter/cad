//! **Two loft walls on one spline surface read as one**
//! (`crates/topo/README.md`, "What else tier 3 asks" and C4): the
//! face-pair door's three answers over lofts whose walls curve, and what a
//! boolean does across a wall two lofts share.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom_brep::ScalarLanes;
use geom_core::{Band, Dual64, Interval, Point2, Point3, RigidMotion, Sym, Tol, UnitVec3, Vec3};
use profile::{ProfileLoop, RawLoop as _, SketchPlane};
use sweep::test_support::{finished, stacked_at};
use topo::boolean::{PairUnread, PairVerdict, carrier_pair_decided};
use topo::{AtRestBody, Body, BooleanResult, FaceKey, Reflection};

fn tol() -> Tol {
    Tol::witness()
}

type Quad = [(f64, f64); 4];

/// The degree-2 loft of the quadrilaterals `section` makes of the half
/// widths 1, 1.25 and 1, at `z` 0, 1 and 2.
fn lofted(section: impl Fn(f64) -> Quad) -> Body<f64> {
    let sections: Vec<_> = [1.0, 1.25, 1.0]
        .into_iter()
        .map(|w| {
            let corners = section(w).into_iter().map(|(x, y)| Point2::new(x, y));
            vec![ProfileLoop::polygon(corners)]
        })
        .collect();
    let built = sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&[0.0, 1.0, 2.0]),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    );
    built.unwrap().body.into_body()
}

/// The square barrel.
fn barrel() -> Body<f64> {
    lofted(|w| [(-w, -w), (w, -w), (w, w), (-w, w)])
}

/// A loft of its own beside the barrel, whose left wall is the barrel's
/// right wall moved `off` along x; its sections start at their corner
/// `first`, which turns and reverses its walls' charts.
fn beside(first: usize, off: f64) -> Body<f64> {
    lofted(|w| {
        let far = 3.0 + 0.5 * w;
        let q = [(w + off, -w), (far, -0.5 * w), (far, 0.5 * w), (w + off, w)];
        core::array::from_fn(|i| q[(i + first) % 4])
    })
}

/// What the door says of a pair.
fn word<T: ScalarLanes + topo::AtRestPolicy>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
) -> &'static str {
    let band = Band::linear(tol()).unwrap();
    match carrier_pair_decided(a, fa, b, fb, band) {
        Ok(Ok(PairVerdict::One(one))) if one.aligned() => "one, aligned",
        Ok(Ok(PairVerdict::One(_))) => "one, opposed",
        Ok(Ok(PairVerdict::NoOneRecord(_))) => "none",
        Ok(Ok(PairVerdict::NetsUndecided(_))) => "undecided",
        Err(PairUnread::OutsideInventory) => "unread",
        other => panic!("a pair with a spline: {other:?}"),
    }
}

fn walls<T: ScalarLanes>(body: &Body<T>) -> Vec<FaceKey> {
    body.faces()
        .filter(|&(f, _)| {
            let surface = body.face(f).unwrap().surface().unwrap();
            surface.kind() == geom::SurfaceKind::Nurbs
        })
        .map(|(f, _)| f)
        .collect()
}

/// Every answer over the walls of two bodies, sorted.
fn answers<T: ScalarLanes + topo::AtRestPolicy>(a: &Body<T>, b: &Body<T>) -> Vec<&'static str> {
    let mut out: Vec<_> = walls(a)
        .into_iter()
        .flat_map(|fa| walls(b).into_iter().map(move |fb| (fa, fb)))
        .map(|(fa, fb)| word(a, fa, b, fb))
        .collect();
    out.sort_unstable();
    out
}

/// **A wall two lofts share, built apart**: opposed, on one surface where
/// the walls stand within ε of each other, undecided in band, and on no one
/// record at 12 band widths. The move is along `x`, and the wall leans at its
/// corners, so they stand 10.7ε off the other wall and the side edges'
/// midpoints 12ε. Whichever corner the second loft starts at; and the fifteen
/// other pairs have no one record, those that share an edge with the wall
/// among them.
#[test]
fn a_wall_two_lofts_share_reads_one_within_the_band() {
    let a = barrel();
    assert_eq!(walls(&a).len(), 4);
    for first in 0..4 {
        for (widths, want) in [
            (0.0, "one, opposed"),
            (0.5, "one, opposed"),
            (0.99, "one, opposed"),
            (1.01, "undecided"),
            (9.9, "undecided"),
            (12.0, "none"),
        ] {
            let b = beside(first, widths * tol().eps());
            let mut expected = vec!["none"; 15];
            expected.push(want);
            expected.sort_unstable();
            assert_eq!(answers(&a, &b), expected, "{widths} widths, corner {first}");
        }
    }
}

/// **A loft's own neighbouring walls have no one record**: they crease
/// along the edge they share, and each has points off the other's patch.
#[test]
fn a_lofts_neighbouring_walls_have_no_one_record() {
    let a = barrel();
    let walls = walls(&a);
    for (i, &fa) in walls.iter().enumerate() {
        assert_eq!(word(&a, fa, &a, fa), "one, aligned");
        for &fb in &walls[i + 1..] {
            assert_eq!(word(&a, fa, &a, fb), "none");
        }
    }
}

/// The barrel with a corner in the middle of one side: that side is two
/// walls, each on its half of the barrel's.
fn split_barrel() -> Body<f64> {
    let sections: Vec<_> = [1.0, 1.25, 1.0]
        .into_iter()
        .map(|w| {
            let q = [(-w, -w), (0.0, -w), (w, -w), (w, w), (-w, w)];
            vec![ProfileLoop::polygon(q.map(|(x, y)| Point2::new(x, y)))]
        })
        .collect();
    let built = sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&[0.0, 1.0, 2.0]),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    );
    built.unwrap().body.into_body()
}

/// **Two walls that go on smoothly have no one record** where they are two
/// nets end to end: the barrel with a corner in the middle of one side. The
/// whole side is one surface, and neither wall's patch reaches over the
/// other's.
#[test]
fn walls_end_to_end_on_a_smooth_side_have_no_one_record() {
    let body = split_barrel();
    let walls = walls(&body);
    assert_eq!(walls.len(), 5);
    for (i, &fa) in walls.iter().enumerate() {
        for &fb in &walls[i + 1..] {
            assert_eq!(word(&body, fa, &body, fb), "none");
        }
    }
}

/// **A copy of a wall, moved or mirrored.** Placed by a motion within the band the wall
/// reads one with its original, in band undecided, and past it none, since a
/// corner of each then stands off the other's patch. Turned a quarter
/// about the barrel's axis each wall lands on the next one's surface, with
/// a net of its own that starts elsewhere, and reads one with it, aligned; and
/// so does each wall of the barrel mirrored across its middle section, whose
/// net runs the other way up.
#[test]
fn a_moved_or_mirrored_wall_reads_one_where_it_lands_on_a_wall() {
    let a = barrel();
    for (widths, want) in [(0.5, "one, aligned"), (5.0, "undecided"), (50.0, "none")] {
        let by = Vec3::new(widths * tol().eps(), 0.0, 0.0);
        let motion = RigidMotion::translation(by).unwrap();
        let moved = topo::transform_rigid(&a, &motion).unwrap();
        let mut expected = vec!["none"; 12];
        expected.extend([want; 4]);
        expected.sort_unstable();
        assert_eq!(answers(&a, &moved), expected, "{widths} widths");
    }
    let up = UnitVec3::exact_z();
    let quarter = RigidMotion::rotation(up, core::f64::consts::FRAC_PI_2).unwrap();
    let mirrored = topo::mirror_body(
        &a,
        &Reflection::across_unit(Point3::new(0.0, 0.0, 1.0), up),
        tol(),
    );
    let mut expected = vec!["none"; 12];
    expected.extend(["one, aligned"; 4]);
    expected.sort_unstable();
    for copy in [
        topo::transform_rigid(&a, &quarter).unwrap(),
        mirrored.unwrap(),
    ] {
        assert_eq!(answers(&a, &copy), expected);
    }
}

/// **A wall that is part of another is undecided**: each half of the split
/// barrel's divided side lies on the barrel's whole one and is all of it on
/// its patch, and the whole one reaches past it, so one face has points off
/// the other's patch and the other has none. The three undivided sides read
/// one. *Red where* one face's points are enough for no one record.
#[test]
fn a_wall_that_is_part_of_another_is_undecided() {
    let (whole, split) = (barrel(), split_barrel());
    let mut expected = vec!["none"; 15];
    expected.extend(["one, aligned"; 3]);
    expected.extend(["undecided"; 2]);
    expected.sort_unstable();
    assert_eq!(answers(&whole, &split), expected);
    assert_eq!(answers(&split, &whole), expected);
}

/// What the door says of each wall of the barrel against each wall of the
/// loft beside it at `T`, and what it leaves undecided on the record.
fn answers_at<T: ScalarLanes + topo::AtRestPolicy>() -> Vec<&'static str> {
    let built = |section: fn(f64) -> Quad| {
        let c = T::from_f64;
        let sections: Vec<_> = [1.0, 1.25, 1.0]
            .into_iter()
            .map(|w| {
                let corner = |(x, y): (f64, f64)| (Point2::new(c(x), c(y)), T::zero());
                let corners = section(w).map(corner).to_vec();
                vec![profile::test_support::bulge_loop(corners)]
            })
            .collect();
        let places = [0.0, 1.0, 2.0].map(|z| SketchPlane::xy_at(Point3::new(c(0.0), c(0.0), c(z))));
        sweep::test_support::loft_body_construction::<T>(
            &sections,
            &places,
            &sweep::LoftMatch::InOrder,
            2,
            tol(),
        )
        .unwrap()
        .body
    };
    let a = built(|w| [(-w, -w), (w, -w), (w, w), (-w, w)]);
    let b = built(|w| {
        let far = 3.0 + 0.5 * w;
        [(w, -w), (far, -0.5 * w), (far, 0.5 * w), (w, w)]
    });
    let bracket = geom_core::k_stats::Bracket::open();
    let read = answers(&a, &b);
    let log = bracket.finish();
    assert!(log.escalations.is_empty(), "{:?}", log.escalations);
    read
}

/// **The door answers alike at every scalar**, and an answer leaves nothing
/// undecided on the record. *Red where* a face's points and the nets are
/// read outside the reader door, and a pair with no one record leaves the
/// nets' reading beside its answer.
#[test]
fn the_door_answers_alike_at_every_scalar() {
    let mut expected = vec!["none"; 15];
    expected.push("one, opposed");
    assert_eq!(answers_at::<f64>(), expected);
    assert_eq!(answers_at::<Interval>(), expected);
    assert_eq!(answers_at::<Dual64>(), expected);
    let budget = geom_core::SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (boxed, _) = geom_core::sym::with_session(budget, answers_at::<Sym<Interval>>);
    assert_eq!(boxed, expected);
}

fn volume(body: &AtRestBody<f64>) -> f64 {
    let resolution = topo::test_support::pinned_resolution(tol());
    let read = topo::mass_properties(body, tol(), resolution).unwrap();
    read.enclosure.volume
}

/// **Two lofts that share a wall, by the glue's record.** The difference is
/// the first loft whole and the intersection nothing, in either order, and
/// the union is both, the wall gone: the volumes' sum, its two pairs of caps
/// one face each. The
/// union's join mints a chord along each of the wall's side edges, run back
/// from the edge it copies. *Red where* the rows that state such an edge on
/// its two walls keep the edge's own parameter.
#[test]
fn lofts_sharing_a_wall_unite_subtract_and_do_not_overlap() {
    let a = finished("the barrel", barrel(), tol());
    let b = finished("the loft beside it", beside(0, 0.0), tol());
    for (x, y) in [(&a, &b), (&b, &a)] {
        let whole = match topo::subtract(x, y, tol()) {
            Ok(BooleanResult::Body(left)) => left.body,
            other => panic!("the difference builds: {other:?}"),
        };
        assert_eq!(whole.faces().count(), 6);
        let (got, want) = (volume(&whole), volume(x));
        assert!((got - want).abs() < 1e-12, "{got} for {want}");
        let both = topo::intersect(x, y, tol());
        assert!(
            matches!(both, Ok(BooleanResult::Empty)),
            "nothing is in both: {both:?}"
        );
        let united = match topo::union(x, y, tol()) {
            Ok(BooleanResult::Body(united)) => united.body,
            other => panic!("the union builds: {other:?}"),
        };
        assert_eq!(united.faces().count(), 8);
        assert_eq!(united.edges().count(), 18);
        assert_eq!(united.vertices().count(), 12);
        let (got, want) = (volume(&united), volume(x) + volume(y));
        assert!((got - want).abs() < 1e-12, "{got} for {want}");
        // By the sections' areas over the height: at half width `w`, `4w²`
        // and `4.5w − 0.75w²`, `w = 1 + s − s²` over `s = z/2`.
        let exact = 164.0 / 15.0 + 8.45;
        assert!((got - exact).abs() < 1e-12, "{got} for {exact}");
    }
}
