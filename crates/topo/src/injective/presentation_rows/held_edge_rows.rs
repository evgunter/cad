//! Rows of [`Rests`]: a face's side on edges that tier 3 holds to the
//! separator's plane, read where the side's own value decides neither way.
//!
//! The family is a cylinder's cap whose height runs over `±` [`motion`]: the wall in a
//! cell above the plane `z = h`, its low side on edge 1. The wall's value
//! there is as wide as the family, at every size of the cell. The two numbers
//! tier 3 holds are stated: how far edge 1 is from the plane (check 5), and
//! the wall's image of it from the edge (check 8).

use super::*;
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
        clipped: true,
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

/// The plane's facts, each edge at most `off` from it.
fn plane_facts(off: &[(u64, f64)]) -> Facts {
    Facts {
        off_plane: off.iter().map(|&(e, off)| (edge(e), off)).collect(),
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

/// **The two numbers are one sum, held within ε once.** With both zero the
/// wall is signed off the moving cap; so it is with 0.4 ε each. **Must
/// refuse**: 0.6 ε each, either alone being within the band; and 100 ε of
/// either, a sum decided and not left open. Red if either number is left out
/// of the sum, each is held to its own ε, or a decided sum is taken for zero.
#[test]
fn a_boxed_caps_edge_concedes_the_two_numbers_together() {
    let (s, psi) = (cylinder(), cap((-motion(), motion())));
    let p = wall(&s, &[1], true);
    let read = |off: f64, image: f64| {
        signed(
            &psi,
            &p,
            &plane_facts(&[(1, off)]),
            &wall_facts(&[(1, image)]),
        )
    };
    assert!(
        sign_on(&psi, None, &p, None, band()).is_none(),
        "the value alone decides nothing"
    );
    let (up, e) = (Some(Sign::Positive), eps());
    assert_eq!(read(0.0, 0.0), up, "both zero");
    assert_eq!(read(0.4 * e, 0.4 * e), up, "0.4 ε each");
    for alone in [read(0.6 * e, 0.0), read(0.0, 0.6 * e)] {
        assert_eq!(alone, up, "0.6 ε alone");
    }
    assert_eq!(read(0.6 * e, 0.6 * e), None, "0.6 ε each");
    for (off, image) in [(100.0 * e, 0.0), (0.0, 100.0 * e)] {
        assert_eq!(read(off, image), None, "a sum decided past ε");
    }
}

/// **What is not held of every edge the side lies on is not read**: a number
/// missing on either face, a side that runs past its edge, one that no clip put
/// at its line's bound, and a second edge
/// with no number, or farther off than ε. Each refuses though edge 1's two
/// numbers are zero.
#[test]
fn a_side_not_held_on_all_its_edges_is_not_read() {
    let (s, psi) = (cylinder(), cap((-motion(), motion())));
    let zero = |e: u64| (e, 0.0);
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
    let mut kept = wall(&s, &[1], true);
    if let Zero::Side(_, along) = &mut kept.zero {
        along.clipped = false;
    }
    assert!(signed(&psi, &kept, &plane, &face).is_none(), "not clipped");
    let two = wall(&s, &[1, 2], true);
    assert!(signed(&psi, &two, &plane, &face).is_none(), "edge 2 unheld");
    let far = plane_facts(&[zero(1), (2, 1.5 * eps())]);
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
/// them, is decided apart from it, and two numbers of zero turn none of it
/// round. Red if they are asked wherever the value is not zero. Decided is past
/// the band: a cap `1.5 ε` from the side, at one height, decides nothing by its
/// value, and the numbers, which say where the edge is, sign it.
#[test]
fn a_side_decided_off_the_plane_is_not_turned_round() {
    let s = cylinder();
    let p = wall(&s, &[1], true);
    let plane = plane_facts(&[(1, 0.0)]);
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
    for off in [1.5 * e, -1.5 * e] {
        let cap = cap((off, off));
        assert!(sign_on(&cap, None, &p, None, band()).is_none(), "{off:e}");
        assert!(signed(&cap, &p, &plane, &face).is_some(), "{off:e}");
    }
}

/// **A side is read by the numbers only where every value of its line is in the
/// rectangle, on the chart the row was certified on.** A wall over
/// `u ∈ [1, 3]`, `v ∈ [0, 1]` whose low rim, shared, stands at `v = 0 ± 1e-6`.
/// A cell across the rim is clipped at its line's bound. A pose's rim is the
/// pose's lift, and is not. A whole patch keeps its cell, and names a line for a
/// side only where the line is that side exactly: a rim at `v = 0` is clipped,
/// and one over `± 1e-6` is no side of it. The bound itself is read by
/// [`outward`], which a side inside its line's enclosure fails.
#[test]
fn a_side_is_clipped_at_its_lines_bound_on_the_stored_chart_alone() {
    let s = cylinder();
    let line = |n, ends: [u64; 2], held, at, a: (f64, f64), b: (f64, f64)| Rim {
        key: edge(n),
        arc: Some(RunEdge::new(
            Curve3::line(origin(), geom_core::UnitVec3::exact_x()),
            (iv0(0.0), iv0(1.0)),
        )),
        ends: ends.map(vertex),
        uses: vec![Use {
            plus: true,
            image: Some([a, b].map(|(u, v)| geom_core::Point2::new(iv0(u), iv0(v)))),
            iso: Some(Iso {
                held,
                at,
                full: false,
            }),
            curve: None,
        }],
        ..Rim::bare()
    };
    let low = Interval::from_bounds(-1e-6, 1e-6);
    let mut b = Boundary {
        closes: false,
        unmet: None,
        loops: [None; 2],
        corners: Vec::new(),
        sense: geom_brep::FaceSense::ALONG,
        edges: vec![
            line(1, [1, 2], Axis::V, low, (1.0, 0.0), (3.0, 0.0)),
            line(2, [2, 3], Axis::U, iv0(3.0), (3.0, 0.0), (3.0, 1.0)),
            line(3, [3, 4], Axis::V, iv0(1.0), (3.0, 1.0), (1.0, 1.0)),
            line(4, [4, 1], Axis::U, iv0(1.0), (1.0, 1.0), (1.0, 0.0)),
        ],
        vertices: BTreeMap::new(),
        extent: None,
        walk: None,
        facts: None,
        posed: false,
    }
    .with_tier_3_read();
    let local = Local {
        edges: vec![0],
        vertices: Vec::new(),
    };
    // Whether the rim's side is clipped, `None` where no side is the rim's.
    let clipped = |b: &Boundary, whole: bool, v: (f64, f64)| {
        let piece = Piece {
            toward: None,
            face: FaceKey::default(),
            surface: &s,
            whole,
            boundary: b,
            u: (1.5, 2.0),
            v,
            local: &local,
            ball: Ball::holding(origin(), origin()),
        };
        match present_chart(&piece, &[0], &[], band()) {
            Ok(Presentation::Of(q)) => match &q.zero {
                Zero::Side(Side::YLo, a) => Some(a.clipped),
                _ => None,
            },
            other => panic!("not presented: {:?}", other.err()),
        }
    };
    assert_eq!(clipped(&b, false, (-0.1, 0.1)), Some(true), "a cell");
    assert_eq!(clipped(&b, true, (0.0, 1.0)), None, "a whole patch");
    b.posed = true;
    assert_eq!(clipped(&b, false, (-0.1, 0.1)), Some(false), "a pose");
    b.posed = false;
    if let Some(iso) = &mut b.edges[0].uses[0].iso {
        iso.at = iv0(0.0);
    }
    assert_eq!(
        clipped(&b, true, (0.0, 1.0)),
        Some(true),
        "a whole patch, its rim its own bound"
    );
    let line = Interval::from_bounds(-1e-6, 1e-6);
    let rect = |a: f64, b: f64| ((a, b), (a, b));
    for side in [Side::XLo, Side::XHi, Side::YLo, Side::YHi] {
        let (at, short) = if side.low() {
            (rect(-1e-6, 1.0), rect(0.0, 1.0))
        } else {
            (rect(-1.0, 1e-6), rect(-1.0, 0.0))
        };
        assert!(outward(at, side, line) && !outward(short, side, line));
    }
}

/// **Of a slit's two rows the greater envelope is the edge's**, whichever is
/// certified first, and one row's is its own.
#[test]
fn a_slits_image_is_as_far_off_as_the_farther_of_its_rows() {
    let held = |rows: &[f64]| {
        let mut kept = crate::Tier3Facts::<Interval>::default();
        for &row in rows {
            kept.keep_image(face(1), edge(1), row);
        }
        Facts::of(&kept, face(1), &[], &BTreeMap::new())
            .images
            .get(&edge(1))
            .copied()
    };
    assert_eq!(held(&[0.1, 0.4]), Some(0.4));
    assert_eq!(held(&[0.4, 0.1]), Some(0.4));
    assert_eq!(held(&[0.1]), Some(0.1));
    assert_eq!(held(&[]), None);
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
        let held = facts.off_plane.get(&edge(1)).copied();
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
