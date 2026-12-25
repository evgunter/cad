//! **On a closed surface one loop bounds two regions**, the patch that its
//! polygon in the chart is and the rest of the surface, and a face's sense
//! says which of them it is. The chart-region door reads the patch, and
//! refuses the rest by name: taken for its own hole, the rest shares nothing
//! with a face elsewhere and an area with a face inside the hole, and both
//! are the wrong way round.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::PI;
use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, Pcurve};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Reflection, Size, Tol, Vec3};
use topo::construction::{Construct, FaceSurface, MefSite, MevSite};
use topo::{
    Body, ChartOverlap, ChartRegionError, ChartRegionRead, FaceKey, HalfEdgeKey, SurfaceKey,
    chart_region_overlap,
};

type Read = Result<ChartOverlap, ChartRegionError>;

const RADIUS: f64 = 0.5;

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// A closed surface about z whose meridians are circles of `RADIUS` centred
/// `out` from the axis: a torus, or a sphere where `out` is nothing.
fn closed(out: f64) -> Surface<f64> {
    let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    if out == 0.0 {
        Surface::Sphere {
            frame,
            radius: geom::Radius::fixture(RADIUS, tol()),
        }
    } else {
        Surface::Torus {
            frame,
            ring: geom::RingTorus::fixture(out, RADIUS, tol()),
        }
    }
}

/// An arc from `a` to `b`, on the circle turned over where it runs back.
fn arc(
    centre: Point3<f64>,
    axis: Vec3<f64>,
    radius: f64,
    x: Vec3<f64>,
    a: f64,
    b: f64,
) -> EdgeCurveSpec<f64> {
    let s = (b - a).signum();
    let circle = Curve3::circle(centre, axis * s, Size::fixture(radius), x);
    EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(circle), s * a, s * b).unwrap()
}

/// An interval of a chart parameter.
type Span = (f64, f64);

/// The spans of the spline ring's channels, a turn each: an octagon's, so that
/// no cell of it turns far enough to have no stretch.
const SPANS: usize = 8;

fn round_knots() -> KnotVector {
    let inner = (1..SPANS).map(|i| i as f64 / SPANS as f64);
    let knots = [0.0; 3].into_iter().chain(inner).chain([1.0; 3]).collect();
    KnotVector::clamped(knots, 2).unwrap()
}

/// An octagon's corners, from the middle of an edge round to it again: the
/// control points of a round of radius 1 that closes smoothly.
fn octagon() -> Vec<(f64, f64)> {
    let half = PI / SPANS as f64;
    let corner = |i: usize| {
        let (s, c) = (half * (2 * i + 1) as f64).sin_cos();
        (c / half.cos(), s / half.cos())
    };
    let middle = [(1.0, 0.0)];
    middle
        .into_iter()
        .chain((0..SPANS).map(corner))
        .chain(middle)
        .collect()
}

/// The control points of the spline ring, by columns: an octagon round z of
/// octagons about a circle of radius 4.
fn ring_net() -> Vec<Vec<Point3<f64>>> {
    let point =
        |(x, y): (f64, f64), (c, z): (f64, f64)| Point3::new(x * (4.0 + c), y * (4.0 + c), z);
    octagon()
        .into_iter()
        .map(|round| {
            octagon()
                .into_iter()
                .map(|tube| point(round, tube))
                .collect()
        })
        .collect()
}

fn round_curve(control: Vec<Point3<f64>>) -> NurbsCurve3<f64> {
    let weights = vec![1.0; control.len()];
    NurbsCurve3::new(round_knots(), control, weights).unwrap()
}

/// The edge along the ring's iso-curve of `control`, from `a` to `b`, stated
/// by its `image` in the chart. Run backwards it is the reversed net's.
fn iso(
    mut control: Vec<Point3<f64>>,
    (a, b): Span,
    key: SurfaceKey,
    image: impl Fn(Span, Span) -> Pcurve<f64>,
) -> EdgeCurveSpec<f64> {
    let (start, end) = if a < b {
        (a, b)
    } else {
        control.reverse();
        (1.0 - a, 1.0 - b)
    };
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(key, image((a, b), (start, end))),
        carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(Arc::new(round_curve(control)))),
        param_start: start,
        param_end: end,
    }
}

/// The edges of a [`closed`] surface, of the spline ring or of a cylinder, along
/// its chart's rows and columns.
struct Net {
    surface: Surface<f64>,
    out: f64,
}

impl Net {
    fn new(out: f64) -> Self {
        Self {
            surface: closed(out),
            out,
        }
    }

    /// The cylinder of `RADIUS` about z, which is open along it.
    fn cylinder() -> Self {
        Self {
            surface: Surface::Cylinder {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(RADIUS, tol()),
            },
            out: 0.0,
        }
    }

    /// The spline ring, closed in both channels over `[0, 1]`.
    fn spline() -> Self {
        let control: Vec<_> = ring_net().into_iter().flatten().collect();
        let weights = vec![1.0; control.len()];
        let net = NurbsSurface::new(round_knots(), round_knots(), control, weights).unwrap();
        Self {
            surface: Surface::Nurbs(Arc::new(net)),
            out: 0.0,
        }
    }

    fn is_cylinder(&self) -> bool {
        matches!(self.surface, Surface::Cylinder { .. })
    }

    fn is_spline(&self) -> bool {
        matches!(self.surface, Surface::Nurbs(_))
    }

    fn at(&self, u: f64, v: f64) -> Point3<f64> {
        self.surface.eval(u, v)
    }

    fn row(&self, key: SurfaceKey, v: f64, a: f64, b: f64) -> EdgeCurveSpec<f64> {
        if self.is_spline() {
            let columns = ring_net().into_iter();
            let control = columns.map(|column| round_curve(column).eval(v)).collect();
            return iso(control, (a, b), key, |s, t| Pcurve::iso_row(v, s, t));
        }
        let (height, radius) = if self.is_cylinder() {
            (v, RADIUS)
        } else {
            (RADIUS * v.sin(), self.out + RADIUS * v.cos())
        };
        let centre = Point3::new(0.0, 0.0, height);
        arc(centre, Vec3::unit_z(), radius, Vec3::unit_x(), a, b)
    }

    fn column(&self, key: SurfaceKey, u: f64, a: f64, b: f64) -> EdgeCurveSpec<f64> {
        if self.is_cylinder() {
            return EdgeCurveSpec::line_between(self.at(u, a), self.at(u, b));
        }
        if self.is_spline() {
            let net = ring_net();
            let row = |j: usize| net.iter().map(|column| column[j]).collect();
            let control = (0..net[0].len())
                .map(|j| round_curve(row(j)).eval(u))
                .collect();
            return iso(control, (a, b), key, |s, t| Pcurve::iso_column(u, s, t));
        }
        let r = Vec3::new(u.cos(), u.sin(), 0.0);
        let centre = Point3::origin() + r * self.out;
        arc(centre, r.cross(Vec3::unit_z()), RADIUS, r, a, b)
    }
}

/// An edge from the vertex that `he` starts at.
fn after(he: HalfEdgeKey) -> MevSite {
    MevSite::Fan { he1: he, he2: he }
}

/// The surface cut along the chart outline through `corners`,
/// counterclockwise by rows and columns, both faces of `sense`: the body,
/// the patch, the rest, and per corner but the first the rest's half-edge
/// that starts there.
fn cut_along(
    net: &Net,
    corners: &[(f64, f64)],
    sense: FaceSense,
) -> (Body<f64>, FaceKey, FaceKey, Vec<HalfEdgeKey>) {
    let mut body = Body::<f64>::new();
    let start = corners[0];
    let seed = body.mvfs(net.at(start.0, start.1), sense).unwrap();
    let on = FaceSurface::New {
        surface: net.surface.clone(),
        sense,
    };
    let key = body.set_face_surface(seed.face, on).unwrap();
    let edge = |(u0, v0): (f64, f64), (u1, v1): (f64, f64)| {
        if v0 == v1 {
            net.row(key, v0, u0, u1)
        } else {
            net.column(key, u0, v0, v1)
        }
    };
    let mut site = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let (mut first, mut back) = (None, Vec::new());
    for ends in corners.windows(2) {
        let to = ends[1];
        let step = body
            .mev(site, net.at(to.0, to.1), edge(ends[0], to), tol())
            .unwrap();
        first.get_or_insert(step.he_plus);
        back.push(step.he_minus);
        site = after(step.he_minus);
    }
    let last = corners[corners.len() - 1];
    let chord = MefSite::Chords {
        he1: back[back.len() - 1],
        he2: first.unwrap(),
    };
    let shut = body
        .mef(chord, edge(last, start), FaceSurface::Inherit, tol())
        .unwrap();
    (body, seed.face, shut.face, back)
}

/// [`cut_along`] the rectangle `u × v`: the body, the patch, the rest, and
/// the rest's half-edge that starts at `(u.1, v.1)`.
fn cut_open(
    net: &Net,
    (u0, u1): Span,
    (v0, v1): Span,
    sense: FaceSense,
) -> (Body<f64>, FaceKey, FaceKey, HalfEdgeKey) {
    let corners = [(u0, v0), (u1, v0), (u1, v1), (u0, v1)];
    let (body, patch, rest, back) = cut_along(net, &corners, sense);
    (body, patch, rest, back[1])
}

/// [`cut_open`], its chart images minted.
fn cut(out: f64, (u, v): (Span, Span), sense: FaceSense) -> (Body<f64>, FaceKey, FaceKey) {
    cut_of(&Net::new(out), (u, v), sense)
}

/// [`cut`], of the surface of `net`.
fn cut_of(net: &Net, (u, v): (Span, Span), sense: FaceSense) -> (Body<f64>, FaceKey, FaceKey) {
    let (mut body, patch, rest, _) = cut_open(net, u, v, sense);
    topo::mint_pcurves(&mut body, tol()).unwrap();
    (body, patch, rest)
}

/// The patch `u × v` less the patch `hole` inside it, with the hole's edge
/// stored as its outer loop or as its ring.
fn holed(
    out: f64,
    hole: (Span, Span),
    (u, v): (Span, Span),
    hole_is_outer: bool,
) -> (Body<f64>, FaceKey) {
    let net = Net::new(out);
    let (mut body, _, face, corner) = cut_open(&net, hole.0, hole.1, FaceSense::ALONG);
    let key = body.get_face(face).unwrap().surface;
    let (from, level) = (hole.0.1, hole.1.1);
    let mut step = |he, (x, y), curve| body.mev(after(he), net.at(x, y), curve, tol()).unwrap();
    let strut = step(corner, (u.1, level), net.row(key, level, from, u.1));
    let up = step(strut.he_minus, (u.1, v.1), net.column(key, u.1, level, v.1));
    let back = step(up.he_minus, (u.0, v.1), net.row(key, v.1, u.1, u.0));
    let down = step(back.he_minus, (u.0, v.0), net.column(key, u.0, v.1, v.0));
    let along = step(down.he_minus, (u.1, v.0), net.row(key, v.0, u.0, u.1));
    let chord = MefSite::Chords {
        he1: along.he_minus,
        he2: strut.he_minus,
    };
    body.mef(
        chord,
        net.column(key, u.1, v.0, level),
        FaceSurface::Inherit,
        tol(),
    )
    .unwrap();
    let mut halves = [strut.he_plus, strut.he_minus];
    if hole_is_outer {
        halves.reverse();
    }
    body.kemr(halves[1], halves[0]).unwrap();
    topo::mint_pcurves(&mut body, tol()).unwrap();
    let rim = body.get_half_edge(up.he_plus).unwrap().parent_loop;
    let outer = body.get_face(face).unwrap().outer;
    assert_eq!(
        rim != outer,
        hole_is_outer,
        "the loop that is stored as outer"
    );
    (body, face)
}

/// The mirror image of `body` across a plane askew to every axis, its chart
/// images minted.
fn mirrored(body: &Body<f64>) -> Body<f64> {
    let normal = Vec3::new(0.48, 0.6, 0.64);
    let across = Reflection::across(Point3::new(0.3, -0.2, 0.1), normal, tol()).unwrap();
    let mut image = topo::mirror_body(body, &across, tol()).unwrap();
    topo::mint_pcurves(&mut image, tol()).unwrap();
    image
}

/// The pair's reading, which is one in both orders.
fn read(x: (&Body<f64>, FaceKey), y: (&Body<f64>, FaceKey)) -> Read {
    let read = chart_region_overlap(x.0, x.1, y.0, y.1, band());
    assert_eq!(
        read.is_ok(),
        chart_region_overlap(y.0, y.1, x.0, x.1, band()).is_ok()
    );
    read
}

fn is_the_rest(read: &Read) -> bool {
    matches!(read, Err(ChartRegionError::RestOfSurface { .. }))
}

// Placed so that every pair, and its mirror image, is drawn on one branch.
const HOLE: (Span, Span) = ((1.4, 2.6), (0.2, 1.1));
const INSIDE: (Span, Span) = ((1.7, 2.2), (0.5, 0.8));

/// **The rest is refused against a face elsewhere, one inside its hole and
/// one across its edge**, in both orders, where the patch reads. With both
/// senses turned the two faces of a cut change places, so it is the sense
/// that is read and not the way a loop was built. In a mirror image the
/// chart's normal and the sense turn over together, and it reads as here.
///
/// Red where the door takes a loop's polygon for its face: the rest reads
/// `Empty` elsewhere and `PositiveArea` inside. Red on the sphere alone
/// where only a chart that closes both ways is taken for closed.
#[test]
fn the_rest_round_a_patch_is_refused_and_the_patch_reads() {
    let others = [
        ("elsewhere", ((3.4, 4.2), (0.3, 0.9)), ChartOverlap::Empty),
        ("inside", INSIDE, ChartOverlap::PositiveArea),
        (
            "across",
            ((2.1, 3.1), (0.5, 0.8)),
            ChartOverlap::PositiveArea,
        ),
    ];
    for (name, out) in [("torus", 2.0), ("sphere", 0.0)] {
        for sense in [FaceSense::ALONG, FaceSense::AGAINST] {
            for mirror in [false, true] {
                let build = |at| {
                    let (body, a, b) = cut(out, at, sense);
                    let body = if mirror { mirrored(&body) } else { body };
                    if sense == FaceSense::ALONG {
                        (body, a, b)
                    } else {
                        (body, b, a)
                    }
                };
                let (a, patch, rest) = build(HOLE);
                for (pose, at, want) in others {
                    let (b, other, round) = build(at);
                    let what = format!("{name}, {sense:?}, mirrored {mirror}, {pose}");
                    assert_eq!(read((&a, patch), (&b, other)), Ok(want), "{what}");
                    for y in [other, round] {
                        let got = read((&a, rest), (&b, y));
                        assert!(is_the_rest(&got), "{what}: {got:?}");
                    }
                }
            }
        }
    }
}

/// **A spline closed both ways has a rest too**, refused elsewhere, inside
/// the hole and across its edge, where the patch reads. Red where a spline is
/// taken for open.
#[test]
fn the_rest_of_a_spline_closed_both_ways_is_refused() {
    let net = Net::spline();
    let square = |a: f64, b: f64| ((a / 32.0, b / 32.0), (a / 32.0, b / 32.0));
    for sense in [FaceSense::ALONG, FaceSense::AGAINST] {
        let build = |at| {
            let (body, a, b) = cut_of(&net, at, sense);
            if sense == FaceSense::ALONG {
                (body, a, b)
            } else {
                (body, b, a)
            }
        };
        let (a, patch, rest) = build(square(6.0, 14.0));
        for (pose, at, want) in [
            ("elsewhere", square(18.0, 26.0), ChartOverlap::Empty),
            ("inside", square(9.0, 11.0), ChartOverlap::PositiveArea),
            ("across", square(10.0, 18.0), ChartOverlap::PositiveArea),
        ] {
            let (b, other, round) = build(at);
            assert_eq!(
                read((&a, patch), (&b, other)),
                Ok(want),
                "{sense:?}, {pose}"
            );
            for y in [other, round] {
                let got = read((&a, rest), (&b, y));
                assert!(is_the_rest(&got), "{sense:?}, {pose}: {got:?}");
            }
        }
    }
}

/// **Two rests round one loop refuse too**, though they share an area: a
/// notched donut in its own mould. Both polygons were turned round alike,
/// so the pair read `PositiveArea`, rightly, before the rest was refused.
#[test]
fn two_rests_round_one_loop_refuse_though_they_share_an_area() {
    let (a, _, rest) = cut(2.0, HOLE, FaceSense::ALONG);
    let (b, _, round) = cut(2.0, HOLE, FaceSense::ALONG);
    let got = read((&a, rest), (&b, round));
    assert!(is_the_rest(&got), "{got:?}");
}

/// **An op does not take two such faces for apart**: a ring in its mould,
/// each face of the seat all of the torus but a patch, the two patches apart.
#[test]
fn a_ring_whose_faces_are_rests_is_not_joined_to_its_mould() {
    use topo::test_support::{brick, finished};
    use topo::{BooleanOp, BooleanResult, SweepStrategy};
    let op = |op, a: &topo::AtRestBody<f64>, b: &topo::AtRestBody<f64>| {
        topo::boolean_op_with(op, a, b, SweepStrategy::Realized, tol())
    };
    let ring = |at| cut(2.0, at, FaceSense::ALONG).0;
    let block = |r: f64| {
        finished(
            "a block",
            brick::<f64>((-r, r), (-r, r), (-r, r), tol()),
            tol(),
        )
    };
    let cast = finished("the ring", ring(((3.4, 4.2), (0.3, 0.9))), tol());
    let mould = match op(BooleanOp::Subtract, &block(4.0), &cast) {
        Ok(BooleanResult::Body(mould)) => mould.body,
        other => panic!("the mould: {:?}", other.map(|_| ())),
    };
    let mut two = mould.into_body();
    topo::graft_disjoint_all_keyed(&mut two, &ring(HOLE)).unwrap();
    let two = topo::finish_assembled(topo::Assembled::of_solids(two), tol()).unwrap();
    println!(
        "FINDINGS {:?}",
        topo::validate_pseudomanifold(&two.body, two.body.records(), tol())
    );
    let got = op(BooleanOp::Subtract, &block(9.0), &two.body).map(|_| ());
    println!("GOT {got:?}");
}

/// **Which loop of a face is stored as outer is a choice on a closed
/// surface**, and a patch with a hole whose outer loop is the hole's is
/// refused as the rest is: that loop's polygon is what the face leaves out.
/// Stored the other way round the same face is not the rest, and refuses for
/// its ring: the door certifies no area against a face in it or beside it.
#[test]
fn a_patch_whose_outer_loop_is_its_holes_is_refused() {
    let around = ((1.1, 3.0), (-0.2, 1.4));
    let on_the_face = ((2.7, 2.9), (0.3, 0.9));
    for out in [2.0, 0.0] {
        let (inside, i, _) = cut(out, INSIDE, FaceSense::ALONG);
        let (on, o, _) = cut(out, on_the_face, FaceSense::ALONG);
        let (body, face) = holed(out, HOLE, around, false);
        for other in [(&inside, i), (&on, o)] {
            let got = read((&body, face), other);
            assert!(
                matches!(&got, Err(ChartRegionError::Escalated(diag))
                    if diag.predicate == Some(ChartRegionRead::Area.erased())),
                "{got:?}"
            );
        }
        let (body, face) = holed(out, HOLE, around, true);
        for other in [(&inside, i), (&on, o)] {
            let got = read((&body, face), other);
            assert!(is_the_rest(&got), "{got:?}");
        }
    }
}

/// A dumbbell of a face about row 0.6, from `1.4` to `2.6`: its neck is ε
/// high, and its ends are short and tall enough that every edge is one that a
/// body holds. `metre` is a metre along a column.
fn dumbbell(metre: f64) -> [(f64, f64); 12] {
    let eps = band().zero() * metre;
    let (low, neck, high) = (0.6, 0.6 + eps, 0.6 + 60.0 * eps);
    let foot = 0.6 - 60.0 * eps;
    let (a, b, c, d) = (1.4, 1.401, 2.599, 2.6);
    [
        (a, foot),
        (b, foot),
        (b, low),
        (c, low),
        (c, foot),
        (d, foot),
        (d, high),
        (c, high),
        (c, neck),
        (b, neck),
        (b, high),
        (a, high),
    ]
}

/// **A strip an ε wide is refused on a closed surface**, as the sliver
/// inside its loop and as all but that sliver, in both orders and against a
/// face elsewhere and one across it: nothing there says which of the two it
/// is. On a cylinder, where the other side is no region, the same strip is
/// read: apart from a face elsewhere, and undecided over one it crosses.
#[test]
fn a_strip_too_thin_to_tell_its_sides_is_refused_on_a_closed_surface() {
    let elsewhere = ((3.4, 4.2), (0.3, 0.9));
    let across = ((1.7, 2.2), (0.3, 0.9));
    for sense in [FaceSense::ALONG, FaceSense::AGAINST] {
        for out in [2.0, 0.0] {
            let outline = dumbbell(1.0 / RADIUS);
            let (mut strip, sliver, all_but, _) = cut_along(&Net::new(out), &outline, sense);
            topo::mint_pcurves(&mut strip, tol()).unwrap();
            for at in [elsewhere, across] {
                let (body, patch, rest) = cut(out, at, sense);
                let other = if sense == FaceSense::ALONG {
                    patch
                } else {
                    rest
                };
                for face in [sliver, all_but] {
                    let undecided = Err(ChartRegionError::DegenerateLoop { face });
                    let pose = format!("{out} out, {sense:?}, at {at:?}");
                    let one = chart_region_overlap(&strip, face, &body, other, band());
                    assert_eq!(one, undecided, "{pose}");
                    let two = chart_region_overlap(&body, other, &strip, face, band());
                    assert_eq!(two, undecided, "{pose}, swapped");
                }
            }
        }
    }
    let net = Net::cylinder();
    let (mut strip, sliver, _, _) = cut_along(&net, &dumbbell(1.0), FaceSense::ALONG);
    topo::mint_pcurves(&mut strip, tol()).unwrap();
    let on = |at| {
        let (body, patch, _) = cut_of(&net, at, FaceSense::ALONG);
        read((&strip, sliver), (&body, patch))
    };
    assert_eq!(on(elsewhere), Ok(ChartOverlap::Empty));
    let over = on(across);
    assert!(
        matches!(&over, Err(ChartRegionError::Escalated(diag))
            if diag.predicate == Some(ChartRegionRead::Area.erased())),
        "{over:?}"
    );
}
