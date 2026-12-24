//! **Two loft walls on one spline surface read as one**
//! (`crates/topo/README.md`, "What else tier 3 asks" and C4): the
//! face-pair door's three answers over lofts whose walls curve, and what a
//! boolean does across a wall two lofts share.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom_brep::ScalarLanes;
use geom_core::{Band, Dual64, Interval, Point2, Point3, RigidMotion, Sym, Tol, UnitVec3, Vec3};
use profile::{ProfileLoop, RawLoop as _, SketchPlane};
use sweep::test_support::{brick, finished, stacked_at};
use topo::boolean::{PairUnread, PairVerdict, carrier_pair_decided};
use topo::{AtRestBody, Body, BooleanError, BooleanResult, FaceKey, Reflection};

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
    let built = sweep::loft_body::<f64>(&sections, &stacked_at(&[0.0, 1.0, 2.0]), 2, tol());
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
/// the walls stand within ε of each other, undecided in band and past it,
/// whichever corner the second loft starts at; and the fifteen other pairs
/// have no one record, those that share an edge with the wall among them.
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
            (10.1, "undecided"),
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

/// **Two walls that go on smoothly have no one record** where they are two
/// nets end to end: the barrel with a corner in the middle of one side. The
/// whole side is one surface, and neither wall's patch reaches over the
/// other's.
#[test]
fn walls_end_to_end_on_a_smooth_side_have_no_one_record() {
    let sections: Vec<_> = [1.0, 1.25, 1.0]
        .into_iter()
        .map(|w| {
            let q = [(-w, -w), (0.0, -w), (w, -w), (w, w), (-w, w)];
            vec![ProfileLoop::polygon(q.map(|(x, y)| Point2::new(x, y)))]
        })
        .collect();
    let built = sweep::loft_body::<f64>(&sections, &stacked_at(&[0.0, 1.0, 2.0]), 2, tol());
    let body = built.unwrap().body.into_body();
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

/// **One surface on two nets is undecided**: the barrel's lower half lofted
/// by itself, on the same parabolas. Each of its walls lies on the barrel's
/// and is all of it on its patch, and the barrel's reaches past it, so one
/// face has points off the other's patch and the other has none. *Red where*
/// one face's points are enough for no one record.
#[test]
fn a_wall_that_is_part_of_another_is_undecided() {
    let sections = [1.0, 1.1875, 1.25].map(|w: f64| {
        let q = [(-w, -w), (w, -w), (w, w), (-w, w)];
        vec![ProfileLoop::polygon(q.map(|(x, y)| Point2::new(x, y)))]
    });
    let built = sweep::loft_body::<f64>(&sections, &stacked_at(&[0.0, 0.5, 1.0]), 2, tol());
    let half = built.unwrap().body.into_body();
    let whole = barrel();
    let mut expected = vec!["none"; 12];
    expected.extend(["undecided"; 4]);
    assert_eq!(answers(&whole, &half), expected);
    assert_eq!(answers(&half, &whole), expected);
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
        sweep::test_support::loft_body_construction::<T>(&sections, &places, 2, tol())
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
/// the first loft whole and the intersection nothing, in either order. The
/// union refuses at the wall's own edges, which run together in both
/// solids and are splines. Red where the union builds: hold it to the sum of
/// the two volumes then.
#[test]
fn lofts_sharing_a_wall_subtract_and_do_not_overlap() {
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
        let united = topo::union(x, y, tol());
        assert!(
            matches!(united, Err(BooleanError::GermEdgeCarrierUnsupported { .. })),
            "{united:?}"
        );
    }
}

/// **An edge inside the other loft's shared wall is read on the record**:
/// the loft beside the barrel cut across, so that its cut edge runs up the
/// middle of the barrel's wall. The glue decided the two walls one surface,
/// so the edge is on the barrel's and no crossing of the two is searched
/// for. The operation refuses later, at the corner that edge makes. Red
/// where the crossing stage searches it (`SplineCrossingUnsettled`), or
/// where the operation builds: hold it to the barrel's volume then.
#[test]
fn an_edge_inside_a_shared_wall_is_no_crossing() {
    let a = finished("the barrel", barrel(), tol());
    let b = finished("the loft beside it", beside(0, 0.0), tol());
    let near = brick::<f64>((-9.0, 9.0), (-9.0, 0.1), (-9.0, 9.0), tol());
    let half = match topo::intersect(&b, &finished("the near side", near, tol()), tol()) {
        Ok(BooleanResult::Body(half)) => half.body,
        other => panic!("the loft is cut: {other:?}"),
    };
    let left = topo::subtract(&a, &half, tol());
    assert!(
        matches!(left, Err(ref why) if !matches!(why, BooleanError::SplineCrossingUnsettled { .. })),
        "{left:?}"
    );
}
