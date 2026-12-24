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
    let side = cast_ray(body, &geos, ball, d, band).map_err(|f| format!("{f:?}"));
    let left = escalated(frame);
    let undecided = ray_crossings(body, &geos, (ball, d, T::zero()), band, SCHEDULE_ROWS).map_or(
        0,
        |mut crossings| {
            let frame = Bracket::open();
            let _ = crossings.read_waiting(|place| place.read(SCHEDULE_ROWS, band));
            escalated(frame)
                .iter()
                .filter(|&&p| p == SolidPointRead::Vertex.erased())
                .count()
        },
    );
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

#[path = "waiting_rows/on_demand_against_first.rs"]
mod on_demand_against_first;

#[allow(warnings)]
#[path = "waiting_rows/dump.rs"]
mod dump;
