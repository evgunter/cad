//! **An outline's own arithmetic against closed forms**: what it bounds, its
//! length, its walk turned round, a stretch of an edge, the bound on how far
//! two arcs part, and the rule of [`crate::outline_apart`] where an edge is
//! an arc.

#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom::{Circle, Ellipse, Frame};
use geom_core::test_support::RawEnds;
use geom_core::{Interval, Point3, RigidMotion, Size, Tol, UnitVec2};
use test_utils::fuzz::{self, Rng};

use super::*;
use crate::outline_apart::{Interiors, Middle, interiors};

/// The arc about `c` with semi-axes `ra` and `rb`, the first at the angle
/// `tilt`, between two parameters, walked up them or back.
fn arc<T: Decide>(
    c: [f64; 2],
    (tilt, ra, rb): (f64, f64, f64),
    (t0, t1): (f64, f64),
    forward: bool,
) -> OutlineArc<T> {
    let n = T::from_f64;
    let (s, co) = libm::sincos(tilt);
    let at = RigidMotion::world()
        .spun_onto(UnitVec2::normalized(Vec2::new(n(co), n(s))))
        .with_origin(Point3::new(n(c[0]), n(c[1]), T::zero()));
    let frame = Frame::of_motion(&at);
    let size = |r: f64| Size::new(n(r)).unwrap();
    let carrier = if ra == rb {
        Curve3::Circle(Circle::new(frame, size(ra)))
    } else {
        Curve3::Ellipse(Ellipse::new(frame, size(ra), size(rb)))
    };
    let world = Frame::of_motion(&RigidMotion::world());
    OutlineArc::charted(world, &Span::new(&carrier, (n(t0), n(t1))), forward)
        .unwrap()
        .unwrap()
}

fn round<T: Decide>(c: [f64; 2], r: f64, span: (f64, f64), forward: bool) -> OutlineArc<T> {
    arc(c, (0.0, r, r), span, forward)
}

/// The outline of these edges: a segment from its point, or an arc.
fn traced<T: Decide>(edges: Vec<Result<OutlineArc<T>, [f64; 2]>>) -> Outline<T> {
    let from = |e: &Result<OutlineArc<T>, [f64; 2]>| match e {
        Ok(arc) => arc.at(T::zero()),
        Err(p) => Point2::new(T::from_f64(p[0]), T::from_f64(p[1])),
    };
    let corners = edges.iter().map(from).collect();
    Outline::new(corners, edges.into_iter().map(Result::ok).collect())
}

fn disc<T: Decide>(c: [f64; 2], r: f64, from: f64) -> Outline<T> {
    traced(vec![Ok(round(c, r, (from, from + TAU), true))])
}

/// The block of two by two about the origin, with a round bite out of the
/// middle of its top.
fn bitten<T: Decide>(r: f64) -> Outline<T> {
    traced(vec![
        Err([-1.0, -1.0]),
        Err([1.0, -1.0]),
        Err([1.0, 1.0]),
        Ok(round([0.0, 1.0], r, (PI, TAU), false)),
        Err([-r, 1.0]),
        Err([-1.0, 1.0]),
    ])
}

/// The crescent between two arcs over the chord from (1, 0) to (−1, 0), the
/// outer about the origin and the inner about `(0, −d)`.
fn crescent<T: Decide>(d: f64) -> Outline<T> {
    let t = libm::atan2(d, 1.0);
    traced(vec![
        Ok(round([0.0, 0.0], 1.0, (0.0, PI), true)),
        Ok(round([0.0, -d], libm::hypot(1.0, d), (t, PI - t), false)),
    ])
}

/// Outlines, twice what each bounds, and its length where that is closed.
fn known<T: Decide>() -> Vec<(&'static str, Outline<T>, f64, Option<f64>)> {
    let ellipse = |span| Ok(arc([0.3, -0.2], (0.7, 0.9, 0.4), span, true));
    let d = 0.6;
    let t = libm::atan2(d, 1.0);
    let big = libm::hypot(1.0, d);
    let segment = big * big * ((PI - 2.0 * t) - libm::sin(PI - 2.0 * t));
    vec![
        (
            "a disc of one edge",
            disc([0.2, 0.1], 0.7, 0.4),
            TAU * 0.49,
            Some(TAU * 0.7),
        ),
        (
            "half a disc",
            traced(vec![
                Ok(round([0.0; 2], 0.7, (0.0, PI), true)),
                Err([-0.7, 0.0]),
            ]),
            PI * 0.49,
            Some(0.7 * PI + 1.4),
        ),
        (
            "three quarters of a disc, off its chord",
            traced(vec![
                Ok(round([0.0; 2], 1.0, (0.0, 3.0 * FRAC_PI_2), true)),
                Err([0.0, -1.0]),
            ]),
            3.0 * FRAC_PI_2 + 1.0,
            Some(3.0 * FRAC_PI_2 + core::f64::consts::SQRT_2),
        ),
        (
            "a bitten block",
            bitten(0.5),
            8.0 - 0.25 * PI,
            Some(7.0 + 0.5 * PI),
        ),
        (
            "a crescent",
            crescent(d),
            PI - segment,
            Some(PI + big * (PI - 2.0 * t)),
        ),
        (
            "an ellipse",
            traced(vec![ellipse((0.3, 0.3 + TAU))]),
            TAU * 0.36,
            None,
        ),
        (
            "an ellipse of two edges",
            traced(vec![ellipse((0.3, 2.0)), ellipse((2.0, 0.3 + TAU))]),
            TAU * 0.36,
            None,
        ),
    ]
}

/// **What an outline bounds, and how long it is, are the closed forms**, and
/// walked the other way it bounds the same with the other sign.
#[test]
fn an_outlines_measures_are_the_closed_forms() {
    for (name, outline, twice, long) in known::<f64>() {
        let turned = outline.clone().reversed();
        for (sign, walk) in [(1.0, outline), (-1.0, turned)] {
            let (area, length) = walk.measures();
            assert!(
                (area - sign * twice).abs() < 1e-14 * 64.0,
                "{name}: {area} for {twice}"
            );
            if let Some(long) = long {
                assert!(
                    (length - long).abs() < 1e-14 * 64.0,
                    "{name}: {length} for {long}"
                );
            }
        }
    }
    for (name, outline, twice, _) in known::<Interval>() {
        let area = outline.measures().0;
        // The closed form is itself rounded, by less than this.
        assert!(
            area.lo() <= twice + 1e-14 && area.hi() >= twice - 1e-14,
            "{name}: {area:?}"
        );
        assert!(area.hi() - area.lo() < 1e-12, "{name}: {area:?}");
    }
}

/// **A walk turned round runs its own edges backwards**, each arc still
/// between its edge's corners.
#[test]
fn a_walk_turned_round_runs_its_edges_backwards() {
    let near = |p: Point2<f64>, q: Point2<f64>| (p - q).norm() < 1e-14 * 16.0;
    for (name, outline, _, _) in known::<f64>() {
        let turned = outline.clone().reversed();
        for e in turned.edges() {
            assert!(near(e.at(0.0), e.from) && near(e.at(1.0), e.to), "{name}");
            let back = |f: &OutlineEdge<f64>| {
                near(f.from, e.to) && near(f.to, e.from) && near(f.at(0.25), e.at(0.75))
            };
            assert!(outline.edges().any(|f| back(&f)), "{name}");
        }
    }
}

/// **A stretch of an edge is the edge between its ends**, on its own arc.
#[test]
fn a_stretch_of_an_edge_runs_between_its_ends() {
    let near = |p: Point2<f64>, q: Point2<f64>| (p - q).norm() < 1e-14 * 16.0;
    for (name, outline, _, _) in known::<f64>() {
        for walk in [outline.clone(), outline.reversed()] {
            for e in walk.edges() {
                let stop = |s: f64| Some((s, e.at(s)));
                let part = e.part(stop(0.2), stop(0.7));
                for (s, on) in [(0.0, 0.2), (0.5, 0.45), (1.0, 0.7)] {
                    assert!(near(part.at(s), e.at(on)), "{name}: {s}");
                }
                assert!(near(e.part(None, stop(0.7)).at(0.0), e.from), "{name}");
                assert!(near(e.part(stop(0.2), None).at(1.0), e.to), "{name}");
            }
        }
    }
}

/// **No two points a fraction along two arcs part by more than the bound**,
/// over random pairs, near ones among them.
#[test]
fn two_arcs_part_by_no_more_than_the_bound() {
    let mut r = fuzz::start("arcs_parted_by");
    let near = |r: &mut Rng, x: f64, by: f64| x + by * r.range(-1.0, 1.0);
    let (mut told, mut worst) = (0, 0.0_f64);
    for _ in 0..fuzz::scaled(200) {
        let by = r.log_uniform(1e-6, 1.0);
        let (ra, rb) = (r.range(1.2, 2.0), r.range(1.2, 2.0));
        let (t0, turn) = (r.range(0.0, 6.0), r.range(1.1, 5.0));
        let forward = r.below(2) == 0;
        let a: OutlineArc<f64> = arc([0.0; 2], (0.0, ra, rb), (t0, t0 + turn), forward);
        let c = [near(&mut r, 0.0, by), near(&mut r, 0.0, by)];
        let size = (
            near(&mut r, 0.0, by),
            near(&mut r, ra, by),
            near(&mut r, rb, by),
        );
        let from = near(&mut r, t0, by);
        let b = arc(c, size, (from, from + near(&mut r, turn, by)), forward);
        let bound = a.parted_by(&b, (a.at(0.0) - b.at(0.0)).norm());
        let parted = (0..=64)
            .map(|k| f64::from(k) / 64.0)
            .map(|s| (a.at(s) - b.at(s)).norm())
            .fold(0.0, f64::max);
        assert!(
            parted <= bound + 1e-14 * 16.0,
            "{parted} past {bound}: {a:?} {b:?}"
        );
        told += usize::from(parted > 0.1 * bound);
        worst = worst.max(bound / parted);
    }
    println!("the bound is within ten times of {told}, and at worst {worst} times");
    assert!(told > 0, "the bound tells near arcs from far ones");
}

/// Where `q` stands to an outline, by a fine polygon of it off its boundary.
fn middle(of: &Outline<f64>, q: Point2<f64>, band: Band) -> Result<Middle, Unplaced> {
    let mut walk = Vec::new();
    for e in of.edges() {
        let on = match &e.arc {
            Some(arc) => on_arc(arc, q, band)?,
            None => {
                let d = e.to - e.from;
                let s = ((q - e.from).dot(d) / d.dot(d)).clamp(0.0, 1.0);
                (q - e.at(s)).norm() <= band.zero()
            }
        };
        if on {
            return Ok(Middle::OnBoundary);
        }
        walk.extend((0..256).map(|k| e.at(f64::from(k) / 256.0)));
    }
    let crossed = (0..walk.len()).filter(|&i| {
        let (p, s) = (walk[i], walk[(i + 1) % walk.len()]);
        (p.y > q.y) != (s.y > q.y) && q.x < p.x + (q.y - p.y) * (s.x - p.x) / (s.y - p.y)
    });
    Ok(if crossed.count().is_multiple_of(2) {
        Middle::Outside
    } else {
        Middle::Inside
    })
}

/// **The rule reads arcs as it reads segments**: apart, touching, sharing an
/// arc walked opposite ways or alike, and crossing, either outline first.
#[test]
fn the_rule_reads_each_way_two_outlines_with_arcs_stand() {
    let band = Band::linear(Tol::witness()).unwrap();
    let apart = |touching| Interiors::Disjoint { touching };
    let half = traced(vec![
        Ok(round([0.0, 1.0], 0.5, (PI, TAU), true)),
        Err([0.5, 1.0]),
    ]);
    let block = |x: f64, y: f64| {
        let at = |a: f64, b: f64| Err([x + 0.2 * a, y + 0.2 * b]);
        traced(vec![
            at(-1.0, -1.0),
            at(1.0, -1.0),
            at(1.0, 1.0),
            at(-1.0, 1.0),
        ])
    };
    for (name, a, b, want) in [
        (
            "discs apart",
            disc([0.0; 2], 0.5, 0.0),
            disc([1.2, 0.1], 0.5, 0.0),
            apart(false),
        ),
        (
            "discs touching",
            disc([0.0; 2], 0.5, 0.3),
            disc([1.0, 0.0], 0.5, 0.0),
            apart(true),
        ),
        (
            "discs crossing",
            disc([0.0; 2], 0.5, 0.0),
            disc([0.7, 0.1], 0.5, 0.0),
            Interiors::Meet,
        ),
        (
            "one disc",
            disc([0.0; 2], 0.5, 0.0),
            disc([0.0; 2], 0.5, 1.0),
            Interiors::Alike,
        ),
        ("half a disc in its bite", bitten(0.5), half, apart(true)),
        (
            "a disc in its bite",
            bitten(0.5),
            disc([0.0, 1.0], 0.5, 0.3),
            apart(true),
        ),
        (
            "a disc in a wide bite",
            bitten(0.6),
            disc([0.0, 1.0], 0.5, 0.3),
            apart(false),
        ),
        (
            "a disc past its bite",
            bitten(0.4),
            disc([0.0, 1.0], 0.5, 0.3),
            Interiors::Meet,
        ),
        (
            "a block in a bite",
            bitten(0.6),
            block(0.0, 0.9),
            apart(false),
        ),
        (
            "a block on a bite",
            bitten(0.6),
            block(0.0, 0.5),
            Interiors::Meet,
        ),
        (
            "a block in a disc",
            disc([0.0; 2], 0.5, 0.0),
            block(0.1, 0.0),
            Interiors::Meet,
        ),
    ] {
        for (x, y) in [(&a, &b), (&b, &a)] {
            let said = interiors((x, y), |o, q| middle(o, q, band), |why| why, band);
            assert_eq!(said, Ok(want), "{name}");
        }
    }
}

/// What the rule says of `a` and `b`, which either outline first gives.
fn said(a: &Outline<f64>, b: &Outline<f64>) -> Result<Interiors, Unplaced> {
    let band = Band::linear(Tol::witness()).unwrap();
    let read = |x, y| interiors((x, y), |o, q| middle(o, q, band), |why| why, band);
    let (said, back) = (read(a, b), read(b, a));
    assert_eq!(said.is_ok(), back.is_ok(), "{said:?} and {back:?}");
    if said.is_ok() {
        assert_eq!(said, back);
    }
    said
}

/// **A corner that pokes into a disc by little more than the band meets it**:
/// its two edges cross the arc, decided, though the middle of every piece the
/// crossings cut is within the band of the other outline. Red where a crossing
/// with an arc is left to the pieces.
#[test]
fn a_crossing_with_an_arc_answers_though_no_piece_is_deep() {
    let eps = Tol::witness().eps();
    for by in [12.0, 15.0, 18.0] {
        let x = 0.5 - by * eps;
        let corner = traced(vec![
            Err([x, 0.0]),
            Err([x + 0.3, -0.3]),
            Err([x + 0.3, 0.3]),
        ]);
        let disc = disc([0.0; 2], 0.5, 1.0);
        assert_eq!(said(&disc, &corner), Ok(Interiors::Meet), "{by}");
    }
}

/// **Two crossings within the band of each other are told as no touch**: the
/// tip of an ellipse a hundredth of the band's zero in radius runs over a
/// block's side by twelve to thirty of it, and its two crossings there are one
/// place to the band. What they share is wider than the band along the
/// ellipse, so the pair refuses. Red where a meeting of a kind that is not
/// decided is read as a touch.
#[test]
fn a_meeting_of_no_decided_kind_refuses() {
    let eps = Tol::witness().eps();
    let block = traced(vec![
        Err([-1.0, -1.0]),
        Err([0.0, -1.0]),
        Err([0.0, 1.0]),
        Err([-1.0, 1.0]),
    ]);
    let band = Band::linear(Tol::witness()).unwrap();
    for by in [12.0, 20.0, 30.0] {
        let round = (0.0, 1.0, libm::sqrt(1e-3 * eps));
        let needle = arc([1.0 - by * eps, 0.0], round, (0.5, 0.5 + TAU), true);
        let needle = traced::<f64>(vec![Ok(needle)]);
        let met = meet(&needle.edge(0), &block.edge(1), band).unwrap();
        let open = |m: &crate::curve_pair::Meeting<f64>| {
            matches!(m.kind, crate::curve_pair::MeetingKind::Undecided)
        };
        assert!(
            met.points.len() == 1 && open(&met.points[0]),
            "the premise at {by}: {met:?}"
        );
        assert_eq!(said(&needle, &block), Err(Unplaced::InBand), "{by}");
    }
}

/// **A run whose end is in the band's gap refuses**: two arcs of one circle,
/// where one goes on past the other's end by three to eight of the band's
/// zero, or stops that much short. Which stretch they share is then not
/// told. Red where what a meeting leaves open beside a run is dropped.
#[test]
fn a_run_that_ends_in_the_bands_gap_refuses() {
    let eps = Tol::witness().eps();
    let band = Band::linear(Tol::witness()).unwrap();
    let sector = |span: (f64, f64), forward: bool| {
        let walk = round([0.0; 2], 0.5, span, forward);
        traced::<f64>(vec![
            Ok(walk.clone()),
            Err([walk.at(1.0).x, walk.at(1.0).y]),
        ])
    };
    let whole = sector((0.0, PI), true);
    for forward in [true, false] {
        for by in [-20.0, -8.0, -3.0, -0.5, 0.0, 0.5, 3.0, 8.0, 20.0] {
            let end = PI + 2.0 * by * eps;
            let part = sector((1.0, end), forward);
            let decided = !(1.0 < f64::abs(by) && f64::abs(by) < 10.0);
            let met = meet(&whole.edge(0), &part.edge(0), band);
            assert_eq!(met.is_ok(), decided, "{by}, {forward}: {met:?}");
        }
    }
}

/// **A face as small as the band is told to share nothing by no reading**: a
/// disc of twice the band's zero in radius, about a point of a round face's
/// rim. Each point of it is within the band of that rim, and it runs along no
/// edge there, so the rule says that it proves nothing. Red where such an
/// outline is read as one that shares an edge.
#[test]
fn a_disc_as_small_as_the_band_on_a_rim_proves_nothing() {
    let eps = Tol::witness().eps();
    let (small, wide) = (disc([0.0; 2], 2.0 * eps, 0.3), disc([0.0, 0.7], 0.7, 0.3));
    assert_eq!(said(&small, &wide), Ok(Interiors::Unproven));
}
