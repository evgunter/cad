//! The counterexample search for [`super::Breaks::over`]: what a box of a
//! chart reads, against the chart's exact values in it. In a file of its
//! own so the per-file gate can skip the sweep without skipping
//! `trimmed`'s deterministic rows.

#![allow(clippy::unwrap_used)]

test_utils::gated_to![
    "crates/geom-brep/src/props/quad/net.rs",
    "crates/geom-brep/src/props/quad/trimmed.rs",
    "crates/geom-brep/src/props/quad/trimmed/",
    "crates/geom-core/src/interval.rs",
    "crates/geom-core/src/interval/",
    "crates/geom-core/src/spline/",
];

use super::{AreaReads, Chart, RVec3, flux_at};
use crate::props::bracket::pt;
use crate::props::quad::net::Collapse;
use crate::props::quad::test_target::patch;
use geom_core::exact::Dyadic;
use geom_core::interval::Interval;
use geom_core::interval::certification::Certification as _;
use geom_core::spline::{KnotVector, ParamRange};
use geom_core::test_support::{RawEnds as _, exact};
use test_utils::fuzz::{self, Rng};

/// The steps of the knots' lattice on `[0, 1]`.
const STEPS: i32 = 8;

/// A multiple of every number of steps, so one level of de Boor's
/// recurrence, times it, divides by nothing.
const LEVEL: i64 = 840;

/// A tensor chart whose knots lie on eighths.
struct Net {
    knots: [Vec<f64>; 2],
    degree: [usize; 2],
    /// `(x, y, z)` and the weight, row-major in `u`.
    control: Vec<[f64; 4]>,
}

/// The exact homogeneous jet `(A, A_u, A_v)`, `A = (w·S, w)`, each times one
/// positive factor that every quotient below drops.
type Jet = [[Dyadic; 4]; 3];

impl Net {
    fn draw(rng: &mut Rng, rational: bool) -> Self {
        let degree = [1 + rng.below(3), 1 + rng.below(3)];
        let knots = degree.map(|p| {
            let mut interior = Vec::new();
            for k in 1..STEPS {
                if rng.below(4) == 0 {
                    let copies = 1 + rng.below(p);
                    let at = f64::from(k) / f64::from(STEPS);
                    interior.extend(core::iter::repeat_n(at, copies));
                }
            }
            let mut knots = vec![0.0; p + 1];
            knots.extend(interior);
            knots.extend(core::iter::repeat_n(1.0, p + 1));
            knots
        });
        let [nu, nv] = [0, 1].map(|d| knots[d].len() - degree[d] - 1);
        let rough = rng.log_uniform(1e-3, 1.0);
        #[allow(clippy::cast_precision_loss)]
        let control = (0..nu * nv)
            .map(|at| {
                let (i, j) = ((at / nv) as f64, (at % nv) as f64);
                let w = if rational {
                    rng.log_uniform(0.1, 10.0)
                } else {
                    1.0
                };
                [
                    i / nu as f64 + rough * rng.range(-1.0, 1.0),
                    j / nv as f64 + rough * rng.range(-1.0, 1.0),
                    rough * rng.range(-1.0, 1.0),
                    w,
                ]
            })
            .collect();
        Self {
            knots,
            degree,
            control,
        }
    }

    /// The net about `point`, which it is read from.
    fn about(&mut self, point: [f64; 3]) {
        for c in &mut self.control {
            for k in 0..3 {
                c[k] -= point[k];
            }
        }
    }

    /// One line of `d`'s direction on the span at `span`, at `t`: its
    /// value and its slope, both times `LEVEL^p`.
    fn line(&self, d: usize, span: usize, line: Vec<Dyadic>, t: &Dyadic) -> [Dyadic; 2] {
        let (knots, p) = (&self.knots[d], self.degree[d]);
        let mut a = line;
        let mut slope = Dyadic::zero();
        for r in 1..=p {
            for j in (r..=p).rev() {
                let i = span - p + j;
                let (lo, hi) = (exact(knots[i]), exact(knots[i + p + 1 - r]));
                #[allow(clippy::cast_possible_truncation)]
                let steps = ((knots[i + p + 1 - r] - knots[i]) * f64::from(STEPS)) as i64;
                // `LEVEL` over the knots' distance.
                let over = Dyadic::int(LEVEL * i64::from(STEPS) / steps);
                if r == p {
                    #[allow(clippy::cast_possible_wrap)]
                    let degree = Dyadic::int(p as i64);
                    slope = a[j].minus(&a[j - 1]).times(&degree).times(&over);
                }
                a[j] = a[j - 1]
                    .times(&hi.minus(t))
                    .plus(&a[j].times(&t.minus(&lo)))
                    .times(&over);
            }
        }
        [a[p].clone(), slope]
    }

    /// The jet at `(u, v)` of the cell of the spans at `su` and `sv`.
    fn jet(&self, [su, sv]: [usize; 2], [u, v]: [f64; 2]) -> Jet {
        let (u, v) = (exact(u), exact(v));
        let [pu, pv] = self.degree;
        let nv = self.knots[1].len() - pv - 1;
        let channel = |k: usize| -> [Dyadic; 3] {
            let rows: Vec<[Dyadic; 2]> = (su - pu..=su)
                .map(|i| {
                    let row = (sv - pv..=sv)
                        .map(|j| {
                            let c = self.control[i * nv + j];
                            let w = exact(c[3]);
                            if k == 3 { w } else { exact(c[k]).times(&w) }
                        })
                        .collect();
                    self.line(1, sv, row, &v)
                })
                .collect();
            let [values, slopes] = [0, 1].map(|e| rows.iter().map(|r| r[e].clone()).collect());
            let [at, along_u] = self.line(0, su, values, &u);
            let [along_v, _] = self.line(0, su, slopes, &u);
            [at, along_u, along_v]
        };
        let channels: [[Dyadic; 3]; 4] = core::array::from_fn(channel);
        core::array::from_fn(|order| core::array::from_fn(|k| channels[k][order].clone()))
    }

    /// The nonempty spans of `d` that the range `lo..=hi` is read on: those
    /// it has a part in, or, of a point, those that hold it.
    fn spans(&self, d: usize, (lo, hi): (f64, f64)) -> Vec<(usize, f64, f64)> {
        let knots = &self.knots[d];
        (0..knots.len() - 1)
            .filter(|&s| knots[s] < knots[s + 1])
            .map(|s| (s, knots[s].max(lo), knots[s + 1].min(hi)))
            .filter(|&(_, a, b)| if lo < hi { a < b } else { a <= b })
            .collect()
    }
}

fn cross(a: &[Dyadic; 4], b: &[Dyadic; 4]) -> [Dyadic; 3] {
    core::array::from_fn(|k| {
        let (i, j) = ((k + 1) % 3, (k + 2) % 3);
        a[i].times(&b[j]).minus(&a[j].times(&b[i]))
    })
}

/// What a box reads of a chart, each with its exact value at a jet as a
/// numerator over a positive denominator: the point, the tangents, the
/// normal and the flux density.
fn values([a, au, av]: &Jet) -> Vec<(&'static str, Dyadic, Dyadic)> {
    let (w, wu, wv) = (&a[3], &au[3], &av[3]);
    let (w2, w3) = (w.times(w), w.times(w).times(w));
    let (base, ta, tb) = (cross(au, av), cross(au, a), cross(a, av));
    let mut out = Vec::new();
    for x in &a[..3] {
        out.push(("S", x.clone(), w.clone()));
    }
    for (name, d, dw) in [("S_u", au, wu), ("S_v", av, wv)] {
        for k in 0..3 {
            let n = d[k].times(w).minus(&a[k].times(dw));
            out.push((name, n, w2.clone()));
        }
    }
    for k in 0..3 {
        let n = (w.times(&base[k]))
            .minus(&wv.times(&ta[k]))
            .minus(&wu.times(&tb[k]));
        out.push(("S_u×S_v", n, w3.clone()));
    }
    let flux = (0..3).fold(Dyadic::zero(), |f, k| f.plus(&a[k].times(&base[k])));
    out.push(("f", flux, w3));
    out
}

/// A range of one direction: any, from the whole domain to a hairline; one
/// that ends on a knot or a side, from either hand; one across a knot; or
/// a point, on a knot or off.
fn range(rng: &mut Rng, knots: &[f64]) -> (f64, f64) {
    let wide = rng.log_uniform(1e-13, 1.0);
    let knot = knots[rng.below(knots.len())];
    let (lo, hi) = match rng.below(6) {
        0 => {
            let at = rng.unit();
            (at, at + wide)
        }
        1 => (knot, knot + wide),
        2 => (knot - wide, knot),
        3 => (knot - wide * rng.unit(), knot + wide * rng.unit()),
        4 => (knot, knot),
        _ => {
            let at = rng.unit();
            (at, at)
        }
    };
    (lo.clamp(0.0, 1.0), hi.clamp(0.0, 1.0))
}

/// **What a box reads holds the chart at every point of it.** A chart of
/// degree 1 to 3 each way, polynomial or rational, its knots on eighths and
/// some of them repeated to a crease, about a point of its own in the box,
/// a point near it, or one a thousand times its size away, read over a box
/// of any size down to `1e-13`, on knots, across them, at the chart's
/// sides, and at a point. Its exact values at the ends of each span's part
/// of the box and between them, with no slack, lie in what
/// [`Chart::over`] reads. At a crease the values are those of each side that the
/// box has a part in.
///
/// The flux density of a polynomial chart is also no wider than the control
/// net's own reading over the same box.
///
/// Red with each span's part of the box read at its middle alone, with
/// the reads rounded to nearest, with a knot inside a box not cut at, and
/// with a point on a crease read on one side of it only.
#[test]
fn what_a_box_reads_holds_the_chart_over_it() {
    let mut rng = fuzz::start("trim_box_read");
    for case in 0..fuzz::scaled(150) {
        let mut net = Net::draw(&mut rng, case % 2 == 1);
        let sides = [0, 1].map(|d| range(&mut rng, &net.knots[d]));
        let corner = {
            let spans = [0, 1].map(|d| net.spans(d, sides[d])[0]);
            let [a, ..] = net.jet(spans.map(|s| s.0), spans.map(|s| s.1));
            [0, 1, 2].map(|k| Dyadic::ratio_bounds(&a[k], &a[3]).unwrap().0)
        };
        let off = match rng.below(3) {
            0 => 0.0,
            1 => rng.log_uniform(1e-9, 1.0),
            _ => 1e3,
        };
        net.about(corner.map(|x| x + off * rng.range(-1.0, 1.0)));

        let [ku, kv] =
            [0, 1].map(|d| KnotVector::clamped(net.knots[d].clone(), net.degree[d]).unwrap());
        let control: Vec<RVec3> = net
            .control
            .iter()
            .map(|c| [c[0], c[1], c[2]].map(pt))
            .collect();
        let weights: Vec<f64> = net.control.iter().map(|c| c[3]).collect();
        let whole = Interval::from_bounds(0.0, 1.0);
        let chart = Chart::of(
            &patch(&ku, &kv, &control, &weights),
            (whole, whole),
            AreaReads::Held,
        )
        .unwrap();
        let [u, v] = sides.map(|(a, b)| Collapse::Over(ParamRange::new(a, b).unwrap()));
        let over = chart.over(u, v);
        let (tu, tv) = over.tangents;
        let flux = over.flux;
        let mut reads = [over.point, tu, tv, over.normal].concat();
        reads.push(flux);
        if let Chart::Polynomial(c) = &chart
            && sides.iter().all(|(a, b)| a < b)
        {
            let hull = flux_at(&c.s, c.su.as_ref(), c.sv.as_ref(), u, v);
            assert!(
                hull.lo() <= flux.lo() && flux.hi() <= hull.hi(),
                "case {case}: {flux:?} past the net's {hull:?} over {sides:?}; {}",
                fuzz::replay()
            );
        }
        for &(su, u0, u1) in &net.spans(0, sides[0]) {
            for &(sv, v0, v1) in &net.spans(1, sides[1]) {
                let mut at = |(a, b): (f64, f64), k: usize| match k {
                    0 => a,
                    1 => b,
                    _ => rng.range(a, b).clamp(a, b),
                };
                for k in 0..9 {
                    let place = [at((u0, u1), k % 3), at((v0, v1), k / 3)];
                    let truth = values(&net.jet([su, sv], place));
                    for (read, (name, n, d)) in reads.iter().zip(&truth) {
                        assert!(
                            read.is_certified()
                                && exact(read.lo()).times(d) <= *n
                                && *n <= exact(read.hi()).times(d),
                            "case {case}: {name} at {place:?} on the spans {su}, {sv} is {:?}, \
                             read {read:?} over {sides:?}; {}",
                            Dyadic::ratio_bounds(n, d),
                            fuzz::replay()
                        );
                    }
                }
            }
        }
    }
}

/// **A box beside the tangent plane of the point the flux is read from
/// reads a flux of its own size**, on a polynomial wall as on a rational
/// one: `|f| ≤ C·h` over a box of side `h` about that point, `C` of the
/// order of the wall's tangents. Red with either chart read over the
/// net's hull, which is as wide at every `h`.
#[test]
fn a_box_by_the_reference_points_plane_reads_a_flux_of_its_size() {
    // `x = 1.3 − 1.2(v − ½)²`, a lofted wall's bulge, by its Bézier points.
    for weight in [1.0, 0.8] {
        let control: Vec<RVec3> = [0.0, 1.0]
            .iter()
            .flat_map(|&y| [[1.0, y, 0.0], [1.6, y, 0.5], [1.0, y, 1.0]])
            .map(|[x, y, z]: [f64; 3]| {
                // The wall's own point at the middle of the chart.
                let bulge = if weight < 1.0 {
                    (2.0 + 2.0 * 0.8 * 1.6) / 3.6
                } else {
                    1.3
                };
                [x - bulge, y - 0.5, z - 0.5].map(pt)
            })
            .collect();
        let weights = [1.0, weight, 1.0, 1.0, weight, 1.0];
        let ku = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let whole = Interval::from_bounds(0.0, 1.0);
        let chart = Chart::of(
            &patch(&ku, &kv, &control, &weights),
            (whole, whole),
            AreaReads::Held,
        )
        .unwrap();
        for h in [1e-1, 1e-3, 1e-6, 1e-9] {
            let side = Collapse::Over(ParamRange::new(0.5 - h / 2.0, 0.5 + h / 2.0).unwrap());
            let read = chart.over(side, side).flux.mag();
            assert!(
                read <= 8.0 * h,
                "weight {weight}: {read:e} over a box of {h:e}"
            );
        }
    }
}
