//! Review probes for PR 6053 (`splitdoor/arm-vs-reach`): poses around a
//! long bound beside a short arm the PR's witnesses do not draw — a
//! curved bound, bounds of very different lengths, near-coplanar faces
//! and a reflex corner split at its bisector. Each run is held to its
//! closed form, or, where none is written (the tilted poses), to
//! inclusion–exclusion across the ops; a refusal must not name an
//! invariant.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_4, TAU};
use std::collections::{BTreeMap, BTreeSet};

use geom_core::{Affine3, Arc2, Point2, Point3, Tol, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::AtRestBody;

use crate::common::departure_floor::each_solid_is_embedded;
use crate::common::differential::{VOLUME_CLAIM, Verdict, every_op_both_orders, judged};

fn tol() -> Tol {
    Tol::witness()
}

fn poly(p: &[(f64, f64)]) -> ProfileLoop<f64> {
    RawLoop::polygon(p.iter().map(|&(x, y)| Point2::new(x, y)))
}

/// A one-segment circle of radius `r` about `c`, its vertex at `az`.
fn circle(c: (f64, f64), r: f64, az: f64) -> ProfileLoop<f64> {
    RawLoop::new([(
        Point2::new(c.0 + r * az.cos(), c.1 + r * az.sin()),
        Segment::Arc(Arc2 {
            centre: Point2::new(c.0, c.1),
            radius: r,
            sweep: TAU,
        }),
    )])
}

fn prism(
    loops: Vec<ProfileLoop<f64>>,
    z0: f64,
    h: f64,
    turn: Option<Affine3<f64>>,
) -> AtRestBody<f64> {
    let profile = Profile::new(SketchPlane::<f64>::xy(), loops)
        .validate(tol())
        .unwrap();
    let depth = Extrusion::straight(h, ExtrudeSide::Along);
    let body = extrude(&profile, depth, tol()).unwrap().body;
    let mut map = Affine3::translation(Vec3::new(0.0, 0.0, z0));
    if let Some(t) = turn {
        map = t * map;
    }
    let body = topo::transform_rigid(&body, &geom_core::test_support::rigid(&map, tol())).unwrap();
    topo::test_support::finished("a prism", body, tol())
}

fn area(p: &[(f64, f64)]) -> f64 {
    let n = p.len();
    (0..n)
        .map(|i| {
            let (a, b) = (p[i], p[(i + 1) % n]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum::<f64>()
        / 2.0
}

/// `subject` clipped to the convex CCW polygon `clip` (Sutherland–Hodgman).
fn clip(subject: &[(f64, f64)], clip: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut out = subject.to_vec();
    for i in 0..clip.len() {
        let (a, b) = (clip[i], clip[(i + 1) % clip.len()]);
        let side = |p: (f64, f64)| (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
        let input = core::mem::take(&mut out);
        for j in 0..input.len() {
            let (p, q) = (input[j], input[(j + 1) % input.len()]);
            let (sp, sq) = (side(p), side(q));
            if sp >= 0.0 {
                out.push(p);
            }
            if (sp >= 0.0) != (sq >= 0.0) {
                let t = sp / (sp - sq);
                out.push((p.0 + t * (q.0 - p.0), p.1 + t * (q.1 - p.1)));
            }
        }
    }
    out
}

/// The boss quad: long edge `lb` at `−θ`, short edge `s` at 45°.
fn boss(s: f64, lb: f64, theta: f64) -> [(f64, f64); 4] {
    [
        (0.0, 0.0),
        (lb * theta.cos(), -lb * theta.sin()),
        (lb * 0.875, lb * 0.625),
        (s * FRAC_PI_4.cos(), s * FRAC_PI_4.sin()),
    ]
}

/// Runs every op both orders; returns the failures (BAD, wrong empty,
/// an invariant refusal, or an inclusion–exclusion break).
fn run(
    row: &str,
    a: &AtRestBody<f64>,
    b: &AtRestBody<f64>,
    v: (f64, f64, Option<f64>),
) -> Vec<String> {
    let mut bad = Vec::new();
    let ops = every_op_both_orders(a, b, (v.0, v.1, v.2.unwrap_or(f64::NAN)), tol());
    let mut vols = BTreeMap::new();
    for (op, r, want) in ops {
        let inv = matches!(&r, Err(e) if format!("{e:?}").contains("Invariant"));
        // What a result's tier 3′ census says, each finding once, for a
        // known failure to be pinned by it and not by its line alone.
        let census = r
            .as_ref()
            .ok()
            .and_then(|built| built.body())
            .and_then(|bb| topo::validate_pseudomanifold(&bb.body, bb.contacts(), tol()).err())
            .map(|found| {
                let said: BTreeSet<String> = found.iter().map(finding).collect();
                format!(" census={}", Vec::from_iter(said).join("+"))
            })
            .unwrap_or_default();
        let j = judged(r, v.2.map(|_| want), tol());
        println!("{row}: {op}: {}", j.line);
        if let Some(vol) = j.volume {
            vols.insert(op, vol);
        }
        let fail = inv
            || matches!(
                j.verdict,
                Verdict::Bad | Verdict::EmptyWrong | Verdict::Unmeasured
            );
        if fail {
            bad.push(format!("{row}: {op}: {}{census}", j.line));
        }
    }
    // Inclusion–exclusion where no closed form is written.
    if v.2.is_none() {
        let g = |k: &str| vols.get(k).copied();
        if let (Some(u), Some(i)) = (g("A ∪ B"), g("A ∩ B")) {
            if (u + i - v.0 - v.1).abs() > 1e-7 {
                bad.push(format!("{row}: ∪ + ∩ = {} ≠ {}", u + i, v.0 + v.1));
            }
            if let Some(d) = g("A ∖ B")
                && (d + i - v.0).abs() > 1e-7
            {
                bad.push(format!("{row}: A∖B + A∩B = {} ≠ {}", d + i, v.0));
            }
            if let Some(d) = g("B ∖ A")
                && (d + i - v.1).abs() > 1e-7
            {
                bad.push(format!("{row}: B∖A + A∩B = {} ≠ {}", d + i, v.1));
            }
        }
    }
    bad
}

/// What a tier 3′ finding says: the predicate it refuses on where it holds
/// one, else its kind and its `why` or `reason`.
fn finding(e: &topo::ValidationError) -> String {
    let e = format!("{e:?}");
    let after = |mark: &str, end: char| {
        let said = e.split(mark).nth(1)?;
        said.split(end).next().map(str::to_owned)
    };
    after("predicate: \"", '"').unwrap_or_else(|| {
        let kind = e.split(' ').next().unwrap_or(&e);
        let why = after("why: ", ' ').or_else(|| after("reason: ", ' '));
        format!("{kind}({})", why.unwrap_or_default())
    })
}

/// Fails on what `known` does not name; prints both.
fn report(bad: Vec<String>, known: impl Fn(&str) -> bool) {
    let (known, bad): (Vec<_>, Vec<_>) = bad.into_iter().partition(|b| known(b));
    for b in &known {
        println!("KNOWN {b}");
    }
    for b in &bad {
        println!("FAIL {b}");
    }
    assert!(bad.is_empty(), "{} failures", bad.len());
}

/// No failure is known.
fn none(_: &str) -> bool {
    false
}

const THETAS: [f64; 6] = [1e-4, -1e-4, 1e-3, -1e-3, 1e-2, -1e-2];

/// Bounds of very different lengths: the hole's long edge `lh`, the
/// boss's `lb`, the hole's short edge `sh` (the boss's is `300ε`).
#[test]
fn review_lengths() {
    let s = 300.0 * tol().eps();
    let mut bad = Vec::new();
    for (lh, lb) in [(1.9, 0.4), (1.9, 0.01), (0.5, 0.002), (0.02, 0.4)] {
        for sh in [s, 0.2] {
            for theta in THETAS {
                let h = [(0.0, 0.0), (lh, 0.0), (lh, 0.5), (0.0, sh)];
                let bq = boss(s, lb, theta);
                let a = prism(vec![poly(&h)], -0.5, 0.5, None);
                let b = prism(vec![poly(&bq)], -0.3, 0.3, None);
                let v = (
                    area(&h) * 0.5,
                    area(&bq) * 0.3,
                    Some(area(&clip(&bq, &h)) * 0.3),
                );
                bad.extend(run(
                    &format!("lh={lh} lb={lb} sh={sh} θ={theta}"),
                    &a,
                    &b,
                    v,
                ));
            }
        }
    }
    report(bad, none);
}

/// One pose of [`review_curved`]: the disc of radius `r` centred at
/// `(0, c)`, its vertex at the origin, and the boss of long edge `lb`
/// at `−θ`, each as a slab.
fn curved_pose(r: f64, c: f64, lb: f64, theta: f64) -> (AtRestBody<f64>, AtRestBody<f64>) {
    let s = 300.0 * tol().eps();
    let az = if c > 0.0 {
        -core::f64::consts::FRAC_PI_2
    } else {
        core::f64::consts::FRAC_PI_2
    };
    let a = prism(vec![circle((0.0, c), r, az)], -0.5, 0.5, None);
    let b = prism(vec![poly(&boss(s, lb, theta))], -0.3, 0.3, None);
    (a, b)
}

/// A curved bound: a disc of radius `r` through the origin, its vertex
/// there, centred above (`+r`, bending toward the boss) or below
/// (`−r`, bending away), as a slab beside the boss's slab.
#[test]
fn review_curved() {
    let s = 300.0 * tol().eps();
    let mut bad = Vec::new();
    for (r, lb) in [(0.5, 0.4), (0.05, 0.04), (0.05, 0.4), (2.0, 0.01)] {
        for c in [r, -r] {
            for theta in THETAS {
                let bq = boss(s, lb, theta);
                let (a, b) = curved_pose(r, c, lb, theta);
                let ngon: Vec<_> = (0..20_000)
                    .map(|k| {
                        let t = TAU * f64::from(k) / 20_000.0;
                        (r * t.cos(), c + r * t.sin())
                    })
                    .collect();
                let v = (
                    core::f64::consts::PI * r * r * 0.5,
                    area(&bq) * 0.3,
                    Some(area(&clip(&bq, &ngon)) * 0.3),
                );
                bad.extend(run(&format!("r={r} c={c} lb={lb} θ={theta}"), &a, &b, v));
            }
        }
    }
    // On main too: the two-lump union touching along a line fails tier
    // 3′ on `CensusUndecidable { MayOverlap }` (curved faces of two lumps
    // in reach), as it does at θ = −0.1.
    report(bad, |b| {
        let main = b.contains(" c=-")
            && b.contains("∪")
            && b.contains("t3p=false")
            && (b.ends_with(" census=CensusUndecidable(MayOverlap)")
                || b.ends_with(" census=CensusUndecidable(MayOverlap)+CensusUnsupported()"))
            && at_volume(b);
        let srec = b.contains("surviving record with an On code after srecledges");
        main || srec
    });
}

/// **The small disc bending away, its unions at `θ = 1e-3`, are one solid,
/// embedded, at their closed form.** The gate's ask over the solid of A ∪ B and
/// B ∪ A of [`review_curved`]'s `r = 0.05`, `c = −0.05` pose at `θ = 1e-3`, both
/// boss lengths. The boss's bottom edge leaves the shared corner `1e-3` rad
/// below the disc's tangent, `2.5e-8` inside the disc at the most, and crosses
/// out of it `1e-4` along. From there the disc's wall and the boss's bottom
/// face part at `1e-3` rad and go on parting, so nothing of the union touches
/// but at that edge. The sliver that the two share, `1.7e-12` m² of it, is
/// far under the volume's claim. At 1e-6 the pose is in band and its unions refuse
/// to build (`CoincidentWedges` `Overlap`), so the row asks nothing there.
#[test]
fn review_curved_unions_are_one_embedded_solid_past_the_shared_corner() {
    // Pinned red since ONEROUND's PR 9588: at lb = 0.04, B ∪ A is refused
    // uncertified past the shared corner at the default and least ε
    // (`work/oneround/three-sweep-rows-refuse-a-body-past-a-shared-corner-since-pr-9588.md`).
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &[geom_core::tolerance::DEFAULT_EPS, test_utils::least_eps()],
        "review curved unions are one embedded solid past the shared corner",
        &[
            "lb=0.04: B ∪ A: the solid",
            "Refused(Uncertified {",
            "arm: Departure",
        ],
        review_curved_unions_are_one_embedded_solid_past_the_shared_corner_row,
    );
}

/// The row [`review_curved_unions_are_one_embedded_solid_past_the_shared_corner`] runs, under its pin.
fn review_curved_unions_are_one_embedded_solid_past_the_shared_corner_row() {
    if test_utils::kernel_limit::at_row(tol().eps(), &[1e-6]) {
        return;
    }
    let (r, theta) = (0.05, 1e-3);
    for lb in [0.04, 0.4] {
        let (a, b) = curved_pose(r, -r, lb, theta);
        let foot = boss(300.0 * tol().eps(), lb, theta);
        let want = 0.5 * core::f64::consts::PI * r * r + 0.3 * area(&foot);
        for (op, x, y) in [("A ∪ B", &a, &b), ("B ∪ A", &b, &a)] {
            let what = format!("lb={lb}: {op}");
            let built = topo::union(x, y, tol());
            let body = &built.as_ref().unwrap().body().unwrap().body;
            assert_eq!(body.solids().count(), 1, "{what}");
            let v = topo::test_support::pinned_volume(&what, body, tol()).volume;
            assert!(
                (v - want).abs() < VOLUME_CLAIM,
                "{what}: {v} against {want}"
            );
            each_solid_is_embedded(&what, built, tol());
        }
    }
}

/// A holed plate with the disc's hole and the boss standing on it.
#[test]
fn review_curved_plate() {
    let s = 300.0 * tol().eps();
    let mut bad = Vec::new();
    for (r, lb) in [(0.5, 0.4), (0.05, 0.04)] {
        for theta in THETAS {
            let bq = boss(s, lb, theta);
            let sq = [(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)];
            let plate = prism(
                vec![
                    poly(&sq),
                    circle((0.0, r), r, -core::f64::consts::FRAC_PI_2),
                ],
                -0.5,
                0.5,
                None,
            );
            let b = prism(vec![poly(&bq)], 0.0, 1.0, None);
            let v = (
                (16.0 - core::f64::consts::PI * r * r) * 0.5,
                area(&bq),
                Some(0.0),
            );
            bad.extend(run(
                &format!("plate r={r} lb={lb} θ={theta}"),
                &plate,
                &b,
                v,
            ));
        }
    }
    report(bad, |_| false);
}

/// Whether a failure line's body holds its closed form: its `v=` within
/// [`VOLUME_CLAIM`] of its `want=`. A line with either missing does not.
fn at_volume(b: &str) -> bool {
    let field = |key: &str| {
        b.split_whitespace()
            .find_map(|w| w.strip_prefix(key))
            .and_then(|x| x.parse::<f64>().ok())
    };
    matches!((field("v="), field("want=")), (Some(v), Some(w)) if (v - w).abs() <= VOLUME_CLAIM)
}

/// Near-coplanar: the boss's slab turned by `φ` about `x` or `y` through
/// the shared vertex.
#[test]
fn review_tilted() {
    let s = 300.0 * tol().eps();
    let mut bad = Vec::new();
    for axis in [Vec3::unit_x(), Vec3::unit_y()] {
        for phi in [1e-2, -1e-2, 5e-2, -5e-2, 0.2, -0.2] {
            for theta in [1e-3, -1e-3, 1e-2, -1e-2] {
                let h = [(0.0, 0.0), (0.5, 0.0), (0.5, 0.5), (0.0, s)];
                let bq = boss(s, 0.4, theta);
                let t = Affine3::rotation_about_axis(Point3::origin(), axis, phi);
                let a = prism(vec![poly(&h)], -0.5, 0.5, None);
                let b = prism(vec![poly(&bq)], -0.3, 0.3, Some(t));
                let v = (area(&h) * 0.5, area(&bq) * 0.3, None);
                bad.extend(run(&format!("axis={axis:?} φ={phi} θ={theta}"), &a, &b, v));
            }
        }
    }
    // Every volume is the exact clip's to 3e-17. Tier 3′ cannot decide a few
    // of the bodies, and decides none of them wrong: a piece in band of
    // `A ∖ B`'s own boundary at any θ, turned by 0.05 about `x`, and at θ < 0
    // turned by −0.05 about `y`; and whether `B ∖ A`'s two solids overlap
    // where they touch, at θ > 0 turned by 0.05 about `x`.
    // (work/restfront/a-finished-body-is-gated-at-tier-3-alone-so-a-body-the-census-refuses-finishes.md)
    report(bad, |b| {
        let about = |axis: &str, phi: &str| b.contains(axis) && b.contains(phi);
        let (x, y) = (about("x: 1.0", "φ=0.05"), about("y: 1.0", "φ=-0.05"));
        let negative = b.contains("θ=-");
        let undecided = |op: &str, said: &str| {
            b.contains(&format!("{op}: OK BAD t2=true t3p=false"))
                && b.contains("operand=true")
                && b.ends_with(&format!(" census={said}"))
        };
        let crosses = undecided("A ∖ B", "BoundaryCrossesItselfUndecided(PieceInBand)");
        let overlap = undecided("B ∖ A", "CensusUndecidable(MayOverlap)");
        ((x || (y && negative)) && crosses) || (x && !negative && overlap)
    });
}

/// A reflex corner split at its bisector: `A`'s corner at the origin
/// runs 0°..250°, its edge in short (`sh`) at 250°.
#[test]
fn review_reflex() {
    let s = 300.0 * tol().eps();
    let mut bad = Vec::new();
    for sh in [s, 0.05] {
        for theta in THETAS {
            let a250 = 250f64.to_radians();
            let ap = [
                (0.0, 0.0),
                (0.5, 0.0),
                (0.5, 0.5),
                (-0.5, 0.5),
                (-0.5, -0.5),
                (0.1, -0.5),
                (sh * a250.cos(), sh * a250.sin()),
            ];
            // Reorder so the last point precedes the origin: already does.
            let bq = boss(s, 0.4, theta);
            let sq = [(0.0, 0.0), (0.5, 0.0), (0.5, 0.5), (0.0, 0.5)];
            let a = prism(vec![poly(&ap)], -0.5, 0.5, None);
            let b = prism(vec![poly(&bq)], -0.3, 0.3, None);
            let v = (
                area(&ap) * 0.5,
                area(&bq) * 0.3,
                Some(area(&clip(&bq, &sq)) * 0.3),
            );
            bad.extend(run(&format!("reflex sh={sh} θ={theta}"), &a, &b, v));
        }
    }
    report(bad, none);
}
