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
use topo::{AtRestBody, BooleanDecision, BooleanError, BooleanResult, FaceKey, PairRefusalSite};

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
    outlines(
        sections.map(|s| {
            let (sin, cos) = s.turn.sin_cos();
            let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
            let at = |(x, y): (f64, f64)| {
                let p = Point2::new(s.half * (x * cos - y * sin), s.half * (x * sin + y * cos));
                (p, s.bulge)
            };
            corners.map(at)
        }),
        zs,
    )
}

/// The loft through three sections of four vertices at `zs`, quadratic
/// along `z`, each vertex with the bulge of the side it starts.
fn outlines(sections: [[(Point2<f64>, f64); 4]; 3], zs: [f64; 3]) -> AtRestBody<f64> {
    let sections = sections.map(|s| vec![bulge_loop(s.to_vec())]);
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
/// half's edge and part the other's, and every wall of one half against the
/// other half's walls beside it reads clear, with the two parts of each cut
/// wall taken as one carrier and glued, whichever half is asked first. Cut
/// along the loft (`y = 0.13`), no seam reaches the cut: each half's walls
/// stand apart from every wall of the other but the one they are cut from.
fn parts_share_their_seams_alone(sections: [Square; 3], across: bool) {
    let [x, y] = halves(&loft(sections, [0.0, 0.5, 1.0]), across);
    neighbours_read_clear(&x, &y, if across { 0 } else { TOUCHING });
}

/// How many walls of one part of a loft touch a wall beside them of the part
/// that the next cut parts it from: each of the four seams is cut at a point,
/// where either of the two walls it joins touches the other's upper part.
const TOUCHING: usize = 8;

/// The wall against wall of [`parts_share_their_seams_alone`], for two
/// parts of one loft of which this many pairs of walls beside each other
/// touch. The walls that stand apart hold no point of a section, whatever
/// their surfaces share past the cuts, so none of them is read.
fn neighbours_read_clear(x: &AtRestBody<f64>, y: &AtRestBody<f64>, touching: usize) {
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
        assert_eq!(beside.len(), touching, "{order}: {beside:?}");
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
/// seam is an edge of neither of two parts. Every part against every other: a
/// part touches the next one up, and stands apart from those past it.
fn slabs_share_their_seams_alone(sections: [Square; 3], cuts: &[f64]) {
    let parts = slabs(&loft(sections, [0.0, 0.5, 1.0]), cuts);
    assert_eq!(parts.len(), cuts.len() + 1);
    for (i, x) in parts.iter().enumerate() {
        for (past, y) in parts[i + 1..].iter().enumerate() {
            neighbours_read_clear(x, y, if past == 0 { TOUCHING } else { 0 });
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
    neighbours_read_clear(&parts[0], &parts[1], TOUCHING);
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
    unite_as(what, low, high, 10);
}

/// `low` and `high` stacked, united in both orders: this many faces, of the
/// two volumes' sum.
fn unite_as(what: &str, low: &AtRestBody<f64>, high: &AtRestBody<f64>, faces: usize) {
    let read = |what, b: &AtRestBody<f64>| pinned_volume(what, b, tol());
    let (l, h) = (read("low", low), read("high", high));
    for (order, a, b) in [("low ∪ high", low, high), ("high ∪ low", high, low)] {
        let whole = body(what, topo::union(a, b, tol()));
        assert_eq!(whole.faces().count(), faces, "{what}, {order}");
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

/// The square loft the bosses stand on.
fn plinth() -> AtRestBody<f64> {
    loft(
        [1.0, 1.3, 1.0].map(|h| square(h, 0.0, 0.0)),
        [0.0, 0.5, 1.0],
    )
}

/// A loft on `z = 1` over `[0, 1] × [y0, y1]`: its wall at `x = 1` stands on
/// part of the [`plinth`]'s.
fn boss(y0: f64, y1: f64) -> AtRestBody<f64> {
    let m = 0.1 * (y1 - y0);
    let rect = |x: f64, y0: f64, y1: f64| {
        [(0.0, y0), (x, y0), (x, y1), (0.0, y1)].map(|(x, y)| (Point2::new(x, y), 0.0))
    };
    let foot = rect(1.0, y0, y1);
    outlines([foot, rect(1.2, y0 - m, y1 + m), foot], [1.0, 1.5, 2.0])
}

/// **A boss on part of a wall's straight side unites**: its corners stand
/// inside the side. In the middle, and off it, where the image of the boss's
/// edge ends a rounding short of its own side.
#[test]
fn a_boss_on_part_of_a_side_unites() {
    let low = plinth();
    for (what, y0, y1) in [("middle", -0.5, 0.5), ("off", -0.3, 0.65)] {
        unite_as(what, &low, &boss(y0, y1), 11);
    }
}

/// **A boss flush with a corner of the plinth unites**, with that corner to
/// a third of ε either way as well: one of the side's two ways from the
/// boss's corner is then shorter than the band, and the two read as a shared
/// corner.
#[test]
fn a_boss_flush_with_a_corner_unites() {
    let (low, slide) = (plinth(), 0.3 * tol().eps());
    for y1 in [1.0, 1.0 + slide, 1.0 - slide] {
        unite_as(&format!("{y1:?}"), &low, &boss(0.2, y1), 11);
    }
}

/// **A boss whose edge ends near the plinth's corner unites to the right
/// volume where the two are one point, and where it ends plainly short of
/// it**, in either order, and refuses by type else. At nine tenths of a zero
/// the corners are one point too, and the union refuses. In the band the
/// boss's corner is undecided. At 30 zeros it is plainly off the corner: short
/// of it the two unite, and past it the interior-loop guard refuses the walls
/// (`work/sectarms/a-boss-that-hangs-over-a-lofts-corner-does-not-unite-with-it.md`).
#[test]
fn a_boss_nearly_flush_with_a_corner_is_right_or_refused() {
    type Refusal = fn(&BooleanError) -> bool;
    let near: Refusal = |e| {
        matches!(
            e,
            BooleanError::CurvedPairUnsupported { .. }
                | BooleanError::EdgeUndescribed { .. }
                | BooleanError::SplineCrossingUnsettled { .. }
        )
    };
    let undecided: Refusal = |e| {
        matches!(
            e,
            BooleanError::Escalated(asked)
                if matches!(asked.decision(), BooleanDecision::Containment { .. })
        )
    };
    let guarded: Refusal = |e| {
        matches!(
            e,
            BooleanError::CurvedPairUnsupported {
                site: PairRefusalSite::InteriorLoopGuard,
                ..
            }
        )
    };
    let low = plinth();
    // How far, and what refuses the pose past the corner and the one short.
    for (k, refusals) in [
        (0.5, [None, None]),
        (0.9, [Some(near), Some(near)]),
        (3.0, [Some(undecided), Some(undecided)]),
        (30.0, [Some(guarded), None]),
    ] {
        for (k, refusal) in [k, -k].into_iter().zip(refusals) {
            let high = boss(0.2, 1.0 + k * tol().eps());
            let what = format!("{k} zeros");
            let Some(refusal) = refusal else {
                unite_as(&what, &low, &high, 11);
                continue;
            };
            for (order, a, b) in [("low ∪ high", &low, &high), ("high ∪ low", &high, &low)] {
                match topo::union(a, b, tol()) {
                    Err(e) if refusal(&e) => {}
                    other => panic!("{what}, {order}: {other:?}"),
                }
            }
        }
    }
}

/// **Two bosses on one side unite**, one after the other.
#[test]
fn two_bosses_on_one_side_unite() {
    let one = body("one", topo::union(&plinth(), &boss(-0.8, -0.2), tol()));
    unite_as("two", &one, &boss(0.1, 0.7), 16);
}

/// **Two square lofts slid along a side unite**: each has a corner on a side
/// of the other.
#[test]
fn a_loft_slid_along_a_side_unites() {
    let slid = [1.0, 1.2, 1.0]
        .map(|h| [(-h, -h), (h, -h), (h, h), (-h, h)].map(|(x, y)| (Point2::new(x, y + 0.4), 0.0)));
    unite_as("slid", &plinth(), &outlines(slid, [1.0, 1.5, 2.0]), 12);
}

/// **A boss on part of an arc side unites**: the side's chart runs unevenly
/// along the arc, so where the boss's corners stand on it is read off the
/// edge's image and not off how far along they are.
#[test]
fn a_boss_on_part_of_an_arc_side_unites() {
    let bulge = 0.3_f64;
    // The arc from (1, -1) to (1, 1).
    let r = (1.0 + bulge * bulge) / (2.0 * bulge);
    let centre = 1.0 + bulge - r;
    let bowed = |h: f64| {
        [(-h, -h, 0.0), (h, -h, bulge), (h, h, 0.0), (-h, h, 0.0)]
            .map(|(x, y, b)| (Point2::new(x, y), b))
    };
    let low = outlines([1.0, 1.2, 1.0].map(bowed), [0.0, 0.5, 1.0]);
    let (from, to) = (0.05_f64, 0.47_f64);
    let on = |t: f64, g: f64| (centre + r * g * t.cos(), r * g * t.sin());
    let high = outlines(
        [1.0, 1.1, 1.0].map(|g| {
            let ((x0, y0), (x1, y1)) = (on(from, g), on(to, g));
            [
                (Point2::new(-0.2, y0), 0.0),
                (Point2::new(x0, y0), ((to - from) / 4.0).tan()),
                (Point2::new(x1, y1), 0.0),
                (Point2::new(-0.2, y1), 0.0),
            ]
        }),
        [1.0, 1.5, 2.0],
    );
    unite_as("arc", &low, &high, 11);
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
