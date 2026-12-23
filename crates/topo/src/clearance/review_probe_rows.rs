//! Review probes of a head's end as guessed (PR 10124): heads read by the
//! guess beside the parent's halving search, on edges whose speed varies.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]

use geom::Curve3;
use geom_core::{Band, Interval, Point3, Tol, Vec3, spline::KnotVector};

use super::rows::{cube_top, on_body};
use super::{Feet, RUN_CUTS, Regions, head_level, piece_within, within_band_from};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The parent's search (f6fead7b26): halving from the whole edge, each
/// piece certified. With the pieces it asked.
pub(super) fn halved(
    carrier: &Curve3<Interval>,
    span: (f64, f64),
    from_end: bool,
    w: &super::FaceRead<'_>,
    boundary: &super::Keyed<Interval>,
    region: &mut Regions<'_>,
    level: f64,
) -> (f64, &'static str, u64) {
    let near_end = |(t0, t1): (f64, f64)| if from_end { t1 } else { t0 };
    let far_end = |(t0, t1): (f64, f64)| if from_end { t0 } else { t1 };
    let mut stack = vec![span];
    let mut reached = near_end(span);
    let mut cuts = 0u32;
    let mut pieces = 0u64;
    let mut feet = Feet::on(carrier, w.surface, level);
    while let Some(piece) = stack.pop() {
        pieces += 1;
        if piece_within(&mut feet, piece, from_end, w, boundary, region) {
            reached = far_end(piece);
            continue;
        }
        let (t0, t1) = piece;
        let tm = geom::mid_param(t0, t1);
        if !(t0 < tm && tm < t1) {
            return (reached, "floor", pieces);
        }
        if cuts >= RUN_CUTS {
            return (reached, "cuts", pieces);
        }
        cuts += 1;
        let (near, far) = if from_end {
            ((tm, t1), (t0, tm))
        } else {
            ((t0, tm), (tm, t1))
        };
        stack.push(far);
        stack.push(near);
    }
    (far_end(span), "whole", pieces)
}

/// A straight edge from `p` along `d`, a unit long, as a quadratic whose
/// middle control point stands `m` of the way: its speed is `2m` at the
/// start and `2 − 2m` at the end.
fn uneven(p: Point3<f64>, d: Vec3<f64>, m: f64) -> Curve3<Interval> {
    let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let net = vec![p, p + d * m, p + d];
    let net = geom::NurbsCurve3::new(knots, net, vec![1.0; 3]).unwrap();
    Curve3::Nurbs(std::sync::Arc::new(net)).fixture_at(geom_core::lift::Certified)
}

/// How far a point stands from the unit cube's top face.
fn off_top(p: Point3<f64>) -> f64 {
    let out = |x: f64| (x - 1.0).max(-x).max(0.0);
    (out(p.x).powi(2) + out(p.y).powi(2) + (p.z - 1.0).powi(2)).sqrt()
}

fn at(c: &Curve3<Interval>, t: f64) -> Point3<f64> {
    c.eval(Interval::from_bounds(t, t)).map(super::place_mid)
}

/// An edge that starts on the top face `inset` inside its side `x = 1`,
/// runs square to that side at a rise of `sine`, and so runs off the face
/// while still within the level of its plane.
#[test]
fn review_a_head_that_runs_off_the_face_on_an_edge_of_uneven_speed() {
    let (body, face) = cube_top(Tol::witness());
    let level = head_level(band());
    let top = band().escalate();
    let mut short = Vec::new();
    for sine in [3e-5_f64, 1e-4, 3e-4, 1e-3] {
        for inset in [1e-6, 1e-5, 3e-5] {
            for m in [0.5, 0.6, 0.75, 0.9, 0.4, 0.25] {
                let p = Point3::new(1.0 - inset, 0.5, 1.0);
                let d = Vec3::new((1.0 - sine * sine).sqrt(), 0.0, sine);
                let curve = uneven(p, d, m);
                let span = (0.0, 0.25);
                let (new, pieces, old) = on_body(&body, face, None, band(), |w, boundary, regions| {
                    let (new, pieces) = crate::clearance::head_pieces_of(|| {
                        within_band_from(&curve, span, false, w, boundary, regions, band())
                    });
                    let old = halved(&curve, span, false, w, boundary, regions, level);
                    (new, pieces, old)
                });
                let (dn, d_old) = (off_top(at(&curve, new.reached)), off_top(at(&curve, old.0)));
                let line = format!(
                    "sine {sine:e} inset {inset:e} m {m}: new {:.4} eps {:?} in {pieces}; old {:.4} eps {} in {}",
                    dn / band().zero(),
                    new.stop,
                    d_old / band().zero(),
                    old.1,
                    old.2
                );
                println!("{line}");
                if dn < top && d_old >= top {
                    short.push(line.clone());
                }
                assert!(dn <= level * 1.000_01, "a head past the level: {line}");
            }
        }
    }
    assert!(short.is_empty(), "heads that end inside the band where the parent's end past it:\n{}", short.join("\n"));
}

/// What the rest reads from where each search's head ends, on three of the
/// run-off edges above.
#[test]
fn review_the_rest_after_a_head_that_ran_off_inside_the_band() {
    use crate::injective::near_run::PartAt;
    let (body, face) = cube_top(Tol::witness());
    let level = head_level(band());
    for (sine, inset, m) in [(1e-4, 1e-5, 0.75), (3e-5, 1e-5, 0.6), (1e-4, 1e-5, 0.5)] {
        let p = Point3::new(1.0 - inset, 0.5, 1.0);
        let d = Vec3::new((1.0_f64 - sine * sine).sqrt(), 0.0, sine);
        let curve = uneven(p, d, m);
        let span = (0.0, 0.25);
        on_body(&body, face, None, band(), |w, boundary, regions| {
            let new = within_band_from(&curve, span, false, w, boundary, regions, band());
            let old = halved(&curve, span, false, w, boundary, regions, level);
            for (what, from) in [("new", new.reached), ("old", old.0)] {
                let rest = super::read_to_face(
                    &PartAt::Edge(&curve, (Interval::from_bounds(from, from), Interval::from_bounds(span.1, span.1))),
                    w,
                    boundary,
                    regions,
                    band(),
                    super::STALL_CUTS,
                );
                println!(
                    "REST sine {sine:e} inset {inset:e} m {m}: {what} head ends {:.4} eps off ({:?}); its rest reads {rest:?}",
                    off_top(at(&curve, from)) / band().zero(),
                    if what == "new" { new.stop } else { None },
                );
            }
        });
    }
}

/// The curve `(x0 + t, 1/2, 1 + z)` over `[0, 1]`, `z` piecewise linear
/// through `knees`.
fn profile(x0: f64, knees: &[(f64, f64)]) -> Curve3<Interval> {
    let mut knots = vec![0.0, 0.0];
    let mut net = vec![Point3::new(x0, 0.5, 1.0 + knees[0].1)];
    for &(t, z) in knees {
        knots.push(t);
        net.push(Point3::new(x0 + t, 0.5, 1.0 + z));
    }
    knots.extend([1.0, 1.0]);
    net.push(Point3::new(x0 + 1.0, 0.5, 1.0 + knees[knees.len() - 1].1));
    let weights = vec![1.0; net.len()];
    let net = geom::NurbsCurve3::new(KnotVector::clamped(knots, 1).unwrap(), net, weights).unwrap();
    Curve3::Nurbs(std::sync::Arc::new(net)).fixture_at(geom_core::lift::Certified)
}

/// Edges that leave, return and leave again: the return between two of the
/// guess's steps, a return by less than an eps, an excursion that stays in
/// the slack. Each head beside the parent's, and what the rest reads.
#[test]
fn review_an_edge_that_returns() {
    use crate::injective::near_run::PartAt;
    let (body, face) = cube_top(Tol::witness());
    let level = head_level(band());
    let eps = band().zero();
    // (name, knees, whether the rest should clear)
    let cases: Vec<(&str, Vec<(f64, f64)>)> = vec![
        // out to 11.5 eps in a short bump between doubling steps, back to 0, out for good
        ("bump 11.5 between steps", vec![(0.30, 0.0), (0.301, 11.5 * eps), (0.302, 0.0), (0.6, 0.0), (0.61, 1e-6)]),
        // out to 50 eps in a bump 1e-6 wide
        ("needle 50", vec![(0.30, 0.0), (0.300_000_5, 50.0 * eps), (0.300_001, 0.0), (0.6, 0.0), (0.61, 1e-6)]),
        // out past the level, back by less than an eps to 10.5, out
        ("dip to 10.5", vec![(0.30, 0.0), (0.31, 11.5 * eps), (0.32, 10.5 * eps), (0.33, 1e-6)]),
        // out past the level, back into the band at 9.5, out
        ("dip to 9.5", vec![(0.30, 0.0), (0.31, 11.5 * eps), (0.32, 9.5 * eps), (0.33, 1e-6)]),
        // out to 10.5 (in the slack), back to 0, out
        ("slack 10.5", vec![(0.30, 0.0), (0.31, 10.5 * eps), (0.32, 0.0), (0.6, 0.0), (0.61, 1e-6)]),
        // out to 10.95 (in the guess's window), stays, back to 0, out
        ("window 10.95", vec![(0.30, 0.0), (0.31, 10.95 * eps), (0.4, 10.95 * eps), (0.41, 0.0), (0.6, 0.0), (0.61, 1e-6)]),
        // out to 10.95 and back to 9 (in band), then out
        ("window then 9", vec![(0.30, 0.0), (0.31, 10.95 * eps), (0.4, 10.95 * eps), (0.41, 9.0 * eps), (0.6, 9.0 * eps), (0.61, 1e-6)]),
    ];
    for (what, knees) in cases {
        let curve = profile(0.0, &knees);
        let span = (0.05, 0.95);
        let z = |t: f64| at(&curve, t).z - 1.0;
        on_body(&body, face, None, band(), |w, boundary, regions| {
            let (new, pieces) = crate::clearance::head_pieces_of(|| {
                within_band_from(&curve, span, false, w, boundary, regions, band())
            });
            let old = halved(&curve, span, false, w, boundary, regions, level);
            // The greatest height over the head, sampled.
            let most = (0..=20_000)
                .map(|i| z(span.0 + (new.reached - span.0) * f64::from(i) / 20_000.0))
                .fold(0.0, f64::max);
            let mut rest = |from: f64| {
                super::read_to_face(
                    &PartAt::Edge(&curve, (Interval::from_bounds(from, from), Interval::from_bounds(span.1, span.1))),
                    w,
                    boundary,
                    regions,
                    band(),
                    super::STALL_CUTS,
                )
            };
            println!(
                "RETURN {what}: new to t={:.9} ({:.4} eps, {:?}, {pieces} pieces, most {:.4} eps over it), rest {:?}; old to t={:.9} ({:.4} eps, {} in {}), rest {:?}",
                new.reached,
                z(new.reached) / eps,
                new.stop,
                most / eps,
                rest(new.reached),
                old.0,
                z(old.0) / eps,
                old.1,
                old.2,
                rest(old.0),
            );
            assert!(most <= level * 1.000_001, "{what}: a head past the level");
        });
    }
}

/// Heads of lines and uneven quadratics from a corner, a side and the
/// middle of the cube's top, either end, the guess beside the parent's
/// search: where each ends, its pieces and its time.
#[test]
fn review_heads_beside_the_parents() {
    let (body, face) = cube_top(Tol::witness());
    let level = head_level(band());
    let top = band().escalate();
    let eps = band().zero();
    let mut worse = Vec::new();
    let (mut t_new, mut t_old, mut p_new, mut p_old, mut n) = (0.0, 0.0, 0u64, 0u64, 0u32);
    let mut dearer = Vec::new();
    for (start, p) in [
        ("corner", Point3::new(0.0, 0.0, 1.0)),
        ("side", Point3::new(0.5, 0.0, 1.0)),
        ("middle", Point3::new(0.5, 0.5, 1.0)),
    ] {
        for phi_deg in [0.0_f64, 1.0, 45.0, 90.0, 135.0, 225.0, 315.0] {
            for sine in [0.0_f64, 1e-6, 1e-4, 1e-2, 0.3, 1.0, -1e-6] {
                for m in [0.5, 0.8] {
                    for from_end in [false, true] {
                        let phi = phi_deg.to_radians();
                        let c = (1.0 - sine * sine).sqrt();
                        let d = Vec3::new(c * phi.cos(), c * phi.sin(), sine) * 0.4;
                        // Read from its end, the edge is the same one stated backward.
                        let curve = if from_end { uneven(p + d, -d, m) } else { uneven(p, d, m) };
                        let span = (0.0, 1.0);
                        let (new, pieces, secs_new, old, secs_old) =
                            on_body(&body, face, None, band(), |w, boundary, regions| {
                                let start = std::time::Instant::now();
                                let (new, pieces) = crate::clearance::head_pieces_of(|| {
                                    within_band_from(&curve, span, from_end, w, boundary, regions, band())
                                });
                                let secs_new = start.elapsed().as_secs_f64();
                                let start = std::time::Instant::now();
                                let old = halved(&curve, span, from_end, w, boundary, regions, level);
                                (new, pieces, secs_new, old, start.elapsed().as_secs_f64())
                            });
                        let (dn, d_old) = (off_top(at(&curve, new.reached)), off_top(at(&curve, old.0)));
                        let line = format!(
                            "{start} phi {phi_deg} sine {sine:e} m {m} from_end {from_end}: new {:.4} eps at {:e} {:?} in {pieces} ({:.1} ms); old {:.4} eps at {:e} {} in {} ({:.1} ms)",
                            dn / eps, new.reached, new.stop, secs_new * 1e3,
                            d_old / eps, old.0, old.1, old.2, secs_old * 1e3
                        );
                        println!("HEAD {line}");
                        n += 1;
                        t_new += secs_new;
                        t_old += secs_old;
                        p_new += pieces;
                        p_old += old.2;
                        assert!(dn <= level * 1.000_01, "a head past the level: {line}");
                        let shorter = if from_end { new.reached > old.0 } else { new.reached < old.0 };
                        if (dn < top && d_old >= top) || (shorter && dn < 0.99 * super::head_least(band()) && d_old > dn + 0.2 * eps) {
                            worse.push(line.clone());
                        }
                        if pieces > old.2 || secs_new > 2.0 * secs_old.max(1e-3) {
                            dearer.push(line.clone());
                        }
                    }
                }
            }
        }
    }
    println!("SWEEP {n} heads: new {t_new:.2} s, {p_new} pieces; old {t_old:.2} s, {p_old} pieces");
    println!("DEARER {}:\n{}", dearer.len(), dearer.join("\n"));
    println!("WORSE {}:\n{}", worse.len(), worse.join("\n"));
    assert!(worse.is_empty(), "{} heads end shorter or inside the band", worse.len());
}

/// The run-off edges again, crossing the side `x = 1` at an angle from
/// square, and read from the edge's end: how wide the window is.
#[test]
fn review_the_run_off_at_an_angle_and_from_the_end() {
    let (body, face) = cube_top(Tol::witness());
    let level = head_level(band());
    let eps = band().zero();
    for from_end in [false, true] {
        for degrees in [0.0_f64, 0.1, 0.3, 1.0, 3.0, 10.0] {
            for (sine, m) in [(1e-4, 0.75), (1e-4, 0.95), (3e-5, 0.6), (3e-4, 0.95), (1e-3, 0.99)] {
                let inset = 1e-5;
                let phi = degrees.to_radians();
                let c = (1.0_f64 - sine * sine).sqrt();
                let d = Vec3::new(c * phi.cos(), c * phi.sin(), sine);
                let p = Point3::new(1.0 - inset, 0.5, 1.0);
                // From its end: the same edge stated backward, a quarter of it.
                let (curve, span) = if from_end {
                    (uneven(p + d, -d, 1.0 - m), (0.75, 1.0))
                } else {
                    (uneven(p, d, m), (0.0, 0.25))
                };
                let (new, old) = on_body(&body, face, None, band(), |w, boundary, regions| {
                    let new = within_band_from(&curve, span, from_end, w, boundary, regions, band());
                    let old = halved(&curve, span, from_end, w, boundary, regions, level);
                    (new, old)
                });
                println!(
                    "ANGLE {degrees} deg from_end {from_end} sine {sine:e} m {m}: new {:.4} eps {:?}; old {:.4} eps {}",
                    off_top(at(&curve, new.reached)) / eps,
                    new.stop,
                    off_top(at(&curve, old.0)) / eps,
                    old.1
                );
            }
        }
    }
}

/// Edges shorter than the band, and one that ends inside the slack.
#[test]
fn review_an_edge_shorter_than_the_band() {
    let (body, face) = cube_top(Tol::witness());
    let level = head_level(band());
    let eps = band().zero();
    for (what, len) in [("5 eps", 5.0), ("10.5 eps", 10.5), ("10.95 eps", 10.95), ("11.5 eps", 11.5), ("0.01 eps", 0.01)] {
        for from_end in [false, true] {
            let (a, z) = ([0.5, 0.5, 1.0], [0.5, 0.5, 1.0 + len * eps]);
            let (line, (_, length)) = if from_end {
                crate::test_support_fixtures::exact_segment(z, a)
            } else {
                crate::test_support_fixtures::exact_segment(a, z)
            };
            let span = (0.0, super::place_mid(length));
            let (new, old) = on_body(&body, face, None, band(), |w, boundary, regions| {
                let new = within_band_from(&line, span, from_end, w, boundary, regions, band());
                let old = halved(&line, span, from_end, w, boundary, regions, level);
                (new, old)
            });
            println!(
                "SHORT {what} from_end {from_end}: new {:.4} eps {:?}; old {:.4} eps {}",
                off_top(at(&line, new.reached)) / eps,
                new.stop,
                off_top(at(&line, old.0)) / eps,
                old.1
            );
        }
    }
}
