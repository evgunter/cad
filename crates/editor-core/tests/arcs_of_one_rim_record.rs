//! NEVER MERGE: the record of arcs on one circle, a box against its witness
//! and its other members, through `resolve::compare` as the drive reads it.
//! `RW_N=200 RW_SEED=1 cargo test -p editor-core --test arcs_of_one_rim_record -- --nocapture`
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used)]
use editor_core::resolve::{FirstTurn, Path, compare};
use geom::{Curve3, StoresFoot};
use geom_brep::curve_pair::{Span, meet};
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::sym::with_session_rules;
use geom_core::{Band, Interval, ParamSymbol, Point3, Size, Sym, SymBudget, SymRules, Vec3};
use std::collections::BTreeMap;
use std::f64::consts::TAU;

struct R(u64);
impl R {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
}
fn envn(k: &str, d: usize) -> usize {
    std::env::var(k)
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(d)
}
#[derive(Clone, Copy, Debug)]
struct P {
    pose: usize,
    r: f64,
    x: f64,
    y: f64,
    moves: usize,
    turned: f64,
}

/// The two spans, read; whether they answered.
fn read<T: StoresFoot>(p: P, t: T, o: usize) -> (bool, Recorded) {
    let k = T::from_f64;
    let z = k(0.0);
    let m = |i: usize| if p.moves == i { t } else { z };
    let (r, x, y) = (k(p.r) + m(0), k(p.x) + m(1), k(p.y) + m(2));
    let c = Point3::new(m(3), k(0.25), z);
    let u = Vec3::new(k(p.turned.cos()), k(p.turned.sin()), z);
    let ca = Curve3::circle(c, Vec3::unit_z(), Size::fixture(r), Vec3::unit_x());
    let cb = Curve3::circle(c, Vec3::unit_z(), Size::fixture(r), u);
    let full = k(TAU);
    let (a, b) = match p.pose {
        0 => ((z, x), (x, full)),
        2 => ((z, full), (z, y)),
        _ => ((z, full), (z, x)),
    };
    let off = k(p.turned);
    let (a, b) = (Span::new(&ca, a), Span::new(&cb, (b.0 - off, b.1 - off)));
    let band = Band::new(1e-9, 1e-8).unwrap();
    let bracket = Bracket::open();
    let ok = if o == 0 {
        meet(&a, &b, band).is_ok()
    } else {
        meet(&b, &a, band).is_ok()
    };
    (ok, bracket.finish())
}
fn path(r: &Recorded) -> Path<'_> {
    Path {
        verdicts: &r.verdicts,
        marks: &r.marks,
    }
}

#[test]
fn arcs_of_one_rim_record() {
    let mut rng = R(envn("RW_SEED", 1) as u64 * 17 + 3);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut shown = [0; 6];
    for i in 0..envn("RW_N", 200) {
        let p = P {
            pose: [0, 2, 4][(rng.u() * 3.0) as usize],
            r: (1 + (rng.u() * 12.0) as usize) as f64 / 8.0,
            x: rng.r(0.4, 2.0),
            y: rng.r(0.4, 3.0),
            moves: (rng.u() * 4.0) as usize,
            turned: if rng.u() < 0.5 { 0.0 } else { rng.r(-0.5, 0.5) },
        };
        let w = if i % 5 == 0 {
            0.0
        } else {
            rng.r((1e-7f64).ln(), (1e-1f64).ln()).exp()
        };
        if std::env::var("RW_ONLY").is_ok_and(|v| v != i.to_string()) {
            continue;
        }
        for o in 0..2 {
            let (ok, leaf) = with_session_rules(
                SymBudget {
                    max_terms: 48,
                    max_degree: 12,
                },
                SymRules::shipped(),
                || {
                    let (lo, hi) = (-0.5 * w, 0.5 * w);
                    read(
                        p,
                        Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi),
                        o,
                    )
                },
            )
            .0;
            let name = format!(
                "pose {}{}",
                p.pose,
                if w == 0.0 { ", a point box" } else { "" }
            );
            let mut key = if !ok {
                "refused".to_string()
            } else if !leaf.escalations.is_empty() {
                "ok, escalations left".into()
            } else {
                let (wok, witness) = read(p, 0.0, o);
                let against = |r: &Recorded| {
                    let c = compare(path(r), path(&leaf));
                    match (c.branch, c.checks) {
                        (FirstTurn::Turned(f), _) | (_, FirstTurn::Turned(f)) => {
                            format!("FLIP {} {:?}->{:?}", f.predicate, f.from, f.to)
                        }
                        _ => c.parted().map_or("alike".into(), |at| {
                            format!("PARTED {}", format!("{at:?}").split('(').next().unwrap())
                        }),
                    }
                };
                let mut said = if wok {
                    against(&witness)
                } else {
                    "witness refuses".into()
                };
                if said == "alike" {
                    let other = (0..=8)
                        .map(|s| w * (s as f64 / 8.0 - 0.5))
                        .map(|t| read(p, t, o))
                        .filter(|r| r.0)
                        .map(|r| against(&r.1))
                        .find(|s| s != "alike");
                    if let Some(other) = other {
                        said = format!("alike with the witness, another member {other}");
                    }
                }
                if said.contains("FLIP") || said.contains("PARTED") {
                    if shown[p.pose] < 1 && !said.contains("another") {
                        shown[p.pose] += 1;
                        println!(
                            "SHOWN i={i}.{o} {said} {p:?} width {w:e}; middle of a's {} b's {}",
                            p.x / 2.0,
                            (p.x + TAU) / 2.0
                        );
                        println!("--- witness");
                        read(p, 0.0, o);
                        println!("--- leaf");
                        with_session_rules(
                            SymBudget {
                                max_terms: 48,
                                max_degree: 12,
                            },
                            SymRules::shipped(),
                            || {
                                read(
                                    p,
                                    Sym::param_over(
                                        ParamSymbol::new(1),
                                        Interval::from_bounds(-0.5 * w, 0.5 * w),
                                        -0.5 * w,
                                        0.5 * w,
                                    ),
                                    o,
                                )
                            },
                        );
                    }
                }
                said
            };
            key = format!("{name}: {key}");
            *tally.entry(key).or_default() += 1;
        }
    }
    for (k, v) in &tally {
        println!("TALLY {k}: {v}");
    }
}
