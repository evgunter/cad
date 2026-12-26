//! Two copies of one edge, a line or a rational spline: the same curve in
//! other weights, on other knots, run and posed either way, each wall
//! stepping off in one direction about the edge all along it, so the class
//! is one angle's.
#![allow(clippy::pedantic)]

use super::*;

/// A wall along `x` on its own knots and degree,
/// `q` across, each column stepping off the edge in one direction about
/// it (`phi`), by its own length and skew; the whole column moved by a
/// ripple within the band; posed.
#[derive(Clone, Debug)]
struct Copy {
    degree: usize,
    joins: Vec<f64>,
    x: Vec<f64>,
    w0: Vec<f64>,
    w1: Vec<f64>,
    q: usize,
    len: Vec<f64>,
    skew: Vec<f64>,
    ripple: Vec<[f64; 3]>,
    curl: Vec<f64>,
    pose: [bool; 3],
}

impl Copy {
    fn chart<T: Decide>(&self, phi: f64, rippled: bool) -> geom::NurbsSurface<T> {
        let runs = |knots: &[f64], degree: usize| {
            let n = knots.len() - 1;
            let run = |(i, &k): (usize, &f64)| {
                let times = if i == 0 || i == n { degree + 1 } else { 1 };
                (c(k), core::num::NonZeroUsize::new(times).unwrap())
            };
            geom_core::spline::Knots::new(knots.iter().enumerate().map(run).collect(), degree)
                .unwrap()
        };
        let (cs, sn) = (phi.cos(), phi.sin());
        let mut control = Vec::new();
        let mut weights = Vec::new();
        for i in 0..self.x.len() {
            let d = if rippled { self.ripple[i] } else { [0.0; 3] };
            for j in 0..=self.q {
                let r = j as f64 * self.len[i];
                // rows past the first curl the wall, which no D reads
                let up = if j >= 2 {
                    self.curl[i] * (j - 1) as f64
                } else {
                    0.0
                };
                control.push(p([
                    self.x[i] + d[0] + self.skew[i] * j as f64,
                    3.0 + d[1] + r * cs - up * sn,
                    2.0 + d[2] + r * sn + up * cs,
                ]));
                weights.push(c(match j {
                    0 => self.w0[i],
                    1 => self.w1[i],
                    _ => 1.0,
                }));
            }
        }
        let chart = geom::NurbsSurface::new(
            runs(&self.joins, self.degree),
            runs(&[0.0, 1.0], self.q),
            control,
            weights,
        )
        .unwrap();
        let chart = if self.pose[0] {
            chart.reversed_u()
        } else {
            chart
        };
        let chart = if self.pose[1] {
            chart.reversed_v()
        } else {
            chart
        };
        if self.pose[2] {
            chart.transposed()
        } else {
            chart
        }
    }

    /// The chart's row at its start, a curve of its own.
    fn row<T: Decide>(&self) -> geom::NurbsCurve3<T> {
        let chart = self.chart::<T>(0.0, false);
        let across = self.q + 1;
        geom::NurbsCurve3::new(
            chart.knot_values_u().clone(),
            chart.control().iter().step_by(across).copied().collect(),
            chart
                .held_weights()
                .iter()
                .step_by(across)
                .copied()
                .collect(),
        )
        .unwrap()
    }

    /// The same chart run the other way along the edge.
    fn mirrored(&self) -> Self {
        let rev = |v: &Vec<f64>| v.iter().rev().copied().collect::<Vec<_>>();
        let end = |v: &Vec<f64>| v[v.len() - 1];
        let (to, far) = (end(&self.joins), end(&self.x));
        Copy {
            joins: self.joins.iter().rev().map(|k| to - k).collect(),
            x: self.x.iter().rev().map(|x| far - x).collect(),
            w0: rev(&self.w0),
            w1: rev(&self.w1),
            len: rev(&self.len),
            skew: self.skew.iter().rev().map(|s| -s).collect(),
            ripple: self
                .ripple
                .iter()
                .rev()
                .map(|d| [-d[0], d[1], d[2]])
                .collect(),
            curl: rev(&self.curl),
            ..self.clone()
        }
    }

    /// **Whether an edge along this row and its mirror image owe one
    /// answer**: rounding decides nothing on the cover's smallest pieces.
    ///
    /// A sine there is bounded by its form's greatest coefficient over its
    /// norms' least, each a multiple of the edge's rate, so by the sine
    /// times the square of the rate's spread over the piece. The sines round
    /// by [`ROUNDING`], and that times the square has to stay under the
    /// band. And the rate has to be there: how far the edge goes over a span
    /// at its rate at a joint, past what its points round by.
    ///
    /// The spread is greatest beside a joint, where a rate can fall to
    /// nothing that is of size 1 in the span.
    fn owes_its_mirror_its_class(&self) -> bool {
        let row = Curve3::Nurbs(std::sync::Arc::new(self.row::<f64>()));
        self.joins.windows(2).all(|ends| {
            let long = ends[1] - ends[0];
            let near = long / f64::from(1_u32 << DEPTH);
            let rate = |t, side| row.ders1_from(t, side).1.norm() * long;
            use geom::ParamSide::{Above, Below};
            [
                (rate(ends[0], Above), rate(ends[0] + near, Below)),
                (rate(ends[1], Below), rate(ends[1] - near, Above)),
            ]
            .iter()
            .all(|(a, b)| {
                let (least, most) = (a.min(*b), a.max(*b));
                least > ROUNDING && ROUNDING * (most / least).powi(2) < band().zero()
            })
        })
    }

    /// The image of the edge whose parameter is the row's own `u`.
    fn image<T: Decide>(&self, (a, b): (f64, f64)) -> crate::Pcurve<T> {
        let way = if self.pose[0] { -1.0 } else { 1.0 };
        let along = (c(way * a), c(way * b));
        if self.pose[2] {
            crate::Pcurve::iso_column(T::zero(), along, (c(a), c(b)))
        } else {
            crate::Pcurve::iso_row(T::zero(), along, (c(a), c(b)))
        }
    }

    /// The chart's normal about the edge, along `x`: every column leaves it
    /// in the direction `phi`, and each way the chart is posed turns it over.
    /// Stated, and not read off the chart, whose columns can lie so close
    /// that their rounding turns it by more than the angle in question.
    fn normal(&self, phi: f64) -> Vec3<f64> {
        let turned = self.pose.iter().filter(|&&p| p).count() % 2 == 1;
        let up = Vec3::new(0.0, -phi.sin(), phi.cos());
        if turned { -up } else { up }
    }
}

/// What the sine of two walls here can round by: units in the last place
/// of coordinates up to 4, over steps off the edge of at least 0.2, through
/// weights up to ten apart in either wall.
const ROUNDING: f64 = 1024.0 * f64::EPSILON;

fn drawn(rng: &mut test_utils::fuzz::Rng, base: &Copy, e: f64, own_knots: bool) -> Copy {
    // The same curve as `base`'s row: its net, or (unweighted, degree 1,
    // evenly run) one on knots of its own.
    let n = base.x.len();
    let scale = rng.log_uniform(0.3, 3.0);
    let (degree, knots, x, w0) = if own_knots {
        let to = *base.joins.last().unwrap();
        let mut k = vec![0.0];
        for _ in 0..rng.below(5) {
            k.push(rng.range(0.0, to));
        }
        if rng.below(2) == 0 {
            // a breakpoint beside one of the other wall's
            let near = base.joins[rng.below(base.joins.len())];
            k.push(
                (near + rng.log_uniform(0.05 * e, 30.0 * e) * [1.0, -1.0][rng.below(2)])
                    .clamp(0.0, to),
            );
        }
        k.push(to);
        k.sort_by(f64::total_cmp);
        k.dedup();
        (1, k.clone(), k.clone(), vec![1.0; k.len()])
    } else {
        (
            base.degree,
            base.joins.clone(),
            base.x.clone(),
            base.w0.iter().map(|w| w * scale).collect(),
        )
    };
    let n = if own_knots { x.len() } else { n };
    let weighted = rng.below(2) == 0;
    Copy {
        degree,
        joins: knots,
        x,
        w0,
        w1: (0..n)
            .map(|_| {
                if weighted {
                    rng.log_uniform(0.3, 3.0)
                } else {
                    1.0
                }
            })
            .collect(),
        q: 1 + rng.below(3),
        len: (0..n).map(|_| rng.log_uniform(0.2, 2.0)).collect(),
        skew: (0..n).map(|_| rng.range(-1.0, 1.0)).collect(),
        ripple: (0..n)
            .map(|_| core::array::from_fn(|_| rng.range(-0.3 * e, 0.3 * e)))
            .collect(),
        curl: (0..n).map(|_| rng.range(-0.5, 0.5)).collect(),
        pose: core::array::from_fn(|_| rng.below(2) == 0),
    }
}

fn base_row(rng: &mut test_utils::fuzz::Rng, e: f64, plain: bool) -> Copy {
    let size = |rng: &mut test_utils::fuzz::Rng| match rng.below(3) {
        0 => rng.log_uniform(100.0 * e, 1e5 * e),
        _ => rng.log_uniform(1e-2, 1.0),
    };
    let (degree, spans) = if plain {
        (1, 1 + rng.below(4))
    } else {
        (1 + rng.below(3), 1 + rng.below(4))
    };
    let mut knots = vec![0.0];
    for _ in 0..spans {
        knots.push(knots[knots.len() - 1] + size(rng));
    }
    let x = if plain {
        knots.clone()
    } else {
        let mut x = vec![0.0];
        for _ in 0..spans + degree - 1 {
            x.push(x[x.len() - 1] + size(rng));
        }
        x
    };
    let n = x.len();
    let weighted = !plain && rng.below(2) == 0;
    Copy {
        degree,
        joins: knots,
        x,
        w0: (0..n)
            .map(|_| {
                if weighted {
                    rng.log_uniform(0.3, 3.0)
                } else {
                    1.0
                }
            })
            .collect(),
        w1: vec![1.0; n],
        q: 1,
        len: vec![1.0; n],
        skew: vec![0.0; n],
        ripple: vec![[0.0; 3]; n],
        curl: vec![0.0; n],
        pose: [false; 3],
    }
}

/// **An edge within the band, or in it, has no class either way along it**:
/// no image of it is certified, which is what keeps a run of breakpoints that
/// holds both ends of an edge from being read ([`super::super::cuts_along`]).
/// One of twelve bands, flat beside one half of a wall and square to the
/// other, is read and has none.
#[test]
fn an_edge_within_the_band_has_no_class_either_way() {
    let e = band().zero();
    for len in [0.5, 0.9, 3.0, 12.0] {
        let l = len * e;
        for flip in [false, true] {
            let mut a = Strip::along(&[0.0, 0.5 * l, l], [0.0, -1.0, 0.0]);
            // square over one half: the far control point steps up
            let far = if flip { 0 } else { 2 };
            a.steps[far] = [0.0, 0.0, 1.0];
            let pair = [Strip::along(&[0.0, l], [0.0, 1.0, 0.0]), a];
            let edge = line([0.0; 3], [1.0, 0.0, 0.0]);
            let ends = (0.0, l);
            let (sp, sm) = (pair[0].surface::<f64>(), pair[1].surface::<f64>());
            let held = |s: &Strip, f: &Surface<f64>| {
                crate::PcurveCache::certify(s.image(ends), ends.0, ends.1, &edge, f, band())
            };
            let said = match (held(&pair[0], &sp), held(&pair[1], &sm)) {
                (Ok(hp), Ok(hm)) => {
                    let arm = geom_core::test_support::fixture_lever(1.0);
                    let got = contact_over(
                        [(&sp, Some(&hp)), (&sm, Some(&hm))],
                        &edge,
                        ends,
                        ContactArms {
                            crossing: LazyArm::known(arm),
                            touching: crate::ReachBounds::exact(arm),
                        },
                        band(),
                    );
                    match got {
                        Some(Ok(Contact::Crossing(_))) => "crossing".to_owned(),
                        Some(Ok(Contact::Touching)) => "touching".to_owned(),
                        Some(Ok(o)) => format!("{o:?}"),
                        Some(Err(c)) => format!("none: {:?}", c.predicate),
                        None => "unreached".to_owned(),
                    }
                }
                (a, b) => format!(
                    "unheld: {:?} {:?}",
                    a.err()
                        .map(|e| format!("{e:?}").chars().take(60).collect::<String>()),
                    b.err()
                        .map(|e| format!("{e:?}").chars().take(60).collect::<String>())
                ),
            };
            assert!(
                said.starts_with("unheld") || said.starts_with("none"),
                "{len} bands, flip {flip}: {said}"
            );
        }
    }
}

/// The class of `walls` along `base`'s row, stepping off it at `phis`.
fn read<T: Decide>(
    base: &Copy,
    walls: &[Copy; 2],
    phis: [f64; 2],
    span: (f64, f64),
) -> Option<Result<Contact<T>, Indeterminate>> {
    // The edge is the base row's own curve.
    let curve = base.row::<T>();
    let plain = base.degree == 1 && base.x == base.joins && base.w0.iter().all(|&w| w == 1.0);
    let carrier = if plain {
        Curve3::line(p([0.0, 3.0, 2.0]), geom_core::UnitVec3::exact_x())
    } else {
        Curve3::Nurbs(std::sync::Arc::new(curve))
    };
    let ends = (c(span.0), c(span.1));
    let faces =
        [0, 1].map(|k| Surface::Nurbs(std::sync::Arc::new(walls[k].chart::<T>(phis[k], true))));
    let held = |k: usize| {
        crate::PcurveCache::certify(
            walls[k].image(span),
            ends.0,
            ends.1,
            &carrier,
            &faces[k],
            band(),
        )
        .ok()
    };
    let (hp, hm) = (held(0)?, held(1)?);
    let arm = geom_core::test_support::fixture_lever(T::one());
    contact_over(
        [(&faces[0], Some(&hp)), (&faces[1], Some(&hm))],
        &carrier,
        ends,
        ContactArms {
            crossing: LazyArm::known(arm),
            touching: crate::ReachBounds::exact(arm),
        },
        band(),
    )
}

fn class(read: Option<Result<Contact<f64>, Indeterminate>>) -> String {
    match read {
        Some(Ok(Contact::Crossing(k))) => format!("crossing {:?}", k.sign),
        Some(Ok(Contact::Touching)) => "touching".to_owned(),
        Some(Ok(_)) | Some(Err(_)) => "none".to_owned(),
        None => "unheld".to_owned(),
    }
}

/// **Two walls whose copies of the edge differ read the class of the
/// directions they leave it in**: other weights, knots, poses, and a ripple
/// within the band, along a line or a spline, at `f64` and at `Interval`;
/// and one class whichever wall is first. Read the other way along the edge
/// no pair reads another class, and one whose edge owes it
/// ([`Copy::owes_its_mirror_its_class`]) reads the same.
#[test]
fn two_copies_read_the_class_of_their_leave_directions() {
    let e = band().zero();
    let esc = band().escalate();
    let mut rng = test_utils::fuzz::start("contact_two_copies");
    let (mut held, mut owing) = (0, 0);
    let mut wrong = Vec::new();
    let mut order: Vec<String> = Vec::new();
    let rounds = test_utils::fuzz::scaled(150);
    for round in 0..rounds {
        let own_knots = rng.below(2) == 0;
        let base = base_row(&mut rng, e, own_knots);
        let first_own = own_knots && rng.below(2) == 0;
        let walls = [
            drawn(&mut rng, &base, e, first_own),
            drawn(&mut rng, &base, e, own_knots),
        ];
        let to = *base.joins.last().unwrap();
        let span = (0.0, to);
        // The lean of the minus wall off the plus wall's plane.
        let (kind, theta) = match rng.below(8) {
            0 => ("touch", 0.0),
            1 => ("touch", rng.range(-0.2, 0.2) * e),
            2 => (
                "cross",
                [1.0, -1.0][rng.below(2)] * rng.log_uniform(8.0 * esc, 1e-3),
            ),
            3 => (
                "cross",
                [1.0, -1.0][rng.below(2)] * rng.log_uniform(1e-3, 3.0),
            ),
            4 => (
                "cross",
                [1.0, -1.0][rng.below(2)]
                    * (core::f64::consts::PI - rng.log_uniform(8.0 * esc, 0.5)),
            ),
            5 => (
                "near",
                [1.0, -1.0][rng.below(2)] * rng.log_uniform(0.3 * e, 8.0 * esc),
            ),
            _ => ("cross", [1.0, -1.0][rng.below(2)] * rng.range(0.1, 3.0)),
        };
        let phis = [
            core::f64::consts::FRAC_PI_2,
            -core::f64::consts::FRAC_PI_2 + theta,
        ];
        // The truth: the unrippled walls' own normals about the edge.
        let [m, n] = [0, 1].map(|k| walls[k].normal(phis[k]));
        let along = Vec3::new(1.0, 0.0, 0.0) * (span.1 - span.0).signum();
        let sine = m.cross(n).dot(along);
        // Either wall first, and the pair mirrored along the edge: one
        // class and sign (a swap turns the sign, a mirror keeps it).
        let first = class(read::<f64>(&base, &walls, phis, span));
        let swapped = [walls[1].clone(), walls[0].clone()];
        let second = match class(read::<f64>(&base, &swapped, [phis[1], phis[0]], span)).as_str() {
            "crossing Positive" => "crossing Negative".to_owned(),
            "crossing Negative" => "crossing Positive".to_owned(),
            other => other.to_owned(),
        };
        let mirrored = [walls[0].mirrored(), walls[1].mirrored()];
        let third = class(read::<f64>(&base.mirrored(), &mirrored, phis, span));
        let owed = base.owes_its_mirror_its_class();
        owing += usize::from(owed);
        let one_way = !owed && (first == "none" || third == "none");
        if first != second || (first != third && !one_way) {
            order.push(format!("round {round} {kind} theta {theta:e}: {first} / swapped {second} / mirrored {third}\n  base {base:?}\n  walls {walls:?}"));
        }
        for scalar in ["f64", "Interval"] {
            let got: Option<Result<(bool, Option<NonzeroSign>), String>> = match scalar {
                "f64" => read::<f64>(&base, &walls, phis, span).map(|r| match r {
                    Ok(Contact::Crossing(k)) => Ok((true, Some(k.sign))),
                    Ok(Contact::Touching) => Ok((false, None)),
                    Ok(other) => Err(format!("{other:?}")),
                    Err(cause) => Err(format!("{:?}", cause.predicate)),
                }),
                _ => read::<Interval>(&base, &walls, phis, span).map(|r| match r {
                    Ok(Contact::Crossing(k)) => Ok((true, Some(k.sign))),
                    Ok(Contact::Touching) => Ok((false, None)),
                    Ok(other) => Err(format!("{other:?}")),
                    Err(cause) => Err(format!("{:?}", cause.predicate)),
                }),
            };
            let Some(got) = got else {
                continue;
            };
            if scalar == "f64" {
                held += 1;
            }
            let bad = match (&got, kind) {
                (Ok((true, _)), "touch") => true,
                (Ok((false, _)), "cross") => true,
                (Ok((true, Some(sign))), "cross" | "near") => {
                    (*sign == NonzeroSign::Positive) != (sine > 0.0)
                }
                (Ok((false, _)), "near") => sine.abs() > 1.01 * esc,
                _ => false,
            };
            if bad {
                wrong.push(format!(
                    "round {round} {scalar} {kind} theta {theta:e} sine {sine:e}: {got:?}\n  span {span:?}\n  base {base:?}\n  walls {walls:?}"
                ));
            }
        }
    }
    assert!(held > 0, "pairs with both copies certified");
    assert!(owing > 0, "edges that owe their mirror images their class");
    assert!(
        order.is_empty(),
        "{} pairs turn on the order or the direction:\n{}",
        order.len(),
        order[..order.len().min(3)].join("\n")
    );
    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        wrong[..wrong.len().min(4)].join("\n")
    );
}

/// **Beside a joint where the edge all but stops, neither way along it reads
/// a class that is not there**, touching or crossing. How far apart a piece
/// bounds its sine from its value there is
/// `work/boxfinish/a-smallest-piece-where-an-edge-slows-bounds-its-sine-far-past-its-size.md`.
#[test]
fn an_edge_that_slows_at_a_joint_reads_no_other_class_either_way() {
    for bands in [1e2, 3e2, 1e3, 3e3, 1e4, 1e5] {
        let gap = bands * band().zero();
        let wall = |w1: [f64; 3], len: [f64; 3], skew: [f64; 3]| Copy {
            degree: 2,
            joins: vec![0.0, 1.0],
            x: vec![0.0, 1.0, 1.0 + gap],
            w0: vec![1.0; 3],
            w1: w1.to_vec(),
            q: 1,
            len: len.to_vec(),
            skew: skew.to_vec(),
            ripple: vec![[0.0; 3]; 3],
            curl: vec![0.0; 3],
            pose: [false; 3],
        };
        let base = wall([1.0; 3], [1.0; 3], [0.0; 3]);
        let walls = [
            wall([1.4, 0.7, 1.9], [0.78, 0.23, 1.52], [0.11, -0.44, 0.79]),
            wall([0.6, 2.3, 0.4], [0.54, 0.84, 0.60], [0.06, 0.77, -0.61]),
        ];
        let mirrored = [walls[0].mirrored(), walls[1].mirrored()];
        for (lean, truth) in [(0.0, "touching"), (0.5, "crossing Negative")] {
            let phis = [
                core::f64::consts::FRAC_PI_2,
                -core::f64::consts::FRAC_PI_2 + lean,
            ];
            for (way, got) in [
                ("run", read::<f64>(&base, &walls, phis, (0.0, 1.0))),
                (
                    "mirrored",
                    read::<f64>(&base.mirrored(), &mirrored, phis, (0.0, 1.0)),
                ),
            ] {
                let got = class(got);
                assert!(
                    got == truth || got == "none",
                    "gap {gap:e}, lean {lean}, {way}: {got}, not {truth}"
                );
            }
        }
    }
}
