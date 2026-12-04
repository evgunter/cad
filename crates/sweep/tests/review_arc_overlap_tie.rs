//! Review probes for PR 8189 (EMBEDCORNER arc-overlap-tie). Not for merge.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::{
    Body, BooleanResult, Cell, CensusContact, ContactRecords, SplitPart, ValidationError, subtract,
    transform_rigid, validate_geometric, validate_pseudomanifold,
};

fn tol() -> Tol {
    Tol::witness()
}

fn keeled(s: f64, turn: f64) -> Body<f64> {
    let loop_of = |pts: &[(f64, f64)]| pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect();
    let ring = revolved_about_y(
        loop_of(&[(0.5, 0.0), (3.0, 0.0), (3.0, 2.0), (0.5, 2.0)]),
        Revolution::Partial(1.5 * PI),
        tol(),
    );
    let tip = 1.0 + s * tol().eps();
    let v = revolved_about_y(
        loop_of(&[(1.7, 2.5), (2.0, tip), (2.3, 2.5)]),
        Revolution::Partial(150f64.to_radians()),
        tol(),
    );
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), turn.to_radians());
    let v = transform_rigid(&v, &geom_core::test_support::rigid(&turn, tol())).unwrap();
    match subtract(
        &finished("the annulus", ring, tol()),
        &finished("the V", v, tol()),
        tol(),
    ) {
        Ok(BooleanResult::Body(b)) => b.body.into_body(),
        other => panic!("the annulus less the V: {other:?}"),
    }
}

fn short(r: &Result<(), Vec<ValidationError>>) -> String {
    match r {
        Ok(()) => "Ok".into(),
        Err(es) => es
            .iter()
            .map(|e| {
                let s = format!("{e:?}");
                s.chars().take(160).collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n      "),
    }
}

/// Records every UnrecordedContact the census names, as the test door does.
fn records_from(body: &Body<f64>, errors: &[ValidationError]) -> Option<ContactRecords> {
    let mut pairs = Vec::new();
    for e in errors {
        match e {
            ValidationError::UnrecordedContact { contact, .. } => pairs.push(match *contact {
                CensusContact::EdgeEdgeOverlap { a, b } => (Cell::Edge(a), Cell::Edge(b)),
                CensusContact::EdgeEdgeCross { a, b, .. } => (Cell::Edge(a), Cell::Edge(b)),
                CensusContact::VertexOnEdge { vertex, edge } => (Cell::Vertex(vertex), Cell::Edge(edge)),
                CensusContact::VertexVertex { a, b } => (Cell::Vertex(a), Cell::Vertex(b)),
                _ => return None,
            }),
            _ => return None,
        }
    }
    Some(topo::test_support::records(body, pairs))
}

fn report(what: &str, body: &Body<f64>) -> (Result<(), Vec<ValidationError>>, Result<(), Vec<ValidationError>>) {
    let t3 = validate_geometric(body, tol());
    let t3p = validate_pseudomanifold(body, &ContactRecords::default(), tol());
    println!("PROBE {what}\n   tier3: {}\n   tier3': {}", short(&t3), short(&t3p));
    if let Err(es) = &t3p {
        if let Some(rec) = records_from(body, es) {
            let again = validate_pseudomanifold(body, &rec, tol());
            println!("   tier3' with {} records: {}", rec.len(), short(&again));
        }
    }
    if what.contains("REVERTED") {
        // main's settle (before this PR): every curved HigherOrder refuses.
        std::fs::write("/tmp/claude-0/s/487587905612/scratchpad/mainsettle", "").unwrap();
        let t3m = validate_geometric(body, tol());
        std::fs::remove_file("/tmp/claude-0/s/487587905612/scratchpad/mainsettle").unwrap();
        println!("   tier3 under main's settle: {}", short(&t3m));
    }
    (t3, t3p)
}

#[test]
fn probe_curved_keel_slit_and_its_reverted_graft() {
    for turn in [-20.0, 160.0, -160.0] {
        let body = finished("body", keeled(0.0, turn), tol());
        for up in [1.0, -1.0] {
            let what = format!("turn {turn} up {up}");
            let plane = topo::test_support::split_plane(
                Point3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, up, 0.0),
                tol(),
            );
            let r = match topo::split(&body, &plane, tol()) {
                Ok(r) => r,
                Err(e) => {
                    println!("PROBE {what}: split refused {e:?}");
                    continue;
                }
            };
            for (side, part) in [("below", r.below), ("above", r.above)] {
                let SplitPart::Body(half) = part else { continue };
                let half = half.into_body();
                report(&format!("{what} {side} half"), &half);
                println!("   revert of the half: {:?}", half.revert().map(drop).err());
                let big = sweep::test_support::brick::<f64>((-4.0, 4.0), (-1.0, 3.0), (-4.0, 4.0), tol());
                match subtract(&finished("box", big, tol()), &finished("half", half.clone(), tol()), tol()) {
                    Ok(BooleanResult::Body(b)) => {
                        let rec = b.contacts().clone();
                        let body = b.body.into_body();
                        println!("   box ∖ half: built, {} solids, {} records", body.solids().count(), rec.len());
                        println!("     tier3: {}", short(&validate_geometric(&body, tol())));
                        let t3p = validate_pseudomanifold(&body, &rec, tol());
                        println!("     tier3' (op records): {}", short(&t3p));
                        if let Err(es) = &t3p {
                            if let Some(more) = records_from(&body, es) {
                                let mut all = rec.clone();
                                all.extend(more.rows().iter().cloned());
                                println!("     tier3' (+ {} named): {}", more.len(), short(&validate_pseudomanifold(&body, &all, tol())));
                            }
                        }
                    }
                    other => println!("   box ∖ half: {:?}", other.map(drop).err()),
                }
                std::fs::write("/tmp/claude-0/s/487587905612/scratchpad/mainsettle", "").unwrap();
                let big = sweep::test_support::brick::<f64>((-4.0, 4.0), (-1.0, 3.0), (-4.0, 4.0), tol());
                let h = half.clone();
                let main: Result<(), String> = std::panic::catch_unwind(move || {
                    subtract(&finished("box", big, tol()), &finished("half", h, tol()), tol())
                        .map(drop)
                        .map_err(|e| format!("{e:?}"))
                })
                .unwrap_or_else(|_| Err("the half is no finished operand (panicked in finished)".into()));
                std::fs::remove_file("/tmp/claude-0/s/487587905612/scratchpad/mainsettle").unwrap();
                println!("   box ∖ half under main's settle: {:?}", main.err().map(|e| e.chars().take(220).collect::<String>()));
                let host = sweep::test_support::brick::<f64>((-4.0, 4.0), (-1.0, 3.0), (-4.0, 4.0), tol());
                let (solid, _) = host.solids().next().unwrap();
                let grafted = topo::test_support::grafted_reverted_unrefused(&host, solid, &half);
                report(&format!("{what} {side} half REVERTED in box"), &grafted);
            }
        }
    }
}


/// Delta review: wrong-side keels at poses the witness lacks, and turned over.
#[test]
fn delta_wrong_side_keels_at_new_poses() {
    let flip = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), PI);
    for (label, s, turn, flipped) in [
        ("turn -60", 0.0, -60.0, false),
        ("turn 130", 0.0, 130.0, false),
        ("turn -20 tip +0.6eps", 0.6, -20.0, false),
        ("turn -20 tip -0.6eps", -0.6, -20.0, false),
        ("turn -20 turned over", 0.0, -20.0, true),
        ("turn 160 turned over", 0.0, 160.0, true),
    ] {
        let mut b = keeled(s, turn);
        let y = if flipped {
            b = transform_rigid(&b, &geom_core::test_support::rigid(&flip, tol())).unwrap();
            -1.0
        } else {
            1.0
        };
        let body = finished("body", b, tol());
        for up in [1.0, -1.0] {
            let plane = topo::test_support::split_plane(Point3::new(0.0, y, 0.0), Vec3::new(0.0, up, 0.0), tol());
            let r = match topo::split(&body, &plane, tol()) {
                Ok(r) => r,
                Err(e) => { println!("DELTA {label} up {up}: split refused {e:?}"); continue; }
            };
            for (side, part) in [("below", r.below), ("above", r.above)] {
                let SplitPart::Body(half) = part else { continue };
                let half = half.into_body();
                let t3p = validate_pseudomanifold(&half, &ContactRecords::default(), tol());
                let slit = t3p.as_ref().is_err_and(|es| es.iter().any(|e| matches!(e, ValidationError::UnrecordedContact { contact: CensusContact::EdgeEdgeOverlap { .. }, .. })));
                if !slit { continue; }
                println!("DELTA {label} up {up} {side} (slit half)");
                complete_and_print("   half", &half, &ContactRecords::default());
                let lo = if flipped { (-3.0, 1.0) } else { (-1.0, 3.0) };
                let host = sweep::test_support::brick::<f64>((-4.0, 4.0), lo, (-4.0, 4.0), tol());
                let (solid, _) = host.solids().next().unwrap();
                let grafted = topo::test_support::grafted_reverted_unrefused(&host, solid, &half);
                println!("   grafted tier3: {}", short(&validate_geometric(&grafted, tol())));
                complete_and_print("   grafted", &grafted, &ContactRecords::default());
                match subtract(&finished("box", host.clone(), tol()), &finished("half", half.clone(), tol()), tol()) {
                    Ok(BooleanResult::Body(c)) => {
                        let held = c.contacts().clone();
                        let c = c.body.into_body();
                        println!("   cut tier3: {}", short(&validate_geometric(&c, tol())));
                        complete_and_print("   cut", &c, &held);
                    }
                    other => println!("   cut: {:?}", other.map(drop).err()),
                }
            }
        }
    }
}

fn complete_and_print(what: &str, body: &Body<f64>, held: &ContactRecords) {
    let first = validate_pseudomanifold(body, held, tol());
    match &first {
        Ok(()) => println!("{what} tier3' (held): Ok"),
        Err(es) => match records_from(body, es) {
            Some(more) => {
                let mut all = held.clone();
                all.extend(more.rows().iter().cloned());
                println!("{what} tier3' complete ({} named): {}", more.len(), short(&validate_pseudomanifold(body, &all, tol())));
            }
            None => println!("{what} tier3' (held): {}", short(&first)),
        },
    }
}

/// Delta review 3: an UNTIED curved overlap (a cylinder and an annulus
/// pinched along one circle, seams turned apart) through the void door.
#[test]
fn delta3_untied_curved_pinch_through_the_void_door() {
    let loop_of = |pts: &[(f64, f64)]| pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect();
    let cyl = revolved_about_y(loop_of(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]), Revolution::Full, tol());
    let ann = revolved_about_y(loop_of(&[(1.0, 1.0), (2.0, 1.0), (2.0, 2.0), (1.0, 2.0)]), Revolution::Full, tol());
    for turn in [0.0, 50.0] {
        let r = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), f64::to_radians(turn));
        let ann = transform_rigid(&ann, &geom_core::test_support::rigid(&r, tol())).unwrap();
        let u = match topo::union(&finished("cyl", cyl.clone(), tol()), &finished("ann", ann, tol()), tol()) {
            Ok(BooleanResult::Body(u)) => u,
            other => { println!("D3 turn {turn}: union {:?}", other.map(drop).err()); continue; }
        };
        let held = u.contacts().clone();
        let pinch = u.body.into_body();
        println!("D3 turn {turn}: pinch solids {} tier3 {}", pinch.solids().count(), short(&validate_geometric(&pinch, tol())));
        complete_and_print("   pinch (right side)", &pinch, &held);
        let host = sweep::test_support::brick::<f64>((-3.0, 3.0), (-1.0, 3.0), (-3.0, 3.0), tol());
        let (solid, _) = host.solids().next().unwrap();
        // the public void door
        let mut dst = host.clone();
        let evidence = topo::VoidEvidence {
            shells: pinch.shells().map(|(s, _)| (s, topo::VoidContainment::Probed(topo::SolidContainment::In))).collect(),
        };
        let solids = vec![solid; pinch.solids().count()];
        match topo::insert_voids(&mut dst, &solids, pinch.clone(), &evidence) {
            Ok(_) => {
                println!("   insert_voids: BUILT; tier3 {}", short(&validate_geometric(&dst, tol())));
                complete_and_print("   voided", &dst, &ContactRecords::default());
            }
            Err(e) => println!("   insert_voids: {e:?}"),
        }
        match subtract(&finished("box", host.clone(), tol()), &finished("pinch", pinch.clone(), tol()), tol()) {
            Ok(BooleanResult::Body(c)) => println!("   box ∖ pinch: BUILT tier3 {}", short(&validate_geometric(&c.body.into_body(), tol()))),
            other => println!("   box ∖ pinch: {:?}", other.map(drop).err().map(|e| format!("{e:?}").chars().take(200).collect::<String>())),
        }
    }
}

/// Delta review 3: the line pinwheel revolved, so the doubled core's
/// corner lines become coincident arcs resting on confirmed face pairs.
#[test]
fn delta3_revolved_pinwheel() {
    let shift = 4.0;
    let a = [(-2.0, -2.0), (3.0, -2.0), (1.0, 0.0), (1.0, 1.0), (3.0, 3.0), (-2.0, 3.0), (0.0, 1.0), (0.0, 0.0)];
    let b = [(0.0, 0.0), (1.0, 0.0), (3.0, -2.0), (3.0, 3.0), (1.0, 1.0), (0.0, 1.0), (-2.0, 3.0), (-2.0, -2.0)];
    let loop_of = |pts: &[(f64, f64)]| pts.iter().map(|&(x, y)| (Point2::new(x + shift, y), 0.0)).collect::<Vec<_>>();
    let pa = revolved_about_y(loop_of(&a), Revolution::Partial(1.0), tol());
    let pb = revolved_about_y(loop_of(&b), Revolution::Partial(1.25), tol());
    let r = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), 0.25);
    let pb = transform_rigid(&pb, &geom_core::test_support::rigid(&r, tol())).unwrap();
    let mut body = pa;
    topo::graft_disjoint(&mut body, &finished("B", pb, tol())).unwrap();
    println!("PIN tier3: {}", short(&validate_geometric(&body, tol())));
    let mut pairs: Vec<(topo::Cell, topo::Cell)> = Vec::new();
    let mut last = Ok(());
    for round in 0..5 {
        let recs = topo::test_support::records(&body, pairs.iter().copied());
        last = validate_pseudomanifold(&body, &recs, tol());
        let Err(es) = &last else { break };
        let fresh: Vec<_> = es.iter().filter_map(|e| {
            let ValidationError::UnrecordedContact { contact, .. } = e else { return None };
            Some(match *contact {
                CensusContact::VertexVertex { a, b } => (Cell::Vertex(a), Cell::Vertex(b)),
                CensusContact::VertexOnFace { vertex, face } => (Cell::Vertex(vertex), Cell::Face(face)),
                CensusContact::VertexOnEdge { vertex, edge } => (Cell::Vertex(vertex), Cell::Edge(edge)),
                CensusContact::EdgeEdgeOverlap { a, b } | CensusContact::EdgeEdgeCross { a, b, .. } => (Cell::Edge(a), Cell::Edge(b)),
                CensusContact::EdgeFaceOverlap { edge, face } => (Cell::Edge(edge), Cell::Face(face)),
                CensusContact::ConformalPatch { ref finding } | CensusContact::FaceFaceTangent { ref finding } => (Cell::Face(finding.pair.a), Cell::Face(finding.pair.b)),
                _ => return None,
            })
        }).filter(|p| !pairs.contains(p)).collect();
        println!("PIN round {round}: {} findings, {} fresh records", es.len(), fresh.len());
        if fresh.is_empty() { break; }
        pairs.extend(fresh);
    }
    let no_ee: Vec<_> = pairs.iter().copied().filter(|p| !matches!(p, (Cell::Edge(_), Cell::Edge(_)))).collect();
    let r = validate_pseudomanifold(&body, &topo::test_support::records(&body, no_ee.iter().copied()), tol());
    if let Err(es) = &r {
        let ee_unrec = es.iter().filter(|e| matches!(e, ValidationError::UnrecordedContact { contact: CensusContact::EdgeEdgeOverlap { .. }, .. })).count();
        let wedges = es.iter().filter(|e| matches!(e, ValidationError::CoincidentWedgesOverlap { .. } | ValidationError::CoincidentWedgesOverlapUndecided { .. })).count();
        println!("PIN no-EE-records: {} findings, {ee_unrec} EE unrecorded, {wedges} wedge findings", es.len());
    }
    match &last {
        Ok(()) => println!("PIN final: Ok"),
        Err(es) => {
            let mut kinds: Vec<String> = es.iter().map(|e| format!("{e:?}").split([' ', '{', '(']).next().unwrap().to_owned()).collect();
            kinds.sort();
            println!("PIN final kinds: {kinds:?}");
            for e in es.iter().filter(|e| matches!(e, ValidationError::CoincidentWedgesOverlap { .. } | ValidationError::CoincidentWedgesOverlapUndecided { .. })) {
                println!("   {}", format!("{e:?}").chars().take(200).collect::<String>());
            }
        }
    }
}
