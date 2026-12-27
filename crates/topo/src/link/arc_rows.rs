//! Rows of a face's arcs at a point and of how two of them meet
//! ([`super::arc`]), each held to the angles that it was drawn from.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom_brep::LeverBounds;
use geom_core::k_stats::Bracket;
use geom_core::test_support::fixture_lever;
use geom_core::{Band, Decide, Interval, Point3, UnitVec3, Vec3};

use super::arc::{Arc, ArcsUnread, Cell, Meeting, On, Tie, arcs, meet};
use super::metric::Reading;
use super::{Dir, LinkRead, second_order};

/// The bands of the three tolerances that CI runs.
fn bands() -> [Band; 3] {
    [1e-6, 1e-9, 1.37e-12].map(|z| Band::new(z, 10.0 * z).unwrap())
}

/// A small generator: the draws need no more than to differ.
struct Draw(u64);

impl Draw {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn within(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * f64::from(u32::try_from(self.below(1 << 30)).unwrap()) / f64::from(1 << 30)
    }
    /// A plane's frame: two axes and its normal.
    fn frame(&mut self) -> [Vec3<f64>; 3] {
        let mut v = || {
            Vec3::new(
                self.within(-1.0, 1.0),
                self.within(-1.0, 1.0),
                self.within(-1.0, 1.0),
            )
        };
        loop {
            let (a, b) = (v(), v());
            if a.cross(b).norm() > 0.2 {
                let (u, m) = (a.normalize(), a.cross(b).normalize());
                return [u, m.cross(u), m];
            }
        }
    }
}

/// The direction at the angle `at` in the plane of `u` and `v`, over `reach`.
fn dir<T: Decide>([u, v, _]: [Vec3<f64>; 3], at: T, reach: f64) -> Dir<T> {
    let lift = |w: Vec3<f64>| Vec3::new(T::from_f64(w.x), T::from_f64(w.y), T::from_f64(w.z));
    let (sin, cos) = (at.sin(), at.cos());
    Dir::at(
        UnitVec3::along(lift(u) * cos + lift(v) * sin),
        LeverBounds::Exact(fixture_lever(T::from_f64(reach))),
    )
}

fn never(_: usize, _: usize) -> Result<Tie, ArcsUnread> {
    panic!("no two rays lie along each other")
}

/// **A face's arcs are the ones that it was drawn as, whichever pass each
/// edge is of**: up to four arcs at drawn angles, the edges back dealt to the
/// leaving ones at random, as a point's vertices hold them. Read over
/// directions and over real points. Red where an arc ends at its own pass's
/// edge back.
#[test]
fn a_faces_arcs_end_at_the_first_edge_back_of_any_pass() {
    let mut draw = Draw(7);
    let o = Point3::origin();
    let mut elsewhere = 0;
    for band in bands() {
        let rd = Reading::plain(band);
        for _ in 0..400 {
            let frame = draw.frame();
            let n = 1 + usize::try_from(draw.below(4)).unwrap();
            let turn = draw.within(0.0, TAU);
            // Of 72 places round the point, `2n` in order.
            let mut places: Vec<u64> = Vec::new();
            while places.len() < 2 * n {
                let at = draw.below(72);
                if !places.contains(&at) {
                    places.push(at);
                }
            }
            places.sort_unstable();
            let angle = |k: usize| turn + TAU * f64::from(u32::try_from(places[k]).unwrap()) / 72.0;
            let mut dealt: Vec<usize> = (0..n).collect();
            for k in (1..n).rev() {
                dealt.swap(k, usize::try_from(draw.below(k as u64 + 1)).unwrap());
            }
            // Arc `k` runs from place `2k` to place `2k + 1`; pass `k`
            // leaves by the first and comes back by arc `dealt[k]`'s end.
            let passes: Vec<_> = (0..n)
                .map(|k| {
                    let (out, back) = (angle(2 * k), angle(2 * dealt[k] + 1));
                    let (r, s) = (draw.within(0.5, 2.0), draw.within(0.5, 2.0));
                    (dir(frame, out, r), dir(frame, back, s))
                })
                .collect();
            let want: Vec<Arc> = (0..n)
                .map(|out| Arc {
                    out,
                    back: dealt.iter().position(|&d| d == out).unwrap(),
                    tie: None,
                })
                .collect();
            elsewhere += want.iter().filter(|arc| arc.out != arc.back).count();
            assert_eq!(
                arcs(o, frame[2], &passes, never, rd.into()).as_ref(),
                Ok(&want)
            );
            let at = |d: Dir<f64>| o + d.unit().get() * d.arm().below().length();
            let points: Vec<_> = passes.iter().map(|&(a, b)| (at(a), at(b))).collect();
            assert_eq!(arcs(o, frame[2], &points, never, rd).as_ref(), Ok(&want));
        }
    }
    assert!(
        elsewhere > 1000,
        "{elsewhere} arcs end at another pass's edge"
    );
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
                never,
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
            never,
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
        assert_eq!(
            on(&read[0]),
            Meeting::Line([[On::Off, On::Off], [On::Back, On::Out]])
        );
        assert_eq!(
            on(&read[1]),
            Meeting::Line([[On::Out, On::Off], [On::Off, On::Out]])
        );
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
        reach: LeverBounds::Exact(fixture_lever(T::from_f64(1.0))),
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
                second_order::cusp(m, ends, [Vec3::new(0.0, 0.0, 0.0), bend], band)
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
        let got = arcs(Point3::origin(), axis, &passes, never, rd).unwrap();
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
fn stands((out, width): (f64, f64), at: f64) -> On {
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

/// One drawn cell: its frame, and its arc by angle and width, `None` a face
/// that holds the point inside.
type Drawn = ([Vec3<f64>; 3], Option<(f64, f64)>);

/// Two faces on planes at 10° to 170°, each arc's ends drawn anywhere or on
/// the planes' line, of any width; whole turns and whole faces among them.
fn drawn_pair(draw: &mut Draw) -> [Drawn; 2] {
    let [u, v, m] = draw.frame();
    let tilt = draw.within(10.0, 170.0).to_radians();
    let n = m * tilt.cos() + v * tilt.sin();
    // Both frames count from `u`, along which the two planes meet.
    let frames = [[u, v, m], [u, n.cross(u), n]];
    frames.map(|frame| {
        let on_line = |draw: &mut Draw| draw.below(2) as f64 * PI;
        let out = if draw.below(3) == 0 {
            on_line(draw)
        } else {
            draw.within(0.05, 3.0) + on_line(draw)
        };
        let arc = match draw.below(8) {
            0 => None,
            1 => Some((out, TAU)),
            _ => {
                let back = if draw.below(3) == 0 {
                    on_line(draw)
                } else {
                    draw.within(0.05, 3.0) + on_line(draw)
                };
                let width = (back - out).rem_euclid(TAU);
                Some((out, if width < 0.05 { TAU } else { width }))
            }
        };
        (frame, arc)
    })
}

fn cell_of(&(frame, arc): &Drawn, reaches: [f64; 2]) -> Cell<f64> {
    cell(
        frame,
        arc.map(|(out, width)| {
            let whole = width == TAU;
            (
                dir(frame, out, reaches[0]),
                dir(frame, out + if whole { 0.0 } else { width }, reaches[1]),
                whole.then_some(Tie::FullTurn),
            )
        }),
    )
}

/// **Two arcs meet as their angles say**, at any widths, their ends on the
/// planes' line or off it: each ray of the line inside an arc, along one of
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
            let [a, b] = pair.each_ref().map(|c| cell_of(c, reaches));
            let forth = a.normal.get().cross(b.normal.get()).dot(pair[0].0[0]) > 0.0;
            let on = |ahead: bool| {
                pair.map(|(_, arc)| {
                    arc.map_or(On::Inside, |arc| {
                        stands(arc, if ahead == forth { 0.0 } else { PI })
                    })
                })
            };
            let want = Meeting::Line([on(true), on(false)]);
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

/// **One tangent plane to the band is an answer of its own**, faces alike or
/// opposed, whatever their arcs. Red where the line of two such planes is
/// placed.
#[test]
fn two_tangent_planes_that_are_one_have_no_line() {
    let [u, v, m] = wall();
    for band in bands() {
        for (n, w) in [
            (m, v),
            (-m, -v),
            ((m + v * (0.5 * band.zero())).normalize(), v),
        ] {
            let a = cell(
                [u, v, m],
                Some((dir([u, v, m], 0.0, 1.0), dir([u, v, m], 2.0, 1.0), None)),
            );
            let b = cell([u, w, n], None);
            assert_eq!(
                meet(Point3::origin(), [&a, &b], band).unwrap(),
                Meeting::Tangent
            );
        }
    }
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
        assert_eq!(
            got,
            Meeting::Line([[On::Off, On::Inside], [On::Inside, On::Inside]])
        );
        assert!(
            log.verdicts
                .iter()
                .all(|v| v.predicate != LinkRead::Wedge.erased()),
            "the width was asked: {:?}",
            log.verdicts
        );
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
    ) -> (String, geom_core::k_stats::Recorded) {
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
        let read = arcs(o, m.get(), &dealt, never, Reading::plain(band).into());
        let mut said = format!("{read:?}");
        let b = cell::<T>(
            pair[1].0,
            pair[1].1.map(|(out, width)| {
                let whole = width == TAU;
                (
                    dir(pair[1].0, T::from_f64(out), 1.0),
                    dir(
                        pair[1].0,
                        T::from_f64(out + if whole { 0.0 } else { width }),
                        1.0,
                    ),
                    whole.then_some(Tie::FullTurn),
                )
            }),
        );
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
