//! **Edges that touch along a line or at a point are whole however the solid
//! was put together** (`crates/topo/README.md`, "Edges at rest are maximal").
//! Where one shell passes a point twice, a vertex stands there on each of its
//! two cones. Each is joinable by its own two edges, and joined alone its edge
//! would run through the other. They go together, and the body is the one that
//! a single longer tool makes, contact records and all.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point2, Point3, RigidMotion, Tol};
use profile::SketchPlane;
use sweep::test_support::{brick, finished, prism_on, sketch_at};
use topo::{AtRestBody, Body, BooleanBody, BooleanError, BooleanResult, joinable_vertices};

type Made = Result<BooleanResult<f64>, BooleanError>;
type Op = fn(&AtRestBody<f64>, &AtRestBody<f64>, Tol) -> Made;

fn tol() -> Tol {
    Tol::witness()
}

fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    finished("a block", brick::<f64>(x, y, z, tol()), tol())
}

fn prism(plane: SketchPlane<f64>, outline: &[(f64, f64)], h: f64) -> AtRestBody<f64> {
    let verts = outline.iter().map(|&(x, y)| (Point2::new(x, y), 0.0));
    finished("a prism", prism_on(plane, verts.collect(), h, tol()), tol())
}

/// The square of half-diagonal `r` about `(x, 2)`, its corners on the axes'
/// directions, over `z`.
fn post(x: f64, r: f64, z: (f64, f64)) -> AtRestBody<f64> {
    let outline = [(x, 2.0 - r), (x + r, 2.0), (x, 2.0 + r), (x - r, 2.0)];
    prism(sketch_at(z.0), &outline, z.1 - z.0)
}

/// The first of `parts` with each later one put to it by `op`.
fn put_together(what: &str, op: Op, parts: &[&AtRestBody<f64>]) -> BooleanBody<f64> {
    let mut made: Option<BooleanBody<f64>> = None;
    for part in &parts[1..] {
        let base = made.as_ref().map_or(parts[0], |m| &m.body);
        made = match op(base, part, tol()) {
            Ok(BooleanResult::Body(b)) => Some(b),
            other => panic!("{what}: {:?}, not a body", other.map(drop)),
        };
    }
    made.expect("two parts or more")
}

/// Every order of `0..n`.
fn orders(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![Vec::new()];
    }
    let longer = |order: Vec<usize>| {
        (0..n).map(move |at| {
            let mut order = order.clone();
            order.insert(at, n - 1);
            order
        })
    };
    orders(n - 1).into_iter().flat_map(longer).collect()
}

type Place = [i64; 3];

/// What a body is by its places alone: its vertices, its edges by their ends,
/// and its edge–edge records by theirs, each list sorted; and how many records
/// it has of every kind.
#[derive(Debug, PartialEq)]
struct Shape {
    vertices: Vec<Place>,
    edges: Vec<[Place; 2]>,
    touching: Vec<[[Place; 2]; 2]>,
    records: usize,
}

/// `made`'s shape, once it passes tiers 2, 3 and 3′ on its records.
fn shape(what: &str, made: &BooleanBody<f64>) -> Shape {
    let body: &Body<f64> = &made.body;
    assert_eq!(topo::validate_closed(body), Ok(()), "{what}: tier 2");
    let rests = topo::validate_pseudomanifold(body, made.contacts(), tol());
    assert_eq!(rests, Ok(()), "{what}: tier 3′ on {:?}", made.contacts());
    let band = Band::linear(tol()).unwrap();
    assert_eq!(joinable_vertices(body, band).unwrap(), [], "{what}");
    let place = |v| {
        let p = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        [p.x, p.y, p.z].map(|c| (c * 1e6).round() as i64)
    };
    let segment = |e| {
        let (from, to) = body.edge_vertices(e).unwrap();
        let mut ends = [place(from), place(to)];
        ends.sort_unstable();
        ends
    };
    let mut vertices: Vec<_> = body.vertices().map(|(v, _)| place(v)).collect();
    let mut edges: Vec<_> = body.edges().map(|(e, _)| segment(e)).collect();
    let touch = |(e, f)| {
        let mut pair = [segment(e), segment(f)];
        pair.sort_unstable();
        pair
    };
    let mut touching: Vec<_> = made.contacts().edge_edge().map(touch).collect();
    // The two sides of a line that the operation parted are its seams alike,
    // each under the key of the edge that it was joined into. A name reads
    // which walls divide a corner off them.
    let naming = &made.naming;
    let seams = naming.seam_edges.iter().map(|&e| naming.joined_edge(e));
    let seams: std::collections::BTreeSet<_> = seams.collect();
    for (e, f) in made.contacts().edge_edge() {
        let both = [e, f].map(|e| seams.contains(&e));
        assert_eq!(both[0], both[1], "{what}: a seam at {:?}", segment(e));
    }
    vertices.sort_unstable();
    edges.sort_unstable();
    touching.sort_unstable();
    Shape {
        vertices,
        edges,
        touching,
        records: made.contacts().len(),
    }
}

/// `base` and `parts` put together by `op` in every order of the parts are the
/// body that `base` and `whole` make in the order given.
fn as_one(
    what: &str,
    op: Op,
    base: &AtRestBody<f64>,
    parts: &[AtRestBody<f64>],
    whole: &[AtRestBody<f64>],
) {
    let with = |of: Vec<&AtRestBody<f64>>, what: &str| {
        let all: Vec<_> = core::iter::once(base).chain(of).collect();
        shape(what, &put_together(what, op, &all))
    };
    let want = with(whole.iter().collect(), &format!("{what}, whole"));
    // What the records say of the whole edges is what they have to say of the
    // joined ones: each record goes on to the edge that took its vertex or its
    // edge, and none is lost.
    assert!(!want.touching.is_empty(), "{what}: its edges touch");
    for order in orders(parts.len()) {
        let what = format!("{what}, {order:?}");
        let got = with(order.iter().map(|&i| &parts[i]).collect(), &what);
        assert_eq!(got, want, "{what}");
    }
}

/// **A pocket whose corners lie in the block's walls, cut in parts, is the one
/// long pocket**: at each corner the wall is parted along the line, by two
/// edges that say that they touch. *Breaks if* the edges are not joined again
/// after a wall is parted, or no vertex on another's point is.
#[test]
fn a_pocket_along_the_walls_cut_in_parts_is_one_pocket() {
    let base = block((0.0, 4.0), (0.0, 4.0), (0.0, 3.0));
    let whole = [post(2.0, 2.0, (0.5, 3.0))];
    let two = [post(2.0, 2.0, (1.0, 3.0)), post(2.0, 2.0, (0.5, 1.0))];
    as_one("two pockets", topo::subtract, &base, &two, &whole);
    let three = [
        post(2.0, 2.0, (2.0, 3.0)),
        post(2.0, 2.0, (1.0, 2.0)),
        post(2.0, 2.0, (0.5, 1.0)),
    ];
    as_one("three pockets", topo::subtract, &base, &three, &whole);
    // The long pocket goes on past the short one at both ends, so where it is
    // cut last each wall is parted twice on one line, above the short one's two
    // edges and below them, and one join after both takes all four vertices.
    let past_both_ends = [post(2.0, 2.0, (1.0, 2.0)), post(2.0, 2.0, (0.5, 3.0))];
    as_one(
        "a pocket through another",
        topo::subtract,
        &base,
        &past_both_ends,
        &whole,
    );
}

/// **Two posts that stand corner to corner on a plate, each in two parts, are
/// two whole posts**, whichever member each of the touching edges came from.
#[test]
fn posts_that_touch_along_a_line_have_whole_edges() {
    let plate = block((0.0, 4.0), (0.0, 4.0), (-1.0, 0.0));
    let whole = [post(1.0, 1.0, (0.0, 3.0)), post(3.0, 1.0, (0.0, 3.0))];
    let parts = [
        post(1.0, 1.0, (0.0, 1.0)),
        post(1.0, 1.0, (1.0, 3.0)),
        post(3.0, 1.0, (0.0, 1.0)),
        post(3.0, 1.0, (1.0, 3.0)),
    ];
    as_one("posts in parts", topo::union, &plate, &parts, &whole);
}

/// **Two ridges that cross at a point, each in two parts that meet there, are
/// two whole ridges**: the edges touch at the one point and lie along no line.
#[test]
fn ridges_that_cross_at_a_point_have_whole_edges() {
    let along = |x: f64, h: f64| {
        let plane = SketchPlane::from_frame(RigidMotion::axes_yz(Point3::new(x, 0.0, 0.0)));
        prism(plane, &[(-1.0, -1.0), (1.0, -1.0), (0.0, 0.0)], h)
    };
    let across = |y: f64, h: f64| {
        let plane = SketchPlane::from_frame(RigidMotion::axes_zx(Point3::new(0.0, y, 0.0)));
        prism(plane, &[(1.0, 1.0), (0.0, 0.0), (1.0, -1.0)], h)
    };
    let foot = block((-2.0, 3.0), (-3.0, 3.0), (-1.5, -1.0));
    let wall = block((2.5, 3.0), (-3.0, 3.0), (-1.0, 1.0));
    let head = block((-2.0, 3.0), (-3.0, 3.0), (1.0, 1.5));
    let frame = put_together("the frame", topo::union, &[&foot, &wall, &head]);
    let whole = [along(-2.0, 4.0), across(-2.0, 4.0)];
    let parts = [
        along(-2.0, 2.0),
        along(0.0, 2.0),
        across(-2.0, 2.0),
        across(0.0, 2.0),
    ];
    as_one("ridges in parts", topo::union, &frame.body, &parts, &whole);
}

/// **A vertex beside one that has to stay is not joined**: a groove's tip runs
/// along a slot's wall, and the slot's corners stand on the tip's line. Its
/// edge would run through them, a touch that no record names. *Not yet* the
/// body that the other order makes, whose edge is whole and recorded
/// (`work/borders/a-groove-along-a-slots-wall-leaves-two-more-vertices-when-the-slot-is-cut-first.md`).
#[test]
fn a_vertex_beside_a_corner_that_stays_is_not_joined() {
    let base = block((0.0, 8.0), (0.0, 6.0), (0.0, 2.0));
    let slot = block((3.0, 4.0), (2.0, 4.0), (1.0, 3.0));
    let plane = SketchPlane::from_frame(RigidMotion::axes_zx(Point3::new(0.0, 1.0, 0.0)));
    let groove = prism(plane, &[(2.0, 3.0), (-1.0, 4.0), (-1.0, 2.0)], 4.0);
    let first = put_together("slot first", topo::subtract, &[&base, &slot, &groove]);
    let last = put_together("slot last", topo::subtract, &[&base, &groove, &slot]);
    let count = |what, made| shape(what, made).vertices.len();
    assert_eq!(count("slot first", &first), count("slot last", &last) + 2);
}
