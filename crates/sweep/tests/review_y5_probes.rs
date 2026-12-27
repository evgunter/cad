//! Review probes for PR 11910 (reviewer y5). Each row prints one line per
//! pose and never asserts: the report reads the lines. A volume is checked
//! against an oracle of the reviewer's own: the unit ball cut by
//! half-spaces, integrated over a grid, or a cap's closed form.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout,
    clippy::type_complexity,
    clippy::too_many_lines,
    clippy::many_single_char_names,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::similar_names,
    dead_code
)]

use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Affine3, Point3, Tol, Vec3};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::Revolution;
use sweep::test_support::{brick, finished, spheroid_zone};
use topo::{AtRestBody, BooleanError, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

type V = [f64; 3];
/// `n·u ≤ d`, in the coordinates given.
#[derive(Clone, Copy, Debug)]
struct Half {
    n: V,
    d: f64,
}

fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Rodrigues: `v` turned by `angle` about the unit `k`.
fn turned(v: V, k: V, angle: f64) -> V {
    let (s, c) = angle.sin_cos();
    let kxv = [
        k[1] * v[2] - k[2] * v[1],
        k[2] * v[0] - k[0] * v[2],
        k[0] * v[1] - k[1] * v[0],
    ];
    let kv = dot(k, v) * (1.0 - c);
    core::array::from_fn(|i| v[i] * c + kxv[i] * s + k[i] * kv)
}

/// A brick's six half-spaces after `p = R(axis, angle)·q + t`.
fn brick_halves(lo: V, hi: V, axis: V, angle: f64, t: V) -> Vec<Half> {
    let mut out = Vec::new();
    for i in 0..3 {
        let mut e = [0.0; 3];
        e[i] = 1.0;
        let n = turned(e, axis, angle);
        out.push(Half {
            n,
            d: hi[i] + dot(n, t),
        });
        out.push(Half {
            n: [-n[0], -n[1], -n[2]],
            d: -lo[i] - dot(n, t),
        });
    }
    out
}

/// Body half-spaces to the unit ball's: `p = S·u`, `S = diag(a, c, a)`.
fn to_unit(h: &[Half], (a, c): (f64, f64)) -> Vec<Half> {
    h.iter()
        .map(|h| Half {
            n: [h.n[0] * a, h.n[1] * c, h.n[2] * a],
            d: h.d,
        })
        .collect()
}

/// The volume of the unit ball within every half-space, by the midpoint
/// rule over `(y, z)` with the chord along `x` clipped exactly.
fn ball_within(h: &[Half], n: usize) -> f64 {
    let step = 2.0 / n as f64;
    let mut sum = 0.0;
    for i in 0..n {
        let y = -1.0 + (i as f64 + 0.5) * step;
        for j in 0..n {
            let z = -1.0 + (j as f64 + 0.5) * step;
            let r2 = 1.0 - y * y - z * z;
            if r2 <= 0.0 {
                continue;
            }
            let half = r2.sqrt();
            let (mut lo, mut hi) = (-half, half);
            for c in h {
                let rest = c.d - c.n[1] * y - c.n[2] * z;
                if c.n[0].abs() < 1e-300 {
                    if rest < 0.0 {
                        hi = lo;
                    }
                } else if c.n[0] > 0.0 {
                    hi = hi.min(rest / c.n[0]);
                } else {
                    lo = lo.max(rest / c.n[0]);
                }
            }
            if hi > lo {
                sum += hi - lo;
            }
        }
    }
    sum * step * step
}

fn egg((a, c): (f64, f64)) -> AtRestBody<f64> {
    let whole = spheroid_zone::<f64>((a, c), (-FRAC_PI_2, FRAC_PI_2), Revolution::Full, tol());
    finished("egg", whole, tol())
}

fn affine(axis: V, angle: f64, t: V) -> Affine3<f64> {
    Affine3::translation(Vec3::new(t[0], t[1], t[2]))
        * Affine3::rotation_about_axis(
            Point3::origin(),
            Vec3::new(axis[0], axis[1], axis[2]),
            angle,
        )
}

/// A brick turned and moved, at rest, or why not.
fn placed_brick(lo: V, hi: V, axis: V, angle: f64, t: V) -> Result<AtRestBody<f64>, String> {
    catch_unwind(AssertUnwindSafe(|| {
        let b = brick::<f64>((lo[0], hi[0]), (lo[1], hi[1]), (lo[2], hi[2]), tol());
        let rigid = geom_core::test_support::rigid(&affine(axis, angle, t), tol());
        finished("brick", topo::transform_rigid(&b, &rigid).unwrap(), tol())
    }))
    .map_err(|p| format!("brick: {}", panic_text(&p)))
}

fn panic_text(p: &Box<dyn std::any::Any + Send>) -> String {
    let s = p
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| p.downcast_ref::<&str>().map(|s| (*s).to_string()))
        .unwrap_or_else(|| "?".into());
    s.chars().take(400).collect()
}

type Op = fn(&AtRestBody<f64>, &AtRestBody<f64>, Tol) -> Result<BooleanResult<f64>, BooleanError>;

enum Out {
    Built(AtRestBody<f64>, f64, f64),
    Empty,
    Refused(String),
    NotAtRest(String),
    Unmeasured(AtRestBody<f64>, String),
    Panicked(String),
}

fn short(s: &str) -> String {
    s.chars().take(260).collect()
}

fn run(op: Op, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Out {
    let made = match catch_unwind(AssertUnwindSafe(|| op(a, b, tol()))) {
        Err(p) => return Out::Panicked(panic_text(&p)),
        Ok(Err(e)) => return Out::Refused(short(&format!("{e:?}"))),
        Ok(Ok(made)) => made,
    };
    let Some(made) = made.body() else {
        return Out::Empty;
    };
    let body = made.body.clone();
    let rest = match catch_unwind(AssertUnwindSafe(|| finished("made", body, tol()))) {
        Err(p) => return Out::NotAtRest(panic_text(&p)),
        Ok(rest) => rest,
    };
    let read = catch_unwind(AssertUnwindSafe(|| {
        topo::mass_properties(&rest, tol(), topo::test_support::pinned_resolution(tol()))
    }));
    match read {
        Err(p) => Out::Unmeasured(rest, format!("PANIC {}", panic_text(&p))),
        Ok(Err(e)) => Out::Unmeasured(rest, short(&format!("{e:?}"))),
        Ok(Ok(m)) => {
            let e = m.enclosure;
            Out::Built(rest, e.volume, e.volume_pad)
        }
    }
}

/// One line: the verdict against `want`, whose own error is `oracle`.
fn line(at: &str, out: &Out, want: f64, oracle: f64) -> Option<AtRestBody<f64>> {
    match out {
        Out::Built(body, v, pad) => {
            let miss = (v - want).abs();
            let ok = miss <= pad + oracle;
            println!(
                "{} {at}: vol {v:.12e} want {want:.12e} miss {miss:.3e} pad {pad:.3e} oracle {oracle:.1e}",
                if ok { "OK   " } else { "WRONG" }
            );
            Some(body.clone())
        }
        Out::Empty => {
            let ok = want.abs() <= oracle;
            println!(
                "{} {at}: empty, want {want:.6e}",
                if ok { "OK   " } else { "WRONG" }
            );
            None
        }
        Out::Refused(e) => {
            println!("REFUSED {at}: {e}");
            None
        }
        Out::NotAtRest(e) => {
            println!("NOTREST {at}: {e}");
            None
        }
        Out::Unmeasured(body, e) => {
            println!("UNMEASURED {at}: {e}");
            Some(body.clone())
        }
        Out::Panicked(e) => {
            println!("PANIC {at}: {e}");
            None
        }
    }
}

const RADII: [(f64, f64); 6] = [
    (1.0, 1.5),
    (1.5, 1.0),
    (0.01, 1.0),
    (1.0, 0.01),
    (1.0, 100.0),
    (100.0, 1.0),
];

fn radii_from_env() -> Vec<(f64, f64)> {
    match std::env::var("Y5_RADII") {
        Ok(s) => s
            .split(';')
            .map(|p| {
                let mut it = p.split(',').map(|x| x.trim().parse::<f64>().unwrap());
                (it.next().unwrap(), it.next().unwrap())
            })
            .collect(),
        Err(_) => RADII.to_vec(),
    }
}

fn floats_from_env(name: &str, default: &[f64]) -> Vec<f64> {
    match std::env::var(name) {
        Ok(s) => s.split(',').map(|x| x.trim().parse().unwrap()).collect(),
        Err(_) => default.to_vec(),
    }
}

const ABOUT: V = [0.819_231_920_519_040_5, 0.0, 0.573_462_344_363_328_3];

/// The half-space of the PR's own row: the brick `y ≥ 0` turned `tilt`
/// about `ABOUT` and raised `level·c` along the axis; and its half-spaces.
fn half_space(
    (a, c): (f64, f64),
    about: V,
    tilt: f64,
    level: f64,
) -> (Result<AtRestBody<f64>, String>, Vec<Half>, f64) {
    let far = 3.0 * a.max(c);
    let (lo, hi) = ([-far, 0.0, -far], [far, far, far]);
    let t = [0.0, level * c, 0.0];
    let halves = brick_halves(lo, hi, about, tilt, t);
    (
        placed_brick(lo, hi, about, tilt, t),
        halves,
        4.0 * far * far * far,
    )
}

/// The cap of the unit ball on the inner side of `h`, in closed form.
fn cap(h: Half) -> f64 {
    // The material is `n·u ≤ d`: the height of the plane over the centre
    // along `-n` is `-d/|n|`.
    let height = (-h.d / dot(h.n, h.n).sqrt()).clamp(-1.0, 1.0);
    PI * (2.0 - 3.0 * height + height.powi(3)) / 3.0
}

/// Claim 1: an oblique half-space at every lean, every op.
#[test]
fn y5_half_space_at_every_lean() {
    let tilts = floats_from_env(
        "Y5_TILTS",
        &[
            1e-9, 3e-9, 1e-8, 1e-6, 1e-4, 1e-2, 0.3, 0.8, 1.2, 1.5, 1.56, 1.5700, 1.5707,
        ],
    );
    let levels = floats_from_env("Y5_LEVELS", &[0.3, -0.4, 0.0, 0.9]);
    for radii in radii_from_env() {
        let unit = radii.0 * radii.0 * radii.1;
        let solid = 4.0 / 3.0 * PI * unit;
        let e = egg(radii);
        for &tilt in &tilts {
            for &level in &levels {
                let (half, halves, block) = half_space(radii, ABOUT, tilt, level);
                let at = format!("{radii:?} tilt {tilt} level {level}");
                let half = match half {
                    Ok(h) => h,
                    Err(why) => {
                        println!("NOBRICK {at}: {why}");
                        continue;
                    }
                };
                // The plane `y = 0` of the brick is the second half-space.
                let plane = to_unit(&halves, radii)[3];
                let shared = cap(plane) * unit;
                for (name, op, (x, y), want) in [
                    ("egg-half", topo::subtract as Op, (&e, &half), solid - shared),
                    ("egg&half", topo::intersect as Op, (&e, &half), shared),
                    ("egg|half", topo::union as Op, (&e, &half), solid + block - shared),
                    ("half-egg", topo::subtract as Op, (&half, &e), block - shared),
                ] {
                    let out = run(op, x, y);
                    let _ = line(&format!("{at} {name}"), &out, want, 1e-12 * (solid + block));
                }
            }
        }
    }
}

/// Claim 1: a second cut across the first rim, and a third across both.
#[test]
fn y5_second_and_third_cut() {
    let n = 2400;
    for radii in radii_from_env() {
        let unit = radii.0 * radii.0 * radii.1;
        let solid = 4.0 / 3.0 * PI * unit;
        let e = egg(radii);
        // In the unit ball's coordinates the planes are fixed, so that the
        // rims cross at every ratio: the body's normal is the unit one
        // stretched back.
        let cuts: [(V, f64, f64); 3] = [
            ([0.0, 1.0, 0.0], 0.5, 0.3),
            ([0.3, 0.0, 1.0], 0.9, 0.2),
            ([1.0, 0.0, -0.2], -0.7, -0.1),
        ];
        let mut body = Some(e.clone());
        let mut kept: Vec<Vec<Half>> = Vec::new();
        for (k, (about, tilt, level)) in cuts.into_iter().enumerate() {
            // A brick `y ≥ 0` turned about `about` (normalised) by `tilt`
            // and raised by `level·c`; the stretch makes it another plane
            // in the ball, read below from its own half-spaces.
            let norm = dot(about, about).sqrt();
            let about = about.map(|x| x / norm);
            let (half, halves, _) = half_space(radii, about, tilt, level);
            let at = format!("{radii:?} cut {}", k + 1);
            let Ok(half) = half else {
                println!("NOBRICK {at}");
                break;
            };
            let unit_halves = to_unit(&halves, radii);
            // What is left: the ball outside every brick so far. By
            // inclusion and exclusion over the bricks.
            kept.push(unit_halves);
            let mut removed = 0.0;
            for mask in 1_u32..(1 << kept.len()) {
                let all: Vec<Half> = kept
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| mask & (1 << i) != 0)
                    .flat_map(|(_, h)| h.iter().copied())
                    .collect();
                let sign = if mask.count_ones() % 2 == 1 { 1.0 } else { -1.0 };
                removed += sign * ball_within(&all, n);
            }
            let want = solid - removed * unit;
            let Some(b) = body.as_ref() else { break };
            let out = run(topo::subtract, b, &half);
            let next = line(&format!("{at} minus"), &out, want, 3e-5 * solid);
            // And what the brick takes of what was left before.
            let taken = run(topo::intersect, b, &half);
            let before = if kept.len() == 1 {
                solid
            } else {
                let mut removed = 0.0;
                let earlier = &kept[..kept.len() - 1];
                for mask in 1_u32..(1 << earlier.len()) {
                    let all: Vec<Half> = earlier
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| mask & (1 << i) != 0)
                        .flat_map(|(_, h)| h.iter().copied())
                        .collect();
                    let sign = if mask.count_ones() % 2 == 1 { 1.0 } else { -1.0 };
                    removed += sign * ball_within(&all, n);
                }
                solid - removed * unit
            };
            let _ = line(&format!("{at} taken"), &taken, before - want, 6e-5 * solid);
            body = next;
        }
    }
}

/// Claim 1: a brick whose corner, or whose edge, stands `k·ε` from the wall.
#[test]
fn y5_brick_corner_and_edge_beside_the_wall() {
    let eps = tol().eps();
    let n = 2400;
    let ks = floats_from_env("Y5_KS", &[-20.0, -5.0, -2.0, -1.0, 0.0, 1.0, 2.0, 5.0, 20.0]);
    for radii in radii_from_env() {
        let (a, c) = radii;
        let unit = a * a * c;
        let solid = 4.0 / 3.0 * PI * unit;
        let e = egg(radii);
        let least = a.min(c);
        for &k in &ks {
            // In the ball: a corner at `(x0, 0.35, 0.3)`, the brick running
            // out along `+x`; `x0` puts the corner `k·ε` (body metres,
            // measured along x, at least) outside the wall.
            let on = (1.0_f64 - 0.35 * 0.35 - 0.3 * 0.3).sqrt();
            let x0 = on + k * eps / least;
            let cases: [(&str, V, V); 2] = [
                ("corner", [x0, -0.3, -0.32], [2.0, 0.35, 0.3]),
                // An edge along z at (x0e, 0.35): nearest the wall at z = 0.
                (
                    "edge",
                    [(1.0_f64 - 0.35 * 0.35).sqrt() + k * eps / least, -0.3, -0.32],
                    [2.0, 0.35, 0.3],
                ),
            ];
            for (name, lo, hi) in cases {
                let s = [a, c, a];
                let (blo, bhi): (V, V) = (
                    core::array::from_fn(|i| lo[i] * s[i]),
                    core::array::from_fn(|i| hi[i] * s[i]),
                );
                let at = format!("{radii:?} {name} k={k}");
                let other = match placed_brick(blo, bhi, [0.0, 0.0, 1.0], 0.0, [0.0; 3]) {
                    Ok(b) => b,
                    Err(w) => {
                        println!("NOBRICK {at}: {w}");
                        continue;
                    }
                };
                let halves = brick_halves(lo, hi, [0.0, 0.0, 1.0], 0.0, [0.0; 3]);
                let shared = ball_within(&halves, n) * unit;
                let block: f64 = (0..3).map(|i| bhi[i] - blo[i]).product();
                for (opn, op, (x, y), want) in [
                    ("egg-b", topo::subtract as Op, (&e, &other), solid - shared),
                    ("egg&b", topo::intersect as Op, (&e, &other), shared),
                    ("egg|b", topo::union as Op, (&e, &other), solid + block - shared),
                    ("b-egg", topo::subtract as Op, (&other, &e), block - shared),
                ] {
                    let out = run(op, x, y);
                    let _ = line(&format!("{at} {opn}"), &out, want, 3e-5 * solid);
                }
            }
        }
    }
}

/// Claim 1: a brick across the wall near a pole, and turned bricks.
#[test]
fn y5_bricks_near_a_pole_and_turned() {
    let n = 2400;
    for radii in radii_from_env() {
        let (a, c) = radii;
        let s = [a, c, a];
        let unit = a * a * c;
        let solid = 4.0 / 3.0 * PI * unit;
        let e = egg(radii);
        // Ball coordinates; the axis is y.
        let cases: [(&str, V, V, V, f64); 6] = [
            // Across the wall beside the pole, the pole outside the brick.
            ("beside pole", [0.05, 0.7, -0.2], [0.5, 2.0, 0.25], [0.0, 0.0, 1.0], 0.0),
            // Over the pole: the pole inside the brick's cross-section.
            ("over pole", [-0.2, 0.6, -0.25], [0.3, 2.0, 0.2], [0.0, 0.0, 1.0], 0.0),
            // The pole on the brick's face plane x = 0.
            ("pole on face", [0.0, 0.5, -0.25], [0.4, 2.0, 0.2], [0.0, 0.0, 1.0], 0.0),
            // Below the equator through the seam side, askew.
            ("askew", [0.4, -0.3, -0.3], [2.0, 0.3, 0.3], [0.267_261_241_912_424_4, 0.534_522_483_824_848_8, 0.801_783_725_737_273_2], 0.4),
            ("askew2", [-2.0, -0.2, -0.3], [-0.3, 0.4, 0.2], [0.0, 0.6, 0.8], -0.7),
            // Through the whole body, askew.
            ("askew through", [-3.0, -0.2, -0.3], [3.0, 0.25, 0.2], [0.6, 0.0, 0.8], 0.5),
        ];
        for (name, lo, hi, axis, angle) in cases {
            // The brick is built in the body's coordinates as the scaled
            // box, then turned there: its half-spaces are the body's.
            let (blo, bhi): (V, V) = (
                core::array::from_fn(|i| lo[i] * s[i]),
                core::array::from_fn(|i| hi[i] * s[i]),
            );
            let at = format!("{radii:?} {name}");
            let other = match placed_brick(blo, bhi, axis, angle, [0.0; 3]) {
                Ok(b) => b,
                Err(w) => {
                    println!("NOBRICK {at}: {w}");
                    continue;
                }
            };
            let halves = to_unit(&brick_halves(blo, bhi, axis, angle, [0.0; 3]), radii);
            let shared = ball_within(&halves, n) * unit;
            let block: f64 = (0..3).map(|i| bhi[i] - blo[i]).product();
            for (opn, op, (x, y), want) in [
                ("egg-b", topo::subtract as Op, (&e, &other), solid - shared),
                ("egg&b", topo::intersect as Op, (&e, &other), shared),
                ("egg|b", topo::union as Op, (&e, &other), solid + block - shared),
                ("b-egg", topo::subtract as Op, (&other, &e), block - shared),
            ] {
                let out = run(op, x, y);
                let _ = line(&format!("{at} {opn}"), &out, want, 3e-5 * (solid + block.min(solid)));
            }
        }
    }
}

/// Claim 1: the pair far from the origin and turned.
#[test]
fn y5_far_from_the_origin() {
    for radii in radii_from_env() {
        let unit = radii.0 * radii.0 * radii.1;
        let solid = 4.0 / 3.0 * PI * unit;
        let e = egg(radii);
        for far in floats_from_env("Y5_FAR", &[1e2, 1e4, 1e6]) {
            let turn = Affine3::rotation_about_axis(
                Point3::new(0.3, -0.2, 0.1),
                Vec3::new(0.3, 0.5, 0.7).normalize(),
                0.83,
            ) * Affine3::translation(Vec3::new(0.7 * far, -3.1 * far, 0.4 * far));
            let rigid = geom_core::test_support::rigid(&turn, tol());
            for (tilt, level) in [(0.5, 0.3), (1.2, 0.1), (1e-2, -0.4)] {
                let (half, halves, block) = half_space(radii, ABOUT, tilt, level);
                let at = format!("{radii:?} far {far} tilt {tilt}");
                let Ok(half) = half else { continue };
                let moved = catch_unwind(AssertUnwindSafe(|| {
                    (
                        finished("e", topo::transform_rigid(&e, &rigid).unwrap(), tol()),
                        finished("h", topo::transform_rigid(&half, &rigid).unwrap(), tol()),
                    )
                }));
                let (em, hm) = match moved {
                    Ok(x) => x,
                    Err(p) => {
                        println!("NOMOVE {at}: {}", panic_text(&p));
                        continue;
                    }
                };
                let shared = cap(to_unit(&halves, radii)[3]) * unit;
                for (name, op, (x, y), want) in [
                    ("egg-half", topo::subtract as Op, (&em, &hm), solid - shared),
                    ("egg&half", topo::intersect as Op, (&em, &hm), shared),
                ] {
                    let out = run(op, x, y);
                    let _ = line(&format!("{at} {name}"), &out, want, 1e-12 * (solid + block));
                }
            }
        }
    }
}

/// The PR's own second-cut row: does its brick cross the first cut's rim
/// at each ratio? Prints the two shares; one of them zero means it does
/// not.
#[test]
fn y5_does_the_prs_second_cut_cross_the_rim() {
    let n = 2400;
    for radii in RADII {
        let (a, c) = radii;
        let (_, halves, _) = half_space(radii, ABOUT, 0.5, 0.3);
        let plane = to_unit(&halves, radii)[3];
        let lo = [-2.0, -0.3, -0.32];
        let hi = [-0.5, 0.35, 0.3];
        let b = brick_halves(lo, hi, [0.0, 0.0, 1.0], 0.0, [0.0; 3]);
        let whole = ball_within(&b, n);
        let mut inside = b.clone();
        inside.push(plane);
        let in_half = ball_within(&inside, n);
        println!(
            "({a}, {c}): brick∩ball {whole:.6e}, of it in the half-space {in_half:.6e}, outside {:.6e}",
            whole - in_half
        );
    }
}

/// Claims 4 and 7: does a boolean reach a conic's crossing of a spheroid?
/// A cut spheroid's rim against another spheroid, and two cuts of one
/// spheroid against each other. Each is to refuse typed or build right.
#[test]
fn y5_a_rim_against_a_spheroid() {
    let n = 2400;
    for radii in radii_from_env() {
        let (a, c) = radii;
        let unit = a * a * c;
        let solid = 4.0 / 3.0 * PI * unit;
        let e = egg(radii);
        let (h1, halves1, _) = half_space(radii, ABOUT, 0.5, 0.3);
        let (h2, halves2, _) = half_space(radii, [0.0, 0.6, 0.8], 2.2, -0.1);
        let (Ok(h1), Ok(h2)) = (h1, h2) else {
            println!("NOBRICK {radii:?}");
            continue;
        };
        let (u1, u2) = (to_unit(&halves1, radii), to_unit(&halves2, radii));
        let (v1, v2) = (ball_within(&u1, n) * unit, ball_within(&u2, n) * unit);
        let both: Vec<Half> = u1.iter().chain(&u2).copied().collect();
        let v12 = ball_within(&both, n) * unit;
        let o = 3e-5 * solid;
        let less1 = line(&format!("{radii:?} egg-h1"), &run(topo::subtract, &e, &h1), solid - v1, o);
        let in1 = line(&format!("{radii:?} egg&h1"), &run(topo::intersect, &e, &h1), v1, o);
        let less2 = line(&format!("{radii:?} egg-h2"), &run(topo::subtract, &e, &h2), solid - v2, o);
        let in2 = line(&format!("{radii:?} egg&h2"), &run(topo::intersect, &e, &h2), v2, o);
        // Two bodies on one spheroid.
        if let (Some(x), Some(y)) = (&less1, &in1) {
            let _ = line(&format!("{radii:?} (egg-h1)|(egg&h1)"), &run(topo::union, x, y), solid, o);
            let _ = line(&format!("{radii:?} (egg-h1)&(egg&h1)"), &run(topo::intersect, x, y), 0.0, o);
        }
        if let (Some(x), Some(y)) = (&less1, &in2) {
            let _ = line(&format!("{radii:?} (egg-h1)|(egg&h2)"), &run(topo::union, x, y), solid - v1 + v12, o);
            let _ = line(&format!("{radii:?} (egg-h1)&(egg&h2)"), &run(topo::intersect, x, y), v2 - v12, o);
            let _ = line(&format!("{radii:?} (egg-h1)-(egg&h2)"), &run(topo::subtract, x, y), solid - v1 - v2 + v12, o);
        }
        if let (Some(x), Some(y)) = (&less1, &less2) {
            let _ = line(&format!("{radii:?} (egg-h1)&(egg-h2)"), &run(topo::intersect, x, y), solid - v1 - v2 + v12, o);
        }
        // A cut spheroid against the whole one it was cut from.
        if let Some(x) = &less1 {
            let _ = line(&format!("{radii:?} (egg-h1)&egg"), &run(topo::intersect, x, &e), solid - v1, o);
            let _ = line(&format!("{radii:?} egg-(egg-h1)"), &run(topo::subtract, &e, x), v1, o);
        }
        // A cut spheroid against another spheroid, moved a little: its rim
        // crosses the other's wall. No oracle: anything but a refusal is
        // printed with its volume.
        if let Some(x) = &less1 {
            for shift in [0.3, 1e-3, 1e-7] {
                let t = Affine3::translation(Vec3::new(shift * a, 0.2 * shift * c, 0.0));
                let rigid = geom_core::test_support::rigid(&t, tol());
                let other = catch_unwind(AssertUnwindSafe(|| {
                    finished("e2", topo::transform_rigid(&e, &rigid).unwrap(), tol())
                }));
                let Ok(other) = other else { continue };
                for (name, op) in [("&", topo::intersect as Op), ("-", topo::subtract as Op), ("|", topo::union as Op)] {
                    let out = run(op, x, &other);
                    let _ = line(&format!("{radii:?} (egg-h1){name}egg+{shift} [no oracle]"), &out, f64::NAN, 0.0);
                }
            }
        }
    }
}

/// The share of the unit ball past the plane of the PR's half-space, by
/// its tilt and level: closed form.
fn cap_of((a, c): (f64, f64), tilt: f64, level: f64) -> f64 {
    let n = turned([0.0, 1.0, 0.0], ABOUT, tilt);
    // The material is `n·(p − P0) ≥ 0`, `P0 = (0, level·c, 0)`.
    let sn = [n[0] * a, n[1] * c, n[2] * a];
    let height = (n[1] * level * c / dot(sn, sn).sqrt()).clamp(-1.0, 1.0);
    PI * (2.0 - 3.0 * height + height.powi(3)) / 3.0
}

macro_rules! measured {
    (certified, $made:expr) => {{
        let m = topo::mass_properties(
            &$made,
            tol(),
            topo::test_support::pinned_resolution(tol()),
        )
        .map_err(|e| short(&format!("{e:?}")))?;
        Ok(format!("{:?}", m.enclosure))
    }};
    (structural, $made:expr) => {{
        let m = topo::mass_properties_structural(&$made, tol())
            .map_err(|e| short(&format!("{e:?}")))?;
        Ok(format!("{m:?}"))
    }};
}

macro_rules! cut_at {
    ($t:ty, $radii:expr, $tilt:expr, $level:expr, $how:ident) => {{
        let (a, c): (f64, f64) = $radii;
        let (tilt, level): ($t, $t) = ($tilt, $level);
        catch_unwind(AssertUnwindSafe(|| -> Result<String, String> {
            let f = geom_core::test_support::fixture::<$t>;
            let whole =
                spheroid_zone::<$t>((a, c), (-FRAC_PI_2, FRAC_PI_2), Revolution::Full, tol());
            let e = finished("egg", whole, tol());
            let far = 3.0 * a.max(c);
            let half = brick::<$t>((-far, far), (0.0, far), (-far, far), tol());
            let about =
                geom_core::UnitVec3::along(Vec3::new(f(ABOUT[0]), f(ABOUT[1]), f(ABOUT[2])));
            let motion = geom_core::RigidMotion::<$t>::rotation_about_axis(
                Point3::new(f(0.0), f(0.0), f(0.0)),
                about,
                tilt,
            )
            .map_err(|e| format!("motion: {e:?}"))?
            .translated(Vec3::new(f(0.0), level * f(c), f(0.0)))
            .map_err(|e| format!("motion: {e:?}"))?;
            let half = topo::transform_rigid(&half, &motion).map_err(|e| format!("move: {e:?}"))?;
            let half = finished("half", half, tol());
            let made = topo::subtract(&e, &half, tol()).map_err(|e| short(&format!("{e:?}")))?;
            let made = made.body().ok_or("empty")?;
            let made = finished("made", made.body.clone(), tol());
            measured!($how, made)
        }))
        .unwrap_or_else(|p| Err(format!("PANIC {}", panic_text(&p))))
    }};
}

/// Claim 8: a cut body over a box of plane heights and of leans, and at a
/// dual in each.
#[test]
fn y5_boxes_and_duals() {
    use geom_core::{Dual, Dual64, Interval};
    let iv = |lo: f64, hi: f64| Interval::from_bounds(lo, hi);
    for radii in radii_from_env() {
        let unit = radii.0 * radii.0 * radii.1;
        let solid = 4.0 / 3.0 * PI * unit;
        let left = |tilt: f64, level: f64| solid - cap_of(radii, tilt, level) * unit;
        for (tilt, level) in [(0.5, 0.3), (1.2, 0.1)] {
            for width in floats_from_env("Y5_WIDTHS", &[0.0, 1e-12, 1e-9, 1e-6, 1e-3]) {
                let got = cut_at!(Interval, radii, iv(tilt, tilt), iv(level - width, level + width), certified);
                println!(
                    "BOX {radii:?} tilt {tilt} level {level}±{width}: truth [{:.12e}, {:.12e}] got {}",
                    left(tilt, level - width).min(left(tilt, level + width)),
                    left(tilt, level - width).max(left(tilt, level + width)),
                    got.unwrap_or_else(|e| format!("REFUSED {e}"))
                );
                let got = cut_at!(Interval, radii, iv(tilt - width, tilt + width), iv(level, level), certified);
                println!(
                    "BOX {radii:?} tilt {tilt}±{width} level {level}: truth [{:.12e}, {:.12e}] got {}",
                    left(tilt - width, level).min(left(tilt + width, level)),
                    left(tilt - width, level).max(left(tilt + width, level)),
                    got.unwrap_or_else(|e| format!("REFUSED {e}"))
                );
            }
            let h = 1e-6;
            let by_level = (left(tilt, level + h) - left(tilt, level - h)) / (2.0 * h);
            let by_tilt = (left(tilt + h, level) - left(tilt - h, level)) / (2.0 * h);
            let got = cut_at!(Dual64, radii, Dual::constant(tilt), Dual::new(level, 1.0), structural);
            println!(
                "DUAL {radii:?} tilt {tilt} level {level}: d/dlevel truth {by_level:.9e}, value {:.12e}; got {}",
                left(tilt, level),
                got.unwrap_or_else(|e| format!("REFUSED {e}"))
            );
            let got = cut_at!(Dual64, radii, Dual::new(tilt, 1.0), Dual::constant(level), structural);
            println!(
                "DUAL {radii:?} tilt {tilt} level {level}: d/dtilt truth {by_tilt:.9e}; got {}",
                got.unwrap_or_else(|e| format!("REFUSED {e}"))
            );
        }
    }
}
