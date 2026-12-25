//! **A draw, not a row, and not for merging as it is**: `carrier_walk` over
//! a box against its members at `f64` (nine across each box, both ends
//! among them). It asserts nothing and prints what it counts.
//!
//! Run, from `crates/topo` (some 6 minutes, and 11 with the switch, in a
//! debug build):
//!
//! ```text
//! CAD_FUZZ_SEED=0x7 cargo test -p topo --lib zz_draw -- --nocapture
//! CAD_FUZZ_SEED=0x7 DR_ENDS=1 cargo test -p topo --lib zz_draw -- --nocapture
//! ```
//!
//! `DR_ENDS=1` turns on a trial cure in `spline_trim::Patch::extent`: a cell
//! is sized by the hull of its points' `structure_ends`. Without it the size
//! is main's, NaN for any coordinate whose enclosure is wider than a point.
//! `zz_path` prints the size and floor down one path of cells, `zz_probe`
//! what single walks answer.
//!
//! What it showed at seed 0x7, main -> switch on, of the boxes drawn:
//!
//! - OFF (the point moved off the sheet through ε and Kε): 270 boxes,
//!   answered 24 -> 60, with nothing left open 12 -> 12.
//! - FOLD (two sheets under 2ε apart): 252 boxes, 91 -> 125, 4 -> 4.
//! - CREASE: 180 boxes, 110 -> 110, 0 -> 0.
//! - SIZE (the chart scaled about the foot): 108 boxes, none answered either
//!   way, so **nothing is shown where the chart moves**.
//!
//! No answer was of another kind than a member's, and no member refused
//! beside a box that answered. In FOLD and CREASE some 50 boxes name a foot
//! on the other sheet than one of their members does, each with a reading
//! left open. One seed, at ε = 1e-9 alone.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code)]
use super::rows::{ruled, twisted};
use super::*;
use geom_core::k_stats::Bracket;
use geom_core::{Interval, Vec3};
use test_utils::fuzz;

/// What a walk said: its kind, and which sheet its foot is on.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Said {
    kind: &'static str,
    uv: Option<(f64, f64)>,
}

fn said(r: &Reading) -> Option<Said> {
    Some(match r {
        Reading::In(f) => Said {
            kind: "in",
            uv: Some(f.uv),
        },
        Reading::Out => Said {
            kind: "out",
            uv: None,
        },
        Reading::OffCarrier => Said {
            kind: "off",
            uv: None,
        },
        Reading::Unsettled(_) => return None,
    })
}

struct Family<'a> {
    what: String,
    /// The chart and the point at a parameter, at any scalar.
    f: &'a dyn Fn(f64) -> (NurbsSurface<f64>, Point3<f64>),
    b: &'a dyn Fn(Interval) -> (NurbsSurface<Interval>, Point3<Interval>),
    /// The sheet of a chart point.
    sheet: &'a dyn Fn((f64, f64)) -> usize,
    band: Band,
}
fn walk<T: Decide<Value = T>>(
    (chart, q): (NurbsSurface<T>, Point3<T>),
    band: Band,
) -> Option<Said> {
    let cells = bezier_cells(&chart).unwrap();
    said(&carrier_walk(&chart, &cells, q, band, Caps::READ, |_| {
        Side::In
    }))
}
#[derive(Default, Debug)]
struct Found {
    boxes: usize,
    answered: usize,
    clean: usize,
    wrong: usize,
    beside_refusal: usize,
    clean_beside_refusal: usize,
    other_foot: usize,
    other_sheet: usize,
    clean_other_sheet: usize,
    shown: Vec<String>,
}
impl Found {
    fn read(&mut self, f: &Family<'_>, at: f64, half: f64) {
        self.boxes += 1;
        let frame = Bracket::open();
        let over = walk((f.b)(Interval::from_bounds(at - half, at + half)), f.band);
        let open = frame.finish().escalations.len();
        let Some(over) = over else { return };
        self.answered += 1;
        self.clean += usize::from(open == 0);
        let (mut wrong, mut refused, mut foot, mut sheet) = (None, None, false, None);
        for k in -4..=4 {
            let x = at + half * f64::from(k) / 4.0;
            match walk((f.f)(x), f.band) {
                None => refused = refused.or(Some(x)),
                Some(m) => {
                    if m.kind != over.kind {
                        wrong = Some((x, m));
                    }
                    foot |= m.uv != over.uv;
                    if let (Some(a), Some(b)) = (m.uv, over.uv)
                        && (f.sheet)(a) != (f.sheet)(b)
                    {
                        sheet = Some((x, a, b));
                    }
                }
            }
        }
        self.wrong += usize::from(wrong.is_some());
        self.beside_refusal += usize::from(refused.is_some());
        self.clean_beside_refusal += usize::from(refused.is_some() && open == 0);
        self.other_foot += usize::from(foot);
        self.other_sheet += usize::from(sheet.is_some());
        self.clean_other_sheet += usize::from(sheet.is_some() && open == 0);
        if (wrong.is_some() || refused.is_some() || sheet.is_some()) && self.shown.len() < 6 {
            self.shown.push(format!("{} at {at:e} ± {half:e}: {over:?} open {open}; wrong {wrong:?} refused {refused:?} sheet {sheet:?}", f.what));
        }
    }
    fn turns(&mut self, f: &Family<'_>, (lo, hi): (f64, f64), steps: u32, halves: &[f64]) {
        let kind = |x: f64| walk((f.f)(x), f.band).map(|s| (s.kind, s.uv.map(f.sheet)));
        let at = |k: u32| lo + (hi - lo) * f64::from(k) / f64::from(steps);
        let mut prev = kind(at(0));
        for k in 0..steps {
            let next = kind(at(k + 1));
            if next != prev {
                let (mut a, mut b) = (at(k), at(k + 1));
                for _ in 0..60 {
                    let m = 0.5 * (a + b);
                    if kind(m) == prev { a = m } else { b = m }
                }
                for &half in halves {
                    for off in [-3.0, -1.01, -0.99, -0.5, 0.0, 0.5, 0.99, 1.01, 3.0] {
                        self.read(f, b + off * half, half);
                    }
                }
            }
            prev = next;
        }
    }
}
fn iv(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}
fn lift(c: &NurbsSurface<f64>) -> NurbsSurface<Interval> {
    c.fixture_at(iv)
}
fn pt(p: Point3<f64>) -> Point3<Interval> {
    p.map(iv)
}

#[test]
fn zz_draw() {
    let mut rng = fuzz::start("spline region members");
    let eps = 1e-9;
    let band = Band::new(eps, 10.0 * eps).unwrap();
    // Size: the chart scaled about the foot, the point d·ε off it.
    let mut size = Found::default();
    for _ in 0..fuzz::scaled(5) {
        let c = rng.range(-0.8, 0.8);
        let (u, v) = (rng.range(0.1, 0.9), rng.range(0.1, 0.9));
        let chart = twisted(c);
        let foot = chart.eval(u, v);
        let n = Vec3::new(-c * v, -c * u, 1.0).normalize();
        for d in [0.9, 0.96, 0.98, 0.995] {
            let q = foot + n * (d * eps);
            size.turns(
                &Family {
                    what: format!("size c {c:.3} uv {u:.4},{v:.4} d {d}"),
                    f: &|x| (chart.map_points(|p| foot + (p - foot) * (1.0 + x)), q),
                    b: &|x| {
                        (
                            lift(&chart).map_points(|p| pt(foot) + (p - pt(foot)) * (iv(1.0) + x)),
                            pt(q),
                        )
                    },
                    sheet: &|_| 0,
                    band,
                },
                (-0.45, 0.45),
                24,
                &[1e-6, 1e-3],
            );
        }
    }
    println!("ZZ SIZE {size:#?}");
    // Off: the point moved along the normal through ε and Kε.
    let mut off = Found::default();
    for _ in 0..fuzz::scaled(5) {
        let c = [0.0, 0.5][rng.below(2)];
        let (u, v) = (rng.range(0.1, 0.9), rng.range(0.1, 0.9));
        let chart = twisted(c);
        let foot = chart.eval(u, v);
        let n = Vec3::new(-c * v, -c * u, 1.0).normalize();
        off.turns(
            &Family {
                what: format!("off c {c:.3} uv {u:.4},{v:.4}"),
                f: &|x| (chart.clone(), foot + n * (x * eps)),
                b: &|x| (lift(&chart), pt(foot) + n.map(iv) * (x * iv(eps))),
                sheet: &|_| 0,
                band,
            },
            (0.0, 14.0),
            60,
            &[1e-3, 0.05, 0.4],
        );
    }
    println!("ZZ OFF {off:#?}");
    // Fold: two sheets h apart, the point moved from one to the other.
    let mut fold = Found::default();
    let mut crease = Found::default();
    for _ in 0..fuzz::scaled(5) {
        let h = rng.range(0.1, 1.9) * eps;
        let chart = ruled(&[(1.0, 0.0), (0.0, 0.0), (1.0, h)]);
        let (x0, y0) = (rng.range(-0.9, 0.9), rng.range(0.1, 0.9));
        fold.turns(
            &Family {
                what: format!("fold h {:.3}ε at {x0:.4},{y0:.4}", h / eps),
                f: &|x| (chart.clone(), Point3::new(x0, y0, x * eps)),
                b: &|x| (lift(&chart), Point3::new(iv(x0), iv(y0), x * iv(eps))),
                sheet: &|uv| usize::from(uv.1 > 0.5),
                band,
            },
            (-1.5, 3.0),
            24,
            &[1e-3, 0.05],
        );
        let chart = ruled(&[(1.0, 0.0), (0.0, 0.0), (0.0, 1.0)]);
        crease.turns(
            &Family {
                what: format!("crease at {x0:.4}"),
                f: &|x| (chart.clone(), Point3::new(x0, x * eps, 0.3 * eps)),
                b: &|x| {
                    (
                        lift(&chart),
                        Point3::new(iv(x0), x * iv(eps), iv(0.3 * eps)),
                    )
                },
                sheet: &|uv| usize::from(uv.1 > 0.5),
                band,
            },
            (-3.0, 14.0),
            30,
            &[1e-3, 0.05],
        );
    }
    println!("ZZ FOLD {fold:#?}\nZZ CREASE {crease:#?}");
}

#[test]
fn zz_probe() {
    let eps = 1e-9;
    let band = Band::new(eps, 10.0 * eps).unwrap();
    for (what, chart, foot, n) in [
        (
            "level",
            twisted(0.0),
            Point3::new(0.3, 0.6, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ),
        (
            "twisted",
            twisted(0.5),
            twisted(0.5).eval(0.3, 0.6),
            Vec3::new(-0.3, -0.15, 1.0).normalize(),
        ),
    ] {
        for off in [0.0, 0.5, 0.95, 5.0, 12.0, 1e3, 1e8] {
            let q = foot + n * (off * eps);
            let cells = bezier_cells(&chart).unwrap();
            println!(
                "ZP {what} {off} f64: {:?}",
                carrier_walk(&chart, &cells, q, band, Caps::READ, |_| Side::In)
            );
            for half in [0.0, 1e-3, 0.03, 0.3] {
                let c = lift(&chart);
                let cells = bezier_cells(&c).unwrap();
                let d = Interval::from_bounds((off - half) * eps, (off + half) * eps);
                let q = pt(foot) + n.map(iv) * d;
                let visits = std::cell::Cell::new(0usize);
                let got = carrier_walk(&c, &cells, q, band, Caps::READ, |_| {
                    visits.set(visits.get() + 1);
                    Side::In
                });
                println!(
                    "ZP {what} {off} ± {half}: placed {} floor0 {:?} -> {}",
                    visits.get(),
                    cells[0].floor(q).value(),
                    format!("{got:?}").chars().take(260).collect::<String>()
                );
            }
        }
    }
}

fn path<T: Decide<Value = T> + core::fmt::Debug>(
    tag: &str,
    chart: &NurbsSurface<T>,
    q: Point3<T>,
    to: (f64, f64),
) {
    let mut cell = bezier_cells(chart).unwrap().remove(0);
    for depth in 0..34 {
        let (cu, cv) = cell.rect.centre();
        if depth % 4 == 0 || depth > 24 {
            let at = chart.eval_at(cu, cv);
            println!(
                "ZQ {tag} {depth} extent {:e} floor {:?} mid {:?}",
                cell.extent(),
                cell.floor(q).value(),
                (at - q).norm()
            );
        }
        let ((a, b), (c, d)) = cell.quartered();
        cell = [a, b, c, d]
            .into_iter()
            .find(|c| {
                c.rect.u.0 <= to.0 && to.0 <= c.rect.u.1 && c.rect.v.0 <= to.1 && to.1 <= c.rect.v.1
            })
            .unwrap();
    }
}
#[test]
fn zz_path() {
    let chart = twisted(0.5);
    let q = chart.eval(0.3, 0.6);
    path("f64", &chart, q, (0.3, 0.6));
    path("box", &lift(&chart), pt(q), (0.3, 0.6));
    for (tag, caps) in [
        ("read", Caps::READ),
        (
            "more cells",
            Caps {
                cells: 1 << 17,
                pieces: PIECE_VISITS,
            },
        ),
    ] {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let c = lift(&chart);
        let cells = bezier_cells(&c).unwrap();
        let frame = Bracket::open();
        let got = carrier_walk(&c, &cells, pt(q), band, caps, |_| Side::In);
        let log = frame.finish();
        println!(
            "ZQ {tag}: verdicts {} escalations {} -> {}",
            log.verdicts.len(),
            log.escalations.len(),
            format!("{got:?}").chars().take(200).collect::<String>()
        );
        let frame = Bracket::open();
        let got = carrier_walk(
            &chart,
            &bezier_cells(&chart).unwrap(),
            q,
            band,
            caps,
            |_| Side::In,
        );
        let log = frame.finish();
        println!(
            "ZQ {tag} f64: verdicts {} escalations {} -> {}",
            log.verdicts.len(),
            log.escalations.len(),
            format!("{got:?}").chars().take(200).collect::<String>()
        );
    }
}
