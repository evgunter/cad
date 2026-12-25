//! Boxes of one ray beside one edge against their members, over every
//! kind of carrier: what [`passes`] answers and the whole of what it leaves.
#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout)]

use super::{Passes, passes};
use crate::census::EdgeSpan;
use core::f64::consts::TAU;
use geom::{Curve3, Frame, NurbsCurve3};
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Band, Interval, Point3, Vec3};
use std::collections::BTreeMap;

const ZERO: f64 = 1e-9;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Said {
    Met,
    MetZero,
    Unplaced,
    End,
    Unwalked,
    Clear,
}

const KINDS: [&str; 12] = [
    "line",
    "arc",
    "circle endless",
    "circle with a seam",
    "ellipse 2:1",
    "ellipse 10:1",
    "ellipse closed",
    "thin ellipse",
    "spiric",
    "spline",
    "hairpin",
    "tiny arc",
];

fn edge<T: geom::StoresFoot>(kind: usize) -> EdgeSpan<T> {
    let c = T::from_f64;
    let frame = || Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let size = |x: f64| geom_core::Size::fixture(c(x));
    let circle = |r: f64| Curve3::Circle(geom::Circle::new(frame(), size(r)));
    let ellipse = |a: f64, b: f64| Curve3::Ellipse(geom::Ellipse::new(frame(), size(a), size(b)));
    let spline = |net: [(f64, f64); 4]| {
        let ends = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
        let knots = geom_core::spline::KnotVector::clamped(ends, 3).unwrap();
        let net = net.map(|(x, y)| Point3::new(x, y, 0.0));
        let curve = NurbsCurve3::new(knots, net.to_vec(), vec![1.0; 4]).unwrap();
        Curve3::Nurbs(std::sync::Arc::new(curve.fixture_at(c)))
    };
    let s = span_of(kind);
    let span = (c(s.0), c(s.1));
    match kind {
        0 => EdgeSpan::of(
            Curve3::Line(geom::Line {
                origin: Point3::new(T::one(), T::zero(), T::zero()),
                dir: geom_core::UnitVec3::exact_y(),
            }),
            span,
        ),
        1 | 3 => EdgeSpan::of(circle(1.0), span),
        2 => EdgeSpan::of_endless(circle(1.0), span),
        4 => EdgeSpan::of(ellipse(1.0, 0.5), span),
        5 => EdgeSpan::of(ellipse(1.0, 0.1), span),
        6 => EdgeSpan::of_endless(ellipse(1.0, 0.5), span),
        7 => EdgeSpan::of(ellipse(1.0, 1e-4), span),
        8 => EdgeSpan::of(
            Curve3::Spiric {
                frame: frame(),
                ring: geom::RingTorus::fixture(c(2.0), c(0.5), geom_core::Tol::witness()),
                offset: c(0.5),
            },
            span,
        ),
        9 => EdgeSpan::of(
            spline([(0.0, 0.0), (0.4, 1.0), (0.9, -0.3), (1.0, 0.8)]),
            span,
        ),
        10 => EdgeSpan::of(
            spline([
                (0.0, 0.0),
                (1.0, 0.0),
                (1.0, 30.0 * ZERO),
                (0.0, 12.0 * ZERO),
            ]),
            span,
        ),
        _ => EdgeSpan::of(circle(200.0 * ZERO), span),
    }
}

fn span_of(kind: usize) -> (f64, f64) {
    match kind {
        0 | 1 => (-1.0, 1.0),
        2 | 6 => (0.3, 0.3 + TAU),
        3 => (0.3, 0.3 + TAU),
        8 => (0.3, 1.3),
        9 | 10 => (0.0, 1.0),
        11 => (0.2, 4.0),
        _ => (-0.5, 0.5),
    }
}

/// `base + u·off + d·adv + τ·along`, the seed; the ray along `d`.
struct Pose {
    base: Point3<f64>,
    u: Vec3<f64>,
    d: Vec3<f64>,
    tau: Vec3<f64>,
}

fn read<T: geom::StoresFoot>(
    span: &EdgeSpan<T>,
    pose: &Pose,
    [off, adv, along]: [T; 3],
    band: Band,
) -> (Said, Recorded) {
    let v = |v: Vec3<f64>| Vec3::new(T::from_f64(v.x), T::from_f64(v.y), T::from_f64(v.z));
    let b = Point3::new(
        T::from_f64(pose.base.x),
        T::from_f64(pose.base.y),
        T::from_f64(pose.base.z),
    );
    let on = b + v(pose.u) * off + v(pose.tau) * along;
    let ray = geom::Ray::new(on, geom::stated_direction(pose.d).fixture_at(T::from_f64));
    let seed = on + v(pose.d) * adv;
    let frame = Bracket::open();
    let said = match passes(span, &ray, seed, band) {
        Passes::Inside(_, Ok(gap)) if gap.is_zero() => Said::MetZero,
        Passes::Inside(_, Ok(_)) => Said::Met,
        Passes::Inside(_, Err(_)) => Said::Unplaced,
        Passes::End(_) => Said::End,
        Passes::Unwalked => Said::Unwalked,
        Passes::Clear => Said::Clear,
    };
    (said, frame.finish())
}

fn fold(s: Said) -> Said {
    if s == Said::MetZero { Said::Met } else { s }
}

#[test]
fn boxes_of_every_kind_against_their_members() {
    let band = Band::new(ZERO, 10.0 * ZERO).unwrap();
    let draws: usize = std::env::var("REVIEW_DRAWS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(4000);
    let seed: u64 = std::env::var("REVIEW_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let mut guard = 0;
    for (kind, name) in KINDS.iter().enumerate() {
        let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (kind as u64 * 7919 + 13);
        let mut rnd = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x >> 11) as f64 / (1u64 << 53) as f64
        };
        let at = edge::<f64>(kind);
        let boxed = edge::<Interval>(kind);
        let (t0, t1) = span_of(kind);
        type Row = (usize, Option<String>);
        let mut tally: BTreeMap<(Said, String), Row> = BTreeMap::new();
        for _ in 0..if matches!(kind, 9 | 10) {
            draws / 10
        } else {
            draws
        } {
            let c = at.carrier();
            let near_end = rnd() < 0.5;
            let t = if near_end {
                if rnd() < 0.5 { t0 } else { t1 }
            } else {
                t0 + rnd() * (t1 - t0)
            };
            let tau = c.deriv(t).normalize();
            let w = Vec3::new(rnd() - 0.5, rnd() - 0.5, rnd() - 0.5).normalize();
            let u = tau.cross(w).normalize();
            let v = tau.cross(u);
            // How far the ray turns off the normal plane.
            let lean = match (rnd() * 4.0) as usize {
                0 => 0.0,
                1 => rnd(),
                2 => 1.0 - 0.1 * rnd() * rnd(),
                _ => 1.0 - 1e-4 * rnd(),
            };
            let d = (v * (1.0f64 - lean * lean).sqrt() + tau * lean).normalize();
            let pose = Pose {
                base: c.eval(t),
                u,
                d,
                tau,
            };
            let mut pick = || {
                let e =
                    [0.0, 1.0, 5.0, 10.0, 13.0, 18.0][(rnd() * 6.0) as usize] + (rnd() - 0.5) * 2.0;
                (if rnd() < 0.5 { -e } else { e }) * ZERO
            };
            let mut mid = [pick(), pick(), if near_end { pick() } else { 0.0 }];
            if rnd() < 0.5 {
                mid[1] *= 10f64.powf(rnd() * 5.0);
            }
            let which = (rnd() * 3.0) as usize;
            let half = ZERO * 10f64.powf(rnd() * 3.0 - 2.0);
            let iv = |x: f64| Interval::from_bounds(x, x);
            let mut args = mid.map(iv);
            args[which] = Interval::from_bounds(mid[which] - half, mid[which] + half);
            let of_box = read(&boxed, &pose, args, band);
            if of_box.0 == Said::Clear && !of_box.1.escalations.is_empty() {
                guard += 1;
                println!(
                    "GUARD {name} {mid:?} {which} {half:e} lean {lean} {:?}",
                    of_box.1
                );
            }
            let clean = of_box.1.escalations.is_empty();
            if !clean {
                tally
                    .entry((fold(of_box.0), "box refused".into()))
                    .or_insert((0, None))
                    .0 += 1;
                continue;
            }
            let witness = read(&at, &pose, mid, band);
            if fold(witness.0) != fold(of_box.0) || witness.1 != of_box.1 {
                tally
                    .entry((fold(of_box.0), "parts from its witness".into()))
                    .or_insert((0, None))
                    .0 += 1;
                continue;
            }
            tally
                .entry((fold(of_box.0), "CERTIFIES".into()))
                .or_insert((0, None))
                .0 += 1;
            let mut apart = std::collections::BTreeSet::new();
            for g in [0.0, 1.0, 0.07, 0.31, 0.77, 0.93] {
                let mut m = mid;
                m[which] = mid[which] - half + g * 2.0 * half;
                let member = read(&at, &pose, m, band);
                if member.0 == Said::Clear && !member.1.escalations.is_empty() {
                    guard += 1;
                    println!("GUARD f64 {name} {m:?} lean {lean} {:?}", member.1);
                }
                if fold(member.0) == fold(of_box.0) && member.1 == of_box.1 {
                    continue;
                }
                let steep = if lean < 0.99 {
                    ""
                } else {
                    " (within 8 degrees of the edge)"
                };
                let key = format!("certified and a member reads {:?}{steep}", fold(member.0));
                if !apart.insert(key.clone()) {
                    continue;
                }
                let row = tally.entry((fold(of_box.0), key)).or_insert((0, None));
                row.0 += 1;
                if row.1.is_none() {
                    row.1 = Some(format!(
                        "t {t} lean {lean} mid/ε {:?} which {which} half/ε {:.3} g {g} member {} verdicts {} open",
                        mid.map(|x| x / ZERO),
                        half / ZERO,
                        member.1.verdicts.len(),
                        member.1.escalations.len()
                    ));
                }
            }
        }
        println!("== {name}");
        for ((of_box, member), (n, example)) in &tally {
            println!("   box {of_box:?} / {member}: {n}");
            if let Some(example) = example {
                println!("        {example}");
            }
        }
    }
    println!("guards tripped {guard}");
}

/// The members of the box about `mid` whose `which` spreads by `half`, that
/// answer or record otherwise, where the box records what its middle does
/// and leaves nothing undecided; `None` where it does not certify so.
fn apart(
    (at, boxed): (&EdgeSpan<f64>, &EdgeSpan<Interval>),
    pose: &Pose,
    (mid, which, half): ([f64; 3], usize, f64),
    band: Band,
) -> Option<Vec<(f64, Said, Said)>> {
    let mut args = mid.map(|x| Interval::from_bounds(x, x));
    args[which] = Interval::from_bounds(mid[which] - half, mid[which] + half);
    let of_box = read(boxed, pose, args, band);
    let witness = read(at, pose, mid, band);
    let one = |r: &(Said, Recorded)| (fold(r.0), r.1.clone());
    if !of_box.1.escalations.is_empty() || one(&of_box) != one(&witness) {
        return None;
    }
    Some(
        (0..=20)
            .map(|i| mid[which] - half + f64::from(i) * 0.1 * half)
            .filter_map(|x| {
                let mut m = mid;
                m[which] = x;
                let member = read(at, pose, m, band);
                (one(&member) != one(&of_box)).then_some((x / ZERO, of_box.0, member.0))
            })
            .collect(),
    )
}

/// **A box met on the gap at the foot holds a member that is read clear at
/// its seed.** A ray passes 5 ε from a line edge, square to it, read from a
/// seed 2 ε to 14 ε along the ray: every member's ray is the same and
/// passes the edge at 5 ε. The box is carried to the closest approach and
/// meets the edge; a member seeded past `√75` ε is clear of the carrier at
/// its seed, and is not carried on. Before PR 11018 the box kept the
/// carrier's escalation, and no leaf certified on it.
#[test]
fn a_box_met_in_band_holds_no_member_read_clear_at_its_seed() {
    let band = Band::new(ZERO, 10.0 * ZERO).unwrap();
    let pose = Pose {
        base: Point3::new(1.0, 0.0, 0.0),
        u: Vec3::unit_x(),
        d: Vec3::unit_z(),
        tau: Vec3::unit_y(),
    };
    let mid = [5.0 * ZERO, 8.0 * ZERO, 0.0];
    // `None`, a box that does not certify, is as good.
    let read = apart((&edge(0), &edge(0)), &pose, (mid, 1, 6.0 * ZERO), band);
    assert_eq!(read.unwrap_or_default(), Vec::new());
}

/// **A box read clear of an ellipse holds a member that meets it.** Rays
/// that pass a 10:1 ellipse's edge at 0.7 ε, 53° off the square to it, read
/// from boxes of seeds ±1.3 ε about 17.1 ε to 17.9 ε along the ray. The middle
/// is clear and leaves nothing; the box is read clear and leaves nothing
/// since PR 11018 (the span's verdicts before); a member seeded nearer
/// meets the edge.
#[test]
fn a_box_read_clear_of_an_ellipse_holds_no_member_that_meets_it() {
    let band = Band::new(ZERO, 10.0 * ZERO).unwrap();
    let (at, boxed) = (edge::<f64>(5), edge::<Interval>(5));
    let (mut certified, mut bad) = (0, Vec::new());
    for i in 0..20 {
        let t = -0.45 + 0.045 * f64::from(i);
        let tau = at.carrier().deriv(t).normalize();
        for k in 0..16 {
            let turn = f64::from(k) * TAU / 16.0;
            let v = Vec3::unit_z().cross(tau).normalize();
            let u = v * turn.cos() + Vec3::unit_z() * turn.sin();
            let across = tau.cross(u);
            for (seed, along) in [17.1, 17.5, 17.9]
                .into_iter()
                .flat_map(|s| [(s, 0.8), (s, -0.8)])
            {
                let pose = Pose {
                    base: at.carrier().eval(t),
                    u,
                    d: (across * 0.6 + tau * along).normalize(),
                    tau,
                };
                let mid = [0.7 * ZERO, seed * ZERO, 0.0];
                let Some(apart) = apart((&at, &boxed), &pose, (mid, 1, 1.3 * ZERO), band) else {
                    continue;
                };
                certified += 1;
                let wrong = |&&(_, of_box, member): &&(f64, Said, Said)| {
                    of_box == Said::Clear && fold(member) == Said::Met
                };
                if let Some(first) = apart.iter().find(wrong) {
                    bad.push(format!(
                        "t {t:.3} turn {k} seed {seed} along {along}: {first:?}"
                    ));
                }
            }
        }
    }
    println!(
        "{certified} certified, {} read clear and a member meets",
        bad.len()
    );
    assert!(bad.is_empty(), "{:#?}", &bad[..bad.len().min(6)]);
}

/// Boxes of seeds, by what the clearance at the seed says over the box.
#[test]
fn zz_seeds() {
    let band = Band::new(ZERO, 10.0 * ZERO).unwrap();
    for (kind, name) in KINDS.iter().enumerate() {
        if matches!(kind, 11) { continue; }
        let (at, boxed) = (edge::<f64>(kind), edge::<Interval>(kind));
        let (t0, t1) = span_of(kind);
        let mut tally: BTreeMap<String, (usize, String)> = BTreeMap::new();
        let coarse = matches!(kind, 9 | 10);
        for i in 0..(if coarse { 3 } else { 8 }) { let t = t0 + (t1 - t0) * (f64::from(i) + 1.0) / if coarse { 4.0 } else { 9.0 }; let tau = at.carrier().deriv(t).normalize();
          for k in 0..(if coarse { 4 } else { 8 }) { let turn = f64::from(k) * TAU / if coarse { 4.0 } else { 8.0 }; let w = if tau.cross(Vec3::unit_z()).norm() > 0.1 { Vec3::unit_z() } else { Vec3::unit_x() }; let v = w.cross(tau).normalize(); let u = v * turn.cos() + tau.cross(v) * turn.sin(); let across = tau.cross(u);
            for lean in [0.0f64, 0.8, 0.98] { for off in [0.7, 5.0] { for seed in [3.0, 6.0, 9.0, 12.0, 15.0, 18.0, 25.0, 40.0] { for half in [0.05, 0.5, 1.3, 3.0] {
                let pose = Pose { base: at.carrier().eval(t), u, d: (across * (1.0 - lean * lean).sqrt() + tau * lean).normalize(), tau };
                let iv = |x: f64| Interval::from_bounds(x, x);
                let adv = Interval::from_bounds((seed - half) * ZERO, (seed + half) * ZERO);
                let of_box = read(&boxed, &pose, [iv(off * ZERO), adv, iv(0.0)], band);
                if !of_box.1.escalations.is_empty() { continue; }
                // the members' own distance at their seeds, square to the edge
                let far = |s: f64| (off * off + (1.0 - lean * lean) * s * s).sqrt();
                let place = if far(seed + half) < 9.0 { "wholly within" } else if far(seed - half) > 11.0 { "wholly past" } else { "about the edge" };
                let mut kinds = std::collections::BTreeSet::new();
                for g in 0..=8 { let s = seed - half + f64::from(g) * half / 4.0; kinds.insert(format!("{:?}", fold(read(&at, &pose, [off * ZERO, s * ZERO, 0.0], band).0))); }
                let one = |r: &(Said, Recorded)| (fold(r.0), r.1.clone());
                let cert = if one(&of_box) == one(&read(&at, &pose, [off * ZERO, seed * ZERO, 0.0], band)) { "CERTIFIES" } else { "parts" };
                let row = tally.entry(format!("{cert} {place}: box {:?} members {kinds:?}", fold(of_box.0))).or_insert((0, String::new()));
                row.0 += 1;
                if row.1.is_empty() { row.1 = format!("t {t:.3} turn {k} lean {lean} off {off} seed {seed} half {half}"); }
            }}}}
        }}
        println!("ZZS == {name}");
        for (k, (n, e)) in &tally { println!("ZZS    {n:5} {k}   e.g. {e}"); }
    }
}

/// Boxes that move the distance across the band's outer edge, the seed's own
/// clearance short of it at every member: what certifies past a member that
/// answers otherwise.
#[test]
fn zz_off() {
    let band = Band::new(ZERO, 10.0 * ZERO).unwrap();
    for (kind, name) in KINDS.iter().enumerate() {
        if matches!(kind, 11) { continue; }
        let (at, boxed) = (edge::<f64>(kind), edge::<Interval>(kind));
        let (t0, t1) = span_of(kind);
        let mut tally: BTreeMap<String, (usize, String)> = BTreeMap::new();
        let coarse = matches!(kind, 9 | 10);
        for i in 0..(if coarse { 3 } else { 8 }) { let t = t0 + (t1 - t0) * (f64::from(i) + 1.0) / if coarse { 4.0 } else { 9.0 }; let tau = at.carrier().deriv(t).normalize();
          for k in 0..(if coarse { 4 } else { 16 }) { let turn = f64::from(k) * TAU / if coarse { 4.0 } else { 16.0 }; let w = if tau.cross(Vec3::unit_z()).norm() > 0.1 { Vec3::unit_z() } else { Vec3::unit_x() }; let v = w.cross(tau).normalize(); let u = v * turn.cos() + tau.cross(v) * turn.sin(); let across = tau.cross(u);
            for lean in [0.0f64, 0.8, 0.98] { for off in [8.0, 9.5, 10.3, 11.0, 12.0, 14.0, 20.0, 60.0] { for seed in [0.0, 3.0, 9.0, 18.0, 40.0] { for half in [0.5, 1.3, 3.0, 10.0] {
                let pose = Pose { base: at.carrier().eval(t), u, d: (across * (1.0 - lean * lean).sqrt() + tau * lean).normalize(), tau };
                let iv = |x: f64| Interval::from_bounds(x, x);
                let args = [Interval::from_bounds((off - half) * ZERO, (off + half) * ZERO), iv(seed * ZERO), iv(0.0)];
                let of_box = read(&boxed, &pose, args, band);
                let one = |r: &(Said, Recorded)| (fold(r.0), r.1.clone());
                let witness = read(&at, &pose, [off * ZERO, seed * ZERO, 0.0], band);
                if !of_box.1.escalations.is_empty() || one(&of_box) != one(&witness) { continue; }
                let on = pose.base; let seed_box = Point3::new(iv(on.x), iv(on.y), iv(on.z)) + Vec3::new(iv(u.x), iv(u.y), iv(u.z)) * args[0] + Vec3::new(iv(pose.d.x), iv(pose.d.y), iv(pose.d.z)) * args[1];
                let short = match boxed.carrier().clearance(seed_box) { Some(c) => { use geom_core::Bounds; let e = c.ends().unwrap(); if e.hi() < 10.0 * ZERO { "seed bound short" } else if e.lo() >= 10.0 * ZERO { "seed bound past" } else { "seed bound straddles" } } None => "spline" };
                let mut kinds = std::collections::BTreeSet::new();
                for g in 0..=8 { let o = off - half + f64::from(g) * half / 4.0; kinds.insert(format!("{:?}", fold(read(&at, &pose, [o * ZERO, seed * ZERO, 0.0], band).0))); }
                let row = tally.entry(format!("{short}: CERTIFIES {:?} members {kinds:?}", fold(of_box.0))).or_insert((0, String::new()));
                row.0 += 1;
                if row.1.is_empty() { row.1 = format!("t {t:.3} turn {k} lean {lean} off {off} seed {seed} half {half}"); }
            }}}}
        }}
        println!("ZZO == {name}");
        for (k, (n, e)) in &tally { println!("ZZO    {n:5} {k}   e.g. {e}"); }
    }
}
