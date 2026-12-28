//! Rows of [`Rests`]: a face's side on edges that tier 3 holds to the
//! separator's plane, read where the side's own value decides neither way.
//!
//! The family is a cylinder's cap whose height runs over `±` [`motion`]: the wall in a
//! cell above the plane `z = h`, its low side on edge 1. The wall's value
//! there is as wide as the family, at every size of the cell. The two numbers
//! tier 3 holds are stated: how far edge 1 is from the plane (check 5), and
//! the wall's image of it from the edge (check 8).

use super::*;
use geom_brep::{DecidedBy, Recorded};
use geom_core::Tol;

fn eps() -> f64 {
    Tol::witness().eps()
}

/// Half the family's motion.
fn motion() -> f64 {
    1e3 * eps()
}

/// The plane `z = h` for `h` over `heights`.
fn cap(heights: (f64, f64)) -> Psi {
    Psi::Linear {
        n: Vec3::new(iv0(0.0), iv0(0.0), iv0(1.0)),
        q: Point3::new(
            iv0(0.0),
            iv0(0.0),
            Interval::from_bounds(heights.0, heights.1),
        ),
    }
}

/// The wall above `z = 0`, its low side along `edges`.
fn wall<'a>(surface: &'a Surface<Interval>, edges: &[u64], on_edges: bool) -> Presented<'a> {
    let along = Along {
        edges: edges.iter().map(|&e| edge(e)).collect(),
        on_edges,
        ..Along::default()
    };
    Presented {
        surface,
        map: Map::Chart,
        x: (0.0, 0.1),
        y: (0.0, 0.1),
        zero: Zero::Side(Side::YLo, along),
        corner: false,
        cache: Cache::default(),
        origin: None,
    }
}

/// The plane's facts, each edge `off` it as `by` decided.
fn plane_facts(off: &[(u64, f64, DecidedBy)]) -> Facts {
    Facts {
        off_plane: off
            .iter()
            .map(|&(e, off, by)| (edge(e), Recorded::stated(iv0(off), by)))
            .collect(),
        ..Facts::default()
    }
}

/// The wall's facts, its image of each edge at most `off` from it.
fn wall_facts(off: &[(u64, f64)]) -> Facts {
    Facts {
        images: off.iter().map(|&(e, off)| (edge(e), off)).collect(),
        ..Facts::default()
    }
}

/// Which side of `psi` the wall is read on, with what tier 3 holds.
fn signed(psi: &Psi, p: &Presented<'_>, plane: &Facts, face: &Facts) -> Option<Sign> {
    let rests = Some(Rests { plane, face });
    sign_on_or_held(psi, None, p, None, band(), rests).map(|d| d.side())
}

/// **The two numbers are one sum, held within ε once.** With both proved zero
/// the wall is signed off the moving cap; so it is with 0.4 ε each. **Must
/// refuse**: 0.6 ε each, either alone being within the band; and a pass at the
/// band beside 0.1 ε. Red if either number is left out of the sum, or each is
/// held to its own ε.
#[test]
fn a_boxed_caps_edge_concedes_the_two_numbers_together() {
    let (s, psi) = (cylinder(), cap((-motion(), motion())));
    let p = wall(&s, &[1], true);
    let read = |off: f64, by, image: f64| {
        signed(
            &psi,
            &p,
            &plane_facts(&[(1, off, by)]),
            &wall_facts(&[(1, image)]),
        )
    };
    assert!(
        sign_on(&psi, None, &p, None, band()).is_none(),
        "the value alone decides nothing"
    );
    let (up, e) = (Some(Sign::Positive), eps());
    assert_eq!(
        read(motion(), DecidedBy::Identity, 0.0),
        up,
        "both proved zero"
    );
    assert_eq!(read(0.4 * e, DecidedBy::Value, 0.4 * e), up, "0.4 ε each");
    for alone in [
        read(0.6 * e, DecidedBy::Value, 0.0),
        read(0.0, DecidedBy::Value, 0.6 * e),
    ] {
        assert_eq!(alone, up, "0.6 ε alone");
    }
    assert_eq!(read(0.6 * e, DecidedBy::Value, 0.6 * e), None, "0.6 ε each");
    assert_eq!(
        read(0.0, DecidedBy::Band, 0.1 * e),
        None,
        "a pass at the band beside 0.1 ε"
    );
}

/// **What is not held of every edge the side lies on is not read**: a number
/// missing on either face, a side that runs past its edge, and a second edge
/// with no number, or farther off than ε. Each refuses though edge 1's two
/// numbers are zero.
#[test]
fn a_side_not_held_on_all_its_edges_is_not_read() {
    let (s, psi) = (cylinder(), cap((-motion(), motion())));
    let zero = |e: u64| (e, 0.0, DecidedBy::Identity);
    let one = wall(&s, &[1], true);
    let (plane, face) = (plane_facts(&[zero(1)]), wall_facts(&[(1, 0.0)]));
    assert!(signed(&psi, &one, &plane, &face).is_some(), "both held");
    let none = Facts::default();
    assert!(signed(&psi, &one, &none, &face).is_none(), "no plane's");
    assert!(signed(&psi, &one, &plane, &none).is_none(), "no image's");
    let past = wall(&s, &[1], false);
    assert!(
        signed(&psi, &past, &plane, &face).is_none(),
        "past its edge"
    );
    let two = wall(&s, &[1, 2], true);
    assert!(signed(&psi, &two, &plane, &face).is_none(), "edge 2 unheld");
    let far = plane_facts(&[zero(1), (2, 1.5 * eps(), DecidedBy::Value)]);
    let both = wall_facts(&[(1, 0.0), (2, 0.0)]);
    assert!(
        signed(&psi, &two, &far, &both).is_none(),
        "edge 2 1.5 ε off"
    );
    let near = plane_facts(&[zero(1), zero(2)]);
    assert!(
        signed(&psi, &two, &near, &both).is_some(),
        "both edges held"
    );
}

/// **A side decided off the plane stays refused, whatever is held.** The cap
/// `100 ε` above the side or below it, at one height and over a family of
/// them, is decided apart from it, and two numbers proved zero turn none of it
/// round. Red if they are asked wherever the value is not zero.
#[test]
fn a_side_decided_off_the_plane_is_not_turned_round() {
    let s = cylinder();
    let p = wall(&s, &[1], true);
    let plane = plane_facts(&[(1, 0.0, DecidedBy::Identity)]);
    let face = wall_facts(&[(1, 0.0)]);
    let e = eps();
    for heights in [
        (100.0 * e, 100.0 * e),
        (-100.0 * e, -100.0 * e),
        (100.0 * e, 100.0 * e + motion()),
        (-100.0 * e - motion(), -100.0 * e),
    ] {
        assert!(
            signed(&cap(heights), &p, &plane, &face).is_none(),
            "the cap at {heights:?}"
        );
    }
}

/// **A family with one member's edge off the plane holds nothing.** The unit
/// circle on `z = 0`, read by check 5 as tier 3 reads it, is held with its
/// distance, and the wall signed. Lifted over `[0, 3ε]`, so that some members
/// lie on the plane and some do not, check 5 finds it and holds no number:
/// the wall is not signed for the box. Lifted by `0.5 ε` at every member the
/// number held is no less than that.
#[test]
fn a_family_with_one_edge_off_the_plane_is_refused_for_the_box() {
    let s = cylinder();
    let p = wall(&s, &[1], true);
    let floor = Surface::Plane {
        frame: geom::Frame::new(origin(), ez(), ex()),
    };
    let read = |lift: Interval| {
        let circle = Curve3::circle(
            Point3::new(iv0(0.0), iv0(0.0), lift),
            ez(),
            geom_core::Size::fixture(iv0(1.0)),
            ex(),
        );
        let mut kept = crate::Tier3Facts::<Interval>::default();
        let finding = crate::validate::edge_on_plane(
            &mut kept,
            (face(1), edge(1)),
            &circle,
            (iv0(0.0), iv0(1.0)),
            &floor,
            band(),
        );
        let facts = Facts::of(&kept, face(1), &[], &BTreeMap::new());
        let signed = signed(
            &cap((-motion(), motion())),
            &p,
            &facts,
            &wall_facts(&[(1, 0.0)]),
        );
        let held = facts.off_plane.get(&edge(1)).map(|r| r.count(band()).hi());
        (finding.is_none(), held, signed.is_some())
    };
    let e = eps();
    let (passed, held, signed) = read(iv0(0.0));
    assert!(
        passed && held.is_some_and(|h| h < 1e-15) && signed,
        "on it: {held:?}"
    );
    let (passed, held, signed) = read(iv0(0.5 * e));
    assert!(
        passed && held.is_some_and(|h| (0.5 * e..0.51 * e).contains(&h)) && signed,
        "0.5 ε off at every member: {held:?}"
    );
    let (passed, held, signed) = read(Interval::from_bounds(0.0, 3.0 * e));
    assert!(
        !passed && held.is_none() && !signed,
        "some members 3 ε off: {held:?}"
    );
}
