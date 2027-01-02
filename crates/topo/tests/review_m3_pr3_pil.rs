//! PR 3 adversarial review — target 4: `point_in_loop` (F8's seed)
//! driven adversarially: concave loops, the graze-retry schedule, a
//! constructed RayExhausted witness, and boundary-pre-pass edges.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use common::prism;
use geom_core::Tol;
use geom_core::{Point3, Vec3};
use topo::{LoopContainment, PointInLoopError, point_in_loop};

/// The plane square to `n` through `at`, as a frame.
fn plane(at: Point3<f64>, n: Vec3<f64>) -> geom::Frame<f64> {
    let u = if n.x.abs() < 0.5 {
        Vec3::new(1.0, 0.0, 0.0)
    } else {
        Vec3::new(0.0, 1.0, 0.0)
    };
    geom::Frame::new(at, n, u)
}

/// The plane of every prism's top.
fn n_z() -> geom::Frame<f64> {
    plane(Point3::new(0.0, 0.0, 1.0), Vec3::new(0.0, 0.0, 1.0))
}

/// The margin an escalation refused on, for the sign-blindness row.
fn escalated_margin(r: &Result<LoopContainment, PointInLoopError>) -> geom_core::MarginDiag {
    match r {
        Err(PointInLoopError::Escalated { diag, .. }) => diag.margin,
        other => panic!("expected an escalation, got {other:?}"),
    }
}

/// The ray schedule's members in the `z = const` plane (their `x, y`),
/// in schedule order: `point_in_loop`'s `SCHEDULE` projected onto a
/// `+z` face.
const SCHEDULE_XY: [(f64, f64); 16] = [
    (1.0, 0.0),
    (0.0, 1.0),
    (0.0, 0.0),
    (0.5, 0.25),
    (1.0, 0.5),
    (0.25, 1.0),
    (-0.5, 1.0),
    (0.125, -0.5),
    (1.0, 0.125),
    (0.75, -1.0),
    (0.375, 0.75),
    (-1.0, 0.375),
    (0.625, 0.9375),
    (0.3125, -0.625),
    (0.9375, 0.3125),
    (-0.75, -0.25),
];

/// Concave (L-shaped) loop: points in the notch are Out even though
/// they sit inside the convex hull; points in both arms are In.
#[test]
fn concave_loop_in_out() {
    let profile = [
        (0.0, 0.0),
        (3.0, 0.0),
        (3.0, 3.0),
        (2.0, 3.0),
        (2.0, 1.0),
        (0.0, 1.0),
    ];
    let fx = prism::<f64>(&profile, 1.0, Tol::witness());
    let top = fx.body.get_face(fx.top_face).unwrap();
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let q = |x: f64, y: f64| Point3::new(x, y, 1.0);
    let pil = |p| point_in_loop(&fx.body, top.outer, n_z(), p, band).unwrap();
    assert_eq!(pil(q(0.5, 0.5)), LoopContainment::In); // bottom arm
    assert_eq!(pil(q(2.5, 2.0)), LoopContainment::In); // right arm
    assert_eq!(pil(q(1.0, 2.0)), LoopContainment::Out); // the notch
    assert_eq!(pil(q(-1.0, 0.5)), LoopContainment::Out);
    assert_eq!(pil(q(2.0, 2.0)), LoopContainment::OnBoundary); // notch wall
}

/// Graze-retry: the first schedule ray (+x from q) passes EXACTLY
/// through the dart vertex (3, 1) — the side predicate reads Zero and
/// the next schedule member must take over and still answer
/// correctly on both sides of the dart.
#[test]
fn ray_graze_retries_deterministically() {
    let profile = [(0.0, 0.0), (4.0, 0.0), (3.0, 1.0), (4.0, 2.0), (0.0, 2.0)];
    let fx = prism::<f64>(&profile, 1.0, Tol::witness());
    let top = fx.body.get_face(fx.top_face).unwrap();
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let pil = |x: f64, y: f64| {
        point_in_loop(&fx.body, top.outer, n_z(), Point3::new(x, y, 1.0), band).unwrap()
    };
    // q = (1,1): the +x ray hits (3,1) dead on; retry must say In.
    assert_eq!(pil(1.0, 1.0), LoopContainment::In);
    // q = (3.5,1): right of the dart tip, in the notch: Out (its +x
    // ray ALSO grazes the dart vertex... from behind; retry decides).
    assert_eq!(pil(3.5, 1.0), LoopContainment::Out);
    // Determinism: same answers on replay.
    assert_eq!(pil(1.0, 1.0), LoopContainment::In);
}

/// The 15-gon of the row above: one vertex on each usable schedule
/// ray line through the origin, so every member grazes.
fn all_rays_graze_profile() -> Vec<(f64, f64)> {
    // In-plane directions of the schedule for a +z normal.
    let dirs: [(f64, f64); 15] = [
        (1.0, 0.0),
        (0.0, 1.0),
        (0.5, 0.25),
        (1.0, 0.5),
        (0.25, 1.0),
        (-0.5, 1.0),
        (0.125, -0.5),
        (1.0, 0.125),
        (0.75, -1.0),
        (0.375, 0.75),
        (-1.0, 0.375),
        (0.625, 0.9375),
        (0.3125, -0.625),
        (0.9375, 0.3125),
        (-0.75, -0.25),
    ];
    // One polygon vertex per ray LINE, placed at the direction's angle
    // (radius varied to break symmetry), sorted by angle => a simple
    // star-shaped polygon around the origin.
    let mut corners: Vec<(f64, f64, f64)> = dirs
        .iter()
        .enumerate()
        .map(|(k, &(x, y))| {
            let ang = y.atan2(x);
            let r = 2.0 + 0.03 * k as f64;
            let l = (x * x + y * y).sqrt();
            (ang, r * x / l, r * y / l)
        })
        .collect();
    corners.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    corners.iter().map(|&(_, x, y)| (x, y)).collect()
}

/// A constructed RayExhausted: a 15-gon with one vertex ON each
/// usable schedule ray line through the query point (for n = +z the
/// [0,0,1] member projects degenerately and is skipped), every ray
/// grazes and the typed exhaustion error comes back — reachable, not
/// just decorative.
#[test]
fn ray_exhausted_is_reachable() {
    let profile = all_rays_graze_profile();
    let fx = prism::<f64>(&profile, 1.0, Tol::witness());
    let top = fx.body.get_face(fx.top_face).unwrap();
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let err =
        point_in_loop(&fx.body, top.outer, n_z(), Point3::new(0.0, 0.0, 1.0), band).unwrap_err();
    assert!(
        matches!(err, PointInLoopError::RayExhausted { .. }),
        "got {err:?}"
    );
    // One step off the degenerate center, the same loop answers.
    let ok = point_in_loop(
        &fx.body,
        top.outer,
        n_z(),
        Point3::new(0.011, 0.017, 1.0),
        band,
    )
    .unwrap();
    assert_eq!(ok, LoopContainment::In);
}

/// Boundary pre-pass: interior of an edge, a corner, and a point one
/// band-width off the boundary (clean In — no boundary absorption).
#[test]
fn boundary_pre_pass_edges() {
    let fx = prism::<f64>(
        &[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)],
        1.0,
        Tol::witness(),
    );
    let top = fx.body.get_face(fx.top_face).unwrap();
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let pil = |x: f64, y: f64| {
        point_in_loop(&fx.body, top.outer, n_z(), Point3::new(x, y, 1.0), band).unwrap()
    };
    assert_eq!(pil(1.0, 0.0), LoopContainment::OnBoundary);
    assert_eq!(pil(2.0, 2.0), LoopContainment::OnBoundary);
    // 100·K·ε off the wall: decisively In/Out at every ε row (the
    // pre-pass must not swallow a clean margin).
    let off = 1000.0 * geom_core::Tol::witness().get().eps;
    assert_eq!(pil(1.0, off), LoopContainment::In);
    assert_eq!(pil(1.0, -off), LoopContainment::Out);
}

/// **The verdict is blind to the normal's sign.** `point_in_loop` uses
/// the normal to recover the loop's plane, not to orient it: the
/// in-plane projection is invariant under `n̂ ↦ −n̂` and the parity
/// walk's side axis `n̂ × d` merely negates every vertex ordinate,
/// which leaves the straddle test, the graze and the crossing advance
/// unchanged. That is what licenses `chord_join`'s ring re-homing to
/// pass the raw CHART normal — a reversed-sense planar face cannot
/// re-home a ring differently from its twin.
///
/// Pinned over the three definite outcomes, the graze retry, an
/// oblique carrier and the typed `RayExhausted` refusal — a sign that
/// moved a REFUSAL would be just as much a defect as one that moved a
/// verdict.
///
/// **A refusal is compared by variant, predicate and band, not by its
/// `Debug` rendering**, and the difference is real: an `Indeterminate`
/// carries the SIGNED margin it refused on, so two mirrored escalations
/// legitimately render as `Value(−m)` and `Value(m)`. `Indeterminate`
/// documents its fields as diagnostic data for error messages and
/// telemetry, and no verdict in the walk reads one back; comparing the
/// rendering would red this row on a probe that merely escalated.
///
/// **What this row can and cannot catch.** It fires on a branch inside
/// the walk that reads the normal's sign, which is the drift it
/// guards; and the tilted block below pins ABSOLUTE verdicts, so gross
/// walk arithmetic reds it too. **Measured on this branch**, by
/// mutating the tree and running this row: a `side_axis` that branches
/// on the normal's sign reds this row and nothing else in the file; an
/// unsigned crossing lever (`(yⱼ − yᵢ).abs()` in `ray_walk.rs`) reds
/// this row *and* the four beside it, through the tilted block's
/// absolute expectations rather than through the differential
/// comparison.
///
/// What no differential row can catch is an error that moves both
/// signs EQUALLY — measured too: `n̂(n̂·r)` written `n̂·|n̂·r|` leaves
/// every row in this file green. The invariance is therefore stated as
/// algebra, at `point_in_loop`, rather than left to this row; the cost
/// is bounded because the four rows above pin the walk's arithmetic
/// absolutely, so a symmetric error has to survive them first.
#[test]
fn the_verdict_is_blind_to_the_normals_sign() {
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let flipped = n_z().reversed();
    // A refusal's sign-INVARIANT content: the variant, and for an
    // escalation the predicate, the band and the margin's KIND. The
    // margin's VALUE is signed and is meant to differ — see
    // `point_in_loop`'s "which of the plane's two frames" section.
    fn shape(r: &Result<LoopContainment, PointInLoopError>) -> String {
        match r {
            Ok(v) => format!("{v:?}"),
            Err(PointInLoopError::Escalated {
                r#loop,
                decision,
                escalation,
                diag,
            }) => {
                let kind = match diag.margin.diagnostic_f64_for_error_text() {
                    geom_core::ErrorTextReading::Value(_) => "Value",
                    geom_core::ErrorTextReading::Enclosure { .. } => "Enclosure",
                    geom_core::ErrorTextReading::Invalid => "Invalid",
                };
                format!(
                    "Escalated{loop:?}/{decision:?}/{escalation:?}/{:?}/{:?}/{kind}",
                    diag.predicate, diag.band
                )
            }
            Err(e) => format!("{e:?}"),
        }
    }
    // Returns how many of `probes` DECIDED, so the row cannot pass by
    // comparing two refusals.
    let agree = |profile: &[(f64, f64)], probes: &[(f64, f64)]| -> usize {
        let fx = prism::<f64>(profile, 1.0, Tol::witness());
        let top = fx.body.get_face(fx.top_face).unwrap();
        let mut definite = 0;
        for &(x, y) in probes {
            let q = Point3::new(x, y, 1.0);
            let up = point_in_loop(&fx.body, top.outer, n_z(), q, band);
            let down = point_in_loop(&fx.body, top.outer, flipped, q, band);
            definite += usize::from(up.is_ok());
            assert_eq!(
                shape(&up),
                shape(&down),
                "the sign of the plane normal moved the verdict at {q:?}"
            );
        }
        definite
    };
    // The concave loop: both arms, the notch, outside, and a boundary
    // point; then the dart, whose first schedule member grazes, so the
    // retry itself runs on both signs; then a square for the clean
    // In/Out rows.
    let definite = agree(
        &[
            (0.0, 0.0),
            (3.0, 0.0),
            (3.0, 3.0),
            (2.0, 3.0),
            (2.0, 1.0),
            (0.0, 1.0),
        ],
        &[(0.5, 0.5), (2.5, 2.0), (1.0, 2.0), (-1.0, 0.5), (2.0, 2.0)],
    ) + agree(
        &[(0.0, 0.0), (4.0, 0.0), (3.0, 1.0), (4.0, 2.0), (0.0, 2.0)],
        &[(1.0, 1.0), (3.5, 1.0)],
    ) + agree(
        &[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)],
        &[(1.0, 1.0), (1.0, 0.0), (5.0, 5.0)],
    );
    assert_eq!(
        definite, 10,
        "every probe above must decide, or the row compares two refusals and pins nothing"
    );

    // **A ray in band of a far vertex.** A probe whose ordinate against
    // the first schedule member lands strictly inside the ambiguity
    // band — the geometric mean of the band's two thresholds, so the
    // row survives every eps in the matrix — of the vertex (3, 1), 2 m
    // ahead, and ~1 unit from every edge, so the boundary pre-pass does
    // not absorb it. The reading is about that ray, so the ray is
    // abandoned and the next member decides: `In`, on both signs.
    let delta = (band.zero() * band.escalate()).sqrt();
    assert!(delta > band.zero() && delta < band.escalate());
    let fx = prism::<f64>(
        &[(0.0, 0.0), (4.0, 0.0), (3.0, 1.0), (4.0, 2.0), (0.0, 2.0)],
        1.0,
        Tol::witness(),
    );
    let top = fx.body.get_face(fx.top_face).unwrap();
    let q = Point3::new(1.0, 1.0 + delta, 1.0);
    let up = point_in_loop(&fx.body, top.outer, n_z(), q, band);
    let down = point_in_loop(&fx.body, top.outer, flipped, q, band);
    assert!(
        matches!(up, Ok(LoopContainment::In)),
        "a ray in band of a vertex 2 m ahead is retried, not refused: got {up:?}"
    );
    assert_eq!(shape(&up), shape(&down));

    // **The signed refusal, which is why `shape` exists.** A loop with
    // one vertex on each schedule member's in-plane direction from q, at
    // 1 m, lifted `delta` off that ray's line: every ray passes a vertex
    // in band, every ray is abandoned, and the walk refuses on the first
    // one's ordinate. Both signs refuse the same way, on margins that
    // are exact negations; comparing whole `Debug` renderings would red
    // on that alone.
    let mut dirs: Vec<(f64, f64)> = Vec::new();
    for r in SCHEDULE_XY {
        let len = r.0.hypot(r.1);
        if len == 0.0 {
            continue; // projects to nothing: the arm skips it
        }
        let u = (r.0 / len, r.1 / len);
        if dirs
            .iter()
            .all(|v| (v.0 - u.0).abs() + (v.1 - u.1).abs() > 1e-9)
        {
            dirs.push(u);
        }
    }
    dirs.sort_by(|a, b| a.1.atan2(a.0).total_cmp(&b.1.atan2(b.0)));
    let (cx, cy) = (5.0, 5.0);
    let star: Vec<(f64, f64)> = dirs
        .iter()
        .map(|u| (cx + u.0 - delta * u.1, cy + u.1 + delta * u.0))
        .collect();
    let fx = prism::<f64>(&star, 1.0, Tol::witness());
    let top = fx.body.get_face(fx.top_face).unwrap();
    let q = Point3::new(cx, cy, 1.0);
    let up = point_in_loop(&fx.body, top.outer, n_z(), q, band);
    let down = point_in_loop(&fx.body, top.outer, flipped, q, band);
    let geom_core::ErrorTextReading::Value(m_up) =
        escalated_margin(&up).diagnostic_f64_for_error_text()
    else {
        panic!("expected an f64 escalation, got {up:?}");
    };
    let geom_core::ErrorTextReading::Value(m_down) =
        escalated_margin(&down).diagnostic_f64_for_error_text()
    else {
        panic!("expected an f64 escalation, got {down:?}");
    };
    assert_eq!(m_up, -m_down, "the two margins must be exact negations");
    assert_ne!(
        format!("{up:?}"),
        format!("{down:?}"),
        "if the renderings ever agree here, this row has stopped exercising `shape`"
    );
    assert_eq!(shape(&up), shape(&down));

    // A TILTED carrier, because every probe above lies on a `+z` face
    // where the deciding schedule members have `n̂·r = 0` and the
    // projection step is invariant for free. This wall's normal is
    // oblique in xy, so `r − n̂(n̂·r)` is a real subtraction on the
    // member that decides.
    let fx = prism::<f64>(
        &[(0.0, 0.0), (4.0, 0.0), (3.0, 1.0), (4.0, 2.0), (0.0, 2.0)],
        2.0,
        Tol::witness(),
    );
    let wall = fx.body.get_face(fx.side_faces[1]).unwrap(); // (4,0) → (3,1)
    let Ok(geom::Surface::Plane { frame, .. }) = fx.body.face_surface(fx.side_faces[1]) else {
        panic!("a prism wall carries a plane");
    };
    let normal = frame.axis();
    let (n, minus_n) = (*frame, frame.reversed());
    assert!(
        normal.x.abs() > 0.1 && normal.y.abs() > 0.1,
        "the wall must be oblique for this row to mean anything, got {normal:?}"
    );
    // Points in that wall's plane: the segment runs (4,0,z) → (3,1,z).
    for (s, z, expect) in [
        (0.5, 1.0, LoopContainment::In),
        (0.5, 0.0, LoopContainment::OnBoundary),
        (0.5, 3.0, LoopContainment::Out),
        (-1.0, 1.0, LoopContainment::Out),
    ] {
        let q = Point3::new(4.0 - s, s, z);
        let up = point_in_loop(&fx.body, wall.outer, n, q, band).unwrap();
        let down = point_in_loop(&fx.body, wall.outer, minus_n, q, band).unwrap();
        assert_eq!(up, expect, "the tilted row must decide as stated at {q:?}");
        assert_eq!(
            up, down,
            "the wall normal's sign moved the verdict at {q:?}"
        );
    }

    // The typed arm: all-graze exhaustion must exhaust on both signs.
    let fx = prism::<f64>(&all_rays_graze_profile(), 1.0, Tol::witness());
    let top = fx.body.get_face(fx.top_face).unwrap();
    let centre = Point3::new(0.0, 0.0, 1.0);
    let up = point_in_loop(&fx.body, top.outer, n_z(), centre, band);
    let down = point_in_loop(&fx.body, top.outer, flipped, centre, band);
    assert!(
        matches!(up, Err(PointInLoopError::RayExhausted { .. })),
        "got {up:?}"
    );
    assert_eq!(shape(&up), shape(&down));
}

/// **An in-band schedule arm abandons its member, not the query.** A
/// unit square turned `φ = 5e-9` about `z`: its `+x` wall's normal is
/// `φ` off the schedule's first member `(1, 0, 0)`, so that member's
/// in-plane arm at the wall's reach (`φ · |q − far corner|`, a few
/// nanometres) is in the band. The walk takes the next member and
/// answers; an escalation here is the walk refusing on a reading about
/// a ray direction rather than about `q`.
#[test]
fn an_in_band_schedule_arm_takes_the_next_member() {
    let phi: f64 = 5e-9;
    let (c, s) = (phi.cos(), phi.sin());
    let turn = |x: f64, y: f64| (c * x - s * y, s * x + c * y);
    let profile: Vec<(f64, f64)> = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
        .iter()
        .map(|&(x, y)| turn(x, y))
        .collect();
    let fx = prism::<f64>(&profile, 1.0, Tol::witness());
    let wall = fx.body.get_face(fx.side_faces[1]).unwrap();
    let n = plane(Point3::new(c, s, 0.0), Vec3::new(c, s, 0.0));
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    for (y, z, expect) in [
        (0.5, 0.5, LoopContainment::In),
        (0.25, 0.75, LoopContainment::In),
        (1.5, 0.5, LoopContainment::Out),
        (0.5, 1.25, LoopContainment::Out),
    ] {
        let (qx, qy) = turn(1.0, y);
        let q = Point3::new(qx, qy, z);
        let got = point_in_loop(&fx.body, wall.outer, n, q, band);
        assert!(
            matches!(got, Ok(v) if v == expect),
            "the wall at (y, z) = ({y}, {z}) reads {expect:?}, got {got:?}"
        );
    }
}

/// **The loop and the query are read on the plane that is handed**: a square's
/// top reads on a plane that it stands 0.9 ε off, the query 0.9 ε off it the
/// other way. A plane that the top stands past the band off refuses the loop,
/// and a query past the band off the top's own plane refuses itself.
#[test]
fn a_loop_and_a_query_are_read_on_the_plane_that_is_handed() {
    use topo::OffPlaneCause;
    let square = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
    let fx = prism::<f64>(&square, 1.0, Tol::witness());
    let top = fx.body.get_face(fx.top_face).unwrap();
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let read = |plane_up: f64, query_up: f64| {
        let at = |up: f64| Point3::new(1.0, 1.0, 1.0 + up * band.zero());
        let plane = plane(at(plane_up), Vec3::unit_z());
        point_in_loop(&fx.body, top.outer, plane, at(query_up), band)
    };
    assert_eq!(read(0.9, 1.8), Ok(LoopContainment::In));
    for up in [20.0, -20.0] {
        assert!(matches!(
            read(up, up),
            Err(PointInLoopError::OffPlane(off)) if matches!(off.cause, OffPlaneCause::Loop { .. })
        ));
        assert!(matches!(
            read(0.0, up),
            Err(PointInLoopError::OffPlane(off)) if matches!(off.cause, OffPlaneCause::Query)
        ));
    }
}

/// **Each walk site tags its own question.** A point at the band's
/// midpoint off a square's edge escalates in the pre-pass on `Boundary`.
/// The 15-gon of `ray_exhausted_is_reachable`, each vertex moved off its
/// schedule ray's line by the band's midpoint, leaves every ray from the
/// centre in band, so the walk refuses on `Ray`. Each carries its
/// margin and ends in its decision's ending: the valued tighten for the
/// boundary's distance, the lever alone for the ray. A query off the
/// square's plane by the band's midpoint escalates on `Plane`, a
/// residual, in its lever alone.
#[test]
fn each_walk_site_tags_its_decision() {
    use geom_brep::recourse::Reading;
    use topo::{Escalation, LoopDecision};
    // At the least ε only the boundary's valued tighten stands down.
    let offers = !test_utils::the_offer_stands_down(
        geom_core::Tol::witness().eps(),
        "each_walk_site_tags_its_decision",
    );
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let m = 0.5 * (band.zero() + band.escalate());
    let tagged_at = |profile: &[(f64, f64)], x: f64, y: f64, z: f64| {
        let fx = prism::<f64>(profile, 1.0, Tol::witness());
        let top = fx.body.get_face(fx.top_face).unwrap();
        match point_in_loop(&fx.body, top.outer, n_z(), Point3::new(x, y, z), band) {
            Err(e @ PointInLoopError::Escalated { .. }) => e,
            other => panic!("expected an escalation, got {other:?}"),
        }
    };
    let tagged = |profile: &[(f64, f64)], x: f64, y: f64| tagged_at(profile, x, y, 1.0);
    let square = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
    let off_the_rays: Vec<(f64, f64)> = all_rays_graze_profile()
        .into_iter()
        .map(|(x, y)| {
            let l = (x * x + y * y).sqrt();
            (x - y / l * m, y + x / l * m)
        })
        .collect();
    for (row, e, want) in [
        ("edge", tagged(&square, 1.0, m), LoopDecision::Boundary),
        ("rays", tagged(&off_the_rays, 0.0, 0.0), LoopDecision::Ray),
        // A query off the square's plane by the band's midpoint:
        // `point_in_loop`'s certified precondition.
        (
            "plane",
            tagged_at(&square, 1.0, 1.0, 1.0 + m),
            LoopDecision::Plane,
        ),
    ] {
        let PointInLoopError::Escalated {
            decision,
            escalation,
            diag,
            ..
        } = &e
        else {
            unreachable!()
        };
        assert_eq!(*decision, want, "{row}");
        assert_eq!(*escalation, Escalation::Margin, "{row}");
        assert!(
            diag.margin
                .diagnostic_f64_for_error_text()
                .value()
                .is_some(),
            "{row}: {diag:?}"
        );
        let ending = want.ending(Escalation::Margin, diag, Reading::Build);
        assert!(
            e.render(geom_brep::recourse::Reading::Build)
                .ends_with(&ending),
            "{row}: {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        );
        assert_eq!(
            ending.contains("tighten the tolerance below"),
            offers && want == LoopDecision::Boundary,
            "{row}: {ending}"
        );
    }
}
