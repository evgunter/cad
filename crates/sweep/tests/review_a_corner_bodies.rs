//! **Ordinary solids meeting at one corner**: two prisms whose footprints
//! each have a corner at one common point, its two edges lines or arcs
//! leaving along the eight compass directions or a hair off them, so that
//! edges leave together, tangent and bending apart, or crossing. Stacked,
//! flush, one through the other and one half as high, every operation
//! both ways round, against the footprints' own areas.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_4, TAU};
use std::collections::BTreeMap;

use geom_core::{Affine3, Arc2, Point2, Tol, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, Body};

use crate::common::differential::{Judgement, Verdict, judged};

fn tol() -> Tol {
    Tol::witness()
}

type P = (f64, f64);

/// A corner at the origin swept counterclockwise from its first edge to
/// its second: each edge's heading, its curvature (positive to its left)
/// and its length.
#[derive(Clone, Copy, Debug)]
pub struct Corner {
    pub edges: [(f64, f64, f64); 2],
    /// The radius of the polygon that closes it.
    pub out: f64,
}

/// The point `s` along an edge, and its chord's start.
fn along((h, k, _): (f64, f64, f64), s: f64) -> P {
    if k == 0.0 {
        return (s * h.cos(), s * h.sin());
    }
    let r = 1.0 / k;
    let a = h + s * k;
    (r * (a.sin() - h.sin()), r * (h.cos() - a.cos()))
}

fn centre((h, k, _): (f64, f64, f64)) -> P {
    (-h.sin() / k, h.cos() / k)
}

fn angle(p: P) -> f64 {
    p.1.atan2(p.0)
}

impl Corner {
    /// The footprint, as segments and as a fine polygon.
    fn outline(&self) -> (Vec<(Point2<f64>, Segment<f64>)>, Vec<P>) {
        let [a, b] = self.edges;
        let (pa, pb) = (along(a, a.2), along(b, b.2));
        let arc = |e: (f64, f64, f64), sweep: f64| {
            if e.1 == 0.0 {
                Segment::Line
            } else {
                let c = centre(e);
                Segment::Arc(Arc2 {
                    centre: Point2::new(c.0, c.1),
                    radius: (1.0 / e.1).abs(),
                    sweep,
                })
            }
        };
        let mut chain = vec![(Point2::new(0.0, 0.0), arc(a, a.1 * a.2))];
        let mut fine: Vec<P> = (0..200)
            .map(|i| along(a, a.2 * f64::from(i) / 200.0))
            .collect();
        let line = |p: P, chain: &mut Vec<_>, fine: &mut Vec<P>| {
            chain.push((Point2::new(p.0, p.1), Segment::Line));
            fine.push(p);
        };
        line(pa, &mut chain, &mut fine);
        let (from, to) = (angle(pa), angle(pb));
        // The turn from one end to the other, a whole one where the corner
        // is a cusp's outside.
        let mut turn = (to - from).rem_euclid(TAU);
        let mid = (b.0 - a.0).rem_euclid(TAU);
        if turn < 1e-3 && mid > 3.0 {
            turn += TAU;
        }
        if turn > 0.9 {
            let n = (turn / 1.1).ceil() as i32;
            for i in 0..=n {
                let t = from + turn * f64::from(i) / f64::from(n);
                line(
                    (self.out * t.cos(), self.out * t.sin()),
                    &mut chain,
                    &mut fine,
                );
            }
        }
        chain.push((Point2::new(pb.0, pb.1), arc(b, -b.1 * b.2)));
        fine.extend(
            (1..=200)
                .rev()
                .map(|i| along(b, b.2 * f64::from(i) / 200.0)),
        );
        (chain, fine)
    }

    fn body(&self, z0: f64, h: f64) -> Result<AtRestBody<f64>, String> {
        let outline: ProfileLoop<f64> = RawLoop::new(self.outline().0);
        let profile = Profile::new(SketchPlane::<f64>::xy(), vec![outline])
            .validate(tol())
            .map_err(|e| format!("profile {e:?}"))?;
        let depth = Extrusion::Distance {
            depth: h,
            side: ExtrudeSide::Along,
        };
        let body: Body<f64> = (*extrude(&profile, depth, tol())
            .map_err(|e| format!("extrude {e:?}"))?
            .body)
            .clone();
        let up = Affine3::translation(Vec3::new(0.0, 0.0, z0));
        let moved = topo::transform_rigid(&body, &geom_core::test_support::rigid(&up, tol()))
            .map_err(|e| format!("move {e:?}"))?;
        std::panic::catch_unwind(|| topo::test_support::finished("a prism", moved, tol()))
            .map_err(|e| format!("finish {:?}", e.downcast_ref::<String>()))
    }
}

fn spans(p: &[P], y: f64) -> Vec<f64> {
    let mut xs: Vec<f64> = (0..p.len())
        .filter_map(|i| {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            ((a.1 > y) != (b.1 > y)).then(|| a.0 + (y - a.1) * (b.0 - a.0) / (b.1 - a.1))
        })
        .collect();
    xs.sort_by(f64::total_cmp);
    xs
}

/// The areas of each footprint and of what they share, by scan lines.
fn areas(a: &[P], b: &[P]) -> (f64, f64, f64) {
    let n = 40_000;
    let h = 3.2 / f64::from(n);
    let mut sum = (0.0, 0.0, 0.0);
    for i in 0..n {
        let y = -1.6 + h * (f64::from(i) + 0.5) + 1e-9;
        let (xa, xb) = (spans(a, y), spans(b, y));
        let len = |x: &[f64]| x.chunks_exact(2).map(|c| c[1] - c[0]).sum::<f64>();
        sum.0 += h * len(&xa);
        sum.1 += h * len(&xb);
        for p in xa.chunks_exact(2) {
            for q in xb.chunks_exact(2) {
                sum.2 += h * (p[1].min(q[1]) - p[0].max(q[0])).max(0.0);
            }
        }
    }
    sum
}

/// A small generator whose stream is its own, so that two checkouts read
/// one list of poses.
struct Draw(u64);
impl Draw {
    fn next(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) % n as u64) as usize
    }
}

fn corner(d: &mut Draw, tilt: f64, out: f64, long: f64) -> Corner {
    let bends = [0.0, 0.0, 0.7, -0.7, 1.6, -1.6, 1.0, -1.0];
    let mut edge = |l: f64| {
        let h = FRAC_PI_4 * d.next(8) as f64;
        (h + tilt, bends[d.next(8)], l)
    };
    Corner {
        edges: [edge(long), edge(long * 0.83)],
        out,
    }
}

/// Every operation of two prisms, `b` seated by `seat`, as `sweep_poses`
/// prints and tallies them.
#[derive(Default)]
struct Ran {
    wrong: Vec<String>,
    tally: BTreeMap<String, usize>,
}

const SEATS: [(f64, f64); 4] = [(-0.5, 0.5), (0.0, 1.0), (-0.5, 2.0), (0.0, 0.5)];

impl Ran {
    fn pair(&mut self, name: &str, a: &Corner, b: &Corner, seat: usize) {
        if std::env::var("REVIEW_A_ONLY").is_ok_and(|only| !name.starts_with(&only)) {
            return;
        }
        let (z0, h) = SEATS[seat];
        let (x, y) = match (a.body(0.0, 1.0), b.body(z0, h)) {
            (Ok(x), Ok(y)) => (x, y),
            (x, y) => {
                let e: String = x.err().or(y.err()).unwrap().chars().take(60).collect();
                println!("POSE {name}: NO {e}");
                *self
                    .tally
                    .entry(format!("no operand {}", &e[..e.len().min(30)]))
                    .or_default() += 1;
                return;
            }
        };
        let (sa, sb, sab) = areas(&a.outline().1, &b.outline().1);
        let over = (z0 + h).min(1.0) - z0.max(0.0);
        let v = (sa, sb * h, sab * over.max(0.0));
        let run = std::panic::AssertUnwindSafe(|| {
            crate::common::differential::every_op_both_orders(&x, &y, v, tol())
        });
        let Ok(ops) = std::panic::catch_unwind(run) else {
            println!("POSE {name}: PANIC");
            self.wrong.push(format!("{name}: panicked"));
            return;
        };
        for (op, r, want) in ops {
            let why = r.as_ref().err().map(|e| format!("  ERR {e:?}\n  SAID {e}"));
            let j = judged(r, None, tol());
            // A body whose contacts the validator cannot read at rest is
            // held to its volume and its other checks.
            let unread = j.line.contains("t2=true t3p=false cert=true operand=true");
            let word = match j.verdict {
                Verdict::Refused => {
                    if std::env::var("REVIEW_A_ONLY").is_ok() {
                        println!("{}", why.unwrap());
                    }
                    j.line.chars().take(110).collect()
                }
                Verdict::EmptyUnjudged | Verdict::Unjudged => {
                    self.held(name, op, &j, want, "RIGHT")
                }
                Verdict::Bad if unread => self.held(name, op, &j, want, "RIGHT, unread at rest"),
                _ => {
                    self.wrong.push(format!("{name} {op}: {}", j.line));
                    format!("BAD {}", j.line)
                }
            };
            println!("POSE {name} {op}: {word}");
            *self
                .tally
                .entry(word.chars().take(60).collect())
                .or_default() += 1;
        }
    }

    fn held(&mut self, name: &str, op: &str, j: &Judgement, want: f64, right: &str) -> String {
        if (j.volume.unwrap() - want).abs() < 4e-4 {
            return right.into();
        }
        self.wrong
            .push(format!("{name} {op}: {} want {want}", j.line));
        format!("WRONG {} want {want:.6}", j.line)
    }

    fn done(self, label: &str) {
        println!("{label}: {:#?}", self.tally);
        let wrong = self.wrong;
        assert!(
            wrong.is_empty(),
            "{} wrong\n{}",
            wrong.len(),
            wrong.join("\n")
        );
    }
}

/// Runs `cases` poses, printing one line each for a checkout to be read
/// against another, and holds every body built to its footprints' areas.
fn sweep_poses(label: &str, seed: u64, cases: usize, tilt: f64) {
    let mut d = Draw(seed);
    let mut ran = Ran::default();
    for case in 0..cases {
        let a = corner(&mut d, 0.0, 1.0, 0.61);
        let mut b = corner(&mut d, tilt, 1.37, 0.47);
        // Half the poses share an edge's heading by construction.
        if case % 2 == 0 {
            let k = d.next(2);
            b.edges[k].0 = a.edges[d.next(2)].0 + tilt;
        }
        let seat = d.next(4);
        let name = format!("{label} {case:03} z{seat} {:?} | {:?}", a.edges, b.edges);
        ran.pair(&name, &a, &b, seat);
    }
    ran.done(label);
}

/// **The outside of a cusp**, whose edges leave along one tangent and hold
/// all but a sliver of the turn: its two tangents a hair past each other
/// either way, by less than the edges' order turns on, against a second
/// prism with a corner there.
#[test]
fn the_outside_of_a_cusp_whose_tangents_cross() {
    let mut d = Draw(31);
    let mut ran = Ran::default();
    for case in 0..24 {
        let a = corner(&mut d, 0.0, 1.0, 0.61);
        let h = FRAC_PI_4 * d.next(8) as f64;
        // The first edge bends left and the second right, so the corner
        // swept from the first to the second is all but the sliver between.
        let bends = [(1.0, -0.7), (1.6, 0.0), (0.0, -1.0), (1.0, 0.7)][d.next(4)];
        let seat = d.next(4);
        for t in [0.0, 1e-6, -1e-6, 2e-5, -2e-5] {
            let b = Corner {
                edges: [(h, bends.0, 0.47), (h + t, bends.1, 0.39)],
                out: 1.37,
            };
            let name = format!(
                "cusp {case:03} z{seat} t{t:e} {:?} | {:?}",
                a.edges, b.edges
            );
            ran.pair(&name, &a, &b, seat);
        }
    }
    ran.done("cusp");
}

#[test]
fn prisms_meeting_at_a_corner_along_common_headings() {
    sweep_poses("square", 7, 120, 0.0);
}

#[test]
fn prisms_meeting_at_a_corner_a_hair_off_common_headings() {
    sweep_poses("hair", 8, 80, 1e-7);
}

#[test]
fn prisms_meeting_at_a_corner_at_the_bands_edge() {
    sweep_poses("edge", 9, 80, 3e-9);
}

/// The area of the polygon `p` on the side `n·x > c`.
fn cut_area(p: &[P], n: P, c: f64) -> f64 {
    let side = |q: P| n.0 * q.0 + n.1 * q.1 - c;
    let mut out: Vec<P> = Vec::new();
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        let (sa, sb) = (side(a), side(b));
        if sa >= 0.0 {
            out.push(a);
        }
        if (sa > 0.0 && sb < 0.0) || (sa < 0.0 && sb > 0.0) {
            let t = sa / (sa - sb);
            out.push((a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1)));
        }
    }
    crate::common::differential::area(&out)
}

/// **A corner cut through**: one prism split by planes through its corner,
/// upright and leaning, along the headings its edges leave on and between
/// them. A third of the corners are cusps or the outside of one.
fn sweep_splits(label: &str, seed: u64, cases: usize, tilt: f64) {
    let mut d = Draw(seed);
    let mut wrong = Vec::new();
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for case in 0..cases {
        let mut a = corner(&mut d, 0.0, 1.0, 0.61);
        if case % 3 == 0 {
            a.edges[1].0 = a.edges[0].0;
        }
        let Ok(body) = a.body(0.0, 1.0) else {
            continue;
        };
        let fine = a.outline().1;
        for turn in 0..8 {
            let h = FRAC_PI_4 * f64::from(turn) / 2.0 + tilt;
            for lean in [0.0, 0.4] {
                let name = format!("{label} {case:03} {:?} [{turn} {lean}]", a.edges);
                if std::env::var("REVIEW_A_ONLY").is_ok_and(|only| !name.starts_with(&only)) {
                    continue;
                }
                let n = Vec3::new(
                    -h.sin() * f64::cos(lean),
                    h.cos() * f64::cos(lean),
                    f64::sin(lean),
                );
                let plane = topo::test_support::split_plane(geom_core::Point3::origin(), n, tol());
                let want = if lean == 0.0 {
                    cut_area(&fine, (n.x, n.y), 0.0)
                } else {
                    let m = 400;
                    (0..m)
                        .map(|i| (f64::from(i) + 0.5) / f64::from(m))
                        .map(|z| cut_area(&fine, (n.x, n.y), -n.z * z) / f64::from(m))
                        .sum()
                };
                let all = crate::common::differential::area(&fine);
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    topo::split(&body, &plane, tol())
                }));
                let word = match r {
                    Err(_) => {
                        wrong.push(format!("{name}: panicked"));
                        "PANIC".to_owned()
                    }
                    Ok(Err(e)) => {
                        let s = format!("{e:?}");
                        if std::env::var("REVIEW_A_ONLY").is_ok() {
                            println!("  ERR {s}\n  SAID {e}");
                        }
                        format!("ERR {}", s.chars().take(150).collect::<String>())
                    }
                    Ok(Ok(s)) => {
                        let v = |part: &topo::splitting::SplitPart<f64>| {
                            part.body().map_or(0.0, |b| {
                                topo::test_support::pinned_volume("a side", b, tol()).volume
                            })
                        };
                        let (up, down) = (v(&s.above), v(&s.below));
                        if (up - want).abs() < 4e-4 && (up + down - all).abs() < 4e-4 {
                            "RIGHT".into()
                        } else {
                            let w = format!("WRONG {up} and {down}, want {want} of {all}");
                            wrong.push(format!("{name}: {w}"));
                            w
                        }
                    }
                };
                println!("POSE {name} A ∖ B: {word}");
                *tally.entry(word.chars().take(110).collect()).or_default() += 1;
            }
        }
    }
    println!("{label}: {tally:#?}");
    assert!(
        wrong.is_empty(),
        "{} wrong\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn a_prism_split_through_its_corner() {
    sweep_splits("split", 21, 60, 0.0);
}

#[test]
fn a_prism_split_a_hair_off_its_corners_headings() {
    sweep_splits("splithair", 22, 40, 1e-7);
}

#[test]
fn a_prism_split_a_band_off_its_corners_headings() {
    sweep_splits("splitedge", 23, 40, 3e-9);
}
