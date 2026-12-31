//! Rows of a face's arcs at a point and of how two of them meet
//! ([`super::arc::arcs`], [`super::arc::line_on`]), each held to the angles that
//! it was drawn from.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom_brep::LeverBounds;
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::test_support::fixture_lever;
use geom_core::{Band, Decide, Interval, Point3, UnitVec3, Vec3};

use super::arc::{Arc, ArcsUnread, Cell, On, Tie, arcs, common, line_on, middle};
use super::arc_rows::{Draw, DrawnFace, bands, dir, drawn_face};
use super::metric::Reading;
use super::{Dir, LinkRead, Unsettled, second_order};

/// Where the two rays of two faces' line stand on each one's arc, along
/// `m_a × m_b` first: it falls through `a`'s sweep and rises through `b`'s.
fn meet<T: Decide>(
    p: Point3<T>,
    [a, b]: [&Cell<T>; 2],
    band: Band,
) -> Result<[[On; 2]; 2], Unsettled<T>> {
    let on_a = line_on(p, a, b.normal.get(), band)?;
    let on_b = line_on(p, b, a.normal.get(), band)?;
    Ok([[on_a.falls, on_b.rises], [on_a.rises, on_b.falls]])
}

fn apart(_: usize, _: usize) -> Result<Tie, ArcsUnread> {
    panic!("no two rays lie along each other")
}

/// **A face's arcs are the ones that it was drawn as**, whichever pass each
/// edge is of ([`drawn_face`]). With one pass leaving by another's ray, two
/// arcs end at one edge back and one edge back ends none, and the face has no
/// arcs. Red where an edge back that is left over goes unsaid.
#[test]
fn a_faces_arcs_are_the_ones_it_was_drawn_as() {
    let mut draw = Draw(7);
    let o = Point3::origin();
    for band in bands() {
        let rd = Reading::plain(band).into();
        for _ in 0..400 {
            let DrawnFace {
                frame,
                passes,
                ends,
            } = drawn_face(&mut draw);
            let want: Vec<Arc> = ends
                .iter()
                .enumerate()
                .map(|(out, &back)| Arc {
                    out,
                    back,
                    tie: None,
                })
                .collect();
            assert_eq!(arcs(o, frame[2], &passes, apart, rd), Ok(want));
            if passes.len() > 1 {
                let mut lost = passes.clone();
                lost[1].0 = lost[0].0;
                assert_eq!(
                    arcs(o, frame[2], &lost, apart, rd),
                    Err(ArcsUnread::Twice { back: ends[0] })
                );
            }
        }
    }
}

/// **Two leaving edges with no edge back between them refuse**: the face
/// would cover the directions past the second twice. Red where each leaving
/// edge is answered by itself.
#[test]
fn a_face_that_covers_a_direction_twice_has_no_arcs() {
    let frame = [
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
    ];
    let ray = |deg: f64| dir(frame, deg.to_radians(), 1.0);
    for band in bands() {
        let passes = [(ray(0.0), ray(90.0)), (ray(45.0), ray(180.0))];
        assert_eq!(
            arcs(
                Point3::origin(),
                frame[2],
                &passes,
                apart,
                Reading::plain(band).into()
            ),
            Err(ArcsUnread::Twice { back: 0 })
        );
    }
}

/// The plane `x = 1` of the documents below, seen from `+x`, angles from
/// `+y` towards `+z`.
fn wall() -> [Vec3<f64>; 3] {
    [
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 0.0),
    ]
}

/// **The face that touches itself at a point**
/// (`work/boxfinish/a-boolean-at-a-point-where-a-face-touches-itself-refuses-most-operations.md`):
/// the corner at one vertex spans 297° between its own edges, and the
/// face's other edge runs through the point. Its arcs are 90° and 26.6°,
/// each from one vertex's edge to the other's. The box that stands on it at
/// 0° to 90° in the plane square to the wall along the 0° edge meets it along
/// that edge alone. Red where the 297° corner is read by itself.
#[test]
fn a_face_that_touches_itself_holds_what_all_its_edges_bound() {
    let ray = |deg: f64| dir(wall(), deg.to_radians(), 0.5);
    let tip = (-0.5_f64).atan2(-1.0).to_degrees() + 360.0;
    let passes = [(ray(270.0), ray(tip)), (ray(180.0), ray(0.0))];
    for band in bands() {
        let read = arcs(
            Point3::origin(),
            wall()[2],
            &passes,
            apart,
            Reading::plain(band).into(),
        )
        .unwrap();
        let ends = |arc: &Arc| (arc.out, arc.back, arc.tie);
        assert_eq!(
            read.iter().map(ends).collect::<Vec<_>>(),
            [(0, 1, None), (1, 0, None)]
        );
        // `b`'s floor, z = 0.75, from +y round to -x about -z.
        let floor = [
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(-1.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ];
        let b = cell(
            floor,
            Some((dir(floor, 0.0, 0.25), dir(floor, FRAC_PI_2, 0.25), None)),
        );
        let on = |arc: &Arc| {
            let a = cell(wall(), Some((passes[arc.out].0, passes[arc.back].1, None)));
            meet(Point3::origin(), [&a, &b], band).unwrap()
        };
        // The line of the two planes is ±y: `m_a × m_b` is −y.
        assert_eq!(on(&read[0]), [[On::Off, On::Off], [On::Back, On::Out]]);
        assert_eq!(on(&read[1]), [[On::Out, On::Off], [On::Off, On::Out]]);
    }
}

fn cell<T: Decide>(frame: [Vec3<f64>; 3], arc: Option<(Dir<T>, Dir<T>, Option<Tie>)>) -> Cell<T> {
    let m = frame[2];
    Cell {
        normal: UnitVec3::along(Vec3::new(
            T::from_f64(m.x),
            T::from_f64(m.y),
            T::from_f64(m.z),
        )),
        arc,
    }
}

/// **Two edges along one ray are ordered by what they are**: a slit's tip,
/// or a seam's one edge, makes the whole turn; a slit that another arc's
/// edges stand beside ends at the next edge back; a cusp is the horn or the
/// turn round it, as its edges bend. With two edges back along the one
/// leaving ray and none elsewhere, nothing says which ends the arc. Red where
/// a tied edge back ends its arc at the start, or is passed over whatever its
/// bend.
#[test]
fn edges_along_one_ray_are_ordered_by_what_they_are() {
    let frame = wall();
    let (o, m) = (Point3::origin(), frame[2]);
    let ray = |deg: f64| dir(frame, deg.to_radians(), 1.0);
    let full = |_, _| Ok(Tie::FullTurn);
    for band in bands() {
        let rd = Reading::plain(band);
        let whole = |tie| {
            Ok(vec![Arc {
                out: 0,
                back: 0,
                tie: Some(tie),
            }])
        };
        assert_eq!(
            arcs(o, m, &[(ray(20.0), ray(20.0))], full, rd.into()),
            whole(Tie::FullTurn)
        );
        // One face on both sides of an edge, which ends on its boundary: out
        // along 0° to 90°, and 180° back to 0°.
        let beside = [(ray(0.0), ray(0.0)), (ray(180.0), ray(90.0))];
        let got = arcs(o, m, &beside, full, rd.into()).unwrap();
        assert_eq!(
            got.iter().map(|a| (a.out, a.back)).collect::<Vec<_>>(),
            [(0, 1), (1, 0)]
        );
        assert_eq!(
            arcs(o, m, &[(ray(0.0), ray(0.0)); 2], full, rd.into()),
            Err(ArcsUnread::Tied { out: 0 })
        );
        // A cusp: the edge back bends to the left of the edge out, or right.
        let left = m.cross(ray(20.0).unit().get());
        for (bend, tie) in [(left, Tie::AtStart), (-left, Tie::FullTurn)] {
            let cusp = |_, _| {
                let ends = (ray(20.0), ray(20.0));
                second_order::cusp(m, ends, [Some(Vec3::new(0.0, 0.0, 0.0)), Some(bend)], band)
                    .map(|c| match c {
                        second_order::Cusp::Horn => Tie::AtStart,
                        second_order::Cusp::Whole => Tie::FullTurn,
                    })
                    .map_err(ArcsUnread::Unread)
            };
            assert_eq!(
                arcs(o, m, &[(ray(20.0), ray(20.0))], cusp, rd.into()),
                whole(tie)
            );
        }
    }
}

/// **A cone's apex is read about its axis**: three rulings' lobes of one
/// nappe, by their parts square to the axis, and the whole nappe of one seam
/// edge. A narrow nappe's rulings all lean one way, and read by themselves
/// would each lie ahead of the others. Red where a ruling is handed on as it
/// leaves the apex.
#[test]
fn an_apexs_arcs_are_read_about_its_axis() {
    let [u, v, axis] = wall();
    let square = |deg: f64| {
        let (sin, cos) = deg.to_radians().sin_cos();
        let ruling = (axis * 5.0 + u * cos + v * sin).normalize();
        let part = ruling - axis * ruling.dot(axis);
        Dir::at(
            UnitVec3::along(part),
            LeverBounds::Exact(fixture_lever(part.norm())),
        )
    };
    for band in bands() {
        let rd = Reading::plain(band).into();
        let passes = [(square(0.0), square(300.0)), (square(180.0), square(40.0))];
        let got = arcs(Point3::origin(), axis, &passes, apart, rd).unwrap();
        assert_eq!(
            got.iter().map(|a| (a.out, a.back)).collect::<Vec<_>>(),
            [(0, 1), (1, 0)]
        );
        let seam = [(square(70.0), square(70.0))];
        let got = arcs(Point3::origin(), axis, &seam, |_, _| Ok(Tie::FullTurn), rd);
        assert_eq!(
            got,
            Ok(vec![Arc {
                out: 0,
                back: 0,
                tie: Some(Tie::FullTurn)
            }])
        );
    }
}

/// Where the ray at the angle `at` stands on an arc from `out` through
/// `width`, by the angles alone.
fn stands(Sweep { out, width, .. }: Sweep, at: f64) -> On {
    let near = |x: f64| x.rem_euclid(TAU).min((-x).rem_euclid(TAU)) < 1e-9;
    let past = (at - out).rem_euclid(TAU);
    match (near(at - out), near(at - out - width)) {
        (true, true) => On::Ends,
        (true, false) => On::Out,
        (false, true) => On::Back,
        (false, false) if past < width => On::Inside,
        (false, false) => On::Off,
    }
}

/// An arc drawn by its leaving edge's angle, its width, and how far each end
/// is off its angle, in band zeros.
#[derive(Clone, Copy, Debug)]
struct Sweep {
    out: f64,
    width: f64,
    off: [f64; 2],
}

/// One drawn cell: its frame, and its arc, `None` a face that holds the point
/// inside.
type Drawn = ([Vec3<f64>; 3], Option<Sweep>);

/// Two faces on planes at 10° to 170°, each arc's ends drawn anywhere or on
/// the planes' line, of any width: horns, half turns, whole turns and whole
/// faces among them. Each end stands up to three tenths of the band's zero
/// off its angle.
fn drawn_pair(draw: &mut Draw) -> [Drawn; 2] {
    let [u, v, m] = draw.frame();
    let tilt = draw.within(10.0, 170.0).to_radians();
    let n = m * tilt.cos() + v * tilt.sin();
    // Both frames count from `u`, along which the two planes meet.
    let frames = [[u, v, m], [u, n.cross(u), n]];
    let mut end = |one_in: u64| {
        let ray = if draw.below(2) == 0 { 0.0 } else { PI };
        if draw.below(one_in) == 0 {
            ray
        } else {
            ray + draw.within(0.05, 3.0)
        }
    };
    let arcs = [(end(3), end(3)), (end(3), end(3))];
    let mut arc = |(out, back): (f64, f64)| {
        let kind = draw.below(10);
        let off = [draw.within(-0.3, 0.3), draw.within(-0.3, 0.3)];
        let width = match kind {
            0 => return None,
            1 => TAU,
            2 => 0.0,
            3 => PI,
            _ => {
                let width = (back - out).rem_euclid(TAU);
                if width < 0.05 { TAU } else { width }
            }
        };
        Some(Sweep { out, width, off })
    };
    [(frames[0], arc(arcs[0])), (frames[1], arc(arcs[1]))]
}

/// A drawn cell, each end's angle with `turn` added.
fn cell_of<T: Decide>(&(frame, arc): &Drawn, reaches: [f64; 2], turn: T, band: Band) -> Cell<T> {
    cell(
        frame,
        arc.map(|Sweep { out, width, off }| {
            let at = |angle: f64, k: usize| {
                let angle = angle + 0.5 * off[k] * band.zero();
                dir(frame, T::from_f64(angle) + turn, reaches[k])
            };
            let tie = if width == 0.0 {
                Some(Tie::AtStart)
            } else {
                (width == TAU).then_some(Tie::FullTurn)
            };
            (at(out, 0), at(out + width, 1), tie)
        }),
    )
}

/// **Two arcs meet as their angles say**, at any widths, half a turn to the
/// band among them, their ends on the planes' line to the band or off it: each ray of the line inside an arc, along one of
/// its edges, or off it. Red at any entry of the table that is wrong; the
/// count holds each place reached.
#[test]
fn two_arcs_meet_as_their_angles_say() {
    let mut draw = Draw(11);
    let mut reached = std::collections::BTreeMap::new();
    for band in bands() {
        for _ in 0..1500 {
            let pair = drawn_pair(&mut draw);
            let reaches = [draw.within(0.5, 2.0), draw.within(0.5, 2.0)];
            let [a, b] = pair.each_ref().map(|c| cell_of(c, reaches, 0.0, band));
            let forth = a.normal.get().cross(b.normal.get()).dot(pair[0].0[0]) > 0.0;
            let on = |ahead: bool| {
                pair.map(|(_, arc)| {
                    arc.map_or(On::Inside, |arc| {
                        stands(arc, if ahead == forth { 0.0 } else { PI })
                    })
                })
            };
            let want = [on(true), on(false)];
            assert_eq!(
                meet(Point3::origin(), [&a, &b], band).unwrap(),
                want,
                "{pair:?}"
            );
            for place in on(true).into_iter().chain(on(false)) {
                *reached.entry(format!("{place:?}")).or_insert(0) += 1;
            }
        }
    }
    assert!(
        reached.len() == 5 && reached.values().all(|&n| n > 100),
        "{reached:?}"
    );
}

/// **A corner of half a turn, and two thousandths of a millionth more, reads
/// against a plane that its ends stand either side of**, and its width, which
/// is in band there, is not asked. Red where the width is asked first.
#[test]
fn a_corner_in_band_of_half_a_turn_reads_where_its_ends_are_opposite() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let [u, v, m] = wall();
    let tilt = 30.0_f64.to_radians();
    let n = v * tilt.cos() - u * tilt.sin();
    for over in [2e-9, -2e-9] {
        let frame = [u, v, m];
        let a = cell(
            frame,
            Some((dir(frame, 0.0, 1.0), dir(frame, PI + over, 1.0), None)),
        );
        let b = cell([m, n.cross(m), n], None);
        let log = Bracket::open();
        let got = meet(Point3::origin(), [&a, &b], band).unwrap();
        let log = log.finish();
        assert!(log.escalations.is_empty(), "{:?}", log.escalations);
        // `a`'s ends lie below `b`'s plane and above it, so its sweep rises
        // through the plane once, at 30°, opposite `m_a × m_b`.
        assert_eq!(got, [[On::Off, On::Inside], [On::Inside, On::Inside]]);
        assert!(
            log.verdicts
                .iter()
                .all(|v| v.predicate != LinkRead::Wedge.erased()),
            "the width was asked: {:?}",
            log.verdicts
        );
    }
}

/// **An end in band of the other's plane refuses**, named by its margin. Red
/// where it is taken for a side.
#[test]
fn an_end_in_band_of_the_plane_refuses() {
    let [u, v, m] = wall();
    for band in bands() {
        let off = 3.0 * band.zero();
        let frame = [u, v, m];
        let b = cell([u, m, -v], None);
        let a = cell(
            frame,
            Some((dir(frame, off, 1.0), dir(frame, 2.0, 1.0), None)),
        );
        let log = Bracket::open();
        let got = meet(Point3::origin(), [&a, &b], band);
        assert!(got.is_err(), "{got:?}");
        assert_eq!(log.finish().escalations.len(), 1);
    }
}

/// Arcs of one plane from drawn angles in degrees, each start `off` band
/// zeros past its angle.
fn in_one_plane(band: Band, arcs: &[(f64, f64, f64)]) -> Vec<super::arc::Ends<f64>> {
    let ray = |deg: f64, off: f64| dir(wall(), deg.to_radians() + off * band.zero(), 1.0);
    let ends = |&(out, back, off): &(f64, f64, f64)| (ray(out, off), ray(back, 0.0), None);
    arcs.iter().map(ends).collect()
}

/// Where [`in_one_plane`]'s arcs lie over each other, by whole degrees.
fn part_of(band: Band, arcs: &[(f64, f64, f64)]) -> Result<Option<[f64; 2]>, super::TouchUnread> {
    let [u, v, m] = wall();
    let part = common(Point3::origin(), m, &[in_one_plane(band, arcs)], band)?;
    let degrees = |d: Dir<f64>| {
        let d = d.unit().get();
        d.dot(v)
            .atan2(d.dot(u))
            .to_degrees()
            .rem_euclid(360.0)
            .round()
    };
    Ok(part.map(|(from, to, _)| [from, to].map(degrees)))
}

/// **The direction midway round an arc is midway at every width**, half a turn
/// and past it among them. Red where it is the sum of the arc's two rays,
/// which points out of an arc over half a turn.
#[test]
fn the_middle_of_an_arc_is_midway_whatever_its_width() {
    let frame = wall();
    let ray = |deg: f64| dir(frame, deg.to_radians(), 1.0);
    for (start, width) in (0..12).flat_map(|k| (1..36).map(move |w| (k * 30, w * 10))) {
        let (start, width) = (f64::from(start), f64::from(width));
        let ends = (ray(start), ray(start + width), None);
        let got = middle(frame[2], ends).unwrap();
        let want = ray(start + width / 2.0).unit().get();
        assert!((got - want).norm() < 1e-12, "{width}° from {start}°");
    }
    let whole = (ray(20.0), ray(20.0), Some(Tie::FullTurn));
    let across = middle(frame[2], whole).unwrap() - ray(200.0).unit().get();
    assert!(across.norm() < 1e-12);
    let horn = (ray(20.0), ray(20.0), Some(Tie::AtStart));
    assert!(middle(frame[2], horn).is_none());
}

/// **Arcs that lie over each other are found past a start in band**: three
/// arcs with a part in common from 200° to 290°, the first of them starting in
/// band of the third. Red where the first start's refusal is the answer.
#[test]
fn arcs_overlap_past_a_start_that_is_in_band() {
    for band in bands() {
        let arcs = [(0.0, 300.0, 0.0), (200.0, 100.0, 0.0), (0.0, 290.0, 3.0)];
        assert_eq!(part_of(band, &arcs), Ok(Some([200.0, 290.0])));
        assert_eq!(
            part_of(band, &[(0.0, 90.0, 0.0), (0.0, 80.0, 3.0)]),
            Err(super::TouchUnread::PieceInBand)
        );
    }
}

/// **An arc decided off a start answers, whatever an earlier one left open**:
/// two arcs that start in band of each other, and a third that neither
/// reaches. Two that only touch along a ray share nothing, and two of over
/// half a turn may share two parts, of which the first is given. Red where the
/// band's refusal comes first.
#[test]
fn an_arc_decided_off_a_start_answers_past_one_in_band() {
    for band in bands() {
        let apart = [(0.0, 90.0, 0.0), (0.0, 80.0, 3.0), (200.0, 250.0, 0.0)];
        assert_eq!(part_of(band, &apart), Ok(None));
        assert_eq!(
            part_of(band, &[(0.0, 90.0, 0.0), (90.0, 180.0, 0.0)]),
            Ok(None)
        );
        let twice = [(0.0, 300.0, 0.0), (200.0, 100.0, 0.0)];
        assert_eq!(part_of(band, &twice), Ok(Some([0.0, 100.0])));
    }
}

/// **A box answers as each of its members does, record and all**: an arc's
/// leaving edge, or the other face's plane, turns by the box. Where the box
/// reads with nothing undecided, every member drawn from it gives the arcs
/// and the meeting that it gives, by the same verdicts in the same order.
/// Some boxes hold a turn of the answer, and stay open. Red where a member
/// asks something that its box does not.
#[test]
fn a_box_records_what_its_members_do() {
    fn read<T: Decide>(
        pair: &[Drawn; 2],
        passes: [f64; 4],
        turn: T,
        band: Band,
    ) -> (String, Recorded) {
        let o = Point3::<T>::origin();
        let log = Bracket::open();
        let frame = pair[0].0;
        let at = |k: usize| {
            dir(
                frame,
                T::from_f64(passes[k]) + if k == 0 { turn } else { T::zero() },
                1.0,
            )
        };
        let m = cell::<T>(frame, None).normal;
        let dealt = [(at(0), at(3)), (at(2), at(1))];
        let read = arcs(o, m.get(), &dealt, apart, Reading::plain(band).into());
        let mut said = format!("{read:?}");
        let b = cell_of::<T>(&pair[1], [1.0, 1.0], T::zero(), band);
        for arc in read.into_iter().flatten() {
            let a = cell::<T>(frame, Some((dealt[arc.out].0, dealt[arc.back].1, arc.tie)));
            match meet(o, [&a, &b], band) {
                Ok(met) => said += &format!("{met:?}"),
                Err(_) => said += "unread",
            }
        }
        (said, log.finish())
    }
    let mut draw = Draw(23);
    let (mut closed, mut open) = (0, 0);
    for band in bands() {
        for _ in 0..200 {
            let pair = drawn_pair(&mut draw);
            // Four edges in turn round the point, dealt crosswise.
            let first = draw.within(0.0, TAU);
            let passes = [0.0, 1.1, 2.7, 4.6].map(|x| first + x);
            let half = [1e-7, 1e-3, 0.3][usize::try_from(draw.below(3)).unwrap()];
            let boxed = read(&pair, passes, Interval::from_bounds(-half, half), band);
            if !boxed.1.escalations.is_empty() || boxed.0.contains("nread") {
                open += 1;
                continue;
            }
            closed += 1;
            for t in [-1.0, -0.6, 0.0, 0.35, 1.0] {
                let member = read(&pair, passes, t * half, band);
                assert_eq!(member.0, boxed.0, "{pair:?} at {t}");
                assert_eq!(member.1.verdicts, boxed.1.verdicts, "{pair:?} at {t}");
            }
        }
    }
    assert!(closed > 200 && open > 20, "{closed} closed, {open} open");
}
