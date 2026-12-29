//! **An edge ends where the way its two faces meet changes** (DESIGN
//! `[topology.conventions]`; geom-brep's C7, "A crease changes sign at a
//! vertex"), on the lofts that reach it: a seam or a rim that turns where
//! the walls lie flat is two edges, and the body is one like any other. A
//! fold and a pinch refuse, in the loft's words, before anything is cut.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::{Convexity, MixedStations};
use geom_core::{Bounds, CertifiedBounds, Decide, Interval, Point2, Point3, Tol};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop, SketchPlane};
use sweep::test_support::{rectangle_to_split_circle, stacked_at, vertex_struts};
use sweep::{LoftError, LoftMatch, Lofted, MatchError, Seam, Section, SkinError, Strut, StrutEnd};
use sweep::{WallsMeet, loft_body};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use topo::{AtRestBody, BooleanResult, EdgeKey, EdgeRun};

fn lofted(phase: f64) -> Result<Lofted<f64>, LoftError> {
    let (sections, places) = rectangle_to_split_circle(phase);
    loft_body::<f64>(&sections, &places, &LoftMatch::InOrder, 1, Tol::witness())
}

/// The loft's refusal of a match whose walls fold.
fn folds(out: Result<Lofted<f64>, LoftError>) -> MatchError {
    match out {
        Err(LoftError::Skin(SkinError::Match(e @ MatchError::WallsFold { .. }))) => e,
        other => panic!("the walls fold: {:?}", other.map(|_| ())),
    }
}

/// The area of [`rectangle_to_split_circle`]'s section `h` of the way up:
/// each wall's ruling joins the points of its two rims at one parameter,
/// a side walked evenly and an arc as a rational quadratic walks it, so
/// the section is `(1 − h)·side + h·arc`. By Green's theorem, with
/// Simpson's rule over each wall.
fn area(phase: f64, h: f64) -> f64 {
    let corners = [(-20.0, -15.0), (20.0, -15.0), (20.0, 15.0), (-20.0, 15.0)];
    let quarter = core::f64::consts::FRAC_PI_2;
    let weight = (quarter / 2.0).cos();
    let at = |k: u32, u: f64| -> [f64; 2] {
        let (a, b) = (corners[k as usize], corners[(k as usize + 1) % 4]);
        let start = phase.to_radians() + quarter * f64::from(k);
        let on = |angle: f64, r: f64| [r * angle.cos(), r * angle.sin()];
        let ends = [on(start, 8.0), on(start + quarter, 8.0)];
        let middle = on(start + quarter / 2.0, 8.0 / weight);
        let w = [(1.0 - u) * (1.0 - u), 2.0 * u * (1.0 - u) * weight, u * u];
        let arc = |c: usize| {
            (w[0] * ends[0][c] + w[1] * middle[c] + w[2] * ends[1][c]) / (w[0] + w[1] + w[2])
        };
        [
            (1.0 - h) * (a.0 + u * (b.0 - a.0)) + h * arc(0),
            (1.0 - h) * (a.1 + u * (b.1 - a.1)) + h * arc(1),
        ]
    };
    let n = 200u32;
    let mut twice = 0.0;
    for k in 0..4 {
        for i in 0..n {
            let u = |j: f64| (f64::from(i) + j) / f64::from(n);
            let ([ax, ay], [bx, by]) = (at(k, u(0.0)), at(k, u(1.0)));
            let [mx, my] = at(k, u(0.5));
            // The chord's triangle, and the parabola's segment over it.
            twice += ax * by - bx * ay;
            twice += 4.0 / 3.0 * ((mx - ax) * (by - ay) - (my - ay) * (bx - ax));
        }
    }
    0.5 * twice
}

/// **How far up strut `k` its two walls lie flat**, as a part of it. The
/// walls leave the strut level, by `(1 − h)·a + h·t` and `(1 − h)·b + h·t`:
/// `a` and `b` are the rectangle's sides there as vectors, the one that
/// arrives and the one that leaves, and `t` is the way both arcs run, as
/// long as a rational quadratic quarter turn starts. They are parallel
/// where `(1 − h)·(a × b) + h·((a − b) × t) = 0`.
fn turn_at(phase: f64, k: usize) -> f64 {
    let sides = [[40.0, 0.0], [0.0, 30.0], [-40.0, 0.0], [0.0, -30.0]];
    let (a, b) = (sides[(k + 3) % 4], sides[k]);
    let quarter = core::f64::consts::FRAC_PI_2;
    let at = phase.to_radians() + quarter * [0.0, 1.0, 2.0, 3.0][k];
    let speed = 2.0 * 8.0 * (quarter / 2.0).sin();
    let t = [-speed * at.sin(), speed * at.cos()];
    let cross = |p: [f64; 2], q: [f64; 2]| p[0] * q[1] - p[1] * q[0];
    let (corner, turned) = (cross(a, b), cross([a[0] - b[0], a[1] - b[1]], t));
    corner / (corner - turned)
}

/// The volume of [`rectangle_to_split_circle`]'s body below `h` of its
/// height: the section's area is a quadratic in the height, so Simpson's
/// rule on it is exact.
fn volume_below(phase: f64, h: f64) -> f64 {
    let a = |s: f64| area(phase, s);
    10.0 * h * (a(0.0) + 4.0 * a(0.5 * h) + a(h)) / 6.0
}

fn holds(what: &str, body: &AtRestBody<f64>, want: f64) {
    let tol = Tol::witness();
    let resolution = topo::test_support::pinned_resolution(tol);
    let read = topo::mass_properties(body, tol, resolution)
        .unwrap_or_else(|e| panic!("{what}: {e:?}"))
        .enclosure;
    assert!(
        (read.volume - want).abs() <= read.volume_pad + 1e-7 * want,
        "{what}: {} ± {} against {want}",
        read.volume,
        read.volume_pad
    );
}

fn finished(what: &str, loft: &Lofted<f64>) -> AtRestBody<f64> {
    topo::test_support::finished(what, loft.body.clone().into_body(), Tol::witness())
}

/// Where a vertex of a finished body is.
fn stands(body: &AtRestBody<f64>, vertex: topo::VertexKey) -> Point3<f64> {
    let mut points = body.vertex_points();
    points.find(|&(key, _)| key == vertex).expect("its own").1
}

/// Which way an edge of a finished body turns.
fn convexity(body: &AtRestBody<f64>, edge: EdgeKey) -> Convexity {
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    match topo::edge_wedge(body, edge, band) {
        Some(geom_brep::WedgeVerdict::Crease { convexity, .. }) => convexity,
        other => panic!("{edge:?} is a crease: {other:?}"),
    }
}

/// **The rectangle to the circle, by where the circle's first joint is.**
/// Where nothing turns each seam is one edge. Where the walls lie flat at
/// the turn each is two, convex from the rectangle and concave to the
/// circle, the vertex where [`turn_at`] says; each piece is a row of both
/// walls, and the body holds the ruled solid's volume.
#[test]
fn a_seam_that_turns_flat_is_two_edges_and_one_that_does_not_is_one() {
    let still = lofted(-135.0).expect("nothing turns");
    assert!(
        still.seam_edges[0]
            .iter()
            .flatten()
            .filter_map(Seam::own)
            .all(|run| !run.is_parted()),
        "one edge a seam: {:?}",
        still.seam_edges
    );
    holds(
        "no turn",
        &finished("no turn", &still),
        volume_below(-135.0, 1.0),
    );

    let turned = lofted(-30.0).expect("the walls lie flat where they turn");
    let body = finished("turned", &turned);
    assert_eq!(turned.one_wall_junctions, [], "each piece is a row of both");
    for (k, strut) in turned.seam_edges[0].iter().enumerate() {
        let want = turn_at(-30.0, k);
        let run = strut[0].own().expect("a strut");
        let pieces: Vec<EdgeKey> = run.pieces().collect();
        let [below, above] = pieces[..] else {
            panic!("two pieces: {run:?}")
        };
        assert_eq!(
            [below, above].map(|e| convexity(&body, e)),
            [Convexity::Convex, Convexity::Concave],
            "from the rectangle up"
        );
        let turns: Vec<_> = run.turns().collect();
        let [turn] = turns[..] else {
            panic!("one vertex between them: {run:?}")
        };
        assert_eq!(turn.to, Convexity::Concave, "what it turns to");
        let (_, at) = body
            .vertex_points()
            .find(|&(k, _)| k == turn.vertex)
            .expect("the turn is a vertex");
        let z = at.z;
        assert!((z - 10.0 * want).abs() < 1e-9, "at {z}, for {want}");
    }
    assert_eq!(
        topo::joinable_vertices(&body, geom_core::Band::linear(Tol::witness()).unwrap()).unwrap(),
        [],
        "no join removes the vertex"
    );
    holds("turned", &body, volume_below(-30.0, 1.0));
}

/// **What is read as flat is a body that does not cross itself**, on both
/// sides of where a turn leaves its strut's end (-36.75 degrees) and close
/// beside a pinch: the census passes each. Tier 3 would pass a fold as well
/// once it is cut
/// (`work/loftmatch/tier-3-passes-a-fold-once-its-edge-is-cut-there.md`),
/// so it is not asked.
#[test]
fn a_seam_parted_as_flat_is_on_no_crossed_body() {
    let tol = Tol::witness();
    let none = topo::ContactRecords::default();
    for (phase, parted_seams) in [
        (-45.0, 2),
        // Two of these turn so close to the circle that they are cut only
        // where the band is fine enough.
        (-36.8, if tol.eps() < 1e-7 { 4 } else { 2 }),
        (-36.7, 4),
        (-15.0, 4),
        (-0.01, 4),
        (105.0, 4),
        (135.0, 2),
    ] {
        let built = lofted(phase).unwrap_or_else(|e| panic!("{phase}: {e}"));
        let seams = built.seam_edges[0].iter().flatten().filter_map(Seam::own);
        assert_eq!(parted(seams), parted_seams, "{phase}");
        assert_eq!(
            topo::validate_pseudomanifold(&built.body, &none, tol),
            Ok(()),
            "{phase}"
        );
    }
}

/// **A straight-sided seam turns too, and is placed at an enclosure as at a
/// number.** A square whose corner at (2, 2) goes in to (0.8, 0.8) a unit
/// up: that corner's sides are `(−1.2h, 2 − 1.2h)` and `(1.2h − 2, 1.2h)`
/// at height `h`, one direction at `h = 5/6`, where the strut stands at
/// (1, 1). No other seam turns. Red at `Interval` if a place is sought on
/// coefficients of no width.
#[test]
fn a_squares_corner_that_goes_in_turns_at_every_scalar() {
    fn case<T: topo::AtRestPolicy + Decide + Bounds>() {
        let at = |x: f64, y: f64| Point2::new(T::from_f64(x), T::from_f64(y));
        let section = |corner: f64| {
            let points = [at(0.0, 0.0), at(2.0, 0.0), at(corner, corner), at(0.0, 2.0)];
            vec![ProfileLoop::polygon(points)]
        };
        let place = |z| SketchPlane::xy_at(Point3::new(T::zero(), T::zero(), T::from_f64(z)));
        let built = sweep::test_support::loft_body_construction::<T>(
            &[section(2.0), section(0.8)],
            &[place(0.0), place(1.0)],
            &LoftMatch::InOrder,
            1,
            Tol::witness(),
        )
        .expect("it builds");
        let turns: Vec<Vec<_>> = built.seam_edges[0]
            .iter()
            .map(|slabs| slabs[0].own().unwrap().turns().collect())
            .collect();
        assert_eq!(
            turns.iter().map(Vec::len).collect::<Vec<_>>(),
            [0, 0, 1, 0],
            "the corner's seam alone"
        );
        assert_eq!(turns[2][0].to, Convexity::Concave);
        let vertex = built.body.get_vertex(turns[2][0].vertex).unwrap();
        let p = built.body.get_point(vertex.point).unwrap();
        for (x, want) in [(p.x, 1.0), (p.y, 1.0), (p.z, 5.0 / 6.0)] {
            let (lo, hi) = x.ends().expect("it certifies").pair();
            assert!(
                (lo - want).abs() < 1e-12 && (hi - want).abs() < 1e-12,
                "{want} at [{lo}, {hi}]"
            );
        }
    }
    case::<f64>();
    case::<Interval>();
}

/// The square of side 2 under a triangle a unit up whose corner `p` takes
/// the square's first side, so that side's wall is a triangle that comes to
/// a point at `p`, and `leaves` is the way the triangle's side from `p`
/// runs.
fn square_to_corner(
    p: [f64; 2],
    leaves: [f64; 2],
    last: [f64; 2],
) -> Result<Lofted<f64>, LoftError> {
    let polygon = |points: &[[f64; 2]]| {
        let points = points.iter().map(|&[x, y]| Point2::new(x, y));
        vec![ProfileLoop::polygon(points)]
    };
    let square = [[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]];
    let head = [p, [p[0] + leaves[0], p[1] + leaves[1]], last];
    let ends: [(usize, &[usize]); 2] = [(4, &[0, 1, 2, 3]), (3, &[0, 0, 1, 2])];
    loft_body::<f64>(
        &[polygon(&square), polygon(&head)],
        &stacked_at(&[0.0, 1.0]),
        &vertex_struts(&[&ends]),
        1,
        Tol::witness(),
    )
}

/// **A strut beside a wall that comes to a point turns as any other.** The
/// pointed wall leaves its strut along the square's side `(2, 0)` at every
/// height, however short, and its neighbour's side blends from `(0, 2)` to
/// `leaves`. To `(1, −1)` they are one way at 2/3 of the height, so the
/// strut is two edges there; to `(0, −1)` the neighbour pinches at 2/3, and
/// to `(−1, −1)` it runs against the pointed wall there and folds, and both
/// refuse. The body's volume is its slices', whose area is quadratic in the
/// height.
#[test]
fn a_strut_to_a_walls_point_turns_flat_and_refuses_a_fold_and_a_pinch() {
    let built = square_to_corner([0.5, 1.0], [1.0, -1.0], [1.5, 2.0]).expect("it lies flat");
    let body = finished("a square to a triangle", &built);
    let turns: Vec<Vec<_>> = built.seam_edges[0]
        .iter()
        .map(|slabs| slabs[0].own().unwrap().turns().collect())
        .collect();
    assert_eq!(turns.iter().map(Vec::len).collect::<Vec<_>>(), [0, 1, 0, 0]);
    let vertex = body.get_vertex(turns[1][0].vertex).unwrap();
    let at = body.get_point(vertex.point).unwrap();
    let want = Point3::new(1.0, 2.0 / 3.0, 2.0 / 3.0);
    assert!((*at - want).norm() < 1e-9, "{at:?}");
    let area = |h: f64| {
        let foot = [[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]];
        let head = [[0.5, 1.0], [0.5, 1.0], [1.5, 0.0], [1.5, 2.0]];
        let at = |k: usize| {
            let (a, b): ([f64; 2], [f64; 2]) = (foot[k % 4], head[k % 4]);
            [0, 1].map(|i| a[i] + (b[i] - a[i]) * h)
        };
        let twice = |k: usize| at(k)[0] * at(k + 1)[1] - at(k + 1)[0] * at(k)[1];
        (0..4).map(twice).sum::<f64>() / 2.0
    };
    holds(
        "a square to a triangle",
        &body,
        (area(0.0) + 4.0 * area(0.5) + area(1.0)) / 6.0,
    );

    for (what, p, leaves, last, pinch) in [
        ("a pinch", [1.0, 1.5], [0.0, -1.0], [2.0, 2.0], true),
        ("a fold", [1.0, 1.5], [-1.0, -1.0], [2.0, 2.0], false),
    ] {
        let out = square_to_corner(p, leaves, last);
        let MatchError::WallsFold {
            sections,
            at,
            pinched,
            ..
        } = folds(out)
        else {
            unreachable!("`folds` answers that refusal alone")
        };
        assert_eq!((sections, pinched), ([0, 1], pinch), "{what}");
        assert!(
            matches!(at, WallsMeet::Strut { strut: 1 }),
            "{what}: {at:?}"
        );
    }
}

/// The pointed wall's neighbour leaves its point `by` below the way of the
/// pointed wall, whose side is `wide` long: the crease the strut's pieces
/// read, `None` for one that is open.
fn beside_a_point(wide: f64, by: f64) -> Result<Vec<Option<Convexity>>, LoftError> {
    use geom_brep::WedgeVerdict;
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let foot = [(0.0, 0.0), (wide, 0.0), (2.0, 2.0), (0.0, 2.0)];
    let head = [(0.5, 1.0), (1.5, 1.0 - by), (1.5, 2.0)];
    let ends: [(usize, &[usize]); 2] = [(4, &[0, 1, 2, 3]), (3, &[0, 0, 1, 2])];
    let built = loft_body::<f64>(
        &[vec![polygon(&foot)], vec![polygon(&head)]],
        &stacked_at(&[0.0, 1.0]),
        &vertex_struts(&[&ends]),
        1,
        Tol::witness(),
    )?;
    let run = built.seam_edges[0][1][0].own().unwrap();
    let read = |edge| match topo::edge_wedge(&built.body, edge, band) {
        Some(WedgeVerdict::Crease { convexity, .. }) => Some(convexity),
        Some(WedgeVerdict::InBand(_)) => None,
        other => panic!("{wide} {by:e}: {other:?}"),
    };
    Ok(run.pieces().map(read).collect())
}

/// **A turn that runs into a wall's point is cut wherever its last piece
/// is a crease, and claims none where it is not.** The neighbour's side
/// goes `by` below the pointed wall's way at the point, so the strut turns
/// some `by / 2` of its length short of it, and leans the other way by
/// about `by` from there on. Down to a thousand bands that is two edges.
/// Within a hundred the last piece is no decided crease, so the strut stays
/// whole with its class open, which DESIGN allows of a stretch that is not
/// decided. Where the side stops short of that way the strut is convex
/// whole.
#[test]
fn a_turn_beside_a_walls_point_is_cut_or_left_open() {
    let zero = geom_core::Band::linear(Tol::witness()).unwrap().zero();
    let read = |by: f64| beside_a_point(2.0, by).unwrap_or_else(|e| panic!("{by:e}: {e}"));
    let turned = [Some(Convexity::Convex), Some(Convexity::Concave)];
    for by in [1e-1, 2e-3, 1e-3f64.max(1e3 * zero), 1e3 * zero] {
        assert_eq!(read(by), turned, "{by:e} past the pointed wall's way");
    }
    for bands in [100.0, 30.0, 1.0, 0.3] {
        assert_eq!(read(bands * zero), [None], "{bands} bands past it");
    }
    for by in [0.0, -1e-3] {
        assert_eq!(read(by), [Some(Convexity::Convex)], "{by:e}");
    }
}

/// **A turn whose kind is not told stays whole only where all that is past
/// it is decided to lie within the band of the strut.** The neighbour's
/// side goes 50 bands below the pointed wall's way, so that wall, `wide` at
/// its foot, is some `25 · wide` bands wide at the turn and narrows from
/// there to its point. At a tenth of a band the strut is whole and open. At
/// a few bands neither whether the wall has a direction there nor whether
/// it keeps to the strut is decided, and the loft refuses as undecided.
#[test]
fn a_turn_that_is_not_told_stays_whole_within_the_band_alone() {
    let zero = geom_core::Band::linear(Tol::witness()).unwrap().zero();
    let by = 50.0 * zero;
    let read = beside_a_point(0.004, by).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(read, [None], "a tenth of a band wide");
    let read = beside_a_point(0.12, by);
    assert!(
        matches!(read, Err(LoftError::TurnUndecided { .. })),
        "three bands wide: {read:?}"
    );
}

/// **A fold and a pinch refuse, naming the sides that run apart, and the
/// match that they offer builds.** Neither shows a sample number, and
/// neither blames the kernel.
#[test]
fn a_fold_and_a_pinch_refuse_and_offer_a_match_that_builds() {
    for (phase, pinch) in [
        (0.0, true),
        (90.0, true),
        (15.0, false),
        (45.0, false),
        (75.0, false),
    ] {
        let refusal = folds(lofted(phase));
        let MatchError::WallsFold {
            sections: [0, 1],
            loop_index: 0,
            at: WallsMeet::Strut { .. },
            pinched,
            opposed: Some(_),
            join: Some(to),
        } = refusal
        else {
            panic!("{phase}: {refusal:?}")
        };
        assert_eq!(pinched, pinch, "{phase}");
        let text = refusal.to_string();
        for not in ["sample", "kernel", "classify"] {
            assert!(!text.contains(not), "{phase}: {text}");
        }
        for said in ["section 1", "section 2", "runs opposite to", "Recourse: "] {
            assert!(text.contains(said), "{phase}: {text}");
        }
        let struts = (0..4)
            .map(|k| Strut {
                loop_index: 0,
                ends: vec![StrutEnd::Vertex(k), StrutEnd::Vertex((k + to) % 4)],
            })
            .collect();
        let (sections, places) = rectangle_to_split_circle(phase);
        let offered = LoftMatch::Struts(struts);
        loft_body::<f64>(&sections, &places, &offered, 1, Tol::witness())
            .unwrap_or_else(|e| panic!("{phase}: the match it offers builds: {e}"));
    }
}

/// **A body with turned seams is cut like any other**: a plane between the
/// turns, one over them and one through a corner's strut each part it
/// into pieces that hold its volume, and a turn that a cut leaves is still
/// a vertex.
#[test]
fn a_body_with_a_turned_seam_is_cut_and_measured() {
    let tol = Tol::witness();
    let body = finished("turned", &lofted(-30.0).expect("it builds"));
    let far = 60.0;
    let brick = |x: (f64, f64), z: (f64, f64)| {
        let b = topo::test_support::brick::<f64>(x, (-far, far), z, tol);
        topo::test_support::finished("a brick", b, tol)
    };
    let built = |what: &str, r: Result<BooleanResult<f64>, topo::BooleanError>| match r {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("{what}: {other:?}"),
    };
    let whole = volume_below(-30.0, 1.0);
    for h in [0.9, 0.97] {
        let over = brick((-far, far), (10.0 * h, far));
        let below = built("below", topo::subtract(&body, &over, tol));
        let above = built("above", topo::intersect(&body, &over, tol));
        holds("below", &below, volume_below(-30.0, h));
        holds("above", &above, whole - volume_below(-30.0, h));
    }
    let half = brick((3.0, far), (-far, far));
    let (left, right) = (
        built("left", topo::subtract(&body, &half, tol)),
        built("right", topo::intersect(&body, &half, tol)),
    );
    let volume = |b: &AtRestBody<f64>| {
        let resolution = topo::test_support::pinned_resolution(tol);
        topo::mass_properties(b, tol, resolution).unwrap().enclosure
    };
    let (l, r) = (volume(&left), volume(&right));
    assert!(
        (l.volume + r.volume - whole).abs() <= l.volume_pad + r.volume_pad + 1e-7 * whole,
        "{l:?} and {r:?} against {whole}"
    );
}

/// A straight-sided loft with one corner that goes from out to in, half way up.
fn kinked() -> Lofted<f64> {
    let section = |out: f64| {
        vec![polygon(&[
            (-1.0, -1.0),
            (0.0, -1.0 - out),
            (1.0, -1.0),
            (1.0, 1.0),
            (-1.0, 1.0),
        ])]
    };
    loft_body::<f64>(
        &[section(0.3), section(-0.3)],
        &stacked_at(&[0.0, 2.0]),
        &LoftMatch::InOrder,
        1,
        Tol::witness(),
    )
    .expect("it builds")
}

/// **A cut across a turned seam is undone by a union**, and the turns stay
/// vertices: the pieces of one iso curve on the two sides of a turn are two
/// edges, though the walls touch where they meet. The loft is straight-sided,
/// and its one corner goes from out to in.
#[test]
fn a_body_with_a_turned_seam_is_cut_and_united() {
    let tol = Tol::witness();
    let far = 60.0;
    let count = |b: &AtRestBody<f64>| (b.faces().count(), b.edges().count(), b.vertices().count());
    let whole = finished("kinked", &kinked());
    let tool = topo::test_support::brick::<f64>((-far, far), (-far, far), (-far, 0.5), tol);
    let tool = topo::test_support::finished("a brick", tool, tol);
    let built = |r: Result<BooleanResult<f64>, topo::BooleanError>| match r {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("kinked: {other:?}"),
    };
    let above = built(topo::subtract(&whole, &tool, tol));
    let below = built(topo::intersect(&whole, &tool, tol));
    let united = built(topo::union(&above, &below, tol));
    assert_eq!(count(&united), count(&whole));
    holds("united", &united, 8.0);
}

/// **A fillet of one piece refuses, typed, and names no defect**: its band
/// would stop at the turn, where the crease closes.
#[test]
fn a_fillet_of_one_piece_of_a_turned_seam_refuses_typed() {
    let tol = Tol::witness();
    let loft = lofted(-30.0).expect("it builds");
    let body = finished("turned", &loft);
    let run = loft.seam_edges[0][0][0].own().unwrap();
    for piece in run.pieces() {
        let error = sweep::blend::fillet_edges(&body, &[piece], 0.2, tol)
            .map(|_| ())
            .expect_err("no arm runs beside a spline wall");
        let text = error.to_string();
        assert!(!text.contains("defect"), "{text}");
    }
}

fn circle(n: u32, start: f64) -> ProfileLoop<f64> {
    let step = core::f64::consts::TAU / f64::from(n);
    bulge_loop(
        (0..n)
            .map(|k| {
                let a = start + step * f64::from(k);
                (Point2::new(a.cos(), a.sin()), (step / 4.0).tan())
            })
            .collect(),
    )
}

fn polygon(points: &[(f64, f64)]) -> ProfileLoop<f64> {
    bulge_loop(
        points
            .iter()
            .map(|&(x, y)| (Point2::new(x, y), 0.0))
            .collect(),
    )
}

fn hexagon(r: f64, start: f64) -> ProfileLoop<f64> {
    let at = |k: u32| start + core::f64::consts::FRAC_PI_3 * f64::from(k);
    let points: Vec<_> = (0..6).map(|k| (r * at(k).cos(), r * at(k).sin())).collect();
    polygon(&points)
}

/// The square of side 2 with a point added in the middle of two sides.
fn square_of_six() -> ProfileLoop<f64> {
    polygon(&[
        (-1.0, -1.0),
        (0.0, -1.0),
        (1.0, -1.0),
        (1.0, 1.0),
        (0.0, 1.0),
        (-1.0, 1.0),
    ])
}

/// Three sections in every order.
const ORDERS: [[usize; 3]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];

/// Three sections a unit apart, matched in order.
fn three(sections: [ProfileLoop<f64>; 3], v_degree: usize) -> Result<Lofted<f64>, LoftError> {
    let sections: Vec<Section> = sections.into_iter().map(|s| vec![s]).collect();
    let places = stacked_at(&[0.0, 1.0, 2.0]);
    loft_body::<f64>(
        &sections,
        &places,
        &LoftMatch::InOrder,
        v_degree,
        Tol::witness(),
    )
}

fn parted<'a>(runs: impl IntoIterator<Item = &'a EdgeRun>) -> usize {
    runs.into_iter().filter(|run| run.is_parted()).count()
}

/// **A circle, a hexagon and a square**, all started at -135 degrees. At
/// v-degree 1 no seam turns: the edges that do are sides of the hexagon,
/// where the slab below meets the slab above. A ring's rim is a row of
/// both slabs' walls and ends where they turn as a seam does, at a vertex
/// of the ring's own two pieces: the struts on either side of it still end
/// at the hexagon's corners. In every other order, and at the smaller hexagon, the loft builds too.
#[test]
fn an_interior_sections_sides_turn_between_the_slabs() {
    let start = -0.75 * core::f64::consts::PI;
    let built = three([circle(6, start), hexagon(1.0, start), square_of_six()], 1)
        .expect("circle, hexagon, square");
    assert_eq!(
        parted(built.seam_edges[0].iter().flatten().filter_map(Seam::own)),
        0,
        "no seam turns"
    );
    let rims = |section: usize| {
        parted(
            built.rim_edges[0]
                .iter()
                .flatten()
                .filter_map(|r| r[section].as_ref()),
        )
    };
    assert_eq!(
        [rims(0), rims(1), rims(2)],
        [0, 4, 0],
        "four sides of the hexagon do"
    );
    let body = finished("circle, hexagon, square", &built);
    let ends_at = |v| {
        let ends = |edge| body.edge_vertices(edge).unwrap();
        body.edges()
            .filter(|&(edge, _)| ends(edge).0 == v || ends(edge).1 == v)
            .count()
    };
    let ring = |k: usize| built.rim_edges[0][k][0][1].as_ref().unwrap();
    for turn in (0..6).flat_map(|k| ring(k).turns()) {
        assert_eq!(ends_at(turn.vertex), 2, "the ring alone meets a turn");
    }
    for corner in (0..6).map(|k| body.edge_vertices(ring(k).first()).unwrap().0) {
        assert_eq!(ends_at(corner), 4, "two struts and two sides at a corner");
    }

    for r in [0.7, 1.0] {
        let shapes = || [circle(6, start), hexagon(r, start), square_of_six()];
        for order in ORDERS {
            let sections = order.map(|k: usize| shapes()[k].clone());
            let out = three(sections, 1);
            assert!(out.is_ok(), "hexagon {r}, order {order:?}: {:?}", out.err());
        }
    }
}

/// **A seam that turns twice is three edges**: square, circle and hexagon
/// at v-degree 2, whose walls are flat once at the circle's own smooth
/// joint and once past it.
#[test]
fn a_seam_that_turns_twice_is_three_edges() {
    let start = -0.75 * core::f64::consts::PI;
    let built = three([square_of_six(), circle(6, start), hexagon(1.0, start)], 2)
        .expect("square, circle, hexagon");
    let body = finished("square, circle, hexagon", &built);
    let run = built.seam_edges[0][0][0].own().unwrap();
    let ways: Vec<Convexity> = run.pieces().map(|e| convexity(&body, e)).collect();
    use Convexity::{Concave, Convex};
    assert_eq!(ways, [Convex, Concave, Convex]);
    assert_eq!(
        run.turns().map(|t| t.to).collect::<Vec<_>>(),
        [Concave, Convex]
    );
}

/// **A crease that touches flat and comes back to its own side has not
/// changed, and gets no vertex.** Square, circle, square at v-degree 2:
/// every seam is flat at the circle's own joint alone, and convex on both
/// sides of it. Tier 3 still refuses the edge, whole
/// (`work/embedsmooth/a-margin-that-dips-into-the-band-between-an-edges-ends-is-refused-though-it-is-a-crease.md`).
#[test]
fn a_crease_that_touches_flat_gets_no_vertex() {
    let start = -0.75 * core::f64::consts::PI;
    let square = || polygon(&[(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]);
    let sections = || [square(), circle(4, start), square()].map(|s| vec![s]);
    let built = sweep::test_support::loft_body_construction::<f64>(
        &sections(),
        &stacked_at(&[0.0, 1.0, 2.0]),
        &LoftMatch::InOrder,
        2,
        Tol::witness(),
    )
    .expect("the walls build");
    assert_eq!(
        parted(built.seam_edges[0].iter().flatten().filter_map(Seam::own)),
        0,
        "no seam is parted"
    );
    let Err(LoftError::NotFinished { findings }) = three([square(), circle(4, start), square()], 2)
    else {
        panic!("tier 3 reads the touch as mixed")
    };
    assert!(
        findings.as_slice().iter().all(|f| matches!(
            f,
            topo::ValidationError::MixedDihedral {
                stations: MixedStations::Class { .. },
                ..
            }
        )),
        "{findings:?}"
    );
}

/// The oblong, the square turned 80 degrees over it, and the loft between them
/// of [`a_slanted_strut_of_a_list_turns`].
fn slanted() -> ([[(f64, f64); 4]; 2], Lofted<f64>) {
    use core::f64::consts::FRAC_PI_4;
    let way = |a: f64, r: f64| (r * a.cos(), r * a.sin());
    let turned = |k: u32| {
        way(
            80.0_f64.to_radians() + FRAC_PI_4 * f64::from(2 * k + 5),
            1.0,
        )
    };
    let below = [(-1.5, -1.0), (1.5, -1.0), (1.5, 1.0), (-1.5, 1.0)];
    let above = [turned(0), turned(1), turned(2), turned(3)];
    let half = |side| StrutEnd::Within {
        side,
        fraction: 0.5,
    };
    let ends = [
        [StrutEnd::Vertex(0), StrutEnd::Vertex(0)],
        [half(0), StrutEnd::Vertex(1)],
        [StrutEnd::Vertex(1), half(1)],
        [StrutEnd::Vertex(2), StrutEnd::Vertex(2)],
        [StrutEnd::Vertex(3), StrutEnd::Vertex(3)],
    ];
    let struts = ends.map(|ends| Strut {
        loop_index: 0,
        ends: ends.to_vec(),
    });
    let sections = [below, above].map(|points| vec![polygon(&points)]);
    let places = [0.0, 2.0].map(|z| SketchPlane::xy_at(Point3::new(0.0, 0.0, z)));
    let matching = LoftMatch::Struts(struts.to_vec());
    let built = loft_body::<f64>(&sections, &places, &matching, 1, Tol::witness())
        .expect("its walls lie flat where they turn");
    ([below, above], built)
}

/// **A strut that ends part way along a side turns as one at two vertices
/// does.** A square turned 80 degrees over an oblong, with a strut from the
/// middle of the oblong's first side to the square's second corner, and one
/// from the oblong's second corner to the middle of the side that leaves
/// it. One side of each of those struts is straight, where the walls start
/// flat, and the other corner is past a quarter turn from it. Each turns
/// once, where the ways its two walls leave it are parallel, and the body
/// holds the volume its slices have.
#[test]
fn a_slanted_strut_of_a_list_turns() {
    let ([below, above], built) = slanted();
    let body = finished("a turned square over an oblong", &built);

    let mid = |a: (f64, f64), b: (f64, f64)| (0.5 * (a.0 + b.0), 0.5 * (a.1 + b.1));
    let rings = [
        [
            below[0],
            mid(below[0], below[1]),
            below[1],
            below[2],
            below[3],
        ],
        [
            above[0],
            above[1],
            mid(above[1], above[2]),
            above[2],
            above[3],
        ],
    ];
    let slice = |h: f64| -> Vec<(f64, f64)> {
        let blend = |a: f64, b: f64| (1.0 - h) * a + h * b;
        (rings[0].iter().zip(rings[1]))
            .map(|(a, b)| (blend(a.0, b.0), blend(a.1, b.1)))
            .collect()
    };
    // Twice the area of the triangle at corner `k` of a slice.
    let corner = |k: usize, h: f64| {
        let ring = slice(h);
        let (p, q, r) = (ring[(k + 4) % 5], ring[k], ring[(k + 1) % 5]);
        (q.0 - p.0) * (r.1 - q.1) - (q.1 - p.1) * (r.0 - q.0)
    };
    let area = |h: f64| -> f64 {
        let ring = slice(h);
        (0..5)
            .map(|k| (ring[k], ring[(k + 1) % 5]))
            .map(|(p, q)| 0.5 * (p.0 * q.1 - q.0 * p.1))
            .sum()
    };
    // The area of a slice is a quadratic in its height.
    let volume = 2.0 * (area(0.0) + 4.0 * area(0.5) + area(1.0)) / 6.0;
    holds("a turned square over an oblong", &body, volume);

    for (k, seams) in built.seam_edges[0].iter().enumerate() {
        let run = seams[0].own().expect("a strut");
        let ways: Vec<Convexity> = run.pieces().map(|e| convexity(&body, e)).collect();
        let want: &[Convexity] = match k {
            1 => &[Convexity::Concave, Convexity::Convex],
            2 => &[Convexity::Convex, Convexity::Concave],
            _ => &[Convexity::Convex],
        };
        assert_eq!(ways, want, "strut {k}");
        for turn in run.turns() {
            let h = stands(&body, turn.vertex).z / 2.0;
            assert!(corner(k, h).abs() < 1e-9, "strut {k} turns at {h}");
        }
    }
}

/// **A wrapped loft's seams never turn, and its interior sections' sides
/// do.** Three circles, the middle one and the last aside from the first by
/// a diagonal step. Every section faces one way along a strut, so its two
/// walls leave it the same two ways all the way up. But the middle
/// circle's side leans one way below and is upright above: it is convex
/// ahead of the step, concave behind it, and flat square to it, in the
/// middle of two of its quarters.
#[test]
fn a_wrapped_lofts_interior_sides_turn_and_its_seams_do_not() {
    let tol = Tol::witness();
    let round = || vec![circle(4, 0.0)];
    let step = 0.4 * core::f64::consts::FRAC_1_SQRT_2;
    let places = [(0.0, 0.0), (step, 1.0), (step, 2.0)]
        .map(|(aside, z)| SketchPlane::xy_at(Point3::new(aside, aside, z)));
    let sections = [round(), round(), round()];
    let built =
        loft_body::<f64>(&sections, &places, &LoftMatch::Wrap, 1, tol).expect("three circles wrap");
    let body = finished("three circles wrapped", &built);
    let struts = built.seam_edges[0].iter().flatten();
    let joints = built.joint_edges[0].iter().flatten().flatten();
    assert_eq!(parted(struts.chain(joints).filter_map(Seam::own)), 0);
    let rims = |section: usize| {
        let rims = built.rim_edges[0].iter().flatten();
        rims.filter_map(move |rim| rim[section].as_ref())
    };
    assert_eq!([0, 1, 2].map(|i| parted(rims(i))), [0, 2, 0]);
    for turn in rims(1).flat_map(EdgeRun::turns) {
        let at = stands(&body, turn.vertex);
        let along = (at.x - step) + (at.y - step);
        assert!(along.abs() < 1e-9, "square to the step: {at:?}");
    }
    // An arc rim is held on one wall, and so is each piece of one.
    let pieces: Vec<EdgeKey> = rims(1).flat_map(EdgeRun::pieces).collect();
    assert_eq!(pieces.len(), 6, "four rims, two of them in two");
    let want: Vec<_> = (pieces.iter())
        .map(|&piece| (piece, sweep::OneWall::ArcRim))
        .collect();
    let mut held = built.one_wall_junctions.clone();
    held.sort_by_key(|(edge, _)| pieces.iter().position(|piece| piece == edge));
    assert_eq!(held, want);
    // Every slice is the unit circle moved aside.
    holds("three circles wrapped", &body, 2.0 * core::f64::consts::PI);
}

/// The embedding question, asked of a whole body.
fn question(what: &str, loft: &Lofted<f64>) -> Embedding {
    let tol = Tol::witness();
    let body = finished(what, loft);
    embedded(
        &topo::geometric(&*body, tol).unwrap(),
        body.faces().map(|(face, _)| face).collect(),
        geom_core::Band::linear(tol).unwrap(),
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        },
    )
    .verdict
}

/// How many of a loft's seams are cut where they turn.
fn turned_seams(loft: &Lofted<f64>) -> usize {
    parted(loft.seam_edges[0].iter().flatten().filter_map(Seam::own))
}

/// The square of side 2 going up a unit to a dart, by the way of `corners`, the
/// place on its diagonal of its last corner in each section. A section is a
/// simple outline at every height: the corner is on the diagonal, off the
/// other three.
fn dart(corners: &[f64], v_degree: usize) -> Lofted<f64> {
    let sections: Vec<Section> = corners
        .iter()
        .map(|&c| vec![polygon(&[(0.0, 0.0), (2.0, 0.0), (c, c), (0.0, 2.0)])])
        .collect();
    let up = |k: usize| k as f64 / (corners.len() - 1) as f64;
    let heights: Vec<f64> = (0..corners.len()).map(up).collect();
    loft_body::<f64>(
        &sections,
        &stacked_at(&heights),
        &LoftMatch::InOrder,
        v_degree,
        Tol::witness(),
    )
    .expect("the dart lofts")
}

/// **A loft is embedded where its seam turns**, the least body of it: a square
/// that goes up to a dart. The two walls at the corner lie flat against each
/// other at 5/6 of the height, where the strut is cut.
///
/// Red if the walls are read apart across one of the strut's two pieces alone.
#[test]
fn a_square_lofted_to_a_dart_is_embedded() {
    let loft = dart(&[2.0, 0.8], 1);
    assert_eq!(turned_seams(&loft), 1);
    assert_eq!(question("a dart", &loft), Embedding::Embedded);
}

/// **So are the other lofts here whose seams turn**: a strut that bends, one
/// from part way along a side, one half way up, and those of curved walls.
#[test]
fn lofts_whose_seams_turn_are_embedded() {
    let mut lofts = vec![
        ("a dart up a bent strut", dart(&[2.0, 1.1, 0.8], 2), 1),
        ("a turned square over an oblong", slanted().1, 2),
        ("kinked", kinked(), 1),
    ];
    for (phase, turned) in [(-45.0, 2), (-30.0, 4)] {
        lofts.push(("a rectangle to a circle", lofted(phase).unwrap(), turned));
    }
    for (what, loft, turned) in lofts {
        assert_eq!(turned_seams(&loft), turned, "{what}");
        assert_eq!(question(what, &loft), Embedding::Embedded, "{what}");
    }
}

/// How many sides of its middle section a loft of three cuts where they turn, by
/// the rims of its one loop.
fn turned_sides(rims: &Vec<Vec<Vec<Option<EdgeRun>>>>) -> usize {
    parted(rims.iter().flatten().filter_map(|r| r[1].as_ref()))
}

/// **So is a loft whose middle section's sides turn between the slabs**: a
/// circle, a hexagon and a square in every order, of which seven have sides that
/// do. Such a side is two edges on one line, whose direction no `f64` vector holds
/// but where it runs along an axis.
///
/// Red if the two are one line only where their directions are one value.
#[test]
fn a_loft_whose_middle_sides_turn_is_embedded() {
    let start = -0.75 * core::f64::consts::PI;
    let mut turned = Vec::new();
    for r in [0.7, 1.0] {
        let shapes = [circle(6, start), hexagon(r, start), square_of_six()];
        for order in ORDERS {
            let loft = three(order.map(|k| shapes[k].clone()), 1).expect("it builds");
            turned.push(turned_sides(&loft.rim_edges[0]));
            let what = format!("hexagon {r}, order {order:?}");
            assert_eq!(question(&what, &loft), Embedding::Embedded, "{what}");
        }
    }
    assert_eq!(turned, [0, 0, 4, 0, 4, 0, 4, 0, 6, 0, 6, 4]);
}

/// **And one whose middle section is the end ones turned**, at `f64` and at
/// `Interval`, where every direction is a bracket: a square, one a little larger
/// turned by 0.2, and the first again.
///
/// Red as the row above.
#[test]
fn a_loft_that_twists_and_comes_back_is_embedded() {
    fn asked<T: topo::AtRestPolicy + Decide + Bounds + CertifiedBounds>() {
        let tol = Tol::witness();
        let square = |r: f64, by: f64| {
            let corner = |k: f64| {
                let (sin, cos) = (by + (k - 1.5) * core::f64::consts::FRAC_PI_2).sin_cos();
                Point2::new(T::from_f64(r * cos), T::from_f64(r * sin))
            };
            vec![ProfileLoop::polygon([0.0, 1.0, 2.0, 3.0].map(corner))]
        };
        let end = core::f64::consts::SQRT_2;
        let place = |z| SketchPlane::xy_at(Point3::new(T::zero(), T::zero(), T::from_f64(z)));
        let loft = sweep::test_support::loft_body_construction::<T>(
            &[square(end, 0.0), square(1.2, 0.2), square(end, 0.0)],
            &[0.0, 1.0, 2.0].map(place),
            &LoftMatch::InOrder,
            1,
            tol,
        )
        .expect("it builds");
        assert_eq!(turned_sides(&loft.rim_edges[0]), 4);
        let report = embedded(
            &topo::geometric(&loft.body, tol).unwrap(),
            loft.body.faces().map(|(face, _)| face).collect(),
            geom_core::Band::linear(tol).unwrap(),
            Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 65_536,
            },
        );
        assert_eq!(report.verdict, Embedding::Embedded);
    }
    asked::<f64>();
    asked::<Interval>();
}
