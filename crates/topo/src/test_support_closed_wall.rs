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
use geom_core::{Point2, Point3, Real, Tol, Vec3};

use crate::construction::{FaceSurface, MefSite, MevSite, Rechart};
use crate::{Body, SurfaceKey};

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

fn closed_wall(rows: [(f64, f64); 3], period: f64, gap: f64) -> NurbsSurface<f64> {
    let corner = |k: i32| {
        let half = std::f64::consts::PI / 16.0;
        let (y, x) = Real::sin_cos(f64::from(2 * k + 1) * half);
        (x / Real::cos(half), y / Real::cos(half))
    };
    let mut ring = vec![(1.0, 0.0)];
    ring.extend((0..16).map(corner));
    ring.push((1.0 - gap, 0.0));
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
/// edge: the wall's own arcs, joined at its knots, and the row it is.
fn rim(
    wall: &NurbsSurface<f64>,
    key: SurfaceKey,
    axis: ChartAxis,
    (a, b): (f64, f64),
    z: f64,
) -> EdgeCurveSpec<f64> {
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
        carrier: Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(KnotVector::clamped(knots, 2).unwrap(), control, weights).unwrap(),
        )),
        param_start: a,
        param_end: b,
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
        ChartAxis::V => (exchanged(wall), FaceSense::AGAINST),
    }
}

/// The generator at `u`, stated as the wall's own iso line there.
fn generator(
    wall: &NurbsSurface<f64>,
    key: SurfaceKey,
    axis: ChartAxis,
    u: f64,
) -> EdgeCurveSpec<f64> {
    let foot = at(wall, u, 0.0);
    // The net's first column stands at `(s, 0, z)`, `s` its row's scale.
    let rows = &wall.control()[..3];
    let control = rows
        .iter()
        .map(|p| Point3::new(p.x * foot.x, p.x * foot.y, p.z));
    let knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(key, upright(axis, u, (0.0, 1.0))),
        carrier: Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(
                KnotVector::clamped(knots, 2).unwrap(),
                control.collect(),
                vec![1.0; 3],
            )
            .unwrap(),
        )),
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
    let (body, ends, _) = walled(wall, ChartAxis::U, cuts, tol);
    capped(body, ends, tol)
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
    capped(body, ends, tol)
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

/// **[`straight_barrel`] with a corner along its generator at `u = 1/2`**,
/// outward at mid-height and none at its rims: the knot there is doubled, and
/// the middle row's columns to either side of it stand at `(-x, y)` and
/// `(-x, -y)`. They reach no `u` outside `[3/8, 5/8]`, and pass through
/// nothing for `x` and `y` in `(0, 1)`.
///
/// # Panics
///
/// For an `x` or a `y` that is not finite.
#[must_use]
pub fn cornered_barrel((x, y): (f64, f64)) -> NurbsSurface<f64> {
    let wall = straight_barrel();
    // The two columns the doubled knot parts, and the one between them, the
    // wall's own generator there.
    let (rows, control) = (3, wall.control());
    let mut knots = vec![0.0; 3];
    knots.extend((1..=8).map(|k| f64::from(k) / 16.0));
    knots.extend((8..16).map(|k| f64::from(k) / 16.0));
    knots.extend([1.0; 3]);
    let mut columns: Vec<Vec<Point3<f64>>> = control.chunks(rows).map(<[_]>::to_vec).collect();
    let between = [0, 1, 2].map(|r| columns[8][r] + (columns[9][r] - columns[8][r]) * 0.5);
    columns[8][1] = Point3::new(-x, y, 0.5);
    columns[9][1] = Point3::new(-x, -y, 0.5);
    columns.insert(9, between.to_vec());
    let weights = vec![1.0; columns.len() * rows];
    let (u, v) = (
        KnotVector::clamped(knots, 2).unwrap(),
        wall.knot_values_v().clone(),
    );
    NurbsSurface::new(u, v, columns.concat(), weights).unwrap()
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
/// and its generators at `a` and `b` are the straight barrel's.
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

/// [`barrel_solid`] before its ends are planes and its rows minted, beside
/// its floor and top and the wall face across the seam.
fn walled(
    wall: &NurbsSurface<f64>,
    axis: ChartAxis,
    (a, b): (f64, f64),
    tol: Tol,
) -> (Body<f64>, [crate::FaceKey; 2], crate::FaceKey) {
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
            rim(wall, key, axis, (b, a + period(wall)), 0.0),
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
    // The seed face keeps the side the generators rise on.
    let up_a = body
        .mev(
            fan(first.he_plus),
            at(wall, a, 1.0),
            generator(wall, key, axis, a),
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
    let across = body
        .mef(
            MefSite::Chords {
                he1: up_b.he_minus,
                he2: wall_ab.he_plus,
            },
            rim(wall, key, axis, (b, a + period(wall)), 1.0),
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
    (body, [floor.face, seed.face], across.face)
}

/// The window over `[a, b]` by `[z0, z1]` planted in the wall face `host`
/// of `body`, whose rows are not minted yet.
fn plant_window(
    body: &mut Body<f64>,
    host: crate::FaceKey,
    (wall, axis): (&NurbsSurface<f64>, ChartAxis),
    ((a, b), (z0, z1)): ((f64, f64), (f64, f64)),
    tol: Tol,
) {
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
    body.mef(
        MefSite::Chords {
            he1: up_a.he_minus,
            he2: up_b.he_minus,
        },
        rim(wall, key, axis, (a, b), z1),
        FaceSurface::Inherit,
        tol,
    )
    .unwrap();
}

/// `body` with its `floor` and `top` described as the planes at `z = 0` and
/// `z = 1`, and its rows minted.
fn capped(mut body: Body<f64>, [floor, top]: [crate::FaceKey; 2], tol: Tol) -> Body<f64> {
    let plane = |z: f64, n: Vec3<f64>| Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, z), n, Vec3::unit_x()),
    };
    body.set_face_surfaces_describing(
        vec![
            Rechart::new(plane(0.0, -Vec3::unit_z()), floor, FaceSense::ALONG),
            Rechart::new(plane(1.0, Vec3::unit_z()), top, FaceSense::ALONG),
        ],
        &[],
        tol,
    )
    .unwrap();
    crate::mint_pcurves(&mut body, tol).unwrap();
    body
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
    let weights = vec![1.0; control.len()];
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(
            key,
            match axis {
                ChartAxis::U => Pcurve::iso_row(z, (a, b), (a, b)),
                ChartAxis::V => Pcurve::iso_column(z, (a, b), (a, b)),
            },
        ),
        carrier: Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(wall.knot_values_u().clone(), control, weights).unwrap(),
        )),
        param_start: a,
        param_end: b,
    }
}

/// `wall` with its channels exchanged: closed in `v`, its normal inward.
fn exchanged(wall: &NurbsSurface<f64>) -> NurbsSurface<f64> {
    let (_, rows) = wall.control_counts();
    let row = |r| wall.control().iter().skip(r).step_by(rows).copied();
    let control: Vec<_> = (0..rows).flat_map(row).collect();
    let weights = vec![1.0; control.len()];
    let (u, v) = (wall.knot_values_v().clone(), wall.knot_values_u().clone());
    NurbsSurface::new(u, v, control, weights).unwrap()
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
    capped(body, [floor.face, seed.face], tol)
}
