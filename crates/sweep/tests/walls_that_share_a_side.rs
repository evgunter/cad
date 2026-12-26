//! **Two lofts that share a side or a corner of their walls and nothing
//! else.** The interior-loop guard reads a wall of one against a wall of the
//! other with what they share handed in from the topology
//! (`boolean::spline_known`), whatever angle the walls meet at: a crease, a
//! smooth seam, or one smooth at an end.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{NurbsSurface, Surface};
use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use sweep::test_support::{brick, finished, stacked_at};
use topo::test_support::{no_event_section_report, pinned_volume};
use topo::{AtRestBody, BooleanError, BooleanResult, FaceKey};

fn tol() -> Tol {
    Tol::witness()
}

/// A quarter turn's bulge: a square section with it is a circle.
const QUARTER: f64 = 0.414_213_562_373_095_1;

/// A square section of half-width `half` turned by `turn`, its sides of
/// this bulge.
#[derive(Clone, Copy)]
struct Square {
    half: f64,
    turn: f64,
    bulge: f64,
}

const fn square(half: f64, turn: f64, bulge: f64) -> Square {
    Square { half, turn, bulge }
}

/// The loft through three square sections at `zs`, quadratic along `z`.
fn loft(sections: [Square; 3], zs: [f64; 3]) -> AtRestBody<f64> {
    let sections = sections.map(|s| {
        let (sin, cos) = s.turn.sin_cos();
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let at = |(x, y): (f64, f64)| {
            let p = Point2::new(s.half * (x * cos - y * sin), s.half * (x * sin + y * cos));
            (p, s.bulge)
        };
        vec![bulge_loop(corners.map(at).to_vec())]
    });
    let lofted = sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&zs),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    )
    .expect("it lofts");
    finished("the loft", lofted.body.into_body(), tol())
}

fn body(what: &str, r: Result<BooleanResult<f64>, BooleanError>) -> AtRestBody<f64> {
    match r {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("{what}: {other:?}"),
    }
}

/// The two parts `of` is cut into by the plane `y = 0.13` (`across`) or
/// `z = 0.6`.
fn halves(of: &AtRestBody<f64>, across: bool) -> [AtRestBody<f64>; 2] {
    const FAR: (f64, f64) = (-5.0, 5.0);
    let half = if across {
        brick::<f64>(FAR, (0.13, 5.0), FAR, tol())
    } else {
        brick::<f64>(FAR, FAR, (0.6, 5.0), tol())
    };
    let half = finished("the half space", half, tol());
    [
        body("below", topo::subtract(of, &half, tol())),
        body("above", topo::intersect(of, &half, tol())),
    ]
}

/// The parts `of`, which stands over `z` from 0 to 1, is cut into by the
/// planes at these heights.
fn slabs(of: &AtRestBody<f64>, cuts: &[f64]) -> Vec<AtRestBody<f64>> {
    const FAR: (f64, f64) = (-5.0, 5.0);
    let ends = [&[-5.0], cuts, &[5.0]].concat();
    ends.windows(2)
        .map(|z| {
            let slab = brick::<f64>(FAR, FAR, (z[0], z[1]), tol());
            let slab = finished("the slab", slab, tol());
            body("a slab of the loft", topo::intersect(of, &slab, tol()))
        })
        .collect()
}

/// `b`'s spline walls.
fn walls(b: &AtRestBody<f64>) -> Vec<(FaceKey, Arc<NurbsSurface<f64>>)> {
    b.faces()
        .filter_map(|(f, _)| match b.face_surface(f) {
            Ok(Surface::Nurbs(net)) => Some((f, Arc::clone(net))),
            _ => None,
        })
        .collect()
}

/// **The loft's two parts meet along each corner seam they share, and
/// nowhere else.** Cut across the seams (`z = 0.6`), each seam is part one
/// half's edge and part the other's; cut along the loft (`y = 0.13`), two
/// of its seams are an edge of one half and lie on the rim of a wall the
/// cut leaves the other. Every wall of one half against the other half's
/// walls beside it reads clear, with the two parts of each cut wall taken
/// as one carrier and glued, whichever half is asked first.
fn parts_share_their_seams_alone(sections: [Square; 3], across: bool) {
    let [x, y] = halves(&loft(sections, [0.0, 0.5, 1.0]), across);
    neighbours_read_clear(&x, &y);
}

/// The wall against wall of [`parts_share_their_seams_alone`], for two
/// parts of one loft.
fn neighbours_read_clear(x: &AtRestBody<f64>, y: &AtRestBody<f64>) {
    for (order, a, b) in [("ab", x, y), ("ba", y, x)] {
        let (wa, wb) = (walls(a), walls(b));
        let mut one = Vec::new();
        for (f, net) in &wa {
            one.extend(
                wb.iter()
                    .filter(|w| w.1.same_values(net, |x, y| x == y))
                    .map(|w| (*f, w.0)),
            );
        }
        assert!(!one.is_empty(), "no wall is cut");
        let report = no_event_section_report(a, b, &one, tol()).expect("it reads");
        let beside: Vec<_> = report
            .iter()
            .filter(|(f, g, _)| wa.iter().any(|w| w.0 == *f) && wb.iter().any(|w| w.0 == *g))
            .collect();
        assert!(!beside.is_empty(), "{order}: no neighbours are read");
        let refused: Vec<_> = beside.iter().filter(|p| !p.2.starts_with("Ok(")).collect();
        assert!(
            refused.is_empty(),
            "{order}: {} read, {refused:?}",
            beside.len()
        );
    }
}

/// The barrel's sections, their sides of this bulge.
fn barrel(bulge: f64) -> [Square; 3] {
    [1.0, 1.3, 1.0].map(|h| square(h, 0.0, bulge))
}

/// The four walls meet at creases.
#[test]
fn a_barrel_cut_across_shares_its_seams_alone() {
    parts_share_their_seams_alone(barrel(0.0), false);
}

/// As the barrel cut across, cut along the loft.
#[test]
fn a_barrel_cut_along_shares_its_seams_alone() {
    parts_share_their_seams_alone(barrel(0.0), true);
}

/// The four walls run on smoothly into one another.
#[test]
fn a_round_barrel_cut_across_shares_its_seams_alone() {
    parts_share_their_seams_alone(barrel(QUARTER), false);
}

/// As the round barrel cut across, cut along the loft.
#[test]
fn a_round_barrel_cut_along_shares_its_seams_alone() {
    parts_share_their_seams_alone(barrel(QUARTER), true);
}

/// The seams turn as they rise.
#[test]
fn a_twist_cut_across_shares_its_seams_alone() {
    let turned = [0.0, 0.2, 0.4].map(|t| square(1.0, t, 0.0));
    parts_share_their_seams_alone(turned, false);
}

/// Each seam runs from smooth, at the round section, to a crease.
#[test]
fn a_round_loft_turning_square_shares_its_seams_alone() {
    let sections = [(1.0, QUARTER), (1.2, 0.2), (1.0, 0.01)].map(|(h, b)| square(h, 0.0, b));
    parts_share_their_seams_alone(sections, false);
}

/// **So do the parts of a loft cut more than once**: past the second cut a
/// seam is an edge of neither of two parts, and what their walls share is
/// the whole of it. Every part against every other, those that do not
/// touch included.
fn slabs_share_their_seams_alone(sections: [Square; 3], cuts: &[f64]) {
    let parts = slabs(&loft(sections, [0.0, 0.5, 1.0]), cuts);
    assert_eq!(parts.len(), cuts.len() + 1);
    for (i, x) in parts.iter().enumerate() {
        for y in &parts[i + 1..] {
            neighbours_read_clear(x, y);
        }
    }
}

/// Three parts of the barrel.
#[test]
fn a_barrel_cut_twice_shares_its_seams_alone() {
    slabs_share_their_seams_alone(barrel(0.0), &[0.3, 0.6]);
}

/// Four parts of the barrel.
#[test]
fn a_barrel_cut_three_times_shares_its_seams_alone() {
    slabs_share_their_seams_alone(barrel(0.0), &[0.2, 0.45, 0.8]);
}

/// The lower two of three parts of a barrel whose sides bulge along the
/// rim too. One pair alone, for its cost.
#[test]
fn a_bulged_barrel_cut_twice_shares_its_seams_alone() {
    let parts = slabs(&loft(barrel(0.2), [0.0, 0.5, 1.0]), &[0.3, 0.6]);
    neighbours_read_clear(&parts[0], &parts[1]);
}

/// Three parts of the twist, whose seams turn as they rise.
#[test]
fn a_twist_cut_twice_shares_its_seams_alone() {
    let turned = [0.0, 0.2, 0.4].map(|t| square(1.0, t, 0.0));
    slabs_share_their_seams_alone(turned, &[0.3, 0.6]);
}

/// `low` and `high` stacked, united in both orders: ten faces, eight walls
/// and two caps, of the two volumes' sum.
fn stacked_unite(what: &str, low: &AtRestBody<f64>, high: &AtRestBody<f64>) {
    let read = |what, b: &AtRestBody<f64>| pinned_volume(what, b, tol());
    let (l, h) = (read("low", low), read("high", high));
    for (order, a, b) in [("low ∪ high", low, high), ("high ∪ low", high, low)] {
        let whole = body(what, topo::union(a, b, tol()));
        assert_eq!(whole.faces().count(), 10, "{what}, {order}");
        let v = read(what, &whole);
        let pad = v.volume_pad + l.volume_pad + h.volume_pad + 1e-12;
        assert!(
            (v.volume - l.volume - h.volume).abs() <= pad,
            "{what}, {order}: {} against {} + {} within {pad:e}",
            v.volume,
            l.volume,
            h.volume
        );
    }
}

/// A round loft of these half-widths, turned by `turn` as a whole.
fn round(halves: [f64; 3], turn: f64, zs: [f64; 3]) -> AtRestBody<f64> {
    loft(halves.map(|h| square(h, turn, QUARTER)), zs)
}

/// **A round loft stacked on another unites with it**: walls that are no
/// neighbours along the shared rim share a corner of their charts alone,
/// and run on smoothly round the rim there.
#[test]
fn a_round_loft_stacked_on_another_unites() {
    let low = round([1.0, 1.3, 1.0], 0.0, [0.0, 0.5, 1.0]);
    let high = round([1.0, 1.2, 1.0], 0.0, [1.0, 1.5, 2.0]);
    stacked_unite("stacked", &low, &high);
}

/// **One turned on the other unites too**: each rim arc of one runs past a
/// vertex of the other, so what two walls share is a stretch of an edge of
/// each, and neither's edge. Turned by half an arc, and by a part
/// of one either way.
#[test]
fn a_round_loft_stacked_turned_on_another_unites() {
    let low = round([1.0, 1.3, 1.0], 0.0, [0.0, 0.5, 1.0]);
    for turn in [std::f64::consts::FRAC_PI_4, 0.3, -0.3] {
        let high = round([1.0, 1.2, 1.0], turn, [1.0, 1.5, 2.0]);
        stacked_unite(&format!("turned {turn}"), &low, &high);
    }
}

/// **A loft whose wall stands off its own rim is refused at rest**, so no
/// boolean is handed one: along a side that two walls share the guard reads
/// the walls alone, and that the edges there lie on them is this check's.
/// The wall's arc at the foot is bent off the rim at its middle, by a thousandth of the loft and by a few ε past what the check passes.
#[test]
fn a_wall_off_its_own_rim_is_refused_at_rest() {
    let loft = round([1.0, 1.3, 1.0], 0.0, [0.0, 0.5, 1.0]);
    let (face, net) = walls(&loft).swap_remove(0);
    let key = loft.get_face(face).expect("the wall").surface;
    let foot: Vec<usize> = (0..net.control().len())
        .filter(|&i| net.control()[i].z.abs() < 1e-12)
        .collect();
    let [_, mid, _] = foot[..] else {
        panic!("one arc along the foot: {foot:?}")
    };
    let at_rest = |off: f64| {
        let (mut control, w) = (net.control().to_vec(), net.weights()[mid]);
        let p = control[mid];
        // The middle control point's share of the arc's middle.
        let push = off * (1.0 + w) / w / p.x.hypot(p.y);
        control[mid] = geom_core::Point3::new(p.x * (1.0 + push), p.y * (1.0 + push), p.z);
        let bent = NurbsSurface::new(
            net.knot_values_u().clone(),
            net.knot_values_v().clone(),
            control,
            net.weights().to_vec(),
        )
        .expect("the net builds");
        let body = loft
            .with_surface_moved_for_tests(key, Surface::Nurbs(Arc::new(bent)))
            .expect("the wall's surface");
        topo::validate_geometric(&body, tol())
    };
    assert_eq!(at_rest(0.0), Ok(()), "the loft itself");
    let eps = tol().eps();
    for off in [3.0 * eps, 30.0 * eps, 1e-3] {
        let found = at_rest(off).expect_err("a wall off its rim");
        assert!(
            found
                .iter()
                .any(|e| matches!(e, topo::ValidationError::Pcurve { .. })),
            "off by {off:e}: {found:?}"
        );
    }
}
