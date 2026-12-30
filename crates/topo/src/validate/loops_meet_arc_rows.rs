//! **Whether two loops meet, on loops with arcs** (`whether_loops_meet`,
//! `AtRestRead::LoopsMeet`): slots, stadiums, rounded outlines and whole
//! circles of several arcs, two loops and one loop against itself, a box
//! against its members and a refusal that is final against the parts of its
//! box. The straight ones are `loops_meet_rows`'.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/topo/src/validate.rs",
    "crates/topo/src/validate/loops_meet_arc_rows.rs",
    "crates/topo/src/edges_apart.rs",
    "crates/geom/src/curves/on_carrier.rs",
    "crates/geom-brep/src/curve_pair/span.rs",
    "crates/geom-core/src/k_stats.rs",
    "crates/geom-core/src/one_line.rs",
    "crates/geom-core/src/tolerance.rs",
];

use std::collections::BTreeMap;

use geom_core::k_stats::{Bracket, Recorded};
use geom_core::sym::with_session_rules;
use geom_core::{Band, Interval, ParamSymbol, Point3, Sign, Sym, SymBudget, SymRules, Tol, Vec3};
use test_utils::fuzz;

use super::*;
use crate::euler::{MefSite, MevSite};
use crate::test_support_fixtures::plant_disc_face;

type At = (f64, f64);
const fn k(at: f64) -> At {
    (at, 0.0)
}
const fn m(at: f64) -> At {
    (at, 1.0)
}

/// A piece of a loop; consecutive pieces are linked by a line unless `joined`.
#[derive(Clone, Copy, Debug)]
enum Piece {
    Pt(At, At),
    /// Centre, radius, angles (degrees; `to < from` turns clockwise), and
    /// whether its end is the next piece's start.
    Arc((At, At), At, f64, f64, bool),
}
use Piece::{Arc, Pt};

#[derive(Clone, Debug)]
enum Hole {
    Loop(Vec<Piece>),
    Disc((At, At), At),
    Lone(At, At),
}

type Lane = Sym<Interval>;
type Built<T> = (Body<T>, LoopKey, Option<LoopKey>);

/// An arc's carrier and span.
type Span<T> = (geom::Curve3<T>, T, T);

/// The corners of `pieces`, and the arc from corner `i` on, as drawn and
/// turned about, since an edge is minted either way along it.
type Drawn<T> = (Point3<T>, Option<[Span<T>; 2]>);

fn corners<T: Decide>(pieces: &[Piece], len: &dyn Fn(At) -> T) -> Vec<Drawn<T>> {
    let mut out = Vec::new();
    for p in pieces {
        match *p {
            Pt(x, y) => out.push((Point3::new(len(x), len(y), T::zero()), None)),
            Arc((x, y), r, from, to, joined) => {
                let sign = if to > from { 1.0 } else { -1.0 };
                let about = |sign: f64, (t0, t1): (f64, f64)| {
                    let circle = geom::Curve3::circle(
                        Point3::new(len(x), len(y), T::zero()),
                        Vec3::new(T::zero(), T::zero(), T::from_f64(sign)),
                        geom_core::Size::fixture(len(r)),
                        Vec3::new(T::one(), T::zero(), T::zero()),
                    );
                    let at = |degrees: f64| T::from_f64((sign * degrees).to_radians());
                    (circle, at(t0), at(t1))
                };
                let (ahead, back) = (about(sign, (from, to)), about(-sign, (to, from)));
                let (a, b) = (ahead.0.eval(ahead.1), ahead.0.eval(ahead.2));
                out.push((a, Some([ahead, back])));
                if !joined {
                    out.push((b, None));
                }
            }
        }
    }
    out
}

fn arc_on<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    edge: EdgeKey,
    (carrier, t0, t1): Span<T>,
    tol: Tol,
) -> Option<()> {
    let carrier = geom_brep::StatedCurve::new(carrier);
    let spec = geom_brep::EdgeCurveSpec::arc_of_circle(carrier, t0, t1)?;
    body.set_edge_curve(edge, spec, tol).ok().map(|_| ())
}

fn chain<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    lone: LoopKey,
    drawn: &[Drawn<T>],
    tol: Tol,
) -> Option<HalfEdgeKey> {
    let mut edges = Vec::new();
    let first = body
        .mev_line(MevSite::Lone { r#loop: lone }, drawn[1].0, tol)
        .ok()?;
    edges.push(first.edge);
    let mut last = first;
    for d in &drawn[2..] {
        let (he1, he2) = (last.he_minus, last.he_minus);
        last = body.mev_line(MevSite::Fan { he1, he2 }, d.0, tol).ok()?;
        edges.push(last.edge);
    }
    let closed = body
        .mef_chord(
            MefSite::Chords {
                he1: last.he_minus,
                he2: first.he_plus,
            },
            tol,
        )
        .ok()?;
    edges.push(closed.edge);
    for (&edge, d) in edges.iter().zip(drawn) {
        if let Some([ahead, back]) = d.1.clone() {
            arc_on(body, edge, ahead, tol).or_else(|| arc_on(body, edge, back, tol))?;
        }
    }
    Some(closed.he_plus)
}

fn build<T: Decide + crate::props::AtRestPolicy>(
    outline: &[Piece],
    hole: Option<&Hole>,
    s: T,
) -> Option<Built<T>> {
    let tol = Tol::witness();
    let len = |(at, speed): At| T::from_f64(at) + T::from_f64(speed) * s;
    let outer = corners(outline, &len);
    let mut body = Body::<T>::new();
    let seed = body.mvfs(outer[0].0, geom_brep::FaceSense::ALONG).ok()?;
    let at = chain(&mut body, seed.r#loop, &outer, tol)?;
    let outer_loop = body.get_half_edge(at).unwrap().parent_loop;
    let face = body.get_loop(outer_loop).unwrap().face;
    let plane = body.add_surface(geom::Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(T::zero(), T::zero(), T::zero()),
            Vec3::new(T::zero(), T::zero(), T::one()),
            Vec3::new(T::one(), T::zero(), T::zero()),
        ),
    });
    let mut held = Vec::new();
    for (_, f) in &mut body.faces {
        held.push(core::mem::replace(&mut f.surface, plane));
    }
    for old in held {
        body.surfaces.remove(old);
    }
    match hole {
        None => return Some((body, outer_loop, None)),
        Some(Hole::Disc((x, y), r)) => {
            let c = Point3::new(len(*x), len(*y), T::zero());
            plant_disc_face(&mut body, at, c, len(*r), tol);
        }
        Some(Hole::Lone(x, y)) => {
            let p = Point3::new(len(*x), len(*y), T::zero());
            let strut = body
                .mev_line(MevSite::Fan { he1: at, he2: at }, p, tol)
                .ok()?;
            body.kemr(strut.he_plus, strut.he_minus).ok()?;
        }
        Some(Hole::Loop(pieces)) => {
            let rim = corners(pieces, &len);
            let strut = body
                .mev_line(MevSite::Fan { he1: at, he2: at }, rim[0].0, tol)
                .ok()?;
            let kill = body.kemr(strut.he_plus, strut.he_minus).ok()?;
            chain(&mut body, kill.ring, &rim, tol)?;
        }
    }
    let f = body.get_face(face).unwrap();
    let (outer, ring) = (f.outer, f.rings[0]);
    Some((body, outer, Some(ring)))
}

fn z<T: Decide>() -> Option<Vec3<T>> {
    Some(Vec3::new(T::zero(), T::zero(), T::one()))
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn bracketed(read: impl FnOnce() -> RingOuterVerdict) -> (RingOuterVerdict, Recorded) {
    let bracket = Bracket::open();
    let got = read();
    (got, bracket.finish())
}

/// What the door says of the outline and its hole, and what it leaves.
fn two<T: geom::StoresFoot>((body, outer, ring): &Built<T>) -> (RingOuterVerdict, Recorded) {
    let ring = ring.unwrap();
    bracketed(|| ring_outer_contact_about_as(body, *outer, ring, z(), band()))
}

/// What it says of the outline against itself.
fn own<T: geom_brep::ScalarLanes + geom::StoresFoot>(b: &Built<T>) -> (RingOuterVerdict, Recorded) {
    use crate::edges_apart::{HowEdgesMeet, Met, edges_stand_apart};
    let (body, outer, _) = b;
    let face = body.get_loop(*outer).unwrap().face;
    let edges = body.edges().map(|(edge, _)| edge).collect();
    bracketed(
        || match edges_stand_apart(body, [face], (&edges, &[].into()), band()) {
            Ok(()) => RingOuterVerdict::Disjoint,
            Err(found) => match found.how {
                HowEdgesMeet::Meet(Met::Two([ring_edge, outer_edge])) => {
                    RingOuterVerdict::Contact(RingContact::EdgesMeet {
                        ring_edge,
                        outer_edge,
                    })
                }
                HowEdgesMeet::Undecided(source) => RingOuterVerdict::Escalated(source),
                HowEdgesMeet::Unread(_, why) => RingOuterVerdict::Unread(why),
                itself => panic!("an outline of arcs and lines meets itself: {itself:?}"),
            },
        },
    )
}

fn boxed<R>(half: f64, work: impl FnOnce(Lane) -> R) -> R {
    over(-half, half, work)
}

fn over<R>(lo: f64, hi: f64, work: impl FnOnce(Lane) -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session_rules(budget, SymRules::shipped(), || {
        let s = ParamSymbol::new(test_utils::symbol_id("s"));
        work(Lane::param(s, Interval::from_bounds(lo, hi)))
    })
    .0
}

fn word(v: &RingOuterVerdict) -> &'static str {
    match v {
        RingOuterVerdict::Disjoint => "apart",
        RingOuterVerdict::Contact(_) => "met",
        RingOuterVerdict::Escalated(_) => "undecided",
        RingOuterVerdict::Unread(_) => "unread",
    }
}

fn speed(rng: &mut fuzz::Rng) -> f64 {
    [0.0, 0.0, 1.0, -1.0][rng.below(4)]
}

fn off(rng: &mut fuzz::Rng, eps: f64) -> f64 {
    [0.0, 0.5, 1.0, 5.0, 9.5, 10.0, 11.0, 30.0, 100.0][rng.below(9)]
        * eps
        * [1.0, -1.0][rng.below(2)]
}

/// An orthogonal polygon, corners `p`, with some rounded at `radius`, some
/// with a jog of a few bands beside them.
fn round(rng: &mut fuzz::Rng, p: &[(At, At)], radius: f64, eps: f64, plain: bool) -> Vec<Piece> {
    let n = p.len();
    let mut out = Vec::new();
    for i in 0..n {
        let ((px, py), (cx, cy), (nx, ny)) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
        let unit = |dx: f64, dy: f64| {
            let l = dx.hypot(dy);
            (dx / l, dy / l)
        };
        let u = unit(cx.0 - px.0, cy.0 - py.0);
        let v = unit(nx.0 - cx.0, ny.0 - cy.0);
        let square = (u.0 * v.0 + u.1 * v.1).abs() < 1e-9 && (u.0 * u.1).abs() < 1e-9;
        let pick = if plain { 9 } else { rng.below(5) };
        if square && pick < 3 {
            let c = (
                (cx.0 + radius * (v.0 - u.0), cx.1),
                (cy.0 + radius * (v.1 - u.1), cy.1),
            );
            let from = (-v.1).atan2(-v.0).to_degrees().round();
            let turn = if u.0 * v.1 - u.1 * v.0 > 0.0 {
                90.0
            } else {
                -90.0
            };
            out.push(Arc(c, k(radius), from, from + turn, false));
        } else if square && pick == 3 && rng.below(3) == 0 {
            // A chamfer of a few bands: a short edge.
            let d = [2.0, 8.0, 12.0, 25.0, 60.0][rng.below(5)] * eps;
            out.push(Pt((cx.0 - d * u.0, cx.1), (cy.0 - d * u.1, cy.1)));
            out.push(Pt((cx.0 + d * v.0, cx.1), (cy.0 + d * v.1, cy.1)));
        } else {
            out.push(Pt(cx, cy));
        }
    }
    out
}

/// A slot along x or y from its two centres.
fn slot(c0: (At, At), long: f64, r: f64, upright: bool, quarter: bool) -> Vec<Piece> {
    let (dx, dy, a) = if upright {
        (0.0, long, 0.0)
    } else {
        (long, 0.0, -90.0)
    };
    let c1 = ((c0.0.0 + dx, c0.0.1), (c0.1.0 + dy, c0.1.1));
    if quarter {
        return vec![
            Arc(c1, k(r), a, a + 90.0, true),
            Arc(c1, k(r), a + 90.0, a + 180.0, false),
            Arc(c0, k(r), a + 180.0, a + 270.0, true),
            Arc(c0, k(r), a + 270.0, a + 360.0, false),
        ];
    }
    vec![
        Arc(c1, k(r), a, a + 180.0, false),
        Arc(c0, k(r), a + 180.0, a + 360.0, false),
    ]
}

fn outline(rng: &mut fuzz::Rng, eps: f64, close: bool) -> (Vec<Piece>, Vec<(At, At)>, f64, f64) {
    let (w, h) = (rng.range(2.0, 5.0), rng.range(2.0, 5.0));
    let (a, b) = (rng.range(0.4, 0.9) * w, rng.range(0.3, 0.9) * h);
    let (va, vb) = (speed(rng), speed(rng));
    if rng.below(6) == 0 && !close {
        // A stadium, or one circle of three arcs.
        let r = rng.range(1.0, 2.0);
        let c = (k(r), (r, vb));
        let feats = vec![
            (k(0.0), c.1),
            (k(2.0 * r), c.1),
            (c.0, (0.0, vb)),
            (c.0, (2.0 * r, vb)),
        ];
        if rng.below(2) == 0 {
            let long = rng.range(0.5, 2.0);
            let q = rng.below(2) == 0;
            let mut feats = feats;
            feats.push((k(long + 2.0 * r), c.1));
            return (slot(c, long, r, false, q), feats, long + 2.0 * r, 2.0 * r);
        }
        let pieces = vec![
            Arc(c, k(r), 0.0, 130.0, true),
            Arc(c, k(r), 130.0, 230.0, true),
            Arc(c, k(r), 230.0, 360.0, true),
        ];
        return (pieces, feats, 2.0 * r, 2.0 * r);
    }
    let c = a * rng.range(0.2, 0.6);
    let (b, vb) = if close {
        // The notch's floor comes near the far side, or through it.
        (off(rng, eps) + [0.0, 0.3][rng.below(2)], vb)
    } else {
        (b, vb)
    };
    let p: Vec<(At, At)> = if rng.below(2) == 0 && !close {
        vec![
            (k(0.0), k(0.0)),
            (k(w), k(0.0)),
            (k(w), (b, vb)),
            ((a, va), (b, vb)),
            ((a, va), k(h)),
            (k(0.0), k(h)),
        ]
    } else {
        vec![
            (k(0.0), k(0.0)),
            (k(w), k(0.0)),
            (k(w), k(h)),
            ((a, va), k(h)),
            ((a, va), (b, vb)),
            ((c, va), (b, vb)),
            ((c, va), k(h)),
            (k(0.0), k(h)),
        ]
    };
    let radius = rng.range(0.02, 0.12);
    (round(rng, &p, radius, eps, false), p, w, h)
}

/// A hole beside an outline: about level with one of its corners.
fn hole(rng: &mut fuzz::Rng, feats: &[(At, At)], w: f64, h: f64, eps: f64) -> Hole {
    let near = |rng: &mut fuzz::Rng, x: bool, over: f64| -> At {
        let (cx, cy) = feats[rng.below(feats.len())];
        let (at, v) = if x { cx } else { cy };
        match rng.below(4) {
            0 => (rng.range(0.0, over), speed(rng)),
            1 | 2 => (at + off(rng, eps), v),
            _ => (at + off(rng, eps), speed(rng)),
        }
    };
    let r = rng.log_uniform(0.03, 0.8);
    let edge = near(rng, true, w);
    let level = near(rng, false, h);
    let (sx, sy) = (
        [-1.0, 0.0, 1.0][rng.below(3)],
        [-1.0, 0.0, 1.0][rng.below(3)],
    );
    let c = ((edge.0 + sx * r, edge.1), (level.0 + sy * r, level.1));
    match rng.below(6) {
        0 => Hole::Disc(c, k(r)),
        1 | 2 => {
            let (long, up, q) = (
                rng.range(0.05, 1.0) * [1.0, 1.0][rng.below(2)],
                rng.below(2) == 0,
                rng.below(2) == 0,
            );
            Hole::Loop(slot(c, long, r, up, q))
        }
        3 | 4 => {
            let (x0, y0) = (edge, level);
            let (x1, y1) = (
                (x0.0 + rng.range(0.3, 1.5), x0.1),
                (y0.0 + rng.range(0.3, 1.5), y0.1),
            );
            let p = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
            let radius = rng.range(0.02, 0.14);
            Hole::Loop(round(rng, &p, radius, eps, false))
        }
        _ => Hole::Lone(edge, level),
    }
}

/// A whole circle about `c` of `n` equal arcs, the first from `from` degrees.
fn cut_circle(c: (At, At), r: At, n: u32, from: f64) -> Vec<Piece> {
    let step = 360.0 / f64::from(n);
    (0..n)
        .map(|i| from + step * f64::from(i))
        .map(|a| Arc(c, r, a, a + step, true))
        .collect()
}

/// Holds a box's answer to its members', with nothing left open beside it, and
/// a final refusal to its members and its quarters: `None` where the box is not
/// built. An answer beside something open would certify no leaf, and would be
/// no fault; none is drawn (0 of 1,110 answers in a draw of 2,000), so one here
/// is a reading that an arm goes past and does not drop.
fn holds_over(
    half: f64,
    named: &str,
    over_box: impl Fn(Lane) -> Option<(RingOuterVerdict, Recorded)>,
    at: impl Fn(f64) -> Option<(RingOuterVerdict, Recorded)>,
) -> Option<&'static str> {
    let (said, record) = boxed(half, &over_box)?;
    let answers = |v: &RingOuterVerdict| matches!(word(v), "apart" | "met");
    let last = matches!(&said, RingOuterVerdict::Escalated(e) if e.terminal_sliver);
    assert!(
        !answers(&said) || record.escalations.is_empty(),
        "{named} over ±{half:e} says {said:?} beside {record:?} — {}",
        fuzz::replay()
    );
    for i in -4..=4 {
        let s = half * f64::from(i) / 4.0;
        let Some((own, left)) = at(s) else { continue };
        let alike = word(&own) == word(&said) && left.verdicts == record.verdicts;
        let holds = match word(&said) {
            "apart" => alike,
            "met" => alike || !answers(&own),
            _ => !last || !answers(&own),
        };
        assert!(
            holds,
            "{named} over ±{half:e} says {said:?} {record:?}, and at {s:e} {own:?} — {}",
            fuzz::replay()
        );
    }
    if last {
        for i in 0..4 {
            let lo = -half + half * 0.5 * f64::from(i);
            let part = over(lo, lo + half * 0.5, &over_box);
            assert!(
                part.as_ref().is_none_or(|(part, _)| !answers(part)),
                "{named} over ±{half:e} is refused for good, and a quarter says {part:?} — {}",
                fuzz::replay()
            );
        }
    }
    Some(word(&said))
}

/// **A box answers an outline and its hole as every member does**, both drawn
/// with arcs, short edges and corners about a band from level.
#[test]
fn a_box_answers_an_outline_and_a_hole_with_arcs_as_every_member_does() {
    let eps = band().zero();
    let mut rng = fuzz::start("loops-meet-arcs");
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for _ in 0..fuzz::scaled(100) {
        let (out, feats, w, h) = outline(&mut rng, eps, false);
        let hole = hole(&mut rng, &feats, w, h, eps);
        let half = [0.2 * eps, 3.0 * eps, 100.0 * eps, 1e-6, 1e-3][rng.below(5)];
        let said = holds_over(
            half,
            &format!("{out:?} {hole:?}"),
            |s| build(&out, Some(&hole), s).map(|b| two(&b)),
            |s| build(&out, Some(&hole), s).map(|b| two(&b)),
        );
        *seen.entry(said.unwrap_or("not built")).or_default() += 1;
    }
    eprintln!("loops-meet-arcs: {seen:?}");
}

/// **The same of one loop against itself** ([`crate::edges_apart`]), most drawn
/// with a notch whose floor comes near the far side or through it.
#[test]
fn a_box_answers_a_loop_against_itself_as_every_member_does() {
    let eps = band().zero();
    let mut rng = fuzz::start("loop-meets-itself");
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for _ in 0..fuzz::scaled(100) {
        let close = rng.below(4) != 0;
        let (out, ..) = outline(&mut rng, eps, close);
        let half = [0.2 * eps, 3.0 * eps, 100.0 * eps, 1e-6, 1e-3][rng.below(5)];
        let said = holds_over(
            half,
            &format!("{out:?}"),
            |s| build(&out, None, s).map(|b| own(&b)),
            |s| build(&out, None, s).map(|b| own(&b)),
        );
        *seen.entry(said.unwrap_or("not built")).or_default() += 1;
    }
    eprintln!("loop-meets-itself: {seen:?}");
}

/// **Two whole circles of two to four arcs each meet where their closed form
/// says**: drawn apart, touching from outside and inside, crossing and about
/// one centre, by gaps from nothing to a millimetre, with a seam at the place
/// where they are nearest, or a few bands off it. A pair read apart stands more
/// than the zero apart, one read as meeting does not, and one past the band
/// apart is read so.
#[test]
fn two_circles_of_arcs_meet_where_their_closed_form_says() {
    let eps = band().zero();
    let mut rng = fuzz::start("cut-circles");
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for _ in 0..fuzz::scaled(400) {
        let big = rng.range(0.5, 3.0);
        let small = (rng.range(0.1, 1.2) * big).min(big);
        let gap = [
            0.0,
            0.5,
            0.9,
            1.1,
            3.0,
            9.0,
            10.1,
            11.0,
            30.0,
            1e3,
            1e-3 / eps,
        ][rng.below(11)]
            * eps
            * [1.0, -1.0][rng.below(2)];
        let (d, small) = match rng.below(4) {
            0 => (big + small + gap, small),
            1 => (((big - small).abs() + gap).abs(), small),
            2 => ([0.0, 0.3, 0.9, 3.0, 11.0][rng.below(5)] * eps, big + gap),
            _ => (rng.range((big - small).abs(), big + small), small),
        };
        let way = rng.range(0.0, 360.0);
        let (y, x) = way.to_radians().sin_cos();
        let mut seam = |r: f64| {
            let off = [0.0, 0.5, 3.0, 9.0, 11.0, 100.0, 1e5][rng.below(7)]
                * eps
                * [1.0, -1.0][rng.below(2)];
            match rng.below(3) {
                0 => rng.range(0.0, 360.0),
                side => way + 180.0 * [0.0, 1.0][side - 1] + (off / r).to_degrees(),
            }
        };
        let (from, to) = (seam(big), seam(small));
        let mut arcs = || [2, 3, 4][rng.below(3)];
        let (n, m) = (arcs(), arcs());
        let one = cut_circle((k(0.0), k(0.0)), k(big), n, from);
        let other = cut_circle((k(d * x), k(d * y)), k(small), m, to);
        let (out, hole) = if rng.below(2) == 0 {
            (one, other)
        } else {
            (other, one)
        };
        let Some(built) = build(&out, Some(&Hole::Loop(hole)), 0.0) else {
            *seen.entry("not built").or_default() += 1;
            continue;
        };
        let (said, _) = two::<f64>(&built);
        let apart = (d - (big + small)).max((big - small).abs() - d);
        let holds = match word(&said) {
            "apart" => apart > 0.99 * eps,
            "met" => apart < 1.01 * eps,
            _ => apart < 10.01 * eps,
        };
        assert!(
            holds,
            "radii {big} and {small}, {d} between the centres, {} zeros apart, seams {from} and \
             {to} of {n} and {m} arcs: {said:?} — {}",
            apart / eps,
            fuzz::replay()
        );
        *seen.entry(word(&said)).or_default() += 1;
    }
    eprintln!("cut-circles: {seen:?}");
}

/// **Two whole circles about one centre are told by their radii**, whatever
/// their seams: on each other where the radii are within the zero, refused
/// where they are in band, and one inside the other past it; and so over a box
/// of the one's radius. Arm 4 cannot say it, since two circles read as one have
/// no point to meet at, and calls them apart: a vertex of the one on the other
/// or an edge along the other says so first (arms 2 and 3).
///
/// Red with both of those silent on an arc.
#[test]
fn two_circles_about_one_centre_are_told_by_their_radii() {
    let eps = band().zero();
    for (off, want) in [
        (0.0, "met"),
        (0.5, "met"),
        (3.0, "undecided"),
        (9.0, "undecided"),
        (11.0, "apart"),
    ] {
        for turn in [0.0, 30.0] {
            for inside in [true, false] {
                let c = (k(0.0), k(0.0));
                let sizes = [k(1.0), m(1.0 - off * eps)];
                let [out, hole] = if inside { sizes } else { [sizes[1], sizes[0]] };
                let out = cut_circle(c, out, 2, 0.0);
                let hole = Hole::Loop(cut_circle(c, hole, 3, turn));
                let named = format!("{off} zeros between the radii, turned {turn}");
                let (at, _) = two(&build::<f64>(&out, Some(&hole), 0.0).unwrap());
                assert_eq!(word(&at), want, "{named}");
                let half = 0.1 * eps;
                let read = |s| build(&out, Some(&hole), s).map(|b| two(&b));
                let (said, _) = boxed(half, read).unwrap();
                assert_eq!(word(&said), want, "{named} over ±{half:e}");
            }
        }
    }
}

/// **An outline whose arcs lie on one circle at some members, with a round
/// hole about ten zeros inside it.** Two quarter arcs lie on one circle and a
/// half on another of its radius, whose centre stands 0.9 to 1.1 zeros off. The
/// hole is read against each arc's own circle, so whether the outline is one
/// circle is not asked, and every member answers as the box does.
///
/// Red with two loops that read as whole circles read by their first arcs'
/// circles: a member that reads one circle then refuses the hole as in band.
#[test]
fn an_outline_of_one_circle_at_some_members_is_read_arc_by_arc() {
    let eps = band().zero();
    let turn = (0.5 * eps).to_degrees();
    for (gap, sag, right) in [10.2, 10.5, 10.8]
        .into_iter()
        .flat_map(|gap| [-1.0, 1.0].map(|sag| (gap, sag)))
        .flat_map(|(gap, sag)| [true, false].map(|right| (gap, sag, right)))
    {
        let c = (k(0.0), k(0.0));
        let c2 = ((sag * eps, sag), k(0.0));
        let out = [
            Arc(c, k(2.0), 90.0, 180.0, true),
            Arc(c, k(2.0), 180.0, 270.0, true),
            Arc(c2, k(2.0), -90.0 - sag * turn, 90.0 + sag * turn, true),
        ];
        let r = 0.5;
        let wall = if right { 2.0 + sag * eps } else { 2.0 };
        let x = wall - gap * eps - r;
        let hole = Hole::Disc((k(if right { x } else { -x }), k(0.0)), k(r));
        let said = holds_over(
            0.1 * eps,
            &format!("gap {gap} sag {sag} right {right}"),
            |s| build(&out, Some(&hole), s).map(|b| two(&b)),
            |s| build(&out, Some(&hole), s).map(|b| two(&b)),
        );
        assert!(
            matches!(said, Some("apart" | "undecided")),
            "gap {gap} sag {sag} right {right}: {said:?}"
        );
    }
}

/// **One loop against itself is one question too** ([`crate::edges_apart`]):
/// apart, with a corner rounded or not, and met where a notch runs through
/// the far side.
///
/// Red with the pairs' readings left on the record.
#[test]
fn a_loop_against_itself_leaves_one_answer() {
    let plain = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)].map(|(x, y)| Pt(k(x), k(y)));
    let mut rounded = plain.to_vec();
    rounded[2] = Arc((k(1.7), k(0.7)), k(0.3), 0.0, 90.0, false);
    let through = [
        (0.0, 0.0),
        (2.0, 0.0),
        (2.0, 1.0),
        (1.5, 1.0),
        (1.5, -0.5),
        (0.5, -0.5),
        (0.5, 1.0),
        (0.0, 1.0),
    ]
    .map(|(x, y)| Pt(k(x), k(y)));
    let said = |built: &Built<f64>| {
        let (said, record) = own(built);
        let of = |v: &geom_core::k_stats::Verdict| (v.predicate, v.sign);
        (
            word(&said),
            record.verdicts.iter().map(of).collect::<Vec<_>>(),
        )
    };
    let asked = |sign| vec![(AtRestRead::LoopsMeet.erased(), sign)];
    for (out, want) in [
        (&plain[..], ("apart", asked(Sign::Negative))),
        (&rounded, ("apart", asked(Sign::Negative))),
        (&through, ("met", asked(Sign::Positive))),
    ] {
        assert_eq!(said(&build(out, None, 0.0).unwrap()), want, "{out:?}");
    }
}

/// **A slot whose round end draws level with a wall is apart over a
/// millimetre**, each end of one arc or of two.
#[test]
fn a_slot_level_with_a_wall_is_apart_over_a_millimetre() {
    let l = [
        (0.0, 0.0),
        (5.0, 0.0),
        (5.0, 2.0),
        (4.0, 2.0),
        (4.0, 3.0),
        (0.0, 3.0),
    ]
    .map(|(x, y)| Pt(k(x), k(y)));
    for quarter in [false, true] {
        let hole = Hole::Loop(slot((m(2.6), k(1.0)), 1.0, 0.4, false, quarter));
        let read = |s| build(&l, Some(&hole), s).map(|b| two(&b));
        let said = holds_over(1e-3, "slot", read, |s| {
            build(&l, Some(&hole), s).map(|b| two(&b))
        });
        assert_eq!(said, Some("apart"));
    }
}
