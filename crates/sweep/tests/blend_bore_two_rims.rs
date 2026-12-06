//! **Both rims of a through-bore, in ONE fillet.** A bore's two rims are
//! LADDER rims — each a ring of its own cap — that share the bore WALL
//! as their mate: the wall's seam lines run from one rim to the other,
//! so the first band splits each seam at its trimline and the second
//! band splits the surviving piece of the same seam. The rows pin what
//! that composition owes:
//!
//! - **It builds**, tier-3 valid, two bands, and removes exactly two
//!   plane–cylinder corner tori (the Pappus closed form, the rims being
//!   far enough apart that the two carves never meet) — on the extruded
//!   bore at N = 2…4 arcs per rim and on the box-minus-cylinder boolean.
//! - **The one-call result is the sequential composition**: its volume
//!   equals the two single-rim calls in sequence, in both orders.
//! - **Every birth row names a SOURCE key**: each wall seam is split
//!   by both bands and both `meridian_splits` rows name the seam the
//!   caller handed in, told apart by their band — never the fragment
//!   the first band minted (the surgery's debug postcondition panicked
//!   on exactly that) — and the naming records stay total.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use sweep::blend::build::{Filleted, fillet_edges};
use sweep::test_support::{Cap, assert_naming_totality, cube, keyed, wedge_fill};
use topo::boolean::BooleanOp;
use topo::{Body, EdgeKey, validate_geometric};

fn tol() -> Tol {
    Tol::witness()
}

const R: f64 = 0.5;
const RHO: f64 = 0.1;
const L: f64 = 2.0;

fn volume(body: &Body<f64>) -> f64 {
    let p = topo::mass_properties(
        &topo::test_support::finished("the measured body", topo::Body::clone(body), tol()),
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .expect("mass properties");
    assert_eq!(p.enclosure.volume_pad, 0.0, "closed-form faces only");
    p.enclosure.volume
}

/// The convex plane–cylinder corner torus a bore rim's band removes:
/// the meridian corner `(R, 0)`, the cap running away from the axis and
/// the wall running into the material.
fn bore_corner() -> f64 {
    wedge_fill((R, 0.0), (1.0, 0.0), (0.0, -1.0), RHO)
}

/// A bore through a block, with its two rims as the builder recorded
/// them.
struct Bore {
    what: String,
    body: Body<f64>,
    rims: [Vec<EdgeKey>; 2],
}

fn bores() -> Vec<Bore> {
    let mut v: Vec<Bore> = (2..=4)
        .map(|n| {
            let made = keyed::bored_block_of_arcs(n, L, 1.0, R, tol());
            Bore {
                what: format!("the {n}-arc extruded bore"),
                rims: [made.cap_rim(1, Cap::Bottom), made.cap_rim(1, Cap::Top)],
                body: made.into_body(),
            }
        })
        .collect();
    let drill =
        keyed::cylinder_of_arcs_at(2, R, Point2::new(L / 2.0, L / 2.0), -0.5, L + 1.0, tol());
    let made = keyed::realized(BooleanOp::Subtract, &cube(L, tol()), &drill, tol());
    // The drill leaves two seam rims, its mouth and its exit: the rim
    // through the first seam edge, and the rest.
    let seam = made.seam_edges();
    let first = topo::query::rim_of(&made, seam[0]).expect("the seam's first rim");
    let rest: Vec<EdgeKey> = seam.into_iter().filter(|e| !first.contains(e)).collect();
    let mut second = topo::query::rim_of(&made, rest[0]).expect("the seam's second rim");
    second.sort();
    let mut want = rest.clone();
    want.sort();
    assert_eq!(second, want, "the drill's seam is two rims");
    v.push(Bore {
        what: "the box minus a cylinder".to_owned(),
        rims: [first, rest],
        body: made.into_body(),
    });
    v
}

fn both_rims(b: &Bore) -> Vec<EdgeKey> {
    b.rims.concat()
}

fn one_call(b: &Bore) -> Filleted<f64> {
    fillet_edges(
        &sweep::test_support::at_rest(&b.body, tol()),
        &both_rims(b),
        RHO,
        tol(),
    )
    .unwrap_or_else(|e| panic!("{}: both rims fillet in one call, got {e:?}", b.what))
}

/// **Both rims build in one call**, valid, two bands, and the volume is
/// the source's less two corner tori.
#[test]
fn both_rims_of_a_bore_fillet_in_one_call_and_remove_two_corner_tori() {
    for b in bores() {
        let out = one_call(&b);
        assert_eq!(out.band_faces.len(), 2, "{}: two bands", b.what);
        validate_geometric(&out.body, tol())
            .unwrap_or_else(|e| panic!("{}: tier-3 valid, got {e:?}", b.what));
        let (v0, v1) = (volume(&b.body), volume(&out.body));
        let want = -2.0 * bore_corner();
        assert!(
            ((v1 - v0) - want).abs() < 1e-13,
            "{}: V₁ − V₀ = {} against two corner tori {want}",
            b.what,
            v1 - v0
        );
    }
}

/// **The one-call result is the sequential composition**, in both
/// orders.
#[test]
fn the_one_call_bore_is_the_sequential_composition_in_both_orders() {
    for b in bores() {
        let v_one = volume(&one_call(&b).body);
        let operand = sweep::test_support::at_rest(&b.body, tol());
        for (first, second) in [(0, 1), (1, 0)] {
            let mid = fillet_edges(&operand, &b.rims[first], RHO, tol())
                .unwrap_or_else(|e| panic!("{}: rim {first} alone, got {e:?}", b.what))
                .body;
            // The first band leaves the other rim's edges as they were.
            let kept = &b.rims[second];
            assert!(
                kept.iter().all(|&e| mid.get_edge(e).is_some()),
                "{}: rim {second} survives rim {first}'s band",
                b.what
            );
            let end = fillet_edges(&sweep::test_support::at_rest(&mid, tol()), kept, RHO, tol())
                .unwrap_or_else(|e| panic!("{}: then rim {second}, got {e:?}", b.what))
                .body;
            let v_seq = volume(&end);
            assert!(
                (v_one - v_seq).abs() < 1e-13,
                "{}: one call {v_one} against rim {first} then rim {second} {v_seq}",
                b.what
            );
        }
    }
}

/// **Each wall seam's two splits name the source seam**, once per band,
/// and the records stay total.
#[test]
fn each_wall_seam_is_split_once_per_band_and_named_after_its_source() {
    for b in bores() {
        let requested = both_rims(&b);
        let out = one_call(&b);
        let rec = out.naming.as_ref().expect("the surgery keeps its records");
        assert_eq!(rec.bands.len(), 2, "{}: two band rows", b.what);
        let seams: Vec<EdgeKey> = {
            let mut s: Vec<EdgeKey> = rec.meridian_splits.iter().map(|(_, m, _)| *m).collect();
            s.sort_unstable();
            s.dedup();
            s
        };
        assert_eq!(
            rec.meridian_splits.len(),
            2 * seams.len(),
            "{}: every wall seam split by both bands",
            b.what
        );
        for m in &seams {
            assert!(
                b.body.get_edge(*m).is_some(),
                "{}: a split row names {m:?}, which the source does not carry",
                b.what
            );
            let mut bands: Vec<&Vec<EdgeKey>> = rec
                .meridian_splits
                .iter()
                .filter(|(_, s, _)| s == m)
                .map(|(_, _, band)| band)
                .collect();
            bands.sort();
            bands.dedup();
            assert_eq!(
                bands.len(),
                2,
                "{}: {m:?}'s two splits, one per band",
                b.what
            );
        }
        assert_naming_totality(&b.body, &out, &requested, &b.what);
    }
}
