//! **No pair whose arcs reach the longest radius that a profile admits is
//! read clear where it crosses** (`validate::judge_pair`,
//! `seg::length_within_reach`): a counterexample search at the bound itself.
//! Two segments are drawn through one place near the origin, lines, arcs of
//! half the bound to all of it, and ordinary arcs, a third of the arcs a
//! sliver short of a full turn. A second search draws two arcs of nearly one
//! circle, their centres some tens of ε apart. A pair is known to cross where each segment
//! holds points well past the band on either side of the other's carrier,
//! facing it inside its ends, read off the stored circles.
//!
//! In a file of its own so the per-file test gate can skip it without
//! skipping the pairs' deterministic rows.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/profile/src/seg.rs",
    "crates/profile/src/validate.rs",
    "crates/geom-core/src/arc.rs",
    "crates/geom-core/src/tolerance.rs",
];

use core::f64::consts::TAU;

use geom_core::exact::Dd;
use geom_core::{Arc2, ArcSweep, Band, Point2, Tol};
use test_utils::fuzz;

use crate::dd::off_circle;
use crate::seg::{Consistency, Seg, build_seg};
use crate::validate::judge_pair;
use crate::{ProfileError, Segment};

type P = (f64, f64);

/// A segment as stored: its ends and its kind.
#[derive(Clone, Copy, Debug)]
struct Drawn {
    a: P,
    b: P,
    arc: Option<Arc2<f64>>,
}

impl Drawn {
    /// Its length.
    fn len(&self) -> f64 {
        self.arc.map_or_else(
            || (self.b.0 - self.a.0).hypot(self.b.1 - self.a.1),
            |arc| arc.radius * arc.sweep.abs(),
        )
    }

    /// The point `s` metres along.
    fn at(&self, s: f64) -> P {
        let Some(arc) = self.arc else {
            let t = s / self.len();
            return (
                self.a.0 + (self.b.0 - self.a.0) * t,
                self.a.1 + (self.b.1 - self.a.1) * t,
            );
        };
        let (c, turned) = (arc.centre, arc.sweep.signum() * s / arc.radius);
        let (x, y) = (self.a.0 - c.x, self.a.1 - c.y);
        let (sin, cos) = turned.sin_cos();
        (c.x + x * cos - y * sin, c.y + x * sin + y * cos)
    }

    /// How far along `p` faces it: past its length or below zero where it
    /// faces none of it.
    fn along(&self, p: P) -> f64 {
        let Some(arc) = self.arc else {
            let (x, y) = (self.b.0 - self.a.0, self.b.1 - self.a.1);
            return ((p.0 - self.a.0) * x + (p.1 - self.a.1) * y) / self.len();
        };
        let c = arc.centre;
        let (u, v) = ((self.a.0 - c.x, self.a.1 - c.y), (p.0 - c.x, p.1 - c.y));
        let turned = (u.0 * v.1 - u.1 * v.0).atan2(u.0 * v.0 + u.1 * v.1);
        (turned * arc.sweep.signum()).rem_euclid(TAU) * arc.radius
    }

    /// `p`'s signed distance off its carrier, in double-double.
    fn off(&self, p: P) -> f64 {
        if let Some(arc) = self.arc {
            return off_circle(p, (arc.centre.x, arc.centre.y), arc.radius);
        }
        let (a, b) = (self.a, self.b);
        let (x, y) = (Dd::difference(b.0, a.0), Dd::difference(b.1, a.1));
        let cross = x * Dd::difference(p.1, a.1) - y * Dd::difference(p.0, a.0);
        cross.hi() / self.len()
    }

    /// Whether it holds a point more than `deep` off `other`'s carrier on
    /// either side, with all between them facing `other` more than `deep`
    /// inside its ends: it is run a ladder of steps each way from the point
    /// of it that faces `about`.
    fn passes_through(&self, other: &Self, about: P, deep: f64) -> bool {
        let (from, len, other_len) = (self.along(about), self.len(), other.len());
        let run = |way: f64| {
            let mut far = (0.0_f64, 0.0_f64);
            let mut step = deep;
            loop {
                let s = from + way * step;
                if !(0.0..=len).contains(&s) {
                    return far;
                }
                let p = self.at(s);
                let t = other.along(p);
                if t < deep || t > other_len - deep {
                    return far;
                }
                let off = other.off(p);
                far = (far.0.min(off), far.1.max(off));
                step *= 1.25;
            }
        };
        let faces = other.along(self.at(from.clamp(0.0, len)));
        if !(0.0..=len).contains(&from) || faces < deep || faces > other_len - deep {
            return false;
        }
        let (one, two) = (run(-1.0), run(1.0));
        one.0.min(two.0) < -deep && one.1.max(two.1) > deep
    }

    fn built(&self, back: bool, band: Band) -> Option<Seg<f64>> {
        let (a, b) = if back {
            (self.b, self.a)
        } else {
            (self.a, self.b)
        };
        let kind = self.arc.map_or(Segment::Line, |arc| {
            let sweep = if back { -arc.sweep } else { arc.sweep };
            Segment::Arc(Arc2 { sweep, ..arc })
        });
        let p = |(x, y)| Point2::new(x, y);
        build_seg(p(a), p(b), kind, Consistency::ByConstruction, band).ok()
    }
}

/// The arc of radius `radius` through `p` along `heading`, bending `way`, from
/// `before` metres short of `p` to `after` metres past it.
fn arc_through(
    p: P,
    heading: f64,
    (radius, way): (f64, f64),
    (before, after): (f64, f64),
) -> Drawn {
    // The chord of `s` metres from `p`: `2r·sin(s/2r)` long, turned half of it.
    let at = |s: f64| {
        let half = s / (2.0 * radius);
        let (l, h) = (2.0 * radius * half.sin(), heading + way * half);
        (p.0 + l * h.cos(), p.1 + l * h.sin())
    };
    let (a, b) = (at(-before), at(after));
    let bulge = way * ((before + after) / (4.0 * radius)).tan();
    let pt = |(x, y)| Point2::new(x, y);
    let arc = Arc2::from_chord(pt(a), pt(b), bulge, ArcSweep::of_constant(bulge));
    Drawn {
        a,
        b,
        arc: Some(arc),
    }
}

/// What [`judge_pair`] says of the two in both orders, each segment run
/// either way; `None` where one of them is no segment.
fn said_of(s: &Drawn, t: &Drawn, band: Band) -> Option<Vec<Result<(), ProfileError>>> {
    let mut said = Vec::new();
    for (s_back, t_back) in [(false, false), (true, false), (false, true), (true, true)] {
        let pair = [vec![s.built(s_back, band)?], vec![t.built(t_back, band)?]];
        said.push(judge_pair(
            &crate::meeting::Lowered::of(&pair),
            [(0, 0), (1, 0)],
            band,
        ));
        said.push(judge_pair(
            &crate::meeting::Lowered::of(&pair),
            [(1, 0), (0, 0)],
            band,
        ));
    }
    Some(said)
}

/// A segment through `p` along `heading`, and whether it is an arc of at
/// least half the bound that stops a sliver short of a full turn.
fn draw(rng: &mut fuzz::Rng, p: P, heading: f64, bound: f64, eps: f64) -> (Drawn, bool) {
    let sign = |rng: &mut fuzz::Rng| if rng.unit() < 0.5 { -1.0 } else { 1.0 };
    let piece = |rng: &mut fuzz::Rng| {
        if rng.unit() < 0.2 {
            eps * rng.range(12.0, 300.0)
        } else {
            rng.log_uniform(1e4 * eps, 300.0)
        }
    };
    let (before, mut after) = (piece(rng), piece(rng));
    if rng.unit() < 0.15 {
        let at = |s: f64| (p.0 + s * heading.cos(), p.1 + s * heading.sin());
        let line = Drawn {
            a: at(-before),
            b: at(after),
            arc: None,
        };
        return (line, false);
    }
    let far = rng.unit() < 0.7;
    let radius = if far {
        bound * rng.range(0.5, 0.9999)
    } else {
        rng.log_uniform(1.0, bound)
    };
    let nearly_full = rng.unit() < 0.35;
    if nearly_full {
        // The gap that a clearance of `10ε` needs, `r·(gap/r)²/4`, and up.
        let least = (40.0 * eps * radius).sqrt() * 1.5;
        after = TAU * radius - before - rng.log_uniform(least, (30.0 * least).min(radius));
    }
    let long = (before + after).min(0.999 * TAU * radius);
    let (before, after) = if nearly_full {
        (before.min(radius), after)
    } else {
        (
            before * long / (before + after),
            after * long / (before + after),
        )
    };
    let way = sign(rng);
    let arc = arc_through(p, heading, (radius, way), (before, after));
    (arc, far && nearly_full)
}

/// Red with an arc's radius unasked, and read at 30 times the bound: at 3 times
/// it no draw is read wrong.
#[test]
fn no_crossing_at_the_longest_radius_is_read_clear() {
    let mut rng = fuzz::start("no_crossing_at_the_longest_radius_is_read_clear");
    let band = Band::linear(Tol::witness()).unwrap();
    let (eps, bound) = (band.zero(), band.stored_extent_width().get());
    let deep = 1.1 * band.escalate();
    let (mut built, mut crossing, mut slivers) = (0_usize, 0_usize, 0_usize);
    let draws = fuzz::scaled(100_000);
    for _ in 0..draws {
        let p = (rng.range(-900.0, 900.0), rng.range(-900.0, 900.0));
        let heading = rng.range(0.0, TAU);
        let turned = rng.log_uniform(1e-7, 1.0) + if rng.unit() < 0.5 { 0.0 } else { TAU / 2.0 };
        let off = eps * [0.0, 0.3, 1.5, 12.0, 200.0][rng.below(5)];
        let q = (p.0 - off * heading.sin(), p.1 + off * heading.cos());
        let (s, sliver) = draw(&mut rng, p, heading, bound, eps);
        let (t, other_sliver) = draw(&mut rng, q, heading + turned, bound, eps);
        let Some(said) = said_of(&s, &t, band) else {
            continue;
        };
        built += 1;
        let clear = said.iter().any(Result::is_ok);
        let meets = |e: &Result<(), ProfileError>| {
            !matches!(e, Ok(()) | Err(ProfileError::Escalated { .. }))
        };
        assert!(
            !(clear && said.iter().any(meets)),
            "clear one way round and a meeting another: {s:?} {t:?}: {said:?} — {}",
            fuzz::replay()
        );
        if s.passes_through(&t, p, deep) && t.passes_through(&s, p, deep) {
            crossing += 1;
            slivers += usize::from(sliver || other_sliver);
            assert!(!clear, "{s:?} crosses {t:?}: {said:?} — {}", fuzz::replay());
        }
    }
    eprintln!("bound-radius: {built} of {draws} built, {crossing} crossing, {slivers} by a sliver");
    assert!(
        crossing * 20 > draws && slivers * 200 > draws,
        "{built} built, {crossing} crossing, {slivers} by a sliver — {}",
        fuzz::replay()
    );
}

/// **No crossing of two arcs of nearly one circle is read clear**: arcs of one
/// radius to within some ε, through one place at headings that part their
/// centres by 1 to 10,000ε, each a hundredth of a turn to nearly all of one.
///
/// Red with the nearest point's side read backwards (`seg::misses_nearest`).
#[test]
fn no_crossing_of_arcs_of_nearly_one_circle_is_read_clear() {
    let mut rng = fuzz::start("no_crossing_of_arcs_of_nearly_one_circle_is_read_clear");
    let band = Band::linear(Tol::witness()).unwrap();
    let (eps, bound) = (band.zero(), band.stored_extent_width().get());
    let deep = 1.1 * band.escalate();
    let (mut built, mut crossing, mut clear_ones) = (0_usize, 0_usize, 0_usize);
    let draws = fuzz::scaled(100_000);
    for _ in 0..draws {
        let p = (rng.range(-900.0, 900.0), rng.range(-900.0, 900.0));
        let heading = rng.range(0.0, TAU);
        let radius = rng.log_uniform(1e6 * eps, 1e12 * eps).min(0.99 * bound);
        let way = if rng.unit() < 0.5 { -1.0 } else { 1.0 };
        let mut piece = || {
            let of = rng.range(0.01, 0.98) * TAU * radius;
            let before = rng.range(-0.1, 1.0) * of;
            (before, of - before)
        };
        let (one, two) = (piece(), piece());
        let parted = eps * rng.log_uniform(1.0, 1e4) / radius;
        let other = radius + eps * rng.range(-30.0, 30.0);
        let s = arc_through(p, heading, (radius, way), one);
        let t = arc_through(p, heading + parted, (other, way), two);
        let Some(said) = said_of(&s, &t, band) else {
            continue;
        };
        built += 1;
        let clear = said.iter().any(Result::is_ok);
        clear_ones += usize::from(clear);
        if s.passes_through(&t, p, deep) && t.passes_through(&s, p, deep) {
            crossing += 1;
            assert!(!clear, "{s:?} crosses {t:?}: {said:?} — {}", fuzz::replay());
        }
    }
    eprintln!("one-circle: {built} of {draws} built, {crossing} crossing, {clear_ones} clear");
    assert!(
        crossing * 20 > draws && clear_ones * 200 > draws,
        "{built} built, {crossing} crossing, {clear_ones} clear — {}",
        fuzz::replay()
    );
}
