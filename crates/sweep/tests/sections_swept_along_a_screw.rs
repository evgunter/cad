//! **A section swept along a screw** (`sweep::screw_sweep`): rods, springs
//! and twisted bars as finished bodies, their volume, mesh and file, what a
//! long one costs beside a short one, and what is refused.
//!
//! ITS PROBE-GATED CODE IS NOT EXECUTED BY CI: it is one more scalar in a
//! test whose other scalars run on every merge, and it asks nothing of the
//! constants that the probe's sweep measures.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};
use std::collections::HashMap;

use geom::surfaces::screw::general_routes_of;
use geom_core::{Band, Decide, Interval, Point2, Point3, Sym, Tol, Vec2, Vec3};
use profile::{ConstructedProfile, Open, PlanarChain, SketchPlane, Start, ValidatedProfile};
use sweep::{RevolveAxis, ScrewSection, ScrewSweepError, ScrewSwept, screw_sweep};

/// M6 x 1: the major radius, the climb and the depth of the thread.
const R: f64 = 3.0e-3;
const P: f64 = 1.0e-3;
const DEPTH: f64 = 0.541_265_877e-3;

fn tol() -> Tol {
    Tol::witness()
}

fn p2<T: Decide>(x: f64, y: f64) -> Point2<T> {
    Point2::new(T::from_f64(x), T::from_f64(y))
}

/// The sketch's own `y` axis through `(x, 0)`.
fn axis<T: Decide>(x: f64) -> RevolveAxis<T> {
    RevolveAxis {
        origin: p2(x, 0.0),
        dir: Vec2::new(T::zero(), T::one()),
    }
}

fn outline<T: Decide>(at: &[(f64, f64)]) -> PlanarChain<T> {
    let mut path = Open
        .at(p2(at[0].0, at[0].1))
        .line_to(p2(at[1].0, at[1].1), tol())
        .unwrap();
    for &(x, y) in &at[2..] {
        path = path.line_to(p2(x, y), tol()).unwrap();
    }
    path.end(tol()).unwrap().chain
}

/// One climb of an M6 x 1 thread, its crest starting `slide` up the axis.
fn m6<T: Decide>(slide: f64) -> PlanarChain<T> {
    let at = |r: f64, h: f64| (r, slide + h * P);
    outline(&[
        at(R, 0.0),
        at(R, 0.125),
        at(R - DEPTH, 0.4375),
        at(R - DEPTH, 0.6875),
        at(R, 1.0),
    ])
}

/// The volume of one climb of it, by Pappus.
fn m6_climb() -> f64 {
    let low = R - DEPTH;
    let flank = PI * 0.3125 * (R * R + R * low + low * low) / 3.0;
    P * (PI * (0.125 * R * R + 0.25 * low * low) + 2.0 * flank)
}

fn polygon<T: Decide + geom::StoresFoot>(
    at: &[(f64, f64)],
    plane: SketchPlane<T>,
) -> ValidatedProfile<T> {
    let mut path = Open
        .at(p2(at[0].0, at[0].1))
        .line_to(p2(at[1].0, at[1].1), tol())
        .unwrap();
    for &(x, y) in &at[2..] {
        path = path.line_to(p2(x, y), tol()).unwrap();
    }
    ConstructedProfile::new(plane, vec![path.line_to(Start, tol()).unwrap().into()])
        .validate(tol())
        .unwrap()
}

/// A rectangle about `(x, 0)`.
fn box_at<T: Decide + geom::StoresFoot>(
    x: f64,
    (w, h): (f64, f64),
    plane: SketchPlane<T>,
) -> ValidatedProfile<T> {
    let (a, b) = (0.5 * w, 0.5 * h);
    polygon(&[(x - a, -b), (x + a, -b), (x + a, b), (x - a, b)], plane)
}

fn rod<T: Decide + topo::AtRestPolicy>(
    slide: f64,
    climb: f64,
    turns: f64,
) -> Result<ScrewSwept<T>, ScrewSweepError> {
    let chain = m6(slide);
    let section = ScrewSection::Around {
        outline: &chain,
        plane: SketchPlane::zx(),
        axis: axis(0.0),
    };
    screw_sweep(section, T::from_f64(climb), T::from_f64(turns), tol())
}

/// Square wire of a millimetre at five from the axis, two climbed a turn.
fn spring<T: Decide + topo::AtRestPolicy>(turns: f64) -> Result<ScrewSwept<T>, ScrewSweepError> {
    let wire = box_at(5.0e-3, (P, P), SketchPlane::zx());
    let section = ScrewSection::Beside {
        profile: &wire,
        axis: axis(0.0),
    };
    screw_sweep(section, T::from_f64(2.0e-3), T::from_f64(turns), tol())
}
const SPRING_TURN: f64 = P * P * TAU * 5.0e-3;

/// Every stage that a body is put through, on one body: tier 3, its volume
/// against `want` and its mesh, with no stage reading a wall the general
/// way.
fn stages(what: &str, swept: &ScrewSwept<f64>, want: f64) {
    let body = &swept.body;
    let ((), general) = general_routes_of(|| {
        topo::validate_geometric(body, tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        measures(what, swept, want);
        meshed(what, body, want);
    });
    assert!(general.is_empty(), "{what}: {general:?}");
}

/// The measure bounds the body, whose walls are fits: the sweep that they
/// describe lies within their certificates of them, so its volume is
/// within the stated bounds and the area times the most of those.
fn measures(what: &str, swept: &ScrewSwept<f64>, want: f64) {
    let measured = topo::mass_properties(
        &swept.body,
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .unwrap_or_else(|e| panic!("{what}: {e}"))
    .met()
    .expect("the resolution is met")
    .enclosure();
    let stray = strays(swept);
    assert!(
        stray > 0.0 && stray <= tol().eps() / 4.0,
        "{what}: {stray:e}"
    );
    let by = 1.001 * stray * measured.surface_area;
    assert!(
        measured.volume_lo - by <= want && want <= measured.volume_hi + by,
        "{what}: {measured:?} for {want:e}"
    );
    assert!(
        measured.volume_hi - measured.volume_lo <= 1e-6 * want,
        "{what}: {measured:?}"
    );
}

/// The most that any wall stands from its screw, proved again off the
/// finished body.
fn strays(swept: &ScrewSwept<f64>) -> f64 {
    let mut most: f64 = 0.0;
    for &face in swept.walls.iter().flatten().flatten() {
        let surface = swept.body.face_surface(face).unwrap();
        assert!(surface.screw().is_some(), "a wall knows its screw");
        let wall = surface.approx().unwrap();
        let proof = geom_brep::certify_screw(wall.description(), wall.fit(), wall.window(), tol())
            .expect("a wall keeps to its screw");
        most = most.max(proof.hull_sup);
    }
    most
}

/// Every mesh edge is walked once each way, and the mesh holds the volume.
fn meshed(what: &str, body: &topo::AtRestBody<f64>, want: f64) {
    let mesh = mesh::tessellate(body, 1.0e-4, tol()).unwrap_or_else(|e| panic!("{what}: {e}"));
    let mut open: HashMap<(u32, u32), i64> = HashMap::new();
    let mut volume = 0.0;
    for t in mesh.patches.iter().flat_map(|p| &p.triangles) {
        let [a, b, c] = t.map(|i| mesh.positions[i as usize] - Point3::origin());
        volume += a.dot(b.cross(c)) / 6.0;
        for (i, j) in [(0, 1), (1, 2), (2, 0)] {
            *open.entry((t[i], t[j])).or_default() += 1;
            *open.entry((t[j], t[i])).or_default() -= 1;
        }
    }
    assert!(
        !open.is_empty() && open.values().all(|n| *n == 0),
        "{what}: open"
    );
    assert!(
        (volume - want).abs() <= 0.05 * want,
        "{what}: {volume:e} meshed"
    );
}

/// *Red where* a wall's stage reads its turns and not its section, a wall
/// strays, the walls' normals point in, or the ends do not close.
#[test]
fn a_rod_and_a_spring_of_a_turn_stand_through_every_stage() {
    let (built, general) = general_routes_of(|| (rod::<f64>(0.0, P, 1.0), spring::<f64>(1.0)));
    assert!(general.is_empty(), "{general:?}");
    let (rod, spring) = (built.0.unwrap(), built.1.unwrap());
    assert_eq!(rod.body.faces().count(), 6);
    stages("rod", &rod, m6_climb());
    stages("spring", &spring, SPRING_TURN);
}

#[test]
fn a_long_rod_stands_through_every_stage() {
    for turns in [3.0, 20.0, 40.0] {
        let (built, general) = general_routes_of(|| rod::<f64>(0.0, P, turns));
        assert!(general.is_empty(), "{turns}: {general:?}");
        stages("rod", &built.unwrap(), turns * m6_climb());
    }
}

/// The same of a spring.
#[test]
fn a_long_spring_stands_through_every_stage() {
    for turns in [3.0, 20.0, 40.0] {
        let (built, general) = general_routes_of(|| spring::<f64>(turns));
        assert!(general.is_empty(), "{turns}: {general:?}");
        stages("spring", &built.unwrap(), turns * SPRING_TURN);
    }
}

/// **Points asked of a long body**, by what its section says of them: at a
/// distance from the axis and a height over the climb that the point's own
/// turn brings it to, `holds` says whether the section holds it. `flank` is
/// a place of it on a side of the section, each side of which is asked
/// close by. The points stand two climbs inside the ends, about the axis
/// (the world's `x`), and one that the section does not settle to twenty
/// microns is asked again elsewhere.
///
/// What `holds` says takes up `want` of the volume, so what the body says
/// at every point is that volume too.
fn asked(
    what: &str,
    swept: &ScrewSwept<f64>,
    (climb, turns, reach): (f64, f64, f64),
    holds: impl Fn(f64, f64) -> bool,
    flank: (f64, f64),
    want: f64,
) {
    let mut rng = test_utils::fuzz::start(what);
    let replay = test_utils::fuzz::replay();
    let at = |r: f64, turn: f64, h: f64| {
        Point3::new(h + climb * turn / TAU, -r * turn.sin(), r * turn.cos())
    };
    let settled = |r: f64, h: f64| {
        let d = 2.0e-5;
        let here = holds(r, h);
        let near = [(d, 0.0), (-d, 0.0), (0.0, d), (0.0, -d)];
        near.iter()
            .all(|(a, b)| holds((r + a).abs(), h + b) == here)
            .then_some(here)
    };
    let mut points = Vec::new();
    let whole = |rng: &mut test_utils::fuzz::Rng| climb * (2.0 + rng.below(36) as f64);
    assert!(turns >= 40.0);
    while points.len() < test_utils::fuzz::scaled(12) {
        let (r, h) = (reach * rng.unit().sqrt(), climb * rng.unit());
        if let Some(held) = settled(r, h) {
            points.push((held, at(r, rng.range(0.0, TAU), h + whole(&mut rng))));
        }
    }
    for side in [-1.0, 1.0] {
        let (r, h) = (flank.0, flank.1 + side * 30.0 * tol().eps());
        points.push((holds(r, h), at(r, rng.range(0.0, TAU), h + whole(&mut rng))));
    }
    let filled = (0..200_000)
        .filter(|_| holds(reach * rng.unit().sqrt(), climb * rng.unit()))
        .count() as f64
        / 200_000.0;
    let volume = filled * PI * reach * reach * climb;
    assert!((volume - want).abs() <= 0.02 * want, "{what}: {volume:e}");
    let band = Band::linear(tol()).unwrap();
    let faces = topo::SolidFaces::of_body(&swept.body).unwrap();
    let ((), general) = general_routes_of(|| {
        for (held, q) in points {
            let says = topo::point_in_solid_faces(&faces, q, band, tol());
            let right = match says {
                Ok(topo::SolidContainment::In) => held,
                Ok(topo::SolidContainment::Out) => !held,
                _ => false,
            };
            assert!(right, "{what}: {q:?} is {says:?}, held {held}, {replay}");
        }
    });
    assert!(general.is_empty(), "{what}: {general:?}");
}

/// *Red where* a ray misses a crossing of a long thread or finds one that is
/// not there, or no ray settles.
#[test]
fn a_long_rod_says_what_it_holds() {
    let (rod, general) = general_routes_of(|| rod::<f64>(0.0, P, 40.0));
    assert!(general.is_empty(), "{general:?}");
    let low = R - DEPTH;
    let out = |h: f64| {
        let h = (h / P).rem_euclid(1.0);
        let fall = DEPTH / 0.3125;
        match h {
            h if h < 0.125 => R,
            h if h < 0.4375 => R - fall * (h - 0.125),
            h if h < 0.6875 => low,
            h => low + fall * (h - 0.6875),
        }
    };
    asked(
        "a long rod",
        &rod.unwrap(),
        (P, 40.0, 1.2 * R),
        |r, h| r < out(h),
        (R - 0.5 * DEPTH, 0.281_25 * P),
        m6_climb(),
    );
}

/// The same of a spring.
#[test]
fn a_long_spring_says_what_it_holds() {
    let (spring, general) = general_routes_of(|| spring::<f64>(40.0));
    assert!(general.is_empty(), "{general:?}");
    let climb = 2.0 * P;
    let holds = |r: f64, h: f64| {
        let h = (h / climb + 0.5).rem_euclid(1.0) - 0.5;
        (r - 5.0e-3).abs() < 0.5 * P && (h * climb).abs() < 0.5 * P
    };
    asked(
        "a long spring",
        &spring.unwrap(),
        (climb, 40.0, 6.5e-3),
        holds,
        (5.2e-3, 0.5 * P),
        SPRING_TURN,
    );
}

/// The start angle is where the section stands along the axis: at each of
/// 24 about the turn, eight to a test, a rod of twenty turns builds and
/// measures as the body turned.
fn starts_at(angles: core::ops::Range<u8>) {
    for k in angles {
        let slide = P * f64::from(k) / 24.0;
        let (rod, general) = general_routes_of(|| rod::<f64>(slide, P, 20.0));
        let rod = rod.unwrap_or_else(|e| panic!("{k} of 24: {e}"));
        assert!(general.is_empty(), "{k}: {general:?}");
        measures(&format!("{k} of 24"), &rod, 20.0 * m6_climb());
    }
}

#[test]
fn a_rod_of_twenty_turns_starts_at_any_angle_of_the_first_third() {
    starts_at(0..8);
}

#[test]
fn a_rod_of_twenty_turns_starts_at_any_angle_of_the_second_third() {
    starts_at(8..16);
}

#[test]
fn a_rod_of_twenty_turns_starts_at_any_angle_of_the_last_third() {
    starts_at(16..24);
}

/// **A longer screw asks no more questions**: the verdicts of a finish are
/// as many for eleven turns as for one.
#[test]
fn a_longer_screw_is_decided_by_no_more_questions() {
    let asked = |turns: f64| {
        let bracket = geom_core::k_stats::Bracket::open();
        rod::<f64>(0.0, P, turns).unwrap();
        bracket.finish().verdicts.len()
    };
    let (one, eleven) = (asked(1.0), asked(11.0));
    assert!(
        eleven <= one + one / 10,
        "{one} for a turn, {eleven} for eleven"
    );
}

/// Part of a turn, the hand, the side of the axis that the section stands
/// on, and an axis that is no coordinate axis.
#[test]
fn either_hand_and_either_side_of_a_leaning_axis() {
    let plane = sweep::test_support::sketch_from_axes(
        Point3::new(0.11, -0.07, 0.05),
        Vec3::new(2.0, 1.0, -2.0),
        Vec3::new(1.0, 2.0, 2.0),
        tol(),
    );
    for (climb, side) in [(P, 1.0), (P, -1.0), (-P, 1.0), (-P, -1.0)] {
        let wire = box_at(4.0e-3 * side, (P, 0.6 * P), plane);
        let section = ScrewSection::Beside {
            profile: &wire,
            axis: axis(0.0),
        };
        let what = format!("climb {climb}, side {side}");
        let turns = 0.4;
        let swept =
            screw_sweep(section, climb, turns, tol()).unwrap_or_else(|e| panic!("{what}: {e}"));
        stages(&what, &swept, 0.6 * P * P * TAU * 4.0e-3 * turns);
        // The hand is the wall's own: a point of it a quarter turn on.
        let face = swept.walls[0][0][0];
        let screw = swept
            .body
            .face_surface(face)
            .unwrap()
            .screw()
            .unwrap()
            .screw;
        assert_eq!(screw.climb.to_bits(), climb.to_bits(), "{what}");
    }
}

/// A square bar twisted about an axis that crosses it, off its middle, and
/// with a hole through it.
#[test]
fn a_bar_twists_about_an_axis_across_it() {
    let bar = |loops| {
        ConstructedProfile::new(SketchPlane::xy(), loops)
            .validate(tol())
            .unwrap()
    };
    let ring = |at: &[(f64, f64)]| {
        let mut path = Open
            .at(p2::<f64>(at[0].0, at[0].1))
            .line_to(p2(at[1].0, at[1].1), tol())
            .unwrap();
        for &(x, y) in &at[2..] {
            path = path.line_to(p2(x, y), tol()).unwrap();
        }
        path.line_to(Start, tol()).unwrap().into()
    };
    let (a, h) = (4.0e-3, 1.0e-3);
    let square = |h: f64| [(-h, -h), (h, -h), (h, h), (-h, h)];
    for (holes, area) in [(false, 4.0 * a * a), (true, 4.0 * (a * a - h * h))] {
        let mut loops = vec![ring(&square(a))];
        if holes {
            loops.push(ring(&square(h)));
        }
        let profile = bar(loops);
        let section = ScrewSection::Across {
            profile: &profile,
            at: p2(1.0e-3, 0.5e-3),
        };
        let swept = screw_sweep(section, 0.08, 0.25, tol()).unwrap();
        stages("bar", &swept, area * 0.02);
    }
}

/// Round wire, whose section is a loop of one segment, and a thread whose
/// root is rounded: an arc that runs smoothly into its flanks.
#[test]
fn a_section_of_arcs_is_swept() {
    let wire = ConstructedProfile::new(
        SketchPlane::zx(),
        vec![
            profile::circle(p2(5.0e-3, 0.0), 0.5e-3, tol())
                .unwrap()
                .loop_,
        ],
    )
    .validate(tol())
    .unwrap();
    let section = ScrewSection::Beside {
        profile: &wire,
        axis: axis(0.0),
    };
    let swept = screw_sweep(section, 2.0e-3, 1.0, tol()).unwrap();
    assert_eq!(swept.walls[0].concat().len(), 2, "one circle, two walls");
    stages("round wire", &swept, PI * 0.25 * P * P * TAU * 5.0e-3);

    let chain = rounded_root();
    let section = ScrewSection::Around {
        outline: &chain,
        plane: SketchPlane::zx(),
        axis: axis(0.0),
    };
    let swept = screw_sweep(section, P, 1.0, tol()).unwrap();
    // The disc of the outline's radius, integrated along one climb.
    let (r, half) = (0.144e-3, 30.0_f64.to_radians());
    let depth = 0.4e-3;
    let ring = |lo: f64, hi: f64, f: &dyn Fn(f64) -> f64| {
        let n = 4000;
        let h = (hi - lo) / f64::from(n);
        let sum: f64 = (0..n)
            .map(|k| f(lo + (f64::from(k) + 0.5) * h).powi(2))
            .sum();
        PI * sum * h
    };
    let end = r * half.cos();
    let up = depth - r + r * half.sin();
    let run = up * half.tan();
    let want = 2.0 * ring(0.0, end, &|z| R - depth + r - (r * r - z * z).sqrt())
        + 2.0 * ring(0.0, run, &|z| R - z / half.tan())
        + PI * R * R * (P - 2.0 * (end + run));
    stages("rounded root", &swept, want);
}

/// One climb with a root of radius 0.144 mm, tangent to flanks that lean
/// thirty degrees.
fn rounded_root() -> PlanarChain<f64> {
    let (r, half, depth) = (0.144e-3, 30.0_f64.to_radians(), 0.4e-3);
    let end = r * half.cos();
    let up = depth - r + r * half.sin();
    let run = up * half.tan();
    let mid = 0.5 * P;
    let foot = R - up;
    Open.at(p2(R, 0.0))
        .line_to(p2(R, mid - end - run), tol())
        .unwrap()
        .line_to(p2(foot, mid - end), tol())
        .unwrap()
        .tangent()
        .tangent_arc_to(p2(foot, mid + end), tol())
        .unwrap()
        .tangent()
        .line(up / half.cos(), tol())
        .unwrap()
        .line_to(p2(R, P), tol())
        .unwrap()
        .end(tol())
        .unwrap()
        .chain
}

/// The outline may start anywhere on the thread: midway up its crest, so
/// that its last leg runs straight on into its first, or be one leg.
#[test]
fn an_outline_starts_anywhere_on_its_thread() {
    let low = R - DEPTH;
    let split = outline::<f64>(&[
        (R, 0.0),
        (R, 0.0625 * P),
        (low, 0.375 * P),
        (low, 0.625 * P),
        (R, 0.9375 * P),
        (R, P),
    ]);
    let plain = outline::<f64>(&[(R, 0.0), (R, P)]);
    for (what, chain, want) in [
        ("split crest", &split, m6_climb()),
        ("plain", &plain, PI * R * R * P),
    ] {
        let section = ScrewSection::Around {
            outline: chain,
            plane: SketchPlane::zx(),
            axis: axis(0.0),
        };
        let swept = screw_sweep(section, P, 1.0, tol()).unwrap_or_else(|e| panic!("{what}: {e}"));
        stages(what, &swept, want);
    }
}

fn a_spring_at<T: Decide + topo::AtRestPolicy>() {
    let swept =
        spring::<T>(0.25).unwrap_or_else(|e| panic!("{}: {e}", core::any::type_name::<T>()));
    assert_eq!(swept.walls[0].len(), 4);
}

/// *Red where* a lane answers for `f64` alone.
#[test]
fn a_spring_builds_at_every_scalar_that_certifies() {
    a_spring_at::<Interval>();
    #[cfg(feature = "probe")]
    a_spring_at::<geom_core::k_stats::Probe>();
    a_spring_at::<Sym<f64>>();
    a_spring_at::<Sym<Interval>>();
}

/// The file holds each wall as its fit, and says how far the fits stand
/// from their screws.
#[test]
fn a_screws_file_states_what_its_walls_approximate() {
    let swept = spring::<f64>(0.25).unwrap();
    let step =
        step_export::step_string(&swept.body, &step_export::StepOptions::default(), tol()).unwrap();
    assert_eq!(step.matches("B_SPLINE_SURFACE_WITH_KNOTS").count(), 4);
    let header = step.split("ENDSEC").next().unwrap();
    assert!(header.contains("screw walls approximated to"), "{header}");
}

#[test]
fn what_is_no_screw_is_refused() {
    let wire = |x: f64, h: f64| box_at::<f64>(x, (P, h), SketchPlane::zx());
    let ask = |profile: &ValidatedProfile<f64>, climb: f64, turns: f64| {
        let section = ScrewSection::Beside {
            profile,
            axis: axis(0.0),
        };
        screw_sweep(section, climb, turns, tol())
            .map(drop)
            .unwrap_err()
    };
    let (good, tall) = (wire(5.0e-3, P), wire(5.0e-3, 2.5 * P));
    assert!(matches!(ask(&good, 0.0, 1.0), ScrewSweepError::NoClimb));
    assert!(matches!(ask(&good, 2.0 * P, 0.0), ScrewSweepError::NoRise));
    assert!(matches!(ask(&good, 2.0 * P, -1.0), ScrewSweepError::NoRise));
    for x in [0.0, 0.5 * P] {
        assert!(matches!(
            ask(&wire(x, P), 2.0 * P, 1.0),
            ScrewSweepError::MeetsAxis
        ));
    }
    // The wire is as tall as its climb, and taller: the next turn, and for
    // the tall one at a third of the climb the turn after it.
    for (profile, climb) in [(&good, P), (&good, 0.9 * P), (&tall, 2.0 * P), (&tall, P)] {
        let e = ask(profile, climb, 3.0);
        assert!(
            matches!(e, ScrewSweepError::TurnsMeet { turns: 1.., .. }),
            "{climb}: {e:?}"
        );
    }
    // Clear of the next turn by a tenth of the climb, it is built.
    let section = ScrewSection::Beside {
        profile: &good,
        axis: axis(0.0),
    };
    assert!(screw_sweep(section, 1.1 * P, 0.1, tol()).is_ok());

    let around = |chain: &PlanarChain<f64>, climb: f64| {
        let section = ScrewSection::Around {
            outline: chain,
            plane: SketchPlane::zx(),
            axis: axis(0.0),
        };
        screw_sweep(section, climb, 1.0, tol())
            .map(drop)
            .unwrap_err()
    };
    assert!(matches!(
        around(&m6(0.0), 1.1 * P),
        ScrewSweepError::OutlineOpen
    ));
    // An overhang that reaches the next turn's.
    let hook = outline(&[
        (R, 0.0),
        (R, 0.2 * P),
        (1.5 * R, 0.2 * P),
        (1.5 * R, 1.5 * P),
        (1.2 * R, 1.5 * P),
        (1.2 * R, 0.4 * P),
        (R, 0.4 * P),
        (R, P),
    ]);
    assert!(matches!(
        around(&hook, P),
        ScrewSweepError::TurnsMeet { .. }
    ));
}

/// A dual certifies nothing, so it is told that and builds no wall.
#[test]
fn a_dual_is_told_that_it_certifies_nothing() {
    assert!(matches!(
        spring::<geom_core::Dual64>(1.0),
        Err(ScrewSweepError::NotCertifying)
    ));
}
