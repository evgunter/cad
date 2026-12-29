//! Probe, not to merge.
#![allow(
    clippy::all,
    clippy::pedantic,
    dead_code,
    clippy::unwrap_used,
    clippy::panic,
    clippy::expect_used,
    missing_docs
)]
use geom_core::{Point2, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use profile::{ProfileLoop, RawLoop as _, SketchPlane};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::test_support::{extruded, finished};
use topo::splitting::split;
use topo::{AtRestBody, BooleanResult, SplitPart, ValidationError};
type A = AtRestBody<f64>;
fn tol() -> Tol {
    Tol::witness()
}
fn poly(p: &[(f64, f64)], h: f64) -> A {
    let o = ProfileLoop::polygon(p.iter().map(|&(x, y)| Point2::new(x, y)));
    finished("p", extruded(SketchPlane::xy(), vec![o], h, tol()), tol())
}
fn verb() -> bool {
    std::env::var_os("VERB").is_some()
}
fn kinds(v: &[ValidationError]) -> String {
    if verb() {
        for e in v {
            eprintln!("   {e:?}");
        }
    }
    let mut k: Vec<String> = v
        .iter()
        .map(|e| {
            let s = format!("{e:?}");
            let head: String = s.chars().take_while(|c| c.is_alphanumeric()).collect();
            match e {
                ValidationError::UnrecordedContact { contact, .. } => format!(
                    "{head}:{}",
                    format!("{contact:?}")
                        .chars()
                        .take_while(|c| c.is_alphanumeric())
                        .collect::<String>()
                ),
                _ => head,
            }
        })
        .collect();
    k.sort();
    let mut o: Vec<(String, usize)> = vec![];
    for x in k {
        match o.last_mut() {
            Some(l) if l.0 == x => l.1 += 1,
            _ => o.push((x, 1)),
        }
    }
    o.iter()
        .map(|(a, n)| format!("{a}*{n}"))
        .collect::<Vec<_>>()
        .join("+")
}
fn recs(a: &A) -> String {
    let mut v: Vec<String> = a
        .records()
        .rows()
        .iter()
        .map(|r| {
            r.record
                .cells()
                .iter()
                .map(|c| match c {
                    topo::Cell::Vertex(_) => 'V',
                    topo::Cell::Edge(_) => 'E',
                    topo::Cell::Face(_) => 'F',
                })
                .collect()
        })
        .collect();
    v.sort();
    if v.is_empty() {
        "-".into()
    } else {
        v.join(",")
    }
}
fn census(a: &A) -> String {
    match a.validate_pseudomanifold(a.records(), tol()) {
        Ok(()) => "ok".into(),
        Err(e) => kinds(&e),
    }
}
fn asm(parts: &[(&A, Option<RigidMotion<f64>>)]) -> A {
    let mut j = topo::Assembled::<f64>::new();
    for (p, m) in parts {
        j.graft_finished(p, m.clone(), tol()).unwrap();
    }
    topo::finish_assembled(j, tol())
        .map_err(|e| kinds(e.as_slice()))
        .unwrap()
        .body
}
fn guard(f: impl FnOnce() -> String) -> String {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|p| {
        let s = p
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_default();
        format!("PANIC {}", s.chars().take(200).collect::<String>())
    })
}
/// lean kinds: 0 at the far end along the seam (about z); 1 at the top (about y).
fn pair(h: f64, wide: f64, lean: f64, kind: u8, swapped: bool, long: f64) -> A {
    let (n, f) = (1.0, 1.0 + wide);
    let a = poly(&[(1.5, f), (1.0, f), (1.0, n - long), (1.5, n - long)], h);
    let both;
    let b;
    let m;
    if kind == 0 {
        b = poly(&[(1.5 - lean, f), (1.5, n), (2.0, n), (2.0, f)], h);
        m = None;
    } else {
        b = poly(&[(0.0, f), (0.0, n), (0.5, n), (0.5, f)], h);
        // the top leans by `lean` toward -x about the seam's foot
        let r = RigidMotion::rotation(UnitVec3::exact_y(), -(lean / h))
            .unwrap()
            .translated(Vec3::new(1.5, 0.0, 0.0))
            .unwrap();
        m = Some(r);
    }
    both = if swapped {
        asm(&[(&b, m), (&a, None)])
    } else {
        asm(&[(&a, None), (&b, m)])
    };
    both
}
fn half(both: &A) -> Result<A, String> {
    let plane = topo::test_support::split_plane(
        Point3::new(0.0, 1.4, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        tol(),
    );
    let r = split(both, &plane, tol()).map_err(|e| {
        if verb() {
            eprintln!("{e:?}");
        }
        let s = format!("{e:?}");
        format!("SPLIT {}", brief(&s))
    })?;
    match r.below {
        SplitPart::Body(b) => Ok(b),
        _ => Err("SPLIT-EMPTY".into()),
    }
}
fn brief(s: &str) -> String {
    let names = [
        "BoundaryCrossesItselfUndecided",
        "BoundaryCrossesItself",
        "TouchInterference",
        "CoincidentWedgesOverlap",
        "CensusUndecidable",
        "CensusEscalated",
        "InstanceInterference",
        "CensusUnsupported",
        "UnrecordedContact",
        "ShellWinding",
        "ContactEscalated",
        "StaleRecord",
    ];
    let mut o: Vec<String> = vec![s.chars().take(26).collect()];
    for n in names {
        let c = s
            .match_indices(n)
            .filter(|(i, _)| !s[i + n.len()..].starts_with("Undecided") || n.ends_with("Undecided"))
            .count();
        if c > 0 {
            o.push(format!("{n}*{c}"));
        }
    }
    o.join(" ")
}
fn tool(h: f64, bearing: f64) -> A {
    let (s, c) = bearing.to_radians().sin_cos();
    let (c, s) = (c * 30.0, s * 30.0);
    let t = poly(
        &[(1.5 - c, 1.0 - s), (1.5 + c, 1.0 + s), (1.5 - s, 1.0 + c)],
        h,
    );
    t.moved_by(
        &topo::Isometry::Proper(RigidMotion::translation(Vec3::new(0.0, 0.0, 0.5 * h)).unwrap()),
        tol(),
    )
    .unwrap()
}
fn op(r: Result<BooleanResult<f64>, topo::BooleanError>) -> String {
    match r {
        Ok(BooleanResult::Body(b)) => format!("OK/{}", census(&b.body)),
        Ok(BooleanResult::Empty) => "EMPTY".into(),
        Err(e) => {
            let s = format!("{e:?}");
            if verb() {
                eprintln!("{s}");
            }
            format!("ERR {}", brief(&s))
        }
    }
}
fn one(h: f64, wide: f64, k: f64, lean: f64, kind: u8, sw: bool, long: f64, tools: bool) {
    let tag = format!("h{h} w{wide} L{long} lean{k} kind{kind} sw{}", sw as u8);
    let both = catch_unwind(AssertUnwindSafe(|| pair(h, wide, lean, kind, sw, long)));
    let Ok(both) = both else {
        println!("LP {tag} whole ASMPANIC");
        return;
    };
    println!(
        "LP {tag} whole recs {} census {}",
        recs(&both),
        guard(|| census(&both))
    );
    let hf = catch_unwind(AssertUnwindSafe(|| half(&both))).unwrap_or(Err("PANIC".into()));
    match &hf {
        Ok(b) => println!(
            "LP {tag} split OK recs {} census {}",
            recs(b),
            guard(|| census(b))
        ),
        Err(e) => println!("LP {tag} split {e}"),
    }
    if tools {
        for b in [255.0, 285.0, 340.0] {
            let t = tool(h, b);
            for (w, body) in [("whole", Some(&both)), ("split", hf.as_ref().ok())] {
                let Some(body) = body else { continue };
                println!(
                    "LP {tag} b{b} {w} sub {}",
                    guard(|| op(topo::subtract(body, &t, tol())))
                );
                println!(
                    "LP {tag} b{b} {w} int {}",
                    guard(|| op(topo::intersect(body, &t, tol())))
                );
                println!(
                    "LP {tag} b{b} {w} uni {}",
                    guard(|| op(topo::union(body, &t, tol())))
                );
            }
        }
    }
}

/// A slab whose side on `x = 0` (leaning to -x by `slope` in y) is `side` in (y, z), and that reaches 0.5 to `out`.
fn slab(side: &[(f64, f64)], slope: f64, out: f64) -> A {
    let o = ProfileLoop::polygon(side.iter().map(|&(y, z)| Point2::new(y, z)));
    let yz = SketchPlane::<f64>::yz().frame();
    let m = if out < 0.0 {
        RigidMotion::translation(Vec3::new(-0.5, 0.0, 0.0)).unwrap()
    } else {
        RigidMotion::rotation(UnitVec3::along(Vec3::new(0.0, 0.0, 1.0)), slope.atan()).unwrap()
    };
    finished(
        "slab",
        extruded(
            SketchPlane::from_frame(m.compose(yz).unwrap()),
            vec![o],
            0.5,
            tol(),
        ),
        tol(),
    )
}
fn rect(y0: f64, y1: f64, z0: f64, z1: f64) -> Vec<(f64, f64)> {
    vec![(y0, z0), (y1, z0), (y1, z1), (y0, z1)]
}
fn ell(before: f64, lo: f64, hi: f64, h: f64, top: f64) -> Vec<(f64, f64)> {
    vec![
        (-before, 0.0),
        (lo, 0.0),
        (lo, h),
        (hi, h),
        (hi, top),
        (-before, top),
    ]
}
fn halfz(both: &A, z: f64) -> [Result<A, String>; 2] {
    let plane =
        topo::test_support::split_plane(Point3::new(0.0, 0.0, z), Vec3::new(0.0, 0.0, 1.0), tol());
    match split(both, &plane, tol()) {
        Err(e) => {
            let s = format!("SPLIT {}", brief(&format!("{e:?}")));
            [Err(s.clone()), Err(s)]
        }
        Ok(r) => [r.below, r.above].map(|p| match p {
            SplitPart::Body(b) => Ok(b),
            _ => Err("SPLIT-EMPTY".into()),
        }),
    }
}
#[test]
fn lp_ell() {
    std::panic::set_hook(Box::new(|_| {}));
    let e = tol().eps();
    let n = 0.5;
    for shape in ["both", "opp", "gal", "one", "flare"] {
        for w in [2.0, 20.0] {
            for h in [0.5, 2.0, 20.0] {
                for before in [0.0, 1.0] {
                    for k in [
                        0.0, 0.3, 0.9, 1.5, 3.0, 5.0, 9.0, 12.0, 20.0, 50.0, 100.0, -0.3, -0.9,
                        -3.0, -12.0,
                    ] {
                        for sw in [false, true] {
                            let slope = k * e / n;
                            let (a, b) = match shape {
                                "both" => (rect(-before, w, 0.0, h), rect(0.0, w, 0.0, h)),
                                "opp" => {
                                    (ell(before, w, n, 0.5 * h, h), ell(0.0, n, w, 0.5 * h, h))
                                }
                                "gal" => (ell(before, n, w, h, h + 1.0), rect(0.0, w, 0.0, h)),
                                "one" => (rect(-before, n, 0.0, h), ell(0.0, n, w, 0.5 * h, h)),
                                _ => (
                                    vec![(-before, 0.0), (w, 0.0), (n, h), (-before, h)],
                                    vec![(0.0, 0.0), (n, 0.0), (w, h), (0.0, h)],
                                ),
                            };
                            // over the region both sides cover
                            let depth = k * match shape {
                                "both" => w / n,
                                "flare" => (0.5 * (w + n)) / n,
                                _ => 1.0,
                            };
                            let tag =
                                format!("h{h} w{w} L{before} lean{k} kind{shape} sw{}", sw as u8);
                            let r = catch_unwind(AssertUnwindSafe(|| {
                                let (a, b) = (slab(&a, 0.0, -0.5), slab(&b, slope, 0.5));
                                if sw {
                                    asm(&[(&b, None), (&a, None)])
                                } else {
                                    asm(&[(&a, None), (&b, None)])
                                }
                            }));
                            let Ok(both) = r else {
                                println!("LP {tag} whole ASMPANIC");
                                continue;
                            };
                            println!(
                                "LP {tag} whole d{depth:.1} recs {} census {}",
                                recs(&both),
                                guard(|| census(&both))
                            );
                            let z = 0.25 * h;
                            for (side, half) in ["split", "splitup"].into_iter().zip(
                                catch_unwind(AssertUnwindSafe(|| halfz(&both, z)))
                                    .unwrap_or([Err("PANIC".into()), Err("PANIC".into())]),
                            ) {
                                match half {
                                    Ok(b) => println!(
                                        "LP {tag} {side} OK d{depth:.1} recs {} census {}",
                                        recs(&b),
                                        guard(|| census(&b))
                                    ),
                                    Err(e) => println!("LP {tag} {side} {e} d{depth:.1}"),
                                }
                            }
                            if [0.0, 0.3, 0.9, 1.5, 5.0, 12.0, 100.0, -0.9].contains(&k) {
                                let t = poly(
                                    &[(0.3, 0.1), (1.0, 0.1), (1.0, 0.4), (0.3, 0.4)],
                                    0.25 * h,
                                );
                                for (o, r) in [
                                    ("sub", guard(|| op(topo::subtract(&both, &t, tol())))),
                                    ("uni", guard(|| op(topo::union(&both, &t, tol())))),
                                ] {
                                    println!("LP {tag} whole {o} {r} d{depth:.1}");
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    panic!("printed");
}
fn sweep(tools: bool) {
    std::panic::set_hook(Box::new(|_| {}));
    let e = tol().eps();
    let root = |r: f64| (r * e).sqrt() / e;
    let hs: &[f64] = if tools {
        &[0.5, 2.0, 6.0, 20.0, 60.0]
    } else {
        &[0.5, 1.0, 2.0, 4.0, 5.5, 8.0, 12.0, 20.0, 30.0, 60.0, 120.0]
    };
    for &h in hs {
        for long in [0.0, 1.0] {
            for kind in [0u8, 1] {
                let r = if kind == 0 { 0.5 } else { h };
                let mut ks = vec![0.0, 0.3, 0.5, 0.9];
                if tools {
                    ks.extend([2.0, 20.0])
                } else {
                    ks.extend([
                        1.0,
                        1.1,
                        1.5,
                        2.0,
                        3.0,
                        5.0,
                        8.0,
                        9.5,
                        10.5,
                        12.0,
                        15.0,
                        20.0,
                        30.0,
                        50.0,
                        100.0,
                        0.1 * root(r),
                        root(r),
                    ]);
                }
                for k in ks {
                    for s in [1.0, -1.0] {
                        if k == 0.0 && s < 0.0 {
                            continue;
                        }
                        for sw in [false, true] {
                            one(h, 0.5, s * k, s * k * e, kind, sw, long, tools);
                        }
                    }
                }
            }
        }
    }
    panic!("printed");
}
#[test]
fn lp_sweep() {
    sweep(false)
}
#[test]
fn lp_tools() {
    sweep(true)
}

fn cut_at(both: &A, at: Point3<f64>, n: Vec3<f64>) -> [Result<A, String>; 2] {
    let plane = topo::test_support::split_plane(at, n, tol());
    match split(both, &plane, tol()) {
        Err(e) => {
            let s = format!("SPLIT {}", brief(&format!("{e:?}")));
            [Err(s.clone()), Err(s)]
        }
        Ok(r) => [r.below, r.above].map(|p| match p {
            SplitPart::Body(b) => Ok(b),
            _ => Err("SPLIT-EMPTY".into()),
        }),
    }
}
fn face_pose(
    tag: &str,
    depth: f64,
    make: impl FnOnce() -> (A, A),
    sw: bool,
    at: Point3<f64>,
    n: Vec3<f64>,
) {
    let r = catch_unwind(AssertUnwindSafe(|| {
        let (a, b) = make();
        if sw {
            asm(&[(&b, None), (&a, None)])
        } else {
            asm(&[(&a, None), (&b, None)])
        }
    }));
    let Ok(both) = r else {
        println!("LP {tag} whole ASMPANIC");
        return;
    };
    println!(
        "LP {tag} whole D{depth:.2} recs {} census {}",
        recs(&both),
        guard(|| census(&both))
    );
    for (side, half) in ["split", "splitup"].into_iter().zip(
        catch_unwind(AssertUnwindSafe(|| cut_at(&both, at, n)))
            .unwrap_or([Err("PANIC".into()), Err("PANIC".into())]),
    ) {
        match half {
            Ok(b) => println!(
                "LP {tag} {side} OK D{depth:.2} recs {} census {}",
                recs(&b),
                guard(|| census(&b))
            ),
            Err(e) => println!("LP {tag} {side} {e} D{depth:.2}"),
        }
    }
}
#[test]
fn lp_face() {
    std::panic::set_hook(Box::new(|_| {}));
    let e = tol().eps();
    let up = |h: f64| (Point3::new(0.0, 0.0, 0.25 * h), Vec3::new(0.0, 0.0, 1.0));
    for h in [0.05, 0.5, 20.0] {
        for sw in [false, true] {
            for before in [0.0, 1.0] {
                let (at, n) = up(h);
                // the first's side stops at `f` and falls off by `t` per unit; the second leans in by `s` per unit
                for f in [0.02, 0.1] {
                    for t in [0.0, 12.0, 20.0, 40.0, 100.0, 1e6, 1e8] {
                        for s in [0.0, 5.0, 9.0, 12.0, 20.0, 40.0, 60.0, 110.0, 200.0, 1000.0] {
                            if t == 0.0 {
                                continue;
                            }
                            let depth = (s * f).max(s - t * (1.0 - f));
                            let tag =
                                format!("h{h} w{f} L{before} lean{s} kindbent{t} sw{}", sw as u8);
                            face_pose(
                                &tag,
                                depth,
                                || {
                                    (
                                        poly(
                                            &[
                                                (-0.5, -before),
                                                (0.0, -before),
                                                (0.0, f),
                                                (-t * e * (1.0 - f), 1.0),
                                                (-0.5, 1.0),
                                            ],
                                            h,
                                        ),
                                        poly(
                                            &[(0.0, 0.0), (0.5, 0.0), (0.5, 1.0), (-s * e, 1.0)],
                                            h,
                                        ),
                                    )
                                },
                                sw,
                                at,
                                n,
                            );
                            // the bend on the leaning one, over a flat side
                            let tag =
                                format!("h{h} w{f} L{before} lean{s} kindbow{t} sw{}", sw as u8);
                            face_pose(
                                &tag,
                                (s * f).max(s * f + t * (1.0 - f)),
                                || {
                                    (
                                        poly(
                                            &[
                                                (-0.5, -before),
                                                (0.0, -before),
                                                (0.0, 1.0),
                                                (-0.5, 1.0),
                                            ],
                                            h,
                                        ),
                                        poly(
                                            &[
                                                (0.0, 0.0),
                                                (0.5, 0.0),
                                                (0.5, 1.0),
                                                (-(s * f + t * (1.0 - f)) * e, 1.0),
                                                (-s * f * e, f),
                                            ],
                                            h,
                                        ),
                                    )
                                },
                                sw,
                                at,
                                n,
                            );
                        }
                    }
                }
                // a step square into the side
                for d in [12.0, 20.0, 50.0, 100.0, 1000.0] {
                    let tag = format!("h{h} w1 L{before} lean{d} kindstep sw{}", sw as u8);
                    face_pose(
                        &tag,
                        d,
                        || {
                            (
                                poly(
                                    &[(-0.5, -before), (0.0, -before), (0.0, 1.0), (-0.5, 1.0)],
                                    h,
                                ),
                                poly(
                                    &[
                                        (0.0, 0.0),
                                        (0.5, -0.5),
                                        (0.5, 0.8),
                                        (-d * e, 0.8),
                                        (-d * e, 0.0),
                                    ],
                                    h,
                                ),
                            )
                        },
                        sw,
                        at,
                        n,
                    );
                }
            }
        }
    }
    for r in [0.02, 1.0] {
        for turn in [0.0, 0.7, std::f64::consts::FRAC_PI_2] {
            for long in [0.5, 4.0, 40.0] {
                for sw in [false, true] {
                    for k in [
                        0.0, 0.3, 0.9, 1.5, 3.0, 5.0, 9.0, 12.0, 20.0, 50.0, 100.0, 1000.0, -0.9,
                        -5.0, -20.0,
                    ] {
                        let s = k * e / r;
                        let tag = format!("h{long} w{r} L{turn} lean{k} kinddisc sw{}", sw as u8);
                        face_pose(
                            &tag,
                            k,
                            || {
                                let lp = profile::circle(Point2::new(0.0, 0.0), r, tol()).unwrap();
                                let rod = finished(
                                    "rod",
                                    extruded(SketchPlane::xy(), vec![lp.into()], 1.0, tol()),
                                    tol(),
                                )
                                .moved_by(
                                    &topo::Isometry::Proper(
                                        RigidMotion::rotation(
                                            UnitVec3::along(Vec3::new(0.0, 0.0, 1.0)),
                                            turn,
                                        )
                                        .unwrap(),
                                    ),
                                    tol(),
                                )
                                .unwrap();
                                let w = 1.5 * r;
                                let o = ProfileLoop::polygon(
                                    [(0.0, 1.0), (w, 1.0 - s * w), (w, 2.0), (0.0, 2.0)]
                                        .iter()
                                        .map(|&(y, z)| Point2::new(y, z)),
                                );
                                let m =
                                    RigidMotion::translation(Vec3::new(-0.5 * long * r, 0.0, 0.0))
                                        .unwrap();
                                let wedge = finished(
                                    "wedge",
                                    extruded(
                                        SketchPlane::from_frame(
                                            m.compose(SketchPlane::<f64>::yz().frame()).unwrap(),
                                        ),
                                        vec![o],
                                        long * r,
                                        tol(),
                                    ),
                                    tol(),
                                );
                                (rod, wedge)
                            },
                            sw,
                            Point3::new(0.1 * r, 0.0, 0.0),
                            Vec3::new(1.0, 0.0, 0.0),
                        );
                    }
                }
            }
        }
    }
    panic!("printed");
}
