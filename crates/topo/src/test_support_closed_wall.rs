//! **A solid whose spline wall runs across its chart's seam** ([`barrel`],
//! [`barrel_solid`]): the wall is one net closed in `u` and curved both ways,
//! cut into two faces by generators at two `u`s, so which face lies across the
//! seam is where the generators stand. A rim there is one edge whose image
//! runs past the knot domain.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, NurbsCurve2, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::{ChartAxis, EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, Pcurve};
use geom_core::spline::KnotVector;
use geom_core::test_support::fixture;
use geom_core::{Point2, Point3, Real, Tol, Vec3};

use crate::construction::{FaceSurface, MefSite, MevSite, Rechart};
use crate::{Body, HalfEdgeKey, SurfaceKey};

/// The wall's three rows of control: each one's scale and height.
const BARREL: [(f64, f64); 3] = [(1.0, 0.0), (1.3, 0.5), (1.0, 1.0)];

/// [`barrel`]'s rows for a straight wall, a prism's.
const STRAIGHT: [(f64, f64); 3] = [(1.0, 0.0), (1.0, 0.5), (1.0, 1.0)];

/// **A wall closed in `u`, bulging between its rims**: a rounded 16-gon of
/// inradius 1 from `z = 0` to `z = 1`, one quadratic net smooth in `u` over `[0, period]`, a knot every
/// sixteenth, its seam at `(1, 0)`, where its last row stands `gap` metres
/// inside its first.
///
/// # Panics
///
/// For a `period` that is no positive length.
#[must_use]
pub fn barrel(period: f64, gap: f64) -> NurbsSurface<f64> {
    closed_wall(BARREL, period, gap)
}

/// [`barrel`], closed over `[0, 1]`, with straight generators.
#[must_use]
pub fn straight_barrel() -> NurbsSurface<f64> {
    closed_wall(STRAIGHT, 1.0, 0.0)
}

/// The straight wall over these 18 columns, each an `(x, y)`, from `z = 0` to
/// `z = 1` on a [`straight_barrel`]'s knots.
///
/// # Panics
///
/// For columns that make no net.
#[must_use]
pub fn straight_wall(columns: &[(f64, f64); 18]) -> NurbsSurface<f64> {
    wall_over(columns, STRAIGHT, 1.0)
}

fn closed_wall(rows: [(f64, f64); 3], period: f64, gap: f64) -> NurbsSurface<f64> {
    let corner = |k: i32| {
        let half = std::f64::consts::PI / 16.0;
        let (y, x) = Real::sin_cos(f64::from(2 * k + 1) * half);
        (x / Real::cos(half), y / Real::cos(half))
    };
    let mut ring = vec![(1.0, 0.0)];
    ring.extend((0..16).map(corner));
    ring.push((1.0 - gap, 0.0));
    wall_over(&ring, rows, period)
}

/// The net over the columns `ring`, one per row of `rows`, smooth in `u` over
/// `[0, period]` with a knot every sixteenth.
fn wall_over(ring: &[(f64, f64)], rows: [(f64, f64); 3], period: f64) -> NurbsSurface<f64> {
    let mut knots = vec![0.0; 2];
    knots.extend((0..=16).map(|k| line(period, k)));
    knots.extend([period; 2]);
    NurbsSurface::new(
        KnotVector::clamped(knots, 2).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
        ring.iter()
            .flat_map(|&(x, y)| rows.map(|(s, z)| Point3::new(s * x, s * y, z)))
            .collect(),
        vec![1.0; 54],
    )
    .unwrap()
}

/// **A wall of revolution on one rational net**: [`barrel`]'s rows, or a
/// straight wall's (`straight`), turned about the `z` axis from `(1, 0)`.
/// The unit circle is two quartic arcs over `[0, 1]`, tangent-continuous at
/// their joint and at the seam: each is the rational quadratic of a half
/// turn, whose middle weight is nothing, times `1 + 2t(1 − t)`, which leaves
/// every weight positive.
///
/// # Panics
///
/// Never: the net is written out.
#[must_use]
pub fn round_barrel(straight: bool) -> NurbsSurface<f64> {
    let ring = [
        (1.0, 0.0, 1.0),
        (1.0, 0.5, 1.0),
        (0.0, 4.0, 1.0 / 3.0),
        (-1.0, 0.5, 1.0),
        (-1.0, -0.5, 1.0),
        (0.0, -4.0, 1.0 / 3.0),
        (1.0, -0.5, 1.0),
        (1.0, 0.0, 1.0),
    ];
    let rows = if straight { STRAIGHT } else { BARREL };
    let knots = [vec![0.0; 5], vec![0.5; 3], vec![1.0; 5]].concat();
    NurbsSurface::new(
        KnotVector::clamped(knots, 4).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
        ring.iter()
            .flat_map(|&(x, y, _)| rows.map(|(s, z)| Point3::new(s * x, s * y, z)))
            .collect(),
        ring.iter().flat_map(|&(.., w)| [w; 3]).collect(),
    )
    .unwrap()
}

/// **[`barrel`] over `[0, period]` with its middle row's `columns` moved**,
/// each to the `(x, y)` beside it at `z = 1/2`. Column `k` of the 18 reaches
/// the sixteenths of the period from `k − 2` to `k + 1`, and no rim, so a
/// wall that turns back on itself between its rims still meets its caps as a
/// barrel does. A quarter of each rim's row is in the wall at mid-height and
/// half of this one.
///
/// # Panics
///
/// For a column that is no column.
#[must_use]
pub fn barrel_moved(period: f64, columns: &[(usize, (f64, f64))]) -> NurbsSurface<f64> {
    let wall = barrel(period, 0.0);
    let mut control = wall.control().to_vec();
    for &(k, (x, y)) in columns {
        control[3 * k + 1] = Point3::new(x, y, 0.5);
    }
    let (u, v) = (wall.knot_values_u().clone(), wall.knot_values_v().clone());
    NurbsSurface::new(u, v, control, wall.weights().to_vec()).unwrap()
}

/// [`barrel`] over `[0, period]` with its middle row's weights `weight`: its
/// rims are the barrel's.
#[must_use]
pub fn barrel_weighted(period: f64, weight: f64) -> NurbsSurface<f64> {
    let wall = barrel(period, 0.0);
    let weights = (0..54).map(|k| if k % 3 == 1 { weight } else { 1.0 });
    let (u, v) = (wall.knot_values_u().clone(), wall.knot_values_v().clone());
    NurbsSurface::new(u, v, wall.control().to_vec(), weights.collect()).unwrap()
}

/// The area of a [`barrel`]'s section at scale 1: the 16-gon less a third of
/// the triangle each corner's parabola cuts.
#[must_use]
pub fn barrel_section() -> f64 {
    let turn = std::f64::consts::PI / 16.0;
    let (s, c) = Real::sin_cos(turn);
    let half = s / c;
    16.0 * (half - half.powi(2) * Real::sin(2.0 * turn) / 6.0)
}

/// The volume inside a [`barrel`] that closes: its section times the integral
/// of its scale squared up its height, `1 + 0.6 z (1 − z)` at height `z`.
#[must_use]
pub fn barrel_volume() -> f64 {
    barrel_section() * (1.0 + 0.2 + 0.36 / 30.0)
}

/// Knot line `k` of a [`barrel`] of `period`, in its cover.
fn line(period: f64, k: i32) -> f64 {
    let laps = k.div_euclid(16);
    f64::from(laps) * period + f64::from(k - 16 * laps) * period / 16.0
}

/// The period of a [`barrel`].
fn period(wall: &NurbsSurface<f64>) -> f64 {
    wall.knot_values_u().domain().1
}

/// The wall's point at `u` in its cover, `u` past its first line.
fn at(wall: &NurbsSurface<f64>, u: f64, z: f64) -> Point3<f64> {
    let p = period(wall);
    wall.eval(u - (u / p - 1.0).ceil().max(0.0) * p, z)
}

/// The rim from `u = a` to `u = b`, `a < b`, at height `z`, stated as one
/// edge: the wall's own arcs, joined at its knots, and the row it is. On a
/// weighted wall it is the wall's own row ([`iso_rim`]), within one turn.
pub(crate) fn rim(
    wall: &NurbsSurface<f64>,
    key: SurfaceKey,
    axis: ChartAxis,
    (a, b): (f64, f64),
    z: f64,
) -> EdgeCurveSpec<f64> {
    if wall.weights().iter().any(|&w| w != 1.0) {
        return iso_rim(wall, key, axis, (a, b), z);
    }
    let mut cuts = vec![a];
    cuts.extend(
        (1..32)
            .map(|k| line(period(wall), k))
            .filter(|&k| a < k && k < b),
    );
    cuts.push(b);
    // A control point is the blossom at its two knots, which lie in one
    // cell: twice the middle's point less the ends' mean.
    let mut knots = vec![a, a];
    knots.extend(&cuts);
    knots.extend([b, b]);
    let control: Vec<_> = knots[1..knots.len() - 1]
        .windows(2)
        .map(|k| {
            let (p, m, q) = (
                at(wall, k[0], z),
                at(wall, 0.5 * (k[0] + k[1]), z),
                at(wall, k[1], z),
            );
            p + (m - p) * 2.0 - (q - p) * 0.5
        })
        .collect();
    let weights = vec![1.0; control.len()];
    let image = NurbsCurve2::new(
        KnotVector::clamped(vec![a, a, b, b], 1).unwrap(),
        vec![a, b]
            .into_iter()
            .map(|u| match axis {
                ChartAxis::U => Point2::new(u, z),
                ChartAxis::V => Point2::new(z, u),
            })
            .collect(),
        vec![1.0; 2],
    )
    .unwrap();
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(key, Pcurve::General(Arc::new(image))),
        carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(KnotVector::clamped(knots, 2).unwrap(), control, weights).unwrap(),
        ))),
        param_start: a,
        param_end: b,
    }
}

/// `spec` at the scalar `T`, each number the point it is.
fn stated<T: Real>(spec: EdgeCurveSpec<f64>) -> EdgeCurveSpec<T> {
    let EdgeDescriptionSpec::Chart { surface, image, .. } = &spec.description else {
        panic!("a wall's edge is a curve of its chart");
    };
    let point = geom_core::lift::Stated(fixture);
    let image = image.as_ref().unwrap().fixture_at(point);
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(*surface, image),
        carrier: geom_brep::StatedCurve::new(spec.carrier.fixture_at(point)),
        param_start: fixture(spec.param_start),
        param_end: fixture(spec.param_end),
    }
}

/// The image of the wall's line at `u` over the heights `span`.
fn upright(axis: ChartAxis, u: f64, span: (f64, f64)) -> Pcurve<f64> {
    match axis {
        ChartAxis::U => Pcurve::iso_column(u, span, span),
        ChartAxis::V => Pcurve::iso_row(u, span, span),
    }
}

/// `wall`'s net with its closed channel `axis`, and the side of it that
/// faces out.
fn charted(wall: &NurbsSurface<f64>, axis: ChartAxis) -> (NurbsSurface<f64>, FaceSense) {
    match axis {
        ChartAxis::U => (wall.clone(), FaceSense::ALONG),
        ChartAxis::V => (wall.transposed(), FaceSense::AGAINST),
    }
}

/// The generator at `u`, stated as the wall's own iso line there.
pub(crate) fn generator(
    wall: &NurbsSurface<f64>,
    key: SurfaceKey,
    axis: ChartAxis,
    u: f64,
) -> EdgeCurveSpec<f64> {
    let foot = at(wall, u, 0.0);
    // Its weights are every column's. The net's first column stands at its
    // row's scale times its foot, and the generator runs over the wall's own
    // knots along `v`.
    let rows = wall.knot_values_v();
    let count = wall.control_counts().1;
    let first = wall.control()[0].x;
    let control = wall.control()[..count].iter().map(|p| {
        let scale = p.x / first;
        Point3::new(scale * foot.x, scale * foot.y, p.z)
    });
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(key, upright(axis, u, (0.0, 1.0))),
        carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(
                rows.clone(),
                control.collect(),
                wall.weights()[..count].to_vec(),
            )
            .unwrap(),
        ))),
        param_start: 0.0,
        param_end: 1.0,
    }
}

/// **The solid inside a [`barrel`]**, between `z = 0` and `z = 1`, its wall
/// cut by the generators at `a` and `b`, `0 ≤ a < b < period`: one wall face
/// over `[a, b]` and one over `[b, a + period]`, across the seam.
///
/// At ε 1e-12 a rim over most of a bulging wall's turn, 0.8 of it and more,
/// does not certify
/// (`work/pcert/a-correct-stated-image-far-from-the-origin-reads-in-band-at-a-fine-band.md`),
/// so a row that runs there cuts nearer the middle.
///
/// # Panics
///
/// Where a construction operator refuses.
#[must_use]
pub fn barrel_solid(wall: &NurbsSurface<f64>, cuts: (f64, f64), tol: Tol) -> Body<f64> {
    barrel_solid_closed_in(wall, ChartAxis::U, cuts, tol)
}

/// [`barrel_solid`] on the wall's net with its closed channel `axis`.
///
/// # Panics
///
/// Where a construction operator refuses.
#[must_use]
pub fn barrel_solid_closed_in(
    wall: &NurbsSurface<f64>,
    axis: ChartAxis,
    cuts: (f64, f64),
    tol: Tol,
) -> Body<f64> {
    barrel_solid_at(wall, axis, cuts, tol)
}

/// [`barrel_solid_closed_in`] at the scalar `T`, each number the point it is.
///
/// # Panics
///
/// Where a construction operator refuses.
#[must_use]
pub fn barrel_solid_at<T: geom_core::Decide<Value = T> + crate::props::AtRestPolicy>(
    wall: &NurbsSurface<f64>,
    axis: ChartAxis,
    cuts: (f64, f64),
    tol: Tol,
) -> Body<T> {
    let (body, ends, _) = walled(wall, axis, cuts, tol);
    capped(body, ends, Vec::new(), tol)
}

/// **[`barrel_solid`] with a window in the face across the seam**: the
/// rectangle of the wall's chart over `[c, d]` by `[z0, z1]`, `[c, d]` in
/// the cover, a ring of that face and the outline of a face of its own on
/// the same wall, on the wall's net with its closed channel `axis`. The
/// solid is the one without it.
///
/// # Panics
///
/// Where a construction operator refuses.
#[must_use]
pub fn barrel_solid_windowed(
    wall: &NurbsSurface<f64>,
    axis: ChartAxis,
    cuts: (f64, f64),
    (window, height): ((f64, f64), (f64, f64)),
    tol: Tol,
) -> Body<f64> {
    let (mut body, ends, across) = walled(wall, axis, cuts, tol);
    plant_window(&mut body, across, (wall, axis), (window, height), tol);
    capped(body, ends, Vec::new(), tol)
}

/// **[`straight_barrel`] passing through itself**: the side about `u = 0.2`
/// is pushed at mid-height through the side across the axis, about `u = 0.7`,
/// out through it and back along one closed curve. The two columns moved
/// reach no rim, and no `u` past 5/16.
#[must_use]
pub fn speared_barrel() -> NurbsSurface<f64> {
    let wall = straight_barrel();
    let mut control = wall.control().to_vec();
    for (k, x, y) in [(3, -1.0, -4.0), (4, -1.5, -4.0)] {
        control[3 * k + 1] = Point3::new(x, y, 0.5);
    }
    let (u, v) = (wall.knot_values_u().clone(), wall.knot_values_v().clone());
    NurbsSurface::new(u, v, control, wall.weights().to_vec()).unwrap()
}

/// Two places `u` of the [`speared_barrel`]'s wall that are one point at
/// mid-height, the first on the side pushed through and the second on the
/// side it passes through: Newton's steps on the two sections' difference.
#[must_use]
pub fn where_the_spear_meets() -> (f64, f64) {
    let wall = speared_barrel();
    let (mut p, mut q) = (0.14, 0.76);
    for _ in 0..50 {
        let gap = wall.eval(p, 0.5) - wall.eval(q, 0.5);
        let along = |u: f64| (wall.eval(u + 1e-7, 0.5) - wall.eval(u - 1e-7, 0.5)) * 5e6;
        let (a, b) = (along(p), along(q));
        let turn = b.x * a.y - a.x * b.y;
        p += (gap.x * b.y - gap.y * b.x) / turn;
        q += (gap.x * a.y - gap.y * a.x) / turn;
    }
    (p, q)
}

/// **The solid between a [`straight_barrel`]'s wall over `[a, b]` and the
/// plane through its two generators there**, from `z = 0` to `z = 1`,
/// `0 ≤ a < b < period`: one wall face, and three flat ones. The rest of the
/// wall is no part of it.
///
/// `wall` may be a net of its own between the two rims, as long as its rims
/// and its generators at `a` and `b` are the straight barrel's, or a
/// [`straight_wall`], whose `b` may be its last line.
///
/// # Panics
///
/// Where a construction operator refuses.
#[must_use]
pub fn barrel_segment(wall: &NurbsSurface<f64>, (a, b): (f64, f64), tol: Tol) -> Body<f64> {
    use crate::test_support_fixtures::line;
    let mut body = Body::<f64>::new();
    let [foot_a, foot_b] = [a, b].map(|u| at(wall, u, 0.0));
    let [head_a, head_b] = [a, b].map(|u| at(wall, u, 1.0));
    let seed = body.mvfs(foot_a, FaceSense::ALONG).unwrap();
    let key = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: Surface::Nurbs(Arc::new(wall.clone())),
                sense: FaceSense::ALONG,
            },
        )
        .unwrap();
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let chords = |he1, he2| MefSite::Chords { he1, he2 };
    let lone = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let first = body
        .mev(lone, foot_b, rim(wall, key, ChartAxis::U, (a, b), 0.0), tol)
        .unwrap();
    let floor = body
        .mef(
            chords(first.he_minus, first.he_plus),
            line(foot_b, foot_a),
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
    // The seed face keeps the side the generators rise on.
    let up_a = body
        .mev(
            fan(first.he_plus),
            head_a,
            generator(wall, key, ChartAxis::U, a),
            tol,
        )
        .unwrap();
    let up_b = body
        .mev(
            fan(floor.he_plus),
            head_b,
            generator(wall, key, ChartAxis::U, b),
            tol,
        )
        .unwrap();
    let curved = body
        .mef(
            chords(up_a.he_minus, up_b.he_minus),
            rim(wall, key, ChartAxis::U, (a, b), 1.0),
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
    let back = body
        .mef(
            chords(up_b.he_minus, curved.he_plus),
            line(head_b, head_a),
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
    let run = foot_a - foot_b;
    let run = run * run.norm().recip();
    let flat = |z: f64, n: Vec3<f64>| Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, z), n, Vec3::unit_x()),
    };
    let chord = Surface::Plane {
        frame: geom::Frame::new(foot_b, run.cross(Vec3::unit_z()), run),
    };
    body.set_face_surfaces_describing(
        vec![
            Rechart::new(flat(0.0, -Vec3::unit_z()), floor.face, FaceSense::ALONG),
            Rechart::new(flat(1.0, Vec3::unit_z()), seed.face, FaceSense::ALONG),
            Rechart::new(chord, back.face, FaceSense::ALONG),
        ],
        &[],
        tol,
    )
    .unwrap();
    for (edge, (p, q), pair) in [
        (floor.edge, (foot_b, foot_a), [back.face, floor.face]),
        (back.edge, (head_b, head_a), [back.face, seed.face]),
    ] {
        let [s1, s2] = pair.map(|f| body.get_face(f).unwrap().surface);
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: geom_brep::SurfacePair::new(s1, s2),
                selector: geom_brep::CurveSelector::Witness(p.lerp(q, 0.5)),
            },
            ..line(p, q)
        };
        body.set_edge_curve(edge, spec, tol).unwrap();
    }
    crate::mint_pcurves(&mut body, tol).unwrap();
    body
}

/// **[`barrel_solid_closed_in`] on a [`straight_barrel`], cut by two lines of
/// its chart that need not stand upright**: each a path of `(u, z)` from
/// `z = 0` to `z = 1`, the second past the first at every height and less than
/// a lap past it. One wall face lies between them, and one from the second on to
/// the first, a lap on.
///
/// # Panics
///
/// Where a construction operator refuses.
#[must_use]
pub fn barrel_solid_cut_along(axis: ChartAxis, paths: [&[(f64, f64)]; 2], tol: Tol) -> Body<f64> {
    let (body, ends, _) = walled_along(&straight_barrel(), axis, paths, tol);
    capped(body, ends, Vec::new(), tol)
}

/// The line of a [`straight_barrel`]'s chart from `(a, z0)` to `(b, z1)`: on
/// each of the wall's arcs, a parabola in `u` that rises evenly. An upright one
/// is a [`generator`] of any wall.
fn slanted(
    wall: &NurbsSurface<f64>,
    key: SurfaceKey,
    axis: ChartAxis,
    ((a, z0), (b, z1)): ((f64, f64), (f64, f64)),
) -> EdgeCurveSpec<f64> {
    if (a, z0, z1) == (b, 0.0, 1.0) {
        return generator(wall, key, axis, a);
    }
    let long = if a == b { z1 - z0 } else { (b - a).abs() };
    let on = |t: f64| at(wall, a + (b - a) * (t / long), z0 + (z1 - z0) * (t / long));
    let mut cuts: Vec<f64> = (0..32)
        .map(|k| (line(period(wall), k) - a) * (b - a).signum())
        .filter(|&t| 0.0 < t && t < long)
        .collect();
    cuts.sort_by(f64::total_cmp);
    let knots = [vec![0.0; 3], cuts, vec![long; 3]].concat();
    // A control point is the blossom at its two knots, as in [`rim`].
    let control: Vec<_> = knots[1..knots.len() - 1]
        .windows(2)
        .map(|k| {
            let (p, m, q) = (on(k[0]), on(0.5 * (k[0] + k[1])), on(k[1]));
            p + (m - p) * 2.0 - (q - p) * 0.5
        })
        .collect();
    let ends = [(a, z0), (b, z1)].map(|(u, z)| match axis {
        ChartAxis::U => Point2::new(u, z),
        ChartAxis::V => Point2::new(z, u),
    });
    let image = NurbsCurve2::new(
        KnotVector::clamped(vec![0.0, 0.0, long, long], 1).unwrap(),
        ends.to_vec(),
        vec![1.0; 2],
    )
    .unwrap();
    let weights = vec![1.0; control.len()];
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(key, Pcurve::General(Arc::new(image))),
        carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(KnotVector::clamped(knots, 2).unwrap(), control, weights).unwrap(),
        ))),
        param_start: 0.0,
        param_end: long,
    }
}

/// [`barrel_solid`] before its ends are planes and its rows minted, beside
/// its floor and top and the wall face across the seam.
fn walled<T: geom_core::Decide<Value = T> + crate::props::AtRestPolicy>(
    wall: &NurbsSurface<f64>,
    axis: ChartAxis,
    (a, b): (f64, f64),
    tol: Tol,
) -> (Body<T>, [crate::FaceKey; 2], crate::FaceKey) {
    let upright = |u: f64| [(u, 0.0), (u, 1.0)];
    walled_along(wall, axis, [&upright(a), &upright(b)], tol)
}

/// [`walled`], its two cuts paths of the chart ([`barrel_solid_cut_along`]).
fn walled_along<T: geom_core::Decide<Value = T> + crate::props::AtRestPolicy>(
    wall: &NurbsSurface<f64>,
    axis: ChartAxis,
    [first_cut, second_cut]: [&[(f64, f64)]; 2],
    tol: Tol,
) -> (Body<T>, [crate::FaceKey; 2], crate::FaceKey) {
    let ends = |path: &[(f64, f64)]| (path[0].0, path[path.len() - 1].0);
    let ((a, a1), (b, b1)) = (ends(first_cut), ends(second_cut));
    let (net, sense) = charted(wall, axis);
    let mut body = Body::<T>::new();
    let seed = body.mvfs(at(wall, a, 0.0).map(fixture), sense).unwrap();
    let key = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: Surface::Nurbs(Arc::new(net.fixture_at(fixture))),
                sense,
            },
        )
        .unwrap();
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let first = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            at(wall, b, 0.0).map(fixture),
            stated(rim(wall, key, axis, (a, b), 0.0)),
            tol,
        )
        .unwrap();
    let floor = body
        .mef(
            MefSite::Chords {
                he1: first.he_minus,
                he2: first.he_plus,
            },
            stated(rim(wall, key, axis, (b, a + period(wall)), 0.0)),
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
    // The seed face keeps the side the generators rise on.
    let rise = |body: &mut Body<T>, from, path: &[(f64, f64)]| {
        path.windows(2).fold(from, |he, leg| {
            let (p, q) = (leg[0], leg[1]);
            body.mev(
                fan(he),
                at(wall, q.0, q.1).map(fixture),
                stated(slanted(wall, key, axis, (p, q))),
                tol,
            )
            .unwrap()
            .he_minus
        })
    };
    let up_a = rise(&mut body, first.he_plus, first_cut);
    let up_b = rise(&mut body, floor.he_plus, second_cut);
    let wall_ab = body
        .mef(
            MefSite::Chords {
                he1: up_a,
                he2: up_b,
            },
            stated(rim(wall, key, axis, (a1, b1), 1.0)),
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
    let across = body
        .mef(
            MefSite::Chords {
                he1: up_b,
                he2: wall_ab.he_plus,
            },
            stated(rim(wall, key, axis, (b1, a1 + period(wall)), 1.0)),
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
    (body, [floor.face, seed.face], across.face)
}

/// **[`barrel_solid`] with one wall face, wrapped once round**: cut at the one
/// generator `cut`, `0 ≤ cut < period / 2`, an edge the face uses twice; or,
/// `seamless`, at none, so that each rim of the face winds the wall and one of
/// them is its outer loop. On the wall's net with its closed channel `axis`.
/// Each rim is two edges, from the cut to half a turn on and back.
///
/// # Panics
///
/// Where a construction operator refuses.
#[must_use]
pub fn barrel_solid_wrapped_once(
    wall: &NurbsSurface<f64>,
    axis: ChartAxis,
    cut: f64,
    seamless: bool,
    tol: Tol,
) -> Body<f64> {
    let (net, sense) = charted(wall, axis);
    let (a, b) = (cut, cut + 0.5 * period(wall));
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(at(wall, a, 0.0), sense).unwrap();
    let surface = Surface::Nurbs(Arc::new(net));
    let key = body
        .set_face_surface(seed.face, FaceSurface::New { surface, sense })
        .unwrap();
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    // A rim from the vertex at `a`: out to `b`, and back round the seam.
    let round = |body: &mut Body<f64>, from: MevSite, z: f64| {
        let there = rim(wall, key, axis, (a, b), z);
        let out = body.mev(from, at(wall, b, z), there, tol).unwrap();
        let sides = MefSite::Chords {
            he1: out.he_minus,
            he2: out.he_plus,
        };
        let back = rim(wall, key, axis, (b, a + period(wall)), z);
        let shut = body.mef(sides, back, FaceSurface::Inherit, tol).unwrap();
        (out, shut.face)
    };
    let lone = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let (foot, _) = round(&mut body, lone, 0.0);
    let mut upright = generator(wall, key, axis, a);
    if let (false, EdgeDescriptionSpec::Chart { wrap, .. }) = (seamless, &mut upright.description) {
        *wrap = true;
    }
    let up = body
        .mev(fan(foot.he_plus), at(wall, a, 1.0), upright, tol)
        .unwrap();
    round(&mut body, fan(up.he_minus), 1.0);
    // The ends are the faces of a rim alone, two edges each.
    let edges = |body: &Body<f64>, f| {
        let outer = body.get_face(f).unwrap().outer;
        let crate::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
            panic!("each face is bounded");
        };
        let next = |&he: &HalfEdgeKey| Some(body.get_half_edge(he).unwrap().next);
        let walk = std::iter::successors(Some(first), next);
        1 + walk.skip(1).take_while(|&he| he != first).count()
    };
    let low = |f: &crate::FaceKey, body: &Body<f64>| {
        body.half_edges()
            .filter(|&(k, _)| body.face_of_linked(k) == *f)
            .any(|(_, h)| body.point_of(h.start, &body.vertices[h.start]).z < 0.5)
    };
    let mut ends: Vec<_> = (body.faces().map(|(k, _)| k))
        .filter(|&f| edges(&body, f) == 2)
        .collect();
    ends.sort_by_key(|f| !low(f, &body));
    if seamless {
        body.kemr(up.he_plus, up.he_minus).unwrap();
    }
    capped(body, ends.try_into().unwrap(), Vec::new(), tol)
}

/// `body` with a loop of `face`, its outer loop at `ring` 0 and its rings from
/// 1 on, read from its half-edge `n` on from the one it is read from: the same
/// solid, named another way.
#[must_use]
pub fn read_from_another_edge(
    mut body: Body<f64>,
    face: crate::FaceKey,
    ring: usize,
    n: usize,
) -> Body<f64> {
    let at = body.proven_face(face).loops().nth(ring).unwrap().0;
    let crate::LoopBoundary::Cycle { first } = body.get_loop(at).unwrap().boundary else {
        panic!("the loop has edges");
    };
    let first = (0..n).fold(first, |he, _| body.get_half_edge(he).unwrap().next);
    body.loops[at].boundary = crate::LoopBoundary::Cycle { first };
    body
}

/// The window over `[a, b]` by `[z0, z1]` planted in the wall face `host`
/// of `body`, whose rows are not minted yet.
pub(crate) fn plant_window(
    body: &mut Body<f64>,
    host: crate::FaceKey,
    (wall, axis): (&NurbsSurface<f64>, ChartAxis),
    ((a, b), (z0, z1)): ((f64, f64), (f64, f64)),
    tol: Tol,
) -> [HalfEdgeKey; 4] {
    let key = body.get_face(host).unwrap().surface;
    let outer = body.get_face(host).unwrap().outer;
    let crate::LoopBoundary::Cycle { first: at_rim } = body.get_loop(outer).unwrap().boundary
    else {
        panic!("the wall's outline is a cycle");
    };
    let rise = |u: f64| EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(
            key,
            upright(axis, u % period(wall), (z0, z1)),
        ),
        param_start: z0,
        param_end: z1,
        ..generator(wall, key, axis, u)
    };
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let strut = body.mev_line(fan(at_rim), at(wall, a, z0), tol).unwrap();
    let ring = body.kemr(strut.he_plus, strut.he_minus).unwrap().ring;
    let foot = body
        .mev(
            MevSite::Lone { r#loop: ring },
            at(wall, b, z0),
            rim(wall, key, axis, (a, b), z0),
            tol,
        )
        .unwrap();
    let up_a = body
        .mev(fan(foot.he_plus), at(wall, a, z1), rise(a), tol)
        .unwrap();
    let up_b = body
        .mev(fan(foot.he_minus), at(wall, b, z1), rise(b), tol)
        .unwrap();
    let head = body
        .mef(
            MefSite::Chords {
                he1: up_a.he_minus,
                he2: up_b.he_minus,
            },
            rim(wall, key, axis, (a, b), z1),
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
    [foot.he_plus, up_b.he_plus, head.he_minus, up_a.he_minus]
}

/// `body` with its `floor` and `top` described as the planes at `z = 0` and
/// `z = 1`, and its rows minted.
fn capped<T: geom_core::Decide<Value = T> + crate::props::AtRestPolicy>(
    body: Body<T>,
    ends: [crate::FaceKey; 2],
    others: Vec<Rechart<T>>,
    tol: Tol,
) -> Body<T> {
    try_capped(body, ends, others, tol).unwrap()
}

/// [`capped`], its rows' mint answered and not unwrapped.
fn try_capped<T: geom_core::Decide<Value = T> + crate::props::AtRestPolicy>(
    mut body: Body<T>,
    [floor, top]: [crate::FaceKey; 2],
    others: Vec<Rechart<T>>,
    tol: Tol,
) -> Result<Body<T>, crate::PcurveMintError> {
    let plane = |z: f64, n: Vec3<T>| Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(T::zero(), T::zero(), fixture(z)),
            n,
            Vec3::unit_x(),
        ),
    };
    let ends = [
        Rechart::new(plane(0.0, -Vec3::unit_z()), floor, FaceSense::ALONG),
        Rechart::new(plane(1.0, Vec3::unit_z()), top, FaceSense::ALONG),
    ];
    body.set_face_surfaces_describing(ends.into_iter().chain(others).collect(), &[], tol)
        .unwrap();
    crate::mint_pcurves(&mut body, tol)?;
    Ok(body)
}

/// The rim over `[a, b]` in the knot domain, at `v = 0` or `1`: the wall's
/// own boundary row and the iso image it is.
fn iso_rim(
    wall: &NurbsSurface<f64>,
    key: SurfaceKey,
    axis: ChartAxis,
    (a, b): (f64, f64),
    z: f64,
) -> EdgeCurveSpec<f64> {
    let row = if z == 0.0 { 0 } else { 2 };
    let control: Vec<_> = wall
        .control()
        .iter()
        .skip(row)
        .step_by(3)
        .copied()
        .collect();
    let weights = wall.weights().iter().skip(row).step_by(3).copied();
    let weights = weights.collect();
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(
            key,
            match axis {
                ChartAxis::U => Pcurve::iso_row(z, (a, b), (a, b)),
                ChartAxis::V => Pcurve::iso_column(z, (a, b), (a, b)),
            },
        ),
        carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(wall.knot_values_u().clone(), control, weights).unwrap(),
        ))),
        param_start: a,
        param_end: b,
    }
}

/// **[`barrel_solid_closed_in`] with a pocket in the face over
/// `[b, a + period]`**: the wall over `[c, d]` between the heights 0.4 and
/// 0.6 is cut away, `b < c < d < a + period`, down to a flat floor 0.9 from
/// the axis. Its sides are flat too, at those heights and in the planes
/// through the axis, and its mouth's rim is a ring of the wall face.
///
/// The wall is a barrel's own over `[c, d]`: no column moved there.
///
/// # Panics
///
/// Where a construction operator refuses.
#[must_use]
pub fn barrel_solid_with_a_pocket(
    wall: &NurbsSurface<f64>,
    axis: ChartAxis,
    cuts: (f64, f64),
    (c, d): (f64, f64),
    tol: Tol,
) -> Body<f64> {
    const LOW: f64 = 0.4;
    const HIGH: f64 = 0.6;
    const DEEP: f64 = 0.9;
    let (mut body, ends, across) = walled(wall, axis, cuts, tol);
    let round = plant_window(&mut body, across, (wall, axis), ((c, d), (LOW, HIGH)), tol);
    let mouth = [(c, LOW), (d, LOW), (d, HIGH), (c, HIGH)].map(|(u, z)| at(wall, u, z));
    let outward = {
        let p = at(wall, 0.5 * (c + d), 0.0);
        let r = Vec3::new(p.x, p.y, 0.0).norm();
        Vec3::new(p.x / r, p.y / r, 0.0)
    };
    let floor = mouth.map(|p| {
        let k = DEEP / (p.x * outward.x + p.y * outward.y);
        Point3::new(k * p.x, k * p.y, p.z)
    });
    let spikes: Vec<_> = (0..4)
        .map(|i| {
            body.mev_line(
                MevSite::Fan {
                    he1: round[i],
                    he2: round[i],
                },
                floor[i],
                tol,
            )
            .unwrap()
        })
        .collect();
    let radial = |p: Point3<f64>, way: f64| {
        let r = Vec3::new(p.x, p.y, 0.0).norm();
        Vec3::new(-way * p.y / r, way * p.x / r, 0.0)
    };
    let normals = [
        Vec3::unit_z(),
        radial(mouth[1], -1.0),
        -Vec3::unit_z(),
        radial(mouth[0], 1.0),
    ];
    let mut lines: Vec<_> = spikes.iter().map(|s| s.edge).collect();
    let (mut first, mut flats) = (None, Vec::new());
    for i in 0..4 {
        let next = (i + 1) % 4;
        let to = if next == 0 {
            first.unwrap()
        } else {
            spikes[next].he_minus
        };
        let run = mouth[next] - mouth[i];
        let along = run - normals[i] * run.dot(normals[i]);
        let side = Surface::Plane {
            frame: geom::Frame::new(mouth[i], normals[i], along * along.norm().recip()),
        };
        let cut = body
            .mef(
                MefSite::Chords {
                    he1: spikes[i].he_minus,
                    he2: to,
                },
                crate::test_support_fixtures::line(floor[i], floor[next]),
                FaceSurface::Inherit,
                tol,
            )
            .unwrap();
        flats.push(Rechart::new(side, cut.face, FaceSense::ALONG));
        lines.push(cut.edge);
        first.get_or_insert(cut.he_plus);
    }
    let bottom = Surface::Plane {
        frame: geom::Frame::new(floor[0], outward, Vec3::unit_z()),
    };
    let bed = body.face_of_linked(first.unwrap());
    flats.push(Rechart::new(bottom, bed, FaceSense::ALONG));
    let mut body = capped(body, ends, flats, tol);
    crate::test_support_fixtures::describe_these_as_intersections(&mut body, lines, tol);
    crate::mint_pcurves(&mut body, tol).unwrap();
    body
}

/// `wall` under the weights `at` gives for a control point's place `(i, j)`.
///
/// # Panics
///
/// Where a weight is not positive.
#[must_use]
pub fn weighted(wall: &NurbsSurface<f64>, at: impl Fn(usize, usize) -> f64) -> NurbsSurface<f64> {
    let (nu, nv) = wall.control_counts();
    let weights = (0..nu).flat_map(|i| (0..nv).map(move |j| (i, j)));
    NurbsSurface::new(
        wall.knot_values_u().clone(),
        wall.knot_values_v().clone(),
        wall.control().to_vec(),
        weights.map(|(i, j)| at(i, j)).collect(),
    )
    .unwrap()
}

/// **The solid inside a [`barrel`] whose wall is one face**, on the wall's net
/// with its closed channel `axis`: the seam is one edge, which the face uses
/// twice, stated on the wall's first side or its `last`. The rows' mint's
/// answer.
///
/// # Errors
///
/// [`crate::PcurveMintError`], of the mint.
///
/// # Panics
///
/// Where a construction operator refuses.
pub fn barrel_solid_one_face(
    wall: &NurbsSurface<f64>,
    axis: ChartAxis,
    last: bool,
    tol: Tol,
) -> Result<Body<f64>, crate::PcurveMintError> {
    let (net, sense) = charted(wall, axis);
    let stated = |curve| geom_brep::StatedCurve::new(Curve3::Nurbs(Arc::new(curve)));
    let row = |z: f64, us: (f64, f64), ts: (f64, f64)| match axis {
        ChartAxis::U => Pcurve::iso_row(z, us, ts),
        ChartAxis::V => Pcurve::iso_column(z, us, ts),
    };
    let end = period(wall);
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(wall.eval(0.0, 0.0), sense).unwrap();
    let key = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: Surface::Nurbs(Arc::new(net)),
                sense,
            },
        )
        .unwrap();
    let mut description = EdgeDescriptionSpec::chart_image(
        key,
        upright(axis, if last { end } else { 0.0 }, (0.0, 1.0)),
    );
    if let EdgeDescriptionSpec::Chart { ref mut wrap, .. } = description {
        *wrap = true;
    }
    let seam = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            wall.eval(0.0, 1.0),
            EdgeCurveSpec {
                description,
                carrier: stated(geom_brep::boundary_iso_u(wall, last).unwrap()),
                param_start: 0.0,
                param_end: 1.0,
            },
            tol,
        )
        .unwrap();
    // The wall's loop runs up the last side and down the first.
    let ring = |he| MefSite::Chords { he1: he, he2: he };
    let floor = body
        .mef(
            ring(seam.he_plus),
            EdgeCurveSpec {
                description: EdgeDescriptionSpec::chart_image(
                    key,
                    row(0.0, (0.0, end), (0.0, end)),
                ),
                carrier: stated(geom_brep::boundary_iso_v(wall, false).unwrap()),
                param_start: 0.0,
                param_end: end,
            },
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
    let top = body
        .mef(
            ring(seam.he_minus),
            EdgeCurveSpec {
                description: EdgeDescriptionSpec::chart_image(
                    key,
                    row(1.0, (end, 0.0), (-end, 0.0)),
                ),
                carrier: stated(geom_brep::boundary_iso_v(wall, true).unwrap().reversed()),
                param_start: -end,
                param_end: 0.0,
            },
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
    try_capped(body, [floor.face, top.face], Vec::new(), tol)
}

/// **[`barrel_solid`], `0 < a`, its rims split at vertices on the seam**, so
/// that every image of the face across it is an iso line in the knot domain,
/// on the wall's net with its closed channel `axis`.
///
/// # Panics
///
/// Where a construction operator refuses.
#[must_use]
pub fn barrel_solid_split_on_the_seam(
    wall: &NurbsSurface<f64>,
    axis: ChartAxis,
    (a, b): (f64, f64),
    tol: Tol,
) -> Body<f64> {
    let (net, sense) = charted(wall, axis);
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(at(wall, a, 0.0), sense).unwrap();
    let key = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: Surface::Nurbs(Arc::new(net)),
                sense,
            },
        )
        .unwrap();
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let chords = |he1, he2| MefSite::Chords { he1, he2 };
    let lone = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let ab = body
        .mev(
            lone,
            at(wall, b, 0.0),
            iso_rim(wall, key, axis, (a, b), 0.0),
            tol,
        )
        .unwrap();
    let bs = body
        .mev(
            fan(ab.he_minus),
            at(wall, 0.0, 0.0),
            iso_rim(wall, key, axis, (b, period(wall)), 0.0),
            tol,
        )
        .unwrap();
    let floor = body
        .mef(
            chords(bs.he_minus, ab.he_plus),
            iso_rim(wall, key, axis, (0.0, a), 0.0),
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
    let up_a = body
        .mev(
            fan(ab.he_plus),
            at(wall, a, 1.0),
            generator(wall, key, axis, a),
            tol,
        )
        .unwrap();
    let up_b = body
        .mev(
            fan(bs.he_plus),
            at(wall, b, 1.0),
            generator(wall, key, axis, b),
            tol,
        )
        .unwrap();
    let top = body
        .mef(
            chords(up_a.he_minus, up_b.he_minus),
            iso_rim(wall, key, axis, (a, b), 1.0),
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
    let top_s = body
        .mev(
            fan(up_b.he_minus),
            at(wall, 0.0, 1.0),
            iso_rim(wall, key, axis, (b, period(wall)), 1.0),
            tol,
        )
        .unwrap();
    body.mef(
        chords(top_s.he_minus, top.he_plus),
        iso_rim(wall, key, axis, (0.0, a), 1.0),
        FaceSurface::Inherit,
        tol,
    )
    .unwrap();
    capped(body, [floor.face, seed.face], Vec::new(), tol)
}

/// [`barrel_solid`] with the end of each rim across the seam
/// stated `rim_off` past its generator's `u`, and the generator at `a`
/// stated `gen_off` short of it. The mint's answer.
#[cfg(test)]
pub(crate) fn barrel_solid_stated_off(
    wall: &NurbsSurface<f64>,
    (a, b): (f64, f64),
    (rim_off, gen_off): (f64, f64),
    tol: Tol,
) -> Result<Body<f64>, crate::pcurves::PcurveMintError> {
    let axis = ChartAxis::U;
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(at(wall, a, 0.0), FaceSense::ALONG).unwrap();
    let key = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: Surface::Nurbs(Arc::new(wall.clone())),
                sense: FaceSense::ALONG,
            },
        )
        .unwrap();
    let past = |z: f64| {
        let (c, d) = (b, a + period(wall));
        let image = NurbsCurve2::new(
            KnotVector::clamped(vec![c, c, d, d], 1).unwrap(),
            vec![Point2::new(c, z), Point2::new(d + rim_off, z)],
            vec![1.0; 2],
        )
        .unwrap();
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::chart_image(key, Pcurve::General(Arc::new(image))),
            ..rim(wall, key, axis, (c, d), z)
        }
    };
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let first = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            at(wall, b, 0.0),
            rim(wall, key, axis, (a, b), 0.0),
            tol,
        )
        .unwrap();
    let floor = body
        .mef(
            MefSite::Chords {
                he1: first.he_minus,
                he2: first.he_plus,
            },
            past(0.0),
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
    let up_a = body
        .mev(
            fan(first.he_plus),
            at(wall, a, 1.0),
            EdgeCurveSpec {
                description: EdgeDescriptionSpec::chart_image(
                    key,
                    upright(axis, a - gen_off, (0.0, 1.0)),
                ),
                ..generator(wall, key, axis, a)
            },
            tol,
        )
        .unwrap();
    let up_b = body
        .mev(
            fan(floor.he_plus),
            at(wall, b, 1.0),
            generator(wall, key, axis, b),
            tol,
        )
        .unwrap();
    let wall_ab = body
        .mef(
            MefSite::Chords {
                he1: up_a.he_minus,
                he2: up_b.he_minus,
            },
            rim(wall, key, axis, (a, b), 1.0),
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
    body.mef(
        MefSite::Chords {
            he1: up_b.he_minus,
            he2: wall_ab.he_plus,
        },
        past(1.0),
        FaceSurface::Inherit,
        tol,
    )
    .unwrap();
    let plane = |z: f64, n: Vec3<f64>| Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, z), n, Vec3::unit_x()),
    };
    body.set_face_surfaces_describing(
        vec![
            Rechart::new(plane(0.0, -Vec3::unit_z()), floor.face, FaceSense::ALONG),
            Rechart::new(plane(1.0, Vec3::unit_z()), seed.face, FaceSense::ALONG),
        ],
        &[],
        tol,
    )
    .unwrap();
    crate::mint_pcurves(&mut body, tol).map(|_| body)
}
