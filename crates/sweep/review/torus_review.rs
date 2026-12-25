//! Review probes: a torus is claimed once. Each prints what a body answers.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]

use geom::Surface;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::test_support::{revolved_about_y, rigid_places};
use sweep::{ExtrudeSide, Extrusion, Revolution, extrude};
use topo::{Body, FaceKey, ValidationError};

const PI: f64 = core::f64::consts::PI;

fn p(x: f64, y: f64, b: f64) -> (Point2<f64>, f64) {
    (Point2::new(x, y), b)
}

fn donut(major: f64, minor: f64, tol: Tol) -> Body<f64> {
    revolved_about_y(
        vec![p(major, -minor, 1.0), p(major, minor, 1.0)],
        Revolution::Full,
        tol,
    )
}

fn prism(at: SketchPlane<f64>, s: Vec<(Point2<f64>, f64)>, h: f64, tol: Tol) -> Body<f64> {
    let s = Profile::new(at, vec![bulge_loop(s)]).validate(tol).unwrap();
    extrude(&s, Extrusion::straight(h, ExtrudeSide::Along), tol)
        .unwrap()
        .body
        .into_body()
}

fn slab(x0: f64, x1: f64, s: f64, tol: Tol) -> Body<f64> {
    let at = SketchPlane::xy_at(Point3::new(0.0, 0.0, -6.0 * s));
    let v = vec![
        p(x0, -5.0 * s, 0.0),
        p(x1, -5.0 * s, 0.0),
        p(x1, 5.0 * s, 0.0),
        p(x0, 5.0 * s, 0.0),
    ];
    prism(at, v, 12.0 * s, tol)
}

/// A round rod of radius `rho` along y through `(x, z)`, from `y0` up `h`.
fn rod(rho: f64, at: (f64, f64, f64), h: f64, tol: Tol) -> Body<f64> {
    let along_y = Affine3::rotation_about_axis(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        -PI / 2.0,
    );
    let place = Affine3::translation(Vec3::new(at.0, at.1, at.2)) * along_y;
    prism(
        rigid_places(&[place], tol)[0],
        vec![p(-rho, 0.0, 1.0), p(rho, 0.0, 1.0)],
        h,
        tol,
    )
}

enum Op {
    Less,
    Union,
    Meet,
}

fn join(a: &Body<f64>, b: &Body<f64>, op: &Op, tol: Tol) -> Result<Body<f64>, String> {
    let fin = |b: &Body<f64>| -> Result<_, String> {
        topo::validate_geometric(b, tol).map_err(|e| format!("operand: {:?}", e.iter().map(short).collect::<Vec<_>>()))?;
        Ok(sweep::test_support::finished("operand", b.clone(), tol))
    };
    let (a, b) = (fin(a)?, fin(b)?);
    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match op {
        Op::Less => topo::subtract(&a, &b, tol),
        Op::Union => topo::union(&a, &b, tol),
        Op::Meet => topo::intersect(&a, &b, tol),
    }))
    .map_err(|_| "boolean: PANICKED".to_string())?;
    let out = out.map_err(|e| {
        let s = format!("{e:?}");
        format!("boolean: {}", &s[..s.len().min(300)])
    })?;
    Ok(out.body().ok_or("empty")?.body.clone().into_body())
}

fn torus_faces(body: &Body<f64>) -> Vec<FaceKey> {
    body.faces()
        .map(|(f, _)| f)
        .filter(|&f| matches!(body.face_surface(f), Ok(Surface::Torus { .. })))
        .collect()
}

fn flip(body: &Body<f64>, which: &[FaceKey], tol: Tol) -> Body<f64> {
    which.iter().fold(body.clone(), |b, &f| {
        b.flipped_face_sense_for_tests(f, tol).unwrap()
    })
}

/// Everything turned over but the torus faces' bits.
fn turned(body: &Body<f64>, tol: Tol) -> Body<f64> {
    flip(&body.revert().unwrap(), &torus_faces(body), tol)
}

fn short(e: &ValidationError) -> String {
    let s = format!("{e:?}");
    s[..s.len().min(160)].to_string()
}

fn verdict(body: &Body<f64>, tol: Tol) -> String {
    let v = match topo::validate_geometric(body, tol) {
        Ok(()) => "PASSES".to_string(),
        Err(e) => format!("REFUSED {:?}", e.iter().map(short).collect::<Vec<_>>()),
    };
    let m = match topo::test_support::measure_unvalidated(
        body,
        tol,
        topo::test_support::pinned_resolution(tol),
    ) {
        Ok(m) => format!("{:.6e}", m.enclosure.volume),
        Err(e) => {
            let s = format!("{e:?}");
            s[..s.len().min(200)].to_string()
        }
    };
    format!("gate: {v}\n      door: {m}")
}

fn say(what: &str, body: &Body<f64>, tol: Tol) {
    let t = std::time::Instant::now();
    println!(
        "[{what}] torus faces {} of {}\n      {}  ({:.1?})",
        torus_faces(body).len(),
        body.faces().count(),
        verdict(body, tol),
        t.elapsed()
    );
}

fn both(what: &str, body: &Body<f64>, tol: Tol) {
    say(what, body, tol);
    say(&format!("{what}, turned"), &turned(body, tol), tol);
}

/// Claim 7: a sound face that is the rest round a loop of arcs.
#[test]
fn c7_notched_donut_of_arcs() {
    let tol = Tol::witness();
    // The outer sliver of the tube beyond x = 1.7 (R 1.5, r 0.5), one radian
    // of it: a cylinder patch, two caps, one torus face of four arcs.
    let (dx, r) = (0.2_f64, 0.5_f64);
    let h = (r * r - dx * dx).sqrt();
    let half = h.atan2(dx); // the arc's half angle about (1.5, 0)
    let bulge = (half / 2.0).tan();
    let small = revolved_about_y(
        vec![p(1.7, -h, bulge), p(1.7, h, 0.0)],
        Revolution::Partial(1.0),
        tol,
    );
    let whole = 2.0 * PI * PI * 1.5 * 0.25;
    println!("whole donut {whole:.6e}");
    both("one radian of a sliver of the tube (its turned twin is the notched donut)", &small, tol);
}

/// Claim 4: a small hole through a big ring.
#[test]
fn c4_small_hole_in_a_ring() {
    let tol = Tol::witness();
    println!("eps {:e}", tol.eps());
    for (major, minor, rho) in [
        (0.05, 0.005, 0.0005),
        (0.05, 0.005, 0.001),
        (0.05, 0.005, 0.0015),
        (0.18, 0.015, 0.0015),
        (0.18, 0.015, 0.0025),
        (0.18, 0.015, 0.004),
        (1.5, 0.5, 0.005),
        (1.5, 0.5, 0.01),
    ] {
        // Off the ring's top circle, so only the outer face is pierced.
        let x = major + 0.5 * minor;
        let cut = rod(rho, (x, -2.0 * minor, 0.2 * minor), 4.0 * minor, tol);
        let what = format!("ring R {major} r {minor}, a hole of radius {rho}");
        match join(&donut(major, minor, tol), &cut, &Op::Less, tol) {
            Ok(b) => say(&what, &b, tol),
            Err(e) => println!("[{what}] {e}"),
        }
    }
}

/// Claim 4: a small boss on a big ring, and a blind hole.
#[test]
fn c4_small_boss_and_blind_hole() {
    let tol = Tol::witness();
    println!("eps {:e}", tol.eps());
    for (major, minor, rho) in [(0.05, 0.005, 0.001), (0.18, 0.015, 0.0025)] {
        let x = major + 0.5 * minor;
        for (what, op) in [("a pin", Op::Union), ("a blind hole", Op::Less)] {
            let cut = rod(rho, (x, 0.0, 0.2 * minor), 2.0 * minor, tol);
            let what = format!("ring R {major} r {minor}, {what} of radius {rho}");
            match join(&donut(major, minor, tol), &cut, &op, tol) {
                Ok(b) => say(&what, &b, tol),
                Err(e) => println!("[{what}] {e}"),
            }
        }
    }
}

/// Claims 1, 2: pairs with one face turned, and both.
#[test]
fn c2_one_face_turned() {
    let tol = Tol::witness();
    let d = donut(1.5, 0.5, tol);
    let mut bodies = vec![
        ("drilled", join(&d, &rod(0.15, (1.5, -2.0, 0.1), 4.0, tol), &Op::Less, tol)),
        ("cut at 0.5", join(&d, &slab(0.5, 9.0, 1.0, tol), &Op::Less, tol)),
        ("cut at 1.6", join(&d, &slab(1.6, 9.0, 1.0, tol), &Op::Less, tol)),
        ("whole", Ok(d.clone())),
    ];
    bodies.push((
        "part ring",
        Ok(revolved_about_y(
            vec![p(1.5, -0.5, 1.0), p(1.5, 0.5, 1.0)],
            Revolution::Partial(2.0),
            tol,
        )),
    ));
    for (what, body) in bodies {
        match body {
            Ok(b) => {
                both(what, &b, tol);
                for f in torus_faces(&b) {
                    say(&format!("{what}, one bit turned"), &flip(&b, &[f], tol), tol);
                }
            }
            Err(e) => println!("[{what}] {e}"),
        }
    }
}

/// Claim 13: two regions that share no edge, one and both turned.
#[test]
fn c13_two_regions() {
    let tol = Tol::witness();
    let at = |z0: f64| {
        let along = Affine3::rotation_about_axis(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            -PI / 2.0,
        );
        rigid_places(&[Affine3::translation(Vec3::new(0.0, z0, 0.0)) * along], tol)[0]
    };
    let _ = at;
    let d = donut(1.5, 0.5, tol);
    // A box the donut stands out of at its two x ends: two caps, one face each.
    let plate = |x0: f64, x1: f64| {
        prism(
            SketchPlane::xy_at(Point3::new(0.0, 0.0, -2.5)),
            vec![p(x0, -0.9, 0.0), p(x1, -0.9, 0.0), p(x1, 1.1, 0.0), p(x0, 1.1, 0.0)],
            5.2,
            tol,
        )
    };
    let plate = plate(-1.75, 1.82);
    match join(&d, &plate, &Op::Union, tol) {
        Ok(b) => {
            both("a box with two bulges of one donut", &b, tol);
            let faces = torus_faces(&b);
            say("box, both bits alone", &flip(&b, &faces, tol), tol);
            say("box, one bit turned", &flip(&b, &faces[..1], tol), tol);
            let mut one = b.revert().unwrap();
            one = flip(&one, &faces[..1], tol);
            say("box reverted, one torus bit turned back", &one, tol);
        }
        Err(e) => println!("[plate] {e}"),
    }
    // A donut through a wall across the ring: two half rings stand out of it.
    let wall = slab(-0.2, 0.2, 1.0, tol);
    match join(&d, &wall, &Op::Union, tol) {
        Ok(b) => both("donut through a wall", &b, tol),
        Err(e) => println!("[wall] {e}"),
    }
}

/// Claim 5: small bodies and thin faces.
#[test]
fn c5_thin_and_small() {
    let tol = Tol::witness();
    println!("eps {:e}", tol.eps());
    let d = donut(0.05, 0.005, tol);
    // A plane that leaves the outer face a shallow cap off the ring.
    for depth in [1e-5, 1e-4, 1e-3] {
        let x = 0.055 - depth;
        for (what, op) in [("less", Op::Less), ("meet", Op::Meet)] {
            let what = format!("ring 100 mm {what} x > {x}");
            match join(&d, &slab(x, 0.9, 0.05, tol), &op, tol) {
                Ok(b) => say(&what, &b, tol),
                Err(e) => println!("[{what}] {e}"),
            }
        }
    }
    // Near the seam circle: slivers of the inner half.
    for off in [1e-5, 1e-4, 1e-3] {
        let x = 0.05 - off;
        let what = format!("ring 100 mm meet x > {x}");
        match join(&d, &slab(x, 0.9, 0.05, tol), &Op::Meet, tol) {
            Ok(b) => say(&what, &b, tol),
            Err(e) => println!("[{what}] {e}"),
        }
    }
}

/// Claim 1: random cuts. `TORUS_SEEDS=a..b`.
#[test]
fn c1_random_cuts() {
    let tol = Tol::witness();
    let (from, to) = std::env::var("TORUS_SEEDS")
        .ok()
        .and_then(|s| {
            let (a, b) = s.split_once("..")?;
            Some((a.parse().ok()?, b.parse().ok()?))
        })
        .unwrap_or((0_u64, 6_u64));
    let (mut built, mut wrong) = (0, 0);
    for seed in from..to {
        let mut s = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03;
        let mut next = move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s >> 11) as f64 / (1u64 << 53) as f64
        };
        let mut body = donut(1.5, 0.5, tol);
        let cuts = 1 + (next() * 3.0) as usize;
        let mut told = Vec::new();
        for _ in 0..cuts {
            let tool = if next() < 0.5 {
                // A rod somewhere through the tube, tilted.
                let (th, rho) = (next() * 2.0 * PI, 0.08 + 0.25 * next());
                let (tilt, rad) = (0.8 * (next() - 0.5), 1.2 + 0.6 * next());
                told.push(format!("rod th {th:.3} rho {rho:.3} tilt {tilt:.3} at {rad:.3}"));
                let m = Affine3::rotation_about_axis(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 1.0, 0.0),
                    th,
                ) * Affine3::translation(Vec3::new(rad, -2.0, -2.0 * tilt.tan()))
                    * Affine3::rotation_about_axis(
                        Point3::new(0.0, 0.0, 0.0),
                        Vec3::new(1.0, 0.0, 0.0),
                        -PI / 2.0 + tilt,
                    );
                prism(
                    rigid_places(&[m], tol)[0],
                    vec![p(-rho, 0.0, 1.0), p(rho, 0.0, 1.0)],
                    4.5,
                    tol,
                )
            } else {
                // A half space at a random pose.
                let (th, tilt, off) = (next() * 2.0 * PI, 1.2 * (next() - 0.5), 0.3 + 1.5 * next());
                told.push(format!("plane th {th:.3} tilt {tilt:.3} off {off:.3}"));
                let m = Affine3::rotation_about_axis(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 1.0, 0.0),
                    th,
                ) * Affine3::rotation_about_axis(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    tilt,
                ) * Affine3::translation(Vec3::new(0.0, 0.0, -5.0));
                prism(
                    rigid_places(&[m], tol)[0],
                    vec![p(off, -5.0, 0.0), p(off + 6.0, -5.0, 0.0), p(off + 6.0, 5.0, 0.0), p(off, 5.0, 0.0)],
                    10.0,
                    tol,
                )
            };
            match join(&body, &tool, &Op::Less, tol) {
                Ok(b) => body = b,
                Err(e) => told.push(format!("SKIPPED {}", &e[..e.len().min(60)])),
            }
        }
        let faces = torus_faces(&body);
        let good = topo::validate_geometric(&body, tol);
        let bad = topo::validate_geometric(&turned(&body, tol), tol);
        let over = matches!(&bad, Err(e) if e.iter().any(|e| matches!(e, ValidationError::SeamRegionOvercovered { .. })));
        let only = matches!(&bad, Err(e) if e.iter().all(|e| matches!(e, ValidationError::SeamRegionOvercovered { .. })));
        built += 1;
        let flag = if good.is_err() || (!over && faces.len() > 1) { wrong += 1; "LOOK" } else { "ok" };
        println!(
            "{flag} seed {seed}: {told:?}\n   torus faces {}, true {}, turned over {over} (only {only}) {}",
            faces.len(),
            good.as_ref().map_or_else(|e| format!("{:?}", e.iter().map(short).collect::<Vec<_>>()), |()| "passes".into()),
            if over { String::new() } else { format!("{:?}", bad.map_err(|e| e.iter().map(short).collect::<Vec<_>>())) },
        );
    }
    println!("built {built}, to look at {wrong}");
}

/// Claim 1: random cuts. `TORUS_SEEDS=a..b`.
#[test]
fn c1b_random_planes() {
    let tol = Tol::witness();
    let (from, to) = std::env::var("TORUS_SEEDS")
        .ok()
        .and_then(|s| {
            let (a, b) = s.split_once("..")?;
            Some((a.parse().ok()?, b.parse().ok()?))
        })
        .unwrap_or((0_u64, 6_u64));
    let (mut built, mut wrong) = (0, 0);
    for seed in from..to {
        let mut s = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03;
        let mut next = move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s >> 11) as f64 / (1u64 << 53) as f64
        };
        let mut body = donut(1.5, 0.5, tol);
        let cuts = 1 + (next() * 3.0) as usize;
        let mut told = Vec::new();
        for _ in 0..cuts {
            let tool = if next() < 0.0 {
                // A rod somewhere through the tube, tilted.
                let (th, rho) = (next() * 2.0 * PI, 0.08 + 0.25 * next());
                let (tilt, rad) = (0.8 * (next() - 0.5), 1.2 + 0.6 * next());
                told.push(format!("rod th {th:.3} rho {rho:.3} tilt {tilt:.3} at {rad:.3}"));
                let m = Affine3::rotation_about_axis(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 1.0, 0.0),
                    th,
                ) * Affine3::translation(Vec3::new(rad, -2.0, -2.0 * tilt.tan()))
                    * Affine3::rotation_about_axis(
                        Point3::new(0.0, 0.0, 0.0),
                        Vec3::new(1.0, 0.0, 0.0),
                        -PI / 2.0 + tilt,
                    );
                prism(
                    rigid_places(&[m], tol)[0],
                    vec![p(-rho, 0.0, 1.0), p(rho, 0.0, 1.0)],
                    4.5,
                    tol,
                )
            } else {
                // A half space at a random pose.
                let (th, tilt, off) = (next() * 2.0 * PI, 0.0 * next(), 0.2 + 1.7 * next());
                told.push(format!("plane th {th:.3} tilt {tilt:.3} off {off:.3}"));
                let m = Affine3::rotation_about_axis(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 1.0, 0.0),
                    th,
                ) * Affine3::rotation_about_axis(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    tilt,
                ) * Affine3::translation(Vec3::new(0.0, 0.0, -5.0));
                prism(
                    rigid_places(&[m], tol)[0],
                    vec![p(off, -5.0, 0.0), p(off + 6.0, -5.0, 0.0), p(off + 6.0, 5.0, 0.0), p(off, 5.0, 0.0)],
                    10.0,
                    tol,
                )
            };
            match join(&body, &tool, &Op::Less, tol) {
                Ok(b) => body = b,
                Err(e) => told.push(format!("SKIPPED {}", &e[..e.len().min(60)])),
            }
        }
        let faces = torus_faces(&body);
        let good = topo::validate_geometric(&body, tol);
        let bad = topo::validate_geometric(&turned(&body, tol), tol);
        let over = matches!(&bad, Err(e) if e.iter().any(|e| matches!(e, ValidationError::SeamRegionOvercovered { .. })));
        let only = matches!(&bad, Err(e) if e.iter().all(|e| matches!(e, ValidationError::SeamRegionOvercovered { .. })));
        built += 1;
        let flag = if good.is_err() || (!over && faces.len() > 1) { wrong += 1; "LOOK" } else { "ok" };
        println!(
            "{flag} seed {seed}: {told:?}\n   torus faces {}, true {}, turned over {over} (only {only}) {}",
            faces.len(),
            good.as_ref().map_or_else(|e| format!("{:?}", e.iter().map(short).collect::<Vec<_>>()), |()| "passes".into()),
            if over { String::new() } else { format!("{:?}", bad.map_err(|e| e.iter().map(short).collect::<Vec<_>>())) },
        );
    }
    println!("built {built}, to look at {wrong}");
}

/// Claim 4: a split ring, revolved: all of the ring but a slot.
#[test]
fn c4_split_ring_revolved() {
    let tol = Tol::witness();
    println!("eps {:e}", tol.eps());
    for (major, minor, gap) in [
        (0.05, 0.0015, 0.0002),
        (0.05, 0.0015, 0.0005),
        (0.05, 0.0015, 0.001),
        (0.025, 0.001, 0.0002),
        (0.025, 0.001, 0.0005),
        (0.3, 0.004, 0.001),
        (0.3, 0.004, 0.002),
    ] {
        let what = format!("split ring R {major} r {minor}, slot {gap}; the gap over both faces' rims {:.2e}", gap * minor / (2.0 * major));
        match sweep::test_support::try_revolved_about_y_at(
            vec![p(major, -minor, 1.0), p(major, minor, 1.0)],
            Revolution::Partial(2.0 * PI - gap / major),
            tol,
        ) {
            Ok(ring) => say(&what, &ring, tol),
            Err(e) => println!("[{what}] revolve: {e:?}"),
        }
    }
}

/// The same split ring, its slot sawn by a Boolean.
#[test]
fn c4_split_ring_sawn() {
    let tol = Tol::witness();
    println!("eps {:e}", tol.eps());
    for (major, minor, gap) in [(0.05, 0.0015, 0.0005), (0.05, 0.005, 0.0005), (0.05, 0.005, 0.0001)] {
        let ring = donut(major, minor, tol);
        let at = SketchPlane::xy_at(Point3::new(0.0, 0.0, -gap / 2.0));
        let saw = prism(
            at,
            vec![
                p(0.5 * major, -3.0 * minor, 0.0),
                p(1.5 * major, -3.0 * minor, 0.0),
                p(1.5 * major, 3.0 * minor, 0.0),
                p(0.5 * major, 3.0 * minor, 0.0),
            ],
            gap,
            tol,
        );
        let what = format!("ring R {major} r {minor} sawn {gap}");
        match join(&ring, &saw, &Op::Less, tol) {
            Ok(b) => say(&what, &b, tol),
            Err(e) => println!("[{what}] {e}"),
        }
    }
}

/// Claims 3, 4, 11: rings of one arc-bounded region, far off and small, and
/// a ring of three torus faces.
#[test]
fn c3_far_small_and_three_faces() {
    let tol = Tol::witness();
    println!("eps {:e}", tol.eps());
    let far = |b: &Body<f64>, d: f64| {
        topo::transform_rigid(
            b,
            &geom_core::RigidMotion::translation(Vec3::new(d, 0.7 * d, -0.3 * d)).unwrap(),
        )
        .unwrap()
    };
    let ring = |major: f64, minor: f64, angle: f64| {
        revolved_about_y(
            vec![p(major, -minor, 1.0), p(major, minor, 1.0)],
            Revolution::Partial(angle),
            tol,
        )
    };
    for (major, minor, angle, d) in [
        (0.05, 0.005, 3.0, 400.0),
        (0.005, 0.0005, 3.0, 400.0),
        (0.001, 0.0002, 5.0, 400.0),
        (0.001, 0.0002, 5.0, 0.0),
        (300.0, 5.0, 5.0, 0.0),
    ] {
        both(&format!("R {major} r {minor} over {angle}, {d} off"), &far(&ring(major, minor, angle), d), tol);
    }
    // Three arcs round the tube, whole and part of the ring.
    let (r, t) = (0.5_f64, 2.0 * PI / 3.0);
    let bulge = (t / 4.0).tan();
    let tube: Vec<_> = (0..3)
        .map(|k| {
            let a = 0.3 + t * f64::from(k);
            p(1.5 + r * a.cos(), r * a.sin(), bulge)
        })
        .collect();
    both("a donut of three torus faces", &revolved_about_y(tube.clone(), Revolution::Full, tol), tol);
    both("5 rad of a ring of three", &revolved_about_y(tube, Revolution::Partial(5.0), tol), tol);
}

/// Claim 4: the least hole the Boolean drills and the gate passes.
#[test]
fn c4_least_hole() {
    let tol = Tol::witness();
    println!("eps {:e}", tol.eps());
    for (major, minor, rho) in [
        (1.5, 0.5, 0.0001),
        (1.5, 0.5, 0.0002),
        (1.5, 0.5, 0.0003),
        (1.5, 0.5, 0.001),
        (1.5, 0.5, 0.006),
        (1.5, 0.5, 0.02),
        (0.05, 0.005, 0.001),
        (0.18, 0.015, 0.0025),
    ] {
        let cut = rod(rho, (major, -2.0 * minor, 0.2 * minor), 4.0 * minor, tol);
        let what = format!("donut R {major} r {minor}, hole {rho}");
        match join(&donut(major, minor, tol), &cut, &Op::Less, tol) {
            Ok(b) => say(&what, &b, tol),
            Err(e) => println!("[{what}] {}", &e[..e.len().min(150)]),
        }
    }
}

/// Claim 13: one solid with two torus regions of one face each.
#[test]
fn c13b_two_bulges() {
    let tol = Tol::witness();
    let d = donut(1.5, 0.5, tol);
    let hex = |a: f64, m: Affine3<f64>| {
        prism(
            rigid_places(&[m], tol)[0],
            vec![
                p(-a, 0.0, 0.0),
                p(-1.0, -2.5, 0.0),
                p(1.0, -2.5, 0.0),
                p(a, 0.0, 0.0),
                p(1.0, 2.5, 0.0),
                p(-1.0, 2.5, 0.0),
            ],
            2.0,
            tol,
        )
    };
    let about = |th: f64, y: f64| {
        Affine3::translation(Vec3::new(0.0, y, 0.0))
            * Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), th)
    };
    for (what, tool) in [
        ("hex, plane +", hex(1.8, about(PI / 2.0, 1.0))),
        ("hex, plane -", hex(1.8, about(-PI / 2.0, -1.0))),
        ("hex 1.75", hex(1.75, about(PI / 2.0, 1.0))),
    ] {
        for (order, a, b) in [("donut first", &d, &tool), ("prism first", &tool, &d)] {
            match join(a, b, &Op::Union, tol) {
                Ok(b) => {
                    let what = format!("{what}, {order}");
                    both(&what, &b, tol);
                    let faces = torus_faces(&b);
                    say(&format!("{what}: one bit turned"), &flip(&b, &faces[..1], tol), tol);
                    say(&format!("{what}: both bits turned"), &flip(&b, &faces, tol), tol);
                    return;
                }
                Err(e) => println!("[{what}, {order}] {}", &e[..e.len().min(160)]),
            }
        }
    }
}

/// Grooves: a torus region whose sound bit is false.
#[test]
fn c1c_groove() {
    let tol = Tol::witness();
    let block = |y0: f64, y1: f64| {
        prism(
            SketchPlane::xy_at(Point3::new(0.0, 0.0, -3.0)),
            vec![p(-3.1, y0, 0.0), p(3.0, y0, 0.0), p(3.0, y1, 0.0), p(-3.1, y1, 0.0)],
            6.2,
            tol,
        )
    };
    let d = donut(1.5, 0.5, tol);
    for (what, b) in [
        ("a groove 0.6 deep", join(&block(-2.0, 0.1), &d, &Op::Less, tol)),
        ("a block round half a donut", {
            let half = prism(
                SketchPlane::xy_at(Point3::new(0.0, 0.0, -3.0)),
                vec![p(-3.1, -1.2, 0.0), p(0.3, -1.2, 0.0), p(0.3, 1.1, 0.0), p(-3.1, 1.1, 0.0)],
                6.2,
                tol,
            );
            join(&half, &d, &Op::Less, tol)
        }),
    ] {
        match b {
            Ok(b) => both(what, &b, tol),
            Err(e) => println!("[{what}] {}", &e[..e.len().min(200)]),
        }
    }
}
