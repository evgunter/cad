//! **A body with a ring on a spline face is a body like another**: a
//! boolean that takes a pocket out of a lofted wall, or stands a boss on
//! it, leaves the wall holding a ring, and the result measures, passes
//! tier 3, places points, meshes closed, and is an operand again. Its
//! volumes and areas are held to closed forms within the half-widths the
//! kernel states for them, at whichever ε the run is at.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use crate::common::approx::{approx_cap, plain, planar_patch, top_face, with_spline_cap};
use geom::Surface;
use geom_brep::props::{PropsCheck, PropsError};
use geom_core::{Band, Point3, Tol};
use sweep::test_support::{finished, loft_prism, lofted_cylinder};
use topo::{
    AtRestBody, BooleanError, BooleanResult, MassPropsError, Settle, SettleVerdict,
    SolidContainment, Stop,
};

fn tol() -> Tol {
    Tol::witness()
}

fn brick(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    let brick = topo::test_support::brick_with_fresh_keys::<f64>(x, y, z, tol());
    finished("a brick", brick, tol())
}

/// How many spline faces of `body` hold a ring, and how many rings.
fn ringed(body: &topo::Body<f64>) -> (usize, usize) {
    let rings = body
        .faces()
        .filter(|(k, _)| {
            body.face_surface(*k)
                .is_ok_and(|s| s.spline_chart().is_some())
        })
        .map(|(_, f)| f.rings.len())
        .filter(|&n| n > 0);
    rings.fold((0, 0), |(faces, all), n| (faces + 1, all + n))
}

/// The run's body, `rings` on one spline face of it: its volume and,
/// where stated, its area hold `volume` and `area` within the half-widths
/// measured with them, tier 3 passes it, and it meshes closed at the
/// volume the mesh's own chords give.
fn held(
    what: &str,
    run: Result<BooleanResult<f64>, BooleanError>,
    rings: usize,
    volume: f64,
    area: Option<f64>,
) -> AtRestBody<f64> {
    let run = run.unwrap_or_else(|e| panic!("{what} builds: {e:?}"));
    let body = run.body().expect("never empty").body.clone();
    assert_eq!(ringed(&body), (1, rings), "{what}: the wall and its rings");
    assert_eq!(topo::validate_geometric(&body, tol()), Ok(()), "{what}");
    let got = topo::mass_properties(&body, tol(), topo::test_support::pinned_resolution(tol()))
        .expect("the body measures")
        .met()
        .expect("the measure settles");
    let within = |x: f64, want: f64, pad: f64| (x - want).abs() <= pad + 1e-13 * want;
    assert!(
        within(got.volume, volume, got.volume_pad),
        "{what}: {got:?} against the volume {volume}"
    );
    assert!(
        area.is_none_or(|area| within(got.surface_area, area, got.area_pad)),
        "{what}: {got:?} against the area {area:?}"
    );
    let mesh = mesh::tessellate(&body, 1e-2, tol()).expect("the body meshes");
    mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: the mesh: {e:?}"));
    let meshed = mesh::validate::signed_volume(&mesh);
    assert!(
        (meshed - volume).abs() < 1e-2 * got.surface_area,
        "{what}: the mesh holds {meshed}, the body {volume}"
    );
    body
}

/// Each point's side of `body`.
fn sides(what: &str, body: &AtRestBody<f64>, points: &[([f64; 3], SolidContainment)]) {
    let band = Band::linear(tol()).unwrap();
    for &([x, y, z], want) in points {
        let got = topo::point_in_solid(body, Point3::new(x, y, z), band, tol());
        assert_eq!(got, Ok(want), "{what}: ({x}, {y}, {z})");
    }
}

/// **A claim on `body`'s volume answers**: it holds with room round
/// `volume`, fails well past it, and at `volume` itself is undetermined,
/// by at least the ε thickness of the ringed body's own `area` and not
/// much more.
fn claims_answer(what: &str, body: &AtRestBody<f64>, volume: f64) {
    let name = geom_core::test_support::StandIn::Reading.erased();
    let claim = |settle: Settle<f64>| {
        let within = settle.within(topo::test_support::pinned_budget());
        topo::mass_properties(body, tol(), within).map(|m| m.stop)
    };
    let (lo, hi) = (volume - 1e-3, volume + 1e-3);
    let at_most = |bound: f64| Settle::AtMost {
        bound,
        tolerance: 0.0,
        name,
    };
    let holds = |yes: bool| Ok(Stop::Settled(SettleVerdict::Holds(yes)));
    assert_eq!(
        claim(Settle::Contains { lo, hi, name }),
        holds(true),
        "{what}"
    );
    assert_eq!(claim(at_most(lo)), holds(false), "{what}");
    let area = topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
        .expect("the body measures")
        .enclosure
        .surface_area;
    let thick = tol().eps() * area;
    match claim(at_most(volume)) {
        Err(MassPropsError::Undetermined { change, .. }) => assert!(
            (thick..1.2 * thick).contains(&change),
            "{what}: a move changes it by {change:e}, against {thick:e}"
        ),
        other => panic!("{what}: a claim at the volume itself: {other:?}"),
    }
}

const IN: SolidContainment = SolidContainment::In;
const OUT: SolidContainment = SolidContainment::Out;

/// **A pocket in the loft prism's flat wall, and the pocketed prism an
/// operand again**: a second pocket beside the first leaves two rings on
/// the wall, a peg standing in the pocket leaves its one, and a pocket
/// across the first one's rim cuts the ring's own edges, each part's image
/// a stretch of the edge's own.
///
/// Red against: a trimmed lane that reads one loop; one whose sum takes
/// no ring off or takes it off twice; one that refuses a ring's image over
/// part of its curve.
#[test]
fn a_pocketed_flat_wall_is_measured_meshed_and_cut_again() {
    let prism = finished("the loft prism", loft_prism(tol()), tol());
    let less = held(
        "prism ∖ brick",
        topo::subtract(
            &prism,
            &brick((-0.25, 0.25), (0.75, 1.25), (0.75, 1.25)),
            tol(),
        ),
        1,
        9.0 - 0.0625,
        None,
    );
    sides(
        "prism ∖ brick",
        &less,
        &[
            ([0.0, 0.9, 1.0], OUT),
            ([0.0, 0.7, 1.0], IN),
            ([0.0, 1.1, 1.0], OUT),
            ([0.4, 0.9, 1.0], IN),
        ],
    );
    claims_answer("prism ∖ brick", &less, 9.0 - 0.0625);
    held(
        "a second pocket",
        topo::subtract(&less, &brick((0.4, 0.6), (0.8, 1.2), (0.8, 1.2)), tol()),
        2,
        9.0 - 0.0625 - 0.2 * 0.2 * 0.4,
        None,
    );
    held(
        "a peg in the pocket",
        topo::union(&less, &brick((-0.1, 0.1), (0.5, 1.5), (0.9, 1.1)), tol()),
        1,
        9.0 - 0.0625 + 0.2 * 0.75 * 0.2,
        None,
    );
    held(
        "a pocket across the first one's rim",
        topo::subtract(&less, &brick((0.1, 0.4), (0.9, 1.1), (0.9, 1.1)), tol()),
        1,
        9.0 - 0.0625 - 0.15 * 0.1 * 0.2,
        None,
    );
}

/// **A thin slot**, ten thousand ε wide and a metre long: its ring's
/// sides run beside each other and beside nothing else.
///
/// Red against: a ring whose way round is not decided for being thin.
#[test]
fn a_thin_slot_in_a_flat_wall_is_measured() {
    let prism = finished("the loft prism", loft_prism(tol()), tol());
    let width = 1e4 * tol().eps();
    held(
        "a slot",
        topo::subtract(
            &prism,
            &brick((-0.5, 0.5), (0.75, 1.25), (1.0, 1.0 + width)),
            tol(),
        ),
        1,
        9.0 - 0.25 * width,
        None,
    );
}

/// **A pocket and a boss on a rational wall**: the unit cylinder, lofted,
/// so that its walls are rational spline quarters, and a brick across the
/// middle of one. The brick's common part stands on `y ∈ [0.5, 0.7]`,
/// from `x = 0.3` out to `√(1 − y²)`.
///
/// Red against: a rational lane that reads one loop.
#[test]
fn a_pocketed_rational_wall_is_measured_and_meshed() {
    let rod = finished("the rod", lofted_cylinder(1.0, tol()), tol());
    let tool = brick((0.3, 1.5), (0.5, 0.7), (0.3, 0.7));
    let reach = |y: f64| (1.0 - y * y).sqrt();
    let under = |y: f64| 0.5 * (y * reach(y) + y.asin());
    // The tool's section inside the rod, and the wall's window in it.
    let section = under(0.7) - under(0.5) - 0.3 * 0.2;
    let window = 0.4 * (0.7f64.asin() - 0.5f64.asin());
    let pocket = 0.2 * 0.4 + 0.4 * (reach(0.5) - 0.3) + 0.4 * (reach(0.7) - 0.3) + 2.0 * section;
    let pi = core::f64::consts::PI;
    let less = held(
        "rod ∖ brick",
        topo::subtract(&rod, &tool, tol()),
        1,
        pi - 0.4 * section,
        Some(4.0 * pi - window + pocket),
    );
    sides(
        "rod ∖ brick",
        &less,
        &[
            ([0.6, 0.6, 0.5], OUT),
            ([0.2, 0.6, 0.5], IN),
            ([0.6, 0.6, 0.2], IN),
            ([1.1, 0.6, 0.5], OUT),
        ],
    );
}

/// The square of `x` by `y` on the plane `z = 1`, counterclockwise seen
/// from above.
fn rim((x0, x1): (f64, f64), (y0, y1): (f64, f64)) -> Vec<Point3<f64>> {
    let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
    corners.map(|(x, y)| Point3::new(x, y, 1.0)).to_vec()
}

/// A block whose top stands on `[0.4, 1.6]²` inside the cap chart's
/// `[0, 2]²`, a face planted in the top over each of `rims`, and the top
/// wearing `cap`.
fn planted(cap: topo::SurfaceSlot<f64>, rims: &[Vec<Point3<f64>>]) -> topo::Body<f64> {
    let side = (0.4, 1.6);
    let mut body = topo::test_support::brick_with_fresh_keys::<f64>(side, side, (0.0, 1.0), tol());
    let top = top_face(&body);
    for rim in rims {
        let outer = body.get_face(top).unwrap().outer;
        let topo::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
            panic!("the top's outer loop is a cycle");
        };
        topo::test_support::plant_ring_face(&mut body, first, rim, tol());
    }
    with_spline_cap(body, top, cap)
}

fn measured(body: &topo::Body<f64>) -> Result<topo::MassMeasurement<f64>, MassPropsError> {
    // Raw door: the planted face lies in its host's plane, which tier 3 refuses (MergeableFacesAtRest), as it does loops that meet (RingMeetsOuter); the measure's own refusal of those loops is the subject.
    topo::test_support::measure_unvalidated(
        body,
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
}

fn stated() -> topo::SurfaceSlot<f64> {
    plain(Surface::Nurbs(Arc::new(planar_patch(1.0))))
}

/// **A ring is read alike on a stated spline face and on a fitted one**:
/// the block with a face planted in its spline top holds the block's
/// volume and area, the ring's region the planted face's and not the
/// top's.
///
/// Red against: a volume walk that lets a ring through on one of the two
/// kinds, and one that takes no ring off (the area).
#[test]
fn a_ringed_cap_is_measured_stated_or_fitted() {
    let rims = [rim((0.6, 0.9), (0.6, 0.9)), rim((1.0, 1.4), (0.7, 1.2))];
    for (what, cap) in [
        ("stated", stated()),
        ("fitted", approx_cap(0.05, tol().eps())),
    ] {
        let body = planted(cap, &rims);
        assert_eq!(ringed(&body), (1, 2), "{what}");
        let got = measured(&body)
            .expect("the body measures")
            .met()
            .expect("the measure settles");
        let (volume, area) = (1.44, 2.0 * 1.44 + 4.0 * 1.2);
        assert!(
            (got.volume - volume).abs() <= got.volume_pad + 1e-13
                && (got.surface_area - area).abs() <= got.area_pad + 1e-13
                && got.area_pad < 0.05,
            "{what}: {got:?} against {volume} and {area}"
        );
    }
}

/// **Loops that bound no one region have no volume**, stated or fitted: a
/// ring through its outer loop, one that shares a stretch of its side, one
/// closer to it than the band tells from touching, one across another and
/// one inside another each refuse the measure of the body, by name, on its
/// spline top. A ring a little further in than the band is a hole like any
/// other.
///
/// Red against: a lane that sums whatever loops it is handed, or that
/// places a ring by one of its points: the first two then measure, the
/// first a region it is not (`0.29` for `0.32` on the unit chart).
#[test]
fn rings_that_bound_no_region_have_no_volume() {
    let eps = tol().eps();
    // Its first corner stands clear of the side it runs beside, so the ring
    // is placed, and the way between the loops is what is read.
    let beside = |gap: f64| rim((1.2, 1.6 - gap), (0.8, 1.2));
    for cap_is in ["stated", "fitted"] {
        let cap = || match cap_is {
            "stated" => stated(),
            _ => approx_cap(0.05, eps),
        };
        let source = |what: &str, rims: &[Vec<Point3<f64>>]| {
            let refusal = measured(&planted(cap(), rims)).expect_err(what);
            let MassPropsError::Face { source, .. } = refusal else {
                panic!("{cap_is}, {what}: {refusal:?}");
            };
            source
        };
        for (what, rims, says) in [
            (
                "through the outer loop",
                vec![rim((1.2, 1.9), (0.8, 1.2))],
                "not shown apart",
            ),
            ("along the outer loop", vec![beside(0.0)], "not shown apart"),
            (
                "across a ring",
                vec![rim((0.6, 1.1), (0.6, 1.1)), rim((1.0, 1.4), (1.0, 1.4))],
                "not shown apart",
            ),
            (
                "inside a ring",
                vec![rim((0.6, 1.4), (0.6, 1.4)), rim((0.9, 1.1), (0.9, 1.1))],
                "one ring of a spline face lies inside another",
            ),
        ] {
            let got = source(what, &rims);
            assert!(
                matches!(got, PropsError::QuadratureUnsupported { what } if what.contains(says)),
                "{cap_is}, {what}: {got:?}"
            );
        }
        let got = source("within the band", &[beside(8.0 * eps)]);
        assert!(
            matches!(
                got,
                PropsError::Escalated {
                    check: PropsCheck::Inventory,
                    ..
                }
            ),
            "{cap_is}, within the band: {got:?}"
        );
        let past = measured(&planted(cap(), &[beside(12.0 * eps)]));
        assert!(
            past.is_ok_and(|m| m.met().is_ok()),
            "{cap_is}, past the band"
        );
    }
}

/// **The edges of a spline face meet at shared vertices alone** (tier 3,
/// check 9), stated or fitted: a ring through the outer loop, two rings
/// across each other, and a ring that runs through itself, each refused by
/// the face and the way they meet. The walk's twin with no crossing is
/// found sound of it.
#[test]
fn edges_that_meet_off_a_vertex_refuse_on_a_spline_face() {
    use topo::ValidationError as V;
    let walk = |corners: &[(f64, f64)]| -> Vec<Point3<f64>> {
        let at = |&(x, y): &(f64, f64)| Point3::new(x, y, 1.0);
        corners.iter().map(at).collect()
    };
    let ell = walk(&[
        (0.7, 0.6),
        (1.2, 0.6),
        (1.2, 0.8),
        (0.9, 0.8),
        (0.9, 1.1),
        (0.7, 1.1),
    ]);
    let through = walk(&[
        (0.5, 0.6),
        (0.5, 0.8),
        (1.2, 0.8),
        (1.2, 1.1),
        (0.7, 1.1),
        (0.7, 0.6),
    ]);
    let meets = |e: &V| {
        matches!(
            e,
            V::RingMeetsOuter { .. } | V::RingMeetsRing { .. } | V::LoopCrossesItself { .. }
        )
    };
    type Is = fn(&V) -> bool;
    type Rims = Vec<Vec<Point3<f64>>>;
    let rows: [(&str, Rims, Option<Is>); 4] = [
        ("an ell", vec![ell], None),
        (
            "through the outer loop",
            vec![rim((1.2, 1.9), (0.8, 1.2))],
            Some(|e| matches!(e, V::RingMeetsOuter { .. })),
        ),
        (
            "across a ring",
            vec![rim((0.6, 1.1), (0.6, 1.1)), rim((1.0, 1.4), (1.0, 1.4))],
            Some(|e| matches!(e, V::RingMeetsRing { .. })),
        ),
        (
            "through itself",
            vec![through],
            Some(|e| matches!(e, V::LoopCrossesItself { .. })),
        ),
    ];
    for (what, rims, is) in rows {
        for (cap_is, cap) in [
            ("stated", stated()),
            ("fitted", approx_cap(0.05, tol().eps())),
        ] {
            let errors = topo::validate_geometric(&planted(cap, &rims), tol()).err();
            let errors = errors.unwrap_or_default();
            let found = errors.iter().filter(|e| meets(e)).count();
            assert_eq!(found > 0, is.is_some(), "{cap_is}, {what}: {errors:?}");
            if let Some(is) = is {
                assert!(errors.iter().any(is), "{cap_is}, {what}: {errors:?}");
            }
        }
    }
}
