//! **A vertex past the count's turn is not read** ([`Waiting`]): point
//! containment's rays through a brick whose top cap's height is a box.

use super::*;
use crate::construction::FaceSurface;
use crate::test_support_fixtures::{FaceGeometry, brick, prism_ops};
use geom_core::k_stats::Bracket;
use geom_core::{Interval, ParamSymbol, Sym, SymBudget, SymRules, Tol};

type Boxed = Sym<Interval>;

/// The rotation of rows a brick is turned by.
type Turn = [[f64; 3]; 3];

fn turned(turn: Turn, p: [f64; 3]) -> [f64; 3] {
    turn.map(|r| r[0] * p[0] + r[1] * p[1] + r[2] * p[2])
}

/// The brick over `[0, 1] × [0, 1] × [0, top]`, turned.
fn turned_brick<T: Decide + crate::props::AtRestPolicy>(top: T, turn: Turn, tol: Tol) -> Body<T> {
    const SQUARE: [(f64, f64); 4] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let vector = |v: Vec3<f64>| {
        let [x, y, z] = turned(turn, [v.x, v.y, v.z]).map(T::from_f64);
        Vec3::new(x, y, z)
    };
    let twin = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
    let mut body = Body::<T>::new();
    prism_ops(
        &mut body,
        &SQUARE,
        (0.0, 1.0),
        |x, y, z| {
            let foot = turned(turn, [x, y, 0.0]);
            let [x, y, z] = core::array::from_fn(|k| {
                let foot = T::from_f64(foot[k]);
                if z == 1.0 {
                    foot + T::from_f64(turn[k][2]) * top
                } else {
                    foot
                }
            });
            Point3::new(x, y, z)
        },
        FaceGeometry::Declined,
        tol,
    );
    for (face, _) in twin.faces() {
        let Surface::Plane { frame, .. } = *twin.proven_face(face).expect_described() else {
            panic!("a brick's face is planar");
        };
        let corner = body.proven_face(face).edges()[0].ends[0];
        let origin = *body
            .get_vertex(corner)
            .and_then(|v| body.get_point(v.point))
            .expect("the turned brick shares the twin's keys");
        let frame = geom::Frame::new(origin, vector(frame.axis()), vector(frame.u_ref()));
        body.set_face_surface(
            face,
            FaceSurface::New {
                surface: Surface::Plane { frame },
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .expect("the face takes its plane");
    }
    body
}

/// Runs `read` on the turned brick, its top over `1 ± half`.
fn over<R>(half: f64, turn: Turn, read: impl FnOnce(&Body<Boxed>, Band) -> R) -> R {
    let tol = Tol::witness();
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
        let (lo, hi) = (1.0 - half, 1.0 + half);
        let top = Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id("turned_brick_top")),
            Interval::from_bounds(lo, hi),
            lo,
            hi,
        );
        read(
            &turned_brick(top, turn, tol),
            Band::linear(tol).expect("the witness band"),
        )
    })
    .0
}

/// What one of point containment's rays reads and leaves on the record.
struct Read {
    side: Result<Option<Strict>, String>,
    left: Vec<geom_core::Predicate>,
    /// The vertices undecided against it, every place it passes read.
    undecided: usize,
}

/// The ray from `q` along `d` through `body` ([`cast_ray`]).
fn ray<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    (q, d): ([f64; 3], [f64; 3]),
    band: Band,
) -> Read {
    let [x, y, z] = q.map(T::from_f64);
    let q = Point3::new(x, y, z);
    let [x, y, z] = d.map(T::from_f64);
    let d = UnitVec3::squared(Vec3::new(x, y, z));
    let sel = SolidFaces::of_body(body).expect("the faces select");
    let geos: Vec<_> = sel
        .faces()
        .iter()
        .map(|&f| (f, face_geo(body, f, &sel.charts, band).expect("a plane")))
        .collect();
    let ball = selection_ball(body, sel.faces(), q, band).expect("a ball");
    let escalated = |frame: Bracket| -> Vec<_> {
        let log = frame.finish();
        log.escalations
            .iter()
            .filter_map(|e| e.source.predicate)
            .collect()
    };
    let frame = Bracket::open();
    let side = cast_ray(body, &RayFaces::every(&geos), ball, d, band).map_err(|f| format!("{f:?}"));
    let left = escalated(frame);
    let undecided = ray_crossings(
        body,
        &RayFaces::every(&geos),
        (ball, d, T::zero()),
        band,
        SCHEDULE_ROWS,
    )
    .map_or(0, |mut crossings| {
        let frame = Bracket::open();
        let _ = crossings.read_every_place(|at, place| place.read(at, SCHEDULE_ROWS, band));
        escalated(frame)
            .iter()
            .filter(|&&p| p == SolidPointRead::Vertex.erased())
            .count()
    });
    Read {
        side,
        left,
        undecided,
    }
}

/// `q`'s side of `body`, and the record the question left.
fn asked<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    q: [f64; 3],
    band: Band,
) -> (
    Result<SolidContainment, String>,
    geom_core::k_stats::Recorded,
) {
    let sel = SolidFaces::of_body(body).expect("the faces select");
    let [x, y, z] = q.map(T::from_f64);
    let frame = Bracket::open();
    let side = point_in_solid_faces(&sel, Point3::new(x, y, z), band, Tol::witness());
    (side.map_err(|e| format!("{e:?}")), frame.finish())
}

/// **A vertex undecided over a leaf, past where the ray's count turns, is
/// on no record** (ERROR-DESIGN E6). A brick turned so that its diagonal
/// lies along the schedule's first ray, which enters it definitely and
/// leaves 14ε beside the far corner: at the witness the corner is clear of
/// the ray, and over the leaf, whose top lies within 5ε, undecided. The
/// count turned at the entry, so the point is `Out` on that ray, and the
/// leaf's record is the witness's, verdict for verdict.
///
/// The ray leaves on the side of the corner where it passes no edge in
/// band, whose gap is another reading's to record. Red where every waiting
/// place is read whatever the count reaches: the leaf then holds the
/// corner's escalation beside the answer.
#[test]
fn a_vertex_undecided_past_the_counts_turn_leaves_the_witness_record() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = band.zero();
    // The diagonal, and an orthonormal frame about it.
    let k = Vec3::new(1.0, 1.2, 0.9).normalize();
    let u = Vec3::new(1.0, 0.0, 0.0).cross(k).normalize();
    let w = k.cross(u);
    let turn = [[k.x, k.y, k.z], [u.x, u.y, u.z], [w.x, w.y, w.z]];
    let (sin, cos) = (7.0 * core::f64::consts::FRAC_PI_6).sin_cos();
    let q = Vec3::new(1.0, 1.0, 1.0) + (u * cos + w * sin) * (14.0 * eps) - k * 3.0;
    let q = turned(turn, [q.x, q.y, q.z]);
    let ahead = (q, [1.0, 0.0, 0.0]);

    let witness = turned_brick(1.0, turn, tol);
    let read = ray(&witness, ahead, band);
    assert_eq!((read.side, read.undecided), (Ok(Some(Strict::Out)), 0));
    let (side, record) = asked(&witness, q, band);
    assert_eq!(side, Ok(SolidContainment::Out));

    over(5.0 * eps, turn, |leaf, band| {
        let read = ray(leaf, ahead, band);
        assert!(read.undecided > 0, "the leaf leaves the corner undecided");
        assert_eq!((read.side, read.left), (Ok(Some(Strict::Out)), vec![]));
        assert_eq!(asked(leaf, q, band), (side, record));
    });
}

#[path = "waiting_rows/on_demand_against_first_rows.rs"]
mod on_demand_against_first;

/// The unit brick turned, and rays into its corner at the origin: each a
/// direction with a turn of its own, and the brick's edge along `x`.
fn into_a_corner(mut ask: impl FnMut(&Body<f64>, Turn, Vec3<f64>, Band)) {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let k = Vec3::new(0.3, -0.5, 0.8).normalize();
    let u = Vec3::new(1.0, 0.0, 0.0).cross(k).normalize();
    let w = k.cross(u);
    let turn = [[k.x, u.x, w.x], [k.y, u.y, w.y], [k.z, u.z, w.z]];
    let body = turned_brick(1.0, turn, tol);
    for (x, y, z) in [
        (1.0, 1.2, 0.9),
        (0.5, 1.0, 1.1),
        (0.4, 0.7, 1.3),
        (1.0, 0.4, 0.6),
    ] {
        ask(&body, turn, Vec3::new(x, y, z).normalize(), band);
    }
}

/// The ray through `through` along `d`, from `back` before it.
fn cast_at(
    body: &Body<f64>,
    turn: Turn,
    (through, d, back): (Vec3<f64>, Vec3<f64>, f64),
    band: Band,
) -> Read {
    let q = through - d * back;
    let ray_of = (turned(turn, [q.x, q.y, q.z]), turned(turn, [d.x, d.y, d.z]));
    ray(body, ray_of, band)
}

/// **A corner in band of the ray, before its count turns, sets it aside on
/// that corner's distance**: 5ε off the brick's near corner, any way round.
/// Red where a vertex undecided against the ray is read as clear of it.
#[test]
fn a_corner_in_band_before_the_turn_sets_the_ray_aside_on_its_distance() {
    into_a_corner(|body, turn, d, band| {
        let u = d.cross(Vec3::new(1.0, 0.0, 0.0)).normalize();
        let w = d.cross(u);
        for k in 0..8 {
            let (s, c) = (f64::from(k) * core::f64::consts::FRAC_PI_4 + 0.2).sin_cos();
            let through = (u * c + w * s) * (5.0 * band.zero());
            let read = cast_at(body, turn, (through, d, 1.0), band);
            let why = read.side.unwrap_err();
            assert!(why.contains("SolidPointRead::Vertex"), "{d:?} {k}: {why}");
        }
    });
}

/// **A ray within the band of an edge, and of its end along it, grazes
/// though it is clear of the vertex there**: 9ε off the edge, 9ε along it
/// from the corner, so 12.7ε off the corner. Red where such a place is read
/// as clear.
#[test]
fn a_ray_in_band_of_an_edges_end_and_clear_of_its_vertex_grazes() {
    let along = Vec3::new(1.0, 0.0, 0.0);
    into_a_corner(|body, turn, d, band| {
        for side in [1.0, -1.0] {
            let off = d.cross(along).normalize() * side;
            let through = (along + off) * (9.0 * band.zero());
            let read = cast_at(body, turn, (through, d, 1.0), band);
            assert_eq!(read.undecided, 0, "clear of every vertex");
            assert_eq!(read.side, Err("Graze".to_owned()), "{d:?} {side}");
        }
    });
}

/// **An edge the ray passes within the band of its start is met, and the
/// ray set aside**, though the start is clear of the edge: 9ε before where
/// it passes the edge 9ε off, outside the brick. The ray misses both the
/// edge's faces, so an edge read as behind the start leaves a ray that
/// crosses nothing, which is an answer. Red where one not shown ahead is
/// dropped.
#[test]
fn an_edge_passed_within_the_band_of_the_start_sets_the_ray_aside() {
    into_a_corner(|body, turn, d, band| {
        // Across the edge along `x`, and out of the brick on both its sides.
        let d = Vec3::new(d.x, d.y, -d.z).normalize();
        let off = d.cross(Vec3::new(1.0, 0.0, 0.0)).normalize();
        let off = if off.y + off.z < 0.0 { off } else { off * -1.0 };
        let eps = band.zero();
        let through = Vec3::new(0.5, 0.0, 0.0) + off * (9.0 * eps);
        let read = cast_at(body, turn, (through, d, 9.0 * eps), band);
        let why = read.side.unwrap_err();
        assert!(why.contains("SolidPointRead::Advance"), "{d:?}: {why}");
    });
}

/// **An edge the ray passes beyond one of its ends is not asked its gap**:
/// a brick whose top lies within 0.05, and a ray through the line of the
/// top's edge along `x` half a metre past that edge's end. The two lines'
/// gap reaches from zero to past the band over the box, and the place
/// passed lies past the end at every member, so the ray misses the brick
/// and nothing is left undecided.
///
/// Red where the gap is asked before the span: the answer then keeps the
/// gap's escalation (`SolidPointRead::Edge`).
#[test]
fn an_edge_passed_beyond_its_end_leaves_no_gap_undecided() {
    let level = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let d = Vec3::new(0.05, 1.0, 0.4).normalize();
    let q = Vec3::new(1.5, 0.0, 1.0) - d;
    let (q, d) = ([q.x, q.y, q.z], [d.x, d.y, d.z]);
    let kept = Band::linear(Tol::witness()).unwrap().escalate();
    let band = Band::linear(Tol::witness()).unwrap();
    let witness = turned_brick(1.0, level, Tol::witness());
    assert_eq!(ray(&witness, (q, d), band).side, Ok(None));
    over(0.05, level, |leaf, band| {
        let [from, along] = [q, d].map(|v| v.map(Boxed::from_f64));
        let passed = crate::census::line_passes(
            leaf,
            (
                Point3::new(from[0], from[1], from[2]),
                UnitVec3::squared(Vec3::new(along[0], along[1], along[2])),
                Boxed::from_f64(8.0),
            ),
            leaf.edges().map(|(edge, _)| edge),
        );
        let straddles = |p: &crate::census::LinePass<Boxed>| {
            use geom_core::test_support::RawEnds;
            p.gap[0].lo() < kept
                && p.gap[1].hi() > kept
                && p.reach.iter().any(|[_, far]| far.hi() < -kept)
        };
        assert!(passed.iter().any(straddles), "no gap straddles past an end");
        let read = ray(leaf, (q, d), band);
        assert_eq!((read.side, read.left), (Ok(None), vec![]));
    });
}

/// How a place waiting at an edge's end reads, and what it leaves: whether
/// the ray is clear of it, and each escalation and verdict under the edge's
/// row.
type EndRead = (bool, Vec<geom_core::Indeterminate>, usize);

/// What `ask` answers, with the edge's row of its record.
fn on_the_edge_row(ask: impl FnOnce() -> bool) -> EndRead {
    let edge = SolidPointRead::Edge.erased();
    let frame = Bracket::open();
    let clear = ask();
    let log = frame.finish();
    let open = log.escalations.iter().map(|e| e.source);
    (
        clear,
        open.filter(|e| e.predicate == Some(edge)).collect(),
        log.verdicts.iter().filter(|v| v.predicate == edge).count(),
    )
}

/// The place an edge waits at whose lines' gap is `gap`, in band of its
/// end and ahead of the ray's start.
fn waiting_end<T: Decide>(gap: [T; 2], band: Band) -> Waiting<T> {
    let read = |m: f64, name: SolidPointRead| {
        let m = Margin::of(T::from_f64(m));
        geom_core::k_stats::one_sided(name, m, band, "a place that waits")
    };
    let in_band = || read(5.0 * band.zero(), SolidPointRead::EdgeSpan);
    Waiting {
        faces: [FaceKey::default(); 2],
        start: read(1.0, SolidPointRead::Advance),
        what: Place::End {
            short: Box::new([in_band(), in_band()]),
            gap,
        },
    }
}

/// How the place of `gap` reads where it waits, and how an edge met between
/// its ends reads the same gap.
fn both_ways<T: Decide>(gap: [T; 2], band: Band) -> [EndRead; 2] {
    [
        on_the_edge_row(|| {
            let mark = waiting_end(gap, band).read(T::one(), SCHEDULE_ROWS, band);
            mark.unwrap().is_none()
        }),
        on_the_edge_row(|| matches!(Reach::of_line(gap, SCHEDULE_ROWS, band), Reach::Past)),
    ]
}

/// **An edge's gap known at its near end alone is not final at an end that
/// waits**: 2ε to 5ε at the near end, wholly in the sliver, and past the
/// band at the far one. The ray grazes, and the gap's escalation says that
/// a narrower box may place it. Red where the near end is asked alone: the
/// escalation is then a terminal sliver.
#[test]
fn a_waiting_ends_gap_known_at_one_end_is_not_a_terminal_sliver() {
    let band = Band::linear(Tol::witness()).unwrap();
    let of = |lo: f64, hi: f64| Interval::from_bounds(lo * band.zero(), hi * band.zero());
    let [(clear, open, _), _] = both_ways([of(2.0, 5.0), of(20.0, 80.0)], band);
    assert!(!clear, "the ray grazes");
    assert_eq!(open.len(), 1, "{open:?}");
    assert!(!open[0].terminal_sliver, "{open:?}");
}

/// **One gap is read alike whether the edge is met or waits at its end**,
/// on the record too; and where a box leaves nothing open, each member
/// leaves nothing open and reads the same. The gaps' ends are every pair
/// about ε and `Kε`. A member whose gap is undecided beside such a box is
/// counted as a refusal. Red where a waiting place asks another question.
#[test]
fn a_gap_is_read_alike_at_once_and_where_it_waits() {
    let band = Band::linear(Tol::witness()).unwrap();
    let k = band.escalate() / band.zero();
    let ends = [0.0, 0.5, 1.0, 1.5, 0.5 * k, 0.99 * k, k, 1.2 * k, 5.0 * k];
    let pairs = || (0..ends.len()).flat_map(|i| (i..ends.len()).map(move |j| (i, j)));
    let at = |i: usize| ends[i] * band.zero();
    let (mut settled, mut past, mut refused, mut apart) = (0, 0, 0, 0);
    for near in pairs() {
        for far in pairs().filter(|far| near.0 <= far.0 && near.1 <= far.1) {
            let of = |(lo, hi)| Interval::from_bounds(at(lo), at(hi));
            let [waits, met] = both_ways([of(near), of(far)], band);
            assert_eq!(waits, met, "{near:?}, {far:?}");
            if !waits.1.is_empty() {
                continue;
            }
            settled += 1;
            past += usize::from(waits.0);
            for n in near.0..=near.1 {
                for f in far.0.max(n)..=far.1 {
                    let [member, read] = both_ways([at(n), at(f)], band);
                    assert_eq!(member, read, "{n}, {f}");
                    refused += usize::from(!member.1.is_empty());
                    apart += usize::from(member.0 != waits.0);
                }
            }
        }
    }
    assert!(past > 0 && settled > past, "{past} of {settled}");
    assert_eq!((refused, apart), (0, 0), "refused, and read otherwise");
}
