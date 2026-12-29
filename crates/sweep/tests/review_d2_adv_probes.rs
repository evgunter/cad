//! **Adversarial falsification probes for D2** (PR #740 — the fillet
//! catch-all partitioned across the D2 addendum's rows 1/2/4).
//!
//! The unit's headline claim is that **none of the 18 `unreachable!`
//! sites it introduced is reachable from the public API on any
//! input** — which is what keeps D9's "the kernel never panics on any
//! input" literally true. A proof-by-inspection of 18 local arguments
//! is exactly the shape that a counterexample search can attack from
//! the other side, so these rows drive the ONE public door
//! (`fillet_edges`) with adversarial bodies and adversarial edge sets
//! and assert that every outcome is a value — `Ok` or a typed `Err`,
//! never a panic.
//!
//! Shapes, per implementer-discipline §8:
//!
//! - `d2_no_input_reaches_a_panic` is a **counterexample search**
//!   (*for all sampled requests, the door returns a value*): the seed
//!   varies, is logged unconditionally, and the count rides
//!   `CAD_FUZZ_EFFORT` through [`test_utils::fuzz`]. Cutting the count
//!   loses detection power, never correctness.
//! - `d2_reached_variants` asserts nothing about coverage and is
//!   therefore **evidence, not a gate** — it prints which refusal
//!   classes the corpus actually reaches, which is the number a
//!   future reader of the partition wants.
//!
//! **Anti-vacuity floors** ([`test_utils::vacuity`]). Every interesting
//! body in the corpus is minted behind a fallible door, so the gates
//! state how much they actually exercised and assert it:
//! [`census_corpus`] floors the corpus and the rim/circle/multi-solid
//! coverage the claims rest on, and `d2_no_input_reaches_a_panic` floors
//! its request count and the number of requests that came back **with a
//! band face** — the receipt `rim_phase` leaves, and the only evidence
//! from outside the door that the phase holding 6 of the 18
//! `unreachable!` sites ran at all. Without these a run in which
//! `boolean_op_with` or `revolve` began refusing would shrink to a bare
//! cube and stay green.
//!
//! **A floor on a request SHAPE would not have done.** The request
//! builder pushes the rim set unconditionally for any rim-carrying body,
//! so counting all-rim requests floors something `census_corpus` already
//! implies, and every one of those calls could refuse above `rim_phase`
//! with the count unmoved. The floor has to be on an outcome.
//!
//! Gating: these are written against `crates/sweep/src/blend`; run
//! them when that directory changes.
//!
//! **The dial is `test_utils::fuzz`, not one of this suite's own.**
//! `scripts/gates/no-ambient-env.sh` greps `crates/*/src` and would
//! not have caught a suite-local dial here; the reason to use the
//! ratified one is not the gate's reach but that `CAD_FUZZ_EFFORT`
//! scales this row with every other randomized sweep in the workspace
//! from one place.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code)]

test_utils::gated_to![
    "crates/sweep/src/blend/",
    // The vertex doors every blend corner reads its incident edges and
    // faces through.
    "crates/topo/src/body.rs",
    "crates/sweep/src/revolve/",
    "crates/topo/src/boolean/",
    "crates/sweep/src/test_support.rs",
    "crates/topo/src/query.rs",
    "crates/topo/src/instance.rs",
    "crates/geom-core/src/predicate.rs",
];

use core::f64::consts::PI;

use geom::SurfaceKind;
use geom_core::Tol;
use geom_core::{Affine3, Point2, Vec2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::blend::{BlendError, fillet_edges};
use sweep::test_support::{cube, finished};
use sweep::{Revolution, RevolveAxis, revolve};
use test_utils::fuzz::{self, Rng};
use test_utils::vacuity::Exposure;
use topo::boolean::{BooleanOp, SweepStrategy, boolean_op_with};
use topo::query::{self, CurveKind, CurveKindSet, SurfaceKindSet};
use topo::{Body, EdgeKey};

/// How many random edge subsets each corpus body gets — one multiple
/// of `CAD_FUZZ_EFFORT` per body. `CAD_FUZZ_SEED` pins the draws.
fn effort() -> usize {
    fuzz::scaled(24)
}

fn ball_at(r: f64, c: Vec3<f64>) -> Body<f64> {
    let lp = bulge_loop(vec![
        (Point2::new(0.0, -r), 1.0),
        (Point2::new(0.0, r), 0.0),
    ]);
    let vp = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .unwrap();
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let ball = revolve(&vp, axis, Revolution::Full, Tol::witness())
        .unwrap()
        .body;
    topo::transform_rigid(&ball, &geom_core::RigidMotion::translation(c).unwrap()).unwrap()
}

fn ball_top(r: f64, c: Vec3<f64>) -> Body<f64> {
    let ball = ball_at(r, Vec3::new(0.0, 0.0, 0.0));
    let rot = topo::transform_rigid(
        &ball,
        &geom_core::test_support::rigid(
            &Affine3::rotation_about_axis(
                geom_core::Point3::new(0.0, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                PI / 2.0,
            ),
            Tol::witness(),
        ),
    )
    .unwrap();
    topo::transform_rigid(&rot, &geom_core::RigidMotion::translation(c).unwrap()).unwrap()
}

fn subtract(a: &Body<f64>, b: &Body<f64>) -> Option<Body<f64>> {
    realized_or_none(BooleanOp::Subtract, a, b)
}

fn union(a: &Body<f64>, b: &Body<f64>) -> Option<Body<f64>> {
    realized_or_none(BooleanOp::Union, a, b)
}

/// `op` on the finished `a` and `b`, or `None` where it refuses or
/// leaves nothing.
fn realized_or_none(op: BooleanOp, a: &Body<f64>, b: &Body<f64>) -> Option<Body<f64>> {
    let out = boolean_op_with(
        op,
        &finished("operand A", a.clone(), Tol::witness()),
        &finished("operand B", b.clone(), Tol::witness()),
        SweepStrategy::Realized,
        Tol::witness(),
    )
    .ok()?;
    Some(out.body()?.body.clone().into_body())
}

/// The corpus: bodies whose provenance is deliberately varied —
/// primitives, revolves, boolean results, transplanted multi-solid
/// bodies, and rigidly-moved copies. The charter's list: degenerate
/// chains, self-intersecting rims, apex-level corners, repeated and
/// reversed edges, coincident vertices, and bodies from booleans
/// rather than primitives.
fn corpus() -> Vec<(&'static str, Body<f64>)> {
    let mut out: Vec<(&'static str, Body<f64>)> = Vec::new();
    let c = cube(1.0, Tol::witness());
    out.push(("cube", c.clone()));

    // A rigidly rotated cube — the same topology on a different frame,
    // so no predicate can be riding an axis-aligned accident.
    if let Ok(t) = topo::transform_rigid(
        &c,
        &geom_core::test_support::rigid(
            &Affine3::rotation_about_axis(
                geom_core::Point3::new(0.0, 0.0, 0.0),
                Vec3::new(1.0, 1.0, 1.0).normalize(),
                0.7,
            ),
            Tol::witness(),
        ),
    ) {
        out.push(("cube_rotated", t));
    }

    // A sphere: no plane–plane link anywhere, and a POLE — the
    // apex-level corner the charter names.
    out.push(("ball", ball_at(0.4, Vec3::new(0.0, 0.0, 0.0))));

    // Boolean-minted bodies. `pip` is the shallow spherical cap the
    // rim arm is built for (a whole circular plane-sphere ring); the
    // others deform it until it is not.
    let pip = |cx: f64, cy: f64, r: f64, h: f64| ball_top(r, Vec3::new(cx, cy, 1.0 + (r - h)));
    if let Some(b) = subtract(&c, &pip(0.5, 0.5, 0.09, 0.05)) {
        out.push(("die_one_pip", b.clone()));
        // A body the SURGERY itself minted, filleted again: its faces
        // and carriers are the surgery's own output, not a primitive's.
        let box_edges: Vec<EdgeKey> = cube::<f64>(1.0, Tol::witness())
            .edges()
            .map(|(k, _)| k)
            .filter(|k| b.get_edge(*k).is_some())
            .collect();
        if let Ok(f) = fillet_edges(
            &sweep::test_support::at_rest(&b, Tol::witness()),
            &box_edges,
            0.12,
            Tol::witness(),
        ) {
            out.push(("die_one_pip_blended", f.body.into_body()));
        }
        if let Some(b2) = subtract(&b, &pip(0.25, 0.25, 0.09, 0.05)) {
            out.push(("die_two_pips", b2));
        }
    }
    // A pip straddling an edge: its rim crosses two support faces, so
    // the closed chain is not a ring of one plane.
    // ABSENT AT THE DEFAULT ε, AND THAT IS WHY THE FLOORS BELOW DO NOT
    // NAME THESE THREE. Measured on an intact tree: `die_two_pips`
    // refuses `Containment(PartialSphereFace)` and the straddling and
    // corner pips refuse `CurvedPierceUnsupported` — declared-unsupported
    // variants from `boolean_op_with`, not defects. So the corpus mints
    // 8 of the 11 bodies written here, and `census_corpus` prints which,
    // every run. A reader asking "does this ever fire?" reads the
    // evidence line, not a comment that would go stale.
    if let Some(b) = subtract(&c, &pip(0.5, 0.0, 0.12, 0.06)) {
        out.push(("die_edge_straddling_pip", b));
    }
    // A pip at a CORNER: coincident-ish rim and corner features.
    if let Some(b) = subtract(&c, &pip(0.0, 0.0, 0.12, 0.06)) {
        out.push(("die_corner_pip", b));
    }
    // A boss: material added, so the ring's links are CONCAVE.
    if let Some(b) = union(&c, &pip(0.5, 0.5, 0.2, 0.1)) {
        out.push(("boss_union", b));
    }

    // A TWO-SOLID body through the public transplant door, and the
    // door's own destination after it has been written into twice —
    // the shape the PR's row-1 refutation is about.
    let mut dst = c.clone();
    if topo::instance::graft_disjoint_all(&mut dst, &cube(0.5, Tol::witness())).is_ok() {
        out.push(("grafted_two_solid", dst.clone()));
        let mut again = dst.clone();
        if topo::instance::graft_disjoint_all(&mut again, &ball_at(0.3, Vec3::new(9.0, 0.0, 0.0)))
            .is_ok()
        {
            out.push(("grafted_three_solid", again));
        }
    }
    out
}

/// The plane-sphere edges of `body` — the **rim** requests' own door.
/// Named as its own function because it is the thing the sweep's
/// anti-vacuity floor counts: without a body that has one, the sample
/// never reaches `rim_phase`, which holds 6 of the 18 `unreachable!`
/// sites this file exists to attack.
fn rim_edges(body: &Body<f64>) -> Vec<EdgeKey> {
    query::all_edges(body)
        .into_iter()
        .filter(|&k| {
            query::edge_adjacent_matches(
                body,
                k,
                SurfaceKindSet::just(SurfaceKind::Plane),
                SurfaceKindSet::just(SurfaceKind::Sphere),
            )
        })
        .collect()
}

/// The circle-carried edges of `body`, likewise counted by the floor:
/// a corpus of straight-edged boxes reaches none of the curved-spine
/// arms.
fn circle_edges(body: &Body<f64>) -> Vec<EdgeKey> {
    query::all_edges(body)
        .into_iter()
        .filter(|&k| query::edge_carrier_matches(body, k, CurveKindSet::just(CurveKind::Circle)))
        .collect()
}

/// **The corpus's anti-vacuity floor.** Every interesting body above is
/// minted behind a fallible door — `revolve`, `transform_rigid`,
/// `boolean_op_with`, `graft_disjoint_all` — and a refusal from any of
/// them silently removes a body rather than failing. Left unasserted,
/// this file degrades to a bare cube and stays green while covering
/// none of what it was written for.
///
/// What is floored is what the file's own claims rest on, not the
/// literal roster: the three doors that mint bodies with no boolean in
/// them (so the floor cannot red on a boolean's honest refusal), the
/// **rim** coverage the `rim_phase` sentence above depends on, and the
/// **circle** coverage the curved-spine arms depend on. A run that
/// loses any of those loses the file's reason to exist.
fn census_corpus(bodies: &[(&'static str, Body<f64>)]) {
    let mut c = Exposure::new("d2 corpus");
    for (name, b) in bodies {
        c.note("bodies");
        c.note(name);
        if !rim_edges(b).is_empty() {
            c.note("bodies with a plane-sphere rim");
        }
        if !circle_edges(b).is_empty() {
            c.note("bodies with a circle-carried edge");
        }
        if b.solids().count() > 1 {
            c.note("multi-solid bodies");
        }
    }
    c.report();
    let why = "the corpus has degraded — a door that mints one of these bodies now refuses, \
               and the sweep below would cover none of what this file was written for";
    // Measured on an intact tree: 8 bodies, 3 with a rim, 5 with a
    // circle, 2 multi-solid. The floors sit below those, not at them —
    // a boolean is allowed to start refusing one pip without reddening
    // a row that still has the coverage its claims rest on.
    c.require("bodies", 6, why);
    c.require_each(
        &["cube", "cube_rotated", "ball", "grafted_two_solid"],
        1,
        why,
    );
    c.require("bodies with a plane-sphere rim", 1, why);
    c.require("bodies with a circle-carried edge", 1, why);
    c.require("multi-solid bodies", 1, why);
}

/// Every request shape worth firing at one body: the empty set, each
/// singleton, each adjacent pair, the whole set, a repeated edge, a
/// reversed whole set, and `effort()` random subsets.
fn requests(body: &Body<f64>, rng: &mut Rng, n: usize) -> Vec<Vec<EdgeKey>> {
    let all: Vec<EdgeKey> = body.edges().map(|(k, _)| k).collect();
    let mut out: Vec<Vec<EdgeKey>> = vec![Vec::new(), all.clone()];
    let mut rev = all.clone();
    rev.reverse();
    out.push(rev);
    if let Some(&e) = all.first() {
        out.push(vec![e]);
        out.push(vec![e, e]);
    }
    if let Some(&e) = all.last() {
        out.push(vec![e]);
    }
    for w in all.windows(2).take(6) {
        out.push(w.to_vec());
    }
    // The RIM arm's own door: the plane-sphere edges (the pip rims)
    // on their own, and the circle-carried edges. Without these the
    // sample never reaches `rim_phase`, which holds 6 of the 18
    // `unreachable!` sites.
    let rims = rim_edges(body);
    if !rims.is_empty() {
        out.push(rims.clone());
        if rims.len() > 1 {
            out.push(rims[..1].to_vec());
            out.push(rims[1..].to_vec());
        }
    }
    let circles = circle_edges(body);
    if !circles.is_empty() {
        out.push(circles.clone());
        let straights: Vec<EdgeKey> = all
            .iter()
            .copied()
            .filter(|k| !circles.contains(k))
            .collect();
        out.push(straights.clone());
        let mut both = straights;
        both.extend(circles.iter().copied());
        out.push(both);
    }
    for _ in 0..n {
        let k = 1 + rng.below(all.len().max(1));
        let mut pick: Vec<EdgeKey> = Vec::with_capacity(k);
        for _ in 0..k {
            if let Some(&e) = all.get(rng.below(all.len().max(1))) {
                // Deduped: a repeated edge refuses at the door before
                // the battery, so leaving duplicates in would spend the
                // whole sample on `Repeated`. The repeat is covered
                // by its own explicit row above.
                if !pick.contains(&e) {
                    pick.push(e);
                }
            }
        }
        out.push(pick);
    }
    out
}

/// The class name of a refusal — the partition's own vocabulary, so
/// the evidence row reads as the addendum's rows.
fn class(e: &BlendError) -> &'static str {
    match e {
        BlendError::Band(_) => "Band",
        BlendError::ChainNotConnected { .. } => "ChainNotConnected",
        BlendError::RadiusHeadroom { .. } => "RadiusHeadroom",
        BlendError::FaceClearanceUncertified { .. } => "FaceClearanceUncertified",
        BlendError::FaceClearance { .. } => "FaceClearance",
        BlendError::KnifeEdge { .. } => "KnifeEdge",
        BlendError::CapTurnUnread { .. } => "CapTurnUnread",
        BlendError::ContactUnbuilt { .. } => "ContactUnbuilt",
        BlendError::BallDoesNotFit { .. } => "BallDoesNotFit",
        BlendError::SpineIrregular { .. } => "SpineIrregular",
        BlendError::Ungrown(_) => "Ungrown",
        BlendError::Unfitted { .. } => "Unfitted",
        BlendError::UnbuiltRun { .. } => "UnbuiltRun(row 2)",
        BlendError::ChainNotG1 { .. } => "ChainNotG1",
        BlendError::ConvexitySignFlip { .. } => "ConvexitySignFlip",
        BlendError::UnbuiltEnd(_) => "UnbuiltEnd",
        BlendError::ObliqueMixedCorner { .. } => "ObliqueMixedCorner",
        BlendError::SpineUnsupported { .. } => "SpineUnsupported",
        BlendError::ChamferArmUnsupported { .. } => "ChamferArmUnsupported",
        BlendError::SetbackDoesNotFit { .. } => "SetbackDoesNotFit",
        BlendError::WedgeUnsettled { .. } => "WedgeUnsettled",
        BlendError::Escalated { .. } => "Escalated",
        BlendError::Repeated { .. } => "Repeated(row 1)",
        BlendError::Size { .. } => "Size(row 1 or 1(b))",
        BlendError::ComputedSize { .. } => "ComputedSize(row 1(b))",
        BlendError::UnsupportedChain { .. } => "UnsupportedChain(row 2)",
        BlendError::UnsupportedGeometry { .. } => "UnsupportedGeometry(row 2)",
        BlendError::BodyNotIntact { .. } => "BodyNotIntact(row 1)",
        BlendError::NotFinished { .. } => "NotFinished(row 4)",
        BlendError::Carry { .. } => "Carry",
        BlendError::SurgeryInvariant { .. } => "SurgeryInvariant(row 4)",
        BlendError::RingClearance { .. } => "RingClearance",
        BlendError::WhollyInside { .. } => "WhollyInside(row 2)",
        BlendError::Op { .. } => "Op",
        BlendError::Join { .. } => "Join",
        BlendError::ReachSpent { .. } => "ReachSpent",
    }
}

/// A completed rim blend, counted as the receipt `rim_phase` leaves.
const RIM_PHASE: &str = "requests that came back with a band face";

/// Radii spanning the scale: below, at, and above the features.
const RADII: [f64; 6] = [1e-6, 1e-3, 0.02, 0.05, 0.12, 0.9];

/// **The headline row.** Every request the corpus can express must
/// come back as a VALUE. A panic here is a reachable `unreachable!`
/// (or an index) on the public path, which falsifies both the unit's
/// central claim and D9's headline bullet.
#[test]
fn d2_no_input_reaches_a_panic() {
    let mut rng = fuzz::start("d2_no_input_reaches_a_panic");
    // ONE corpus, not two: minting it runs several booleans and a
    // revolve.
    let bodies = corpus();
    census_corpus(&bodies);
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut fired: Vec<String> = Vec::new();
    let mut census = Exposure::new("d2_no_input_reaches_a_panic");
    census.add(RIM_PHASE, 0);
    for (name, body) in &bodies {
        let rims = rim_edges(body);
        for req in requests(body, &mut rng, effort()) {
            let all_rim =
                !rims.is_empty() && !req.is_empty() && req.iter().all(|k| rims.contains(k));
            for r in RADII {
                census.note("requests");
                if all_rim {
                    census.note("all-rim requests");
                }
                // The closure yields the BAND-FACE COUNT, not the body:
                // `Filleted::band_faces` is *"one per CLOSED chain (the
                // rim blends)"* and is written by `rim_phase` itself, so
                // a nonzero count is a receipt that the phase ran. That
                // is the only outcome-level proof available from outside
                // the door, and it is what the floor below counts.
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    fillet_edges(
                        &sweep::test_support::at_rest(body, Tol::witness()),
                        &req,
                        r,
                        Tol::witness(),
                    )
                    .map(|f| f.band_faces.len())
                    .unwrap_or(0)
                }));
                match outcome {
                    Err(_) => fired.push(format!(
                        "{name}: {} edge(s), radius {r} — {}",
                        req.len(),
                        fuzz::replay()
                    )),
                    Ok(bands) if bands > 0 => census.note(RIM_PHASE),
                    Ok(_) => {}
                }
            }
        }
    }
    std::panic::set_hook(hook);
    assert!(
        fired.is_empty(),
        "the fillet door panicked on {} of {} requests ({}): {fired:#?}",
        fired.len(),
        census.count("requests"),
        fuzz::replay()
    );
    census.report();
    // Measured on an intact tree at `CAD_FUZZ_EFFORT=1`: 1842 requests.
    // The floor is 300, which the enumerated shapes alone (empty, whole,
    // reversed, two singletons, the repeat, six windows — 11 per body,
    // six radii) clear from the floored body count of 6.
    census.require(
        "requests",
        300,
        &format!(
            "the request builder has collapsed, so `fired.is_empty()` is a claim about \
             almost nothing — {}",
            fuzz::replay()
        ),
    );
    // THE FLOOR THAT HAD TO BE AN OUTCOME. Counting all-rim REQUESTS
    // floors a shape the request builder produces unconditionally for
    // any rim-carrying body — it is implied by `census_corpus`'s own rim
    // floor twenty lines up, so it can never red first, and all of its
    // calls could refuse above `rim_phase` with the count unmoved.
    // `rim_phase` sits below five `?` returns; only a band face proves
    // it ran. Measured on an intact tree: 12 all-rim requests reach `Ok`.
    census.require(
        RIM_PHASE,
        1,
        &format!(
            "no request came back with a band face, so nothing this run did reached \
             `rim_phase`, which holds 6 of the 18 `unreachable!` sites — {}",
            fuzz::replay()
        ),
    );
}

/// EVIDENCE, not a gate (it asserts nothing about coverage): which
/// refusal classes the corpus reaches. A reader checking the
/// partition wants to know that the row-2 names and the row-1 names
/// are not equally reachable.
#[test]
fn d2_reached_variants() {
    let mut rng = fuzz::start("d2_reached_variants");
    let mut seen: Vec<(&'static str, usize)> = Vec::new();
    let mut ok = 0usize;
    for (_, body) in corpus() {
        for req in requests(&body, &mut rng, effort()) {
            for r in RADII {
                match fillet_edges(
                    &sweep::test_support::at_rest(&body, Tol::witness()),
                    &req,
                    r,
                    Tol::witness(),
                )
                .map_err(|r| r.error)
                {
                    Ok(_) => ok += 1,
                    Err(e) => {
                        let c = class(&e);
                        match seen.iter_mut().find(|(k, _)| *k == c) {
                            Some((_, n)) => *n += 1,
                            None => seen.push((c, 1)),
                        }
                    }
                }
            }
        }
    }
    seen.sort_unstable();
    println!("d2_reached_variants: {ok} successes; refusals by class:");
    for (c, n) in &seen {
        println!("    {n:>6}  {c}");
    }
}

/// **The row-1 refutation's witness, attacked at the door.** The PR
/// classifies the surgery's `BodyNotIntact` sites as reachable-but-invalid
/// rather than kernel bug — on the strength of ONE named public door:
/// `topo::instance::graft_disjoint_all`, whose docs say a refusal
/// raised mid-transplant leaves the destination *spent, never
/// resumable*, so a caller who discards the `Err` hands `fillet_edges`
/// a tier-1-invalid body with no kernel bug in the trace.
///
/// The surgery reads only the shells the request's chains lie in
/// (`blend_surgery`'s `chain_shell`), so what a graft adds beside a
/// shell is never read when that shell is blended. This row pins the
/// whole graft's side of that: the destination's own cube, requested
/// whole, carves inside its shell and the grafted cube rides through.
///
/// It does NOT close the question for a spent graft: the shell a
/// failed transplant left half-built is not read either, but the
/// door's debug postcondition (`topo::validate_closed`) reads the whole
/// body. No such failure is reachable today — `graft_disjoint_all` runs
/// `Bridge::RemapKeys`, which returns before the `GraftRecertify` its
/// own docs name (`graft.rs`), and every remaining `JoinDesync`
/// path needs an already-corrupt source — but that is a fact about
/// today's `graft`, not a fact this row pins.
#[test]
fn d2_a_grafted_destination_blends_inside_its_own_shell() {
    let base = cube(1.0, Tol::witness());
    let edges: Vec<EdgeKey> = base.edges().map(|(k, _)| k).collect();
    let mut dst = base.clone();
    // The grafted cube stands clear of the destination: one at the
    // origin would lie inside it, where the destination's bands reach.
    let apart = topo::transform_rigid(
        &cube(0.5, Tol::witness()),
        &geom_core::RigidMotion::translation(Vec3::new(3.0, 0.0, 0.0)).unwrap(),
    )
    .expect("a translation is rigid");
    topo::instance::graft_disjoint_all(&mut dst, &apart).expect("a disjoint graft");
    assert_eq!(dst.shells().count(), 2, "the graft added a shell");
    let after: Vec<EdgeKey> = edges
        .iter()
        .copied()
        .filter(|k| dst.get_edge(*k).is_some())
        .collect();
    assert_eq!(after, edges, "the graft keeps the destination's own keys");
    let mut base_shells: Vec<_> = base.shells().map(|(k, _)| k).collect();
    base_shells.sort_unstable();
    let out = fillet_edges(
        &sweep::test_support::at_rest(&dst, Tol::witness()),
        &after,
        0.12,
        Tol::witness(),
    )
    .unwrap_or_else(|r| {
        panic!(
            "the destination's cube fillets inside its shell: {r_at}",
            r_at = r.render(geom_brep::recourse::Reading::Build)
        )
    });
    assert_eq!(
        out.shells, base_shells,
        "only the destination's shell is carved"
    );
    assert_eq!(
        out.body.shells().count(),
        2,
        "the grafted shell rides through"
    );
}
