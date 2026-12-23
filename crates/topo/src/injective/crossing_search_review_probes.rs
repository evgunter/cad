//! REVIEW PROBES of PR 9857 (the crossing proof's search). Not rows of the
//! unit: a reviewer's falsification attempts.

use super::*;
use geom_core::Tol;
use std::cell::Cell;

type Range = (f64, f64);

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the witness band")
}

struct Lcg(u64);
impl Lcg {
    /// Uniform in (0, 1).
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
    fn sym(&mut self) -> f64 {
        2.0 * self.next() - 1.0
    }
}

/// A scalar of a family: `x ± w`, or the member at `x + k·w`.
#[derive(Clone, Copy)]
enum Pick {
    Family,
    Member(u64),
}

struct Build {
    pick: Pick,
    n: Cell<u64>,
}

impl Build {
    fn s(&self, x: f64, w: f64) -> Interval {
        let i = self.n.get();
        self.n.set(i + 1);
        match self.pick {
            Pick::Family => Interval::from_bounds(x - w, x + w),
            Pick::Member(k) => {
                // A per-scalar choice of -1, 0, 1 hashed from (k, i).
                let h = (k.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ i.wrapping_mul(0xD1B5_4A32_D192_ED03))
                    .wrapping_mul(0x94D0_49BB_1331_11EB)
                    >> 61;
                let d = [-1.0, 0.0, 1.0, 1.0, -1.0, 0.5, -0.5, 0.0][h as usize];
                let v = (x + d * w).clamp(x - w, x + w);
                Interval::from_bounds(v, v)
            }
        }
    }
    fn p(&self, o: [f64; 3], w: f64) -> Point3<Interval> {
        Point3::new(self.s(o[0], w), self.s(o[1], w), self.s(o[2], w))
    }
}

fn pt(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}

fn frame(o: Point3<Interval>, z: [f64; 3], x: [f64; 3]) -> geom::Frame<Interval> {
    geom::Frame::new(
        o,
        Vec3::new(pt(z[0]), pt(z[1]), pt(z[2])),
        Vec3::new(pt(x[0]), pt(x[1]), pt(x[2])),
    )
}

const KINDS: [&str; 6] = ["plane", "cylinder", "cone", "sphere", "torus", "nurbs"];

fn surface(kind: &str, o: [f64; 3], w: f64, b: &Build) -> Surface<Interval> {
    let f = frame(b.p(o, w), [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    match kind {
        "plane" => Surface::Plane { frame: f },
        "cylinder" => Surface::Cylinder {
            frame: f,
            radius: geom::Radius::fixture(b.s(1.0, w), Tol::witness()),
        },
        "cone" => Surface::Cone {
            frame: f,
            half_angle: geom::HalfAngle::fixture(b.s(0.5, w.min(0.1))),
        },
        "sphere" => Surface::Sphere {
            frame: f,
            radius: geom::Radius::fixture(b.s(1.0, w), Tol::witness()),
        },
        "torus" => Surface::Torus {
            frame: f,
            ring: geom::RingTorus::fixture(b.s(2.0, w), b.s(0.5, w.min(0.1)), Tol::witness()),
        },
        "nurbs" => {
            use geom_core::spline::{KnotVector, Knots};
            let knots = |k: Vec<f64>, degree: usize| {
                Knots::from(KnotVector::clamped(k, degree).unwrap()).fixture_at(Interval::from_f64)
            };
            // Quadratic in u with a C0 crease at u = 0.5, linear in v.
            let row = [(0.0, 0.0), (0.25, 0.1), (0.5, 0.0), (0.75, 0.25), (1.0, 0.5)];
            let points: Vec<Point3<Interval>> = row
                .iter()
                .flat_map(|&(x, y)| {
                    [
                        b.p([o[0] + x, o[1] + y, o[2]], w),
                        b.p([o[0] + x, o[1] + y + 0.2, o[2] + 1.0], w),
                    ]
                })
                .collect();
            let weights = vec![pt(1.0); points.len()];
            Surface::Nurbs(std::sync::Arc::new(
                geom::NurbsSurface::new(
                    knots(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2),
                    knots(vec![0.0, 0.0, 1.0, 1.0], 1),
                    points,
                    weights,
                )
                .unwrap(),
            ))
        }
        _ => unreachable!(),
    }
}

/// The carriers `passes` reads (`plane`, `cylinder`), about `o`.
fn psi(kind: &str, o: [f64; 3], dir: [f64; 3], w: f64, b: &Build) -> Psi {
    match kind {
        "plane" => Psi::Carrier(Implicit::Plane {
            o: b.p(o, w),
            n: Vec3::new(b.s(dir[0], w), b.s(dir[1], w), b.s(dir[2], w)),
        }),
        "cylinder" => {
            // An exact unit axis among the coordinate axes.
            let (z, x) = if dir[0].abs() >= dir[1].abs() && dir[0].abs() >= dir[2].abs() {
                ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0])
            } else if dir[1].abs() >= dir[2].abs() {
                ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0])
            } else {
                ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0])
            };
            let f = frame(b.p(o, w), z, x);
            Psi::Carrier(Implicit::Cylinder {
                o: f.origin(),
                axis: f.axis_unit(),
                r: b.s(0.75, w),
            })
        }
        _ => unreachable!(),
    }
}

fn point_value(s: &Surface<Interval>, psi: &Psi, at: (f64, f64)) -> Option<Interval> {
    psi.value(s.rect_enclosure((at.0, at.0), (at.1, at.1)))
        .filter(|v| v.is_certified())
}

/// **P1. `over_segment` holds `psi` at every sampled point of the segment,
/// at every sampled member**: every surface kind, plane and cylinder
/// carriers, segments long, tiny, axis-parallel, far from the origin,
/// through poles, the apex, the spline's crease, and the cylinder
/// carrier's axis. Runs in a debug build, so `meet`'s assertion is armed.
#[test]
fn probe_over_segment_holds_every_member() {
    let mut rng = Lcg(0x5EED_CAFE);
    let (mut read_n, mut none_n, mut tighter, mut worst) = (0usize, 0usize, 0usize, 0.0f64);
    let mut fails: Vec<String> = Vec::new();
    for round in 0..6000 {
        let kind = KINDS[round % KINDS.len()];
        let ck = ["plane", "cylinder"][(round / KINDS.len()) % 2];
        let far = [0.0, 0.0, 0.0, 1.0e3, 1.0e6][round % 5];
        let w = [0.0, 0.0, 1e-9, 1e-6, 1e-3, 5e-2][(round / 7) % 6];
        let o = [far + rng.sym(), rng.sym() - far, rng.sym()];
        // The carrier near the surface.
        let co = [o[0] + rng.sym(), o[1] + rng.sym(), o[2] + 0.5 * rng.sym()];
        let dir = [rng.sym(), rng.sym(), rng.sym()];
        let fam = Build {
            pick: Pick::Family,
            n: Cell::new(0),
        };
        let (s, c) = (surface(kind, o, w, &fam), psi(ck, co, dir, w, &fam));
        let members: Vec<(Surface<Interval>, Psi)> = (0..5u64)
            .map(|k| {
                let m = Build {
                    pick: Pick::Member(k + 1),
                    n: Cell::new(0),
                };
                (surface(kind, o, w, &m), psi(ck, co, dir, w, &m))
            })
            .collect();
        for _ in 0..6 {
            let len = [1.0, 0.3, 1e-2, 1e-6, 1e-12, 1e-15][(rng.next() * 6.0) as usize % 6];
            let (lo, hi) = match kind {
                "nurbs" => (0.0, 1.0),
                "cone" => (-1.5, 1.5),
                _ => (-3.5, 3.5),
            };
            let span = hi - lo;
            let mut a = (lo + span * rng.next(), lo + span * rng.next());
            // Now and then at a special place: 0 (seam, apex), a pole, the crease.
            match (rng.next() * 8.0) as usize {
                0 => a.0 = 0.0,
                1 => a.1 = 0.0,
                2 => a.1 = core::f64::consts::FRAC_PI_2,
                3 => a.0 = 0.5,
                _ => {}
            }
            let mut d = (len * rng.sym() * span, len * rng.sym() * span);
            match (rng.next() * 6.0) as usize {
                0 => d.0 = 0.0,
                1 => d.1 = 0.0,
                _ => {}
            }
            let clamp = |x: f64| if kind == "nurbs" { x.clamp(0.0, 1.0) } else { x };
            let b = (clamp(a.0 + d.0), clamp(a.1 + d.1));
            let Some(read) = over_segment(&s, &c, (a, b)) else {
                none_n += 1;
                continue;
            };
            if !read.is_certified() {
                none_n += 1;
                continue;
            }
            read_n += 1;
            let rect = s.rect_enclosure((a.0.min(b.0), a.0.max(b.0)), (a.1.min(b.1), a.1.max(b.1)));
            if let Some(bx) = c.value(rect).filter(|v| v.is_certified()) {
                tighter += usize::from(read.hi() - read.lo() < bx.hi() - bx.lo());
            }
            for (k, (ms, mc)) in members.iter().enumerate() {
                for i in 0..=32 {
                    let t = f64::from(i) / 32.0;
                    let at = (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1));
                    let Some(v) = point_value(ms, mc, at) else {
                        continue;
                    };
                    let out = (read.lo() - v.hi()).max(v.lo() - read.hi());
                    if out > 0.0 {
                        worst = worst.max(out);
                        if fails.len() < 12 {
                            fails.push(format!(
                                "{kind} vs {ck} w={w:e} far={far:e} {a:?}->{b:?} member {k} t={t}: {v:?} outside {read:?} by {out:e}"
                            ));
                        }
                    }
                }
            }
        }
    }
    eprintln!("P1: read {read_n}, unread {none_n}, tighter than the box {tighter}, worst miss {worst:e}");
    assert!(fails.is_empty(), "misses (worst {worst:e}): {fails:#?}");
}

/// **P1b. A segment through the cylinder carrier's axis** (the kink of
/// `dist − r`), and one grazing it: read against samples.
#[test]
fn probe_over_segment_at_the_carriers_axis() {
    let fam = Build {
        pick: Pick::Family,
        n: Cell::new(0),
    };
    let s = surface("plane", [0.0, 0.0, 0.0], 0.0, &fam);
    let mut fails = Vec::new();
    for off in [0.0, 1e-12, 1e-9, 1e-6, 1e-3] {
        // Axis along x at y = 0.25, z = off.
        let c = psi("cylinder", [0.0, 0.25, off], [1.0, 0.0, 0.0], 0.0, &fam);
        for (a, b) in [
            ((0.1, 0.0), (0.1, 0.5)),
            ((0.1, 0.0), (0.4, 0.5)),
            ((0.1, 0.2), (0.4, 0.3)),
            ((0.1, 0.24), (0.1, 0.26)),
            ((0.1, 0.25), (0.1, 0.5)),
            ((0.1, 0.0), (0.1, 0.25)),
            ((0.3, 0.25 - 1e-9), (0.1, 0.25 + 1e-9)),
        ] {
            let Some(read) = over_segment(&s, &c, (a, b)) else {
                continue;
            };
            for i in 0..=1000 {
                let t = f64::from(i) / 1000.0;
                let at = (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1));
                let v = point_value(&s, &c, at).expect("a point");
                if !(read.lo() <= v.hi() && v.lo() <= read.hi()) {
                    fails.push(format!("off {off:e} {a:?}->{b:?} t={t}: {v:?} outside {read:?}"));
                    break;
                }
            }
        }
    }
    assert!(fails.is_empty(), "{fails:#?}");
}

/// What the search answers for `value`, and how many pieces it read.
fn searched(value: &impl Fn(Range) -> Interval) -> (Option<Range>, usize) {
    let read = Cell::new(0);
    let met = where_it_meets(
        |s| {
            read.set(read.get() + usize::from(s.0 < s.1));
            Some(value(s))
        },
        band(),
    )
    .expect("the value certifies");
    (met, read.get())
}

/// **P2. The interval is a superset for values that are sound and not
/// inclusion-monotone**: a random piecewise-linear `f` from above the band
/// to below it, read over a piece as its exact range, a family's width,
/// and a slop hashed from the piece (so a parent may read tighter than its
/// child). Every sampled parameter the family can meet the carrier at lies
/// in the interval, and the interval is never empty.
#[test]
fn probe_the_interval_is_a_superset_for_unmonotone_values() {
    let past = band().escalate();
    let mut rng = Lcg(0xFEED_F00D);
    let (mut most, mut fam_stops) = (0usize, 0usize);
    for round in 0..4000 {
        let n = 2 + (rng.next() * 6.0) as usize;
        let scale = [3.0 * past, 30.0 * past, 1e-3, 1.0][round % 4];
        let mut ys: Vec<f64> = (0..=n).map(|_| scale * rng.sym()).collect();
        ys[0] = scale + 2.0 * past + scale * rng.next();
        ys[n] = -(scale + 2.0 * past + scale * rng.next());
        let w = [0.0, 0.0, 0.3 * past, 3.0 * past, 1e-4, 0.3 * scale][(round / 4) % 6];
        let slop_scale = [0.0, 0.5 * past, 5.0 * past, 0.1 * scale][(round / 24) % 4];
        let f = |t: f64| {
            let x = t * n as f64;
            let i = (x.floor() as usize).min(n - 1);
            ys[i] + (x - i as f64) * (ys[i + 1] - ys[i])
        };
        let value = |s: Range| {
            let (mut lo, mut hi) = (f(s.0).min(f(s.1)), f(s.0).max(f(s.1)));
            for i in 0..=n {
                let t = i as f64 / n as f64;
                if s.0 <= t && t <= s.1 {
                    lo = lo.min(ys[i]);
                    hi = hi.max(ys[i]);
                }
            }
            let h = (s.0.to_bits() ^ s.1.to_bits().rotate_left(17))
                .wrapping_mul(0x9E37_79B9_7F4A_7C15);
            let (sl, sh) = (
                ((h >> 11) & 0xFFFF) as f64 / 65_536.0,
                ((h >> 31) & 0xFFFF) as f64 / 65_536.0,
            );
            // Rounding slack so the float `f` is held.
            let pad = 1e-12 * scale;
            Interval::from_bounds(
                lo - w - sl * slop_scale - pad,
                hi + w + sh * slop_scale + pad,
            )
        };
        let (met, read) = searched(&value);
        most = most.max(read);
        let Some((low, high)) = met else {
            panic!("round {round}: a path that changes side meets nothing");
        };
        for i in 0..=50_000 {
            let t = f64::from(i) / 50_000.0;
            let y = f(t);
            // The family can be within the band here.
            if y - w < past && y + w > -past {
                assert!(
                    low <= t && t <= high,
                    "round {round}: f({t}) = {y:e} ± {w:e} outside {met:?}"
                );
            }
        }
        fam_stops += usize::from(w > past);
    }
    eprintln!("P2: most pieces read {most}; rounds with a family wider than the band {fam_stops}");
    assert!(most <= 2 * END_READINGS);
}

/// **P3. Counting**: how many times `value` is called, pieces and
/// parameters, in the worst search.
#[test]
fn probe_the_count_of_readings() {
    let past = band().escalate();
    // Undecided over every piece longer than 2^-12, with a family's
    // width at every parameter, so each piece also reads its far side.
    let loose = |s: Range| {
        let by = (s.1 - s.0) * 4096.0 * 8.0 * past + 3.0 * past;
        Interval::from_bounds(3.5 * past - by, 3.5 * past + by)
    };
    let (pieces, points) = (Cell::new(0usize), Cell::new(0usize));
    let met = where_it_meets(
        |s| {
            if s.0 < s.1 {
                pieces.set(pieces.get() + 1);
            } else {
                points.set(points.get() + 1);
            }
            Some(loose(s))
        },
        band(),
    );
    eprintln!("P3: {met:?}: {} pieces, {} parameters", pieces.get(), points.get());
    assert!(pieces.get() <= 2 * END_READINGS && points.get() <= 2 * END_READINGS);
}

/// **P4. A point body whose value at a parameter is wide**: a spline
/// surface's point reading (`rect_enclosure` of a rectangle with no
/// extent), and analytic charts far from the origin. Prints the widths the
/// family stop would compare with the band.
#[test]
fn probe_the_width_of_a_point_reading() {
    let fam = Build {
        pick: Pick::Family,
        n: Cell::new(0),
    };
    for kind in KINDS {
        for far in [0.0, 1.0e3, 1.0e6, 1.0e9] {
            let s = surface(kind, [far, -far, 0.0], 0.0, &fam);
            let c = psi("plane", [far, -far, 0.1], [0.3, 0.4, 0.5], 0.0, &fam);
            let mut widest = 0.0f64;
            for i in 0..=20 {
                let t = f64::from(i) / 20.0;
                if let Some(v) = point_value(&s, &c, (0.1 + 0.8 * t, 0.9 - 0.7 * t)) {
                    widest = widest.max(v.hi() - v.lo());
                }
            }
            eprintln!("P4: {kind} far {far:e}: widest point reading {widest:e}");
        }
    }
}

/// **P5. The notched plate over families, end to end** (`embedded` at
/// `Sym<Interval>`): the closing row's table, and families clear at every
/// member or crossing at every member. A clear family is never told it
/// crosses; a crossing one is never `Embedded`. `CSR_P5` picks one case.
#[test]
fn probe_notched_plates_end_to_end() {
    use super::crossing_search_rows::{Tip, embedding, notched};
    use crate::clearance::Embedding;
    // (tip, t range, pairs, clear at every member?)
    let cases: [(Tip, Range, usize, Option<bool>); 14] = [
        (Tip::Right, (0.45, 0.55), 65_536, Some(true)),
        (Tip::Right, (0.4, 0.5), 65_536, Some(true)),
        (Tip::Right, (0.45, 0.5), 65_536, Some(true)),
        (Tip::Right, (0.5, 0.6), 65_536, Some(true)),
        (Tip::Down, (0.4, 0.5), 65_536, Some(true)),
        (Tip::Right, (0.1, 0.9), 2048, Some(true)),
        (Tip::Corner, (0.3, 0.4), 2048, Some(true)),
        (Tip::Corner, (0.6, 0.9), 2048, Some(true)),
        (Tip::Down, (0.9, 0.95), 2048, Some(true)),
        // The tip past the right wall (x = 3 − t > 3): the notch's walls pass through it.
        (Tip::Right, (-0.5, -0.4), 2048, Some(false)),
        (Tip::Right, (-0.5, -0.1), 2048, Some(false)),
        // The tip below the base (y = t < 0).
        (Tip::Down, (-0.5, -0.4), 2048, Some(false)),
        // Some members clear and some crossing.
        (Tip::Right, (-0.1, 0.1), 2048, None),
        (Tip::Down, (-0.05, 0.05), 2048, None),
    ];
    let only: Option<usize> = std::env::var("CSR_P5").ok().and_then(|s| s.parse().ok());
    for (i, (tip, over, pairs, clear)) in cases.into_iter().enumerate() {
        if only.is_some_and(|o| o != i) {
            continue;
        }
        let t0 = std::time::Instant::now();
        let got = notched(tip, over, |plate| embedding(plate, pairs));
        let short = format!("{got:?}");
        let short = &short[..short.len().min(160)];
        eprintln!("P5 case {i}: {tip:?} {over:?} pairs {pairs}: {:.1} s: {short}", t0.elapsed().as_secs_f64());
        match clear {
            Some(true) => assert!(!matches!(got, Embedding::Crosses(..)), "a clear family told it crosses: {got:?}"),
            Some(false) => assert!(!matches!(got, Embedding::Embedded), "a crossing family embedded"),
            None => {}
        }
    }
}
