//! Review probes of PR 10741: ordinary bodies with tangent corners (a slot,
//! a keyhole, a crescent, an egg of four tangent arcs, an S wall, discs that
//! kiss), built through the profile, extrude, finish and Boolean doors.
//! Each is finished, and every op in both orders is run between pairs that
//! meet at a tangent corner. The lines are printed, to be compared between
//! two heads, and what was valid on the PR's merge base is pinned.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use geom_core::{Arc2, Point2, Tol};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::AtRestBody;

use crate::common::differential::{every_op_both_orders, judged};

fn tol() -> Tol {
    Tol::witness()
}

type Corner = ((f64, f64), Option<((f64, f64), f64)>);

/// A loop of corners scaled by `s`: each a point, and the arc leaving it
/// (centre and signed sweep), or a line.
fn raw(s: f64, corners: &[Corner]) -> ProfileLoop<f64> {
    RawLoop::new(corners.iter().map(|&((x, y), arc)| {
        let segment = match arc {
            None => Segment::Line,
            Some(((cx, cy), sweep)) => Segment::Arc(Arc2 {
                centre: Point2::new(s * cx, s * cy),
                radius: s * (x - cx).hypot(y - cy),
                sweep,
            }),
        };
        (Point2::new(s * x, s * y), segment)
    }))
}

/// `corners` extruded from `z0` up by `h`, finished: the body, or the line
/// that says why not.
fn solid(s: f64, corners: &[Corner], z0: f64, h: f64) -> Result<AtRestBody<f64>, String> {
    let profile = Profile::new(SketchPlane::<f64>::xy(), vec![raw(s, corners)])
        .validate(tol())
        .map_err(|e| format!("PROFILE {e:?}"))?;
    let depth = Extrusion::Distance {
        depth: s * h,
        side: ExtrudeSide::Along,
    };
    let _ = z0;
    extrude(&profile, depth, tol())
        .map(|built| built.body)
        .map_err(|e| {
            let text = format!("{e:?}");
            format!("NOT BUILT {}", text.chars().take(300).collect::<String>())
        })
}

fn rect(x: (f64, f64), y: (f64, f64)) -> Vec<Corner> {
    vec![
        ((x.0, y.0), None),
        ((x.1, y.0), None),
        ((x.1, y.1), None),
        ((x.0, y.1), None),
    ]
}

/// A disc as one closed arc, its vertex at azimuth `az`.
fn disc(c: (f64, f64), r: f64, az: f64) -> Vec<Corner> {
    vec![((c.0 + r * az.cos(), c.1 + r * az.sin()), Some((c, TAU)))]
}

/// A disc as two arcs, its vertices at `az` and opposite.
fn disc2(c: (f64, f64), r: f64, az: f64) -> Vec<Corner> {
    let at = |a: f64| (c.0 + r * a.cos(), c.1 + r * a.sin());
    vec![(at(az), Some((c, PI))), (at(az + PI), Some((c, PI)))]
}

fn slot() -> Vec<Corner> {
    vec![
        ((-1.0, -0.5), None),
        ((1.0, -0.5), Some(((1.0, 0.0), PI))),
        ((1.0, 0.5), None),
        ((-1.0, 0.5), Some(((-1.0, 0.0), PI))),
    ]
}

fn keyhole() -> Vec<Corner> {
    let w = 0.3_f64;
    let y0 = (1.0 - w * w).sqrt();
    vec![
        ((w, -y0), Some(((0.0, 0.0), TAU - 2.0 * w.asin()))),
        ((-w, -y0), None),
        ((-w, -3.0), None),
        ((w, -3.0), None),
    ]
}

/// The unit disc less the disc of radius 1.2 about `(-1, 0)`.
fn crescent() -> Vec<Corner> {
    let top = 0.72_f64.atan2(0.96).mul_add(-1.0, FRAC_PI_2);
    vec![
        (
            (-0.28, -0.96),
            Some(((0.0, 0.0), 2.0 * (PI - 0.28_f64.acos()))),
        ),
        ((-0.28, 0.96), Some(((-1.0, 0.0), -2.0 * top))),
    ]
}

/// Four arcs, each tangent to the next: radius 1, 2, `2 − √2`, 2.
fn egg() -> Vec<Corner> {
    let q = 2.0_f64.sqrt();
    vec![
        ((0.0, 1.0), Some(((0.0, 0.0), PI))),
        ((0.0, -1.0), Some(((0.0, 1.0), FRAC_PI_4))),
        ((q, 1.0 - q), Some(((1.0, 0.0), FRAC_PI_2))),
        ((q, q - 1.0), Some(((0.0, -1.0), FRAC_PI_4))),
    ]
}

/// A wall of two arcs tangent at an inflection.
fn s_wall() -> Vec<Corner> {
    let h = 3.0_f64.sqrt();
    vec![
        ((2.0, 0.0), Some(((1.0, 0.0), PI / 3.0))),
        ((1.5, h / 2.0), Some(((2.0, h), -PI / 3.0))),
        ((1.0, h), None),
        ((1.0, 3.0), None),
        ((-1.0, 3.0), None),
        ((-1.0, 0.0), None),
    ]
}

/// A square whose two neighbouring fillets meet at a vertex: the right side
/// is two quarter arcs of radius 1 and no straight between them.
fn fillets() -> Vec<Corner> {
    vec![
        ((-2.0, -1.0), None),
        ((0.0, -1.0), Some(((0.0, 0.0), FRAC_PI_2))),
        ((1.0, 0.0), Some(((0.0, 0.0), FRAC_PI_2))),
        ((0.0, 1.0), None),
        ((-2.0, 1.0), None),
    ]
}

/// A square with two fillets of radius 1 and 0.5 that meet at a vertex on
/// its right side.
fn uneven_fillets() -> Vec<Corner> {
    vec![
        ((-2.0, -1.0), None),
        ((0.0, -1.0), Some(((0.0, 0.0), FRAC_PI_2))),
        ((1.0, 0.0), Some(((0.5, 0.0), FRAC_PI_2))),
        ((0.5, 0.5), None),
        ((-2.0, 0.5), None),
    ]
}

/// The bodies, and the pairs that meet at a tangent corner.
fn rows(s: f64) -> Vec<String> {
    let named: Vec<(&str, Vec<Corner>, f64, f64)> = vec![
        ("slot", slot(), 0.0, 1.0),
        ("keyhole", keyhole(), 0.0, 1.0),
        ("crescent", crescent(), 0.0, 1.0),
        ("egg", egg(), 0.0, 1.0),
        ("s-wall", s_wall(), 0.0, 1.0),
        ("fillets", fillets(), 0.0, 1.0),
        ("uneven-fillets", uneven_fillets(), 0.0, 1.0),
        // Against the slot: flush under its straight side, ending at its
        // tangent joints.
        ("under-slot", rect((-1.0, 1.0), (-1.5, -0.5)), 0.0, 0.5),
        // The slot's own end cap, a taller cylinder.
        ("slot-cap", disc((1.0, 0.0), 0.5, 0.0), 0.0, 2.0),
        // Inside the slot's end, kissing it at its tip.
        ("slot-kiss", disc((1.2, 0.0), 0.3, 0.0), 0.0, 2.0),
        // The crescent's bite put back, taller.
        ("bite", disc2((-1.0, 0.0), 1.2, 0.0), 0.0, 2.0),
        // Discs that kiss the unit disc at (0, -1): inside, larger, outside.
        ("unit", disc((0.0, 0.0), 1.0, -FRAC_PI_2), 0.0, 1.0),
        ("unit2", disc2((0.0, 0.0), 1.0, -FRAC_PI_2), 0.0, 1.0),
        ("inner", disc((0.0, -0.4), 0.6, -FRAC_PI_2), 0.0, 2.0),
        ("inner2", disc2((0.0, -0.4), 0.6, -FRAC_PI_2), 0.0, 2.0),
        ("outer", disc((0.0, 1.0), 2.0, -FRAC_PI_2), 0.0, 2.0),
        ("outer2", disc2((0.0, 1.0), 2.0, -FRAC_PI_2), 0.0, 2.0),
        ("beside", disc((0.0, -1.7), 0.7, FRAC_PI_2), 0.0, 2.0),
        ("beside2", disc2((0.0, -1.7), 0.7, FRAC_PI_2), 0.0, 2.0),
        // A brick whose edge runs through the egg's joint at (0, -1),
        // tangent to both arcs there.
        ("egg-floor", rect((-2.0, 2.0), (-2.0, -1.0)), 0.0, 2.0),
        // A brick cutting the s-wall through its inflection.
        (
            "s-cut",
            rect((1.5, 4.0), (-1.0, 3.0_f64.sqrt() / 2.0)),
            0.0,
            2.0,
        ),
        // A brick flush on the fillets' common vertex.
        ("fillet-stop", rect((1.0, 2.0), (-1.0, 1.0)), 0.0, 2.0),
    ];
    let mut lines = Vec::new();
    let built: Vec<(&str, Result<AtRestBody<f64>, String>)> = named
        .iter()
        .map(|(name, corners, z0, h)| (*name, solid(s, corners, *z0, *h)))
        .collect();
    for (name, body) in &built {
        let line = match body {
            Ok(_) => "FINISHED".to_owned(),
            Err(why) => why.clone(),
        };
        lines.push(format!("s={s} {name}: {line}"));
    }
    let get = |name: &str| {
        built
            .iter()
            .find(|(n, _)| *n == name)
            .and_then(|(_, b)| b.as_ref().ok())
    };
    for (a, b) in [
        ("slot", "under-slot"),
        ("slot", "slot-cap"),
        ("slot", "slot-kiss"),
        ("crescent", "bite"),
        ("unit", "inner"),
        ("unit2", "inner2"),
        ("unit", "outer"),
        ("unit2", "outer2"),
        ("unit", "beside"),
        ("unit2", "beside2"),
        ("inner2", "outer2"),
        ("egg", "egg-floor"),
        ("egg", "unit2"),
        ("s-wall", "s-cut"),
        ("fillets", "fillet-stop"),
        ("uneven-fillets", "fillet-stop"),
        ("fillets", "unit2"),
        ("keyhole", "unit2"),
    ] {
        let (Some(x), Some(y)) = (get(a), get(b)) else {
            lines.push(format!("s={s} {a} x {b}: an operand did not finish"));
            continue;
        };
        for (op, r, _) in every_op_both_orders(x, y, (0.0, 0.0, 0.0), tol()) {
            let line = judged(r, None, tol()).line;
            let line: String = line.chars().take(240).collect();
            lines.push(format!("s={s} {a} x {b}: {op}: {line}"));
        }
    }
    // Bodies made by the ops above, then cut through their tangent
    // corners.
    let made = |name: &str, r: Result<topo::BooleanResult<f64>, topo::BooleanError>| match r {
        Ok(topo::BooleanResult::Body(b)) => Some((name.to_owned(), b.body)),
        _ => None,
    };
    let second: Vec<(String, AtRestBody<f64>)> = [
        ("kiss", "unit", "inner", false),
        ("kiss2", "unit2", "inner2", false),
        ("ring", "outer", "unit", false),
        ("ring2", "outer2", "unit2", false),
        ("twin", "unit", "beside", true),
        ("twin2", "unit2", "beside2", true),
        ("capped", "slot", "slot-kiss", true),
    ]
    .into_iter()
    .filter_map(|(name, a, b, unite)| {
        let (x, y) = (get(a)?, get(b)?);
        made(
            name,
            if unite {
                topo::union(x, y, tol())
            } else {
                topo::subtract(x, y, tol())
            },
        )
    })
    .collect();
    let cutters: Vec<(&str, Result<AtRestBody<f64>, String>)> = vec![
        ("half", solid(s, &rect((0.0, 3.0), (-3.0, 3.0)), 0.0, 2.0)),
        ("left", solid(s, &rect((-3.0, 0.0), (-3.0, 3.0)), 0.0, 0.5)),
        ("slab", solid(s, &rect((-3.0, 3.0), (-3.0, 3.0)), 0.0, 0.5)),
        (
            "floor",
            solid(s, &rect((-2.0, 2.0), (-2.0, -1.0)), 0.0, 2.0),
        ),
        (
            "wedge",
            solid(
                s,
                &[((0.0, -1.0), None), ((2.0, -3.0), None), ((2.0, 1.0), None)],
                0.0,
                2.0,
            ),
        ),
    ];
    for (name, body) in &second {
        lines.push(format!("s={s} {name}: MADE"));
        for (cut, cutter) in &cutters {
            let Ok(cutter) = cutter else {
                lines.push(format!("s={s} {name} x {cut}: the cutter did not finish"));
                continue;
            };
            let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                every_op_both_orders(body, cutter, (0.0, 0.0, 0.0), tol())
                    .into_iter()
                    .map(|(op, r, _)| {
                        let line = judged(r, None, tol()).line;
                        format!("{op}: {}", line.chars().take(240).collect::<String>())
                    })
                    .collect::<Vec<_>>()
            }));
            match run {
                Ok(ops) => {
                    for op in ops {
                        lines.push(format!("s={s} {name} x {cut}: {op}"));
                    }
                }
                Err(_) => lines.push(format!("s={s} {name} x {cut}: PANICKED")),
            }
        }
    }
    lines
}

/// **Ordinary bodies with tangent corners finish, and their Booleans say
/// what they said on the merge base or better.** Printed in full; pinned:
/// every profile here finishes at a metre.
///
/// A comparison between two heads, over a minute long: run it with
/// `cargo test -p sweep --test all ordinary_tangent_bodies -- --ignored --nocapture`
/// on each and compare the `REVIEW-B` lines.
#[test]
#[ignore = "a comparison between two heads; see its doc for the command"]
fn ordinary_tangent_bodies_finish_and_combine() {
    let mut unfinished = Vec::new();
    for s in [1.0, 1e-2] {
        for line in rows(s) {
            println!("REVIEW-B {line}");
            if s == 1.0
                && !line.contains(" x ")
                && !line.ends_with("FINISHED")
                && !line.ends_with("MADE")
            {
                unfinished.push(line);
            }
        }
    }
    assert!(unfinished.is_empty(), "{unfinished:#?}");
}

/// `body` moved by `m`, finished: or the line that says why not.
fn placed(body: &AtRestBody<f64>, m: &geom_core::Affine3<f64>) -> Result<AtRestBody<f64>, String> {
    let moved = topo::transform_rigid(&**body, &geom_core::test_support::rigid(m, tol()))
        .map_err(|e| format!("MOVE {e:?}"))?;
    topo::finish(topo::Built::of(moved), tol()).map_err(|e| {
        let text = format!("{e:?}");
        format!(
            "NOT FINISHED {}",
            text.chars().take(300).collect::<String>()
        )
    })
}

/// **A rod lying on a block.** The block is `[0, 2]² × [-1, 0]`; the rod,
/// of radius 1, lies along `y` on its top face, touching it along the
/// ruling `x = 1`. With its end flush with the block's side at `y = 0` its
/// rim leaves the touch point along the block's edge there and stands over
/// it; ending short of the side, or lying outside the block and touching
/// its edge at one point, it does not. Printed, to compare two heads.
///
/// `cargo test -p sweep --test all a_rod_lying_on_a_block -- --ignored --nocapture`
#[test]
#[ignore = "a comparison between two heads; see its doc for the command"]
fn a_rod_lying_on_a_block() {
    use geom_core::{Affine3, Point3, Vec3};
    let down = Affine3::translation(Vec3::new(0.0, 0.0, -1.0));
    let block = solid(1.0, &rect((0.0, 2.0), (0.0, 2.0)), 0.0, 1.0).and_then(|b| placed(&b, &down));
    let lie = |sign: f64| {
        Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), sign * FRAC_PI_2)
    };
    let along = |dy: f64| Affine3::translation(Vec3::new(0.0, dy, 0.0));
    let rods: Vec<(&str, Vec<Corner>, f64, f64)> = vec![
        // One closed rim, its vertex at the touch.
        ("flush", disc((1.0, -1.0), 1.0, FRAC_PI_2), -1.0, 0.0),
        ("flush2", disc2((1.0, -1.0), 1.0, FRAC_PI_2), -1.0, 0.0),
        // Its vertex away from the touch.
        ("flush-turned", disc((1.0, -1.0), 1.0, 0.3), -1.0, 0.0),
        ("inset", disc((1.0, -1.0), 1.0, FRAC_PI_2), -1.0, 0.5),
        ("astride", disc((1.0, -1.0), 1.0, FRAC_PI_2), -1.0, -1.0),
        ("outside", disc((1.0, -1.0), 1.0, FRAC_PI_2), -1.0, -2.0),
        ("outside2", disc2((1.0, -1.0), 1.0, FRAC_PI_2), -1.0, -2.0),
    ];
    for (name, corners, sign, dy) in rods {
        let rod = solid(1.0, &corners, 0.0, 2.0)
            .and_then(|b| placed(&b, &lie(sign)))
            .and_then(|b| placed(&b, &along(dy)));
        let (block, rod) = match (&block, &rod) {
            (Ok(block), Ok(rod)) => (block, rod),
            (b, r) => {
                println!(
                    "REVIEW-B rod {name}: unbuilt {:?} {:?}",
                    b.as_ref().err(),
                    r.as_ref().err()
                );
                continue;
            }
        };
        let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            every_op_both_orders(block, rod, (0.0, 0.0, 0.0), tol())
                .into_iter()
                .map(|(op, r, _)| {
                    let line = judged(r, None, tol()).line;
                    format!("{op}: {}", line.chars().take(260).collect::<String>())
                })
                .collect::<Vec<_>>()
        }));
        match run {
            Ok(ops) => ops
                .iter()
                .for_each(|op| println!("REVIEW-B rod {name}: {op}")),
            Err(_) => println!("REVIEW-B rod {name}: PANICKED"),
        }
    }
}
