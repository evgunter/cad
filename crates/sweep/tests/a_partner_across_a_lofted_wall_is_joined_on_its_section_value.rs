//! **A partner across a lofted wall is joined on the pair's section
//! value.** The loft prism's walls are splines; a ball or a brick across
//! one meets it in an arc from the wall's rim to its rim, or from side to
//! side, which the join reads as the carried component the section value
//! lists, its chords cut from the reading's own certified carrier on
//! both operands. Each run passes the join's lanes and the inside/outside
//! test, which crosses the spline walls (`geom_brep::curve_face::line_patch`),
//! and builds, or stops past both: at the result's own checks, or at the
//! at-rest certificate of the chord the join mints (a plane's arc across a
//! curved wall stops at the plane × spline lane's own image). A ball
//! across either wall builds its unions and the prism less the ball, at
//! the volumes an independent quadrature gives. Two arcs of one pair a
//! rung apart pass the carry and the join too. A brick wholly inside
//! a wall's face meets it in a closed loop, a ring of the wall the join
//! walls off as an island; a slab round the prism meets its walls in a
//! closed loop on each of its own big faces, a ring of a plane.
//!
//! Each run is at the witness tolerance. Red against main before
//! the section value carried the pair: each refused at the join, where a
//! germ on a spline wall has no frame (`GermFrameUnsupported`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Tol, Vec3};
use sweep::test_support::{ball_poled_z, finished, loft_prism};
use topo::{BooleanError, EulerOpError, JoinError};

/// The run's refusal as the chord edge's certification, if it is one.
fn chord_certificate(e: &BooleanError) -> Option<&geom_brep::CertifyError> {
    let BooleanError::Join(join) = e else {
        return None;
    };
    match join.error() {
        JoinError::Euler(EulerOpError::DescriptionUncertified { error, .. }) => Some(error),
        _ => None,
    }
}

/// Whether the run passed the join's lanes and the inside/outside test
/// and stopped past both: at the result's checks, or, at `ε = 1e-12`, at
/// the chord's certificate, the lane's image of the arc missing its foot
/// path.
fn stops_past_the_join(refusal: &BooleanError, t: Tol) -> bool {
    match chord_certificate(refusal) {
        Some(
            geom_brep::CertifyError::PlaneNurbs(geom_brep::PlaneNurbsRefusal::Limb {
                limb: geom_brep::SsiLimb::ImageMiss,
                ..
            })
            | geom_brep::CertifyError::Escalated {
                check: geom_brep::CertCheck::PlaneNurbsHullValue,
                ..
            },
        ) => t.eps() == 1e-12,
        Some(_) => false,
        None => !matches!(
            refusal,
            BooleanError::Join(_) | BooleanError::Containment(_)
        ),
    }
}

/// **The run builds a valid body, or stops past the join and the
/// inside/outside test** ([`stops_past_the_join`]).
fn builds_or_stops_past_the_join(
    what: &str,
    run: Result<topo::BooleanResult<f64>, BooleanError>,
    t: Tol,
) {
    match run {
        Ok(built) => {
            let body = &built
                .body()
                .expect("a union or a difference here is never empty")
                .body;
            assert_eq!(topo::validate_geometric(body, t), Ok(()), "{what}: tier 3");
        }
        Err(refusal) => assert!(
            stops_past_the_join(&refusal, t),
            "{what}: the join and the inside/outside test pass, the run stopping past \
             both: {refusal:?}"
        ),
    }
}

/// The words of the trimmed lane's span limit (`TRIM_IMAGE_SPANS`), where
/// a result's volume stops at `ε = 1e-12` on a carried arc's image.
const SPAN_LIMIT: &str = "more knot spans than the trimmed lane";

/// The balls' radius.
const BALL_RADIUS: f64 = 0.25;

/// **The part of the ball about `c` inside the prism**, apart from the
/// kernel: the ball meets only the prism's floor `z = 0` and one wall,
/// a plane `inside` metres from `c` on the prism's side (negative where
/// `c` stands outside it). Its slice at height `z` is a disc of radius
/// `ρ` cut by the wall's line at `inside` from its centre, of area
/// `ρ²·acos(−inside/ρ) + inside·√(ρ² − inside²)`; at `z = c_z + r·sin θ`
/// the slices are integrated over `θ` by Simpson's rule, split where the
/// wall's line leaves the disc, the one point the slice's area is not
/// smooth. At 20 000 panels a side it is within `1e-12` of the limit.
fn ball_inside_the_prism(c: [f64; 3], inside: f64) -> f64 {
    let r = BALL_RADIUS;
    let slice = |theta: f64| {
        let rho = r * theta.cos();
        let kept = if inside >= rho {
            core::f64::consts::PI * rho * rho
        } else if inside <= -rho {
            0.0
        } else {
            rho * rho * (-inside / rho).acos() + inside * (rho * rho - inside * inside).sqrt()
        };
        kept * rho
    };
    let simpson = |a: f64, b: f64| {
        let n = 20_000_u32;
        let h = (b - a) / f64::from(n);
        let inner: f64 = (1..n)
            .map(|k| f64::from(2 + 2 * (k % 2)) * slice(a + f64::from(k) * h))
            .sum();
        h / 3.0 * (slice(a) + inner + slice(b))
    };
    let floor = (-c[2] / r).asin();
    let leaves = (inside.abs() / r).acos();
    simpson(floor, leaves) + simpson(leaves, core::f64::consts::FRAC_PI_2)
}

/// The volume half-width each run of
/// [`a_ball_across_a_lofted_wall_is_joined_and_its_chord_certifies_at_rest`]
/// that measures reads, at ε `1e-9` and `1e-6`, measured in debug on
/// `sectarms/join-spline-edge-in-face`. Either union and the prism less
/// the ball read one enclosure each; the prism's first order reads one
/// about twenty times the ball's first, on the flat wall, and forty on
/// the flared one.
const BALL_ROW_PAD: [(&str, [f64; 2]); 6] = [
    ("the flat wall: prism ∪ ball", [6.30e-6, 1.49e-4]),
    ("the flat wall: ball ∪ prism", [3.15e-7, 7.49e-6]),
    ("the flat wall: prism ∖ ball", [6.30e-6, 1.49e-4]),
    ("the flared wall: prism ∪ ball", [1.03e-5, 2.56e-4]),
    ("the flared wall: ball ∪ prism", [2.59e-7, 6.63e-6]),
    ("the flared wall: prism ∖ ball", [1.03e-5, 2.56e-4]),
];

/// Four times run `what`'s [`BALL_ROW_PAD`] at `eps`, where one was
/// measured.
fn ball_row_guard(what: &str, eps: f64) -> Option<f64> {
    let column = [1e-9, 1e-6].iter().position(|&e| e == eps)?;
    let (_, pads) = BALL_ROW_PAD
        .iter()
        .find(|(run, _)| *run == what)
        .unwrap_or_else(|| panic!("{what}: no measured pad"));
    Some(4.0 * pads[column])
}

/// **A ball across the prism's wall and its bottom cap is joined, and its
/// union builds at the volume an independent quadrature gives.** The ball
/// meets the wall in an arc from the wall's bottom rim back to it, which
/// the join carries; the chord it mints on the wall and the ball is an
/// intersection of a sphere and a spline, which the at-rest certificate
/// holds through its curved-partner lane. Each run's result places the
/// chord, a spline ending on the floor at both ends, off the floor's
/// plane, and the floor's arc on the ball, ending on the wall at both
/// ends, off the wall's chart, each meeting the other's surface at
/// isolated points only, so neither is an edge lying in a face. Either
/// union and the prism less the ball build, at rest (their finish ran
/// tier 3), each at its volume
/// within its quadrature's own bracket of the prism's and the ball's
/// closed forms and their common part, [`ball_inside_the_prism`]. The
/// common part and the ball less the prism build too, and stop at their
/// own volume: the wall's piece in the ball is bounded by the chord and
/// the rim between its ends, two chart images, which the trimmed spline
/// lane does not integrate
/// (`work/quad/a-two-edge-trim-loop-on-a-spline-face-has-no-volume-lane.md`).
///
/// At `ε = 1e-12` the chord certifies, and the unions and the prism less
/// the ball stop at their own volume instead, by name: the carried arc's
/// image holds more knot spans than the trimmed quadrature lane measures a
/// face under ([`SPAN_LIMIT`]). The other two stop at the wall's two-edge
/// piece, as at every ε.
///
/// Each measured run's enclosure is guarded at four times its
/// [`BALL_ROW_PAD`], so the bracket cannot widen far and still pass.
///
/// Red against: a certificate with no arm for a sphere beside a spline
/// (`CertifyError::Unimplemented`); the join reading a spline × sphere
/// germ through a frame (`GermFrameUnsupported`); a table that does not
/// hold the pair; a result check that leaves a spline's place on a plane
/// it ends on unread (`EdgeInFace { gap: CarrierUnread }`, the flat
/// wall), or any carrier's on a spline face (`EdgeInFace { gap:
/// SplineFace }`, the flared wall).
#[test]
fn a_ball_across_a_lofted_wall_is_joined_and_its_chord_certifies_at_rest() {
    let t = Tol::witness();
    let prism = finished("the loft prism", loft_prism(t), t);
    let ball_volume = 4.0 / 3.0 * core::f64::consts::PI * BALL_RADIUS.powi(3);
    // The flat wall is the plane `y = 1`, the flared one `y = −1`; the
    // prism lies between.
    for (what, c, inside) in [
        ("the flat wall", [0.0, 0.9, 0.1], 0.1),
        ("the flared wall", [0.2, -1.05, 0.1], -0.05),
    ] {
        let ball = finished(
            "the ball",
            ball_poled_z(BALL_RADIUS, Vec3::new(c[0], c[1], c[2]), t),
            t,
        );
        let common = ball_inside_the_prism(c, inside);
        let joined = PRISM_VOLUME + ball_volume - common;
        type Op = fn(
            &topo::AtRestBody<f64>,
            &topo::AtRestBody<f64>,
            Tol,
        ) -> Result<topo::BooleanResult<f64>, BooleanError>;
        // Each run is read before the next, where a refusal's face record
        // is its own (`topo::boolean::refused_face_kind`).
        let (p, b) = (&prism, &ball);
        for (op, (x, y), run, volume) in [
            ("prism ∪ ball", (p, b), topo::union as Op, Some(joined)),
            ("ball ∪ prism", (b, p), topo::union, Some(joined)),
            (
                "prism ∖ ball",
                (p, b),
                topo::subtract,
                Some(PRISM_VOLUME - common),
            ),
            ("prism ∩ ball", (p, b), topo::intersect, None),
            ("ball ∖ prism", (b, p), topo::subtract, None),
        ] {
            let what = format!("{what}: {op}");
            let run = run(x, y, t);
            if t.eps() == 1e-12 && volume.is_some() {
                let refusal = run.expect_err("the result stops at its volume");
                assert!(
                    matches!(&refusal, BooleanError::ResultInvalid { findings }
                        if format!("{findings:?}").contains(SPAN_LIMIT)),
                    "{what}: at ε = 1e-12 the run stops at its result's volume, on its arc's \
                     image: {refusal:?}"
                );
                continue;
            }
            match volume {
                Some(want) => {
                    let built = run.unwrap_or_else(|e| panic!("{what}: builds: {e:?}"));
                    let body = &built.body().expect("never empty here").body;
                    let measured =
                        topo::mass_properties(body, t, topo::test_support::pinned_resolution(t))
                            .expect("the body measures")
                            .met()
                            .expect("the measure settles");
                    println!(
                        "{what}: V = {} ± {:e}, want {want}",
                        measured.volume, measured.volume_pad
                    );
                    topo::test_support::assert_volume_near(
                        &what,
                        measured.volume,
                        measured.volume_pad,
                        want,
                        1e-9,
                    );
                    if let Some(guard) = ball_row_guard(&what, t.eps()) {
                        assert!(
                            measured.volume_pad <= guard,
                            "{what}: the volume's half-width {:e} is past its guard {guard:e}",
                            measured.volume_pad
                        );
                    }
                }
                None => {
                    let refusal = run.expect_err("the wall's two-edge piece has no volume lane");
                    assert!(
                        two_edge_spline_trim(&refusal),
                        "{what}: the result's volume stops at the wall's two-edge piece: \
                         {refusal:?}"
                    );
                }
            }
        }
    }
}

/// Whether `e` is the result gate's one volume finding on a spline face
/// whose trim loop has fewer than three chart images.
fn two_edge_spline_trim(e: &BooleanError) -> bool {
    let BooleanError::ResultInvalid { findings } = e else {
        return false;
    };
    matches!(
        findings.as_slice(),
        [topo::ValidationError::VolumeUncomputable {
            source: topo::MassPropsError::Face {
                source: geom_brep::PropsError::QuadratureUnsupported { what },
                ..
            },
            ..
        }] if what.starts_with("a trim loop of fewer than three chart images")
    ) && topo::boolean::refused_face_kind(e) == Some(geom::SurfaceKind::Nurbs)
}

/// **A ball across two close arcs of a lofted wall passes the carry and
/// the join**: on the prism whose sections stand `0.2` apart, the ball
/// of radius `0.21` about `(0.3, 0.95, 0.2)` cuts a wall in two rim arcs
/// about a rung apart. What the row holds is where each run stops, in
/// union, subtract and swapped union: past the carry, the join and the
/// inside/outside test, built, or stopped at the result's checks
/// (`builds_or_stops_past_the_join`). At `ε = 1e-12` each stops at its
/// result's volume, by name: the carried arc's image holds more knot
/// spans than the trimmed quadrature lane measures a face under. That each arc's
/// sites are read in its own cells is `geom-brep`'s to show
/// (`pair_section::spline_implicit::cells::rows`); a run that read a
/// site on both arcs would abort in the join, before either stop.
///
/// Red against: a carry that holds no two arcs apart, where a site on
/// one arc read on both and the run aborted `JoinDesync`; a pad read
/// off the windows' whole images, where the carry refused the two arcs
/// `PadsMeet` (`GermSectionUnbuilt`).
#[test]
fn a_ball_across_two_close_arcs_of_a_lofted_wall_passes_the_carry_and_the_join() {
    let t = Tol::witness();
    let prism = finished(
        "the shallow prism",
        sweep::test_support::loft_prism_at(&[0.0, 0.2, 0.4], t),
        t,
    );
    let ball = finished(
        "the ball",
        ball_poled_z(0.21, Vec3::new(0.3, 0.95, 0.2), t),
        t,
    );
    for (what, run) in [
        ("prism ∪ ball", topo::union(&prism, &ball, t)),
        ("prism ∖ ball", topo::subtract(&prism, &ball, t)),
        ("ball ∪ prism", topo::union(&ball, &prism, t)),
    ] {
        if t.eps() == 1e-12 {
            assert!(
                matches!(&run, Err(BooleanError::ResultInvalid { findings })
                    if format!("{findings:?}").contains(SPAN_LIMIT)),
                "{what}: at ε = 1e-12 the run stops at its result's volume, on its arc's \
                 image: {:?}",
                run.map(|_| ())
            );
            continue;
        }
        builds_or_stops_past_the_join(what, run, t);
    }
}

/// The loft prism's volume in closed form: its section at height `z` is
/// `4 + 3v(1 − v)` square metres, `v = z/2`, so over `z ∈ [0, 2]` it holds
/// `2·(4 + 1/2) = 9`.
const PRISM_VOLUME: f64 = 9.0;

/// **Every operation of `a` and `b` builds a valid body, and their
/// volumes agree**: the operands and their common part are the closed
/// forms `volumes` states, the union and the common part together are
/// the two operands, and each difference its operand less the common
/// part.
fn every_op_builds_and_its_volumes_agree(
    what: &str,
    a: &topo::AtRestBody<f64>,
    b: &topo::AtRestBody<f64>,
    (a_is, b_is, common_is): (f64, f64, f64),
    t: Tol,
) {
    let volume = |body: &topo::AtRestBody<f64>| {
        topo::mass_properties(body, t, topo::test_support::pinned_resolution(t))
            .expect("the body measures")
            .met()
            .expect("the measure settles")
            .volume
    };
    let built = |run: Result<topo::BooleanResult<f64>, BooleanError>, op: &str| {
        let run = run.unwrap_or_else(|e| panic!("{what}: {op} builds: {e:?}"));
        let body = run
            .body()
            .unwrap_or_else(|| panic!("{what}: {op} is not empty"))
            .body
            .clone();
        assert_eq!(
            topo::validate_geometric(&body, t),
            Ok(()),
            "{what}: {op}: tier 3"
        );
        volume(&body)
    };
    let (va, vb) = (volume(a), volume(b));
    let joined = built(topo::union(a, b, t), "a ∪ b");
    let swapped = built(topo::union(b, a, t), "b ∪ a");
    let common = built(topo::intersect(a, b, t), "a ∩ b");
    let less = built(topo::subtract(a, b, t), "a ∖ b");
    let other = built(topo::subtract(b, a, t), "b ∖ a");
    let near = |x: f64, y: f64| (x - y).abs() < 1e-9;
    assert!(
        near(va, a_is) && near(vb, b_is) && near(common, common_is),
        "{what}: {va}, {vb} and ∩ {common} against the closed forms {a_is}, {b_is} and {common_is}"
    );
    assert!(
        common > 0.0
            && near(joined, swapped)
            && near(joined + common, va + vb)
            && near(less, va - common)
            && near(other, vb - common),
        "{what}: ∪ {joined} and {swapped}, ∩ {common}, ∖ {less} and {other} against {va} and {vb}"
    );
}

/// **A brick across the prism's wall**: the brick's planes meet the wall
/// in arcs the join carries, each plane's chord an arc of the same
/// carrier as the wall's. Across the flat wall at its rim the guard reads
/// each of the wall's pairs off its listing and clears it, the join
/// completes, the inside/outside test crosses the wall, and every
/// operation builds a valid body whose volumes agree: the union and the
/// common part together are the two operands, the differences each
/// operand less the common part. Across the
/// flared wall the plane × spline certificate holds the chord, on the
/// wall's image of the arc built on the arc's own knots, and the union
/// builds or stops past the join (`builds_or_stops_past_the_join`).
///
/// Red against: a carried chord refused on a planar face; the join
/// reading a plane × spline germ through a frame.
#[test]
fn a_brick_across_a_lofted_wall_is_joined_on_its_carried_arcs() {
    let t = Tol::witness();
    let prism = finished("the loft prism", loft_prism(t), t);
    let brick = |x, y, z| {
        finished(
            "the brick",
            topo::test_support::brick_with_fresh_keys::<f64>(x, y, z, t),
            t,
        )
    };
    let flat = brick((-0.25, 0.25), (0.75, 1.25), (-0.25, 0.25));
    let report = topo::test_support::section_report(topo::BooleanOp::Union, &prism, &flat, t)
        .expect("the reduction reads");
    let cleared: Vec<_> = report
        .iter()
        .filter(|(fa, _, verdict)| {
            matches!(prism.face_surface(*fa), Ok(geom::Surface::Nurbs(_)))
                && verdict.starts_with("Ok(")
        })
        .collect();
    assert!(
        !cleared.is_empty(),
        "the flat wall: the brick crosses it, and the guard clears its pairs: {report:?}"
    );
    // The brick holds `[−0.25, 0.25] × [0.75, 1] × [0, 0.25]` of the
    // prism, inside its flat wall `y = 1` and above its floor.
    every_op_builds_and_its_volumes_agree(
        "the flat wall's brick",
        &prism,
        &flat,
        (PRISM_VOLUME, 0.125, 0.5 * 0.25 * 0.25),
        t,
    );
    let flared = brick((-0.25, 0.35), (-1.3, -0.8), (0.75, 1.25));
    builds_or_stops_past_the_join(
        "the flared wall's brick",
        topo::union(&prism, &flared, t),
        t,
    );
}

/// **A brick wholly inside the flat wall's face closes a ring on the
/// wall**: its four planes meet the wall in a closed loop of four
/// carried arcs, and the chord that closes the loop walls an island off
/// the wall, wound by paths along the wall's own iso curves. Every
/// operation passes the join and the inside/outside test; at the witness
/// ε the result's volume reads no ring on a curved face
/// (`VolumeUncomputable { source: RingOnCurvedFace }`).
///
/// Red against: a ring lane with no winding on a spline wall, where each
/// run refused `CurvedBooleanUnsupported` naming the wall. Which way
/// round the island winds is not read here, since the stop comes before
/// any reader of the wall's two faces: topo's
/// `a_spline_wall_island_winds_as_its_corners_turn_about_the_outward_normal`
/// holds it.
#[test]
fn a_brick_inside_a_lofted_walls_face_closes_a_ring_on_the_wall() {
    let t = Tol::witness();
    let prism = finished("the loft prism", loft_prism(t), t);
    let brick = finished(
        "the brick",
        topo::test_support::brick_with_fresh_keys::<f64>(
            (-0.25, 0.25),
            (0.75, 1.25),
            (0.75, 1.25),
            t,
        ),
        t,
    );
    for (what, run) in [
        ("prism ∪ brick", topo::union(&prism, &brick, t)),
        ("prism ∖ brick", topo::subtract(&prism, &brick, t)),
        ("prism ∩ brick", topo::intersect(&prism, &brick, t)),
        ("brick ∪ prism", topo::union(&brick, &prism, t)),
        ("brick ∖ prism", topo::subtract(&brick, &prism, t)),
    ] {
        builds_or_stops_past_the_join(what, run, t);
    }
}

/// **A fork with two prongs inside the flat wall's face closes two
/// rings on the wall**: when the first island is walled off, the other
/// prong's pierce rings are bystanders on the wall, each placed out of
/// the island by a path on the wall. The union passes the join and the
/// inside/outside test.
///
/// Red against: a re-homing with no reading on a spline wall, where the
/// first island's chord refused `RingIslandUnread` naming the wall.
#[test]
fn a_fork_inside_a_lofted_walls_face_closes_two_rings_on_the_wall() {
    let t = Tol::witness();
    let prism = finished("the loft prism", loft_prism(t), t);
    let brick = |x, y| {
        finished(
            "a brick",
            topo::test_support::brick_with_fresh_keys::<f64>(x, y, (0.75, 1.25), t),
            t,
        )
    };
    let joined = |a: &topo::AtRestBody<f64>, b: &topo::AtRestBody<f64>| {
        topo::union(a, b, t)
            .expect("two bricks sharing a face unite")
            .body()
            .expect("a union is never empty")
            .body
            .clone()
    };
    let bridge = brick((-0.6, 0.6), (1.5, 1.8));
    let fork = joined(
        &joined(&brick((-0.6, -0.3), (0.75, 1.5)), &bridge),
        &brick((0.3, 0.6), (0.75, 1.5)),
    );
    builds_or_stops_past_the_join("prism ∪ fork", topo::union(&prism, &fork, t), t);
}

/// **A fork with one prong inside the flat wall's face and one across
/// its bottom rim refuses by name**: the rim prong's chords run from the
/// wall's rim back to it, so the face one of them walls off is bounded
/// by the wall's own rim edges beside the chords, and re-homing the
/// inside prong's rings against that face reads a rim edge, which is no
/// certified section of the wall. `RingIslandUnread` naming a spline
/// face, in `prism ∪ fork` and `prism ∖ fork`
/// (`work/sectarms/re-homing-a-ring-on-a-spline-wall-refuses-where-the-new-face-holds-a-rim-edge.md`).
#[test]
fn a_fork_inside_and_across_the_rim_of_a_lofted_wall_refuses_its_re_homing_by_name() {
    let t = Tol::witness();
    let prism = finished("the loft prism", loft_prism(t), t);
    let brick = |x, y, z| {
        finished(
            "a brick",
            topo::test_support::brick_with_fresh_keys::<f64>(x, y, z, t),
            t,
        )
    };
    let joined = |a: &topo::AtRestBody<f64>, b: &topo::AtRestBody<f64>| {
        topo::union(a, b, t)
            .expect("two bricks sharing a face unite")
            .body()
            .expect("a union is never empty")
            .body
            .clone()
    };
    let z = (0.75, 1.25);
    let fork = joined(
        &joined(
            &brick((-0.6, -0.3), (0.75, 1.5), z),
            &brick((-0.6, 0.6), (1.5, 1.8), z),
        ),
        &brick((0.3, 0.6), (0.75, 1.5), (-0.25, 1.25)),
    );
    for (what, run) in [
        ("prism ∪ fork", topo::union(&prism, &fork, t)),
        ("prism ∖ fork", topo::subtract(&prism, &fork, t)),
    ] {
        let refusal = run.expect_err("the re-homing reads no rim edge");
        let BooleanError::Join(join) = &refusal else {
            panic!("{what}: the join refuses the re-homing: {refusal:?}");
        };
        assert!(
            matches!(
                join.error(),
                JoinError::RingIslandUnread {
                    kind: geom::SurfaceKind::Nurbs,
                    ..
                }
            ),
            "{what}: the re-homing names the wall: {refusal:?}"
        );
    }
}

/// **A slab round the prism closes a ring on each of its big faces**:
/// the slab `x, y ∈ [−3, 3]`, `z ∈ [0.75, 1.25]` meets the prism's four
/// walls in a closed loop of four carried arcs on its top and on its
/// bottom. Each loop is a ring of a planar face, whose island is wound
/// on the face's own plane by the arcs' own areas, the closing chord's
/// with them. Every operation, in either order, passes the join and the
/// inside/outside test, and builds: the volumes agree.
///
/// Red against: a ring lane that closes a carried chord on a curved face
/// alone, where `prism ∪ slab` and `slab ∖ prism` refused
/// `CurvedBooleanUnsupported` naming the slab's plane; a planar winding
/// with no term for a spline edge.
#[test]
fn a_slab_round_the_prism_closes_a_ring_on_each_of_its_big_faces() {
    let t = Tol::witness();
    let prism = finished("the loft prism", loft_prism(t), t);
    let slab = finished(
        "the slab",
        topo::test_support::brick_with_fresh_keys::<f64>((-3.0, 3.0), (-3.0, 3.0), (0.75, 1.25), t),
        t,
    );
    // The slab holds the prism over `z ∈ [0.75, 1.25]`, `v ∈ [3/8, 5/8]`:
    // `2·∫(4 + 3v − 3v²) dv = 2·(1 + 3·[v²/2 − v³/3]) = 2.3671875`.
    let between = |v: f64| v * v / 2.0 - v * v * v / 3.0;
    let common = 2.0 * (1.0 + 3.0 * (between(0.625) - between(0.375)));
    every_op_builds_and_its_volumes_agree(
        "the slab",
        &prism,
        &slab,
        (PRISM_VOLUME, 36.0 * 0.5, common),
        t,
    );
}
