//! Review probe (rev-c4): random sketches, each written with its answer and the whole
//! record of its validation, free and guided, to `$C4_DUMP`. Built on two trees and
//! compared.
#![allow(clippy::all, clippy::pedantic, clippy::restriction)]

use std::fmt::Write as _;

use geom::StoresFoot;
use geom_core::k_stats::Bracket;
use geom_core::{
    Arc2, Ellipse2, Interval, ParamSymbol, Point2, Real, Sym, Tol, UnitVec2,
};
use test_utils::fuzz;

use crate::plane_differential::in_session;
use crate::seg::Consistency;
use crate::validate::c4_validate;
use crate::{ProfileLoop, RawLoop as _, Segment};

type P = (f64, f64);

#[derive(Clone, Copy, Debug)]
pub enum S {
    Line,
    /// centre, semis, principal angle, sweep.
    Oval(P, P, f64, f64),
    Arc(P, f64, f64),
}

pub type Loop = Vec<(P, S)>;

/// The ellipse arc from `a` to `b` of this ratio, tilt and sweep.
pub fn oval(a: P, b: P, ratio: f64, tilt: f64, sweep: f64) -> S {
    let (s, c) = tilt.sin_cos();
    let into = |p: P| (p.0 * c + p.1 * s, (-p.0 * s + p.1 * c) / ratio);
    let (p, q) = (into(a), into(b));
    let (dx, dy) = (q.0 - p.0, q.1 - p.1);
    let half = sweep / 2.0;
    let r = (dx.hypot(dy) / 2.0 / half.sin()).abs();
    let k = 0.5 / half.tan();
    let centre = ((p.0 + q.0) / 2.0 - dy * k, (p.1 + q.1) / 2.0 + dx * k);
    let y = centre.1 * ratio;
    let centre = (centre.0 * c - y * s, centre.0 * s + y * c);
    if ratio == 1.0 {
        S::Arc(centre, r, sweep)
    } else {
        S::Oval(centre, (r, r * ratio), tilt, sweep)
    }
}

/// A star-shaped loop about `at`, its legs lines, arcs and ellipse arcs.
pub fn star(rng: &mut fuzz::Rng, n: usize, at: P, size: f64, bend: f64) -> Loop {
    let pts: Vec<P> = (0..n)
        .map(|k| {
            let t = (k as f64 + rng.range(-0.25, 0.25)) * std::f64::consts::TAU / n as f64;
            let r = size * rng.range(0.6, 1.0);
            (at.0 + r * t.cos(), at.1 + r * t.sin())
        })
        .collect();
    (0..n)
        .map(|k| {
            let (a, b) = (pts[k], pts[(k + 1) % n]);
            let sweep = rng.range(0.2, bend) * if rng.unit() < 0.5 { 1.0 } else { -1.0 };
            let s = match rng.below(5) {
                0 => S::Line,
                1 => oval(a, b, 1.0, 0.0, sweep),
                2 => oval(a, b, rng.range(0.3, 0.9), 0.0, sweep),
                _ => oval(a, b, rng.range(0.3, 0.9), rng.range(0.0, 3.0), sweep),
            };
            (a, s)
        })
        .collect()
}

/// The sketch, `size` times as large, turned by `turn` and moved by `by` along x.
pub fn stated<T: StoresFoot>(loops: &[Loop], size: T, turn: Option<T>, by: T) -> Vec<ProfileLoop<T>> {
    let f = T::from_f64;
    let spun = |v: (T, T)| match turn {
        None => v,
        Some(t) => {
            let d = UnitVec2::of_angle(t).get();
            (v.0 * d.x - v.1 * d.y, v.0 * d.y + v.1 * d.x)
        }
    };
    let pt = |p: P| {
        let (x, y) = spun((f(p.0) * size, f(p.1) * size));
        Point2::new(x + by, y)
    };
    let one = |l: &Loop| {
        ProfileLoop::new(l.iter().map(|&(p, s)| {
            let seg = match s {
                S::Line => Segment::Line,
                S::Arc(c, r, sweep) => Segment::Arc(Arc2 {
                    centre: pt(c),
                    radius: f(r) * size,
                    sweep: f(sweep),
                }),
                S::Oval(c, (u, v), tilt, sweep) => Segment::Ellipse(Ellipse2 {
                    centre: pt(c),
                    principal: match turn {
                        None if tilt == 0.0 => UnitVec2::exact_x(),
                        None => UnitVec2::of_angle(f(tilt)),
                        Some(t) if tilt == 0.0 => UnitVec2::of_angle(t),
                        Some(t) => UnitVec2::of_angle(t).turned_by(UnitVec2::of_angle(f(tilt))),
                    },
                    semi_u: f(u) * size,
                    semi_v: f(v) * size,
                    sweep: f(sweep),
                }),
            };
            (pt(p), seg)
        }))
    };
    loops.iter().map(one).collect()
}

fn clip(s: String) -> String {
    s
}

/// The free pass and the guided one, written.
fn said<T: StoresFoot>(out: &mut String, name: &str, loops: &[ProfileLoop<T>], made: Consistency) {
    let bracket = Bracket::open();
    let got = c4_validate(loops, made, None);
    let rec = bracket.finish();
    let kind = match &got {
        Ok(_) => "OK".to_owned(),
        Err(e) => format!("{e:?}").split([' ', '{', '(']).next().unwrap().to_owned(),
    };
    writeln!(out, "{name} FREE {kind} | {} | {}", clip(format!("{got:?}")), clip(format!("{rec:?}"))).unwrap();
    if let Ok(structure) = got {
        let bracket = Bracket::open();
        let got = c4_validate(loops, made, Some(&structure));
        let rec = bracket.finish();
        writeln!(out, "{name} GUIDED | {} | {}", got.is_ok(), clip(format!("{rec:?}"))).unwrap();
    }
}

fn param(name: &str, lo: f64, hi: f64) -> Sym<Interval> {
    Sym::param_over(
        ParamSymbol::new(test_utils::symbol_id(name)),
        Interval::from_bounds(lo, hi),
        lo,
        hi,
    )
}

fn put(tag: &str, out: &str) {
    let Ok(dir) = std::env::var("C4_DUMP") else { return };
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(format!("{dir}/{tag}.txt"), out).unwrap();
}

pub fn turned_about(mut loops: Vec<Loop>, by: usize) -> Vec<Loop> {
    for l in &mut loops {
        let n = l.len();
        l.rotate_left(by % n);
    }
    if by % 2 == 1 {
        loops.reverse();
    }
    loops
}

pub fn scenes(rng: &mut fuzz::Rng, n: usize) -> Vec<Vec<Loop>> {
    (0..n)
        .map(|k| {
            let bend = [0.6, 1.2, 2.6][k % 3];
            let sides = 2 + rng.below(5);
            let mut loops = vec![star(rng, sides, (0.0, 0.0), 1.0, bend)];
            let more = 2 + rng.below(3);
            match k % 4 {
                0 => {}
                1 => loops.push(star(rng, more, (0.05, 0.0), 0.2, bend)),
                2 => loops.push(star(rng, more, (0.9, 0.1), 0.4, bend)),
                _ => {
                    loops.push(star(rng, more, (2.4, 0.3), 0.8, bend));
                    let c = (0.0, 0.05);
                    loops.push(vec![((0.25, 0.05), S::Oval(c, (0.25, 0.1), 0.0, 6.283185307179586))]);
                }
            }
            loops
        })
        .collect()
}

#[test]
fn dump_f64() {
    let mut rng = fuzz::Rng::from_seed(0xC4);
    let mut out = String::new();
    for (k, s) in scenes(&mut rng, 1200).into_iter().enumerate() {
        for by in 0..2 {
            let s = stated::<f64>(&turned_about(s.clone(), by), 1.0, None, 0.0);
            said(&mut out, &format!("f64 {k} by {by}"), &s, Consistency::Decide);
        }
    }
    put("f64", &out);
}

#[test]
fn dump_interval() {
    let mut rng = fuzz::Rng::from_seed(0x1C4);
    let mut out = String::new();
    let f = |lo, hi| Interval::from_bounds(lo, hi);
    for (k, s) in scenes(&mut rng, 160).into_iter().enumerate() {
        for by in 0..2 {
            let s = turned_about(s.clone(), by);
            let at = stated(&s, f(1.0, 1.0), None, f(0.0, 0.0));
            said(&mut out, &format!("point {k} by {by}"), &at, Consistency::Decide);
            for w in [1e-10, 1e-6] {
                let at = stated(&s, f(1.0 - w, 1.0 + w), None, f(0.0, w));
                said(&mut out, &format!("box {w} {k} by {by}"), &at, Consistency::ByConstruction);
            }
        }
    }
    put("interval", &out);
}

/// Each sketch appended as it is read, so that a run stopped short still compares.
#[test]
#[ignore = "minutes"]
fn dump_sym() {
    use std::io::Write as _;
    let mut file = std::env::var("C4_DUMP").ok().map(|dir| {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::File::create(format!("{dir}/sym.txt")).unwrap()
    });
    let mut flush = |out: &mut String| {
        if let Some(f) = &mut file {
            f.write_all(out.as_bytes()).unwrap();
        }
        out.clear();
    };
    let mut rng = fuzz::Rng::from_seed(0x2C4);
    let mut out = String::new();
    let l = Sym::<Interval>::from_f64;
    for (k, s) in scenes(&mut rng, 60).into_iter().enumerate() {
        for by in 0..2 {
            let s = turned_about(s.clone(), by);
            in_session(|| {
                let at = stated(&s, l(1.0), None, l(0.0));
                said(&mut out, &format!("sym point {k} by {by}"), &at, Consistency::Decide);
            });
            flush(&mut out);
            in_session(|| {
                let at = stated(&s, param("size", 0.999, 1.001), None, l(0.0));
                said(&mut out, &format!("sym size {k} by {by}"), &at, Consistency::ByConstruction);
            });
            flush(&mut out);
        }
    }
}

/// An ellipse's full turn whose principal direction is known to `turn`, its vertex on
/// it, and a loop of lines and an arc around or beside it: the full turn's own checks
/// read no direction, so the pair pass is reached and the lowering refuses.
#[test]
fn dump_wide_full_turn() {
    let mut out = String::new();
    fn sketch<T: StoresFoot>(turn: T, beside: f64, swapped: bool) -> Vec<ProfileLoop<T>> {
        let f = T::from_f64;
        let principal = UnitVec2::of_angle(turn);
        let d = principal.get();
        let whole = ProfileLoop::new([(
            Point2::new(d.x, d.y),
            Segment::Ellipse(Ellipse2 {
                centre: Point2::new(f(0.0), f(0.0)),
                principal,
                semi_u: f(1.0),
                semi_v: f(0.6),
                sweep: f(std::f64::consts::TAU),
            }),
        )]);
        let p = |x: f64, y: f64| (Point2::new(f(x + beside), f(y)), Segment::Line);
        let square = ProfileLoop::new([p(-4.0, -4.0), p(4.0, -4.0), p(4.0, 4.0), p(-4.0, 4.0)]);
        if swapped { vec![square, whole] } else { vec![whole, square] }
    }
    for hi in [1.6, 2.0, 3.2] {
        for beside in [0.0, 4.5] {
            for swapped in [false, true] {
                for made in [Consistency::Decide, Consistency::ByConstruction] {
                    let name = format!("0 to {hi}, beside {beside}, swapped {swapped}, {made:?}");
                    let at = sketch(Interval::from_bounds(0.0, hi), beside, swapped);
                    said(&mut out, &format!("full Interval {name}"), &at, made);
                    in_session(|| {
                        let at = sketch(param("turn", 0.0, hi), beside, swapped);
                        said(&mut out, &format!("full Sym {name}"), &at, made);
                    });
                }
            }
        }
    }
    put("full", &out);
}

/// A whole ellipse so nearly round that the joint pass makes it a circle, a whole ellipse
/// that stays one, and a square about both: what is lowered is what the joint pass left.
#[test]
fn dump_rounded() {
    let mut out = String::new();
    let whole = |c: P, u: f64, v: f64| vec![((c.0 + u, c.1), S::Oval(c, (u, v), 0.0, std::f64::consts::TAU))];
    let square = [(-4.0, -4.0), (4.0, -4.0), (4.0, 4.0), (-4.0, 4.0)].map(|p| (p, S::Line)).to_vec();
    for off in [1e-10, 4e-10, 1e-3] {
        for x in [1.5, 0.3, 0.999] {
            let s = vec![square.clone(), whole((-1.5, 0.0), 1.0, 1.0 + off), whole((x, 0.1), 1.0, 0.5)];
            let at = stated::<f64>(&s, 1.0, None, 0.0);
            said(&mut out, &format!("rounded {off} {x}"), &at, Consistency::Decide);
        }
    }
    put("rounded", &out);
}

/// The same turn through the public doors: the `ellipse` verb over a box of its
/// direction, and a square beside it.
#[test]
fn dump_wide_public() {
    use crate::ConstructedProfile;
    let mut out = String::new();
    let tol = Tol::witness();
    fn one<T: StoresFoot>(out: &mut String, name: &str, along: geom_core::Vec2<T>) {
        let f = T::from_f64;
        let tol = Tol::witness();
        let got = crate::ellipse(Point2::new(f(0.0), f(0.0)), along, f(1.0), f(0.6), tol);
        let whole = match got {
            Ok(w) => w.loop_,
            Err(e) => {
                writeln!(out, "{name} the verb refuses {:.90}", format!("{e:?}")).unwrap();
                return;
            }
        };
        let other = crate::ellipse(
            Point2::new(f(0.5), f(0.0)),
            geom_core::Vec2::new(f(1.0), f(0.0)),
            f(5.0),
            f(4.0),
            tol,
        )
        .unwrap()
        .loop_;
        let bracket = Bracket::open();
        let got = ConstructedProfile::new(crate::SketchPlane::xy(), vec![whole, other]).validate(tol);
        let rec = bracket.finish();
        writeln!(out, "{name} | {:?} | {rec:?}", got.map(|_| ())).unwrap();
    }
    let _ = tol;
    for hi in [0.3, 1.5, 2.0, 3.2, 7.0] {
        let i = Interval::from_bounds(0.0, hi);
        let (s, c) = i.sin_cos();
        one(&mut out, &format!("public Interval {hi}"), geom_core::Vec2::new(c, s));
        in_session(|| {
            let t = param("turn", 0.0, hi);
            let (s, c) = t.sin_cos();
            one(&mut out, &format!("public Sym {hi}"), geom_core::Vec2::new(c, s));
        });
    }
    put("public", &out);
}

/// Segments whose lowering is left undecided or refuses: an ellipse arc whose principal
/// direction is known to a quarter turn or more.
#[test]
fn dump_wide_frames() {
    let mut out = String::new();
    // A half oval over a chord, and two or three lines below it.
    let half = |n: usize| -> Vec<Loop> {
        let mut l = vec![((1.0, 0.0), S::Oval((0.0, 0.0), (1.0, 0.6), 0.0, std::f64::consts::PI))];
        l.push(((-1.0, 0.0), S::Line));
        if n > 2 {
            l.push(((0.0, -1.0), S::Line));
        }
        if n > 3 {
            l.insert(2, ((-0.8, -0.8), S::Line));
        }
        vec![l]
    };
    for n in 2..5 {
        for hi in [0.5, 1.5, 2.0, 3.0, 7.0] {
            for by in 0..n {
                let s = turned_about(half(n), 2 * by);
                let name = format!("{n} legs, turned 0 to {hi}, by {by}");
                for made in [Consistency::Decide, Consistency::ByConstruction] {
                    let t = Some(Interval::from_bounds(0.0, hi));
                    let i = Interval::from_f64;
                    let at = stated(&s, i(1.0), t, i(0.0));
                    said(&mut out, &format!("wide Interval {name} {made:?}"), &at, made);
                    in_session(|| {
                        let l = Sym::<Interval>::from_f64;
                        let at = stated(&s, l(1.0), Some(param("turn", 0.0, hi)), l(0.0));
                        said(&mut out, &format!("wide Sym {name} {made:?}"), &at, made);
                    });
                }
            }
        }
    }
    put("wide", &out);
}
