//! Probes of an op that joins two pieces of one operand along a curved
//! face. Every pair is cut from a wide block that holds it whole, which
//! makes one solid of whatever the two leave, so the gate reads each pair
//! alone and no edge of the block's comes near it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom_core::test_support::rigid;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::Revolution;
use sweep::test_support::{
    arc_run, ball_poled, ball_poled_z, bored_block_of_arcs, brick, cylinder_of_arcs_at, extruded,
    prism_at, sketch_at, stacked_at, try_revolved_about_y_at,
};
use topo::{Assembled, AtRestBody, Body, BooleanOp, BooleanResult, Built, SweepStrategy};

fn tol() -> Tol {
    Tol::witness()
}

fn finished(body: Body<f64>) -> AtRestBody<f64> {
    topo::finish(Built::of(body), tol()).unwrap()
}

fn assembled(solids: impl IntoIterator<Item = Body<f64>>) -> Result<AtRestBody<f64>, String> {
    let mut solids = solids.into_iter();
    let mut all = solids.next().unwrap();
    for s in solids {
        topo::graft_disjoint_all_keyed(&mut all, &s).unwrap();
    }
    topo::finish_assembled(Assembled::of_solids(all), tol())
        .map(|c| c.body)
        .map_err(|e| format!("{e:?}").chars().take(160).collect())
}

fn op(k: BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Result<BooleanResult<f64>, topo::BooleanError> {
    topo::boolean_op_with(k, a, b, SweepStrategy::Realized, tol())
}

fn n_findings(body: &AtRestBody<f64>) -> usize {
    topo::validate_pseudomanifold(body, body.records(), tol())
        .err()
        .map_or(0, |e| e.into_iter().count())
}

fn moved(b: &Body<f64>, axis: Vec3<f64>, angle: f64, at: Point3<f64>, by: Vec3<f64>) -> Body<f64> {
    let turned = topo::transform_rigid(b, &rigid(&Affine3::rotation_about_axis(at, axis, angle), tol())).unwrap();
    topo::transform_rigid(&turned, &geom_core::RigidMotion::translation(by).unwrap()).unwrap()
}

const X: Vec3<f64> = Vec3 { x: 1.0, y: 0.0, z: 0.0 };
const Z: Vec3<f64> = Vec3 { x: 0.0, y: 0.0, z: 1.0 };
const O: Point3<f64> = Point3 { x: 0.0, y: 0.0, z: 0.0 };
const NIL: Vec3<f64> = Vec3 { x: 0.0, y: 0.0, z: 0.0 };

/// The answer of one pair, as a word: `clean` the operand's own verdict.
struct Said {
    operand: usize,
    cut: String,
    result: usize,
}

fn said(pieces: [Body<f64>; 2]) -> Said {
    let block = finished(brick::<f64>((-9.0, 9.0), (-9.0, 9.0), (-9.0, 9.0), tol()));
    let two = match assembled(pieces) {
        Ok(two) => two,
        Err(e) => return Said { operand: 0, cut: format!("NO OPERAND {e}"), result: 0 },
    };
    let operand = n_findings(&two);
    match op(BooleanOp::Subtract, &block, &two) {
        Ok(BooleanResult::Body(out)) => Said {
            operand,
            cut: format!("Ok(solids {}, shells {})", out.body.solids().count(), out.body.shells().count()),
            result: n_findings(&out.body),
        },
        Ok(BooleanResult::Empty) => Said { operand, cut: "Empty".into(), result: 0 },
        Err(e) => {
            let s = format!("{e:?}");
            Said { operand, cut: format!("{:?} {}", e.kind(), s.chars().take(230).collect::<String>()), result: 0 }
        }
    }
}

/// `rests`: what is so by construction; `None` where the row only asks the
/// measure.
fn row(what: &str, rests: Option<bool>, pieces: [Body<f64>; 2]) {
    let s = said(pieces);
    let ok = s.cut.starts_with("Ok");
    let flag = match (rests, ok) {
        (Some(true), true) => "  <<<<< CRACK",
        (_, false) if s.operand == 0 && !s.cut.starts_with("NO") => "  <<<<< REFUSES A CLEAN OPERAND",
        (Some(false), false) => "  < refuses, apart",
        _ => "",
    };
    println!("ROW {what} | rests {rests:?} | operand {} | {} | result {}{flag}", s.operand, s.cut, s.result);
}

/// The meridian turned about z, by `turn` (a full turn at `None`), its
/// start at azimuth `from`.
fn rev(points: &[(f64, f64, f64)], turn: Option<f64>, from: f64) -> Body<f64> {
    let m = points.iter().map(|&(r, z, b)| (Point2::new(r, z), b)).collect();
    let how = turn.map_or(Revolution::Full, Revolution::Partial);
    let b = try_revolved_about_y_at(m, how, tol()).unwrap();
    moved(&moved(&b, X, FRAC_PI_2, O, NIL), Z, from, O, NIL)
}

/// A sector of a disc of radius `r` (`inner`), or of the ring from `r` out.
fn sector(inner: bool, r: f64, from: f64, turn: f64, z: (f64, f64)) -> Body<f64> {
    let c = Point2::new(0.0, 0.0);
    let k = 1 + (turn / 1.7) as usize;
    let mut v = arc_run(c, r, from, turn, k);
    let at = |a: f64, q: f64| Point2::new(q * a.cos(), q * a.sin());
    if v.len() == k {
        v.push((at(from + turn, r), 0.0));
    }
    v.last_mut().unwrap().1 = 0.0;
    if inner {
        v.push((c, 0.0));
        prism_at(v, z.0, z.1 - z.0, tol())
    } else {
        // Out along the end's ray, back round the outside, wound as a hole.
        let out = r + 0.5;
        v.reverse();
        let n = v.len();
        let mut w: Vec<_> = (0..n).map(|i| (v[i].0, if i + 1 < n { -(turn / k as f64 / 4.0).tan() } else { 0.0 })).collect();
        let mut o = arc_run(c, out, from, turn, k);
        if o.len() == k {
            o.push((at(from + turn, out), 0.0));
        }
        o.last_mut().unwrap().1 = 0.0;
        w.extend(o);
        prism_at(w, z.0, z.1 - z.0, tol())
    }
}

fn overlap(a: (f64, f64), b: (f64, f64)) -> f64 {
    // Longest shared run of two arcs (start, turn).
    [-2.0, -1.0, 0.0, 1.0, 2.0]
        .iter()
        .map(|k| (a.0 + a.1).min(b.0 + b.1 + k * TAU) - a.0.max(b.0 + k * TAU))
        .fold(0.0, f64::max)
}

/// Sectors of a pin on sectors of a ring, at many turns.
#[test]
fn p1_cylinder_sectors() {
    for (turn_in, turn_out) in [(1.0, 1.2), (3.0, 2.0), (5.0, 1.0), (1.0, 5.0), (4.0, 4.0), (0.3, 5.9)] {
        for i in 0..12 {
            let from = -PI + 0.137 + i as f64 * TAU / 12.0;
            for z in [(0.0, 1.0), (0.3, 0.6), (0.7, 1.6)] {
                let o = overlap((from, turn_in), (0.2, turn_out));
                row(
                    &format!("cyl in {turn_in}@{from:.3} out {turn_out}@0.2 z {z:?}"),
                    Some(o > 1e-3),
                    [sector(true, 1.0, from, turn_in, z), sector(false, 1.0, 0.2, turn_out, (0.0, 1.0))],
                );
            }
        }
    }
}

const Q: f64 = 0.414_213_562_373_095_03;

/// Sectors of a ball, a ring and a cone on their seats.
#[test]
fn p2_revolved_sectors() {
    let ball = [(0.0, -1.0, 1.0), (0.0, 1.0, 0.0)];
    let bowl = [(0.0, -2.0, 0.0), (2.0, -2.0, 0.0), (2.0, 0.0, 0.0), (1.0, 0.0, -Q), (0.0, -1.0, 0.0)];
    let zone = [(2.0, -0.6, 0.0), (2.0, 0.6, 0.0), (0.8, 0.6, -(0.643_501_108_793_284_4_f64 / 2.0).tan()), (0.8, -0.6, 0.0)];
    let ring = [(0.7, 0.0, 1.0), (1.3, 0.0, 1.0)];
    let groove = [(0.0, -1.0, 0.0), (2.0, -1.0, 0.0), (2.0, 0.0, 0.0), (1.3, 0.0, -1.0), (0.7, 0.0, 0.0), (0.0, 0.0, 0.0)];
    let plug = [(0.0, -0.5, 0.0), (0.3, -0.5, 0.0), (1.0, 0.2, 0.0), (0.0, 0.2, 0.0)];
    let sink = [(0.0, -1.0, 0.0), (2.0, -1.0, 0.0), (2.0, 0.0, 0.0), (0.8, 0.0, 0.0), (0.2, -0.6, 0.0), (0.0, -0.6, 0.0)];
    for (what, p, s) in [
        ("ball bowl", &ball[..], &bowl[..]),
        ("ball zone", &ball[..], &zone[..]),
        ("ring groove", &ring[..], &groove[..]),
        ("cone sink", &plug[..], &sink[..]),
    ] {
        for (ti, to) in [(None, None), (Some(1.0), None), (None, Some(1.0)), (Some(1.0), Some(1.3)), (Some(4.5), Some(4.0))] {
            for from in [0.0, 0.7, 2.9, 4.4, 5.8] {
                let o = overlap((from, ti.unwrap_or(TAU)), (0.0, to.unwrap_or(TAU)));
                row(&format!("{what} {ti:?}@{from} on {to:?}"), Some(o > 1e-3), [rev(p, ti, from), rev(s, to, 0.0)]);
            }
        }
    }
}

/// A block about the origin, its hole the meridian's void.
fn round_block(void: &[(f64, f64, f64)]) -> Body<f64> {
    rev(void, None, 0.0)
}

/// **A seat inside the band that Door 1 reads as two carriers**: a coin in
/// a bore of its own radius, turned by `k ε` about a line across it. No
/// point of the coin's wall stands more than `k ε h / 2` off the bore.
#[test]
fn p3_tilted_coin() {
    let e = tol().eps();
    for h in [0.02, 0.1] {
        for k in [0.0, 0.5, 2.0, 5.0, 10.0, 20.0, 40.0, 100.0] {
            let bore = bored_block_of_arcs(2, 4.0, 1.0, 1.0, tol());
            let coin = cylinder_of_arcs_at(3, 1.0, Point2::new(2.0, 2.0), 0.5 - h / 2.0, h, tol());
            let c = Point3::new(2.0, 2.0, 0.5);
            // Its arcs end off the bore's.
            let coin = moved(&coin, Z, 0.4, c, NIL);
            row(
                &format!("coin h {h} turned {k} eps, off the bore by {:.3} eps", k * h / 2.0),
                (k * h / 2.0 < 1.0).then_some(true),
                [bore, moved(&coin, X, k * e, c, NIL)],
            );
        }
        for k in [2.0, 10.0, 20.0, 40.0] {
            let sink = round_block(&[(0.8, 1.0, 0.0), (0.8 + 1.0, 0.0, 0.0), (3.0, 0.0, 0.0), (3.0, 1.0, 0.0)]);
            let r = |z: f64| 1.8 - z;
            let coin = rev(&[(0.0, 0.5 - h / 2.0, 0.0), (r(0.5 - h / 2.0), 0.5 - h / 2.0, 0.0), (r(0.5 + h / 2.0), 0.5 + h / 2.0, 0.0), (0.0, 0.5 + h / 2.0, 0.0)], None, 0.4);
            // About the foot of the wall's normals on the axis.
            let c = Point3::new(0.0, 0.0, 0.5 - 1.3);
            row(&format!("cone coin h {h} turned {k} eps"), Some(true), [sink, moved(&coin, X, k * e, c, NIL)]);
        }
    }
}

/// **A slow taper authored twice, with no turn and no offset**: a washer in
/// a hole of its own cone, both from the one formula `r = 1 + s z`. The
/// apex is `1 / s` away, so the rounding of the washer's two radii moves it
/// by `1 / s^2` times as much, and Door 1 reads the apexes apart.
#[test]
fn p3b_slow_taper() {
    for s in [0.05, 1e-2, 3e-3, 1e-3, 3e-4, 1e-4, 1e-5] {
        for h in [0.02, 0.1, 0.3] {
            let r = |z: f64| 1.0 + s * z;
            let sink = round_block(&[(r(0.0), 0.0, 0.0), (3.0, 0.0, 0.0), (3.0, 1.0, 0.0), (r(1.0), 1.0, 0.0)]);
            let (a, b) = (0.37 - h / 2.0, 0.37 + h / 2.0);
            let washer = rev(&[(0.0, a, 0.0), (r(a), a, 0.0), (r(b), b, 0.0), (0.0, b, 0.0)], None, 0.4);
            row(&format!("washer in a taper {s} h {h}"), Some(true), [sink, washer]);
        }
    }
}

/// **Two kinds that lie on each other inside the band**: a plug of almost
/// no taper in a round bore, short enough that the taper is under the band.
#[test]
fn p4_two_kinds() {
    let e = tol().eps();
    for h in [0.02, 0.2] {
        for k in [1.0, 5.0, 20.0, 40.0] {
            let s = k * e;
            let m = vec![
                (Point2::new(0.0, 0.5 - h / 2.0), 0.0),
                (Point2::new(1.0 - s * h / 2.0, 0.5 - h / 2.0), 0.0),
                (Point2::new(1.0 + s * h / 2.0, 0.5 + h / 2.0), 0.0),
                (Point2::new(0.0, 0.5 + h / 2.0), 0.0),
            ];
            match try_revolved_about_y_at(m, Revolution::Full, tol()) {
                Ok(b) => {
                    let kinds: Vec<_> = b.faces().map(|(f, _)| b.face_surface(f).unwrap().kind()).collect();
                    let plug = moved(&b, X, FRAC_PI_2, O, Vec3::new(2.0, 2.0, 0.0));
                    row(&format!("plug h {h} taper {k} eps, {kinds:?}"), Some(true), [bored_block_of_arcs(2, 4.0, 1.0, 1.0, tol()), moved(&plug, Z, 0.4, Point3::new(2.0, 2.0, 0.0), NIL)]);
                }
                Err(e) => println!("ROW plug h {h} taper {k} eps not built: {e:?}"),
            }
            // A long cone cut to a coin of it.
            let long = rev(&[(0.0, -7.0, 0.0), (1.0 - s * 7.0, -7.0, 0.0), (1.0 + s * 7.0, 7.0, 0.0), (0.0, 7.0, 0.0)], None, 0.3);
            let slab = finished(brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (-h / 2.0, h / 2.0), tol()));
            let long = match topo::finish(Built::of(long), tol()) {
                Ok(b) => b,
                Err(e) => {
                    println!("ROW long cone {k} not finished: {}", format!("{e:?}").chars().take(160).collect::<String>());
                    continue;
                }
            };
            match op(BooleanOp::Intersect, &long, &slab) {
                Ok(BooleanResult::Body(b)) => {
                    let b = b.body.into_body();
                    let kinds: Vec<_> = b.faces().map(|(f, _)| b.face_surface(f).unwrap().kind()).collect();
                    let b = moved(&b, Z, 0.0, O, Vec3::new(2.0, 2.0, 0.5));
                    row(&format!("cut plug h {h} taper {k} eps, {kinds:?}"), Some(true), [bored_block_of_arcs(2, 4.0, 1.0, 1.0, tol()), b]);
                }
                Ok(_) => println!("ROW cut plug empty"),
                Err(e) => println!("ROW cut plug h {h} taper {k}: {e}"),
            }
        }
    }
}

/// Pieces that fill a cavity of their own shape: whole closed carriers.
#[test]
fn p5_filled_cavities() {
    let block = |b: Body<f64>| match op(BooleanOp::Subtract, &finished(brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (-3.0, 3.0), tol())), &finished(b)) {
        Ok(BooleanResult::Body(b)) => b.body.into_body(),
        _ => panic!("a cavity"),
    };
    let torus = |r: f64| rev(&[(1.0 - r, 0.0, 1.0), (1.0 + r, 0.0, 1.0)], None, 0.0);
    for from in [0.0, 1.0, PI] {
        for (axis, name) in [(Z, "z"), (X, "x")] {
            let t = |b: Body<f64>| moved(&b, axis, from, O, NIL);
            row(&format!("ball fills {name} {from}"), Some(true), [block(ball_poled_z(1.0, NIL, tol())), t(ball_poled_z(1.0, NIL, tol()))]);
            row(&format!("loose ball {name} {from}"), Some(false), [block(ball_poled_z(1.0, NIL, tol())), t(ball_poled_z(0.99, NIL, tol()))]);
            row(&format!("half ball fills {name} {from}"), Some(true), [block(ball_poled_z(1.0, NIL, tol())), t(rev(&[(0.0, 0.0, 0.0), (1.0, 0.0, Q), (0.0, 1.0, 0.0)], None, 0.0))]);
        }
        row(&format!("ring fills {from}"), Some(true), [block(torus(0.3)), moved(&torus(0.3), Z, from, O, NIL)]);
        row(&format!("half ring fills {from}"), Some(true), [block(torus(0.3)), rev(&[(0.7, 0.0, 1.0), (1.3, 0.0, 0.0)], None, from)]);
        row(&format!("sector of ring fills {from}"), Some(true), [block(torus(0.3)), rev(&[(0.7, 0.0, 1.0), (1.3, 0.0, 1.0)], Some(1.0), from)]);
        row(&format!("loose ring {from}"), Some(false), [block(torus(0.3)), moved(&torus(0.29), Z, from, O, NIL)]);
    }
    // A whole ball in a socket that is a small cap of its sphere, and one
    // whose own patch is small in a socket that is nearly the sphere.
    for half in [0.1_f64, 0.5, 1.5, 2.5, 3.0] {
        let (r, z) = (half.sin(), -half.cos());
        let cup = rev(&[(0.0, -2.0, 0.0), (2.5, -2.0, 0.0), (2.5, z, 0.0), (r, z, -(half / 4.0).tan()), (0.0, -1.0, 0.0)], None, 0.3);
        row(&format!("ball in a cup of half angle {half}"), Some(true), [cup, ball_poled(1.0, NIL, Vec3::new(1.0, 0.3, 0.2), tol())]);
    }
}

/// A splined pin and bore on one record, on a refined net, and loose.
#[test]
fn p6_splines() {
    let ring = |r: f64, a: f64| bulge_loop(vec![(Point2::new(r * a.cos(), r * a.sin()), 1.0), (Point2::new(-r * a.cos(), -r * a.sin()), 1.0)]);
    let square = || bulge_loop(vec![(Point2::new(-2.0, -2.0), 0.0), (Point2::new(2.0, -2.0), 0.0), (Point2::new(2.0, 2.0), 0.0), (Point2::new(-2.0, 2.0), 0.0)]);
    let wave = |r: f64, a: f64, zs: &[f64], hole: bool, deg: usize| {
        let sections: Vec<_> = zs.iter().map(|&z| {
            let q = r * (1.0 + 0.1 * z);
            if hole { vec![square(), ring(q, a)] } else { vec![ring(q, a)] }
        }).collect();
        sweep::loft_body::<f64>(&sections, &stacked_at(zs), &sweep::LoftMatch::InOrder, deg, tol()).map(|l| l.body.into_body())
    };
    let base = [0.0, 1.0];
    for (what, r, a, zs, rests) in [
        ("same net", 1.0, 0.0, vec![0.0, 1.0], true),
        ("a third height", 1.0, 0.0, vec![0.0, 0.5, 1.0], true),
        ("a shorter pin", 1.0, 0.0, vec![0.2, 0.8], true),
        ("a longer pin", 1.0, 0.0, vec![-0.5, 1.5], true),
        ("seams a quarter round", 1.0, FRAC_PI_2, vec![0.0, 1.0], true),
        ("above", 1.0, 0.0, vec![1.5, 2.0], false),
        ("loose", 0.8, 0.0, vec![0.0, 1.0], false),
        ("loose, inside", 0.8, 0.0, vec![0.2, 0.8], false),
        ("loose, half", 0.5, 0.0, vec![0.2, 0.8], false),
    ] {
        match (wave(1.0, 0.0, &base, true, 1), wave(r, a, &zs, false, 1)) {
            (Ok(b), Ok(p)) => row(&format!("spline {what}"), Some(rests), [b, p]),
            (b, p) => println!("ROW spline {what}: not built {:?} {:?}", b.err().map(|e| e.to_string()), p.err().map(|e| e.to_string())),
        }
    }
}

/// Interlocked and apart, near and apart: the measure.
#[test]
fn p7_near_and_apart() {
    let torus = |r: f64, big: f64| rev(&[(big - r, 0.0, 1.0), (big + r, 0.0, 1.0)], None, 0.0);
    let rod = |r: f64| cylinder_of_arcs_at(3, r, Point2::new(0.0, 0.0), -2.0, 4.0, tol());
    row("two links", Some(false), [torus(0.2, 1.0), moved(&torus(0.2, 1.0), X, FRAC_PI_2, O, Vec3::new(1.0, 0.0, 0.0))]);
    row("ring round rod", Some(false), [torus(0.2, 1.0), rod(0.5)]);
    row("tilted ring round rod", Some(false), [moved(&torus(0.2, 1.0), X, 0.3, O, NIL), rod(0.5)]);
    row("two coaxial rings nested", Some(false), [torus(0.2, 1.0), torus(0.2, 1.6)]);
    row("ring stacked on ring", Some(false), [torus(0.2, 1.0), moved(&torus(0.2, 1.0), Z, 0.3, O, Vec3::new(0.0, 0.0, 0.5))]);
    let cage = || {
        let shell = match op(BooleanOp::Subtract, &finished(ball_poled_z(1.4, NIL, tol())), &finished(ball_poled_z(1.0, NIL, tol()))) {
            Ok(BooleanResult::Body(b)) => b.body,
            _ => panic!(),
        };
        match op(BooleanOp::Subtract, &shell, &finished(cylinder_of_arcs_at(3, 0.4, Point2::new(0.0, 0.0), -2.0, 4.0, tol()))) {
            Ok(BooleanResult::Body(b)) => b.body.into_body(),
            Ok(_) => panic!(),
            Err(e) => panic!("{e}"),
        }
    };
    for r in [0.5, 0.9, 0.99, 1.0 - 1e-4] {
        row(&format!("ball {r} in a cage"), Some(false), [cage(), ball_poled(r, NIL, Vec3::new(1.0, 0.3, 0.2), tol())]);
    }
    for gap in [1e-2, 1e-4, 1e-6, 1e-7, 1e-8] {
        if gap < 20.0 * tol().eps() {
            continue;
        }
        row(&format!("ball beside ball {gap}"), Some(false), [ball_poled_z(1.0, NIL, tol()), ball_poled_z(1.0, Vec3::new(1.2, 1.6, 0.0) * (1.0 + gap / 2.0), tol())]);
        row(&format!("ring just round rod {gap}"), Some(false), [torus(0.2, 1.0), rod(0.8 - gap)]);
        row(&format!("coaxial bores {gap}"), Some(false), [bored_block_of_arcs(2, 4.0, 1.0, 1.0, tol()), cylinder_of_arcs_at(3, 1.0 - gap, Point2::new(2.0, 2.0), -0.5, 2.0, tol())]);
        row(&format!("pin just over its bore {gap}"), Some(false), [bored_block_of_arcs(2, 4.0, 1.0, 1.0, tol()), cylinder_of_arcs_at(3, 1.0, Point2::new(2.0, 2.0), 1.0 + gap, 1.0, tol())]);
        let sink = || rev(&[(0.0, -1.0, 0.0), (2.0, -1.0, 0.0), (2.0, 0.0, 0.0), (0.8, 0.0, 0.0), (0.2, -0.6, 0.0), (0.0, -0.6, 0.0)], None, 0.0);
        let plug = |up: f64| rev(&[(0.0, up - 0.5, 0.0), (0.3, up - 0.5, 0.0), (1.0, up + 0.2, 0.0), (0.0, up + 0.2, 0.0)], None, 0.4);
        row(&format!("plug lifted {gap}"), Some(false), [sink(), plug(gap)]);
        row(&format!("plug lifted clear {gap}"), Some(false), [sink(), plug(0.5 + gap)]);
        let bowl = || rev(&[(0.0, -2.0, 0.0), (2.0, -2.0, 0.0), (2.0, 0.0, 0.0), (1.0, 0.0, -Q), (0.0, -1.0, 0.0)], None, 0.0);
        row(&format!("ball in bowl {gap}"), Some(false), [bowl(), ball_poled_z(1.0 - gap, NIL, tol())]);
        row(&format!("ball lifted from bowl {gap}"), Some(false), [bowl(), ball_poled_z(1.0, Vec3::new(0.0, 0.0, gap), tol())]);
        let groove = || rev(&[(0.0, -1.0, 0.0), (2.0, -1.0, 0.0), (2.0, 0.0, 0.0), (1.3, 0.0, -1.0), (0.7, 0.0, 0.0), (0.0, 0.0, 0.0)], None, 0.0);
        row(&format!("ring in groove {gap}"), Some(false), [groove(), torus(0.3 - gap, 1.0)]);
        row(&format!("ring lifted from groove {gap}"), Some(false), [groove(), moved(&torus(0.3, 1.0), Z, 0.3, O, Vec3::new(0.0, 0.0, gap))]);
    }
    // Two faces of one sphere, cylinder or torus, held apart on it.
    let dome = |up: bool, cap: f64| {
        let (r, z) = (cap.sin(), cap.cos());
        let b = rev(&[(0.0, z, 0.0), (r, z, (cap / 4.0).tan()), (0.0, 1.0, 0.0)], None, 0.2);
        if up { b } else { moved(&b, X, PI, O, NIL) }
    };
    let cup = |cap: f64| rev(&[(0.0, -2.0, 0.0), (2.5, -2.0, 0.0), (2.5, -cap.cos(), 0.0), (cap.sin(), -cap.cos(), -(cap / 4.0).tan()), (0.0, -1.0, 0.0)], None, 0.0);
    row("cap over a cup of one sphere", Some(false), [cup(1.0), dome(true, 1.0)]);
    row("cap over a small cup of one sphere", Some(false), [cup(0.3), dome(true, 1.2)]);
    row("cap over a deep cup of one sphere", Some(false), [cup(1.4), dome(true, 1.4)]);
    row("cap in a cup of one sphere", Some(true), [cup(1.0), dome(false, 0.5)]);
    row("cap in its own cup", Some(true), [cup(1.0), dome(false, 1.0)]);
    row("wide cap in a small cup", Some(true), [cup(0.5), dome(false, 1.2)]);
}

/// A plate of `n²` bores, a peg loose in each with a waist, a ball's end
/// and a cone's point, joined by one bar over the lot.
#[test]
fn p8_time() {
    for n in [2_usize, 4, 6] {
        let ridge: usize = 8;
        let l = n as f64;
        let mut loops = vec![bulge_loop(vec![(Point2::new(0.0, 0.0), 0.0), (Point2::new(l, 0.0), 0.0), (Point2::new(l, l), 0.0), (Point2::new(0.0, l), 0.0)])];
        for i in 0..n * n {
            let (x, y) = ((i % n) as f64 + 0.5, (i / n) as f64 + 0.5);
            loops.push(bulge_loop(vec![(Point2::new(x + 0.4, y), 1.0), (Point2::new(x - 0.4, y), 1.0)]));
        }
        let plate = extruded(sketch_at(0.0), loops, 1.0, tol());
        let mut m = vec![(0.0, -0.5, 0.0)];
        for k in 0..=ridge {
            m.push((if k % 2 == 0 { 0.25 } else { 0.35 }, -0.5 + 2.0 * k as f64 / ridge as f64, 0.0));
        }
        m.push((0.0, 1.5, 0.0));
        let pins = (0..n * n).map(|i| moved(&rev(&m, None, 0.0), Z, 0.0, O, Vec3::new((i % n) as f64 + 0.5, (i / n) as f64 + 0.5, 0.0)));
        let t = std::time::Instant::now();
        let two = assembled(std::iter::once(plate).chain(pins)).unwrap();
        let built = t.elapsed();
        let bar = finished(brick::<f64>((-1.0, l + 1.0), (-1.0, l + 1.0), (1.4, 1.45), tol()));
        let t = std::time::Instant::now();
        let r = op(BooleanOp::Union, &two, &bar);
        let what = match &r {
            Ok(BooleanResult::Body(b)) => format!("Ok solids {}", b.body.solids().count()),
            Ok(_) => "empty".into(),
            Err(e) => format!("{:?}: {}", e.kind(), e.to_string().chars().take(160).collect::<String>()),
        };
        println!("TIME n {} faces {} operand {:.2?} op {:.2?} {what}", n * n, two.faces().count(), built, t.elapsed());
    }
}
