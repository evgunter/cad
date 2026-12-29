//! **A cut that parts a spline wall from the one point a side of its chart
//! is leaves a sound body.** The point is a loft's pinned corner, the corner
//! that a wall between a round and a straight outline comes to, the pole of
//! an egg, or the tip of a body drawn to a point. What is left lies on a
//! surface that still has that point, off the face, and check 6 has to say so
//! (`topo::spline_trim`, `holds_collapsed_side`).
//!
//! Each volume is held to one the kernel does not measure: the volume between
//! planes, or an integral over level sections, as each fixture says.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_1_SQRT_2, PI};
use std::sync::Arc;

use geom::{Curve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, StatedCurve};
use geom_core::spline::KnotVector;
use geom_core::{Affine3, Band, Point3, Tol, UnitVec3, Vec3};
use sweep::test_support::{
    brick, finished, pinned_square, rectangle_to_circle, rigid_places, turn_about,
};
use topo::construction::{Construct as _, FaceSurface, MefSite, MevSite};
use topo::{AtRestBody, Body, BooleanError, BooleanResult, SplitPlane};

type Span = (f64, f64);

/// `body`'s volume is `want`, inside its own certified error, which is small.
/// Measured to a micron of the boundary at every ε, the least one's own
/// resolution taking minutes.
#[track_caller]
fn holds(what: &str, body: &AtRestBody<f64>, want: f64) {
    let m = body
        .measure(topo::test_support::resolution(1e-6))
        .unwrap_or_else(|e| panic!("{what}: it measures: {e:?}"));
    let (v, pad) = (m.enclosure.volume, m.enclosure.volume_pad);
    assert!(
        (v - want).abs() <= pad + 1e-10 && pad < 1e-3 * want.max(1.0),
        "{what}: {v} ± {pad:e}, not {want}"
    );
}

#[track_caller]
fn built(what: &str, run: Result<BooleanResult<f64>, BooleanError>) -> AtRestBody<f64> {
    let run = run.unwrap_or_else(|e| panic!("{what} builds: {e:?}"));
    run.body().expect("never empty").body.clone()
}

/// The three combinations of `a` with the brick over `x`, `y` and `z`, the
/// volume of what they share being `common`.
#[track_caller]
fn combined(
    what: &str,
    a: &AtRestBody<f64>,
    (x, y, z): (Span, Span, Span),
    of_a: f64,
    common: f64,
) {
    let tol = Tol::witness();
    let b = finished("the brick", brick::<f64>(x, y, z, tol), tol);
    let of_b = (x.1 - x.0) * (y.1 - y.0) * (z.1 - z.0);
    for (op, run, want) in [
        ("less", topo::subtract(a, &b, tol), of_a - common),
        ("in common with", topo::intersect(a, &b, tol), common),
        ("with", topo::union(a, &b, tol), of_a + of_b - common),
    ] {
        let what = format!("{what}: the loft {op} the brick");
        holds(&what, &built(&what, run), want);
    }
}

// ---- A square and its image, one corner pinned ----

/// The volume inside the half spaces `n·p ≤ d` of dimension `n`'s length, by
/// Lasserre's recursion over the facets.
fn between(planes: &[(Vec<f64>, f64)]) -> f64 {
    let dim = planes[0].0.len();
    if dim == 1 {
        let (mut lo, mut hi) = (f64::NEG_INFINITY, f64::INFINITY);
        for (n, d) in planes {
            match n[0] {
                n if n > 1e-12 => hi = hi.min(d / n),
                n if n < -1e-12 => lo = lo.max(d / n),
                _ if *d < 0.0 => return 0.0,
                _ => {}
            }
        }
        return (hi - lo).max(0.0);
    }
    let facet = |i: usize| {
        let (n, d) = &planes[i];
        let k = (0..dim)
            .max_by(|&a, &b| n[a].abs().total_cmp(&n[b].abs()))
            .unwrap();
        if n[k].abs() < 1e-12 {
            return 0.0;
        }
        let rest: Vec<_> = planes
            .iter()
            .enumerate()
            .filter(|&(j, _)| j != i)
            .map(|(_, (m, e))| {
                let by = m[k] / n[k];
                let m = (0..dim).filter(|&c| c != k).map(|c| m[c] - by * n[c]);
                (m.collect(), e - by * d)
            })
            .collect();
        d / n[k].abs() * between(&rest)
    };
    #[allow(clippy::cast_precision_loss)] // three at the most
    let dim = dim as f64;
    (0..planes.len()).map(facet).sum::<f64>() / dim
}

/// The square `[−1, 1]²` lofted to its image turned half a radian about the
/// line through its corner `(−1, −1, 0)` along `(1, −1, 0)`, and its six
/// planes: a wall holds its edge and that edge's image.
fn pinned() -> (AtRestBody<f64>, Vec<(Vec<f64>, f64)>) {
    let tol = Tol::witness();
    let turn = turn_about([-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], 0.5);
    let loft = sweep::loft_body::<f64>(
        &[pinned_square(), pinned_square()],
        &rigid_places(&[Affine3::identity(), turn], tol),
        &sweep::LoftMatch::InOrder,
        1,
        tol,
    )
    .unwrap();
    let at = sweep::test_support::PINNED_SQUARE.map(|(x, y)| Point3::new(x, y, 0.0));
    let up = at.map(|p| turn.transform_point(p));
    let inside = at[0].mid(up[2]);
    let mut planes = vec![[at[0], at[1], at[2]], [up[0], up[1], up[2]]];
    for (i, far) in [(0, up[1]), (1, up[1]), (2, up[2]), (3, up[3])] {
        planes.push([at[i], at[(i + 1) % 4], far]);
    }
    let planes = planes.into_iter().map(|[a, b, c]| {
        let n = (b - a).cross(c - a);
        let d = n.dot(a - Point3::origin());
        let s = if n.dot(inside - a) > 0.0 { -1.0 } else { 1.0 };
        (vec![s * n.x, s * n.y, s * n.z], s * d)
    });
    (loft.body, planes.collect())
}

/// **A pinned loft combines with a brick wherever it parts a wall from the
/// pinned corner**: a brick across a rim, one wholly inside, a slab right
/// through, and one that takes the corner off.
#[test]
fn a_pinned_loft_cut_clear_of_its_pinned_corner() {
    let (loft, planes) = pinned();
    let whole = between(&planes);
    for (what, x, y, z) in [
        ("across the rim", (-0.3, 0.4), (-1.5, -0.7), (-0.5, 0.1)),
        ("in the wall", (0.3, 0.5), (-1.5, -0.7), (0.12, 0.2)),
        ("a slab", (0.1, 0.6), (-1.5, 1.5), (-0.5, 1.8)),
        ("the corner off", (-1.5, -0.6), (-1.5, -0.6), (-0.5, 1.5)),
        (
            "more of the corner off",
            (-1.5, -0.2),
            (-1.5, -0.2),
            (-0.5, 1.5),
        ),
    ] {
        let mut both = planes.clone();
        for (k, (lo, hi)) in [x, y, z].into_iter().enumerate() {
            let unit = |s: f64| (0..3).map(|c| if c == k { s } else { 0.0 }).collect();
            both.extend([(unit(1.0), hi), (unit(-1.0), -lo)]);
        }
        combined(what, &loft, (x, y, z), whole, between(&both));
    }
}

// ---- A rectangle lofted to a circle ----

/// The loft of the 20 × 10 rectangle to the circle of radius 4 six up. It is
/// the hull of the two, so its section at `t` of the way up is the rectangle
/// shrunk by `1 − t` with a disc of radius `4t` run round it.
fn drum() -> AtRestBody<f64> {
    let (sections, places, joined) = rectangle_to_circle(4.0, 6.0);
    sweep::loft_body::<f64>(&sections, &places, &joined, 1, Tol::witness())
        .unwrap()
        .body
}

/// The integral of `f` over `[a, b]`, by Gauss's rule on three points over
/// `n` panels.
fn integral((a, b): Span, n: u32, f: impl Fn(f64) -> f64) -> f64 {
    let h = 0.5 * (b - a) / f64::from(n);
    let far = 0.6_f64.sqrt();
    (0..n)
        .map(|i| {
            let m = a + h * f64::from(2 * i + 1);
            h * (5.0 * (f(m - h * far) + f(m + h * far)) + 8.0 * f(m)) / 9.0
        })
        .sum()
}

/// The drum's volume between the heights `z` where `x > x0` and `y > y0`.
fn drum_volume(z: Span, x0: f64, y0: f64) -> f64 {
    let area = |z: f64| {
        let t = z / 6.0;
        let (a, b, r) = (10.0 * (1.0 - t), 5.0 * (1.0 - t), 4.0 * t);
        // How far the section reaches in `y` at `x`, and its length past `y0`.
        let past = |x: f64| {
            let off = (x.abs() - a).max(0.0);
            let y = b + (r.powi(2) - off.powi(2)).max(0.0).sqrt();
            (y - y0.max(-y)).max(0.0)
        };
        let end = a + r;
        // Over the arc by its angle, where the reach turns down like a root.
        let arc = |from: f64| {
            let from = ((from - a) / r).clamp(0.0, 1.0).asin();
            integral((from, 0.5 * PI), 40, |s| {
                past(a + r * s.sin()) * r * s.cos()
            })
        };
        if x0 >= end {
            0.0
        } else if x0 >= a {
            arc(x0)
        } else if x0 > -a {
            (a - x0) * past(0.0) + arc(a)
        } else {
            assert!(x0 <= -end, "a cut across the far arc is not read");
            2.0 * (a * past(0.0) + arc(a))
        }
    };
    integral(z, 400, area)
}

/// **A rectangle's loft to a circle loses a corner, and two, and with them the
/// point that corner's wall comes to.** *Breaks if* the wall's point is not
/// read off its face.
#[test]
fn a_rectangle_to_a_circle_loses_its_corners() {
    let (tol, body) = (Tol::witness(), drum());
    let whole = drum_volume((0.0, 6.0), -20.0, -20.0);
    holds("the loft", &body, whole);
    for (what, x0, y0) in [("one", 8.0, 3.0), ("two", 5.0, -20.0)] {
        let gone = drum_volume((0.0, 6.0), x0, y0);
        let tool = finished(
            "the box",
            brick::<f64>((x0, 20.0), (y0, 20.0), (-1.0, 7.0), tol),
            tol,
        );
        let what = format!("less {what} of its corners");
        let cut = built(&what, topo::subtract(&body, &tool, tol));
        // A corner leaves the section by a kink, which the rule reads to 1e-6.
        let m = cut.measure(topo::test_support::resolution(1e-6)).unwrap();
        assert!(
            (m.enclosure.volume - (whole - gone)).abs() <= m.enclosure.volume_pad + 1e-4,
            "{what}: {} ± {:e}, not {}",
            m.enclosure.volume,
            m.enclosure.volume_pad,
            whole - gone
        );
    }
}

/// **A slab parts every wall of that loft from its point.**
#[test]
fn a_rectangle_to_a_circle_loses_a_slab() {
    let (tol, body) = (Tol::witness(), drum());
    let side = (-20.0, 20.0);
    let tool = finished("the slab", brick::<f64>(side, side, (2.0, 3.0), tol), tol);
    let all = |z| drum_volume(z, -20.0, -20.0);
    let cut = built("less a slab", topo::subtract(&body, &tool, tol));
    holds("less a slab", &cut, all((0.0, 2.0)) + all((3.0, 6.0)));
    let kept = built("the slab", topo::intersect(&body, &tool, tol));
    holds("the slab", &kept, all((2.0, 3.0)));
}

// ---- An outline drawn to a point at both ends ----

/// A plane curve in Bézier form, `(x, y)` with weights.
struct Arc2 {
    points: Vec<(f64, f64)>,
    weights: Vec<f64>,
}

/// An outline about the axis, counterclockwise, and its area.
struct Outline {
    sides: Vec<Arc2>,
    area: f64,
}

fn polygon(corners: &[(f64, f64)]) -> Outline {
    let next = |i: usize| corners[(i + 1) % corners.len()];
    let sides = (0..corners.len()).map(|i| Arc2 {
        points: vec![corners[i], next(i)],
        weights: vec![1.0; 2],
    });
    let cross = |i: usize| corners[i].0 * next(i).1 - next(i).0 * corners[i].1;
    Outline {
        sides: sides.collect(),
        area: 0.5 * (0..corners.len()).map(cross).sum::<f64>(),
    }
}

/// The unit circle in quarters.
fn circle() -> Outline {
    let turn = |q: usize| [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)][q % 4];
    let sides = (0..4).map(|q| {
        let (a, b) = (turn(q), turn(q + 1));
        Arc2 {
            points: vec![a, (a.0 + b.0, a.1 + b.1), b],
            weights: vec![1.0, FRAC_1_SQRT_2, 1.0],
        }
    });
    Outline {
        sides: sides.collect(),
        area: PI,
    }
}

/// How an outline is scaled on its way up: `(scale, height)`, a cubic with one
/// knot at the middle, no scale at either end.
struct Rise {
    points: [(f64, f64); 5],
    weights: [f64; 5],
}

/// An egg's meridian, square to the axis at both ends, its weights apart by
/// `w`.
fn egg(w: f64) -> Rise {
    Rise {
        points: [
            (0.0, -1.0),
            (0.95, -1.0),
            (1.0, 0.35),
            (0.5, 1.3),
            (0.0, 1.3),
        ],
        weights: [1.0, 1.0 + 2.0 * w, 1.0 - 2.0 * w, 1.0 + w, 1.0],
    }
}

/// A meridian that comes to a sharp point at both ends.
fn spindle() -> Rise {
    Rise {
        points: [(0.0, -1.0), (0.4, -0.7), (0.9, 0.0), (0.4, 0.7), (0.0, 1.0)],
        weights: [1.0; 5],
    }
}

const RISE_KNOTS: [f64; 9] = [0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0];

impl Rise {
    /// The scale and the height at `t`, by de Boor's recursion.
    fn at(&self, t: f64) -> (f64, f64) {
        let span = if t < 0.5 { 3 } else { 4 };
        let mut d: Vec<[f64; 3]> = (span - 3..=span)
            .map(|i| {
                let ((r, z), w) = (self.points[i], self.weights[i]);
                [r * w, z * w, w]
            })
            .collect();
        for r in 1..=3 {
            for j in (r..=3).rev() {
                let i = j + span - 3;
                let (a, b) = (RISE_KNOTS[i], RISE_KNOTS[i + 4 - r]);
                let s = (t - a) / (b - a);
                d[j] = core::array::from_fn(|k| (1.0 - s) * d[j - 1][k] + s * d[j][k]);
            }
        }
        (d[3][0] / d[3][2], d[3][1] / d[3][2])
    }

    /// `∫r²dz` up to the height `z`: the volume over the outline's area.
    fn below(&self, z: f64) -> f64 {
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..80 {
            let t = 0.5 * (lo + hi);
            if self.at(t).1 < z { lo = t } else { hi = t }
        }
        // By parts, so that no derivative is asked: `r²z − ∫2 r z dr` would
        // ask one as well, so a fine sum of cones between sections.
        let n = 40_000;
        let at = |i: u32| self.at(lo * f64::from(i) / f64::from(n));
        (0..n)
            .map(|i| {
                let ((r, y), (s, x)) = (at(i), at(i + 1));
                (x - y) * (r * r + r * s + s * s) / 3.0
            })
            .sum()
    }
}

/// `outline` run up `rise`: a wall to a side, each ending in the body's one
/// point at the foot and in its one point at the top.
fn drawn(outline: &Outline, rise: &Rise, tol: Tol) -> AtRestBody<f64> {
    let up = KnotVector::clamped(RISE_KNOTS.to_vec(), 3).unwrap();
    let net = |side: &Arc2| {
        let p = side.points.len();
        let round = KnotVector::clamped([vec![0.0; p], vec![1.0; p]].concat(), p - 1).unwrap();
        let (mut points, mut weights) = (Vec::new(), Vec::new());
        for (&(x, y), a) in side.points.iter().zip(&side.weights) {
            for (&(r, z), b) in rise.points.iter().zip(&rise.weights) {
                // A foot on the axis is one point, no `-0` among its zeros.
                points.push(Point3::new(r * x + 0.0, r * y + 0.0, z));
                weights.push(a * b);
            }
        }
        Arc::new(NurbsSurface::new(round, up.clone(), points, weights).unwrap())
    };
    let nets: Vec<_> = outline.sides.iter().map(net).collect();
    let end = |k: usize| Point3::new(0.0, 0.0, rise.points[k].1);
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(end(0), FaceSense::ALONG).unwrap();
    let lone = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let axis = body.mev_line(lone, end(4), tol).unwrap();
    let (mut faces, mut struts) = (vec![seed.face; nets.len()], vec![axis.edge]);
    let mut right = axis.he_plus;
    for i in (1..nets.len()).rev() {
        let site = MefSite::Chords {
            he1: right,
            he2: axis.he_minus,
        };
        let cut = body.mef_chord(site, tol).unwrap();
        faces[i] = cut.face;
        struts.insert(1, cut.edge);
        right = cut.he_plus;
    }
    let mut keys = Vec::new();
    for (net, &face) in nets.iter().zip(&faces) {
        let wall = FaceSurface::New {
            surface: Surface::Nurbs(Arc::clone(net)),
            sense: FaceSense::ALONG,
        };
        keys.push(body.set_face_surface(face, wall).unwrap());
    }
    for ((net, &key), &edge) in nets.iter().zip(&keys).zip(&struts) {
        let carrier = Curve3::Nurbs(Arc::new(geom_brep::boundary_iso_u(net, false).unwrap()));
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::iso(key, 0.0, 0.0, 1.0, 0.0, 1.0),
            carrier: StatedCurve::new(carrier),
            param_start: 0.0,
            param_end: 1.0,
        };
        body.set_edge_curve(edge, spec, tol).unwrap();
    }
    let band = Band::linear(tol).unwrap();
    for edge in struts {
        let sides = topo::edge_faces(&body, edge).map(|f| body.get_face(f).unwrap().surface);
        if let Ok(across) = body.dihedral_across(edge, sides, band).unwrap()
            && let geom_brep::MustCarryDescription::Intrinsic(spec) = across.description
        {
            body.restate_stored_edge(edge, spec, tol).unwrap();
        }
    }
    topo::finish(topo::Built::of(body), tol).unwrap_or_else(|e| panic!("at rest: {e:?}"))
}

/// `body` parted at the height `z`: what is above, and what is below.
fn parted(what: &str, body: &AtRestBody<f64>, z: f64, tol: Tol) -> [AtRestBody<f64>; 2] {
    let level = SplitPlane {
        origin: Point3::new(0.0, 0.0, z),
        normal: UnitVec3::new(
            Vec3::unit_z(),
            geom_core::test_support::StandIn::Reading,
            Band::linear(tol).unwrap(),
        )
        .unwrap(),
    };
    let cut =
        topo::split(body, &level, tol).unwrap_or_else(|e| panic!("{what} splits at {z}: {e:?}"));
    [&cut.above, &cut.below].map(|side| side.body().expect("both sides").clone())
}

/// `outline` drawn to a point at each end, parted at `z`, and less a slab.
fn cut_between_its_points(what: &str, outline: &Outline, rise: &Rise) {
    let tol = Tol::witness();
    let body = drawn(outline, rise, tol);
    let of = |z: f64| outline.area * rise.below(z);
    let whole = of(2.0);
    // Cones between 40,000 sections.
    let near = |what: &str, body: &AtRestBody<f64>, want: f64| {
        let m = body.measure(topo::test_support::resolution(1e-6)).unwrap();
        let (v, pad) = (m.enclosure.volume, m.enclosure.volume_pad);
        assert!(
            (v - want).abs() <= pad + 1e-7 && pad < 1e-3,
            "{what}: {v} ± {pad:e}, not {want}"
        );
    };
    let [above, below] = parted(what, &body, 0.5, tol);
    near(&format!("{what}, above"), &above, whole - of(0.5));
    near(&format!("{what}, below"), &below, of(0.5));
    let side = (-3.0, 3.0);
    let slab = finished("the slab", brick::<f64>(side, side, (-0.2, 0.5), tol), tol);
    let run = built(what, topo::subtract(&body, &slab, tol));
    near(
        &format!("{what}, less a slab"),
        &run,
        whole - of(0.5) + of(-0.2),
    );
    let run = built(what, topo::intersect(&body, &slab, tol));
    near(&format!("{what}, the slab"), &run, of(0.5) - of(-0.2));
}

/// **An egg loses an end, and its middle**, its meridian unweighted and
/// weighted: a weighted wall's edges are rational.
#[test]
fn an_egg_loses_an_end() {
    cut_between_its_points("the egg", &circle(), &egg(0.0));
    cut_between_its_points("the weighted egg", &circle(), &egg(0.05));
}

/// **A square, a triangle, a concave L and a circle, each drawn to a point at
/// both ends, lose one of them.**
#[test]
fn outlines_drawn_to_a_point_lose_it() {
    let square = [(1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)];
    let triangle = [(1.0, 0.0), (-0.5, 0.9), (-0.5, -0.9)];
    let ell = [
        (-0.5, -0.5),
        (1.0, -0.5),
        (1.0, 0.25),
        (0.25, 0.25),
        (0.25, 1.0),
        (-0.5, 1.0),
    ];
    for (what, outline) in [
        ("the square", polygon(&square)),
        ("the triangle", polygon(&triangle)),
        ("the L", polygon(&ell)),
        ("the circle", circle()),
    ] {
        cut_between_its_points(what, &outline, &spindle());
    }
}
