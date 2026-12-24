//! Review probes: sides read against an orientation known by construction.
#![allow(clippy::all, clippy::pedantic, clippy::restriction)]

use super::*;
use test_utils::fuzz::Rng;

const TAU: f64 = core::f64::consts::TAU;

/// Angles ascending and radii, about `c`: a loop that runs counterclockwise
/// and that every ray from `c` meets once.
fn star_of(rng: &mut Rng, n: usize, r: f64, jag: f64) -> Vec<(f64, f64)> {
    let turn = rng.range(0.0, TAU);
    (0..n)
        .map(|i| {
            let a = turn + TAU * (i as f64 + rng.range(-0.3, 0.3)) / n as f64;
            (a, r * rng.range(1.0 - jag, 1.0))
        })
        .collect()
}

fn at(c: P, shear: [f64; 2], (a, r): (f64, f64)) -> P {
    // A map of positive determinant keeps the sense.
    let (x, y) = (r * a.cos(), r * a.sin());
    [c[0] + x * shear[0] + y * shear[1], c[1] + y]
}

fn loop_of(c: P, shear: [f64; 2], star: &[(f64, f64)], curved: Option<&mut Rng>) -> Vec<Piece<f64>> {
    let n = star.len();
    let mut rng = curved;
    (0..n)
        .map(|i| {
            let (a, b) = (star[i], star[(i + 1) % n]);
            let b = if b.0 < a.0 { (b.0 + TAU, b.1) } else { b };
            match rng.as_mut() {
                None => seg(at(c, shear, a), at(c, shear, b)),
                Some(rng) => {
                    let m = (0.5 * (a.0 + b.0), 0.5 * (a.1 + b.1) * rng.range(0.7, 1.3));
                    let w = rng.range(0.4, 2.5);
                    curve(&[(at(c, shear, a), 1.0), (at(c, shear, m), w), (at(c, shear, b), 1.0)])
                }
            }
        })
        .collect()
}

fn sheared() -> NurbsSurface<f64> {
    // x = u² + 0.02u + 0.9v, y = v, z bumps: uneven speed, sheared, curved.
    let n = 5;
    let t = |i: usize| i as f64 / (n - 1) as f64;
    let grid: Vec<Vec<_>> = (0..n)
        .map(|i| {
            (0..n)
                .map(|j| {
                    let (u, v) = (t(i), t(j));
                    [u.powi(3) + 0.01 * u + 0.9 * v, v, 0.5 * (3.0 * u).sin() * (2.0 * v).cos()]
                })
                .collect()
        })
        .collect();
    surface((&[0.0, 0.5, 1.0], 2), (&[0.0, 0.5, 1.0], 2), &grid)
}

#[derive(Default, Debug)]
struct Tally {
    right: usize,
    wrong: Vec<String>,
    thin: usize,
    thin_fat: Vec<String>,
    crosses: Vec<String>,
    other: Vec<String>,
    split: Vec<String>,
}

impl Tally {
    fn take(&mut self, what: &str, want: Sign, fat: bool, got: Result<Sign, SideUnread>) {
        match got {
            Ok(s) if s == want => self.right += 1,
            Ok(_) => self.wrong.push(what.to_string()),
            Err(SideUnread::Thin(_)) => {
                self.thin += 1;
                if fat {
                    self.thin_fat.push(what.to_string());
                }
            }
            Err(SideUnread::Crosses) => self.crosses.push(what.to_string()),
            Err(e) => self.other.push(format!("{what}: {e:?}")),
        }
    }
    fn report(&self, name: &str) {
        eprintln!(
            "PROBE {name}: right {}, WRONG {}, thin {}, thin-though-fat {}, crosses {}, other {}, f64/Interval split {}",
            self.right,
            self.wrong.len(),
            self.thin,
            self.thin_fat.len(),
            self.crosses.len(),
            self.other.len(),
            self.split.len()
        );
        for (k, l) in [
            ("WRONG", &self.wrong),
            ("thin-fat", &self.thin_fat),
            ("crosses", &self.crosses),
            ("other", &self.other),
            ("split", &self.split),
        ] {
            for s in l.iter().take(12) {
                eprintln!("  {k}: {s}");
            }
        }
    }
}

fn stated(ls: &[Vec<Piece<f64>>]) -> Vec<Stated<f64>> {
    ls.iter().map(|l| (l.clone(), vec![])).collect()
}

/// Simple loops of known sense on open charts, both scalars.
#[test]
fn probe_q_known_senses_on_open_charts() {
    let e = eps();
    let sheets: Vec<(&str, NurbsSurface<f64>, f64)> = vec![
        ("plane", plane(0.0, 1.0), 1.0),
        ("dome", dome(3, [0.0, 1.0], [0.0, 1.0]), 1.0),
        ("folded", folded(0.3), 1.0),
        ("sheared", sheared(), 0.01),
        ("bent", Bent::new(0.01, 5.0, 1.0).sheet, 0.01),
    ];
    let mut rng = Rng::from_seed(0x51DE_0001);
    let mut tally = Tally::default();
    let cases: usize = std::env::var("PROBE_Q_CASES").ok().and_then(|s| s.parse().ok()).unwrap_or(600);
    for case in 0..cases {
        let (name, sheet, least_speed) = &sheets[case % sheets.len()];
        let scale = [0.25, 1e-3, 1e-6, 300.0 * e, 30.0 * e, 8.0 * e, 4.0 * e, 2.5 * e][case / 5 % 8];
        let r = scale / least_speed.max(1e-9) * if scale > 0.2 { *least_speed } else { 1.0 };
        let r = r.min(0.25);
        let n = 3 + rng.below(22);
        let jag = [0.1, 0.5, 0.9][rng.below(3)];
        let star = star_of(&mut rng, n, r, jag);
        let shear = [1.0, rng.range(-0.9, 0.9)];
        let c = [rng.range(0.3, 0.7), rng.range(0.3, 0.7)];
        let curved = rng.below(2) == 0;
        let outline = loop_of(c, shear, &star, curved.then_some(&mut rng));
        let mut loops = vec![outline];
        let holed = rng.below(3) == 0;
        if holed {
            let small: Vec<_> = star.iter().map(|&(a, r)| (a, 0.3 * r)).collect();
            loops.push(back(&loop_of(c, shear, &small, None)));
        }
        let turned = rng.below(2) == 0;
        if turned {
            loops = loops.iter().map(|l| back(l)).collect();
        }
        let want = if turned { Sign::Negative } else { Sign::Positive };
        // Fat: the star's least radius, less the hole, is tens of ε in space
        // at the chart's least speed.
        let room = scale * (1.0 - jag) * if holed { 0.2 } else { 0.5 };
        let fat = room > 20.0 * e && n <= 12 && !curved && *name != "folded";
        let what = format!("case {case} {name} r={r:e} n={n} jag={jag} curved={curved} holed={holed} turned={turned}");
        let on = On::open(sheet);
        let a = on.read([0.0; 2], &stated(&loops), witness(), |x| x);
        tally.take(&format!("f64 {what}"), want, fat, a);
        if case % 3 == 0 {
            let b = on.read([0.0; 2], &stated(&loops), witness(), Interval::from_f64);
            tally.take(&format!("Interval {what}"), want, fat, b);
            if a.is_ok() != b.is_ok() {
                tally.split.push(format!("{what}: {a:?} / {b:?}"));
            }
        }
    }
    tally.report("open charts");
    assert!(tally.wrong.is_empty(), "{:?}", tally.wrong);
}

/// Loops on a chart closed along `u`: closed loops anywhere in the cover,
/// holes a period away, and wound pairs.
#[test]
fn probe_q_known_senses_on_a_closed_channel() {
    let mut rng = Rng::from_seed(0x51DE_0002);
    let mut tally = Tally::default();
    let cases: usize = std::env::var("PROBE_Q_CASES").ok().and_then(|s| s.parse().ok()).unwrap_or(600);
    for case in 0..cases {
        let (u0, p) = [(0.0, 1.0), (3.0, 2.5), (-7.1, 0.37), (1.0e3, 1.0)][case % 4];
        let sheet = round_the_axis(u0, p, false);
        let turned = rng.below(2) == 0;
        let want = if turned { Sign::Negative } else { Sign::Positive };
        let mut loops;
        let wound;
        let what;
        if case / 4 % 2 == 0 {
            // A closed loop somewhere in the cover, its hole in another copy.
            let n = 3 + rng.below(12);
            let star = star_of(&mut rng, n, 0.3, 0.5);
            let c = [u0 + p * rng.range(-1.0, 2.0), 0.5];
            let wide = [p / TAU.max(1.0) * 1.0, 0.0];
            let curved = rng.below(2) == 0;
            let squeeze: Vec<_> = star.clone();
            // u is squeezed by the period over the girth so the loop is under a period wide.
            let lp = |c: P, s: &[(f64, f64)], rng: Option<&mut Rng>| {
                let l = loop_of([0.0, 0.0], [1.0, 0.0], s, rng);
                l.iter()
                    .map(|pc| Piece {
                        net: pc.net.iter().map(|&[x, y, w]| [x * wide[0] + c[0] * w, y + c[1] * w, w]).collect(),
                    })
                    .collect::<Vec<_>>()
            };
            loops = vec![lp(c, &squeeze, curved.then_some(&mut rng))];
            let holed = rng.below(2) == 0;
            let copy = rng.below(4) as f64 - 1.0;
            if holed {
                let small: Vec<_> = star.iter().map(|&(a, r)| (a, 0.3 * r)).collect();
                loops.push(back(&lp([c[0] + copy * p, c[1]], &small, None)));
            }
            wound = None;
            what = format!("case {case} closed u0={u0} p={p} c={c:?} n={n} curved={curved} holed={holed} copy={copy} turned={turned}");
        } else {
            // A floor that runs +u and a roof that runs -u, each a zigzag
            // from its own start; the band between them is on their left.
            let zig = |rng: &mut Rng, v: f64, amp: f64, from: f64, n: usize| -> Vec<P> {
                (0..=n)
                    .map(|i| {
                        let dv = if i == 0 || i == n { 0.0 } else { rng.range(-amp, amp) };
                        [u0 + p * (from + i as f64 / n as f64), v + dv]
                    })
                    .collect()
            };
            let chain = |pts: &[P]| -> Vec<Piece<f64>> { pts.windows(2).map(|w| seg(w[0], w[1])).collect() };
            let (nf, nr) = (1 + rng.below(9), 1 + rng.below(9));
            let (f0, r0) = (rng.range(-1.5, 1.5), rng.range(-1.5, 1.5));
            let floor = chain(&zig(&mut rng, 0.2, 0.1, f0, nf));
            let roof = back(&chain(&zig(&mut rng, 0.8, 0.1, r0, nr)));
            loops = vec![floor, roof];
            let holed = rng.below(2) == 0;
            if holed {
                let h = u0 + p * rng.range(-2.0, 2.0);
                let hole = polygon(&[[h, 0.4], [h, 0.6], [h + 0.2 * p, 0.6], [h + 0.2 * p, 0.4]]);
                loops.push(hole);
            }
            wound = Some(Channel::U);
            what = format!("case {case} wound u0={u0} p={p} f0={f0} r0={r0} nf={nf} nr={nr} holed={holed} turned={turned}");
        }
        if turned {
            loops = loops.iter().map(|l| back(l)).collect();
        }
        let on = On { chart: &sheet, periods: [Some(p), None], wound };
        let a = on.read([u0, 0.0], &stated(&shift(&loops, u0)), witness(), |x| x);
        tally.take(&format!("f64 {what}"), want, true, a);
        if case % 3 == 0 {
            let b = on.read([u0, 0.0], &stated(&shift(&loops, u0)), witness(), Interval::from_f64);
            tally.take(&format!("Interval {what}"), want, true, b);
        }
        // The mirrored chart, wound along v.
        let other = swapped(&sheet);
        let on = On { chart: &other, periods: [None, Some(p)], wound: wound.map(|_| Channel::V) };
        let mirrored: Vec<_> = shift(&loops, u0).iter().map(|l| transposed(l)).collect();
        let m = on.read([0.0, u0], &stated(&mirrored), witness(), |x| x);
        tally.take(&format!("f64 mirrored {what}"), want.flip(), true, m);
    }
    tally.report("closed channel");
    assert!(tally.wrong.is_empty(), "{:?}", tally.wrong);
}

/// Chains are held about the chart's start.
fn shift(loops: &[Vec<Piece<f64>>], u0: f64) -> Vec<Vec<Piece<f64>>> {
    loops
        .iter()
        .map(|l| {
            l.iter()
                .map(|pc| Piece { net: pc.net.iter().map(|&[x, y, w]| [x - u0 * w, y, w]).collect() })
                .collect()
        })
        .collect()
}

/// A gear: `teeth` teeth that point inwards, of pitch `pitch` along a
/// circle, starting at a valley (on the circle) or at a tip.
fn gear(teeth: usize, pitch: f64, depth: f64, from_tip: bool) -> Vec<P> {
    let big = teeth as f64 * pitch / TAU;
    let n = 2 * teeth;
    (0..n)
        .map(|i| {
            let i = if from_tip { i + 1 } else { i };
            let a = TAU * i as f64 / n as f64;
            let r = if i % 2 == 0 { big } else { big - depth };
            [1.0 + r * a.cos(), 1.0 + r * a.sin()]
        })
        .collect()
}

/// Faces with a wide middle that only corners touch: which the search finds.
#[test]
fn probe_q_gears() {
    let e = eps();
    let chart = plane(0.0, 2.0);
    let on = On::open(&chart);
    for teeth in [20, 100, 128, 129, 150, 200, 256, 257, 300, 400, 513, 700, 1000] {
        for pitch in [1.5, 3.0] {
            for from_tip in [false, true] {
                let p = gear(teeth, pitch * e, pitch * e, from_tip);
                let t = std::time::Instant::now();
                let read = on.read([0.0; 2], &stated(&[polygon(&p)]), witness(), |x| x);
                let wide = teeth as f64 * pitch / TAU - pitch;
                eprintln!(
                    "PROBE gear teeth {teeth} pitch {pitch}ε from_tip {from_tip}: middle {wide:.0}ε clear, read {:?} in {:?}",
                    read.map_err(|e| match e { SideUnread::Thin(_) => "Thin".to_string(), o => format!("{o:?}") }),
                    t.elapsed()
                );
            }
        }
    }
}

/// A corridor 1.5ε wide of many short edges with one wide room.
#[test]
fn probe_q_corridor_with_a_room() {
    let e = eps();
    let chart = plane(0.0, 2.0);
    let on = On::open(&chart);
    let (mut read, mut missed) = (0, Vec::new());
    for n in [100usize, 140, 300, 601, 640, 1000, 2000] {
        for k0 in [3usize, 6, 11, 17, 26, 37, 51] {
            let seg_len = 2.0 * e;
            let top = |i: usize| -> P {
                let x = 0.5 + i as f64 * seg_len;
                let room = i > k0 && i < k0 + 6;
                [x, 1.0 + if room { 8.0 * e } else { 0.75 * e }]
            };
            let mut p: Vec<P> = (0..=n).map(|i| { let t = top(i); [t[0], 2.0 - t[1]] }).collect();
            p.extend((0..=n).rev().map(top));
            let got = on.read([0.0; 2], &stated(&[polygon(&p)]), witness(), |x| x);
            match got {
                Ok(Sign::Positive) => read += 1,
                other => missed.push(format!("n={n} k0={k0}: {:?}", other.map_err(|e| matches!(e, SideUnread::Thin(_))))),
            }
        }
    }
    eprintln!("PROBE corridor: read {read}, missed {}: {missed:?}", missed.len());
}

/// **A face reads whichever corner its loop is stated from.** A gear of 150
/// teeth that point inwards, each 1.5ε at the pitch, holds a disc 34ε clear
/// at its middle that only the tips touch. Stated from a tip it reads; stated
/// from a valley every corner looked from is a valley (`clear_point::spread`
/// steps by two over 300 edges), and it reads `Thin`.
///
/// Red at `57b00f41`: the valley start is `Thin`.
#[test]
#[ignore = "red at the frozen head: the search's spread misses every tip"]
fn probe_q_a_gear_reads_whichever_corner_it_is_stated_from() {
    let e = eps();
    let chart = plane(0.0, 2.0);
    let on = On::open(&chart);
    for from_tip in [true, false] {
        let p = gear(150, 1.5 * e, 1.5 * e, from_tip);
        let read = on.read([0.0; 2], &stated(&[polygon(&p)]), witness(), |x| x);
        assert_eq!(read, Ok(Sign::Positive), "stated from a tip: {from_tip}");
    }
}

/// A figure of eight whose second lobe is under 2ε wide, or is beside no
/// place looked from: what is answered.
#[test]
fn probe_q_a_small_second_lobe() {
    let e = eps();
    let chart = plane(0.0, 2.0);
    let on = On::open(&chart);
    for lobe in [0.2, 30.0 * e, 4.0 * e, 1.5 * e] {
        // The square lobe at (0.5, 0.5) runs counterclockwise, and through
        // (1, 1) into a second lobe that runs clockwise.
        let p = vec![
            [0.5, 0.5],
            [1.0, 0.5],
            [1.0, 1.0],
            [1.0, 1.0 + lobe],
            [1.0 + lobe, 1.0 + lobe],
            [1.0 + lobe, 1.0],
            [1.0, 1.0],
            [0.5, 1.0],
        ];
        let read = on.read([0.0; 2], &stated(&[polygon(&p)]), witness(), |x| x);
        eprintln!(
            "PROBE eight, second lobe {:.1}ε: {:?}",
            lobe / e,
            read.map_err(|e| match e {
                SideUnread::Thin(_) => "Thin".to_string(),
                o => format!("{o:?}"),
            })
        );
    }
}
