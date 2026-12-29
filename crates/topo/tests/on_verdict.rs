//! **The whole-shell `On` verdict** (`boolean::shell_witness`): an
//! uncut shell every witness of which lies on the other operand's
//! boundary is kept or dropped by the settled coincidence pairs between
//! its faces and one shell of the other operand, and refuses
//! `CoincidentShell` where those pairs do not certify it.
//!
//! The settled pairs here are the margins': one body twice is one
//! carrier face for face, decided Zero. The declared rung is
//! `contained_flush_witness`'s.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use common::{brick, finished};
use geom_core::Tol;
use topo::{
    AtRestBody, Body, BooleanError, BooleanResult, BooleanResultKind, intersect, mass_properties,
    subtract, union,
};

/// `b`, finished.
fn block(b: Body<f64>) -> AtRestBody<f64> {
    finished("a block", b, Tol::witness())
}

fn unit_block() -> AtRestBody<f64> {
    let unit = (0.0, 1.0);
    block(brick(unit, unit, unit, Tol::witness()))
}

/// The body's volume, shell count and result kind, the body valid at
/// tier 3.
fn read(
    label: &str,
    result: Result<BooleanResult<f64>, BooleanError>,
) -> (f64, usize, BooleanResultKind) {
    let tol = Tol::witness();
    let BooleanResult::Body(out) = result.unwrap_or_else(|e| panic!("{label}: refused {e:?}"))
    else {
        panic!("{label}: empty, expected a body");
    };
    assert_eq!(
        topo::validate_geometric(&out.body, tol),
        Ok(()),
        "{label}: the result is tier-3 valid"
    );
    let volume = mass_properties(&out.body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap()
        .met()
        .expect("the pinned resolution is met")
        .volume;
    (volume, out.body.shells().count(), out.kind)
}

fn assert_empty(label: &str, result: Result<BooleanResult<f64>, BooleanError>) {
    match result {
        Ok(BooleanResult::Empty) => {}
        Ok(BooleanResult::Body(b)) => {
            panic!("{label}: expected the typed empty result, got {:?}", b.kind)
        }
        Err(e) => panic!("{label}: refused {e:?}"),
    }
}

/// One body at both seats: `A ∪ A = A ∩ A = A` (A's copy, one
/// shell), `A − A` the typed empty result.
#[test]
fn one_body_twice_is_answered_under_every_op() {
    let tol = Tol::witness();
    let a = unit_block();
    for (label, result) in [
        ("A ∪ A", union(&a, &a, tol)),
        ("A ∩ A", intersect(&a, &a, tol)),
    ] {
        let (volume, shells, kind) = read(label, result);
        assert!((volume - 1.0).abs() < 1e-12, "{label}: volume {volume}");
        assert_eq!(shells, 1, "{label}: one copy of the shell is kept");
        assert_eq!(
            kind,
            BooleanResultKind::OperandA,
            "{label}: the copy kept is A's"
        );
    }
    assert_empty("A − A", subtract(&a, &a, tol));
}

/// `(X ∪ Z) op X` and `X op (X ∪ Z)`, Z disjoint from X: X's shell in
/// the union is X's own, so it is `On` X, while Z's shell reads Out by
/// its witnesses.
#[test]
fn a_union_member_carried_unchanged_lies_on_itself() {
    let tol = Tol::witness();
    let x = unit_block();
    let z = block(brick((3.0, 4.0), (0.0, 1.0), (0.0, 2.0), tol));
    let BooleanResult::Body(xz) = union(&x, &z, tol).unwrap() else {
        panic!("X ∪ Z is not empty");
    };
    let xz = xz.body;
    // The volume and shell count each answer has; `None` is empty.
    let cases = [
        ("(X ∪ Z) ∪ X", union(&xz, &x, tol), Some((3.0, 2))),
        ("(X ∪ Z) ∩ X", intersect(&xz, &x, tol), Some((1.0, 1))),
        ("(X ∪ Z) − X", subtract(&xz, &x, tol), Some((2.0, 1))),
        ("X ∪ (X ∪ Z)", union(&x, &xz, tol), Some((3.0, 2))),
        ("X ∩ (X ∪ Z)", intersect(&x, &xz, tol), Some((1.0, 1))),
        ("X − (X ∪ Z)", subtract(&x, &xz, tol), None),
    ];
    for (label, result, want) in cases {
        match want {
            Some((v, n)) => {
                let (volume, shells, _) = read(label, result);
                assert!(
                    (volume - v).abs() < 1e-12,
                    "{label}: volume {volume}, want {v}"
                );
                assert_eq!(shells, n, "{label}: shell count");
            }
            None => assert_empty(label, result),
        }
    }
}

/// A lump filling a void: Y, and X with Y's void. Y's shell and the
/// void's are one surface with opposite orientations, so ∪ and ∩ drop
/// both and A − B keeps A's.
#[test]
fn a_lump_filling_a_void_lies_on_it_opposed() {
    let tol = Tol::witness();
    let x = block(brick((0.0, 3.0), (0.0, 3.0), (0.0, 3.0), tol));
    let y = block(brick((1.0, 2.0), (1.0, 2.0), (1.0, 2.0), tol));
    let BooleanResult::Body(hollow) = subtract(&x, &y, tol).unwrap() else {
        panic!("X − Y is not empty");
    };
    assert_eq!(
        hollow.kind,
        BooleanResultKind::Voided,
        "the fixture is X with Y's void"
    );
    let hollow = hollow.body;
    let (volume, shells, _) = read("Y ∪ (X − Y)", union(&y, &hollow, tol));
    assert!(
        (volume - 27.0).abs() < 1e-12,
        "Y ∪ (X − Y): volume {volume}"
    );
    assert_eq!(
        shells, 1,
        "Y ∪ (X − Y): the void is filled, so its shell and Y's are gone"
    );
    assert_empty("Y ∩ (X − Y)", intersect(&y, &hollow, tol));
    let (volume, shells, kind) = read("Y − (X − Y)", subtract(&y, &hollow, tol));
    assert!((volume - 1.0).abs() < 1e-12, "Y − (X − Y): volume {volume}");
    assert_eq!(
        (shells, kind),
        (1, BooleanResultKind::OperandA),
        "Y − (X − Y) keeps Y's shell"
    );
    let (volume, shells, _) = read("(X − Y) − Y", subtract(&hollow, &y, tol));
    assert!(
        (volume - 26.0).abs() < 1e-12,
        "(X − Y) − Y: volume {volume}"
    );
    assert_eq!(shells, 2, "(X − Y) − Y keeps the void's shell");
}

/// X, against X with a pocket sunk from its top face away from the
/// top face's witness points. Under ∪ no crossing is found, every
/// witness of X's shell lies on the pocketed body's boundary, and each
/// of X's faces is settled with that body's matching face, but the
/// pocket's faces pair with none of X's, so X's shell is not `On` that
/// body's. The pocket's rim says where it is: from the rim X's top runs
/// out of the pocketed body, and the union is X. With the pocketed body
/// written first, and under ∩ and −, the rim is a seam, and the answers are
/// X, the pocketed body and the pocket.
#[test]
fn a_shell_its_partner_does_not_cover_back_is_not_on_it() {
    let tol = Tol::witness();
    let x = unit_block();
    let pocket = finished(
        "pocket",
        brick::<f64>((0.05, 0.25), (0.75, 0.95), (0.5, 2.0), tol),
        tol,
    );
    let BooleanResult::Body(pocketed) = subtract(&x, &pocket, tol).unwrap() else {
        panic!("X − pocket is not empty");
    };
    let pocketed = pocketed.body;
    let rim = 0.2 * 0.2 * 0.5;
    let seamed = BooleanResultKind::Seamed;
    for (label, result, want) in [
        (
            "X ∪ pocketed",
            union(&x, &pocketed, tol),
            (1.0, BooleanResultKind::OperandA),
        ),
        ("pocketed ∪ X", union(&pocketed, &x, tol), (1.0, seamed)),
        (
            "X ∩ pocketed",
            intersect(&x, &pocketed, tol),
            (1.0 - rim, seamed),
        ),
        ("X − pocketed", subtract(&x, &pocketed, tol), (rim, seamed)),
    ] {
        let (volume, shells, kind) = read(label, result);
        assert!(
            (volume - want.0).abs() < 1e-12,
            "{label}: volume {volume}, want {}",
            want.0
        );
        assert_eq!((shells, kind), (1, want.1), "{label}");
    }
}

/// **The uncut component of a seamed boolean**: `X ∪ Z` against
/// `X ∪ W`, W crossing Z and clear of X. The join cuts Z and W, and
/// X's shell in each operand is an uncut component the finish reads
/// `On` the other's.
#[test]
fn an_uncut_component_of_a_seamed_boolean_lies_on_its_twin() {
    let tol = Tol::witness();
    let x = unit_block();
    let z = block(brick((3.0, 4.0), (0.0, 1.0), (0.0, 1.0), tol));
    let w = block(brick((3.5, 5.0), (0.25, 0.75), (0.25, 0.75), tol));
    let fused = |p: &AtRestBody<f64>, q: &AtRestBody<f64>| match union(p, q, tol).unwrap() {
        BooleanResult::Body(b) => b.body,
        BooleanResult::Empty => panic!("a union of blocks is not empty"),
    };
    let (xz, xw) = (fused(&x, &z), fused(&x, &w));
    let overlap = 0.5 * 0.5 * 0.5;
    let wv = 1.5 * 0.25;
    for (label, result, want) in [
        (
            "(X ∪ Z) ∪ (X ∪ W)",
            union(&xz, &xw, tol),
            (1.0 + 1.0 + wv - overlap, 2),
        ),
        (
            "(X ∪ Z) ∩ (X ∪ W)",
            intersect(&xz, &xw, tol),
            (1.0 + overlap, 2),
        ),
        (
            "(X ∪ Z) − (X ∪ W)",
            subtract(&xz, &xw, tol),
            (1.0 - overlap, 1),
        ),
    ] {
        let (volume, shells, kind) = read(label, result);
        assert!(
            (volume - want.0).abs() < 1e-12,
            "{label}: volume {volume}, want {}",
            want.0
        );
        assert_eq!(
            (shells, kind),
            (want.1, BooleanResultKind::Seamed),
            "{label}"
        );
    }
}

/// **A shell on one of the other's, with faces beside it on the same planes
/// that only touch it**, lies on that one: a frame that touches itself along a
/// line, met with itself, and a block met with its union with a clasp that
/// touches it along two of its edges. Red where a pair of faces that only
/// touch covers: the frame then reads two orientations, and the block two
/// partners.
#[test]
fn a_shell_beside_faces_that_only_touch_it_lies_on_its_twin() {
    let tol = Tol::witness();
    let prism = |corners: &[(f64, f64)]| {
        let made = topo::test_support::prism_z::<f64>(corners, 0.0, 1.0, tol);
        finished("a prism", made.body, tol)
    };
    let body = |label, out: Result<BooleanResult<f64>, BooleanError>| match out {
        Ok(BooleanResult::Body(out)) => out.body,
        other => panic!("{label}: {other:?}"),
    };
    let one = [(-1., 0.), (1., 0.), (1., 1.), (0., 1.), (0., 3.), (-1., 3.)];
    let other = [(0., 2.), (1., 2.), (1., 1.), (2., 1.), (2., 3.), (0., 3.)];
    let frame = body("the frame", union(&prism(&one), &prism(&other), tol));
    assert_eq!(frame.shells().count(), 1, "the frame is one shell");
    let (lower, upper) = (
        [(-1., 0.), (-1., -2.), (3., -2.), (3., 2.), (1., 2.)],
        [(1., 1.), (2., 1.), (2., -1.), (0., -1.), (0., 0.)],
    );
    let clasp = prism(&[lower, upper].concat());
    let x = unit_block();
    let held = body("the block in its clasp", union(&x, &clasp, tol));
    for (label, a, b, [either, both, first]) in [
        ("the frame, twice", &frame, &frame, [7.0, 7.0, 0.0]),
        ("the block, then in its clasp", &x, &held, [10.0, 1.0, 0.0]),
        (
            "the block in its clasp, then alone",
            &held,
            &x,
            [10.0, 1.0, 9.0],
        ),
    ] {
        for (out, want) in [
            (union(a, b, tol), either),
            (intersect(a, b, tol), both),
            (subtract(a, b, tol), first),
        ] {
            let got = match out.unwrap_or_else(|e| panic!("{label}: {e:?}")) {
                BooleanResult::Empty => 0.0,
                BooleanResult::Body(out) => {
                    topo::mass_properties_structural(&out.body, tol)
                        .unwrap()
                        .volume
                }
            };
            assert!((got - want).abs() < 1e-9, "{label}: {got} for {want}");
        }
    }
}
