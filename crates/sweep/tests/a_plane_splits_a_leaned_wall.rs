//! **A plane splits a body whose arcs were extruded at a lean**, through
//! its elliptic walls. The volumes of the halves are the upright twin's,
//! cut by the sheared plane
//! ([`sweep::test_support::shear`]), whose walls are round.
//!
//! The shear changes how far a plane stands from a wall, so the poses
//! within the band of tangency are asked of the leaned body alone.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

use crate::an_arc_extrudes_along_any_lean::{BORE, Bulges, CONCAVE, OBROUND, ROUNDED, profile};
use geom_core::test_support::RawEnds as _;
use geom_core::{Decide, Interval, Tol};
use profile::SketchPlane;
use sweep::test_support::shear::{HalfSpace, Shear, body_of_planes, twins};
use topo::splitting::{SplitError, SplitResult, split};
use topo::{AtRestBody, AtRestPolicy, SplitReduceError};

/// The unit disc, as two arcs that meet at `(±1, 0)`.
pub(crate) const DISC: Bulges = &[(1.0, 0.0, 1.0), (-1.0, 0.0, 1.0)];

pub(crate) const LEAN: [f64; 3] = [0.7, -0.4, 2.0];
pub(crate) const SHALLOW: [f64; 3] = [-3.0, 2.0, -0.65];

pub(crate) fn tol() -> Tol {
    Tol::witness()
}

/// `loops` along `v`, and the upright twin.
pub(crate) fn both<T: Decide + AtRestPolicy>(
    loops: &[Bulges],
    v: [f64; 3],
) -> [Arc<T::Finished>; 2] {
    twins(&profile::<T>(SketchPlane::xy(), loops), v, tol())
}

/// The body's volume and its pad.
pub(crate) fn volume(what: &str, body: &AtRestBody<f64>) -> (f64, f64) {
    let m = topo::test_support::pinned_volume(what, body, tol());
    (m.volume, m.volume_pad)
}

/// The two halves' volumes, above then below, each side's body passing the
/// census with its own records.
fn halves(what: &str, cut: &SplitResult<f64>) -> [(f64, f64); 2] {
    [&cut.above, &cut.below].map(|side| {
        side.body().map_or((0.0, 0.0), |body| {
            topo::validate_pseudomanifold(body, body.records(), tol())
                .unwrap_or_else(|e| panic!("{what}: the census: {e:?}"));
            volume(what, body)
        })
    })
}

/// How many faces, edges and vertices each side has, above then below.
fn cells(cut: &SplitResult<f64>) -> [(usize, usize, usize); 2] {
    [&cut.above, &cut.below].map(|side| {
        side.body().map_or((0, 0, 0), |body| {
            (
                body.faces().count(),
                body.edges().count(),
                body.vertices().count(),
            )
        })
    })
}

pub(crate) fn same(what: &str, (a, pad): (f64, f64), (b, more): (f64, f64)) {
    assert!(
        (a - b).abs() <= pad + more + 1e-12,
        "{what}: {a} ± {pad:e} against {b} ± {more:e}"
    );
}

/// How many walls are elliptic; a round one fails.
pub(crate) fn elliptic_walls(body: &AtRestBody<f64>) -> usize {
    body.faces()
        .filter(|(f, _)| match body.face_surface(*f).unwrap() {
            geom::Surface::EllipticCylinder { .. } => true,
            geom::Surface::Plane { .. } => false,
            other => panic!("a round wall under a lean: {other:?}"),
        })
        .count()
}

/// The normal of the plane along `v` that cuts the sketch along the
/// direction at the angle `a`.
pub(crate) fn axial(v: [f64; 3], a: f64) -> [f64; 3] {
    let (y, x) = a.sin_cos();
    let n = [y * v[2], -x * v[2], x * v[1] - y * v[0]];
    let len = n[0].hypot(n[1]).hypot(n[2]);
    n.map(|c| c / len)
}

/// Planes that stand clear of tangency: square to the sketch's normal and
/// to the wall, leaning, steep enough to cross the caps, through one vertex
/// and through two, and along the wall, on the middle and off it.
fn planes(first: [(f64, f64); 2], v: [f64; 3]) -> Vec<(String, HalfSpace)> {
    let mid = v.map(|c| 0.5 * c);
    let [(x0, y0), (x1, y1)] = first;
    let mut out: Vec<(String, HalfSpace)> = [
        ("level", mid, [0.0, 0.0, 1.0]),
        ("leaning", mid, [0.1, 0.05, 1.0]),
        ("square to the wall", mid, v),
        ("steep", mid, [1.0, 0.3, 0.4]),
        (
            "across a cap",
            [mid[0] + 0.3, mid[1], mid[2]],
            [1.0, -0.8, 0.1],
        ),
        ("through a vertex", [x0, y0, 0.0], [0.4, 0.2, 1.0]),
        ("through two", [x0, y0, 0.0], [y1 - y0, x0 - x1, 0.4]),
    ]
    .into_iter()
    .map(|(what, o, n)| (what.to_owned(), HalfSpace::new(o, n)))
    .collect();
    for a in [0.0, 0.3, 1.0, FRAC_PI_2] {
        for (what, o) in [("the middle", [0.0; 3]), ("off it", [0.2, 0.31, 0.0])] {
            out.push((
                format!("along the wall at {a}, {what}"),
                HalfSpace::new(o, axial(v, a)),
            ));
        }
    }
    out
}

/// Each of [`planes`] cuts the leaned body as its shear cuts the upright one.
fn cut_as_its_twin(name: &str, loops: &[Bulges], v: [f64; 3]) {
    let [leaned, upright] = both::<f64>(loops, v);
    let what = format!("{name} along {v:?}");
    assert!(elliptic_walls(&leaned) > 0, "{what}: no elliptic wall");
    let whole = volume(&what, &leaned);
    let shear = Shear::uprighting(v);
    let first = [loops[0][0], loops[0][1]].map(|(x, y, _)| (x, y));
    for (plane, h) in planes(first, v) {
        let what = format!("{what}, {plane}");
        let cuts = [(&leaned, h), (&upright, shear.plane(&h))].map(|(body, h)| {
            split(&**body, &h.split_plane(tol()), tol()).unwrap_or_else(|e| panic!("{what}: {e}"))
        });
        let [a, b] = [&cuts[0], &cuts[1]].map(|cut| halves(&what, cut));
        let [cells, of_twin] = [&cuts[0], &cuts[1]].map(cells);
        assert_eq!(cells, of_twin, "{what}: faces, edges and vertices");
        same(&format!("{what}: above"), a[0], b[0]);
        same(&format!("{what}: below"), a[1], b[1]);
        let sum = (a[0].0 + a[1].0, a[0].1 + a[1].1);
        same(&format!("{what}: the sum"), sum, whole);
    }
}

#[test]
fn a_leaned_post_is_cut_as_its_twin() {
    cut_as_its_twin("the disc", &[DISC], LEAN);
}

/// Every shape along every vector: walls bored and drawn in, whose sections
/// a face crosses more than twice, and a wall leaned far.
#[test]
fn every_leaned_body_is_cut_as_its_twin() {
    for (name, loops) in [
        ("the disc", &[DISC][..]),
        ("the obround", &[OBROUND]),
        ("the bored rounded rectangle", &[ROUNDED, BORE]),
        ("the drawn-in plate", &[CONCAVE]),
    ] {
        for v in [LEAN, SHALLOW] {
            cut_as_its_twin(name, loops, v);
        }
    }
}

/// **The halves of a post hold their closed forms**, with no twin: under a
/// plane that meets no cap, the section's area by the height it crosses the
/// axis at.
#[test]
fn a_posts_halves_hold_their_closed_forms() {
    let [post, _] = both::<f64>(&[DISC], LEAN);
    for (t, n) in [(0.3, [0.0, 0.0, 1.0]), (0.5, [0.2, -0.1, 1.0]), (0.6, LEAN)] {
        let h = HalfSpace::new(LEAN.map(|c| t * c), n);
        let cut = split(&*post, &h.split_plane(tol()), tol()).unwrap();
        let [above, below] = halves("a post", &cut);
        same("above", above, (PI * LEAN[2] * (1.0 - t), 0.0));
        same("below", below, (PI * LEAN[2] * t, 0.0));
    }
}

/// The plane along the wall that touches the circle of radius `r` about
/// `(0, y)` where its normal at the angle `a` points, moved out by `d`.
fn beside(y: f64, r: f64, a: f64, d: f64) -> HalfSpace {
    let n = axial(LEAN, a);
    let o = [r * a.sin() + d * n[0], y - r * a.cos() + d * n[1], d * n[2]];
    HalfSpace::new(o, n)
}

/// **A plane that touches the wall along a ruling leaves the post whole**,
/// to within ε of it, and so does one clear of it by a few, but where its
/// nearest point is a vertex
/// (`work/sectarms/a-plane-a-few-eps-clear-of-a-bodys-nearest-vertex-refuses.md`);
/// one cut in by a few refuses typed; and one cut in past the band builds.
#[test]
fn a_plane_beside_a_leaned_wall_is_read_by_the_wall() {
    let eps = tol().eps();
    let [post, _] = both::<f64>(&[DISC], LEAN);
    let whole = (PI * LEAN[2], 0.0);
    for a in [0.3, 1.0, FRAC_PI_2, 4.0] {
        let cut = |d: f64| split(&*post, &beside(0.0, 1.0, a, d).split_plane(tol()), tol());
        for d in [0.0, 0.3 * eps, -0.3 * eps] {
            let what = format!("touching at {a}, off by {d:e}");
            let got = cut(d).unwrap_or_else(|e| panic!("{what}: {e}"));
            assert!(got.above.body().is_none(), "{what}: material past the wall");
            same(&what, halves(&what, &got)[1], whole);
        }
        match cut(3.0 * eps) {
            Ok(got) => {
                let what = format!("clear at {a}");
                assert!(got.above.body().is_none(), "{what}: material past the wall");
                same(&what, halves(&what, &got)[1], whole);
            }
            Err(e) => assert!(
                a == FRAC_PI_2
                    && matches!(e, SplitError::Reduce(SplitReduceError::SliverVertex { .. })),
                "clear at {a}: {e:?}"
            ),
        }
        let got = cut(-3.0 * eps);
        assert!(
            matches!(
                got,
                Err(SplitError::Reduce(
                    SplitReduceError::CrossingEscalated { .. }
                        | SplitReduceError::SliverVertex { .. },
                ))
            ),
            "in band at {a}: {got:?}"
        );
        let what = format!("cut in at {a}");
        let got = halves(&what, &cut(-0.05).unwrap_or_else(|e| panic!("{what}: {e}")));
        assert!(got[0].0 > 0.0, "{what}: nothing cut off");
        same(&what, (got[0].0 + got[1].0, got[0].1 + got[1].1), whole);
    }
}

/// **A sliver cut along the wall builds where its rims are too short to show
/// their class there**: `30 ε` in, at the least tolerance a rim is `2e-5` of
/// the wall's size, and its image is the general lane's.
#[test]
fn a_sliver_along_a_leaned_wall_builds() {
    let eps = tol().eps();
    let [post, _] = both::<f64>(&[DISC], LEAN);
    // Off the post's two seams, which the plane would pass in the band of.
    for a in [0.3, FRAC_PI_2] {
        let what = format!("a sliver at {a}");
        let plane = beside(0.0, 1.0, a, -30.0 * eps).split_plane(tol());
        let got = split(&*post, &plane, tol()).unwrap_or_else(|e| panic!("{what}: {e}"));
        let [above, below] = halves(&what, &got);
        assert!(above.0 > 0.0, "{what}: nothing cut off");
        same(
            &what,
            (above.0 + below.0, above.1 + below.1),
            (PI * LEAN[2], 0.0),
        );
    }
}

/// **A plane that touches a leaned bore from inside the material is a knife
/// edge**, as at a round one.
#[test]
fn a_plane_touching_a_leaned_bore_is_a_knife_edge() {
    let [plate, upright] = both::<f64>(&[ROUNDED, BORE], LEAN);
    let h = beside(0.1, 0.6, 1.0, 0.0);
    let round = Shear::uprighting(LEAN).plane(&h);
    for (what, body, h) in [("leaned", &plate, h), ("upright", &upright, round)] {
        let got = split(&**body, &h.split_plane(tol()), tol());
        assert!(
            matches!(got, Err(SplitError::Reduce(SplitReduceError::KnifeEdge(_)))),
            "{what}: {got:?}"
        );
    }
}

/// **A plane a hair off the wall's direction cuts it in an ellipse**, and
/// not along rulings: how far the wall runs is what tells a turn of `1e-4`
/// from none, at an ε of `1e-6`.
///
/// Mutant: `chord_join::section_reach` a thousandth of the wall's.
#[test]
fn a_plane_a_hair_off_the_walls_direction_is_no_ruling_cut() {
    if tol().eps() < 1e-7 {
        test_utils::vacuity::stood_down(
            "ε below 1e-7",
            "a turn that a short reach would lose is one the edge does not certify at",
        );
        return;
    }
    let [leaned, upright] = both::<f64>(&[DISC], LEAN);
    let (w, len) = (axial(LEAN, 1.0), LEAN[0].hypot(LEAN[1]).hypot(LEAN[2]));
    let n: [f64; 3] = core::array::from_fn(|i| w[i] + 1e-4 * LEAN[i] / len);
    let h = HalfSpace::new(LEAN.map(|c| 0.5 * c), n);
    let shear = Shear::uprighting(LEAN);
    let cuts = [(&leaned, h), (&upright, shear.plane(&h))]
        .map(|(body, h)| split(&**body, &h.split_plane(tol()), tol()).unwrap());
    let [a, b] = [&cuts[0], &cuts[1]].map(|cut| halves("a hair off", cut));
    same("above", a[0], b[0]);
    same("below", a[1], b[1]);
    let half = cuts[0].above.body().unwrap();
    let oval = half
        .edge_views()
        .any(|e| matches!(e.certified().unwrap().carrier(), geom::Curve3::Ellipse(..)));
    assert!(oval, "the cut runs along rulings");
}

/// **A rim vertex is read against the section that the plane cuts in the
/// leaned wall**, and not against its offset from the plane: at a plane
/// `3°` off the wall, an offset well inside ε puts the section's end three
/// ε away, which is in the band.
///
/// Mutant: `vertex_section::read_kind` answering `false` for the kind.
#[test]
fn a_vertex_beside_a_grazing_plane_is_read_against_the_walls_section() {
    let [post, _] = both::<f64>(&[DISC], LEAN);
    // The wall's normal at `(1, 0, 0)`, square to the lean and to the rim.
    let w = axial(LEAN, FRAC_PI_2);
    let len = LEAN[0].hypot(LEAN[1]).hypot(LEAN[2]);
    let (sin, cos) = 3f64.to_radians().sin_cos();
    let n: [f64; 3] = core::array::from_fn(|i| cos * w[i] + sin * LEAN[i] / len);
    let cut = |m: f64| {
        let d = m * tol().eps() * sin;
        let o = [1.0 + d * n[0], d * n[1], d * n[2]];
        split(&*post, &HalfSpace::new(o, n).split_plane(tol()), tol())
    };
    for m in [0.0, 0.4, -0.4] {
        let what = format!("{m} ε from the section");
        let got = halves(&what, &cut(m).unwrap_or_else(|e| panic!("{what}: {e}")));
        same(
            &what,
            (got[0].0 + got[1].0, got[0].1 + got[1].1),
            (PI * LEAN[2], 0.0),
        );
    }
    for m in [3.0, -3.0] {
        let got = cut(m);
        assert!(
            matches!(
                got,
                Err(SplitError::Reduce(SplitReduceError::SliverSection { .. }))
            ),
            "{m} ε from the section: {got:?}"
        );
    }
}

/// The split of `loops` along `lean` through its middle by a plane of normal
/// `n` builds at `Interval`, each half's volume enclosing the `f64` half's.
fn splits_at_the_enclosure_scalar(what: &str, (loops, lean): (&[Bulges], [f64; 3]), n: [f64; 3]) {
    let [boxed, _] = both::<Interval>(loops, lean);
    let [post, _] = both::<f64>(loops, lean);
    let h = HalfSpace::new(lean.map(|c| 0.5 * c), n);
    let wide = split(&*boxed, &h.split_plane(tol()), tol());
    let wide = wide.unwrap_or_else(|e| panic!("{what}: {e}"));
    let at = halves(what, &split(&*post, &h.split_plane(tol()), tol()).unwrap());
    for (side, (volume, pad)) in [&wide.above, &wide.below].into_iter().zip(at) {
        let body = side
            .body()
            .unwrap_or_else(|| panic!("{what}: a side is empty"));
        let got = topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
            .unwrap_or_else(|e| panic!("{what}: {e}"))
            .enclosure;
        let (lo, hi) = (got.volume.lo(), got.volume.hi());
        let slack = pad + got.volume_pad.hi() + 1e-12;
        assert!(
            lo - slack <= volume && volume <= hi + slack && hi - lo <= 1e-3,
            "{what}: {volume} in [{lo}, {hi}]"
        );
    }
}

/// **The split of a leaned disc builds at `Interval`**
/// ([`splits_at_the_enclosure_scalar`]). *Not yet*: a leaned profile with lines
/// cut level, which refuses its join order
/// (`work/bypiece/a-split-of-two-solids-by-a-turned-plane-refuses-its-join-order-at-interval.md`).
#[test]
fn a_leaned_post_is_cut_at_the_enclosure_scalar() {
    for (what, n) in [
        ("level", [0.0, 0.0, 1.0]),
        ("leaning", [0.1, 0.05, 1.0]),
        ("along the wall", axial(LEAN, 1.0)),
    ] {
        splits_at_the_enclosure_scalar(what, (&[DISC], LEAN), n);
    }
}

/// **So does an obround leaned to a third of its width, cut aslant.** Its
/// edges' ends are enclosures, so over an edge alone the points sampled on the
/// wall are enclosed wider than over the whole conic.
///
/// Mutant: the edge's points asked to be on the wall before its bound is
/// (`section_arc`), red at the least ε.
#[test]
fn a_leaned_obround_is_cut_aslant_at_the_enclosure_scalar() {
    let (s, c) = 2.7_f64.sin_cos();
    let lean = [3.0 * c, 3.0 * s, 1.0];
    let long = 10.0_f64.sqrt();
    let n = [
        lean[0] / long - 0.7 * s,
        lean[1] / long + 0.7 * c,
        lean[2] / long,
    ];
    splits_at_the_enclosure_scalar("aslant", (&[OBROUND], lean), n);
}

/// **The oracle's own premise**: a wedge bounded by planes keeps its volume
/// under the shear.
#[test]
fn a_wedge_and_its_shear_hold_one_volume() {
    let wedge = [
        HalfSpace::new([0.0; 3], [0.0, 0.0, -1.0]),
        HalfSpace::new([0.0; 3], [0.0, -1.0, 0.0]),
        HalfSpace::new([0.0, 1.0, 0.0], [0.0, 1.0, 0.0]),
        HalfSpace::new([0.0; 3], [-1.0, 0.0, 0.0]),
        HalfSpace::new([1.0, 0.0, 0.0], [1.0, 0.0, 1.0]),
    ];
    let within = [(-5.0, 5.0); 3];
    for (what, planes) in [
        ("the wedge", wedge.to_vec()),
        ("its shear", Shear::uprighting(LEAN).planes(&wedge)),
    ] {
        let body = body_of_planes(&planes, within, tol());
        same(what, volume(what, &body), (0.5, 0.0));
    }
}
