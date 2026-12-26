#![allow(clippy::all, clippy::pedantic)]
//! Review probes of PR 10403 (contact read from two lengths). Run by hand.
use super::*;
use test_utils::fuzz::Rng;

#[derive(Clone, Debug)]
struct P {
    sine: Vec<f64>,
    up: Vec<Vec<f64>>,
    down: Vec<Vec<f64>>,
    ruling: Option<(Vec<f64>, f64)>,
}

fn bern(v: &[f64]) -> Bern<f64> {
    Bern(v.to_vec())
}
fn cut(v: &[f64], a: f64, b: f64) -> Vec<f64> {
    if v.len() == 1 {
        return v.to_vec();
    }
    bern(v).over(a, b).0
}
impl P {
    fn cut(&self, a: f64, b: f64) -> Self {
        let all = |f: &Vec<Vec<f64>>| f.iter().map(|x| cut(x, a, b)).collect();
        Self {
            sine: cut(&self.sine, a, b),
            up: all(&self.up),
            down: all(&self.down),
            ruling: self.ruling.as_ref().map(|(s, r)| (cut(s, a, b), *r)),
        }
    }
    fn rev(&self) -> Self {
        let r = |v: &Vec<f64>| v.iter().rev().copied().collect::<Vec<_>>();
        Self {
            sine: r(&self.sine),
            up: self.up.iter().map(r).collect(),
            down: self.down.iter().map(r).collect(),
            ruling: self.ruling.as_ref().map(|(s, a)| (r(s), *a)),
        }
    }
    fn sine_at(&self, x: f64) -> f64 {
        let prod = |f: &Vec<Vec<f64>>| f.iter().map(|b| bern(b).at(x)).product::<f64>();
        bern(&self.sine).at(x) * (prod(&self.up) / prod(&self.down)).sqrt()
    }
    fn margin(&self, x: f64) -> f64 {
        let k = self
            .ruling
            .as_ref()
            .map_or(1.0, |(s, r)| (bern(s).at(x) * r).min(1.0));
        self.sine_at(x) * k
    }
}

fn pieces<T: Decide>(ps: &[P], rows: bool, f: &mut dyn FnMut(f64) -> T) -> Vec<Piece<T>> {
    let mut out = Vec::new();
    for (k, p) in ps.iter().enumerate() {
        let from = c::<T>(k as f64);
        let mut b = |v: &Vec<f64>| Bern(v.iter().map(|&x| f(x)).collect::<Vec<T>>());
        let sine = b(&p.sine);
        let up: Vec<_> = p.up.iter().map(&mut b).collect();
        let down: Vec<_> = p.down.iter().map(&mut b).collect();
        let squares = vec![Bern::constant(T::one())];
        let mut piece = Piece::first(
            k as u32,
            ParamMap::Affine(from, from + T::one()),
            sine,
            (up, down),
            Regular::ByConstruction,
        );
        if let Some((s, r)) = &p.ruling {
            piece.rulings.push(Ruling {
                scale: Bern(s.iter().map(|&x| c(x)).collect()),
                arm: geom_core::test_support::fixture_lever(c(*r)),
            });
        }
        piece.facing = Some(Facing {
            form: Bern::constant(c(-1.0)),
            squares,
        });
        if rows && !piece.down.is_empty() {
            let squares = piece.down[1..].to_vec();
            piece.runs = vec![WallRun {
                across: T::one(),
                squares,
                weight: Bern::constant(T::one()),
            }];
        }
        out.push(piece);
    }
    out
}

type Log = Vec<(geom_core::Predicate, Sign)>;

fn class<T: Decide>(cover: Vec<Piece<T>>) -> (&'static str, Log, bool) {
    let br = geom_core::k_stats::Bracket::open();
    let got = decide_cover(cover, unit_arms(), None, band());
    let log = br.finish();
    let s = match got {
        Ok(Contact::Crossing(k)) if k.sign == NonzeroSign::Positive => "+",
        Ok(Contact::Crossing(_)) => "-",
        Ok(Contact::Touching) => "touch",
        Ok(Contact::Mixed { .. } | Contact::Crossings) => "mixed",
        Err(_) => "open",
    };
    (
        s,
        log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect(),
        !log.escalations.is_empty(),
    )
}

fn draw(rng: &mut Rng) -> Vec<P> {
    let e = band().zero();
    let n = 1 + rng.below(3);
    let kind = rng.below(4);
    let ruled = rng.below(4) == 0;
    let mut last: Option<f64> = None;
    (0..n)
        .map(|_| {
            let deg = rng.below(6);
            let coef = |rng: &mut Rng| {
                let m = match (kind, rng.below(4)) {
                    (_, 0) => 0.0,
                    (0, _) => rng.log_uniform(0.2, 3.0),
                    (1, _) => rng.log_uniform(1.0, 60.0),
                    (2, _) => rng.log_uniform(0.2, 1e4),
                    _ => rng.log_uniform(0.2, 1e8),
                };
                let s = if rng.below(4) == 0 { -1.0 } else { 1.0 };
                m * s * e
            };
            let mut sine: Vec<f64> = (0..=deg).map(|_| coef(rng)).collect();
            if let Some(l) = last {
                sine[0] = l;
            }
            last = sine.last().copied();
            let forms = |rng: &mut Rng, n: usize| -> Vec<Vec<f64>> {
                (0..n)
                    .map(|_| {
                        let d = rng.below(5);
                        (0..=d).map(|_| rng.log_uniform(1e-4, 2.0)).collect()
                    })
                    .collect()
            };
            let nu = rng.below(2);
            let nd = rng.below(3);
            let ruling = ruled.then(|| {
                let a = if rng.below(2) == 0 {
                    0.0
                } else {
                    rng.range(0.0, 1.0)
                };
                let s = if rng.below(2) == 0 {
                    vec![a, 1.0]
                } else {
                    vec![1.0, a]
                };
                (s, rng.log_uniform(0.05, 2.0))
            });
            P {
                sine,
                up: forms(rng, nu),
                down: forms(rng, nd),
                ruling,
            }
        })
        .collect()
}

fn lengths(ps: &[P]) -> (f64, f64) {
    let (mut hi, mut lo) = (0.0_f64, 0.0_f64);
    for p in ps {
        for i in 0..=600 {
            let m = p.margin(f64::from(i) / 600.0);
            hi = hi.max(m);
            lo = lo.min(m);
        }
    }
    (hi, -lo)
}

fn refine(rng: &mut Rng, ps: &[P]) -> Vec<P> {
    ps.iter()
        .flat_map(|p| {
            let mut at = vec![0.0, 1.0];
            for _ in 0..rng.below(4) {
                at.push(rng.range(0.02, 0.98));
            }
            at.sort_by(f64::total_cmp);
            at.windows(2).map(|w| p.cut(w[0], w[1])).collect::<Vec<_>>()
        })
        .collect()
}

/// Claims 1, 2, 3 at f64.
#[test]
fn rp_classes_against_sampled_lengths() {
    let mut rng = test_utils::fuzz::start("rp_classes");
    let e = band().zero();
    let mut count = std::collections::BTreeMap::<String, usize>::new();
    let mut shown = std::collections::BTreeMap::<String, usize>::new();
    let n = std::env::var("RP_N")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(20000);
    let mut dump = String::new();
    for _ in 0..n {
        let ps = draw(&mut rng);
        let rows = rng.below(2) == 0 && ps[0].ruling.is_none();
        let read = |ps: &[P]| class(pieces::<f64>(ps, rows, &mut |x| x)).0;
        let got = read(&ps);
        let (hi, lo) = lengths(&ps);
        let (hi, lo) = (hi / e, lo / e);
        dump += &format!("{got} {hi:.4} {lo:.4} rows={rows} {ps:?}\n");
        let bad = match got {
            "+" => hi < 9.99 || lo > 1.0001,
            "-" => lo < 9.99 || hi > 1.0001,
            "touch" => hi.max(lo) > 1.0001,
            "mixed" => hi < 9.99 || lo < 9.99,
            _ => false,
        };
        let note = |k: String,
                    count: &mut std::collections::BTreeMap<String, usize>,
                    shown: &mut std::collections::BTreeMap<String, usize>,
                    m: String| {
            *count.entry(k.clone()).or_default() += 1;
            let s = shown.entry(k.clone()).or_default();
            if *s < 2 {
                *s += 1;
                println!("{k}: {m}");
            }
        };
        *count.entry(format!("class {got}")).or_default() += 1;
        if bad {
            note(
                format!("WRONG {got}"),
                &mut count,
                &mut shown,
                format!("{hi} {lo} rows={rows} {ps:?}"),
            );
        }
        let truth = if hi > 25.0 && lo < 0.4 {
            "+"
        } else if lo > 25.0 && hi < 0.4 {
            "-"
        } else if hi.max(lo) < 0.4 {
            "touch"
        } else if hi > 25.0 && lo > 25.0 {
            "mixed"
        } else {
            "?"
        };
        if truth != "?" {
            *count.entry(format!("clear {truth}")).or_default() += 1;
            if truth != got {
                note(
                    format!("MISSED {truth} as {got} rows={rows}"),
                    &mut count,
                    &mut shown,
                    format!("{hi} {lo} {ps:?}"),
                );
            }
        }
        let fine = refine(&mut rng, &ps);
        let rev: Vec<P> = ps.iter().rev().map(P::rev).collect();
        for (how, other) in [("knot", read(&fine)), ("reversal", read(&rev))] {
            if other != got {
                let k = if other == "open" || got == "open" {
                    "opens"
                } else {
                    "FLIPS"
                };
                note(
                    format!("{how} {k} rows={rows}"),
                    &mut count,
                    &mut shown,
                    format!("{got} -> {other}; {hi} {lo} {ps:?}"),
                );
            }
        }
    }
    panic!("{count:#?}");
    if let Ok(f) = std::env::var("RP_DUMP") {
        std::fs::write(f, dump).unwrap();
    }
}

/// Claim 4.
#[test]
fn rp_box_and_member() {
    let mut rng = test_utils::fuzz::start("rp_box");
    let e = band().zero();
    let mut count = std::collections::BTreeMap::<String, usize>::new();
    let mut shown = std::collections::BTreeMap::<String, usize>::new();
    let n: usize = std::env::var("RP_N")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(20000);
    for _ in 0..n / 2 {
        let ps = draw(&mut rng);
        let rows = rng.below(2) == 0 && ps[0].ruling.is_none();
        let rel = rng.log_uniform(1e-8, 0.2);
        let abs = rng.log_uniform(1e-4, 2.0) * e;
        let seed = rng.next_u64();
        // every coefficient a box about its number, the forms kept positive
        let mut boxed = |x: f64| {
            if x == 0.0 {
                c(0.0)
            } else {
                let w = (rel * x.abs()).min(if x.abs() < 1e-4 {
                    abs.max(rel * x.abs())
                } else {
                    f64::MAX
                });
                Interval::from_bounds(x - w, x + w)
            }
        };
        let cover = pieces::<Interval>(&ps, rows, &mut boxed);
        let fold = |c: Vec<Piece<Interval>>, s| {
            opens_from_ends(
                c,
                Folded {
                    sign: s,
                    senses_agree: true,
                    ends: Ends::Vertices,
                },
                unit_arms(),
                None,
                band(),
            )
            .is_ok()
        };
        let (cls, log, open) = class(cover.clone());
        if open {
            *count.entry("box open".into()).or_default() += 1;
            continue;
        }
        *count.entry(format!("box {cls}")).or_default() += 1;
        let sign = if cls == "+" {
            NonzeroSign::Positive
        } else {
            NonzeroSign::Negative
        };
        let folded = (cls == "+" || cls == "-").then(|| fold(cover, sign));
        for m in 0..3_u64 {
            let mut r = Rng::from_seed(seed ^ (m + 1).wrapping_mul(0x9e37_79b9));
            let mut mem = |x: f64| {
                if x == 0.0 {
                    0.0
                } else {
                    let w = (rel * x.abs()).min(if x.abs() < 1e-4 {
                        abs.max(rel * x.abs())
                    } else {
                        f64::MAX
                    });
                    [x - w, x + w, x, r.range(x - w, x + w)][r.below(4)]
                }
            };
            let cover = pieces::<f64>(&ps, rows, &mut mem);
            let got = class(cover.clone());
            let ruled = ps[0].ruling.is_some();
            let mut note = |k: String| {
                *count.entry(k.clone()).or_default() += 1;
                let s = shown.entry(k.clone()).or_default();
                if *s < 2 {
                    *s += 1;
                    println!(
                        "{k}: rel {rel:e} abs {abs:e} rows={rows} {ps:?}\n  box {log:?}\n  member {got:?}"
                    );
                }
            };
            if got.0 != cls {
                note(format!("CLASS box {cls} member {}", got.0));
            } else if got.1 != log || got.2 {
                note(format!("RECORD {cls} ruled={ruled}"));
            }
            if folded == Some(true) {
                let ok = opens_from_ends(
                    cover,
                    Folded {
                        sign,
                        senses_agree: true,
                        ends: Ends::Vertices,
                    },
                    unit_arms(),
                    None,
                    band(),
                )
                .is_ok();
                note(format!("fold ok box, member ok={ok}"));
            }
        }
    }
    panic!("{count:#?}");
}

/// Claim 5: what is taken as opening from an end, against samples.
#[test]
fn rp_fold_against_samples() {
    let mut rng = test_utils::fuzz::start("rp_fold");
    let e = band().zero();
    let (mut taken, mut wrong, mut flips, mut worst) = (0, 0, 0, 0.0_f64);
    let n: usize = std::env::var("RP_N")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(20000);
    for _ in 0..n {
        let mut ps = draw(&mut rng);
        ps.iter_mut().for_each(|p| p.ruling = None);
        let read = |ps: &[P]| {
            let cover = pieces::<f64>(ps, false, &mut |x| x);
            match class(cover.clone()).0 {
                "+" => Some(
                    opens_from_ends(
                        cover,
                        Folded {
                            sign: NonzeroSign::Positive,
                            senses_agree: true,
                            ends: Ends::Vertices,
                        },
                        unit_arms(),
                        None,
                        band(),
                    )
                    .is_ok(),
                ),
                _ => None,
            }
        };
        let got = read(&ps);
        let fine = read(&refine(&mut rng, &ps));
        if got.is_some() && fine.is_some() && got != fine {
            flips += 1;
            if flips < 3 {
                println!("FOLD FLIP {got:?} cut {fine:?} {ps:?}");
            }
        }
        if got != Some(true) {
            continue;
        }
        taken += 1;
        let at: Vec<f64> = ps
            .iter()
            .flat_map(|p| (0..=400).map(move |i| p.sine_at(f64::from(i) / 400.0) / e))
            .collect();
        let closed = |it: &mut dyn Iterator<Item = &f64>| -> Vec<f64> {
            let mut top = f64::MIN;
            it.map(|&q| {
                top = top.max(q);
                top - q
            })
            .collect()
        };
        let a = closed(&mut at.iter());
        let mut b = closed(&mut at.iter().rev());
        b.reverse();
        let bad = (0..at.len())
            .filter(|&i| at[i] < 9.9)
            .map(|i| a[i].min(b[i]))
            .fold(0.0, f64::max);
        if bad > 1.01 {
            wrong += 1;
            if wrong < 4 {
                println!("FOLD WRONG closes by {bad} eps: {ps:?}");
            }
        }
        worst = worst.max(bad);
    }
    panic!("fold: taken {taken}, wrong {wrong}, flips by a cut {flips}, worst {worst}");
}
