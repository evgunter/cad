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
thread_local! { static FLIP: std::cell::Cell<[bool; 2]> = const { std::cell::Cell::new([false; 2]) }; }
fn flips() -> [bool; 2] {
    FLIP.with(|f| f.get())
}
fn fs() -> &'static str {
    match flips() {
        [false, false] => "",
        [true, false] => "f10",
        [false, true] => "f01",
        [true, true] => "f11",
    }
}
/// [`poly`], its upright edges run down where `down`.
fn polyf(p: &[(f64, f64)], h: f64, down: bool) -> A {
    if !down {
        return poly(p, h);
    }
    let mut q: Vec<_> = p.iter().map(|&(x, y)| Point2::new(x, -y)).collect();
    q.reverse();
    let m = RigidMotion::rotation(
        UnitVec3::along(Vec3::new(1.0, 0.0, 0.0)),
        std::f64::consts::PI,
    )
    .unwrap()
    .translated(Vec3::new(0.0, 0.0, h))
    .unwrap();
    let plane = SketchPlane::from_frame(m.compose(SketchPlane::<f64>::xy().frame()).unwrap());
    finished(
        "p",
        extruded(plane, vec![ProfileLoop::polygon(q)], h, tol()),
        tol(),
    )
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
    let [fa, fb] = flips();
    let a = polyf(
        &[(1.5, f), (1.0, f), (1.0, n - long), (1.5, n - long)],
        h,
        fa,
    );
    let both;
    let b;
    let m;
    if kind == 0 {
        b = polyf(&[(1.5 - lean, f), (1.5, n), (2.0, n), (2.0, f)], h, fb);
        m = None;
    } else {
        b = polyf(&[(0.0, f), (0.0, n), (0.5, n), (0.5, f)], h, fb);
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
    let tag = format!(
        "h{h} w{wide} L{long} lean{k} kind{kind} sw{}{}",
        sw as u8,
        fs()
    );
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
    if flips()[(out > 0.0) as usize] {
        let mut q: Vec<_> = side.iter().map(|&(y, z)| Point2::new(-y, z)).collect();
        q.reverse();
        let z = UnitVec3::along(Vec3::new(0.0, 0.0, 1.0));
        let turned = |a: f64, x: f64| {
            RigidMotion::rotation(z, a)
                .unwrap()
                .translated(Vec3::new(x, 0.0, 0.0))
                .unwrap()
        };
        let half = std::f64::consts::PI;
        let m = if out < 0.0 {
            turned(half, 0.0)
        } else {
            turned(slope.atan(), 0.0)
                .compose(turned(half, 0.5))
                .unwrap()
        };
        let yz = SketchPlane::<f64>::yz().frame();
        let plane = SketchPlane::from_frame(m.compose(yz).unwrap());
        return finished(
            "slab",
            extruded(plane, vec![ProfileLoop::polygon(q)], 0.5, tol()),
            tol(),
        );
    }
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
fn ell_all() {
    std::panic::set_hook(Box::new(|_| {}));
    let e = tol().eps();
    let n = 0.5;
    for shape in ["both", "opp", "gal", "one", "flare", "nw", "wn"] {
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
                                "nw" => (rect(-before, n, 0.0, h), rect(0.0, w, 0.0, h)),
                                "wn" => (rect(-before, w, 0.0, h), rect(0.0, n, 0.0, h)),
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
                            let tag = format!(
                                "h{h} w{w} L{before} lean{k} kind{shape} sw{}{}",
                                sw as u8,
                                fs()
                            );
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
macro_rules! flipped {
    ($($name:ident $f:expr, $body:expr;)*) => { $(#[test] fn $name() { FLIP.with(|x| x.set($f)); $body })* };
}
flipped! {
    lp_sweep_00 [false, false], sweep(false);
    lp_sweep_10 [true, false], sweep(false);
    lp_sweep_01 [false, true], sweep(false);
    lp_sweep_11 [true, true], sweep(false);
    lp_tools_00 [false, false], sweep(true);
    lp_ell_00 [false, false], ell_all();
    lp_ell_10 [true, false], ell_all();
    lp_ell_01 [false, true], ell_all();
    lp_ell_11 [true, true], ell_all();
    lp_strip_00 [false, false], strips();
    lp_strip_10 [true, false], strips();
    lp_strip_01 [false, true], strips();
    lp_strip_11 [true, true], strips();
    lp_slit_00 [false, false], slits();
    lp_slit_10 [true, false], slits();
    lp_slit_01 [false, true], slits();
    lp_slit_11 [true, true], slits();
}
/// Two blocks whose sides on `x = 0` are each strips of one plane that meet at the seam.
fn strips() {
    std::panic::set_hook(Box::new(|_| {}));
    let e = tol().eps();
    let [fa, fb] = flips();
    for h in [0.5, 2.0, 20.0] {
        for (c, l) in [
            (0.02, 2.0),
            (0.02, 0.5),
            (0.1, 2.0),
            (0.5, 0.5),
            (0.02, 20.0),
        ] {
            // which of the two sides are split at the seam; one that is not ends there
            for (split_a, split_b) in [(true, true), (true, false), (false, true)] {
                for (la, lb) in [(l, l), (l, 0.3 * l), (0.3 * l, l)] {
                    for k in [
                        0.0, 0.3, 0.9, 1.5, 3.0, 9.0, 12.0, 40.0, 90.0, 1000.0, -0.9, -12.0, -90.0,
                        -1000.0,
                    ] {
                        for sw in [false, true] {
                            let (la, lb): (f64, f64) = (la, lb);
                            let run = la.min(lb);
                            // `k` where both long strips have run
                            let s = k * e / run;
                            let ca: f64 = if split_a { c } else { 0.0 };
                            let cb: f64 = if split_b { c } else { 0.0 };
                            let mut a = vec![(-0.5, -ca), (0.0, -ca)];
                            if split_a {
                                a.push((0.0, 0.0));
                            }
                            a.extend([(0.0, la), (-0.5, la)]);
                            let mut b = vec![(s * cb, -cb), (0.5, -cb), (0.5, lb), (-s * lb, lb)];
                            if split_b {
                                b.push((0.0, 0.0));
                            }
                            let depth = if k >= 0.0 { k } else { -k * ca.min(cb) / run };
                            let tag = format!(
                                "h{h} w{c}-{la}-{lb} L{}{} lean{k} kindstrip sw{}{}",
                                split_a as u8,
                                split_b as u8,
                                sw as u8,
                                fs()
                            );
                            face_pose(
                                &tag,
                                depth,
                                || (polyf(&a, h, fa), polyf(&b, h, fb)),
                                sw,
                                Point3::new(0.0, 0.0, 0.25 * h),
                                Vec3::new(0.0, 0.0, 1.0),
                            );
                        }
                    }
                }
            }
        }
    }
    panic!("printed");
}

/// A block with a slit that ends at the seam, and a needle whose point is there.
fn slits() {
    std::panic::set_hook(Box::new(|_| {}));
    let e = tol().eps();
    let [fa, fb] = flips();
    let h = 0.5;
    for (c, l, cb, lb) in [
        (1.0, 1.0, 1.0, 1.0),
        (0.02, 1.0, 0.02, 1.0),
        (0.02, 1.0, 1.0, 1.0),
        (1.0, 1.0, 0.02, 1.0),
        (0.02, 1.0, 1.0, 0.02),
        (1.0, 0.3, 0.3, 1.0),
    ] {
        let (c, l, cb, lb): (f64, f64, f64, f64) = (c, l, cb, lb);
        for open in [12.0, 40.0, 200.0, 2000.0, 1e7] {
            for g1 in [0.0, 0.9, 12.0, 90.0, -12.0, -90.0, -1000.0] {
                for g2 in [0.0, 0.9, 12.0, 90.0, 1000.0, -0.9, -12.0, -90.0] {
                    // slopes, in zeros per unit
                    let (lo, up) = (-0.5 * open, 0.5 * open);
                    let (blo, bup) = (lo + g1, up + g2);
                    if bup - blo < 3.0 {
                        continue;
                    }
                    let top = |x: f64| {
                        if x <= cb {
                            bup * x
                        } else {
                            bup * cb + (blo * lb - bup * cb) * (x - cb) / (lb - cb)
                        }
                    };
                    let bot = |x: f64| {
                        if x <= lb {
                            blo * x
                        } else {
                            blo * lb + (bup * cb - blo * lb) * (x - lb) / (cb - lb)
                        }
                    };
                    let far = cb.max(lb);
                    let mut depth = 0.0_f64;
                    for i in 0..=400 {
                        let x = far * f64::from(i) / 400.0;
                        for x in [x, c.min(far), l.min(far), cb.min(far), lb.min(far)] {
                            let (t, b) = (top(x), bot(x));
                            if x <= c {
                                depth = depth.max(t - b.max(up * x));
                            }
                            if x <= l {
                                depth = depth.max(t.min(lo * x) - b);
                            }
                        }
                    }
                    for sw in [false, true] {
                        let a = [
                            (-1.0, -1.0),
                            (l, -1.0),
                            (l, lo * e * l),
                            (0.0, 0.0),
                            (c, up * e * c),
                            (c, 1.0),
                            (-1.0, 1.0),
                        ];
                        let b = [(0.0, 0.0), (lb, blo * e * lb), (cb, bup * e * cb)];
                        let tag = format!(
                            "h{h} w{c}-{l}-{cb}-{lb} L{open} lean{g1}/{g2} kindslit sw{}{}",
                            sw as u8,
                            fs()
                        );
                        face_pose(
                            &tag,
                            depth,
                            || (polyf(&a, h, fa), polyf(&b, h, fb)),
                            sw,
                            Point3::new(0.0, 0.0, 0.25 * h),
                            Vec3::new(0.0, 0.0, 1.0),
                        );
                    }
                }
            }
        }
    }
    panic!("printed");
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
    FLIP.with(|x| x.set([false; 2]));
    std::panic::set_hook(Box::new(|_| {}));
    let e = tol().eps();
    let up = |h: f64| (Point3::new(0.0, 0.0, 0.25 * h), Vec3::new(0.0, 0.0, 1.0));
    for h in [0.05, 0.5, 20.0] {
        for sw in [false, true] {
            for before in [0.0, 1.0] {
                let (at, n) = up(h);
                // the first's side stops at `f` and falls off by `t` per unit; the second leans in by `s` per unit
                for f in [0.02_f64, 0.1] {
                    for t in [0.0, 12.0, 20.0, 40.0, 100.0, 1e6, 1e8] {
                        for s in [
                            0.0_f64, 5.0, 9.0, 12.0, 20.0, 40.0, 60.0, 110.0, 200.0, 1000.0,
                        ] {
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
