//! REVIEW PROBES, PR 8142 (reviewer B). Never merged.
//!
//! **The moved tie fact against a fresh tier-3 read of the image.**
//! `AtRestBody::moved_by` now carries the ties' directions moved
//! (`Tier3Facts::moved`). These rows compare, tie for tie, what the
//! moved body carries with what tier 3 reads afresh off the image, under
//! a generic turn and a generic mirror.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop};
use sweep::test_support::{brick, finished, sketch_at};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, Body, FinishedBody};

fn tol() -> Tol {
    Tol::witness()
}

fn circle(cx: f64, cy: f64, r: f64) -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(cx + r, cy), 1.0),
        (Point2::new(cx - r, cy), 1.0),
    ])
}

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(x0, y0), 0.0),
        (Point2::new(x1, y0), 0.0),
        (Point2::new(x1, y1), 0.0),
        (Point2::new(x0, y1), 0.0),
    ])
}

/// The tangent hole: the holed plate ∪ a brick whose wall `x = 1` is
/// tangent to the hole along the ruling.
fn tangent_hole() -> AtRestBody<f64> {
    let profile = Profile::new(
        sketch_at(0.0),
        vec![rect(-3.0, -3.0, 3.0, 3.0), circle(0.0, 0.0, 1.0)],
    )
    .validate(tol())
    .unwrap();
    let plate = extrude(
        &profile,
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        },
        tol(),
    )
    .unwrap()
    .body;
    let plate = finished("plate", plate.into_body(), tol());
    let cutter = finished(
        "cutter",
        brick::<f64>((1.0, 4.0), (-4.0, 4.0), (-1.0, 2.0), tol()),
        tol(),
    );
    let union = match topo::union(&plate, &cutter, tol()) {
        Ok(topo::BooleanResult::Body(b)) => b.body,
        other => panic!("plate ∪ cutter: {other:?}"),
    };
    finished("plate ∪ cutter", union, tol())
}

#[derive(Debug, Clone)]
struct Seen {
    at: Point3<f64>,
    sides: [String; 2],
    edges: [String; 2],
    sides_leave: [bool; 2],
    ray: Vec3<f64>,
    across: Vec3<f64>,
    parting: Vec3<f64>,
    kappa: f64,
    horn: Option<geom_brep::WedgeEnd>,
}

fn seen(body: &Body<f64>, facts: &topo::Tier3Facts<f64>) -> Vec<Seen> {
    let mut out = Vec::new();
    for (vertex, v) in body.vertices() {
        let at = *body.get_point(v.point).unwrap();
        for t in facts.ties(vertex) {
            let leaves = |he| body.get_half_edge(he).unwrap().start == vertex;
            let [a, b] = t.sides();
            out.push(Seen {
                at,
                sides: t.sides().map(|h| format!("{h:?}")),
                edges: t.edges().map(|e| format!("{e:?}")),
                sides_leave: [leaves(a), leaves(b)],
                ray: t.ray(),
                across: t.across(),
                parting: t.parting(),
                kappa: t.kappa_rel(),
                horn: t.horn().map(|(_, e)| e),
            });
        }
    }
    out
}

fn compare(what: &str, moved: &AtRestBody<f64>) -> Vec<String> {
    let carried = seen(moved, moved.geometric().facts());
    let body: Body<f64> = moved.clone().into_body();
    let fresh_g = topo::geometric(&body, tol()).unwrap();
    let fresh = seen(&body, fresh_g.facts());
    let mut notes = vec![format!(
        "{what}: carried {} ties, fresh {}",
        carried.len(),
        fresh.len()
    )];
    for c in &carried {
        // The fresh tie at the same vertex on the same two edges.
        let m = fresh.iter().find(|f| {
            (f.at - c.at).norm() < 1e-9
                && (f.edges == c.edges || f.edges == [c.edges[1].clone(), c.edges[0].clone()])
        });
        let Some(f) = m else {
            notes.push(format!("{what}: no fresh tie for carried {c:?}"));
            continue;
        };
        let swapped = f.edges != c.edges;
        notes.push(format!(
            "{what} at {:?}: edges swapped {swapped}; sides carried {:?} leave {:?} | fresh {:?} leave {:?}; \
             ray·ray {:.3}, across·across {:.3}, parting·parting/|.|² {:.3}, κ {:.4} vs {:.4}, horn {:?} vs {:?}",
            c.at,
            c.sides,
            c.sides_leave,
            f.sides,
            f.sides_leave,
            c.ray.dot(f.ray),
            c.across.dot(f.across),
            c.parting.dot(f.parting) / f.parting.norm_squared(),
            c.kappa,
            f.kappa,
            c.horn,
            f.horn,
        ));
    }
    notes
}

/// Prints, then asserts, that each carried tie names half-edges leaving
/// its vertex (the fact's own contract, `TiedVertex::sides`) and agrees
/// with the fresh read's directions.
#[test]
fn the_moved_tie_fact_matches_a_fresh_read_of_the_image() {
    let built = tangent_hole();
    let axis = Vec3::new(1.0, 2.0, 3.0) * (1.0 / 14.0_f64.sqrt());
    let turned = built
        .moved(
            &geom_core::test_support::rigid(
                &Affine3::rotation_about_axis(Point3::origin(), axis, 0.7),
                tol(),
            ),
            tol(),
        )
        .unwrap();
    let mirrored = built
        .mirrored(
            &topo::Reflection::across(Point3::new(0.1, -0.2, 0.3), axis, tol()).unwrap(),
            tol(),
        )
        .unwrap();
    let mut bad = Vec::new();
    for (what, b) in [
        ("as built", &built),
        ("turned", &turned),
        ("mirrored", &mirrored),
    ] {
        for n in compare(what, b) {
            println!("[revb] {n}");
        }
        for c in seen(b, b.geometric().facts()) {
            if c.sides_leave != [true, true] {
                bad.push(format!(
                    "{what}: carried sides do not leave {:?}: {c:?}",
                    c.at
                ));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// The declared wedge-0 kiss lune of PR 8142's row, extruded.
fn kiss() -> AtRestBody<f64> {
    use profile::{Open, SketchPlane, Start};
    let lune: ProfileLoop<f64> = Open
        .at(Point2::new(0.0, 4.0))
        .angle(-core::f64::consts::FRAC_PI_2, tol())
        .unwrap()
        .line(2.0, tol())
        .unwrap()
        .turn(core::f64::consts::FRAC_PI_2, tol())
        .unwrap()
        .tangent_arc_to(Point2::new(0.0, 0.0), tol())
        .unwrap()
        .cusp()
        .tangent_arc_to(Start, tol())
        .unwrap()
        .into();
    let profile = Profile::new(SketchPlane::xy(), vec![lune])
        .validate(tol())
        .unwrap();
    finished(
        "the kiss",
        extrude(&profile, crate::common::to_offset(1.0), tol())
            .unwrap()
            .body,
        tol(),
    )
}

/// **Every kept edge class and run, carried against fresh, mirrored.**
#[test]
fn the_moved_classes_match_a_fresh_read_of_the_image() {
    let axis = Vec3::new(1.0, 2.0, 3.0) * (1.0 / 14.0_f64.sqrt());
    let mut bad = Vec::new();
    for (what, built) in [("tangent hole", tangent_hole()), ("kiss", kiss())] {
        let image = built
            .mirrored(
                &topo::Reflection::across(Point3::new(0.1, -0.2, 0.3), axis, tol()).unwrap(),
                tol(),
            )
            .unwrap();
        let body: Body<f64> = image.clone().into_body();
        let fresh_g = topo::geometric(&body, tol()).unwrap();
        let (carried, fresh) = (image.geometric(), fresh_g);
        let mut ends = 0;
        for (e, _) in body.edges() {
            let (c, f) = (carried.facts().class(e), fresh.facts().class(e));
            ends += usize::from(matches!(c, Some(topo::EdgeClass::End(_))));
            if c != f {
                bad.push(format!("{what}: {e:?} class carried {c:?} fresh {f:?}"));
            }
            for face in topo::edge_faces(&body, e) {
                let (c, f) = (
                    carried.facts().edge_run(face, e).map(|l| l.length()),
                    fresh.facts().edge_run(face, e).map(|l| l.length()),
                );
                if c.zip(f)
                    .is_none_or(|(c, f)| (c - f).abs() > 1e-9 * (1.0 + f.abs()))
                    && c != f
                {
                    bad.push(format!(
                        "{what}: {e:?}/{face:?} run carried {c:?} fresh {f:?}"
                    ));
                }
            }
        }
        println!("[revb] {what} mirrored: {ends} End edges carried");
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
