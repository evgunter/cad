#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::disallowed_methods,
    dead_code
)]
use core::f64::consts::PI;
use geom_core::{Point2, Tol, Vec2, WorkAllowance};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use std::collections::BTreeMap;
use sweep::{Revolution, RevolveAxis};

/// A meridian piece: a line of some length, or an arc of radius r (positive
/// left turn) through |turn|.
#[derive(Clone, Copy, Debug)]
enum Piece {
    Line {
        a: [f64; 2],
        b: [f64; 2],
    },
    Arc {
        c: [f64; 2],
        r: f64,
        a0: f64,
        turn: f64,
    },
}
fn add(p: [f64; 2], s: f64, h: f64) -> [f64; 2] {
    [p[0] + s * h.cos(), p[1] + s * h.sin()]
}
impl Piece {
    fn ends(&self) -> ([f64; 2], [f64; 2]) {
        match *self {
            Piece::Line { a, b } => (a, b),
            Piece::Arc { c, r, a0, turn } => (add(c, r, a0), add(c, r, a0 + turn)),
        }
    }
    /// ∫ ρ² dh.
    fn green(&self) -> f64 {
        match *self {
            Piece::Line { a, b } => (b[1] - a[1]) * (a[0] * a[0] + a[0] * b[0] + b[0] * b[0]) / 3.0,
            Piece::Arc { c, r, a0, turn } => {
                let f = |t: f64| {
                    let (s, _) = t.sin_cos();
                    r * (c[0] * c[0] * s
                        + 2.0 * c[0] * r * (t / 2.0 + (2.0 * t).sin() / 4.0)
                        + r * r * (s - s * s * s / 3.0))
                };
                f(a0 + turn) - f(a0)
            }
        }
    }
}
struct Shape {
    pieces: Vec<Piece>,
    /// smooth[i]: joint between piece i and i+1 is smooth.
    smooth: Vec<bool>,
    tags: Vec<&'static str>,
}
struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn n(&mut self, n: usize) -> usize {
        ((self.u() * n as f64) as usize).min(n - 1)
    }
}
const T: f64 = 0.05;

/// `off`: the angle each smooth joint is off by.
fn shape(rng: &mut Rng, off: f64, used_up: bool) -> Option<Shape> {
    let mut pieces = vec![];
    let mut smooth = vec![];
    let mut tags = vec![];
    let r0 = rng.r(0.5, 1.2);
    let mut p = [r0, 0.0];
    let mut h = 0.0f64;
    pieces.push(Piece::Line {
        a: [0.0, 0.0],
        b: p,
    });
    let n = 1 + rng.n(3);
    for k in 0..n + 1 {
        let to = if k == n {
            PI
        } else if rng.n(3) == 0 {
            PI / 2.0
        } else {
            rng.r(40.0, 140.0).to_radians()
        };
        let mut turn = to - h;
        if turn.abs() < 0.15 {
            return None;
        }
        let style = rng.n(5);
        if style == 0 {
            smooth.push(false); // a sharp corner
            h = to;
        } else {
            let r = if used_up && rng.n(2) == 0 {
                T * (1.0 + 10f64.powf(rng.r(-6.0, -0.5)))
            } else {
                rng.r(0.08, 0.6)
            };
            let arcs = if style <= 2 { 1 } else { 2 };
            tags.push(if arcs == 1 { "arc-line" } else { "arc-arc" });
            let first = if arcs == 1 {
                turn
            } else if style == 3 {
                turn * rng.r(0.3, 0.7)
            } else {
                turn + turn.signum() * rng.r(0.2, 0.5)
            };
            for (i, tn) in [first, turn - first].into_iter().take(arcs).enumerate() {
                let r = if i == 1 { rng.r(0.08, 0.6) } else { r };
                smooth.push(true);
                h += off * [-1.0, 1.0][rng.n(2)];
                let s = tn.signum();
                let c = add(p, r, h + s * PI / 2.0);
                let a0 = h - s * PI / 2.0;
                pieces.push(Piece::Arc { c, r, a0, turn: tn });
                p = add(c, r, a0 + tn);
                h += tn;
            }
            smooth.push(true);
            if k < n {
                h += off * [-1.0, 1.0][rng.n(2)];
            }
            turn = 0.0;
        }
        let _ = turn;
        let b = if k == n {
            [0.0, p[1]]
        } else {
            add(p, rng.r(0.15, 0.8), h)
        };
        if k < n && b[0] < 0.3 {
            return None;
        }
        if k == n
            && (p[0] < 0.2
                || (pieces.last().map(|q| matches!(q, Piece::Arc { .. })) == Some(true)
                    && off != 0.0
                    && false))
        {
            return None;
        }
        pieces.push(Piece::Line { a: p, b });
        p = b;
    }
    for q in &pieces {
        if let Piece::Arc { c, r, .. } = q {
            if c[0] - r < 0.02 && c[0] > 0.0 && false {
                return None;
            }
        }
        // stay right of the axis
        if let Piece::Arc { c, r, a0, turn } = *q {
            for i in 0..=32 {
                if add(c, r, a0 + turn * i as f64 / 32.0)[0] < 0.15 {
                    return None;
                }
            }
            if c[0] < 0.02 + r {
                return None;
            } // no spindle
        }
    }
    // no self crossing: sampled distance between non-neighbours > 2.5 T.
    let samp = |q: &Piece| -> Vec<[f64; 2]> {
        (0..=24)
            .map(|i| {
                let f = i as f64 / 24.0;
                match *q {
                    Piece::Line { a, b } => [a[0] + f * (b[0] - a[0]), a[1] + f * (b[1] - a[1])],
                    Piece::Arc { c, r, a0, turn } => add(c, r, a0 + f * turn),
                }
            })
            .collect()
    };
    let s: Vec<_> = pieces.iter().map(samp).collect();
    for i in 0..s.len() {
        for j in i + 2..s.len() {
            if i == 0 && j == s.len() - 1 {
                if (p[1]).abs() < 0.3 {
                    return None;
                }
                continue;
            }
            for a in &s[i] {
                for b in &s[j] {
                    if (a[0] - b[0]).hypot(a[1] - b[1]) < 0.13 {
                        return None;
                    }
                }
            }
        }
    }
    if p[1] < 0.3 {
        return None;
    }
    tags.sort();
    tags.dedup();
    Some(Shape {
        pieces,
        smooth,
        tags,
    })
}
fn cross(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
/// The outline moved in by `t`; `tb`, `tt`: how far the floor and the top move.
fn inset(s: &Shape, t: f64, tb: f64, tt: f64) -> Vec<Piece> {
    let n = s.pieces.len();
    let mut out: Vec<Piece> = s
        .pieces
        .iter()
        .enumerate()
        .map(|(i, q)| match *q {
            Piece::Line { a, b } => {
                let t = if i == 0 {
                    tb
                } else if i == n - 1 {
                    tt
                } else {
                    t
                };
                let l = (b[0] - a[0]).hypot(b[1] - a[1]);
                let nn = [-(b[1] - a[1]) / l * t, (b[0] - a[0]) / l * t];
                Piece::Line {
                    a: [a[0] + nn[0], a[1] + nn[1]],
                    b: [b[0] + nn[0], b[1] + nn[1]],
                }
            }
            Piece::Arc { c, r, a0, turn } => Piece::Arc {
                c,
                r: r - turn.signum() * t,
                a0,
                turn,
            },
        })
        .collect();
    for i in 0..n - 1 {
        if s.smooth[i] {
            continue;
        }
        if let (Piece::Line { a, b }, Piece::Line { a: c, b: d }) = (out[i], out[i + 1]) {
            let (u, v) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]);
            let k = cross([c[0] - a[0], c[1] - a[1]], v) / cross(u, v);
            let x = [a[0] + k * u[0], a[1] + k * u[1]];
            out[i] = Piece::Line { a, b: x };
            out[i + 1] = Piece::Line { a: x, b: d };
        }
    }
    out
}
fn vol(p: &[Piece]) -> f64 {
    PI * (p.iter().map(Piece::green).sum::<f64>()
        + p.windows(2)
            .map(|w| {
                Piece::Line {
                    a: w[0].ends().1,
                    b: w[1].ends().0,
                }
                .green()
            })
            .sum::<f64>())
}

fn simpson(p: &[Piece], f: &dyn Fn(f64) -> f64) -> f64 {
    p.iter()
        .map(|q| {
            const N: usize = 2000;
            let at = |s: f64| -> f64 {
                match *q {
                    Piece::Line { a, b } => f(a[0] + s * (b[0] - a[0])) * (b[1] - a[1]),
                    Piece::Arc { c, r, a0, turn } => {
                        let t = a0 + s * turn;
                        f(c[0] + r * t.cos()) * r * t.cos() * turn
                    }
                }
            };
            (0..=N)
                .map(|i| {
                    (if i == 0 || i == N {
                        1.0
                    } else if i % 2 == 1 {
                        4.0
                    } else {
                        2.0
                    }) * at(i as f64 / N as f64)
                })
                .sum::<f64>()
                / (3 * N) as f64
        })
        .sum()
}

fn classify<E: std::fmt::Debug>(e: &E) -> String {
    let s = format!("{e:?}");
    // the variant path plus predicate / what
    let mut out = String::new();
    for key in [
        "TogetherAxialCorner",
        "TogetherAxialEdge",
        "TogetherEdgeDisagreement",
        "Escalated",
        "DescriptionUncertified",
        "MixedEdge",
        "NotValid",
        "WallClearance",
        "CavityCrosses",
        "MovedEdgesMeet",
        "MovedCornersPass",
        "Offset {",
        "Lift",
        "OffsetsCross",
        "Certify",
        "MovedEdgesUndecided",
    ] {
        if s.contains(key) {
            out.push_str(key);
            out.push('|');
        }
    }
    if let Some(i) = s.find("predicate: ") {
        out.push_str(
            &s[i..]
                .chars()
                .take(70)
                .collect::<String>()
                .replace('\n', " "),
        );
    }
    if let Some(i) = s.find("what: ") {
        out.push_str(&s[i..].chars().take(60).collect::<String>());
    }
    if out.is_empty() {
        out = s.chars().take(160).collect();
    }
    out
}
fn finished(body: topo::Body<f64>, tol: Tol) -> Result<topo::AtRestBody<f64>, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        sweep::test_support::finished("x", body, tol)
    }))
    .map_err(|e| {
        format!(
            "finish: {}",
            e.downcast_ref::<String>()
                .map(|s| s.chars().take(200).collect::<String>())
                .unwrap_or_default()
        )
    })
}
fn build(s: &Shape, turn: Option<f64>, tol: Tol) -> Result<topo::AtRestBody<f64>, String> {
    let pts = s
        .pieces
        .iter()
        .map(|q| {
            let (a, _) = q.ends();
            let b = match q {
                Piece::Line { .. } => 0.0,
                Piece::Arc { turn, .. } => (turn / 4.0).tan(),
            };
            (Point2::new(a[0], a[1]), b)
        })
        .chain([(Point2::new(0.0, s.pieces.last().unwrap().ends().1[1]), 0.0)])
        .collect();
    let p = Profile::new(SketchPlane::xy(), vec![bulge_loop(pts)])
        .validate(tol)
        .map_err(|e| {
            format!(
                "profile: {}",
                format!("{e:?}").chars().take(100).collect::<String>()
            )
        })?;
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let rev = turn.map_or(Revolution::Full, Revolution::Partial);
    let b = sweep::revolve(&p, axis, rev, tol).map_err(|e| {
        format!(
            "revolve: {}",
            format!("{e:?}").chars().take(100).collect::<String>()
        )
    })?;
    finished(b.body.into_body(), tol)
}

#[test]
fn family() {
    let tol = Tol::witness();
    let env = |k: &str, d: &str| std::env::var(k).unwrap_or(d.into());
    let seed: u64 = env("SEED", "1").parse().unwrap();
    let count: usize = env("COUNT", "60").parse().unwrap();
    let off: f64 = env("OFF", "0").parse().unwrap();
    let used = env("USED", "0") == "1";
    let step = env("STEP", "0") == "1";
    let turn: Option<f64> = env("TURN", "").parse().ok();
    let verbose = env("VERBOSE", "0") == "1";
    std::panic::set_hook(Box::new(|_| {}));
    let mut rng = Rng(seed);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut bad = vec![];
    let mut made = 0;
    let mut tries = 0;
    while made < count {
        tries += 1;
        assert!(tries < 100000);
        let Some(s) = shape(&mut rng, off, used) else {
            continue;
        };
        if !s.smooth.iter().any(|b| *b) {
            continue;
        }
        made += 1;
        let tag = s.tags.join("+");
        let body = match build(&s, turn, tol) {
            Ok(b) => b,
            Err(e) => {
                *tally.entry(format!("[{tag}] OPERAND {e}")).or_default() += 1;
                continue;
            }
        };
        let body = if step {
            let text =
                step_export::step_string(&body, &step_export::StepOptions::default(), tol).unwrap();
            match step_import::import_step(&text, &step_import::ImportOptions::default(), tol) {
                Ok(step_import::StepImport::Solid { body, .. }) => body,
                Ok(_) => panic!(),
                Err(e) => {
                    *tally
                        .entry(format!(
                            "[{tag}] IMPORT {}",
                            format!("{e:?}").chars().take(100).collect::<String>()
                        ))
                        .or_default() += 1;
                    continue;
                }
            }
        } else {
            body
        };
        let top = s.pieces.last().unwrap().ends().1[1];
        let nj = s.smooth.len();
        for (how, zs, tb, tt) in [
            ("sealed", vec![], T, T),
            ("open-top", vec![top], T, 0.0),
            ("open-floor", vec![0.0], 0.0, T),
        ] {
            // An opened face that runs smoothly into its neighbour is another unit's.
            if how == "open-top" && s.smooth[nj - 1] {
                continue;
            }
            if how == "open-floor" && s.smooth[0] {
                continue;
            }
            let open: Vec<_> = body.faces().filter(|&(f, _)| matches!(body.face_surface(f), Ok(geom::Surface::Plane { frame, .. })
                if frame.axis().y.abs() > 0.5 && zs.iter().any(|z: &f64| (frame.origin().y - z).abs() < 1e-6))).map(|(f, _)| f).collect();
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                topo::shell_open(&body, T, &open, tol, WorkAllowance::ONE)
            }));
            let key = match r {
                Err(_) => {
                    bad.push(format!("#{made} {how} PANIC"));
                    "PANIC".into()
                }
                Ok(Err(e)) => {
                    if verbose {
                        println!(
                            "#{made} {how} {tag}: {}",
                            format!("{e:?}").chars().take(500).collect::<String>()
                        );
                    }
                    format!("refuses {}", classify(&e))
                }
                Ok(Ok(sh)) => {
                    if turn.is_none() {
                        let m = topo::mass_properties(
                            &sh.body,
                            tol,
                            topo::test_support::pinned_resolution(tol),
                        )
                        .unwrap()
                        .enclosure;
                        let want = vol(&s.pieces) - vol(&inset(&s, T, tb, tt));
                        let slack = 1e-11 + 10.0 * off * off * off + 1e3 * off * 1e-12;
                        let d = (m.volume - want).abs();
                        let b0 = topo::mass_properties(
                            &body,
                            tol,
                            topo::test_support::pinned_resolution(tol),
                        )
                        .unwrap()
                        .enclosure
                        .volume;
                        let d0 = (b0 - vol(&s.pieces)).abs();
                        if d > m.volume_pad + slack && std::env::var("OPD").is_ok() {
                            println!(
                                "OPD {made} {how} d {d:e} operand's own {d0:e} cavity {:e}",
                                ((b0 - m.volume) - vol(&inset(&s, T, tb, tt))).abs()
                            );
                        }
                        if d > m.volume_pad + slack {
                            bad.push(format!(
                                "#{made} {how} volume {} pad {:e} want {want} d {d:e} {:?}",
                                m.volume, m.volume_pad, s.pieces
                            ));
                        }
                    }
                    if let Some(phi) = turn {
                        // Every side of the wedge moves in by T; F' = rho * the angle left at rho.
                        let m = topo::mass_properties(
                            &sh.body,
                            tol,
                            topo::test_support::pinned_resolution(tol),
                        )
                        .unwrap()
                        .enclosure;
                        let low = T / (phi / 2.0).sin();
                        let fill = |t: f64, low: f64| {
                            move |rho: f64| {
                                let g = |x: f64| {
                                    phi * x * x / 2.0
                                        - x * x
                                            * if t > 0.0 {
                                                (t / x).min(1.0).asin()
                                            } else {
                                                0.0
                                            }
                                        - t * (x * x - t * t).max(0.0).sqrt()
                                };
                                if rho <= low {
                                    0.0
                                } else {
                                    g(rho) - if low > 0.0 { g(low) } else { 0.0 }
                                }
                            }
                        };
                        let extra = if phi > PI {
                            let g = |x: f64| {
                                x * x * (T / x).min(1.0).asin()
                                    + T * (x * x - T * T).max(0.0).sqrt()
                            };
                            PI * (low * low - T * T) - 2.0 * (g(low) - g(T))
                        } else {
                            0.0
                        };
                        let want = simpson(&s.pieces, &fill(0.0, 0.0))
                            - simpson(&inset(&s, T, tb, tt), &fill(T, low))
                            - extra * (s.pieces.last().unwrap().ends().1[1] - tb - tt);
                        let d = (m.volume - want).abs();
                        if d > m.volume_pad + 1e-10 {
                            bad.push(format!(
                                "#{made} {how} wedge volume {} want {want} d {d:e}",
                                m.volume
                            ));
                        }
                    }
                    topo::validate_geometric(&sh.body, tol).unwrap();
                    "BUILDS".into()
                }
            };
            *tally.entry(format!("[{tag}] {how}: {key}")).or_default() += 1;
        }
    }
    println!(
        "== eps {:e} seed {seed} count {count} off {off:e} used {used} step {step} turn {turn:?} (tries {tries})",
        tol.eps()
    );
    let mut roll: BTreeMap<String, usize> = BTreeMap::new();
    for (k, v) in &tally {
        println!("{v:5}  {k}");
        *roll
            .entry(
                k.split_once("] ")
                    .unwrap()
                    .1
                    .split_once(": ")
                    .map_or("operand".to_string(), |x| x.1.to_string()),
            )
            .or_default() += v;
    }
    println!("-- all: {roll:#?}");
    println!("BAD {}", bad.len());
    for b in bad.iter().take(5) {
        println!("  {b}");
    }
}
