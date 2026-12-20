//! **A moving cap whose normal has no zero component**: a brick whose
//! top cap is `z = h + s·x + r·y`, `h` the box, read over the box and at
//! members across it.
//!
//! The cap moves along `z` and not along its normal, so the height its
//! vertices share has a part IN the cap's plane, which no reading across
//! the normal drops. The turn's enclosure here is as wide as the box
//! makes it under every spelling measured (the three-component dot, the
//! dot across the normal, a stored frame), so these rows hold what is
//! true of it, not a width: every read is a member's, and the turn's
//! enclosure holds the members' turn
//! (`work/boxfinish/a-moving-face-whose-normal-has-no-zero-component-reads-its-side-only-over-a-narrow-box.md`).

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use super::*;

/// The brick over `[0, 1]²` whose top cap is `z = top + s·x + r·y`,
/// every edge's line stated from its start along its exact unit
/// direction (as `lined_brick`), every stated normal negated where
/// `inside_out`. Generic over the scalar so an `f64` member is the
/// same construction.
fn tilted<T: Decide + crate::props::AtRestPolicy>(
    top: T,
    (s, r): (f64, f64),
    inside_out: bool,
    tol: Tol,
) -> Body<T> {
    let iv = T::from_f64;
    let twin = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
    let mut body = Body::<T>::new();
    prism_ops(
        &mut body,
        &SQUARE,
        (0.0, 1.0),
        |x, y, z| {
            Point3::new(
                iv(x),
                iv(y),
                if z == 1.0 {
                    top + iv(s * x + r * y)
                } else {
                    iv(z)
                },
            )
        },
        FaceGeometry::Declined,
        tol,
    );
    let sign = if inside_out { -1.0 } else { 1.0 };
    for (face, _) in twin.faces() {
        let Ok(&Surface::Plane { frame, .. }) = twin.proven_face(face).surface() else {
            panic!("a brick's face is planar");
        };
        let (mut normal, mut u_ref) = (frame.axis(), frame.u_ref());
        if normal.z > 0.5 {
            normal = Vec3::new(-s, -r, 1.0).normalize();
            u_ref = Vec3::new(1.0, 0.0, s).normalize();
        }
        let corner = body.proven_face(face).edges()[0].ends[0];
        let origin = *body
            .get_vertex(corner)
            .and_then(|v| body.get_point(v.point))
            .expect("the twin's keys");
        body.set_face_surface(
            face,
            FaceSurface::New {
                surface: Surface::Plane {
                    frame: geom::Frame::new(origin, normal.map(|x| iv(sign * x)), u_ref.map(iv)),
                },
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .expect("the face takes its plane");
    }
    let mut stated = std::collections::BTreeSet::new();
    for (face, _) in twin.faces() {
        for e in twin.proven_face(face).edges() {
            let plus = twin
                .edges
                .get(e.edge)
                .and_then(|edge| edge.claim(e.half))
                .expect("the twin's half claims its edge")
                .plus;
            if !plus || !stated.insert(e.edge) {
                continue;
            }
            let at = |b: &Body<f64>, v| {
                *b.get_point(b.get_vertex(v).expect("a vertex").point)
                    .expect("a point")
            };
            let (p0, p1) = (at(&twin, e.ends[0]), at(&twin, e.ends[1]));
            let ends = e.ends.map(|v| {
                *body
                    .get_point(body.get_vertex(v).expect("the twin's keys").point)
                    .expect("a point")
            });
            let mut spec = geom_brep::EdgeCurveSpec::line_between(ends[0], ends[1]);
            if p0.z == p1.z {
                // Horizontal: its exact direction at unit height.
                let lift = |p: Point3<f64>| {
                    Point3::new(p.x, p.y, if p.z == 1.0 { s * p.x + r * p.y } else { 0.0 })
                };
                let d = lift(p1) - lift(p0);
                let len = d.norm();
                spec.carrier = geom::Curve3::line(
                    ends[0],
                    // A chord over its length, each an `f64` constant of the row.
                    geom_core::UnitVec3::checked((d / len).map(iv)),
                );
                spec.param_end = iv(len);
            } else {
                // Upright: up `z`, as long as its top end stands.
                let (base, sgn) = if p0.z == 0.0 { (p0, 1.0) } else { (p1, -1.0) };
                spec.carrier = geom::Curve3::line(
                    ends[0],
                    geom_core::UnitVec3::checked(Vec3::new(0.0, 0.0, sgn).map(iv)),
                );
                spec.param_end = top + iv(s * base.x + r * base.y);
            }
            // Where the stated line does not certify over the box, the
            // minted one stays.
            let _ = body.set_edge_curve(e.edge, spec, tol);
        }
    }
    body
}

/// `read` on [`tilted`] at the symbolic box scalar, its height over
/// `1 ± half`.
fn over_tilted<R>(
    half: f64,
    tilt: (f64, f64),
    inside_out: bool,
    read: impl FnOnce(&Body<Boxed>, Band) -> R,
) -> R {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    geom_core::sym::with_session(budget, || {
        let top = Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id("tilted_cap_top")),
            Interval::from_bounds(1.0 - half, 1.0 + half),
            1.0 - half,
            1.0 + half,
        );
        read(&tilted(top, tilt, inside_out, tol), band)
    })
    .0
}

const TILTS: [(f64, f64); 3] = [(0.0, 0.0), (0.3, 0.2), (-0.45, 0.6)];

/// A tilt whose boxes answer on a later aim than their witness.
/// Measured, not constructed (main `597a26167`, the read door open):
/// over (0.6, −0.45) the box answers `Out` on aim 1 at ±0.2 to ±0.5,
/// its `f64` witness on aim 0, and no box over `TILTS` answers on
/// another aim than its witness's. The read door made the first aim
/// decide over the boxes `TILTS` used to reroute, so a sym change that
/// tightens what the first aim reads can remove this witness too. The
/// rows that read it keep their floors, so they then fail rather than
/// pass empty.
const REROUTING: (f64, f64) = (0.6, -0.45);

/// `TILTS` and [`REROUTING`].
const REROUTING_TILTS: [(f64, f64); 4] = [TILTS[0], TILTS[1], TILTS[2], REROUTING];

/// **Every member reads what the box reads**: for each tilt
/// and orientation, the box's own aims read no wrong side, and the
/// reader's answer, where it answers, is every sampled member's
/// (members across the box, at its ends, and the `f64` body read at
/// each). Prints what reads, per width.
#[test]
fn a_tilted_boxed_cap_reads_only_its_members_side() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    for tilt in TILTS {
        // Upright only: an inside-out brick's own aims step out of their
        // faces and read nothing.
        for inside_out in [false] {
            let (want, wrong) = if inside_out {
                ("Ok(Side(In))", "Side(Out)")
            } else {
                ("Ok(Side(Out))", "Side(In)")
            };
            for half in [0.05, 0.1, 0.15, 0.25, 0.35, 0.45] {
                for f in [-1.0, -0.5, 0.0, 0.5, 1.0] {
                    let member = tilted::<f64>(1.0 + f * half, tilt, inside_out, tol);
                    let got = aimed_rays_report(&member, band);
                    if got != [want] {
                        println!(
                            "member {tilt:?} io={inside_out} at {}: {got:?}",
                            1.0 + f * half
                        );
                    }
                    for g in &got {
                        assert!(!g.contains(wrong), "member: {g}");
                    }
                }
                let (each, rays) = over_tilted(half, tilt, inside_out, |b, band| {
                    (each_aim_report(b, band), aimed_rays_report(b, band))
                });
                let reads = each
                    .iter()
                    .filter(|r| r.ends_with(&format!(": {want}")))
                    .count();
                for r in &each {
                    assert!(!r.contains(wrong), "{tilt:?} io={inside_out} ±{half}: {r}");
                }
                assert!(
                    rays[0] == want || rays[0].starts_with("Ok(Unread"),
                    "{tilt:?} io={inside_out} ±{half}: {rays:?}"
                );
                println!(
                    "tilt {tilt:?} inside_out {inside_out} ±{half}: {reads}/6 aims read; reader: {}",
                    &rays[0][..rays[0].len().min(60)]
                );
            }
        }
    }
}

/// **A tilted moving cap's turn holds its members'**: about
/// a point of the cap `±2π`, about a point beside it `0`, the
/// enclosure printed for its width.
#[test]
fn a_tilted_moving_caps_turn_holds_its_members() {
    use crate::solid_contain::planar_turn;
    let tau = core::f64::consts::TAU;
    for tilt in TILTS {
        for (what, x, turns) in [
            ("inside", 0.37, 1.0),
            ("beside", 1.5, 0.0),
            ("near", 0.999, 1.0),
        ] {
            for half in [0.05, 0.25, 0.45] {
                let turn = over_tilted(half, tilt, false, |body, _| {
                    let (face, normal) = top_cap(body, geom_core::Bounds::lo);
                    // The cap's corner over the origin carries `top` itself.
                    let corner = body
                        .proven_face(face)
                        .edges()
                        .iter()
                        .map(|e| {
                            *body
                                .get_point(body.get_vertex(e.ends[0]).unwrap().point)
                                .unwrap()
                        })
                        .find(|c| {
                            geom_core::Bounds::hi(c.x) == 0.0 && geom_core::Bounds::hi(c.y) == 0.0
                        })
                        .expect("a corner over the origin");
                    let height = corner.z + Boxed::from_f64(tilt.0 * x + tilt.1 * 0.41);
                    let p = Point3::new(Boxed::from_f64(x), Boxed::from_f64(0.41), height);
                    planar_turn(body, face, normal, p).expect("four lines")
                });
                let (lo, hi) = (geom_core::Bounds::lo(turn), geom_core::Bounds::hi(turn));
                let want = turns * tau;
                assert!(
                    lo <= want && want <= hi,
                    "{tilt:?} {what} ±{half}: [{lo}, {hi}] misses {want}"
                );
                println!(
                    "turn {tilt:?} {what} ±{half}: [{lo}, {hi}] width {:e}",
                    hi - lo
                );
            }
        }
    }
}

/// **The `f64` turn's decision against the three-component form**: cap vertices jittered off the plane by up to the band, points
/// from deep inside to a nanometre off an edge or a vertex; the two
/// forms' `|turn| > π` must agree everywhere, and how far apart the two
/// turns lie is printed. A counterexample search: it goes red only on a
/// point where the two forms decide differently.
#[test]
fn the_f64_turn_decides_as_the_three_component_form_did() {
    use crate::solid_contain::planar_turn;
    let tol = Tol::witness();
    let mut rng = test_utils::fuzz::start("planar_turn_forms");
    let replay = test_utils::fuzz::replay();
    let mut next = move || rng.unit();
    let points = test_utils::fuzz::scaled(4_000);
    let (mut worst, mut n) = (0.0_f64, 0);
    for tilt in TILTS {
        let body = tilted::<f64>(1.0, tilt, false, tol);
        // Jitter the cap's four vertices off its plane by up to 1e-9.
        let (face, normal) = top_cap(&body, |z| z);
        let mut jittered = body.clone();
        for e in body.proven_face(face).edges() {
            let v = jittered.get_vertex(e.ends[0]).expect("a vertex").point;
            let p = *jittered.get_point(v).expect("a point");
            *jittered.points.get_mut(v).expect("a point") = p + normal * ((next() - 0.5) * 2e-9);
        }
        let corners: Vec<Point3<f64>> = jittered
            .proven_face(face)
            .edges()
            .iter()
            .map(|e| {
                *jittered
                    .get_point(jittered.get_vertex(e.ends[0]).unwrap().point)
                    .unwrap()
            })
            .collect();
        let old = |p: Point3<f64>| {
            let mut t = 0.0;
            for i in 0..corners.len() {
                let (u, w) = (corners[i] - p, corners[(i + 1) % corners.len()] - p);
                t += normal.dot(u.cross(w)).atan2(u.dot(w));
            }
            t
        };
        for _ in 0..points {
            let scale = [0.5, 1e-3, 1e-6, 1e-9][(next() * 4.0) as usize];
            let (x, y) = match (next() * 3.0) as usize {
                0 => (next(), next()),
                1 => (
                    (next() - 0.5) * scale + f64::from(u8::from(next() < 0.5)),
                    next(),
                ),
                _ => (
                    (next() - 0.5) * scale + f64::from(u8::from(next() < 0.5)),
                    (next() - 0.5) * scale + f64::from(u8::from(next() < 0.5)),
                ),
            };
            let p = Point3::new(x, y, 1.0 + tilt.0 * x + tilt.1 * y);
            let new = planar_turn(&jittered, face, normal, p).expect("four lines");
            let was = old(p);
            n += 1;
            assert_eq!(
                new.abs() > core::f64::consts::PI,
                was.abs() > core::f64::consts::PI,
                "{tilt:?} at ({x}, {y}): new {new}, old {was} ({replay})"
            );
            worst = worst.max((new - was).abs());
        }
    }
    println!("f64 turn: {n} points, worst |new − old| = {worst:e}");
}

/// **Unanswered over a box: one escalation, the reader's, the same on one
/// thread and on many.** Over a box wide enough that no aimed ray of the
/// tilted cap reads its side and the volume refuses, the open frame
/// holds exactly one escalation, under `side_read`, and no verdict: nothing
/// of any ray. Read four times on this thread and once on each of four
/// threads, the records are equal. Red where an attempt's escalation or
/// step reaches the frame, or where the question's escalation rests on
/// what ran where.
///
/// The box is measured, not constructed (main `597a26167`, the read door
/// open). At ±0.5 over (−0.45, 0.6), no ray reads. At ±0.45, the read
/// door's enclosures let the first aim answer `Out`. A sym change that
/// reads tighter can answer this box too, and the row then fails on its
/// first assertion rather than passing empty. Every member is an upright
/// brick whose side at infinity is `Out`. The row asserts this, so a box
/// that comes to answer has one right answer to give.
#[test]
fn an_unanswered_side_reading_leaves_one_escalation_on_one_thread_and_many() {
    let read = |half: f64, tilt| {
        over_tilted(half, tilt, false, |body, band| {
            let sel = SolidFaces::of(body, body.solids().next().expect("a solid").0)
                .expect("the solid's faces select");
            let scope = geom_core::k_stats::Bracket::open();
            let read = side_at_infinity(body, &sel, band, || {
                Err::<SolidContainment, _>(VolumeUnasked)
            });
            (format!("{read:?}"), scope.finish())
        })
    };
    // The widest box of the tilt the tilted-cap rows read, where no ray
    // reads: found by its own report, and asserted below.
    let (half, tilt) = (0.5, (-0.45, 0.6));
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    for f in [-1.0, -0.5, 0.0, 0.5, 1.0] {
        let top = 1.0 + f * half;
        let lowest = top + tilt.0.min(0.0) + tilt.1.min(0.0);
        assert!(
            lowest > 0.0,
            "the member at {f} is upright: its cap's lowest corner {lowest}"
        );
        assert_eq!(
            side_and_route(&tilted::<f64>(top, tilt, false, tol), band),
            (Some(SolidContainment::Out), Some(0)),
            "the member at {f} reads Out on its first aim"
        );
    }
    let (text, log) = read(half, tilt);
    assert!(
        text.starts_with("Ok(Err(Fallback"),
        "no ray and no volume reads at ±{half}, {tilt:?}: {text}"
    );
    assert!(log.verdicts.is_empty(), "no ray's step: {log:?}");
    assert_eq!(
        log.escalations
            .iter()
            .map(geom_core::k_stats::Escalation::predicate)
            .collect::<Vec<_>>(),
        [crate::side_reader::SIDE],
        "one escalation, the reader's: {log:?}"
    );
    let here: Vec<_> = (0..4).map(|_| read(half, tilt).1).collect();
    let there: Vec<_> = std::thread::scope(|s| {
        let jobs: Vec<_> = (0..4).map(|_| s.spawn(|| read(half, tilt).1)).collect();
        jobs.into_iter()
            .map(|j| j.join().expect("a reader thread"))
            .collect()
    });
    for r in here.iter().chain(&there) {
        assert_eq!(r, &log, "the same record on every thread");
    }
}

/// The side the reader reads off `body`'s first solid, its volume
/// refusing, and which attempt answered ([`geom_core::k_stats::door_watch`]).
fn side_and_route<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    band: Band,
) -> (Option<SolidContainment>, Option<usize>) {
    let watch = geom_core::k_stats::door_watch::watch();
    let sel = SolidFaces::of(body, body.solids().next().expect("a solid").0)
        .expect("the solid's faces select");
    let read = side_at_infinity(body, &sel, band, || {
        Err::<SolidContainment, _>(VolumeUnasked)
    });
    let at = watch.finish().first().map(|a| a.at);
    (read.ok().and_then(Result::ok), at)
}

/// **A side read over a box on another aim than its witness's is every
/// member's side**: where the tilted cap over a box answers on a later
/// aim than its nominal `f64` body does (its earlier aims undecided over
/// the box, and abandoned), the `f64` members across the box, at its ends
/// and inside it, read the side the box read. It pins the answer, not
/// the record: what the door hands its caller is a function of signs
/// definite over the box, so it is each member's. No mutant of what the
/// door records reds it (M1 and M5 leave it green; the record's row is
/// `review_a_box_answering_on_another_aim_holds_its_witness_record`).
/// Red where an attempt answers from a sign that is not definite over
/// the box, which some member reads the other way: an attempt that
/// claims a side its readings did not decide, which no type stops
/// (`read_in_turn`'s doc: the caller owes that argument). Its witnesses
/// are [`REROUTING`]'s, at ±0.25 to ±0.5 here. The ±0.5
/// box over (−0.45, 0.6), which no aim reads, is in the grid so that a
/// later aim that answers past its set-aside readings reaches the member
/// check rather than only the floor: a first aim that answers so leaves
/// nothing rerouted, and the floor is what reds.
#[test]
fn a_side_read_on_another_aim_is_every_members_side() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let mut rerouted = 0;
    for tilt in REROUTING_TILTS {
        let (_, witness_at) = side_and_route(&tilted::<f64>(1.0, tilt, false, tol), band);
        for half in [0.05, 0.1, 0.15, 0.25, 0.35, 0.45, 0.5] {
            let (side, at) = over_tilted(half, tilt, false, side_and_route);
            let Some(side) = side else { continue };
            if at == witness_at {
                continue;
            }
            rerouted += 1;
            for f in [-1.0, -0.5, 0.0, 0.123, 0.61, 1.0] {
                let member = tilted::<f64>(1.0 + f * half, tilt, false, tol);
                assert_eq!(
                    side_and_route(&member, band).0,
                    Some(side),
                    "{tilt:?} ±{half}: the box read {side:?} on aim {at:?} (the witness on \
                     {witness_at:?}); the member at {f} reads otherwise"
                );
            }
        }
    }
    assert!(
        rerouted > 0,
        "some box answers on another aim than its witness"
    );
}

/// The side the reader reads off `body`'s first solid, its volume
/// refusing, which attempt answered, and the record the read left.
fn side_route_and_record<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    band: Band,
) -> (
    Option<SolidContainment>,
    Option<usize>,
    geom_core::k_stats::Recorded,
) {
    let watch = geom_core::k_stats::door_watch::watch();
    let sel = SolidFaces::of(body, body.solids().next().expect("a solid").0)
        .expect("the solid's faces select");
    let scope = geom_core::k_stats::Bracket::open();
    let read = side_at_infinity(body, &sel, band, || {
        Err::<SolidContainment, _>(VolumeUnasked)
    });
    let log = scope.finish();
    let at = watch.finish().first().map(|a| a.at);
    (read.ok().and_then(Result::ok), at, log)
}

/// **A box that answers on another aim than its witness holds its
/// witness's record** (a reviewer's row; ERROR-DESIGN E6): where the
/// tilted cap over a box answers on a later aim than its nominal `f64`
/// body does, the frame open around the reader holds what the `f64`
/// body's holds, verdict for verdict, with no escalation and no mark: the
/// leaf's record does not part from its witness's on the reader's route.
/// Red on the merge base and wherever an attempt's steps reach the frame
/// (an attempt run on the caller's frame, or relogged superseded). It
/// reads [`REROUTING`] at ±0.2, ±0.25 and ±0.35, the boxes that answer
/// on another aim than their witness.
#[test]
fn review_a_box_answering_on_another_aim_holds_its_witness_record() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let mut rerouted = 0;
    for tilt in [REROUTING] {
        let (_, witness_at, witness_log) =
            side_route_and_record(&tilted::<f64>(1.0, tilt, false, tol), band);
        for half in [0.2, 0.25, 0.35] {
            let (side, at, log) = over_tilted(half, tilt, false, side_route_and_record);
            if side.is_none() || at == witness_at {
                continue;
            }
            rerouted += 1;
            assert_eq!(
                log, witness_log,
                "{tilt:?} ±{half}: the box answered on aim {at:?}, its witness on {witness_at:?}"
            );
        }
    }
    assert!(
        rerouted >= 3,
        "boxes that answer on another aim than their witness: {rerouted}"
    );
}

#[cfg(test)]
#[path = "side_reader_remeasure_rows.rs"]
mod remeasure;
