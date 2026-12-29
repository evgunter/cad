//! **Two bands meet at a corner where a rim is round** (the crate README,
//! "Where a band ends, and where it turns"): a line with an arc, and two
//! arcs, at outward and inward corners, on rims that round outward (a
//! plate's top) and inward (a pocket's floor, a boss's foot), for a fillet
//! and a chamfer.
//!
//! # The oracle
//!
//! Every wall here is square to the face the rim lies on. So at a depth
//! `t` under that face the section is the outline with each requested side
//! moved in by one offset: `r − √(r² − (r − t)²)` for a round of radius `r`
//! and `r − t` for a bevel. What the blend takes, or fills, is the area
//! between the two outlines summed over the depth. [`area`] reads it off
//! the outline's lines and circles alone, by its own crossings, and knows
//! nothing of tori, cylinders or seams.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to!["crates/sweep/src/blend/"];

use core::f64::consts::{FRAC_PI_2, TAU};

use geom_core::{Bounds, CertifiedBounds, Decide, Interval, Point2, Point3, Tol, Vec3};
use profile::{SketchPlane, test_support::bulge_loop};
use sweep::blend::{BlendDecision, BlendError, Blended, UnbuiltEnd, chamfer_edges, fillet_edges};
use sweep::test_support::{assert_naming_totality, at_rest, extruded, sketch_from_axes};
use topo::{Body, EdgeKey, VertexKey, validate_geometric};

pub(super) fn tol() -> Tol {
    Tol::witness()
}

/// An outline's vertices, each with the bulge of the side it starts, run
/// counterclockwise.
pub(super) type Outline = Vec<(f64, f64, f64)>;

/// The bulge of an arc turning `degrees`, positive counterclockwise.
pub(super) fn arc(degrees: f64) -> f64 {
    (degrees.to_radians() / 4.0).tan()
}

/// The outlines, by the corners that they turn at.
fn outlines() -> Vec<(&'static str, Outline)> {
    let s3 = 0.75_f64.sqrt();
    // Where the keyhole's slot, 0.4 wide, meets its circle of radius ½
    // about (0, −1).
    let half = 0.4_f64.asin();
    let slot = -1.0 + 0.5 * half.cos();
    let hole = arc(2.0 * half.to_degrees() - 360.0);
    vec![
        // A line and an arc that bulges out, at outward corners.
        ("half disc", vec![(-1.0, 0.0, 0.0), (1.0, 0.0, arc(180.0))]),
        (
            "short segment",
            vec![(-s3, 0.5, 0.0), (s3, 0.5, arc(120.0))],
        ),
        (
            "long segment",
            vec![(-s3, -0.5, 0.0), (s3, -0.5, arc(240.0))],
        ),
        // The same, with a corner of two lines, outward and inward.
        (
            "pie slice",
            vec![(0.0, 0.0, 0.0), (1.0, 0.0, arc(90.0)), (0.0, 1.0, 0.0)],
        ),
        (
            "pie less a slice",
            vec![(0.0, 0.0, 0.0), (1.0, 0.0, arc(270.0)), (0.0, -1.0, 0.0)],
        ),
        // Two arcs: both out, of one radius and of two, and one biting in.
        ("lens", vec![(0.0, -s3, arc(120.0)), (0.0, s3, arc(120.0))]),
        (
            "uneven lens",
            vec![(0.0, -0.5, arc(60.0)), (0.0, 0.5, arc(150.0))],
        ),
        (
            "crescent",
            vec![(0.0, -s3, arc(240.0)), (0.0, s3, -arc(120.0))],
        ),
        // An arc that bites into the material, at outward corners, one that
        // stands out of it at inward ones, and one that bites at inward ones.
        (
            "bite",
            notched(vec![(0.5, 0.0, -arc(180.0)), (-0.5, 0.0, 0.0)]),
        ),
        (
            "bump",
            notched(vec![(0.5, 0.0, arc(180.0)), (-0.5, 0.0, 0.0)]),
        ),
        (
            "keyhole",
            notched(vec![
                (0.2, 0.0, 0.0),
                (0.2, slot, hole),
                (-0.2, slot, 0.0),
                (-0.2, 0.0, 0.0),
            ]),
        ),
    ]
}

/// A block's outline under `y = 0`, its top side broken by `run`.
fn notched(run: Outline) -> Outline {
    let mut o = vec![(-2.0, -2.5, 0.0), (2.0, -2.5, 0.0), (2.0, 0.0, 0.0)];
    o.extend(run);
    o.push((-2.0, 0.0, 0.0));
    o
}

pub(super) fn outline(name: &str) -> Outline {
    outlines()
        .into_iter()
        .find(|(n, _)| *n == name)
        .unwrap_or_else(|| panic!("no outline {name}"))
        .1
}

/// The outline in a mirror, run counterclockwise again.
pub(super) fn mirrored(o: &Outline) -> Outline {
    let n = o.len();
    (0..n)
        .map(|k| {
            // The side from vertex `i` to `i + 1` now runs from the latter.
            let i = (2 * n - 1 - k) % n;
            let (x, y, _) = o[(i + 1) % n];
            (-x, y, o[i].2)
        })
        .collect()
}

/// One side's carrier: a line `n·p = d`, `n` into the outline, or a circle.
#[derive(Clone, Copy, Debug)]
pub(super) enum Side {
    Line { n: (f64, f64), d: f64 },
    Arc { c: (f64, f64), r: f64, ccw: bool },
}

impl Side {
    pub(super) fn of(o: &Outline, i: usize) -> Self {
        let ((x0, y0, q), (x1, y1, _)) = (o[i], o[(i + 1) % o.len()]);
        let (dx, dy) = (x1 - x0, y1 - y0);
        let l = dx.hypot(dy);
        let n = (-dy / l, dx / l);
        if q == 0.0 {
            return Self::Line {
                n,
                d: n.0 * x0 + n.1 * y0,
            };
        }
        let h = l * (1.0 - q * q) / (4.0 * q);
        Self::Arc {
            c: (
                f64::midpoint(x0, x1) + n.0 * h,
                f64::midpoint(y0, y1) + n.1 * h,
            ),
            r: l * (1.0 + q * q) / (4.0 * q.abs()),
            ccw: q > 0.0,
        }
    }

    /// Moved into the outline by `g`.
    pub(super) fn inset(self, g: f64) -> Self {
        match self {
            Self::Line { n, d } => Self::Line { n, d: d + g },
            Self::Arc { c, r, ccw } => Self::Arc {
                c,
                r: if ccw { r - g } else { r + g },
                ccw,
            },
        }
    }

    /// Where two carriers cross, the crossing nearer `near`.
    fn meet(self, other: Self, near: (f64, f64)) -> (f64, f64) {
        let across = |n: (f64, f64), d: f64, c: (f64, f64), r: f64| {
            let h = d - n.0 * c.0 - n.1 * c.1;
            // Nought where the two touch, whatever the last bits say.
            let half = (r * r - h * h).max(0.0).sqrt();
            let foot = (c.0 + n.0 * h, c.1 + n.1 * h);
            let ends = [half, -half].map(|s| (foot.0 - n.1 * s, foot.1 + n.0 * s));
            let off = |p: (f64, f64)| (p.0 - near.0).hypot(p.1 - near.1);
            if off(ends[0]) < off(ends[1]) {
                ends[0]
            } else {
                ends[1]
            }
        };
        match (self, other) {
            (Self::Line { n, d }, Self::Line { n: m, d: e }) => {
                let k = n.0 * m.1 - n.1 * m.0;
                ((d * m.1 - e * n.1) / k, (n.0 * e - m.0 * d) / k)
            }
            (Self::Line { n, d }, Self::Arc { c, r, .. })
            | (Self::Arc { c, r, .. }, Self::Line { n, d }) => across(n, d, c, r),
            (Self::Arc { c, r, .. }, Self::Arc { c: c2, r: r2, .. }) => {
                let (dx, dy) = (c2.0 - c.0, c2.1 - c.1);
                let l = dx.hypot(dy);
                let n = (dx / l, dy / l);
                let a = (r * r - r2 * r2 + l * l) / (2.0 * l);
                across(n, n.0 * c.0 + n.1 * c.1 + a, c, r)
            }
        }
    }
}

/// The area inside the outline with each side `i` that `moves` admits moved
/// in by `g`, out where `g < 0`.
fn area(o: &Outline, moves: &impl Fn(usize) -> bool, g: f64) -> f64 {
    inset(o, moves, g).0
}

/// The area inside the outline so moved, and its length. Each corner is
/// followed from the outline's own in steps, so it is the one the offsets
/// grow into.
pub(super) fn zz_corners(o: &Outline, moves: &impl Fn(usize) -> bool, g: f64) -> Vec<(f64, f64)> {
    let n = o.len();
    let sides: Vec<Side> = (0..n).map(|i| Side::of(o, i)).collect();
    let moved = |i: usize, g: f64| sides[i].inset(if moves(i) { g } else { 0.0 });
    (0..n).map(|i| (1..=16).fold((o[i].0, o[i].1), |p, k| { let g = g * f64::from(k) / 16.0; moved((i + n - 1) % n, g).meet(moved(i, g), p) })).collect()
}

pub(super) fn inset(o: &Outline, moves: &impl Fn(usize) -> bool, g: f64) -> (f64, f64) {
    const STEPS: u32 = 16;
    let n = o.len();
    let sides: Vec<Side> = (0..n).map(|i| Side::of(o, i)).collect();
    let moved = |i: usize, g: f64| sides[i].inset(if moves(i) { g } else { 0.0 });
    let corners: Vec<(f64, f64)> = (0..n)
        .map(|i| {
            (1..=STEPS).fold((o[i].0, o[i].1), |p, k| {
                let g = g * f64::from(k) / f64::from(STEPS);
                moved((i + n - 1) % n, g).meet(moved(i, g), p)
            })
        })
        .collect();
    (0..n)
        .map(|i| {
            let (p, q) = (corners[i], corners[(i + 1) % n]);
            let chord = 0.5 * (p.0 * q.1 - q.0 * p.1);
            let Side::Arc { c, r, ccw } = moved(i, g) else {
                return (chord, (q.0 - p.0).hypot(q.1 - p.1));
            };
            let at = |p: (f64, f64)| (p.1 - c.1).atan2(p.0 - c.0);
            let turn = if ccw {
                (at(q) - at(p)).rem_euclid(TAU)
            } else {
                -(at(p) - at(q)).rem_euclid(TAU)
            };
            (chord + 0.5 * r * r * (turn - turn.sin()), r * turn.abs())
        })
        .fold((0.0, 0.0), |(a, l), (da, dl)| (a + da, l + dl))
}

/// Simpson's rule over `[0, b]`.
fn integral(f: impl Fn(f64) -> f64, b: f64) -> f64 {
    const HALVES: u32 = 400;
    let h = b / f64::from(2 * HALVES);
    let inner: f64 = (1..2 * HALVES)
        .map(|i| f(f64::from(i) * h) * if i % 2 == 1 { 4.0 } else { 2.0 })
        .sum();
    (f(0.0) + inner + f(b)) * h / 3.0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Verb {
    Fillet,
    Chamfer,
}
use Verb::{Chamfer, Fillet};

pub(super) const VERBS: [Verb; 2] = [Fillet, Chamfer];

impl Verb {
    pub(super) fn apply<T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy>(
        self,
        body: &T::Finished,
        edges: &[EdgeKey],
        size: T,
    ) -> Result<Blended<T>, BlendError> {
        match self {
            Fillet => fillet_edges(body, edges, size, tol()),
            Chamfer => chamfer_edges(body, edges, size, tol()),
        }
        .map_err(|e| e.error)
    }

    /// What the verb moves along the whole of `o` at `size`, its rim's
    /// offsets running into the outline (`way = 1`) or out of it (`−1`).
    pub(super) fn moves(self, o: &Outline, size: f64, way: f64) -> f64 {
        self.moves_along(o, &|_| true, size, way)
    }

    /// [`Self::moves`] along the sides that `run` admits, the others left
    /// standing.
    pub(super) fn moves_along(
        self,
        o: &Outline,
        run: &impl Fn(usize) -> bool,
        size: f64,
        way: f64,
    ) -> f64 {
        let whole = area(o, run, 0.0);
        let gap = |g: f64| (whole - area(o, run, way * g)).abs();
        // Both substitutions crowd toward the full offset, where a rim whose
        // corners are about to close has an area that goes as the three
        // halves power of what is left.
        match self {
            // By the ball's angle `t = u²`: the depth is `r(1 − cos t)`, the
            // offset `r(1 − sin t)`.
            Fillet => integral(
                |u| {
                    let t = u * u;
                    gap(size * (1.0 - t.sin())) * size * t.sin() * 2.0 * u
                },
                FRAC_PI_2.sqrt(),
            ),
            // By the offset `r(1 − u²)`.
            Chamfer => integral(|u| gap(size * (1.0 - u * u)) * size * 2.0 * u, 1.0),
        }
    }
}

pub(super) fn prism<T: Decide + topo::AtRestPolicy>(
    o: &Outline,
    plane: SketchPlane<T>,
    h: f64,
) -> Body<T> {
    let verts = o
        .iter()
        .map(|&(x, y, q)| (Point2::new(x, y).map(T::from_f64), T::from_f64(q)))
        .collect();
    extruded(plane, vec![bulge_loop(verts)], T::from_f64(h), tol())
}

pub(super) fn at_height<T: Decide>(z: f64) -> SketchPlane<T> {
    SketchPlane::xy_at(Point3::new(0.0, 0.0, z).map(T::from_f64))
}

pub(super) fn mid<T: Bounds>(x: T) -> f64 {
    f64::midpoint(
        geom_core::interval::certified_lo(x),
        geom_core::interval::certified_hi(x),
    )
}

pub(super) fn point<T: Decide + Bounds>(body: &Body<T>, v: VertexKey) -> Point3<f64> {
    body.get_point(body.get_vertex(v).unwrap().point)
        .unwrap()
        .map(mid)
}

/// The edges both of whose ends `keep` admits, in key order.
pub(super) fn edges_where<T: Decide + Bounds>(
    body: &Body<T>,
    keep: impl Fn(Point3<f64>) -> bool,
) -> Vec<EdgeKey> {
    let mut all = topo::query::all_edges(body);
    all.sort_unstable();
    all.retain(|&e| {
        let (a, b) = body.edge_vertices(e).unwrap();
        keep(point(body, a)) && keep(point(body, b))
    });
    all
}

/// The volume and the half-width of its certified enclosure.
pub(super) fn volume<T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy>(
    body: &T::Finished,
) -> (f64, f64) {
    use geom_core::test_support::RawEnds as _;
    let p = topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
        .expect("certified volume")
        .enclosure;
    (
        f64::midpoint(p.volume.lo(), p.volume.hi()),
        0.5 * (p.volume.hi() - p.volume.lo()) + p.volume_pad,
    )
}

/// Blend the whole of `edges`, a rim of `o`, and hold the result: valid at
/// rest, every entity named, one band a side and one seam a corner, and
/// the volume moved by the oracle's.
fn holds<T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy>(
    what: &str,
    body: &T::Finished,
    edges: &[EdgeKey],
    (verb, size): (Verb, f64),
    truth: f64,
) {
    let out = verb
        .apply::<T>(body, edges, T::from_f64(size))
        .unwrap_or_else(|e| panic!("{what}, {verb:?} {size}: {e}"));
    validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("{what}, {verb:?}: {e:?}"));
    assert_naming_totality(body, &out, edges, what);
    assert_eq!(
        out.naming.blends.len(),
        edges.len(),
        "{what}: a band a side"
    );
    assert_eq!(
        out.naming.mitres.len(),
        edges.len(),
        "{what}: a seam a corner"
    );
    assert_eq!(
        out.naming.turn_feet.len(),
        edges.len(),
        "{what}: a foot each"
    );
    moves_by::<T>(what, body, &out, truth);
}

/// The volume that the blend moved is the oracle's.
pub(super) fn moves_by<T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy>(
    what: &str,
    body: &T::Finished,
    out: &Blended<T>,
    truth: f64,
) {
    let ((v0, w0), (v1, w1)) = (volume::<T>(body), volume::<T>(&out.body));
    let moved = (v1 - v0).abs();
    assert!(
        w0 + w1 < 2e-6 + 100.0 * tol().eps(),
        "{what}: the enclosure claims ±{}",
        w0 + w1
    );
    assert!(
        (moved - truth).abs() <= w0 + w1 + 1e-10,
        "{what}: moved {moved}, the outline's offsets say {truth} (±{})",
        w0 + w1
    );
}

/// The size each outline is blended at: under the smallest that any of its
/// features leaves room for.
pub(super) fn size_for(name: &str) -> f64 {
    match name {
        "uneven lens" => 0.05,
        _ => 0.1,
    }
}

/// **A plate's whole top rim**, every outline, both verbs, the edges asked
/// for in either order.
fn a_plates_rim<T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy>(names: &[&str]) {
    for name in names {
        let o = outline(name);
        let body = at_rest(&prism::<T>(&o, at_height(0.0), 1.0), tol());
        let mut rim = edges_where(&body, |p| (p.z - 1.0).abs() < 1e-9);
        assert_eq!(rim.len(), o.len(), "{name}: the top rim");
        for verb in VERBS {
            let truth = verb.moves(&o, size_for(name), 1.0);
            holds::<T>(name, &body, &rim, (verb, size_for(name)), truth);
            rim.reverse();
        }
    }
}

#[test]
fn a_line_and_an_arc_meet_at_outward_corners() {
    a_plates_rim::<f64>(&["half disc", "short segment", "long segment", "bite"]);
}

#[test]
fn a_line_and_an_arc_meet_at_inward_corners() {
    a_plates_rim::<f64>(&["bump", "keyhole"]);
}

#[test]
fn a_pie_slices_third_corner_is_two_lines() {
    a_plates_rim::<f64>(&["pie slice", "pie less a slice"]);
}

#[test]
fn two_arcs_meet() {
    a_plates_rim::<f64>(&["lens", "uneven lens", "crescent"]);
}

/// The same bodies at the certified scalar. At the finest `ε` its
/// enclosures are wider than the band, as a plain cylinder's rim's are
/// (`work/band/some-closed-rims-refuse-at-interval-at-eps-1e-12.md`).
fn a_plates_rim_at_interval(names: &[&str]) {
    if tol().eps() < 1e-11 {
        test_utils::vacuity::stood_down(
            "a round corner at Interval at the finest ε",
            "its enclosures are wider than the band there",
        );
        return;
    }
    a_plates_rim::<Interval>(names);
}

#[test]
fn a_line_and_an_arc_meet_at_interval() {
    a_plates_rim_at_interval(&["half disc", "bump"]);
}

#[test]
fn two_arcs_meet_at_interval() {
    a_plates_rim_at_interval(&["lens"]);
}

/// The bulge of an arc turning `off` past a quarter.
pub(super) fn quarter(off: f64) -> f64 {
    ((FRAC_PI_2 + off) / 4.0).tan()
}

/// An L-shaped plate's outline, its first three sides a run round one
/// corner: a line, an arc turning `off` past a quarter, and a line.
pub(super) fn ell(off: f64) -> Outline {
    vec![
        (0.0, 0.0, 0.0),
        (1.6, 0.0, quarter(off)),
        (2.0, 0.4, 0.0),
        (2.0, 1.0, 0.0),
        (1.0, 1.0, 0.0),
        (1.0, 2.0, 0.0),
        (0.0, 2.0, 0.0),
    ]
}

/// Whether `p` stands over [`ell`]'s run.
fn on_the_ells_run(p: Point3<f64>) -> bool {
    p.y == 0.0 || (p.x == 2.0 && p.y <= 1.0)
}

/// **A corner nearly tangent builds, or says that it is.** A degree off, a
/// chamfer's bands cross at an angle and build. A fillet's cross at a small
/// one, where their seam is read or says it is not: what is built is held to
/// the oracle's volume. Off by the root of `ε`, the two rims stand within
/// `ε` of touching, and neither verb reads a crossing.
#[test]
fn a_corner_nearly_tangent_builds_or_says_so() {
    for (off, bevels) in [(2e-2, true), (tol().eps().sqrt(), false)] {
        for off in [off, -off] {
            let o = ell(off);
            let body = at_rest(&prism::<f64>(&o, at_height(0.0), 0.5), tol());
            let rim = edges_where(&body, |p| (p.z - 0.5).abs() < 1e-9 && on_the_ells_run(p));
            assert_eq!(rim.len(), 3, "the run");
            for verb in VERBS {
                for size in [0.1, 0.01] {
                    let what = format!("{off} off tangent, {verb:?} {size}");
                    let got = verb.apply::<f64>(&body, &rim, size);
                    if bevels && (verb == Chamfer || got.is_ok()) {
                        let out = got.unwrap_or_else(|e| panic!("{what}: {e}"));
                        validate_geometric(&out.body, tol())
                            .unwrap_or_else(|e| panic!("{what}: {e:?}"));
                        let truth = verb.moves_along(&o, &|i| i < 3, size, 1.0);
                        moves_by::<f64>(&what, &body, &out, truth);
                        continue;
                    }
                    let Err(e) = got else {
                        panic!("{what}: built");
                    };
                    let expected = match &e {
                        BlendError::UnbuiltEnd(UnbuiltEnd::NearlyTangent { .. }) => !bevels,
                        BlendError::UnbuiltEnd(UnbuiltEnd::SeamUnread { .. }) => bevels,
                        _ => false,
                    };
                    assert!(expected, "{what}: {e:?}");
                    // The chamfer is offered where it builds, and there alone,
                    // and no size is named.
                    let told = e.to_string();
                    assert_eq!(told.contains("chamfer the two edges"), bevels, "{told}");
                    assert!(!told.contains("only below"), "{told}");
                }
            }
        }
    }
}

/// **A corner drawn a definite angle off tangent is two corners**, at which
/// the bands meet, beside corners that are tangent: a rounded rectangle one
/// of whose arcs sweeps short of its quarter turn, or past it, whose whole
/// top rim is asked for; and an L-shaped plate's run of a side, an arc and a
/// side, cut off at both ends. The arc's chord stands between the feet of
/// the quarter turn. Half a radian short, the L's arc is of a circle whose
/// far side reaches the plate's inner wall, which its band does not.
#[test]
fn an_arc_off_tangent_meets_its_sides_at_two_corners() {
    for off in [-0.5, 0.4, -0.2, 0.2, -0.05, 0.05] {
        let q = quarter(0.0);
        let rounded = vec![
            (-0.7, -0.6, 0.0),
            (0.7, -0.6, quarter(off)),
            (1.0, -0.3, 0.0),
            (1.0, 0.3, q),
            (0.7, 0.6, 0.0),
            (-0.7, 0.6, q),
            (-1.0, 0.3, 0.0),
            (-1.0, -0.3, q),
        ];
        // The rim's eight bands are read at one angle each way.
        let whole = matches!(off, -0.2 | 0.05).then_some(("rounded", rounded, 8));
        for (name, o, run) in whole.into_iter().chain([("ell", ell(off), 3)]) {
            let body = at_rest(&prism::<f64>(&o, at_height(0.0), 0.5), tol());
            let rim = edges_where(&body, |p| {
                (p.z - 0.5).abs() < 1e-9 && (run == 8 || on_the_ells_run(p))
            });
            assert_eq!(rim.len(), run, "{name}: the run");
            for verb in VERBS {
                let what = format!("{name}, {off} off tangent, {verb:?}");
                let out = match verb.apply::<f64>(&body, &rim, 0.1) {
                    Ok(out) => out,
                    // A fillet's seam is read this near tangent only where
                    // `ε` is fine
                    // (`work/band/a-round-corners-fillet-refuses-where-its-bands-cross-at-a-small-angle.md`).
                    Err(BlendError::UnbuiltEnd(UnbuiltEnd::SeamUnread { .. }))
                        if verb == Fillet && tol().eps() > 1e-9 =>
                    {
                        continue;
                    }
                    Err(e) => panic!("{what}: {e}"),
                };
                validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
                assert_eq!(out.naming.blends.len(), run, "{what}: a band a side");
                assert_eq!(out.naming.turn_feet.len(), 2, "{what}: two corners");
                let truth = verb.moves_along(&o, &|i| i < run, 0.1, 1.0);
                moves_by::<f64>(&what, &body, &out, truth);
            }
        }
    }
}

/// **Where a blend fills**: a pocket's floor, whose rim runs into the
/// pocket, and a boss's foot, whose rim runs out over the plate. The
/// corners that turn outward on one turn inward on the other.
fn a_filled_rim(names: &[&str]) {
    let block = vec![
        (-4.0, -4.0, 0.0),
        (4.0, -4.0, 0.0),
        (4.0, 4.0, 0.0),
        (-4.0, 4.0, 0.0),
    ];
    for name in names {
        let o = outline(name);
        let tool = |z: f64| at_rest(&prism::<f64>(&o, at_height(z), 1.0), tol());
        let slab = |h: f64| at_rest(&prism::<f64>(&block, at_height(0.0), h), tol());
        let pocket = topo::boolean::subtract(&slab(1.0), &tool(0.5), tol()).unwrap();
        let boss = topo::boolean::union(&slab(0.5), &tool(0.2), tol()).unwrap();
        for (what, made, way) in [("pocket", pocket, 1.0), ("boss", boss, -1.0)] {
            let body = at_rest(&made.body().expect("a body").body, tol());
            let rim = edges_where(&body, |p| {
                (p.z - 0.5).abs() < 1e-9 && p.x.abs() < 3.9 && p.y.abs() < 3.9
            });
            assert_eq!(rim.len(), o.len(), "{name} {what}: the rim at the floor");
            for verb in VERBS {
                let truth = verb.moves(&o, size_for(name), way);
                let what = format!("{name} {what}");
                holds::<f64>(&what, &body, &rim, (verb, size_for(name)), truth);
            }
        }
    }
}

#[test]
fn a_pockets_floor_and_a_bosss_foot_fill_at_their_corners() {
    a_filled_rim(&["half disc", "pie slice", "bump"]);
}

#[test]
fn a_filled_rim_of_two_arcs_meets_at_its_corners() {
    a_filled_rim(&["lens", "crescent"]);
}

/// **Neither a turn of the body in space nor a mirror changes what is
/// taken.**
#[test]
fn a_turned_and_a_mirrored_plate_give_the_same_corner() {
    let n = Vec3::new(1.0, -2.0, 0.5).normalize();
    let (u, v) = n.orthonormal_basis();
    let foot = Point3::new(3.0, -0.2, 0.7);
    for name in ["half disc", "bump", "uneven lens"] {
        let o = outline(name);
        for (pose, o) in [("turned", o.clone()), ("turned in a mirror", mirrored(&o))] {
            let plane = sketch_from_axes(foot, u, v, tol());
            let body = at_rest(&prism::<f64>(&o, plane, 1.0), tol());
            let rim = edges_where(&body, |p| ((p - foot).dot(n) - 1.0).abs() < 1e-9);
            assert_eq!(rim.len(), o.len(), "{name}: the top rim");
            for verb in VERBS {
                let truth = verb.moves(&o, size_for(name), 1.0);
                let what = format!("{name}, {pose}");
                holds::<f64>(&what, &body, &rim, (verb, size_for(name)), truth);
            }
        }
    }
}

/// **The bands come apart at the size the refusal names.** On a disc's
/// segment the two trims part at half its height, where the two seams meet
/// and the top face closes: ½ for the half disc of radius 1 and ¼ for the
/// segment ½ high. Just below it both verbs build, the two seams a hair
/// apart; at and past it both refuse in one voice, and the refusal names
/// the size, though the fillet's ball folds at the same size on the half
/// disc.
#[test]
fn the_bands_come_apart_at_the_size_the_refusal_names() {
    for (name, limit) in [("half disc", 0.5), ("short segment", 0.25)] {
        let o = outline(name);
        let body = at_rest(&prism::<f64>(&o, at_height(0.0), 1.0), tol());
        let rim = edges_where(&body, |p| (p.z - 1.0).abs() < 1e-9);
        for verb in VERBS {
            for share in [0.8, 0.98] {
                let size = limit * share;
                holds::<f64>(name, &body, &rim, (verb, size), verb.moves(&o, size, 1.0));
            }
            for share in [1.0, 1.02, 1.6] {
                let size = limit * share;
                let got = verb.apply::<f64>(&body, &rim, size);
                let Err(BlendError::UnbuiltEnd(UnbuiltEnd::BandsApart { below, margin, .. })) = got
                else {
                    panic!("{name}, {verb:?} {size}: {got:?}");
                };
                assert!((below - limit).abs() < 1e-12, "{name}: {below}");
                assert_eq!(margin.predicate, BlendDecision::TurnTrims.erased());
                let told = got.unwrap_err().to_string();
                // The outline's own rounding can put its limit a hair under
                // the round number, and a size to type is told downward.
                let named = [limit, limit - 1e-3].map(|x| format!("only below {x} m"));
                assert!(named.iter().any(|n| told.contains(n)), "{name}: {told}");
            }
        }
    }
}

/// **A thin segment's two corners stand close together**, each in reach of
/// where the other's bands touch: a sagitta of 34 mm on a radius of 1 m builds
/// to within a hundredth of its largest size, the edges asked for in either
/// order. A coarse `ε` leaves the fillet's seam unread there
/// (`work/band/a-round-corners-fillet-refuses-where-its-bands-cross-at-a-small-angle.md`).
#[test]
fn a_thin_segment_builds_in_either_order() {
    let half = 15.0_f64.to_radians();
    let o = vec![(-half.sin(), 0.0, 0.0), (half.sin(), 0.0, arc(30.0))];
    let body = at_rest(&prism::<f64>(&o, at_height(0.0), 0.5), tol());
    let mut rim = edges_where(&body, |p| (p.z - 0.5).abs() < 1e-9);
    for share in [0.3, 0.99] {
        let size = share * 0.5 * (1.0 - half.cos());
        for verb in VERBS {
            for _ in 0..2 {
                rim.reverse();
                if verb == Chamfer || tol().eps() <= 1e-9 {
                    let truth = verb.moves(&o, size, 1.0);
                    holds::<f64>("thin segment", &body, &rim, (verb, size), truth);
                }
            }
        }
    }
}

/// **Just below the limit a fillet builds, or says that its seam is not
/// read.** Toward the size where the bands come apart the two curves they
/// cross in close on each other, and in a thin strip under it, two tenths of
/// a millimetre at the least `ε`, the certificate cannot tell them apart
/// (`work/band/a-round-corners-fillet-refuses-where-its-bands-cross-at-a-small-angle.md`).
/// A chamfer's bands cross at an angle and build all the way.
#[test]
fn just_below_the_limit_the_seam_builds_or_says_it_is_unread() {
    let o = outline("half disc");
    let body = at_rest(&prism::<f64>(&o, at_height(0.0), 1.0), tol());
    let rim = edges_where(&body, |p| (p.z - 1.0).abs() < 1e-9);
    let eps = tol().eps();
    let near = 0.499;
    for verb in VERBS {
        holds::<f64>(
            "near the limit",
            &body,
            &rim,
            (verb, near),
            verb.moves(&o, near, 1.0),
        );
    }
    let nearer = 0.5 - 20.0 * eps;
    holds::<f64>(
        "nearer the limit",
        &body,
        &rim,
        (Chamfer, nearer),
        Chamfer.moves(&o, nearer, 1.0),
    );
    let got = Fillet.apply::<f64>(&body, &rim, nearer);
    assert!(
        matches!(
            got,
            Err(BlendError::UnbuiltEnd(UnbuiltEnd::SeamUnread { .. }))
        ),
        "{got:?}"
    );
}

/// **Walls that lean differently refuse, and square ones build**, as the
/// refusal says: a disc cut by a plane that leans 20° off its axis, and by
/// one that holds it. Where it leans the round edge's band and the straight
/// one's end at different depths, for either verb.
#[test]
fn walls_that_lean_differently_refuse() {
    for degrees in [20.0_f64, 0.0] {
        let disc = vec![(0.0, -1.0, 1.0), (0.0, 1.0, 1.0)];
        let disc = at_rest(&prism::<f64>(&disc, at_height(0.0), 1.0), tol());
        let lean = degrees.to_radians().tan();
        // Past the plane through `y = 0` at the top that leans out below it.
        let tool = vec![
            (lean, 1.0, 0.0),
            (-5.0, 1.0, 0.0),
            (-5.0, -2.0, 0.0),
            (-2.0 * lean, -2.0, 0.0),
        ];
        let plane = sketch_from_axes(
            Point3::new(-5.0, 0.0, 1.0),
            Vec3::unit_y(),
            Vec3::unit_z(),
            tol(),
        );
        let tool = at_rest(&prism::<f64>(&tool, plane, 10.0), tol());
        let cut = topo::boolean::subtract(&disc, &tool, tol()).unwrap();
        let body = at_rest(&cut.body().expect("a body").body, tol());
        let rim = edges_where(&body, |p| (p.z - 1.0).abs() < 1e-9);
        assert!(rim.len() >= 2, "FIXTURE: the top rim, {rim:?}");
        for verb in VERBS {
            let got = verb.apply::<f64>(&body, &rim, 0.1);
            if degrees == 0.0 {
                let out = got.unwrap_or_else(|e| panic!("square, {verb:?}: {e}"));
                let half = outline("half disc");
                moves_by::<f64>("square", &body, &out, verb.moves(&half, 0.1, 1.0));
                continue;
            }
            let Err(BlendError::UnbuiltEnd(end @ UnbuiltEnd::WallsLeanApart { margin, .. })) = got
            else {
                panic!("{verb:?}: {got:?}");
            };
            assert_eq!(margin.predicate, BlendDecision::TurnWallsLean.erased());
            assert!(end.recourse().contains("square to the face"), "{end:?}");
        }
    }
}

/// **A void past an inward corner is met before anything is carved**: the
/// bands run on past the vertex there to their seam, and what they take is
/// material no single band's own window holds. A void within it refuses;
/// one under it, at the same place, is carried through.
#[test]
fn a_void_past_an_inward_corner_is_read() {
    const H: f64 = 0.01;
    let o = outline("bump");
    for (deep, clear) in [(0.02, false), (0.2, true)] {
        let plate = at_rest(&prism::<f64>(&o, at_height(0.0), 1.0), tol());
        // Diagonally into the material from the corner at (½, 0).
        let (x, y) = (0.45, -0.05);
        let cube = vec![
            (x - H, y - H, 0.0),
            (x + H, y - H, 0.0),
            (x + H, y + H, 0.0),
            (x - H, y + H, 0.0),
        ];
        let cube = at_rest(
            &prism::<f64>(&cube, at_height(1.0 - deep - H), 2.0 * H),
            tol(),
        );
        let hollow = topo::boolean::subtract(&plate, &cube, tol()).unwrap();
        let body = at_rest(&hollow.body().expect("a body").body, tol());
        let rim = edges_where(&body, |p| (p.z - 1.0).abs() < 1e-9);
        for verb in VERBS {
            let size = 0.15;
            if clear {
                holds::<f64>(
                    "a deep void",
                    &body,
                    &rim,
                    (verb, size),
                    verb.moves(&o, size, 1.0),
                );
                continue;
            }
            let got = verb.apply::<f64>(&body, &rim, size);
            assert!(
                matches!(
                    got,
                    Err(BlendError::FaceClearance { .. }
                        | BlendError::FaceClearanceUncertified { .. }
                        | BlendError::WhollyInside { .. })
                ),
                "{verb:?}: {got:?}"
            );
        }
    }
}

/// **What two bands take past an inward corner is read to its edge, and no
/// further**: a small void just inside it refuses, and one just outside is
/// carried through. Past the corner the bands take what stands nearer both
/// walls, run on, than they have moved in, so the void stands by three of the
/// corners of that: where the trims cross, and where each trim crosses the
/// other wall run on. At a right corner, at one a circle runs into at 20°,
/// where the last two stand far past the first, and at one of 130°.
#[test]
fn a_void_at_the_edge_of_an_inward_corner_is_read() {
    const H: f64 = 0.002;
    // How far off the edge the void's middle stands, past its own corners.
    const OFF: f64 = 0.005;
    let size: f64 = 0.1;
    // The bump's arc comes after the block's third side, so its first corner
    // is the outline's fourth vertex.
    for degrees in [40.0, 180.0, 260.0] {
        let o = notched(vec![(0.7, 0.0, arc(degrees)), (-0.7, 0.0, 0.0)]);
        let plate = at_rest(&prism::<f64>(&o, at_height(0.0), 1.0), tol());
        let walls = [Side::of(&o, 2), Side::of(&o, 3)];
        for verb in VERBS {
            let deep = 0.03;
            let moved = match verb {
                Fillet => size - (size * size - (size - deep) * (size - deep)).sqrt(),
                Chamfer => size - deep,
            };
            let (near, past) = (moved - OFF, moved + OFF);
            for (at, gone) in [
                ([near, near], true),
                ([near, OFF], true),
                ([OFF, near], true),
                ([past, past], false),
                ([past, OFF], false),
                ([OFF, past], false),
            ] {
                let (x, y) = walls[0]
                    .inset(at[0])
                    .meet(walls[1].inset(at[1]), (0.7, 0.0));
                let cube = vec![
                    (x - H, y - H, 0.0),
                    (x + H, y - H, 0.0),
                    (x + H, y + H, 0.0),
                    (x - H, y + H, 0.0),
                ];
                let cube = at_rest(
                    &prism::<f64>(&cube, at_height(1.0 - deep - H), 2.0 * H),
                    tol(),
                );
                let hollow = topo::boolean::subtract(&plate, &cube, tol()).unwrap();
                let body = at_rest(&hollow.body().expect("a body").body, tol());
                let rim = edges_where(&body, |p| (p.z - 1.0).abs() < 1e-9);
                let what = format!("{degrees}°, {verb:?}, {at:?} off the walls");
                if !gone {
                    let truth = verb.moves(&o, size, 1.0);
                    holds::<f64>(&what, &body, &rim, (verb, size), truth);
                    continue;
                }
                let got = verb.apply::<f64>(&body, &rim, size);
                assert!(
                    matches!(
                        got,
                        Err(BlendError::FaceClearance { .. }
                            | BlendError::FaceClearanceUncertified { .. }
                            | BlendError::WhollyInside { .. })
                    ),
                    "{what}: {:?}",
                    got.map(|_| "built")
                );
            }
        }
    }
}

/// **A hole beside an inward corner is clear of the bands**: an L whose one
/// arm ends in an arc, bulging out or biting in, its whole top rim, and a
/// round hole of three tenths of the size on the corner's diagonal, its near
/// side 1.7 sizes from the vertex, where the trims cross at 1.6 at most.
#[test]
fn a_hole_beside_an_inward_corner_builds() {
    let size = 0.2;
    for degrees in [40.0, -40.0] {
        let o = vec![
            (0.0, 0.0, 0.0),
            (3.0, 0.0, 0.0),
            (3.0, 1.5, 0.0),
            (1.5, 1.5, arc(degrees)),
            (1.5, 3.0, 0.0),
            (0.0, 3.0, 0.0),
        ];
        let plate = at_rest(&prism::<f64>(&o, at_height(0.0), 1.0), tol());
        let r = 0.3 * size;
        let at = 1.5 - (1.7 * size + r) * 0.5_f64.sqrt();
        let hole = vec![(at - r, at, 1.0), (at + r, at, 1.0)];
        let hole = at_rest(&prism::<f64>(&hole, at_height(-0.5), 2.0), tol());
        let drilled = topo::boolean::subtract(&plate, &hole, tol()).unwrap();
        let body = at_rest(&drilled.body().expect("a body").body, tol());
        let mut rim = edges_where(&body, |p| (p.z - 1.0).abs() < 1e-9);
        rim.retain(|&e| {
            let (s, t) = body.edge_vertices(e).unwrap();
            [s, t]
                .into_iter()
                .all(|v| (point(&body, v).x - at).hypot(point(&body, v).y - at) > 1.1 * r)
        });
        assert_eq!(rim.len(), 6, "FIXTURE: the L's rim");
        for verb in VERBS {
            let what = format!("an L with an arc of {degrees}°");
            holds::<f64>(&what, &body, &rim, (verb, size), verb.moves(&o, size, 1.0));
        }
    }
}

/// **A corner whose third edge is a curve refuses.** Rounding the rim a
/// bevel left: the bevel's two walls lean alike, so its bands would end at
/// one point, on the parabola between the walls. A split there has no
/// closed-form place
/// (`work/band/a-round-corner-over-walls-that-lean-refuses.md`).
#[test]
fn a_corner_on_a_curved_third_edge_refuses() {
    let o = outline("half disc");
    let body = at_rest(&prism::<f64>(&o, at_height(0.0), 1.0), tol());
    let rim = edges_where(&body, |p| (p.z - 1.0).abs() < 1e-9);
    let bevelled = Chamfer.apply::<f64>(&body, &rim, 0.2).unwrap().body;
    let rim = edges_where(&bevelled, |p| (p.z - 1.0).abs() < 1e-9);
    assert_eq!(rim.len(), 2, "the bevelled top");
    let got = Fillet.apply::<f64>(&bevelled, &rim, 0.05);
    assert!(
        matches!(got, Err(BlendError::UnsupportedGeometry { .. })),
        "{got:?}"
    );
}
