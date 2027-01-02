//! Rows of the high-order rule: against closed forms, against its own
//! later rounds, and against the grid rules that it stands in for.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![allow(clippy::cast_precision_loss)]

use core::f64::consts::{FRAC_1_SQRT_2, PI};
use core::num::NonZeroUsize;

use geom::{BlendDescription, BlendForm, BlendSupport, NormalSide, Surface};
use geom_core::interval::certification::Certification;
use geom_core::interval::{Interval, certified_hi, certified_lo};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, Vec3};
use test_utils::fuzz::{self, Rng};

use super::super::net::{PatchNet, PatchRect, RVec3, lines_collapsed_by};
use super::super::rational::{grid_patch, grids_set_up_by, rational_patch};
use super::super::run::{CellLane, CellRounds, CellsRun};
use super::super::test_target::patch;
use super::{Asked, Axis, READINGS, Rule, Tensor, grid_width, square_gap};
use crate::props::PropsError;
use crate::props::bracket::pt;
use crate::{SpineStretch, StretchEnd};

test_utils::gated_to![
    "crates/geom-brep/src/props/quad/ellipse.rs",
    "crates/geom-brep/src/props/quad/rational.rs",
];

/// The readings `run` takes: what a face costs, whatever the machine.
fn readings_by(run: impl FnOnce()) -> usize {
    let before = READINGS.with(core::cell::Cell::get);
    run();
    READINGS.with(core::cell::Cell::get) - before
}

/// A net's flux and area at a round, over its whole chart.
struct Read {
    flux: Interval,
    area: Interval,
}

/// `net` whole at `round`, by the lane or by the grid rules alone.
fn read(net: &PatchNet<'_>, round: usize, on_grid: bool) -> Read {
    let ((u0, u1), (v0, v1)) = (net.knots_u().domain(), net.knots_v().domain());
    let rect = PatchRect::new((u0, u1, v0, v1)).unwrap();
    let band = Band::linear(Tol::witness()).unwrap();
    let every = |lane: &CellLane<'_>| {
        let run = (lane.read)(CellRounds::Every(round))?;
        Ok((run, (lane.area)(None)?.enclosure()))
    };
    let run: Result<(CellsRun, Interval), PropsError> = if on_grid {
        grid_patch::<f64, _>(net, rect, 1.0, 0.0, band, every)
    } else {
        rational_patch::<f64, _>(net, rect, 1.0, 0.0, band, every)
    };
    let (run, area) = run.unwrap();
    Read {
        flux: run
            .cells
            .iter()
            .fold(run.rest, |sum, cell| sum + cell.unwrap().flux),
        area,
    }
}

fn one_span(degree: usize) -> KnotVector {
    KnotVector::unit_segment(NonZeroUsize::new(degree).unwrap())
}

/// A quarter of the surface that the arc of radius `r` about `(big, 0)`
/// turns about the `z` axis: a torus's outer upper quarter, or an octant of
/// a sphere where `big` is zero, whose pole is a whole side of the chart.
fn quarter(big: f64, r: f64) -> (Vec<RVec3>, Vec<f64>) {
    let arc = [(1.0, 0.0, 1.0), (1.0, 1.0, FRAC_1_SQRT_2), (0.0, 1.0, 1.0)];
    let (mut points, mut weights) = (Vec::new(), Vec::new());
    for (x, y, wu) in arc {
        for (out, up, wv) in arc {
            let rho = big + r * out;
            points.push([pt(rho * x), pt(rho * y), pt(r * up)]);
            weights.push(wu * wv);
        }
    }
    (points, weights)
}

fn meet(a: Interval, b: Interval) -> bool {
    certified_lo(a) <= certified_hi(b) && certified_lo(b) <= certified_hi(a)
}

/// **Every round holds the closed forms**, on a quarter torus and on an
/// octant with its pole, and two rounds, one an axis, narrow the flux a
/// hundredfold. Red when a remainder leaves out an axis, when the area's
/// defect is dropped or taken off the wrong side, or when a halving loses a
/// piece.
#[test]
fn every_round_holds_the_closed_forms() {
    let kv = one_span(2);
    let (big, r) = (2.0, 0.5);
    // `n dA = (cos φ cos θ, cos φ sin θ, sin φ)·r(R + r cos φ) dφ dθ` and
    // `S·n = R cos φ + r`, over a quarter turn of each angle.
    let torus_flux = 0.5 * PI * r * (big * big + 0.25 * PI * big * r + 0.5 * PI * r * big + r * r);
    let torus_area = 0.5 * PI * r * (0.5 * PI * big + r);
    for (name, (points, weights), flux, area) in [
        ("torus", quarter(big, r), torus_flux, torus_area),
        ("octant", quarter(0.0, 1.0), 0.5 * PI, 0.5 * PI),
    ] {
        let net = patch(&kv, &kv, &points, &weights);
        let mut widths = Vec::new();
        for round in 0..3 {
            let at = read(&net, round, false);
            let off = (certified_lo(at.flux) - flux).max(flux - certified_hi(at.flux));
            assert!(
                off <= 4e-15 * flux,
                "{name}, round {round}: {:?} against {flux}",
                at.flux
            );
            let off = (certified_lo(at.area) - area).max(area - certified_hi(at.area));
            assert!(
                off <= 4e-15 * area,
                "{name}, round {round}: {:?} against {area}",
                at.area
            );
            widths.push(at.flux.width());
        }
        for (before, after) in widths.iter().zip(&widths[2..]) {
            assert!(
                *after <= (0.01 * before).max(1e-12 * flux),
                "{name}: {widths:?}"
            );
        }
    }
}

/// **The rule and the grid rules enclose one number, and the rule's area is
/// no wider**, by its argument; nor is its flux on these nets, which is no
/// theorem: over a plate whose weight alone varies the grid's hulls vanish
/// and the rule, which bounds `N` and `w³` apart, is far the wider. Over
/// nets of every degree it serves and one it declines, from nearly
/// flat ones of nearly equal weights to folded ones whose weights range
/// over twenty times. The width that the rule is held to
/// ([`super::grid_width`]) is itself no more than the grid's. Red when that
/// overstates the grid's, or a bound falls short by more than its width.
#[test]
fn the_rule_is_no_wider_than_the_grid_rules_it_stands_in_for() {
    let mut rng: Rng = fuzz::start("ellipse_rule_against_grid");
    for case in 0..fuzz::scaled(8) {
        let degree = |rng: &mut Rng| 1 + (rng.unit() * 5.0) as usize;
        let (p, q) = (degree(&mut rng), degree(&mut rng));
        let (bump, spread) = (
            10f64.powf(-4.0 * rng.unit()),
            3.0 * 10f64.powf(-4.0 * rng.unit()),
        );
        let (ku, kv) = (one_span(p), one_span(q));
        let (mut points, mut weights) = (Vec::new(), Vec::new());
        for i in 0..=p {
            for j in 0..=q {
                let mut off = || bump * (rng.unit() - 0.5);
                points.push([
                    pt(i as f64 / p as f64 + off()),
                    pt(j as f64 / q as f64 + off()),
                    pt(1.0 + off()),
                ]);
                weights.push((spread * (rng.unit() - 0.5)).exp());
            }
        }
        let net = patch(&ku, &kv, &points, &weights);
        for round in 0..2 {
            let (rule, grid) = (read(&net, round, false), read(&net, round, true));
            let what = || {
                format!(
                    "case {case}, {p} x {q}, bump {bump}, spread {spread}, round {round}; {}",
                    fuzz::replay()
                )
            };
            assert!(
                meet(rule.flux, grid.flux),
                "{}: {:?} and {:?}",
                what(),
                rule.flux,
                grid.flux
            );
            assert!(
                meet(rule.area, grid.area),
                "{}: {:?} and {:?}",
                what(),
                rule.area,
                grid.area
            );
            // The rounding of either sum, at the size of the face.
            let slack = 1e-12;
            assert!(
                rule.flux.width() <= grid.flux.width() + slack,
                "{}: flux",
                what()
            );
            assert!(
                rule.area.width() <= grid.area.width() + slack,
                "{}: area",
                what()
            );
            if let Some(rule) = Rule::of(&net) {
                let (frame, piece) = Rule::piece(&net, (0.0, 1.0), (0.0, 1.0)).unwrap();
                let held = rule.width_of_grid(&rule.nodes(&frame, &piece));
                assert!(
                    held <= grid.area.width() + slack,
                    "{}: the rule is held to {held}, the grid's is {:?}",
                    what(),
                    grid.area
                );
            }
        }
    }
}

/// **Every round's enclosure holds the next one's**, but for rounding: the
/// next is hundreds of times narrower, so its middle stands for the truth
/// on nets that have no closed form.
#[test]
fn a_rounds_flux_holds_the_next_rounds() {
    let mut rng: Rng = fuzz::start("ellipse_rule_rounds");
    for case in 0..fuzz::scaled(40) {
        let (ku, kv) = (one_span(1 + case % 4), one_span(1 + (case / 4) % 4));
        let count = (ku.degree() + 1) * (kv.degree() + 1);
        let points: Vec<RVec3> = (0..count)
            .map(|k| {
                let (i, j) = (k / (kv.degree() + 1), k % (kv.degree() + 1));
                [
                    pt(i as f64 + rng.unit()),
                    pt(j as f64 + rng.unit()),
                    pt(rng.unit()),
                ]
            })
            .collect();
        let weights: Vec<f64> = (0..count).map(|_| (rng.unit() - 0.5).exp()).collect();
        let net = patch(&ku, &kv, &points, &weights);
        let fluxes = [0, 1, 2].map(|round| read(&net, round, false).flux);
        for pair in fluxes.windows(2) {
            let slack = 1e-12;
            assert!(
                certified_lo(pair[0]) - slack <= certified_lo(pair[1])
                    && certified_hi(pair[1]) <= certified_hi(pair[0]) + slack,
                "case {case}: {fluxes:?}; {}",
                fuzz::replay()
            );
        }
    }
}

/// **The area's defect is charged, and below**: on strips
/// `((u − t)², v, 0)` folded at `u = t`, whose area is `t² + (1 − t)²` in
/// closed form, each read as one piece. The normal vanishes along the fold,
/// so `σ` is far from `|M|` and the first term stands over the area, past
/// its remainder on many of them. Red when the defect is dropped, or is
/// added above. (Over a whole cell the other pieces' remainders are wider
/// than the fold's defect, so the cell's own bracket would not show it.)
#[test]
fn a_folded_strips_area_is_held() {
    let (ku, kv) = (one_span(2), one_span(1));
    let mut past_the_remainder = 0;
    for step in 1..30 {
        let t = f64::from(step) / 30.0 - 0.003;
        // `(u − t)²` in Bernstein form.
        let bend = [t * t, t * t - t, (1.0 - t) * (1.0 - t)];
        let points: Vec<RVec3> = bend
            .into_iter()
            .flat_map(|x| [0.0, 1.0].map(|y| [pt(x), pt(y), pt(0.0)]))
            .collect();
        let net = patch(&ku, &kv, &points, &[1.0; 6]);
        let truth = t * t + (1.0 - t) * (1.0 - t);
        let unit = (0.0, 1.0);
        let holds = |area: Interval| {
            certified_lo(area) <= truth + 1e-14 && truth <= certified_hi(area) + 1e-14
        };
        let rule = Rule::of(&net).unwrap();
        if step % 10 == 1 {
            let asked = Asked {
                flux: true,
                area: true,
            };
            let whole = rule.cell(&net, unit, unit, asked).area.unwrap();
            assert!(holds(whole), "folded at {t}: {whole:?} misses {truth}");
        }
        let (frame, piece) = Rule::piece(&net, unit, unit).unwrap();
        let one = rule.area(&rule.nodes(&frame, &piece));
        let rest = certified_hi(one.rest[0] + one.rest[1]);
        if !(rest.is_finite() && one.defect.is_finite()) {
            continue;
        }
        let held = one.held();
        assert!(
            holds(held),
            "folded at {t}, one piece: {held:?} misses {truth}"
        );
        past_the_remainder += usize::from(certified_lo(one.first) - truth > 2.0 * rest);
    }
    assert!(
        past_the_remainder > 5,
        "the defect shows on {past_the_remainder} strips"
    );
}

/// **The coefficients read off the nodes are the polynomial's**: `T_k`'s
/// values give the `k`th unit row, at both rules' node counts.
#[test]
fn chebyshev_coefficients_come_back_from_the_nodes() {
    for degree in [3, 4] {
        let axis = Axis::of(degree).unwrap();
        for k in 0..axis.terms() {
            let values: Vec<Interval> = (0..axis.nodes())
                .map(|j| {
                    let x = pt(2.0 * j as f64 / axis.m as f64 - 1.0);
                    let (mut a, mut b) = (pt(1.0), x);
                    for _ in 0..k {
                        (a, b) = (b, pt(2.0) * x * b - a);
                    }
                    a
                })
                .collect();
            for l in 0..axis.terms() {
                let got = values
                    .iter()
                    .enumerate()
                    .fold(Interval::zero(), |s, (j, v)| {
                        s + axis.chebyshev[l * axis.nodes() + j] * *v
                    });
                let want = if k == l { 1.0 } else { 0.0 };
                assert!(
                    got.contains(want) && got.width() < 1e-9,
                    "degree {degree}, T_{k}'s coefficient {l}: {got:?}"
                );
            }
        }
    }
}

/// A 1 mm fillet between crossing cylinders of radii 10 and 6 mm, fitted to
/// `eps`.
fn fillet(eps: f64) -> geom::NurbsSurface<f64> {
    let axis = |z: Vec3<f64>, x: Vec3<f64>, radius: f64| BlendSupport {
        surface: Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), z, x),
            radius: geom::Radius::fixture(radius, Tol::witness()),
        },
        side: NormalSide::Along,
    };
    let (x, z) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
    let start = Point3::new(0.011, 0.0, 0.007);
    let description = BlendDescription {
        form: BlendForm::Ball,
        supports: [axis(z, x, 0.010), axis(x, z, 0.006)],
        length: 0.001,
        witness: start,
    };
    let stretch = SpineStretch {
        start,
        along: Vec3::new(0.0, 1.0, 0.0),
        end: StretchEnd::Closes,
    };
    crate::blend_fit::fit_to(&description, &stretch, eps).unwrap()
}

/// **A fitted fillet costs a few readings a span, and no grid cell**: round
/// 0 with its area is at most eight a span. The cut goes across the band,
/// where its width comes from; one that went along it as well would take
/// twice as many. Red when a span falls to the grid rules, or is cut on
/// the axis of the lesser remainder.
#[test]
fn a_fitted_fillets_reading_is_a_few_a_span() {
    let fit = fillet(1e-6);
    let [ku, kv] = [fit.knot_values_u(), fit.knot_values_v()]
        .map(|k| KnotVector::clamped(k.values().to_vec(), k.degree()).unwrap());
    let points: Vec<RVec3> = fit
        .control()
        .iter()
        .map(|p| [pt(p.x), pt(p.y), pt(p.z)])
        .collect();
    let net = patch(&ku, &kv, &points, fit.weights());
    let spans = ku.control_count() - ku.degree();
    let mut readings = 0;
    let lines = lines_collapsed_by(|| {
        readings = readings_by(|| {
            let at = read(&net, 0, false);
            assert!(at.area.width() < 0.02 * certified_lo(at.area));
        });
    });
    assert!(
        (spans..=8 * spans).contains(&readings) && lines == 0,
        "{spans} spans: {readings} readings and {lines} lines of the grid"
    );
}

/// **A declined cell is read on the one grid set up for its face**: a band
/// of 2 × 2 spans whose weights range over thousands, every cell of which
/// the rule declines, costs one set-up however many spans it has, and the
/// lines that it collapses and the readings before it is declined grow as
/// the spans. A band of equal length that the rule serves sets up none. Red
/// when a declined cell is read as a face of its own (a set-up, and the
/// whole net refined, for each).
#[test]
fn declined_cells_share_one_grid() {
    let cost = |spans: usize, heavy: f64| {
        let mut knots = vec![0.0; 2];
        knots.extend((0..=spans).map(|k| k as f64));
        knots.extend([spans as f64; 2]);
        let (ku, kv) = (KnotVector::clamped(knots, 2).unwrap(), one_span(2));
        let (mut points, mut weights) = (Vec::new(), Vec::new());
        for i in 0..ku.control_count() {
            for j in 0..3 {
                let odd = (i + j) % 2;
                points.push([
                    pt(0.1 * i as f64),
                    pt(0.5 * j as f64),
                    pt(1.0 + 0.1 * odd as f64),
                ]);
                weights.push(if odd == 0 { 1.0 } else { heavy });
            }
        }
        let net = patch(&ku, &kv, &points, &weights);
        let (mut lines, mut readings) = (0, 0);
        let set_ups = grids_set_up_by(|| {
            lines = lines_collapsed_by(|| {
                readings = readings_by(|| {
                    read(&net, 0, false);
                });
            });
        });
        (set_ups, lines, readings)
    };
    let (few, many) = (cost(4, 3000.0), cost(12, 3000.0));
    assert_eq!((few.0, many.0), (1, 1), "one set-up a face");
    for (what, few, many) in [("lines", few.1, many.1), ("readings", few.2, many.2)] {
        // Three times the spans. The end spans' cells differ from the inner
        // ones, and a set-up for each cell would take nine times.
        assert!(
            few > 0 && many <= 4 * few,
            "{what}: {few} at 4 spans, {many} at 12"
        );
    }
    let served = cost(12, 1.2);
    assert_eq!((served.0, served.1), (0, 0), "a band that is served");
}

/// **A piece that has no bound is not served as one of no remainder**: over
/// a net whose weights go up and down by thousands, `w` is held off zero on
/// no ellipse about the whole piece, and the nodes' mean is far off. What
/// the cell answers, by smaller pieces or by the grid, meets what the grid
/// alone reads. Red when a bound that is no number is taken as zero.
#[test]
fn a_piece_with_no_bound_is_not_served() {
    let kv = one_span(2);
    let points: Vec<RVec3> = (0..9)
        .map(|k| {
            [
                pt(0.5 * f64::from(k / 3)),
                pt(0.5 * f64::from(k % 3)),
                pt(1.0 + 0.1 * f64::from(k % 2)),
            ]
        })
        .collect();
    for heavy in [100.0, 300.0, 3000.0] {
        let weights: Vec<f64> = (0..9)
            .map(|k| if k % 2 == 0 { 1.0 } else { heavy })
            .collect();
        let net = patch(&kv, &kv, &points, &weights);
        let rule = Rule::of(&net).unwrap();
        let (frame, piece) = Rule::piece(&net, (0.0, 1.0), (0.0, 1.0)).unwrap();
        let whole = rule.flux(&rule.nodes(&frame, &piece));
        assert!(
            whole.rest.iter().any(|r| !r.is_certified()),
            "{heavy}: the whole piece has no bound: {:?}",
            whole.rest
        );
        let (rule, grid) = (read(&net, 0, false), read(&net, 1, true));
        assert!(
            meet(rule.flux, grid.flux) && meet(rule.area, grid.area),
            "{heavy}: {:?} and {:?}, {:?} and {:?}",
            rule.flux,
            grid.flux,
            rule.area,
            grid.area
        );
    }
}

/// **What `square_gap` leaves out of its product is charged**: with
/// `M = 1 + T_6/2048` and `σ = 1` the gap is `|M² − 1| = 2/2048 + 1/2048²`
/// at the end of the axis, and `T_6`'s term is under the block's cut. Red
/// when the coefficients outside the block are not charged: the gap reads
/// nothing. No enclosure shows it, the remainder being wider, so the
/// function's own claim is held.
#[test]
fn a_gap_charges_the_terms_it_does_not_multiply() {
    let small = 1.0 / 2048.0;
    let mut m = Tensor {
        nu: 8,
        nv: 1,
        c: vec![[Interval::zero(); 3]; 8],
    };
    m.c[0][2] = pt(1.0);
    m.c[6][2] = pt(small);
    let sigma = Tensor {
        nu: 1,
        nv: 1,
        c: vec![pt(1.0)],
    };
    let gap = square_gap(&m, &sigma);
    assert!(gap >= 2.0 * small + small * small, "{gap:e}");
}

/// **The width read for the grid is at most the grid's where its hull
/// clips it**: a normal that turns and keeps its length has a grid cell of
/// no width, and on a shallow arc by a straight line the grid's cells are
/// clipped to the range of `|n|`, hundreds of times under their pads. Red
/// when the cap at that range is left out.
#[test]
fn the_width_read_for_the_grid_is_clipped_as_its_cells_are() {
    let turning: Vec<RVec3> = (0..81)
        .map(|k| {
            let at = 0.2 * (k / 9) as f64;
            [pt(at.cos()), pt(at.sin()), pt(0.0)]
        })
        .collect();
    assert_eq!(grid_width(&turning, &[pt(1.0); 81], (8, 8)), 0.0);
    for turn in [0.2f64, 0.01] {
        let (cos, sin) = ((0.5 * turn).cos(), (0.5 * turn).sin());
        let (mut points, mut weights) = (Vec::new(), Vec::new());
        for (x, y, w) in [(cos, -sin, 1.0), (1.0 / cos, 0.0, cos), (cos, sin, 1.0)] {
            for z in [0.0, 1.0] {
                points.push([pt(x), pt(y), pt(z)]);
                weights.push(w);
            }
        }
        let (ku, kv) = (one_span(2), one_span(1));
        let net = patch(&ku, &kv, &points, &weights);
        let rule = Rule::of(&net).unwrap();
        let (frame, piece) = Rule::piece(&net, (0.0, 1.0), (0.0, 1.0)).unwrap();
        let held = rule.width_of_grid(&rule.nodes(&frame, &piece));
        let grid = read(&net, 0, true).area.width();
        assert!(held <= grid, "an arc of {turn}: {held:e} against {grid:e}");
    }
}

/// **A boundary pad that is no number refuses the face by its type**, on
/// the rule's path as on the grid's.
#[test]
fn a_pad_that_is_no_number_refuses() {
    let kv = one_span(2);
    let (points, weights) = quarter(2.0, 0.5);
    let net = patch(&kv, &kv, &points, &weights);
    let rect = PatchRect::new((0.0, 1.0, 0.0, 1.0)).unwrap();
    let band = Band::linear(Tol::witness()).unwrap();
    let every = |lane: &CellLane<'_>| (lane.read)(CellRounds::Every(0));
    for refused in [
        rational_patch::<f64, _>(&net, rect, 1.0, f64::NAN, band, every),
        grid_patch::<f64, _>(&net, rect, 1.0, f64::NAN, band, every),
    ] {
        assert!(matches!(
            refused,
            Err(PropsError::QuadratureUnsupported { .. })
        ));
    }
}
