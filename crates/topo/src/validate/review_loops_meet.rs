//! Review probes of the question `AtRestRead::LoopsMeet`: arcs, slots, short
//! edges, near-cocircular arcs and one loop against itself, box against
//! members, and the door against its arms run on the open record (main's door).
//!
//! `rv_one_circle_undecided` is RED on the reviewed head, and is the finding:
//! a box reads two loops apart where members refuse. Mutants of the arms and
//! of the door are behind `RV_MUTANT` (`rv` in `validate.rs`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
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

/// The corners of `pieces`, and the arc from corner `i` on, as a carrier and
/// its span.
type Drawn<T> = (Point3<T>, Option<(geom::Curve3<T>, T, T)>);
fn corners<T: Decide>(pieces: &[Piece], len: &dyn Fn(At) -> T) -> Vec<Drawn<T>> {
    let mut out = Vec::new();
    for p in pieces {
        match *p {
            Pt(x, y) => out.push((Point3::new(len(x), len(y), T::zero()), None)),
            Arc((x, y), r, from, to, joined) => {
                let z = if to > from {
                    T::one()
                } else {
                    T::zero() - T::one()
                };
                let sign = if to > from { 1.0 } else { -1.0 };
                let circle = geom::Curve3::circle(
                    Point3::new(len(x), len(y), T::zero()),
                    Vec3::new(T::zero(), T::zero(), z),
                    geom_core::Size::fixture(len(r)),
                    Vec3::new(T::one(), T::zero(), T::zero()),
                );
                let (t0, t1) = (
                    T::from_f64((sign * from).to_radians()),
                    T::from_f64((sign * to).to_radians()),
                );
                let (a, b) = (circle.eval(t0), circle.eval(t1));
                out.push((a, Some((circle, t0, t1))));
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
    (carrier, t0, t1): (geom::Curve3<T>, T, T),
    tol: Tol,
) -> Option<()> {
    let spec =
        geom_brep::EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(carrier), t0, t1)?;
    body.set_edge_curve(edge, spec, tol).ok().map(|_| ())
}

fn backward<T: Decide>((carrier, t0, t1): (geom::Curve3<T>, T, T)) -> (geom::Curve3<T>, T, T) {
    let geom::Curve3::Circle(c) = &carrier else {
        unreachable!()
    };
    #[allow(clippy::disallowed_methods)]
    let centre = c.frame().origin();
    let turned = geom::Curve3::circle(
        centre,
        c.axis() * (T::zero() - T::one()),
        geom_core::Size::fixture(c.radius()),
        Vec3::new(T::one(), T::zero(), T::zero()),
    );
    (turned, T::zero() - t1, T::zero() - t0)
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
        if let Some(arc) = d.1.clone() {
            arc_on(body, edge, arc.clone(), tol)
                .or_else(|| arc_on(body, edge, backward(arc), tol))?;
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

/// This PR's door, and main's: its body, on the open record.
fn both<T: geom::StoresFoot>(b: &Built<T>) -> [(RingOuterVerdict, Recorded); 2] {
    let (body, outer, ring) = b;
    let ring = ring.unwrap();
    let head = bracketed(|| ring_outer_contact_about_as(body, *outer, ring, z(), band()));
    let main = bracketed(|| {
        let rv = body.loop_vertices(ring).unwrap();
        let oc = loop_cycle_of(body, *outer).unwrap();
        let rc = loop_cycle_of(body, ring).unwrap_or_default();
        let ov = body.loop_vertices(*outer).unwrap_or_default();
        strokes_contact(body, (&rv, &rc), (&ov, &oc), band())
            .unwrap_or_else(|| ring_outer_meeting(body, *outer, ring, z(), &rc, &oc, band()))
    });
    [head, main]
}

fn own<T: geom::StoresFoot>(b: &Built<T>) -> (RingOuterVerdict, Recorded) {
    bracketed(|| loop_own_contact(&b.0, b.1, &|_| true, band()))
}

fn boxed<R>(half: f64, work: impl FnOnce(Lane) -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session_rules(budget, SymRules::shipped(), || {
        let s = ParamSymbol::new(test_utils::symbol_id("s"));
        work(Lane::param(s, Interval::from_bounds(-half, half)))
    })
    .0
}

fn sub<R>(lo: f64, hi: f64, work: impl FnOnce(Lane) -> R) -> R {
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

/// A box against its members, and the door against main's, on shapes that the
/// author's search does not draw.
#[test]
fn rv_hunt_two_loops() {
    let eps = band().zero();
    let mut rng = fuzz::start("rv-loops");
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let mut bad = Vec::new();
    for draw in 0..fuzz::scaled(150) {
        let (out, feats, w, h) = outline(&mut rng, eps, false);
        let hole = hole(&mut rng, &feats, w, h, eps);
        let half = [0.2 * eps, 3.0 * eps, 100.0 * eps, 1e-6, 1e-3][rng.below(5)];
        let Some([(said, rec), (msaid, mrec)]) =
            boxed(half, |s| build(&out, Some(&hole), s).map(|b| both(&b)))
        else {
            *seen.entry("box not built".into()).or_default() += 1;
            continue;
        };
        let mut note = |w: String| *seen.entry(w).or_default() += 1;
        note(format!("box {}", word(&said)));
        if word(&said) != word(&msaid) {
            bad.push(format!("{draw}: main {msaid:?} head {said:?}"));
        }
        let answered = matches!(word(&said), "apart" | "met");
        if answered && !rec.escalations.is_empty() {
            bad.push(format!("{draw}: an answer beside {rec:?}"));
        }
        if answered && !mrec.escalations.is_empty() {
            note(format!("main left undecided beside {}", word(&said)));
        }
        if word(&said) == "apart" {
            let clear = rec.verdicts.iter().map(|v| v.sign).collect::<Vec<_>>();
            note(format!("apart {clear:?}"));
        }
        let fin =
            |v: &RingOuterVerdict| matches!(v, RingOuterVerdict::Escalated(e) if e.terminal_sliver);
        for i in -4..=4 {
            let s = half * f64::from(i) / 4.0;
            let Some([(own, left), (mown, _)]) = build(&out, Some(&hole), s).map(|b| both(&b))
            else {
                note("member not built".into());
                continue;
            };
            if word(&own) != word(&mown) {
                bad.push(format!("{draw}: at {s:e} main {mown:?} head {own:?}"));
            }
            let ok = match word(&said) {
                "apart" => word(&own) == "apart" && left.verdicts == rec.verdicts,
                "met" => {
                    if word(&own) != "met" {
                        note("met box, member refuses".into());
                    }
                    word(&own) != "apart" && (word(&own) != "met" || left.verdicts == rec.verdicts)
                }
                _ => !fin(&said) || !matches!(word(&own), "apart" | "met"),
            };
            if !ok {
                bad.push(format!(
                    "{draw}: {out:?} {hole:?} ±{half:e} box {said:?} member {s:e} {own:?}"
                ));
            }
        }
        if fin(&said) {
            note("box final".into());
            for i in 0..4 {
                let lo = -half + half * 0.5 * f64::from(i);
                let piece = sub(lo, lo + half * 0.5, |s| {
                    build(&out, Some(&hole), s).map(|b| both(&b))
                });
                if let Some([(p, _), _]) = piece
                    && matches!(word(&p), "apart" | "met")
                {
                    bad.push(format!("{draw}: final, and a quarter says {p:?}: {hole:?}"));
                }
            }
        }
    }
    eprintln!("RV two loops {seen:#?}");
    for b in bad.iter().take(12) {
        eprintln!("BAD {b}");
    }
    assert!(bad.is_empty(), "{} bad — {}", bad.len(), fuzz::replay());
}

/// The same of one loop against itself.
#[test]
fn rv_hunt_own_loop() {
    let eps = band().zero();
    let mut rng = fuzz::start("rv-own");
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let mut bad = Vec::new();
    for draw in 0..fuzz::scaled(150) {
        let close = rng.below(4) != 0;
        let (out, ..) = outline(&mut rng, eps, close);
        let half = [0.2 * eps, 3.0 * eps, 100.0 * eps, 1e-6, 1e-3][rng.below(5)];
        let Some((said, rec)) = boxed(half, |s| build(&out, None, s).map(|b| own(&b))) else {
            *seen.entry("box not built".into()).or_default() += 1;
            continue;
        };
        let mut note = |w: String| *seen.entry(w).or_default() += 1;
        note(format!("box {}", word(&said)));
        let answered = matches!(word(&said), "apart" | "met");
        if answered && (!rec.escalations.is_empty() || rec.verdicts.len() != 1) {
            bad.push(format!("{draw}: an answer beside {rec:?}"));
        }
        if word(&said) == "apart" {
            note(format!("apart {:?}", rec.verdicts[0].sign));
        }
        for i in -4..=4 {
            let s = half * f64::from(i) / 4.0;
            let Some((mine, left)) = build(&out, None, s).map(|b| own(&b)) else {
                note("member not built".into());
                continue;
            };
            let ok = match word(&said) {
                "apart" => word(&mine) == "apart" && left.verdicts == rec.verdicts,
                "met" => word(&mine) != "apart",
                _ => {
                    let fin = matches!(&said, RingOuterVerdict::Escalated(e) if e.terminal_sliver);
                    !fin || !matches!(word(&mine), "apart" | "met")
                }
            };
            if !ok {
                bad.push(format!(
                    "{draw}: {out:?} ±{half:e} box {said:?} member {s:e} {mine:?}"
                ));
            }
        }
    }
    eprintln!("RV own loop {seen:#?}");
    for b in bad.iter().take(12) {
        eprintln!("BAD {b}");
    }
    assert!(bad.is_empty(), "{} bad — {}", bad.len(), fuzz::replay());
}

/// **An outline of three arcs, one a zero off the others' circle, and a round
/// hole about ten zeros inside it.** Whether the outline is one circle picks
/// arm 4 or arm 5 (`loop_circle(..).ok()`), is undecided over the box, and is
/// dropped there. Prints every verdict; asserts the claim.
#[test]
fn rv_one_circle_undecided() {
    let eps = band().zero();
    let mut broke = Vec::new();
    let turn = (0.5 * eps).to_degrees();
    for gap in [10.2, 10.5, 10.8] {
        for sag in [-1.0, 1.0] {
            for right in [true, false] {
                // Two quarter arcs on one circle, and a half on one of the same
                // radius whose centre stands `0.9 to 1.1` zeros off, its ends
                // turned to the first's.
                let c = (k(0.0), k(0.0));
                let c2 = ((sag * eps, sag), k(0.0));
                let out = vec![
                    Arc(c, k(2.0), 90.0, 180.0, true),
                    Arc(c, k(2.0), 180.0, 270.0, true),
                    Arc(c2, k(2.0), -90.0 - sag * turn, 90.0 + sag * turn, true),
                ];
                let r = 0.5;
                let wall = if right { 2.0 + sag * eps } else { 2.0 };
                let x = wall - gap * eps - r;
                let hole = Hole::Disc((k(if right { x } else { -x }), k(0.0)), k(r));
                let half = 0.1 * eps;
                let named = format!("gap {gap} sag {sag} right {right}");
                let Some([(said, rec), (msaid, mrec)]) =
                    boxed(half, |s| build(&out, Some(&hole), s).map(|b| both(&b)))
                else {
                    eprintln!("RV circle {named}: box not built");
                    continue;
                };
                eprintln!(
                    "RV circle {named}: box {} left {}; main {} left {:?}",
                    word(&said),
                    rec.escalations.len(),
                    word(&msaid),
                    mrec.escalations
                        .iter()
                        .map(|e| e.source.predicate)
                        .collect::<Vec<_>>()
                );
                for i in -4..=4 {
                    let s = half * f64::from(i) / 4.0;
                    match build(&out, Some(&hole), s).map(|b| both(&b)) {
                        None => eprintln!("   member {s:e} not built"),
                        Some([(own, _), _]) => {
                            eprintln!("   member {s:e}: {own:?}");
                            if word(&said) == "apart" && word(&own) != "apart" {
                                broke.push((named.clone(), i));
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(broke.is_empty(), "box apart, member not: {broke:?}");
}

/// **Two rounded edges of one loop that share no corner, and a pair that does**:
/// what the record says of a loop with an arc in it, and with none.
#[test]
fn rv_own_loop_answers() {
    let square = |r: f64| {
        let p = [
            (k(0.0), k(0.0)),
            (k(2.0), k(0.0)),
            (k(2.0), k(1.0)),
            (k(0.0), k(1.0)),
        ];
        if r == 0.0 {
            p.map(|(x, y)| Pt(x, y)).to_vec()
        } else {
            vec![
                Pt(p[0].0, p[0].1),
                Pt(p[1].0, p[1].1),
                Arc((k(2.0 - r), k(1.0 - r)), k(r), 0.0, 90.0, false),
                Pt(p[3].0, p[3].1),
            ]
        }
    };
    let said = |out: &[Piece]| {
        let (v, rec) = own(&build::<f64>(out, None, 0.0).unwrap());
        (
            word(&v),
            rec.verdicts.iter().map(|v| v.sign).collect::<Vec<_>>(),
        )
    };
    assert_eq!(said(&square(0.0)), ("apart", vec![Sign::Negative]));
    assert_eq!(said(&square(0.3)), ("apart", vec![Sign::Zero]));
    // With no plane to read it in, nothing is asked.
    let (mut body, outer, _) = build::<f64>(&square(0.0), None, 0.0).unwrap();
    let face = body.get_loop(outer).unwrap().face;
    let wall = body.add_surface(
        crate::test_support_fixtures::CylFrame::canonical(1.0).surface(Tol::witness()),
    );
    body.faces.get_mut(face).unwrap().surface = wall;
    let (v, rec) = own(&(body, outer, None));
    eprintln!("RV own loop off a plane: {} {:?}", word(&v), rec.verdicts);
}

/// The author's slot, a round end level with a wall, box and members.
#[test]
fn rv_slot_level_with_a_wall() {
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
        let [(said, rec), (_, main)] =
            boxed(1e-3, |s| build(&l, Some(&hole), s).map(|b| both(&b))).unwrap();
        eprintln!(
            "RV slot {said:?} {:?}; main left {}",
            rec.verdicts,
            main.escalations.len()
        );
        assert_eq!(word(&said), "apart");
        assert_eq!(rec.verdicts.len(), 1);
        assert_eq!(rec.verdicts[0].sign, Sign::Negative);
    }
}

/// A whole circle about `c` of `n` arcs, the first from `from` degrees on.
fn cut_circle(c: (At, At), r: At, n: usize, from: f64) -> Vec<Piece> {
    let step = 360.0 / n as f64;
    (0..n)
        .map(|i| {
            let a = from + step * i as f64;
            Arc(c, r, a, a + step, true)
        })
        .collect()
}

/// TEMPORARY: arm 5 against arm 4 on two whole circles.
#[test]
fn zz_arm_four_against_five() {
    fn two<T: geom::StoresFoot>(b: &Built<T>) -> [(RingOuterVerdict, Recorded); 2] {
        let (body, outer, ring) = b;
        let ring = ring.unwrap();
        let rv = body.loop_vertices(ring).unwrap();
        let oc = loop_cycle_of(body, *outer).unwrap();
        let rc = loop_cycle_of(body, ring).unwrap_or_default();
        let ov = body.loop_vertices(*outer).unwrap_or_default();
        let stroke = || strokes_contact(body, (&rv, &rc), (&ov, &oc), band());
        [
            bracketed(|| {
                stroke().unwrap_or_else(|| {
                    ring_outer_meeting(body, *outer, ring, z(), &rc, &oc, band())
                })
            }),
            bracketed(|| {
                stroke().unwrap_or_else(|| segments_contact(body, z().unwrap(), &rc, &oc, band()))
            }),
        ]
    }
    let eps = band().zero();
    let mut rng = fuzz::start("arm4");
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let mut shown: BTreeMap<String, usize> = BTreeMap::new();
    for _ in 0..fuzz::scaled(3000) {
        let big = rng.range(0.5, 3.0);
        let small = if rng.below(3) == 0 {
            big
        } else {
            rng.range(0.1, 1.0) * big
        };
        let g = [
            0.0, 0.5, 0.9, 1.1, 3.0, 5.0, 9.0, 9.9, 10.1, 11.0, 30.0, 1e3, 1e6,
        ][rng.below(13)]
            * eps
            * [1.0, -1.0][rng.below(2)];
        let kind = rng.below(4);
        let (d, small) = match kind {
            0 => (big + small + g, small),
            1 => ((big - small).abs() + g, small),
            2 => ([0.0, 0.3, 0.9, 3.0, 11.0][rng.below(5)] * eps, big + g),
            _ => (rng.range((big - small).abs(), big + small), small),
        };
        let small = small.max(0.05);
        let way = rng.range(0.0, 360.0);
        let (sx, sy) = way.to_radians().sin_cos();
        let v = speed(&mut rng);
        let c1 = (k(0.0), k(0.0));
        let c2 = ((d * sy, v), (d * sx, 0.0));
        // The seams: at the way to the other centre, or a way off it.
        let seam = |rng: &mut fuzz::Rng, r: f64| {
            let off = [0.0, 0.5, 3.0, 9.0, 11.0, 100.0, 1e5][rng.below(7)]
                * eps
                * [1.0, -1.0][rng.below(2)];
            if rng.below(3) == 0 {
                rng.range(0.0, 360.0)
            } else {
                way + [0.0, 180.0][rng.below(2)] + (off / r).to_degrees()
            }
        };
        let (s1, s2) = (seam(&mut rng, big), seam(&mut rng, small));
        let (n1, n2) = (2 + rng.below(3), 2 + rng.below(3));
        let a = cut_circle(c1, k(big), n1, s1);
        let b = cut_circle(c2, k(small), n2, s2);
        let (out, hole) = if rng.below(2) == 0 { (a, b) } else { (b, a) };
        let half = [0.0, 0.1 * eps, 3.0 * eps, 1e-6, 1e-3][rng.below(5)];
        let read = if half == 0.0 {
            build(&out, Some(&Hole::Loop(hole.clone())), 0.0).map(|b| two(&b))
        } else {
            boxed(half, |s| {
                build(&out, Some(&Hole::Loop(hole.clone())), s).map(|b| two(&b))
            })
        };
        let lane = if half == 0.0 { "f64" } else { "box" };
        let Some([(old, _), (new, _)]) = read else {
            *seen.entry(format!("{lane} not built")).or_default() += 1;
            continue;
        };
        let key = format!(
            "{lane} kind {kind}: arm4 {} arm5 {}",
            word(&old),
            word(&new)
        );
        *seen.entry(key.clone()).or_default() += 1;
        if word(&old) != word(&new) && *shown.entry(key.clone()).or_default() < 4 {
            *shown.entry(key.clone()).or_default() += 1;
            eprintln!(
                "DIFF {key}: R {big} r {small} d {d} g/eps {} way {way} s1off {} s2off {} n {n1} {n2} half {half:e} v {v}\n  {old:?}\n  {new:?}",
                g / eps,
                (s1 - way).to_radians() * big / eps,
                (s2 - way).to_radians() * small / eps
            );
        }
    }
    eprintln!("ARMS {seen:#?}");
}
