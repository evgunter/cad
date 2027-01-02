//! Reviewer probes of PR 11587: ordinary booleans, budgets and doors.
#![allow(warnings, clippy::all, clippy::pedantic)]
#[path = "common/mod.rs"]
mod common;
#[path = "a_small_ring_in_a_spline_bounded_cap_is_measured.rs"]
mod the_prs_row;

use common::differential::{every_op_both_orders, finest_pad, judged_within};
use common::oracles::{ball_volume, lens_volume};
use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{ball_poled, ball_poled_y, finished, revolved_about_y};
use topo::{AtRestBody, Budget, Settle};

fn tol() -> Tol { Tol::witness() }

fn rod(radius: f64, start: f64, off: (f64, f64)) -> AtRestBody<f64> {
    let p = |x, y| (Point2::new(x, y), 0.0);
    let rod = revolved_about_y(vec![p(0.0, start), p(radius, start), p(radius, 2.0), p(0.0, 2.0)], sweep::Revolution::Full, tol());
    let about = |axis, angle| Affine3::rotation_about_axis(Point3::origin(), axis, angle);
    let turn = about(Vec3::unit_z(), FRAC_PI_2) * about(Vec3::unit_y(), -FRAC_PI_2);
    let turned = topo::transform_rigid(&rod, &geom_core::test_support::rigid(&turn, tol())).unwrap();
    let shift = geom_core::RigidMotion::translation(Vec3::new(0.0, off.0, off.1)).unwrap();
    finished("rod", topo::transform_rigid(&turned, &shift).unwrap(), tol())
}
fn ball() -> AtRestBody<f64> { finished("ball", ball_poled_y(1.0, Vec3::zero(), tol()), tol()) }
fn volume(b: &AtRestBody<f64>) -> f64 {
    topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol())).unwrap().enclosure.volume
}
fn core() -> AtRestBody<f64> {
    topo::intersect(&ball(), &rod(0.5, 0.3, (0.1, 0.05)), tol()).unwrap().body().unwrap().body.clone()
}
fn at(lat: f64, lon: f64) -> Vec3<f64> { Vec3::new(-lat.cos() * lon.cos(), lat.sin(), lat.cos() * lon.sin()) }

/// Ordinary use: small balls of several sizes on the capped and the drilled
/// ball, every op, both orders.
#[test]
fn small_balls_on_a_capped_and_a_drilled_ball() {
    let core = core();
    let drilled = topo::subtract(&ball(), &rod(0.5, 0.3, (0.1, 0.05)), tol()).unwrap().body().unwrap().body.clone();
    for (name, a, places) in [
        ("capped", &core, [at(0.05, 0.0), at(0.3, 0.1), at(-0.1, -0.2)]),
        ("drilled", &drilled, [at(1.1, 0.0), at(0.0, 2.5), at(-1.0, 1.0)]),
    ] {
        let va = volume(a);
        for (small, middle) in [(0.12, 0), (0.05, 1), (0.02, 2), (0.01, 0), (2e-3, 1)].map(|(s, i)| (s, places[i])) {
            let pole = Vec3::new(0.3, 1.0, 0.2);
            let bead = finished("bead", ball_poled(small, middle, pole / pole.norm(), tol()), tol());
            let v = (va, ball_volume(small), lens_volume(1.0, small, 1.0));
            let t = std::time::Instant::now();
            let runs = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| every_op_both_orders(a, &bead, v, tol())));
            let Ok(runs) = runs else { println!("{name} {small}: PANIC"); continue };
            let secs = t.elapsed().as_secs_f64();
            for (op, built, want) in runs {
                let line = judged_within(built, Some(want), tol(), finest_pad(tol(), 14.0)).line;
                println!("{name} bead {small} {op}: {}", line.chars().take(700).collect::<String>());
            }
            println!("   six ops {secs:.1} s");
        }
    }
}

/// Claims 5 and 6: many undecided rings, timed, and what a reading is.
#[test]
fn many_beads_and_what_a_reading_costs() {
    let mut body = core();
    let res = |k: f64| topo::Question { budget: Budget::readings(k), ..topo::test_support::resolution(1024.0 * tol().eps()) };
    let say = |n: usize, body: &AtRestBody<f64>| {
        let t = std::time::Instant::now();
        let (reading, past) = topo::test_support::question_work(body, tol(), res(1.0)).unwrap();
        let ms = t.elapsed().as_secs_f64() * 1e3;
        print!("{n} beads: reading {reading} in {ms:.0} ms;");
        for k in [1.0, 2.0, 4.0, 8.0] {
            let m = topo::mass_properties(body, tol(), res(k)).unwrap();
            print!(" k={k}: {:?} pad {:.2e};", m.stop, m.enclosure.volume_pad);
        }
        println!();
        let r = topo::test_support::quadrature_rounds(body, tol(), 1024.0 * tol().eps());
        println!("   quadrature_rounds: {}", format!("{r:?}").chars().take(220).collect::<String>());
    };
    say(0, &body);
    let mut n = 0;
    for ring in [0.0, 0.17, 0.3] {
        let count = if ring == 0.0 { 1 } else if ring < 0.2 { 5 } else { 8 };
        for i in 0..count {
            let a = 2.0 * PI * i as f64 / count as f64 + ring;
            let c = Vec3::new(-1.0, 0.1 + ring * a.cos(), 0.05 + ring * a.sin());
            let c = c / c.norm();
            let bead = finished("bead", ball_poled(0.02, c, Vec3::new(0.0, 1.0, 0.0), tol()), tol());
            let t = std::time::Instant::now();
            match topo::subtract(&body, &bead, tol()) {
                Ok(r) => { body = r.body().unwrap().body.clone(); n += 1; println!("op {n}: {:.2} s", t.elapsed().as_secs_f64()); }
                Err(e) => println!("bead {ring} {i}: refused {}", format!("{e:?}").chars().take(200).collect::<String>()),
            }
        }
        say(n, &body);
    }
}

fn reason(e: &impl core::fmt::Debug) -> String {
    let s = format!("{e:?}");
    for (key, name) in [("RingWoundWithFace", "RingWoundWithFace"), ("DegenerateFace", "DegenerateFace"), ("RingWinding", "Escalated RingWinding"), ("AreaSide", "Escalated AreaSide")] {
        if s.contains(key) { return name.into(); }
    }
    s.chars().take(160).collect()
}

/// Title and claim 2: one small ball taken from the PR's own core, at many
/// places inside its cap, and what refuses.
#[test]
fn a_bead_anywhere_in_the_cap() {
    let core = core();
    let mut tally = std::collections::BTreeMap::<(String, String), usize>::new();
    for small in [0.12, 0.05, 1e-3, 1e-4, 1e-5] {
        for i in 0..12 {
            let a = 2.0 * PI * i as f64 / 12.0 + 0.1;
            let rho = [0.1, 0.2, 0.27][i % 3];
            let c = Vec3::new(-1.0, 0.1 + rho * a.cos(), 0.05 + rho * a.sin());
            let c = c / c.norm();
            let bead = finished("bead", ball_poled(small, c, Vec3::new(0.0, 1.0, 0.0), tol()), tol());
            let said = |r: &Result<topo::BooleanResult<f64>, topo::BooleanError>| match r { Ok(_) => "builds".to_owned(), Err(e) => reason(e) };
            let t = std::time::Instant::now();
            let cut = said(&topo::subtract(&core, &bead, tol()));
            let secs = t.elapsed().as_secs_f64();
            let (ab, ba) = if small == 0.05 { (said(&topo::union(&core, &bead, tol())), said(&topo::union(&bead, &core, tol()))) } else { (cut.clone(), cut.clone()) };
            if ab != ba || cut != "builds" { println!("bead {small} at {c:?}: A - B {cut} ({secs:.1} s), A u B {ab}, B u A {ba}"); }
            *tally.entry((format!("{small:e}"), cut)).or_default() += 1;
        }
    }
    println!("plant {:?} fix {:?}", std::env::var("REVIEW_PLANT"), std::env::var_os("REVIEW_FIX"));
    for (k, n) in tally { println!("  {n:3} {k:?}"); }
}

/// The one bead of `1e-3` that still escalates `RingWinding`: who asks.
#[test]
fn who_escalates_at_a_millimetre() {
    let core = core();
    let a = 2.0 * PI * 3.0 / 12.0 + 0.1;
    let c = Vec3::new(-1.0, 0.1 + 0.1 * a.cos(), 0.05 + 0.1 * a.sin());
    let bead = finished("bead", ball_poled(1e-3, c / c.norm(), Vec3::new(0.0, 1.0, 0.0), tol()), tol());
    println!("{:?}", topo::subtract(&core, &bead, tol()).err());
}

/// PR 11666: what a fixed budget still buys once a ring's rounds are spent.
#[test]
fn a_fixed_budget_past_a_ringed_reading() {
    let core = core();
    let bead = finished("bead", ball_poled(0.02, at(0.05, 0.0), Vec3::new(0.0, 1.0, 0.0), tol()), tol());
    let cut = topo::subtract(&core, &bead, tol()).unwrap().body().unwrap().body.clone();
    for work in [500_000, 1_000_000, 2_000_000, 8_000_000] {
        for (name, body) in [("core", &core), ("core less a bead", &cut)] {
            let q = topo::Question { budget: Budget::work(work), ..topo::test_support::resolution(1.0 * tol().eps()) };
            let (reading, past) = topo::test_support::question_work(body, tol(), q).unwrap();
            let m = topo::mass_properties(body, tol(), q).unwrap();
            println!("work {work} {name}: reading {reading}, spent past it {past}, {:?}, pad {:.2e}", m.stop, m.enclosure.volume_pad);
        }
    }
}
