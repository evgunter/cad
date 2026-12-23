//! **The gap's charge, attacked by search** (NEVER MERGE as it stands: a
//! reviewer's rows for PR 9843). Two spline walls whose rows along an edge
//! stand within the band of each other are read by the contact reader at
//! `f64`, `Interval` and `Sym<Interval>`, and each decided class is held
//! against the dihedral's sine off the walls' own normals, enclosed at
//! `Interval` from the exact `f64` nets.
#![allow(clippy::unwrap_used, clippy::panic, clippy::cast_precision_loss)]

use crate::contact::{Contact, ContactArms, LazyArm, contact_over};
use geom::{Curve3, NurbsSurface, Surface};
use geom_core::interval::Interval;
use geom_core::scalar_map::Included as _;
use geom_core::spline::KnotVector;
use geom_core::{Band, Bounds as _, Decide, NonzeroSign, Point3, Real as _, Tol, Vec3};
use test_utils::fuzz::Rng;

/// Knots, shifts and samples are multiples of this, so each is exact.
const GRAIN: f64 = 1.0 / (1u64 << 40) as f64;

fn grain(x: f64) -> f64 {
    (x / GRAIN).round() * GRAIN
}

/// How a wall's chart is posed, off the pose whose row is its `v`-start.
#[derive(Clone, Copy, Debug)]
struct Pose {
    /// The row's parameter runs against the edge's.
    backwards: bool,
    /// The row is the `v`-end.
    end: bool,
    transposed: bool,
    shift: f64,
}

struct Wall {
    chart: NurbsSurface<f64>,
    /// The chart enclosed.
    net: NurbsSurface<Interval>,
    pose: Pose,
    /// The posed row's `v` in the chart.
    v: f64,
}

impl Wall {
    fn new(
        knots: &[f64],
        p: usize,
        rows: [Vec<[f64; 3]>; 2],
        weights: [Vec<f64>; 2],
        pose: Pose,
    ) -> Option<Self> {
        let ku = KnotVector::clamped(knots.iter().map(|k| k + pose.shift).collect(), p).ok()?;
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).ok()?;
        let n = rows[0].len();
        let mut control = Vec::new();
        let mut w = Vec::new();
        for i in 0..n {
            for j in 0..2 {
                let [x, y, z] = rows[j][i];
                control.push(Point3::new(x, y, z));
                w.push(weights[j][i]);
            }
        }
        let mut chart = NurbsSurface::new(ku, kv, control, w).ok()?;
        let mut v = 0.0;
        if pose.backwards {
            chart = chart.reversed_u();
        }
        if pose.end {
            chart = chart.reversed_v();
            v = -0.0;
        }
        if pose.transposed {
            chart = chart.transposed();
        }
        let net = chart.included::<Interval>();
        Some(Self {
            chart,
            net,
            pose,
            v,
        })
    }

    /// The chart's row parameter at the edge's `t`.
    fn u(&self, t: f64) -> f64 {
        let u = t + self.pose.shift;
        if self.pose.backwards { -u } else { u }
    }

    fn image<T: Decide>(&self, (t0, t1): (f64, f64)) -> crate::Pcurve<T> {
        let c = |x: f64| T::from_f64(x);
        let ends = (c(self.u(t0)), c(self.u(t1)));
        if self.pose.transposed {
            crate::Pcurve::iso_column(c(self.v), ends, (c(t0), c(t1)))
        } else {
            crate::Pcurve::iso_row(c(self.v), ends, (c(t0), c(t1)))
        }
    }

    /// The chart's normal and its step along the edge at `t`, enclosed.
    fn at(&self, t: f64) -> (Vec3<Interval>, Vec3<Interval>) {
        let (a, b) = (Interval::from_f64(self.u(t)), Interval::from_f64(self.v));
        let (u, v) = if self.pose.transposed { (b, a) } else { (a, b) };
        let jet = self.net.ders(u, v);
        let along = if self.pose.transposed { jet.dv } else { jet.du };
        let along = if self.pose.backwards { -along } else { along };
        (jet.du.cross(jet.dv), along)
    }
}

/// The dihedral's sine at `t`, signed along the plus wall's row: its
/// magnitude is of the two walls' own normals.
fn sine(plus: &Wall, minus: &Wall, t: f64) -> Option<(f64, f64)> {
    let ((np, tp), (nm, _)) = (plus.at(t), minus.at(t));
    let c = np.cross(nm);
    let size = c.dot(c) / (np.dot(np) * nm.dot(nm));
    let along = c.dot(tp);
    let size = size.sqrt();
    // The magnitude of an almost-zero cross product roots an enclosure
    // reaching below zero, whose upper end still holds.
    let (lo, hi) = (size.lo().max(0.0), size.hi());
    if !hi.is_finite() {
        return None;
    }
    Some(if along.lo() > 0.0 {
        (lo, hi)
    } else if along.hi() < 0.0 {
        (-hi, -lo)
    } else {
        (-hi, hi)
    })
}

fn read<T: Decide>(plus: &Wall, minus: &Wall, span: (f64, f64), band: Band) -> &'static str {
    let c = |x: f64| T::from_f64(x);
    let lift = |w: &Wall| {
        let n = &w.chart;
        let runs = |k: &geom_core::spline::Knots<f64>| {
            let runs = k.runs().map(|(x, m)| (c(x), m.try_into().unwrap()));
            geom_core::spline::Knots::new(runs.collect(), k.degree()).unwrap()
        };
        Surface::Nurbs(std::sync::Arc::new(
            NurbsSurface::new(
                runs(n.knot_values_u()),
                runs(n.knot_values_v()),
                n.control()
                    .iter()
                    .map(|p| Point3::new(c(p.x), c(p.y), c(p.z)))
                    .collect(),
                n.weights().iter().map(|&w| c(w)).collect(),
            )
            .unwrap(),
        ))
    };
    let (sp, sm) = (lift(plus), lift(minus));
    let (ip, im) = (plus.image::<T>(span), minus.image::<T>(span));
    let arm = geom_core::test_support::fixture_lever(T::one());
    let zero = T::zero();
    match contact_over(
        [(&sp, Some(&ip)), (&sm, Some(&im))],
        &Curve3::line(
            Point3::new(zero, zero, zero),
            geom_core::UnitVec3::exact_x(),
        ),
        (c(span.0), c(span.1)),
        ContactArms {
            crossing: LazyArm::known(arm),
            touching: crate::ReachBounds::exact(arm),
        },
        band,
    ) {
        None => "two",
        Some(Err(e)) if e.predicate == Some(crate::contact::CONTACT_ROWS_ONE) => "apart?",
        Some(Err(_)) => "undecided",
        Some(Ok(Contact::Touching)) => "touch",
        Some(Ok(Contact::Crossing(NonzeroSign::Positive))) => "cross+",
        Some(Ok(Contact::Crossing(NonzeroSign::Negative))) => "cross-",
        Some(Ok(Contact::Mixed { .. })) => "mixed",
        Some(Ok(Contact::Crossings { .. })) => "crossings",
    }
}

fn draw(rng: &mut Rng, e: f64) -> Option<([Wall; 2], (f64, f64), f64)> {
    let p = 1 + rng.below(3);
    let spans = 1 + rng.below(4);
    let mut knots = vec![0.0; p + 1];
    let mut at = 0.0;
    for k in 0..spans {
        // No shorter than the band, whose spans at an end the reader drops
        // (`a_short_knot_span_at_an_end_is_read`).
        let least = 1e-8_f64.max(11.0 * e);
        at += grain(rng.log_uniform(least, 1.0)).max(least);
        at = grain(at);
        let m = if k + 1 == spans {
            p + 1
        } else {
            1 + rng.below(p)
        };
        knots.extend(vec![at; m]);
    }
    let n = knots.len() - p - 1;
    let sign = |rng: &mut Rng| if rng.below(2) == 0 { -1.0 } else { 1.0 };
    // A row running along x near the origin, its steps from the band up.
    let short = rng.below(2) == 0;
    // In one plane with both steps, so the walls go on flat but for the
    // gap and the tilt.
    let flat = rng.below(4) > 0;
    let mut x = 0.0;
    let mut row = Vec::new();
    for _ in 0..n {
        let bend = if short { e } else { 0.3 };
        row.push([
            x,
            bend * rng.range(-1.0, 1.0),
            if flat {
                0.0
            } else {
                bend * rng.range(-1.0, 1.0)
            },
        ]);
        x += if short {
            rng.log_uniform(e, 1e3 * e)
        } else {
            rng.log_uniform(1e-3, 1.0)
        };
    }
    let rational = rng.below(2) == 0;
    let w = |rng: &mut Rng| -> Vec<f64> {
        (0..n)
            .map(|_| if rational { rng.range(0.3, 3.0) } else { 1.0 })
            .collect()
    };
    let (w0, wp, wm) = (w(rng), w(rng), w(rng));
    // The gap: along the row's square directions mostly.
    let size = rng.log_uniform(1e-6, 1.2) * e;
    let gap: Vec<[f64; 3]> = (0..n)
        .map(|_| {
            [
                0.3 * size * rng.range(-1.0, 1.0),
                size * rng.range(-0.7, 0.7),
                size * rng.range(-0.7, 0.7),
            ]
        })
        .collect();
    let step = [rng.range(-3.0, 3.0), 1.0, 0.0];
    let lean = rng.range(-3.0, 3.0);
    let tilt = rng.log_uniform(1e-13, 1.0) * sign(rng);
    let turns = rng.below(2) == 0;
    let same = rng.below(3) > 0;
    let mut plus1 = Vec::new();
    let mut row_m = Vec::new();
    let mut minus1 = Vec::new();
    for i in 0..n {
        let r = row[i];
        plus1.push([r[0] + step[0], r[1] + step[1], r[2]]);
        let m: [f64; 3] = core::array::from_fn(|k| r[k] + gap[i][k]);
        let side = if same { -1.0 } else { 1.0 };
        let z = if turns {
            tilt * rng.range(-1.0, 1.0)
        } else {
            tilt * rng.range(0.2, 1.0)
        };
        minus1.push([m[0] + lean, m[1] + side, m[2] + z]);
        row_m.push(m);
    }
    let pose = |rng: &mut Rng| Pose {
        backwards: rng.below(2) == 0,
        end: rng.below(2) == 0,
        transposed: rng.below(2) == 0,
        shift: if rng.below(2) == 0 {
            0.0
        } else {
            grain(rng.range(-3.0, 3.0))
        },
    };
    let (pp, pm) = (pose(rng), pose(rng));
    let plus = Wall::new(&knots, p, [row, plus1], [w0.clone(), wp], pp)?;
    let minus = Wall::new(&knots, p, [row_m, minus1], [w0, wm], pm)?;
    let span = if rng.below(4) == 0 {
        (grain(at * 0.21), grain(at * 0.83))
    } else {
        (0.0, at)
    };
    Some(([plus, minus], span, at))
}

/// What is wrong with `got`, held against the sine at samples of the edge.
fn wrong(walls: &[Wall; 2], span: (f64, f64), got: &str, e: f64) -> Option<String> {
    let [plus, minus] = walls;
    let knots: Vec<f64> = {
        let mut k: Vec<f64> = vec![span.0];
        let axis = if plus.pose.transposed {
            plus.chart.knot_values_v()
        } else {
            plus.chart.knot_values_u()
        };
        let mut own: Vec<f64> = axis
            .runs()
            .map(|(x, _)| (if plus.pose.backwards { -x } else { x }) - plus.pose.shift)
            .filter(|&x| x > span.0 && x < span.1)
            .collect();
        own.sort_by(f64::total_cmp);
        k.extend(own);
        k.push(span.1);
        k
    };
    let slack = e * (1.0 + 1e-6);
    // Whether each sample is of the class: definitely back in the band.
    let mut back = Vec::new();
    for w in knots.windows(2) {
        for f in [
            1e-3, 0.01, 0.03, 0.1, 0.2, 0.35, 0.5, 0.65, 0.8, 0.9, 0.97, 0.99, 0.999,
        ] {
            let t = grain(w[0] + (w[1] - w[0]) * f);
            if t <= w[0] || t >= w[1] {
                continue;
            }
            let (lo, hi) = sine(plus, minus, t)?;
            match got {
                "touch" if lo > slack || hi < -slack => {
                    return Some(format!("a touch where the sine is [{lo:e}, {hi:e}] at {t}"));
                }
                "cross+" if hi < -slack => {
                    return Some(format!("cross+ where the sine is [{lo:e}, {hi:e}] at {t}"));
                }
                "cross-" if lo > slack => {
                    return Some(format!("cross- where the sine is [{lo:e}, {hi:e}] at {t}"));
                }
                "cross+" => back.push(hi <= 0.99 * e),
                "cross-" => back.push(lo >= -0.99 * e),
                _ => {}
            }
        }
    }
    // A crossing is within the band only next to an end of the edge.
    if let (Some(a), Some(b)) = (back.iter().position(|x| !x), back.iter().rposition(|x| !x))
        && back[a..=b].iter().any(|&x| x)
    {
        return Some(format!(
            "{got} whose sine is back in the band inside the edge"
        ));
    }
    (!back.is_empty() && back.iter().all(|&x| x)).then(|| format!("{got} in the band throughout"))
}

/// **No class is decided that the walls' own normals refute**, over rows
/// apart by up to the band's edge: rational and not, repeated knots, spans
/// a band long, each wall posed on either side of its chart, transposed,
/// run either way and shifted.
#[test]
fn no_class_is_decided_against_the_walls_own_normals() {
    let band = Band::linear(Tol::witness()).unwrap();
    let e = band.zero();
    let mut rng = test_utils::fuzz::start("contact_attack");
    let mut seen = std::collections::BTreeMap::<(&str, &str), usize>::new();
    let budget = geom_core::SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    let mut bad = Vec::new();
    let env = |name: &str, or: u64| std::env::var(name).map_or(or, |d| d.parse().unwrap());
    let (secs, symbolic) = (env("ATTACK_SECS", 5), env("ATTACK_SYM", 0) > 0);
    let start = std::time::Instant::now();
    let mut spent = [std::time::Duration::ZERO; 3];
    let mut k = 0;
    while start.elapsed().as_secs() < secs {
        k += 1;
        let Some((walls, span, _)) = draw(&mut rng, e) else {
            continue;
        };
        let [p, m] = &walls;
        let mut timed = |lane: usize, read: &dyn Fn() -> &'static str| {
            let at = std::time::Instant::now();
            let got = read();
            spent[lane] += at.elapsed();
            got
        };
        let mut reads = Vec::new();
        if symbolic {
            // Small nets only: the expression of a deep product is slow to
            // build.
            if p.chart.control().len() > 6 {
                continue;
            }
            reads.push((
                "Sym",
                timed(2, &|| {
                    geom_core::sym::with_session(budget, || {
                        read::<geom_core::Sym<Interval>>(p, m, span, band)
                    })
                    .0
                }),
            ));
        } else {
            reads.push(("f64", timed(0, &|| read::<f64>(p, m, span, band))));
            reads.push(("Interval", timed(1, &|| read::<Interval>(p, m, span, band))));
        }
        for (lane, got) in reads {
            *seen.entry((lane, got)).or_default() += 1;
            if let Some(why) = wrong(&walls, span, got, e) {
                bad.push(format!(
                    "{k} {lane}: {why}; poses {:?} {:?}",
                    p.pose, m.pose
                ));
            }
        }
    }
    println!("{k} draws, lanes {spent:?}, {seen:?}");
    assert!(
        bad.is_empty(),
        "{} wrong:\n{}",
        bad.len(),
        bad[..bad.len().min(12)].join("\n")
    );
}

/// The two walls over `knots`, each its row and its step's row, posed at
/// the `v`-start, the minus one run backwards where `backwards`.
fn posed(
    (knots, p): (&[f64], usize),
    plus: [Vec<[f64; 3]>; 2],
    minus: [Vec<[f64; 3]>; 2],
    backwards: bool,
) -> [Wall; 2] {
    let pose = |backwards| Pose {
        backwards,
        end: false,
        transposed: false,
        shift: 0.0,
    };
    let ones = || [vec![1.0; plus[0].len()], vec![1.0; plus[0].len()]];
    let (wp, wm) = (ones(), ones());
    [
        Wall::new(knots, p, plus, wp, pose(false)).unwrap(),
        Wall::new(knots, p, minus, wm, pose(backwards)).unwrap(),
    ]
}

/// **An end read one order down concedes the gap's charge with the lower
/// orders** (`contact::end_read_factor`). The sine read grows from zero at
/// the edge's start to thirty bands, and the minus row's turn takes five
/// and a half off it (or adds them) throughout, so on one side the walls
/// cross the other way over the edge's first fifth. Red (a crossing of one
/// sign) where the charge is not conceded.
#[test]
fn an_end_read_one_order_down_pays_the_gap() {
    let band = Band::linear(Tol::witness()).unwrap();
    let e = band.zero();
    for lean in [6.0, -6.0] {
        let row = |z: f64| vec![[0.0; 3], [1.0, 0.0, z]];
        let step = |z: f64, a: f64, b: f64, y: f64, t: f64| vec![[a, y, 0.0], [1.0 + b, y, z + t]];
        let walls = posed(
            (&[0.0, 0.0, 1.0, 1.0], 1),
            [row(0.0), step(0.0, 0.0, 0.0, 1.0, 0.0)],
            [row(0.9 * e), step(0.9 * e, lean, lean, -1.0, 30.0 * e)],
            false,
        );
        let got = read::<f64>(&walls[0], &walls[1], (0.0, 1.0), band);
        assert_eq!(
            wrong(&walls, (0.0, 1.0), got, e),
            None,
            "lean {lean}: {got}"
        );
        println!("lean {lean}: {got}");
    }
}

/// **The crossing's sign is the walls' own whichever way the minus image
/// runs its row**: red where the reversed chart's normal is not turned
/// back.
#[test]
fn a_crossings_sign_is_the_walls_whichever_way_the_minus_row_runs() {
    let band = Band::linear(Tol::witness()).unwrap();
    for (up, backwards) in [(1.0, false), (1.0, true), (-1.0, false), (-1.0, true)] {
        let row = || vec![[0.0; 3], [1.0, 0.0, 0.0]];
        let walls = posed(
            (&[0.0, 0.0, 1.0, 1.0], 1),
            [row(), vec![[0.0, 1.0, 0.0], [1.0, 1.0, 0.0]]],
            [row(), vec![[0.0, 0.0, up], [1.0, 0.0, up]]],
            backwards,
        );
        let (lo, hi) = sine(&walls[0], &walls[1], 0.25).unwrap();
        let want = if lo > 0.5 { "cross+" } else { "cross-" };
        assert!(lo > 0.5 || hi < -0.5);
        let got = read::<f64>(&walls[0], &walls[1], (0.0, 1.0), band);
        assert_eq!(got, want, "up {up}, backwards {backwards}");
    }
}

/// **Rows of one net's points on other knots or weights are two**, and on
/// knots one up to a shift are one. Red where either is not compared.
#[test]
fn rows_on_other_knots_or_weights_are_two() {
    use geom_core::spline::Knots;
    let band = Band::linear(Tol::witness()).unwrap();
    let points: Vec<Point3<f64>> = [0.0, 0.5, 1.0].map(|x| Point3::new(x, 0.0, 0.0)).into();
    let knots = |s: f64, m: f64| {
        Knots::from(KnotVector::clamped(vec![s, s, s + m, s + 1.0, s + 1.0], 1).unwrap())
    };
    let one = [1.0; 3];
    let read = |k: &Knots<f64>, w: &[f64]| {
        crate::contact::one_row((&knots(0.0, 0.5), &points, &one), (k, &points, w), band).unwrap()
    };
    assert!(read(&knots(0.0, 0.5), &one));
    assert!(read(&knots(2.0, 0.5), &one), "knots one up to a shift");
    assert!(!read(&knots(0.0, 0.25), &one), "another interior knot");
    assert!(!read(&knots(0.0, 0.5), &[1.0, 2.0, 1.0]), "another weight");
}

/// **A knot span at an end of the edge is read however short it is in the
/// parameter**: one net along both walls, a metre long over each knot span,
/// the last span half of ε in the parameter, and the walls cross the other
/// way over it. Red on PR 9843's head and on its base alike: the span's
/// place against the edge (`contact_row_span`) reads the parameter as a
/// length, so the span is dropped and the edge reads as one crossing.
#[test]
fn a_short_knot_span_at_an_end_is_read() {
    let band = Band::linear(Tol::witness()).unwrap();
    let end = 1.0 + 0.5 * band.zero();
    let row = || vec![[0.0; 3], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
    let step = |y: f64, z: [f64; 3]| (0..3).map(|i| [i as f64, y, z[i]]).collect::<Vec<_>>();
    let walls = posed(
        (&[0.0, 0.0, 1.0, end, end], 1),
        [row(), step(1.0, [0.0; 3])],
        [row(), step(-1.0, [0.5, 0.5, -0.5])],
        false,
    );
    let at = |t| sine(&walls[0], &walls[1], t).unwrap();
    let (first, last) = (at(0.5), at(1.0 + 0.45 * band.zero()));
    assert!(first.0 * last.1 < 0.0, "{first:?}, {last:?}");
    let got = read::<f64>(&walls[0], &walls[1], (0.0, end), band);
    assert!(
        !got.starts_with("cross") || got == "crossings",
        "{got}: {first:?}, {last:?}"
    );
}
