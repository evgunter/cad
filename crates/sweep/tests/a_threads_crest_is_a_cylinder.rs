//! **A side of a screw's section that runs along the axis draws a cylinder**
//! (`sweep::screw_sweep`): one face however many turns there are, which a
//! shank of a thread's own radius then lies on, and an edge beside it in half
//! turns.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom::Surface;
use geom::surfaces::screw::general_routes_of;
use geom_brep::FaceSense;
use geom_brep::recourse::Reading;
use geom_core::Point3;
use profile::PlanarChain;
use sweep::{ScrewExtent, ScrewSeam, ScrewSection, ScrewSweepError, ScrewSwept, screw_sweep};
use topo::{AtRestBody, BooleanBody, BooleanDecision, BooleanError, BooleanResult, Coincide};

use super::screw_walls_cut_square::{Pose, bar_volume, holds_walls, made, rounds, stands_walls};
use super::screw_walls_turned_and_bored::{M6, Size};
use super::sections_swept_along_a_screw::{
    DEPTH, P, R, axis, box_at, m6, none_but_a_ray, outline, tol,
};

/// The screw of `section` about `pose`'s axis, with no general reading.
fn wound(pose: &Pose, section: &PlanarChain<f64>, climb: f64, turns: f64) -> ScrewSwept<f64> {
    try_wound(pose, section, climb, turns).unwrap_or_else(|e| panic!("{e}"))
}

/// [`wound`], or why not.
fn try_wound(
    pose: &Pose,
    section: &PlanarChain<f64>,
    climb: f64,
    turns: f64,
) -> Result<ScrewSwept<f64>, ScrewSweepError> {
    let section = ScrewSection::Around {
        outline: section,
        plane: pose.along(0.0),
        axis: axis(0.0),
    };
    let (swept, general) =
        general_routes_of(|| screw_sweep(section, climb, ScrewExtent::Turns(turns), tol()));
    assert!(none_but_a_ray(&general), "{general:?}");
    swept
}

/// The radius of each wall that is a cylinder, and whether its material is
/// inside it, by segment; `None` for a fit.
fn cylinders(swept: &ScrewSwept<f64>) -> Vec<Option<(f64, bool)>> {
    (swept.walls.iter().flatten())
        .map(|walls| {
            let [face] = walls[..] else {
                panic!("a wall a segment")
            };
            let sense = swept.body.get_face(face).unwrap().sense;
            match swept.body.face_surface(face).unwrap() {
                Surface::Cylinder { radius, .. } => Some((radius.get(), sense == FaceSense::ALONG)),
                wall => {
                    assert!(wall.screw().is_some(), "a fit knows its screw");
                    None
                }
            }
        })
        .collect()
}

/// `thread` and a bar of its crest's or its root's own radius on its end, as
/// one body, which holds `held`, with either one first: the two answer alike.
///
/// *Red where* the one cylinder that the joined faces go on is the bar's, and
/// the edges between the crest and its flanks are described again on it.
///
/// `None` where it refuses, as it may at a tolerance of 1e-7 and looser: the
/// flanks are fits, and each is off its screw by more than such a tolerance
/// beside the crest, so whether the bar meets it is undecided, or where its edge
/// does, or by which side that edge leaves the bar
/// (`work/finethread/a-thread-is-seldom-cut-at-a-loose-tolerance.md`).
fn shanked(
    what: &str,
    thread: &AtRestBody<f64>,
    shank: &AtRestBody<f64>,
    held: f64,
) -> Option<BooleanBody<f64>> {
    joined_alike(what, thread, shank, held, 2)
}

/// [`shanked`], of a thread of so many `flanks`.
fn joined_alike(
    what: &str,
    thread: &AtRestBody<f64>,
    shank: &AtRestBody<f64>,
    held: f64,
    flanks: usize,
) -> Option<BooleanBody<f64>> {
    let joined = |[a, b]: [&AtRestBody<f64>; 2]| {
        let join = || topo::union(a, b, tol());
        if tol().eps() < 1.0e-7 {
            return Some(made(what, join));
        }
        match join() {
            Ok(BooleanResult::Body(body)) => Some(body),
            Err(
                BooleanError::Escalated(asked) | BooleanError::CurvedPierceEscalated { asked, .. },
            ) if matches!(
                asked.decision(),
                BooleanDecision::ScrewStand
                    | BooleanDecision::PierceCurvature
                    | BooleanDecision::CurveMeeting
            ) =>
            {
                None
            }
            other => panic!("{what}: {other:?}"),
        }
    };
    let [one, other] = [[thread, shank], [shank, thread]].map(joined);
    match (&one, &other) {
        (Some(a), Some(b)) => {
            let cells = |b: &BooleanBody<f64>| (b.body.faces().count(), b.body.edges().count());
            assert_eq!(cells(a), cells(b), "{what}: the bar first");
            holds_walls(&format!("{what}: the bar first"), b, held, flanks);
        }
        (None, None) => test_utils::vacuity::clause_not_asked(
            what,
            "the joined body",
            "both orders refuse at so loose a tolerance",
        ),
        _ => panic!("{what}: one order joins, and the other refuses"),
    }
    one
}

/// **A bolt**: a thread, a shank of the crest's own radius on its end, and a
/// head on that. The shank and the crest lie on one cylinder.
///
/// *Red where* the crest is a fit, which such a shank runs along.
fn bolted(what: &str, size: Size, pose: &Pose, (slide, hand): (f64, f64), turns: f64) {
    let counted = |what: &str, body: &BooleanBody<f64>| {
        let found = [size.crest, size.root()].map(|radius| rounds(body, radius));
        // The crest, the shank's two halves, and the root.
        assert_eq!(found, [3, 1], "{what}");
    };
    let thread = size.thread(pose, (slide, hand), turns);
    let (len, crest) = (turns * size.pitch, size.crest);
    let (foot, top) = (len + 0.7 * crest, len + 1.1 * crest);
    let shank = pose.bar(crest, (len, foot));
    let held = turns * size.within(crest) + bar_volume(crest, foot - len);
    let Some(shanked) = shanked(what, &thread, &shank, held) else {
        test_utils::vacuity::stood_down(what, "its shank does not join, so no head is put on it");
        return;
    };
    stands_walls(&format!("{what}: shank"), &shanked, held, 2);
    counted(what, &shanked);

    let head = pose.bar(1.6 * crest, (foot, top));
    let held = held + bar_volume(1.6 * crest, top - foot);
    for (what, [a, b]) in [
        (format!("{what}: head"), [&shanked.body, &head]),
        (format!("{what}: head first"), [&head, &shanked.body]),
    ] {
        let bolt = made(&what, || topo::union(a, b, tol()));
        stands_walls(&what, &bolt, held, 2);
        counted(&what, &bolt);
    }
    // The head and the shank first, and then the thread.
    let plain = made("plain", || topo::union(&head, &shank, tol())).body;
    for (what, [a, b]) in [
        (format!("{what}: thread last"), [&plain, &thread]),
        (format!("{what}: thread first"), [&thread, &plain]),
    ] {
        let bolt = made(&what, || topo::union(a, b, tol()));
        holds_walls(&what, &bolt, held, 2);
        counted(&what, &bolt);
    }
}

/// **A thread of several starts has a shank as well**, and a neck: each crest
/// is one face on the cylinder that the shank's two halves are on, whichever
/// comes first, and so is each root on a neck's.
///
/// *Red where* the edges of a crest that goes onto another's cylinder are
/// described again on it, beside flanks that are fits.
#[test]
fn a_shank_joins_a_thread_of_several_starts() {
    let low = R - DEPTH;
    for (starts, pose, hand) in [
        (2_u32, Pose::upright(), 1.0),
        (3, Pose::leaning(), -1.0),
        (3, Pose::upright(), 1.0),
    ] {
        let mut across = Vec::new();
        for k in 0..starts {
            let at = |r: f64, h: f64| (r, (0.1 + f64::from(k) + h) * P);
            across.extend([at(R, 0.0), at(R, 0.125), at(low, 0.4375), at(low, 0.6875)]);
        }
        let climb = f64::from(starts) * P;
        across.push((R, 0.1 * P + climb));
        let turns = 1.3;
        let thread = wound(&pose, &outline(&across), hand * climb, turns).body;
        let (len, more) = (turns * climb, 2.0e-3);
        let (flanks, count) = (2 * starts as usize, starts as usize);
        for (radius, want) in [(R, [count + 2, count]), (low, [count, count + 2])] {
            for ends in [(len, len + more), (-more, 0.0)] {
                let what = format!("{starts} starts, {hand}: {radius} at {ends:?}");
                let held = len / P * M6.within(R) + bar_volume(radius, more);
                let bar = pose.bar(radius, ends);
                let Some(joined) = joined_alike(&what, &thread, &bar, held, flanks) else {
                    continue;
                };
                holds_walls(&what, &joined, held, flanks);
                let found = [R, low].map(|radius| rounds(&joined, radius));
                assert_eq!(found, want, "{what}");
            }
        }
    }
}

#[test]
fn a_shank_as_wide_as_the_crest_and_a_head_make_a_bolt() {
    for (d, p) in [(6.0, 1.0), (3.0, 0.5), (8.0, 1.0), (12.0, 1.75)] {
        for (pose, start, turns) in [
            (Pose::upright(), (0.1, 1.0), 2.0),
            (Pose::leaning(), (0.7, -1.0), 1.6),
        ] {
            bolted(&format!("M{d} x {p}"), Size::of(d, p), &pose, start, turns);
        }
    }
}

/// **A neck as wide as the root, and a shank at the thread's other end**: each
/// lies on the one cylinder with the crest or the root that it meets.
#[test]
fn a_neck_as_wide_as_the_root_and_a_shank_below() {
    let (turns, more, low) = (1.3, 2.0e-3, R - DEPTH);
    let len = turns * P;
    for (pose, hand) in [(Pose::upright(), 1.0), (Pose::leaning(), -1.0)] {
        let thread = M6.thread(&pose, (0.1, hand), turns);
        for radius in [low, R] {
            for ends in [(len, len + more), (-more, 0.0)] {
                let what = format!("{hand}: {radius} at {ends:?}");
                let held = turns * M6.within(R) + bar_volume(radius, more);
                let Some(joined) = shanked(&what, &thread, &pose.bar(radius, ends), held) else {
                    continue;
                };
                stands_walls(&what, &joined, held, 2);
            }
        }
    }
}

/// The thread may start anywhere about the axis.
#[test]
fn a_bolts_thread_starts_at_any_angle() {
    for k in 0..8_u8 {
        let (pose, hand) = if k % 2 == 0 {
            (Pose::upright(), 1.0)
        } else {
            (Pose::leaning(), -1.0)
        };
        let slide = f64::from(k) / 8.0;
        bolted(&format!("{k} of 8"), M6, &pose, (slide, hand), 1.3);
    }
}

/// *Red where* a face that goes round its cylinder twenty times is read by
/// what goes round it once.
#[test]
fn a_bolt_of_twenty_turns() {
    let turns = if tol().eps() < 1.0e-10 { 4.0 } else { 20.0 };
    let pose = Pose::leaning();
    let thread = M6.thread(&pose, (0.3, 1.0), turns);
    let (len, more) = (turns * P, 2.0e-3);
    let shank = pose.bar(R, (len, len + more));
    let want = turns * M6.within(R) + bar_volume(R, more);
    let Some(bolt) = shanked("long", &thread, &shank, want) else {
        test_utils::vacuity::stood_down("a long bolt", "its shank does not join");
        return;
    };
    holds_walls("long", &bolt, want, 2);
}

/// **Which walls are cylinders, of which radius and which way out**: the
/// sides that run along the axis, of either stance and either hand, and the
/// side of a root that faces a void outside it.
#[test]
fn the_sides_along_the_axis_are_cylinders() {
    let low = R - DEPTH;
    for (pose, hand) in [(Pose::upright(), 1.0), (Pose::leaning(), -1.0)] {
        let thread = m6(0.1 * P);
        let swept = wound(&pose, &thread, hand * P, 1.6);
        let found = cylinders(&swept);
        assert_eq!(found.len(), 4);
        for (at, want) in [(0, R), (2, low)] {
            let (radius, out) = found[at].expect("a cylinder");
            assert_eq!(radius.to_bits(), want.to_bits());
            assert!(out, "a rod's material is inside its walls");
        }
        assert!(found[1].is_none() && found[3].is_none(), "{found:?}");

        // A square wire: its outer side holds the material inside it and its
        // inner side outside.
        let wire = box_at(4.5e-3, (P, 0.7 * P), pose.along(0.0));
        let section = ScrewSection::Beside {
            profile: &wire,
            axis: axis(0.0),
        };
        let swept = screw_sweep(section, hand * P, ScrewExtent::Turns(1.6), tol()).unwrap();
        let mut found: Vec<_> = cylinders(&swept).into_iter().flatten().collect();
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert_eq!(found.len(), 2, "{found:?}");
        for ((radius, inside), want) in found.into_iter().zip([(4.0e-3, false), (5.0e-3, true)]) {
            assert!(
                (radius - want.0).abs() < 1e-15 && inside == want.1,
                "{radius:e}"
            );
        }
    }
}

/// **A thread drawn turned in its sketch has the same cylinders**, whatever
/// the angle's sine and cosine round to.
#[test]
fn a_thread_drawn_at_any_angle_has_its_crest_and_its_root() {
    let low = R - DEPTH;
    let pose = Pose::leaning();
    let written = [(0.6, 0.8), (3.0, 4.0), (1.0, 1.0)].map(|(x, y): (f64, f64)| {
        // The axis as it is written, and the section drawn beside it.
        let long = x.hypot(y);
        ((x, y), (-x / long, y / long), 1.0)
    });
    let angles = [PI / 6.0, 0.25 * PI, 1.0, -2.2, PI];
    let turned = angles.map(|angle| {
        let (sin, cos) = f64::sin_cos(angle);
        ((-sin, cos), (sin, cos), -1.0)
    });
    for (dir, (sin, cos), hand) in written.into_iter().chain(turned) {
        let turned = |r: f64, h: f64| {
            let (x, y) = (r, (0.1 + h) * P);
            (cos * x - sin * y, sin * x + cos * y)
        };
        let across = outline(&[
            turned(R, 0.0),
            turned(R, 0.125),
            turned(low, 0.4375),
            turned(low, 0.6875),
            turned(R, 1.0),
        ]);
        let section = ScrewSection::Around {
            outline: &across,
            plane: pose.along(0.0),
            axis: sweep::RevolveAxis {
                origin: super::sections_swept_along_a_screw::p2(0.0, 0.0),
                dir: geom_core::Vec2::new(dir.0, dir.1),
            },
        };
        let swept = screw_sweep(section, hand * P, ScrewExtent::Turns(1.3), tol())
            .unwrap_or_else(|e| panic!("{dir:?}: {e}"));
        let found = cylinders(&swept);
        for (at, want) in [(0, R), (2, low)] {
            let (radius, _) = found[at].unwrap_or_else(|| panic!("{dir:?}: {at} is a fit"));
            assert!((radius - want).abs() < 1e-17, "{dir:?}: {radius:e}");
        }
        assert!(found[1].is_none() && found[3].is_none(), "{found:?}");
    }
}

/// **A side that leans by more than a hundredth of the tolerance keeps its
/// fit**, and one that leans by less is a cylinder. The two halves of a crest
/// that the outline starts in the middle of are fits. A thread whose root is a
/// corner has its crest alone.
#[test]
fn a_side_that_leans_keeps_its_fit() {
    let low = R - DEPTH;
    let at = |r: f64, h: f64| (r, (0.1 + h) * P);
    let leaning = |share: f64| {
        outline(&[
            at(R, 0.0),
            at(R, 0.125),
            at(low, 0.4375),
            at(low + 0.01 * share * tol().eps(), 0.6875),
            at(R, 1.0),
        ])
    };
    let (leans, hardly) = (leaning(1.1), leaning(0.9));
    let split = outline(&[
        at(R, 0.0),
        at(R, 0.0625),
        at(low, 0.375),
        at(low, 0.625),
        at(R, 0.9375),
        at(R, 1.0),
    ]);
    let sharp = outline(&[at(R, 0.0), at(R, 0.125), at(low, 0.5), at(R, 1.0)]);
    let pose = Pose::leaning();
    for (what, section, want) in [
        ("leans", &leans, &[true, false, false, false][..]),
        ("hardly leans", &hardly, &[true, false, true, false]),
        ("split", &split, &[false, false, true, false, false]),
        ("sharp", &sharp, &[true, false, false]),
    ] {
        let swept = match try_wound(&pose, section, P, 1.2) {
            Ok(swept) => swept,
            // `work/newverbs/a-crest-in-two-halves-refuses-at-a-tight-tolerance.md`
            Err(why) if what == "split" && tol().eps() < 1.0e-10 => {
                assert!(
                    why.to_string().contains("curve apart there is undecided"),
                    "{why}"
                );
                test_utils::vacuity::clause_not_asked(
                    what,
                    "which sides are cylinders",
                    "it refuses",
                );
                continue;
            }
            Err(why) => panic!("{what}: {why}"),
        };
        let round: Vec<_> = cylinders(&swept).iter().map(Option::is_some).collect();
        assert_eq!(round, want, "{what}");
    }
}

/// **An edge beside a cylinder is cut every half turn from the near end**, at
/// no round part of a turn, and the last of several pieces is never under a
/// quarter of one. Piece `q` starts at one place whatever the turns, for the
/// names that say so.
#[test]
fn an_edge_beside_a_cylinder_is_in_half_turns() {
    let pose = Pose::upright();
    let thread = m6(0.1 * P);
    for (turns, pieces) in [
        (0.2, 1),
        (0.7, 1),
        (0.71, 2),
        (1.0, 2),
        (1.7, 3),
        (2.0, 4),
        (3.3, 7),
    ] {
        let swept = wound(&pose, &thread, P, turns);
        for (corner, seam) in swept.seams[0].iter().enumerate() {
            let ScrewSeam::ByHalfTurns(edges) = seam else {
                panic!("{turns}: {seam:?}")
            };
            assert_eq!(edges.len(), pieces, "{turns}: corner {corner}");
            for (q, &edge) in edges.iter().enumerate() {
                let ends = swept.body.get_edge(edge).unwrap();
                let mut up = [ends.he_plus, ends.he_minus].map(|he| {
                    let v = swept.body.get_half_edge(he).unwrap().start;
                    topo::readback::vertex_point(&swept.body, v).unwrap().z / P
                });
                up.sort_by(f64::total_cmp);
                let cut = |q: usize| 0.5 * (q as f64 - 1.0) + ScrewSeam::FIRST_CUT;
                let from = if q == 0 { 0.0 } else { cut(q) };
                let to = if q + 1 == pieces { turns } else { cut(q + 1) };
                assert!(
                    (up[0] - from).abs() < 1e-6 && (up[1] - to).abs() < 1e-6,
                    "{turns}: corner {corner}, piece {q}: {up:?}"
                );
            }
        }
    }
}

/// **A thread's volume is known to what its walls are**, however long it is:
/// its bracket is as wide as the edges beside its crest and its root are charged
/// for, by length, and it holds the thread that was written, and not only the
/// one whose walls are fitted. Its area is its walls', the crest's and the
/// root's in closed form.
///
/// *Red where* those edges are charged nothing for how far their helix is from
/// the wall's stored column.
/// At 1e-9 alone: at 1e-6 and at 1.37e-12 the quadrature is wider than the charge.
/// `the_envelope_holds_the_stored_column`, of `geom-brep`'s `helix_edge`, is red
/// without the charge at every tolerance.
#[test]
fn a_threads_volume_is_known_to_what_its_walls_are() {
    let pose = Pose::upright();
    let thread = m6(0.1 * P);
    for turns in [0.6, 3.0, 12.0] {
        let swept = wound(&pose, &thread, P, turns);
        let what = format!("{turns} turns");
        let measured = super::sections_swept_along_a_screw::finest(&what, &swept);
        let want = turns * M6.within(R);
        let (lo, hi) = measured.volume.expect("a volume").pair();
        assert!(
            lo <= want && want <= hi,
            "{turns}: {want:e}, [{lo:e}, {hi:e}]"
        );
        // The flanks' area is a little over their cones'.
        let low = R - DEPTH;
        let cone = PI * (R + low) * (DEPTH * DEPTH + (0.3125 * P).powi(2)).sqrt();
        let walls = turns * (TAU * (0.125 * R + 0.25 * low) * P + 2.0 * cone);
        let ends = 2.0 * M6.within(R) / P;
        let area = measured.surface_area;
        assert!(
            (area - walls - ends).abs() <= 2.0e-3 * area,
            "{turns}: {area:e} for {:e}",
            walls + ends
        );
        super::sections_swept_along_a_screw::as_wide_as_charged(&what, &swept, &measured);
    }
}

/// The heights of the vertices that part a thread's edges, over its pitch,
/// lowest first; the thread stands on `pose` from its zero.
fn cut_heights(thread: &AtRestBody<f64>, pose: &Pose, turns: f64) -> Vec<f64> {
    let up = |p: Point3<f64>| (p - pose.o).dot(pose.w) / P;
    let mut found: Vec<_> = (thread.vertex_points())
        .map(|(_, p)| up(p))
        .filter(|h| (1e-3..turns - 1e-3).contains(h))
        .collect();
    found.sort_by(f64::total_cmp);
    found
}

/// The part of `thread` above the height `at`, in climbs, and below it.
fn parted(
    thread: &AtRestBody<f64>,
    pose: &Pose,
    at: f64,
    turns: f64,
) -> [Result<BooleanResult<f64>, BooleanError>; 2] {
    let over = pose.plate((at * P, (turns + 0.6) * P));
    let (cut, general) = general_routes_of(|| {
        [
            topo::subtract(thread, &over, tol()),
            topo::intersect(thread, &over, tol()),
        ]
    });
    assert!(none_but_a_ray(&general), "{at}: {general:?}");
    cut
}

/// **A thread is cut at every simple fraction of a turn**, `k/n` for `n` to
/// 24, measured from either end, and measured again from an end that such a
/// cut left. None of them comes near a vertex of a crest's edge, by the
/// heights of all of them; and the nearest are cut.
///
/// *Red where* the edges are cut at a height that people write.
#[test]
fn a_thread_is_cut_at_every_simple_fraction_of_a_turn() {
    let (turns, eps) = (3.0, tol().eps());
    let fractions: Vec<f64> = (1..=24_u32)
        .flat_map(|n| (0..n).map(move |k| f64::from(k) / f64::from(n)))
        .collect();
    for (pose, hand) in [(Pose::upright(), 1.0), (Pose::leaning(), -1.0)] {
        for slide in [0.1 * P, 0.0] {
            let thread = pose.thread((slide, hand), (0.0, turns * P));
            let cuts = cut_heights(&thread, &pose, turns);
            assert_eq!(cuts.len(), 4 * 5, "four corners, five cuts");
            let gap = |h: f64| {
                let gaps = cuts.iter().map(|c| (c - h).abs());
                gaps.fold(f64::INFINITY, f64::min)
            };
            let mut near: Vec<_> = (0..3_u32)
                .flat_map(|turn| fractions.iter().map(move |f| f64::from(turn) + f))
                .flat_map(|h| [h, turns - h])
                .filter(|h| (0.1..turns - 0.1).contains(h))
                .map(|h| (gap(h), h))
                .collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            // By the number that is written, whatever the tolerance.
            assert!(near[0].0 > 1.0e-3, "{:?}", near[0]);
            let again = fractions
                .iter()
                .flat_map(|a| fractions.iter().map(move |b| gap(1.0 + (a + b) % 1.0)));
            assert!(again.fold(f64::INFINITY, f64::min) > 6.0e-5);

            near.dedup_by(|a, b| (a.1 - b.1).abs() < 1e-9);
            for &(gap, h) in near.iter().take(10).chain(near.iter().step_by(37)) {
                let what = format!("hand {hand}, from {slide}, {h} up");
                for (cut, want) in parted(&thread, &pose, h, turns)
                    .into_iter()
                    .zip([h, turns - h])
                {
                    match cut {
                        Ok(BooleanResult::Body(body)) => {
                            holds_walls(&what, &body, want * M6.within(R), 2);
                        }
                        // The gap itself is under some tolerances' band.
                        Err(why) => {
                            assert!(gap * P < 11.0 * eps && of_a_vertex(&why), "{what}: {why:?}")
                        }
                        Ok(BooleanResult::Empty) => panic!("{what}: empty"),
                    }
                }
            }
        }
    }
}

/// Whether `why` is the refusal of a vertex of a thread's edge, and says how
/// to get out of it.
fn of_a_vertex(why: &BooleanError) -> bool {
    let asked = matches!(
        why,
        BooleanError::Escalated(asked) if matches!(
            asked.decision(),
            BooleanDecision::Coincidence(Coincide::ThreadVertexOnFace, _)
        )
    );
    asked
        && why.render(Reading::Build).contains(
            "move the face along the thread by three times the larger number of that band",
        )
}

/// **A face that comes nowhere near the thread is not asked where a vertex of
/// its edge is**, though its plane be at the vertex's height: a washer with a
/// clearance hole, and the floor of a bore narrower than the root.
///
/// *Red where* the vertex is read against the face's plane.
#[test]
fn a_face_clear_of_the_thread_stands_at_any_height() {
    let (turns, eps) = (2.0, tol().eps());
    let whole = turns * M6.within(R);
    for (pose, hand) in [(Pose::upright(), 1.0), (Pose::leaning(), -1.0)] {
        let thread = pose.thread((0.1 * P, hand), (0.0, turns * P));
        for off in [0.5, 3.0, -7.0, 10.0] {
            let h = (1.0 + ScrewSeam::FIRST_CUT) * P + off * eps;
            let what = format!("hand {hand}, {off} tolerances");
            let (from, hole) = (h - 0.4e-3, 1.2 * R);
            let washer = made("washer", || {
                let hole = pose.bar(hole, (from - P, h + P));
                topo::subtract(&pose.plate((from, h)), &hole, tol())
            })
            .body;
            let ring = 1.0e-4 * 0.4e-3 - bar_volume(hole, 0.4e-3);
            for (what, [a, b]) in [
                (format!("{what}: washer last"), [&thread, &washer]),
                (format!("{what}: washer first"), [&washer, &thread]),
            ] {
                let both = made(&what, || topo::union(a, b, tol()));
                assert_eq!(both.body.solids().count(), 2, "{what}");
                holds_walls(&what, &both, whole + ring, 2);
                let shared = topo::intersect(a, b, tol());
                assert!(matches!(shared, Ok(BooleanResult::Empty)), "{what}");
            }
            let what = format!("{what}: bore");
            let radius = 0.5 * (R - DEPTH);
            let bore = pose.bar(radius, (h, (turns + 0.6) * P));
            let bored = made(&what, || topo::subtract(&thread, &bore, tol()));
            let want = whole - bar_volume(radius, turns * P - h);
            holds_walls(&what, &bored, want, 2);
        }
    }
}

/// **How near a face is to be asked**: as far from the vertex as a plane in the
/// band crosses the edge, which climbs one in nineteen. A washer whose hole
/// clears the crest by half of that is asked and refuses, and one that clears it
/// by three times that is not, and builds.
///
/// *Red where* the band is not read over the edge's climb.
#[test]
fn a_washer_is_asked_as_far_out_as_the_edge_could_cross_it() {
    let (pose, turns, eps) = (Pose::upright(), 2.0, tol().eps());
    let thread = pose.thread((0.1 * P, 1.0), (0.0, turns * P));
    let h = (1.0 + ScrewSeam::FIRST_CUT) * P + 3.0 * eps;
    let reach = 10.5 * eps * (TAU * R).hypot(P) / P;
    for (clears, asked) in [(0.5, true), (3.0, false)] {
        let (from, hole) = (h - 0.4e-3, R + clears * reach);
        let what = format!("a hole {clears} reaches wider");
        let washer = made(&what, || {
            let hole = pose.bar(hole, (from - P, h + P));
            topo::subtract(&pose.plate((from, h)), &hole, tol())
        })
        .body;
        match topo::union(&thread, &washer, tol()) {
            Ok(BooleanResult::Body(both)) if !asked => {
                let ring = 1.0e-4 * 0.4e-3 - bar_volume(hole, 0.4e-3);
                holds_walls(&what, &both, turns * M6.within(R) + ring, 2);
            }
            Err(why) if asked => assert!(of_a_vertex(&why), "{what}: {why}"),
            other => panic!("{what}: {other:?}"),
        }
    }
}

/// **A plane near a vertex of a crest's edge** cuts the thread rightly or is
/// refused as such: it cuts on the vertex and clear of its band, and is refused
/// from a twentieth of a tolerance to ten.
///
/// *Red where* a body comes out wrong, a refusal says nothing of the vertex,
/// which no user can see, or the move that it asks for does not clear it.
#[test]
fn a_plane_beside_a_vertex_of_a_crests_edge_cuts_or_says_so() {
    let (turns, eps) = (2.0, tol().eps());
    let mut cut_at = std::collections::BTreeMap::<u32, (u32, u32)>::new();
    for (pose, hand) in [(Pose::upright(), 1.0), (Pose::leaning(), -1.0)] {
        let thread = pose.thread((0.1 * P, hand), (0.0, turns * P));
        // A tapped plate, over the vertices at the upper height alone.
        let foot = 0.6;
        let plate = pose.plate((foot * P, 1.7 * P));
        let tapped = made("tapped", || topo::subtract(&plate, &thread, tol())).body;
        for height in [ScrewSeam::FIRST_CUT, 1.0 + ScrewSeam::FIRST_CUT] {
            // Hundredths of a tolerance.
            for off in [
                0_u32, 6, 20, 50, 90, 100, 300, 500, 1000, 1100, 2000, 10_000,
            ] {
                for side in [-1.0, 1.0] {
                    let off_by = side * 0.01 * f64::from(off) * eps / P;
                    let h = height + off_by;
                    let what = format!("hand {hand}, {height} and {side} * {off} hundredths");
                    let [below, above] = parted(&thread, &pose, h, turns);
                    let screw = |up: f64| up * M6.within(R);
                    let mut cuts = vec![(below, screw(h)), (above, screw(turns - h))];
                    if height > foot {
                        let over = pose.plate((h * P, 2.6 * P));
                        let nut = topo::subtract(&tapped, &over, tol());
                        cuts.push((nut, (h - foot) * (1.0e-4 * P - M6.within(R))));
                    }
                    for (cut, want) in cuts {
                        let tally = cut_at.entry(off).or_default();
                        match cut {
                            Ok(BooleanResult::Body(body)) => {
                                holds_walls(&what, &body, want, 2);
                                tally.0 += 1;
                            }
                            Err(why) => {
                                assert!(of_a_vertex(&why), "{what}: {why:?}\n{why}");
                                tally.1 += 1;
                            }
                            Ok(BooleanResult::Empty) => panic!("{what}: empty"),
                        }
                    }
                    // What the refusal says to do, either way.
                    if [6, 1000].contains(&off) {
                        for way in [-1.0, 1.0] {
                            let h = h + way * 3.0 * 10.5 * eps / P;
                            let [below, _] = parted(&thread, &pose, h, turns);
                            let what = format!("{what}, moved {way}");
                            let Ok(BooleanResult::Body(body)) = below else {
                                panic!("{what}: {below:?}")
                            };
                            holds_walls(&what, &body, screw(h), 2);
                        }
                    }
                }
            }
        }
    }
    for (off, (built, refused)) in &cut_at {
        let told = (6..=1000).contains(off);
        let none = if told { built } else { refused };
        assert!(
            *none == 0,
            "{off}: in the band and nowhere else, {cut_at:?}"
        );
    }
}
