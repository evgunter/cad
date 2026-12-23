//! REVIEW, never-merge. **Random two-solid `⊔`s, each at the `f64` witness
//! and over a box on one parameter**: bricks, cylinders, half and quarter
//! rounds, standing, sunk, flush or laid on their side. One line per
//! assembly says whether the box leaves the witness's record
//! (`certified`), leaves a reading undecided, or parts, and what each run
//! finds. Run the same seed on two trees and diff the lines:
//!
//! ```text
//! N=500 SEED=1 RUST_MIN_STACK=8388608 CARGO_PROFILE_TEST_OPT_LEVEL=1 \
//!   CARGO_PROFILE_DEV_OPT_LEVEL=1 cargo test -p sweep --test all -- \
//!   --ignored --nocapture a_random_gather_over_a_box > pr.txt
//! ```
//!
//! For the other tree, copy this file there and list it in `tests/all.rs`.
//! It asserts nothing: it is an instrument.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::sync::Arc;

use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{
    Arc2, Decide, Interval, ParamSymbol, Point2, Point3, Real, RigidMotion, Sym, SymBudget, Tol,
    Turns, UnitVec3, Vec3,
};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestPolicy, FinishedBody, Isometry};

type Boxed = Sym<Interval>;

/// One solid. `kind`: 0 a square brick, 1 a cylinder, 2 a half round, 3 a
/// quarter round. `lay`: 0 upright, 1 turned a quarter about x, 2 about y.
#[derive(Clone, Copy, Debug)]
struct Solid {
    kind: u8,
    r: f64,
    h: f64,
    at: [f64; 3],
    about_z: f64,
    lay: u8,
}

/// Two solids, and which parameter is boxed by `± half`: `b`'s radius 0,
/// height 1, x 2, y 3, z 4 or turn 5, or `a`'s height 6.
#[derive(Clone, Copy, Debug)]
struct Case {
    a: Solid,
    b: Solid,
    which: u8,
    half: f64,
}

struct Rng(u64);

impl Rng {
    fn below(&mut self, k: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 >> 20).unwrap() % k
    }
    fn of<X: Copy>(&mut self, xs: &[X]) -> X {
        xs[self.below(xs.len())]
    }
    fn solid(&mut self) -> Solid {
        Solid {
            kind: self.of(&[0, 1, 1, 2, 2, 3]),
            r: self.of(&[0.25, 0.5, 0.5, 0.3]),
            h: self.of(&[0.5, 1.0, 0.7]),
            at: [0.0; 3],
            about_z: self.of(&[0.0, 0.0, 0.3, 1.0]),
            lay: self.of(&[0, 0, 0, 0, 1, 2]),
        }
    }
    fn case(&mut self) -> Case {
        let mut a = self.solid();
        a.lay = 0;
        let mut b = self.solid();
        let xy = [0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 0.1, 0.35, 0.6];
        b.at = [self.of(&xy), self.of(&xy), 0.0];
        let lift = if b.lay == 0 { 0.0 } else { b.r };
        b.at[2] = self.of(&[a.h, a.h, a.h, a.h - 0.2, 0.0, a.h - b.h])
            + if self.below(3) > 0 { lift } else { 0.0 };
        Case {
            a,
            b,
            which: self.of(&[0, 1, 2, 3, 4, 5, 6]),
            half: self.of(&[1e-11, 1e-9, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2]),
        }
    }
}

fn built<T: Decide + AtRestPolicy>(
    s: Solid,
    [r, h, x, y, z, turn]: [T; 6],
) -> Result<Arc<T::Finished>, String> {
    let tol = Tol::witness();
    let o = T::zero();
    let arc = |turns: f64| {
        Segment::Arc(Arc2 {
            centre: Point2::new(o, o),
            radius: r,
            sweep: T::pi() * T::from_f64(turns),
        })
    };
    let line = || Segment::Line;
    let p = Point2::new;
    let outline = match s.kind {
        0 => RawLoop::new([
            (p(-r, -r), line()),
            (p(r, -r), line()),
            (p(r, r), line()),
            (p(-r, r), line()),
        ]),
        1 => RawLoop::new([(p(r, o), arc(1.0)), (p(-r, o), arc(1.0))]),
        2 => RawLoop::new([(p(r, o), arc(1.0)), (p(-r, o), line())]),
        _ => RawLoop::new([(p(r, o), arc(0.5)), (p(o, r), line()), (p(o, o), line())]),
    };
    let profile = Profile::new(SketchPlane::<T>::xy(), vec![outline])
        .validate(tol)
        .map_err(|e| format!("profile {e:?}"))?;
    let along = Extrusion::Distance {
        depth: h,
        side: ExtrudeSide::Along,
    };
    let leaf = extrude(&profile, along, tol).map_err(|e| format!("extrude {e:?}"))?;
    let mut body = topo::take::<T>(&Arc::new(leaf.body), tol).map_err(|e| format!("take {e}"))?;
    let mut motions = Vec::new();
    let quarter =
        |axis: UnitVec3<T>| RigidMotion::turned(Point3::origin(), axis, Turns::quarters(1));
    match s.lay {
        1 => motions.push(quarter(UnitVec3::exact_x())),
        2 => motions.push(quarter(UnitVec3::exact_y())),
        _ => {}
    }
    if s.about_z != 0.0 {
        motions.push(RigidMotion::rotation(UnitVec3::exact_z(), turn).unwrap());
    }
    motions.push(RigidMotion::translation(Vec3::new(x, y, z)).unwrap());
    for by in motions {
        let moved = FinishedBody::moved_by(&*body, &Isometry::Proper(by), tol);
        body = Arc::new(moved.map_err(|e| format!("move {e:?}"))?);
    }
    Ok(body)
}

/// The door's record, its rows, and its findings by kind.
fn gathered<T: Decide + AtRestPolicy>(
    c: &Case,
    lift: impl Fn(f64, bool) -> T,
) -> Result<(Recorded, String), String> {
    let of = |s: Solid, boxed: Option<usize>| {
        let mut k = 0;
        [s.r, s.h, s.at[0], s.at[1], s.at[2], s.about_z].map(|v| {
            k += 1;
            lift(v, boxed == Some(k - 1))
        })
    };
    let a = built::<T>(c.a, of(c.a, (c.which == 6).then_some(1)))?;
    let b = built::<T>(c.b, of(c.b, (c.which < 6).then_some(usize::from(c.which))))?;
    let mut graft = topo::Assembled::<T>::new();
    for body in [a, b] {
        graft
            .graft_finished(&body, None, Tol::witness())
            .map_err(|e| format!("graft {e:?}"))?;
    }
    let bracket = Bracket::open();
    let out = T::finish_assembled(graft, Tol::witness());
    let log = bracket.finish();
    let out = out.map_err(|e| format!("finish {e}"))?;
    let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
    for finding in &out.findings {
        let said = format!("{finding:?}");
        let kind = said.split([' ', '{', '(']).next().unwrap_or_default();
        *kinds.entry(kind.to_owned()).or_default() += 1;
    }
    Ok((log, format!("rows {} {kinds:?}", out.rows.len())))
}

fn line(c: &Case) -> (String, String) {
    let read = || -> Result<(String, String), String> {
        let (witness, found) = gathered::<f64>(c, |x, _| x)?;
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let (leaf, over) = geom_core::sym::with_session(budget, || {
            gathered::<Boxed>(c, |x, boxed| {
                if !boxed {
                    return Boxed::from_f64(x);
                }
                let (lo, hi) = (x - c.half, x + c.half);
                Boxed::param_over(ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi)
            })
        })
        .0?;
        let class = if !leaf.escalations.is_empty() {
            "undecided"
        } else if leaf.verdicts == witness.verdicts && leaf.marks == witness.marks {
            "certified"
        } else {
            "parted"
        };
        let mut on: Vec<_> = leaf.escalations.iter().map(|e| e.predicate()).collect();
        on.dedup();
        Ok((class.to_owned(), format!("{found} | {over} | {on:?}")))
    };
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(read)) {
        Ok(Ok(said)) => said,
        Ok(Err(why)) => ("refused".to_owned(), why.chars().take(80).collect()),
        Err(_) => ("panicked".to_owned(), String::new()),
    }
}

#[test]
#[ignore = "an instrument: run by hand, on two trees"]
fn a_random_gather_over_a_box_against_its_witness() {
    let env = |name: &str, or: u64| {
        let set = std::env::var(name).ok();
        set.map_or(or, |v| v.parse().expect("a number"))
    };
    let (n, seed) = (env("N", 100), env("SEED", 1));
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15 ^ (seed * 7919));
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for k in 0..n {
        let case = rng.case();
        let (class, said) = line(&case);
        println!("{k} {class} {case:?} {said}");
        *tally.entry(class).or_default() += 1;
    }
    println!("{tally:?}");
}
