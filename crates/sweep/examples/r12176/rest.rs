//! Claim 2: bodies where one solid touches or overlaps itself at a pole.
use crate::common::*;
use geom_core::{Point2, Tol, Vec3};
use topo::{Body, Cell, CensusContact, ValidationError, VoidContainment, VoidEvidence};

fn ball(r: f64, z: f64, tol: Tol) -> Body<f64> {
    sweep::test_support::ball_poled_z(r, Vec3::new(0.0, 0.0, z), tol)
}
fn into(dst: &mut Body<f64>, cavity: Body<f64>) {
    let (solid, _) = dst.solids().next().unwrap();
    let evidence = VoidEvidence {
        shells: cavity
            .shells()
            .map(|(k, _)| {
                (
                    k,
                    VoidContainment::Carried {
                        sign: geom_core::Sign::Positive,
                    },
                )
            })
            .collect(),
    };
    topo::insert_void(dst, solid, cavity, &evidence).unwrap();
}
fn cells(c: &CensusContact) -> Option<(Cell, Cell)> {
    Some(match c {
        CensusContact::VertexVertex { a, b } => (Cell::Vertex(*a), Cell::Vertex(*b)),
        CensusContact::VertexOnFace { vertex, face } => (Cell::Vertex(*vertex), Cell::Face(*face)),
        CensusContact::VertexOnEdge { vertex, edge } => (Cell::Vertex(*vertex), Cell::Edge(*edge)),
        CensusContact::EdgeEdgeOverlap { a, b } => (Cell::Edge(*a), Cell::Edge(*b)),
        CensusContact::EdgeFaceOverlap { edge, face } => (Cell::Edge(*edge), Cell::Face(*face)),
        _ => return None,
    })
}
/// The gate's word, and again with every contact it lists on record.
pub fn gate(what: &str, valid: bool, body: Body<f64>, tol: Tol) {
    let t = std::time::Instant::now();
    let word = |r: Result<topo::AtRestBody<f64>, topo::NotFinished>| match r {
        Ok(b) => (format!("AT REST vol {:?}", vol(&b)), vec![]),
        Err(e) => {
            let f = e.into_findings();
            (
                f.iter()
                    .map(|e| {
                        let s = short(e);
                        s.chars().take(230).collect::<String>()
                    })
                    .collect::<Vec<_>>()
                    .join(" | "),
                f,
            )
        }
    };
    let first = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        word(topo::finish(topo::Built::of(body.clone()), tol))
    }));
    let Ok((s, found)) = first else {
        println!("[{}] {what}: PANIC", if valid { "valid" } else { "BAD" });
        return;
    };
    println!(
        "[{}] {what}: {:.1}s {s}",
        if valid { "valid" } else { "BAD" },
        t.elapsed().as_secs_f64()
    );
    let mut body = body;
    if let Err(e) = topo::mint_pcurves(&mut body, tol) {
        println!("      not minted {}", short(&e));
        return;
    }
    let prime = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        topo::validate_pseudomanifold(&body, &topo::ContactRecords::default(), tol)
    }));
    let found = match prime {
        Err(_) => {
            println!("      tier 3': PANIC");
            found
        }
        Ok(Ok(())) => {
            println!("      tier 3': OK");
            found
        }
        Ok(Err(f)) => {
            println!(
                "      tier 3': {}",
                f.iter()
                    .map(|e| {
                        let s = short(e);
                        s.chars().take(230).collect::<String>()
                    })
                    .collect::<Vec<_>>()
                    .join(" | ")
            );
            f
        }
    };
    let pairs: Vec<_> = found
        .iter()
        .filter_map(|e| match e {
            ValidationError::UnrecordedContact { contact, .. } => cells(contact),
            _ => None,
        })
        .collect();
    if !pairs.is_empty() {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let rec = topo::test_support::records(&body, pairs);
            match topo::validate_pseudomanifold(&body, &rec, tol) {
                Ok(()) => "OK".into(),
                Err(f) => f
                    .iter()
                    .map(|e| {
                        let s = short(e);
                        s.chars().take(230).collect::<String>()
                    })
                    .collect::<Vec<_>>()
                    .join(" | "),
            }
        }));
        println!("      recorded: {}", r.unwrap_or("PANIC".into()));
    }
}
fn brick(z: (f64, f64), tol: Tol) -> Body<f64> {
    sweep::test_support::brick((-4.0, 4.0), (-4.0, 4.0), z, tol)
}
pub fn run(args: &[String]) {
    let tol = Tol::witness();
    let eps = tol.eps();
    let turn = match args.get(1).map(String::as_str) {
        Some("2") => Turn::Whole(2),
        Some("4") => Turn::Whole(4),
        _ => Turn::Quarter,
    };
    let e = egg();
    let egg_at = |k: f64, dz: f64| raw(&e.placed(k.abs(), k, dz), turn, tol);
    match args[0].as_str() {
        // Two cavities, tip to tip.
        "tips" => {
            for gap in [
                0.0,
                0.5 * eps,
                5.0 * eps,
                100.0 * eps,
                -0.5 * eps,
                -5.0 * eps,
                -100.0 * eps,
                -1e-3,
                1e-3,
            ] {
                let mut b = brick((-3.0, 6.0), tol);
                into(&mut b, egg_at(1.0, 0.0));
                into(&mut b, egg_at(1.0, 2.3 + gap));
                gate(
                    &format!("two egg cavities tip to tip, gap {gap:e}"),
                    gap >= 0.0,
                    b,
                    tol,
                );
                if args.len() > 2 {
                    let mut b = brick((-3.0, 6.0), tol);
                    into(&mut b, ball(1.0, 0.0, tol));
                    into(&mut b, ball(1.0, 2.0 + gap, tol));
                    gate(&format!("  balls, gap {gap:e}"), gap >= 0.0, b, tol);
                }
            }
        }
        // A cavity whose tip is on the brick's top, and past it.
        "wall" => {
            for gap in [
                0.0,
                0.5 * eps,
                5.0 * eps,
                100.0 * eps,
                -0.5 * eps,
                -5.0 * eps,
                -100.0 * eps,
                -1e-3,
                1e-3,
            ] {
                let mut b = brick((-3.0, 1.3 + gap), tol);
                into(&mut b, egg_at(1.0, 0.0));
                gate(
                    &format!("an egg cavity's tip at the brick's top, gap {gap:e}"),
                    gap > 0.0,
                    b,
                    tol,
                );
                if args.len() > 2 {
                    let mut b = brick((-3.0, 1.0 + gap), tol);
                    into(&mut b, ball(1.0, 0.0, tol));
                    gate(&format!("  ball, gap {gap:e}"), gap > 0.0, b, tol);
                }
            }
        }
        // One egg inside another, one pole shared: the inner is `k` of the outer,
        // `flat` times as wide, so it pokes out beside the pole where it is flatter.
        "nested" => {
            for (k, flat) in [
                (0.5, 1.0),
                (0.9, 1.0),
                (0.5, 0.8),
                (0.3, 1.2),
                (0.3, 1.5),
                (0.5, 1.9),
                (0.9, 1.1),
                (0.99, 1.0),
                (0.2, 3.0),
            ] {
                // Curvature at the pole goes as z over r squared.
                let bad = k / (k * flat * k * flat) < 1.0;
                for south in [true, false] {
                    let pole = if south { -1.0 } else { 1.3 };
                    let mut b = raw(&e, turn, tol);
                    into(
                        &mut b,
                        raw(&e.placed(k * flat, k, pole - k * pole), turn, tol),
                    );
                    gate(
                        &format!(
                            "an egg cavity {k} x{flat} inside an egg, sharing the {} pole",
                            if south { "south" } else { "north" }
                        ),
                        !bad,
                        b,
                        tol,
                    );
                }
            }
        }
        "nestedball" => {
            for r in [0.5, 0.9, 0.99] {
                let mut b = ball(1.0, 0.0, tol);
                into(&mut b, ball(r, r - 1.0, tol));
                gate(&format!("ball {r} in ball"), true, b, tol);
            }
        }
        // A cavity's tip turned the wrong way, hanging into the outer egg's tip from above.
        "past" => {
            let mut b = raw(&e, turn, tol);
            into(&mut b, egg_at(0.5, 1.3 + 0.5));
            gate(
                "an egg cavity outside the egg, tips touching",
                false,
                b,
                tol,
            );
            let mut b = raw(&e, turn, tol);
            into(&mut b, egg_at(1.0, 0.0));
            gate("an egg cavity that is the egg", false, b, tol);
        }
        // One wall that dents in on itself: the north tip dented to the south one.
        "dent" => {
            for tip in [
                0.5,
                -0.5,
                -0.9,
                -1.0 + 100.0 * eps,
                -1.0 + 12.0 * eps,
                -1.0 - 100.0 * eps,
                -1.2,
            ] {
                let m = Curve {
                    degree: 3,
                    knots: vec![0.0, 0.0, 0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0, 1.0, 1.0],
                    points: vec![
                        (0.0, -1.0),
                        (0.9, -1.0),
                        (1.4, -0.4),
                        (1.3, 1.0),
                        (0.6, 1.0),
                        (0.3, tip),
                        (0.0, tip),
                    ],
                    weights: vec![1.0; 7],
                };
                gate(
                    &format!("an egg whose top is dented to {tip:?}, its floor at -1"),
                    tip > -1.0,
                    raw(&m, turn, tol),
                    tol,
                );
            }
        }
        // Wedge cavities about one axis whose ranges meet or overlap.
        "wedges" => {
            for deg in [180.0f64, 90.0, 89.0, 45.0, 1.0, 1e-3, 91.0] {
                let mut b = brick((-3.0, 3.0), tol);
                into(&mut b, raw(&e, Turn::Quarter, tol));
                let q = raw(&e, Turn::Quarter, tol);
                let q = topo::transform_rigid(
                    &topo::finish(topo::Built::of(q), tol).unwrap(),
                    &geom_core::test_support::rigid(
                        &geom_core::Affine3::rotation_about_axis(
                            geom_core::Point3::origin(),
                            Vec3::unit_z(),
                            deg.to_radians(),
                        ),
                        tol,
                    ),
                )
                .unwrap();
                into(&mut b, q);
                gate(
                    &format!("two quarter eggs cut out, the second turned {deg}"),
                    deg >= 90.0,
                    b,
                    tol,
                );
            }
        }
        // An egg in a wedge of brick: the tip on the floor of a box cavity's corner, edges.
        "solids" => {
            for gap in [0.0, -1e-3, -0.2, 1e-3] {
                let mut b = raw(&e, turn, tol);
                topo::graft_disjoint(&mut b, &egg_at(1.0, 2.3 + gap)).unwrap();
                gate(
                    &format!("two solids tip to tip, gap {gap:e}"),
                    gap >= 0.0,
                    b,
                    tol,
                );
            }
        }
        // A brick beside it in one body, its corner the egg's south pole: under it, or reaching inside.
        "corner" => {
            for (what, x, z, valid) in [
                ("under", (0.0, 2.0), (-3.0, -1.0), true),
                ("inside", (0.0, 2.0), (-1.0, 0.5), false),
                (
                    "inside, from the other side",
                    (-2.0, 0.0),
                    (-1.0, 0.5),
                    !matches!(turn, Turn::Whole(_)),
                ),
            ] {
                let mut b = raw(&e, turn, tol);
                topo::graft_disjoint(
                    &mut b,
                    &sweep::test_support::brick(
                        x,
                        (
                            if x.0 < 0.0 { -2.0 } else { 0.0 },
                            if x.0 < 0.0 { 0.0 } else { 2.0 },
                        ),
                        z,
                        tol,
                    ),
                )
                .unwrap();
                gate(
                    &format!("a brick whose corner is the pole, {what}"),
                    valid,
                    b,
                    tol,
                );
            }
        }
        "alone" => {
            for t in [
                Turn::Quarter,
                Turn::ThreeQuarters,
                Turn::Whole(2),
                Turn::Whole(4),
            ] {
                gate(&format!("{t:?}"), true, raw(&e, t, tol), tol);
            }
        }
        x => panic!("{x}"),
    }
    let _ = Point2::new(0.0, 0.0);
}
