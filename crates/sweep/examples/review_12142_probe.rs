//! Probe of PR 12142: bodies whose walls run smoothly on across a rim, cut
//! and united again. One line per operation, so that two builds compare by
//! `diff`. Usage: `review_12142_probe <family>`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Point2, Point3, RigidMotion, Tol, UnitVec3, Vec2};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use sweep::test_support::{brick, finished, revolved_about_y};
use sweep::{ExtrudeSide, Extrusion, PathLeg, Revolution, RevolveAxis, extrude, path_sweep};
use topo::{AtRestBody, BooleanError, BooleanResult};
type Solid = AtRestBody<f64>;
type Out = Result<BooleanResult<f64>, BooleanError>;
fn tol() -> Tol {
    Tol::witness()
}
fn shift(x: f64, y: f64, z: f64) -> RigidMotion<f64> {
    RigidMotion::world_at(Point3::new(x, y, z)).unwrap()
}
fn turn(axis: UnitVec3<f64>, by: f64) -> RigidMotion<f64> {
    RigidMotion::rotation(axis, by).unwrap()
}
fn moved(b: &Solid, by: RigidMotion<f64>) -> Solid {
    b.clone()
        .moved_by(&topo::Isometry::Proper(by), tol())
        .unwrap()
}
fn vol(b: &Solid) -> f64 {
    let b = b.clone();
    std::panic::catch_unwind(move || topo::test_support::pinned_volume("v", &b, tol()).volume)
        .unwrap_or(f64::NAN)
}
/// A leg turning toward the unit direction `(c, s)` of the section's plane.
fn bend(toward: (f64, f64), ring: f64, angle: f64) -> PathLeg<f64> {
    PathLeg::Turn {
        axis: RevolveAxis {
            origin: Point2::new(ring * toward.0, ring * toward.1),
            dir: Vec2::new(-toward.1, toward.0),
        },
        angle,
    }
}
fn pipe(r: f64, bore: Option<f64>, split: f64, legs: &[PathLeg<f64>]) -> Solid {
    let ring = |r: f64, b: f64| {
        let at = |a: f64| Point2::new(r * a.cos(), r * a.sin());
        bulge_loop(vec![(at(split), b), (at(split + PI), b)])
    };
    let mut loops = vec![ring(r, 1.0)];
    loops.extend(bore.map(|b| ring(b, -1.0)));
    let s = Profile::new(SketchPlane::xy(), loops)
        .validate(tol())
        .unwrap();
    path_sweep(&s, legs, tol()).unwrap().body
}
/// `outline` in `(x, z)`, over `y0..y1`.
fn slab(outline: &[(f64, f64)], y0: f64, y1: f64) -> Solid {
    let o = outline
        .iter()
        .map(|&(x, z)| (Point2::new(x, z), 0.0))
        .collect();
    let at = shift(0.0, y1, 0.0)
        .compose(turn(UnitVec3::exact_x(), FRAC_PI_2))
        .unwrap();
    let p = Profile::new(SketchPlane::from_frame(at), vec![bulge_loop(o)])
        .validate(tol())
        .unwrap();
    let d = Extrusion::Distance {
        depth: y1 - y0,
        side: ExtrudeSide::Along,
        slide: None,
    };
    extrude(&p, d, tol()).unwrap().body
}
fn boxed(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Solid {
    finished("box", brick::<f64>(x, y, z, tol()), tol())
}
/// Prints an outcome, and hands on the body.
fn say(what: &str, got: Out, want: f64) -> Option<Solid> {
    match got {
        Ok(BooleanResult::Empty) => {
            let ok = if want.abs() < 1e-12 { "ok" } else { "WRONG" };
            println!("{what} | Empty {ok}");
            None
        }
        Ok(BooleanResult::Body(b)) => {
            let v = vol(&b.body);
            let t3 = topo::validate_geometric(&b.body, tol()).is_ok();
            let t3p = topo::validate_pseudomanifold(&b.body, b.contacts(), tol()).is_ok();
            let ok = if want.is_nan() {
                "?"
            } else if (v - want).abs() <= 1e-6 * want.abs().max(1e-9) + 30.0 * tol().eps() {
                "ok"
            } else {
                "WRONG"
            };
            println!(
                "{what} | Body solids={} faces={} v={v:.9} {ok} t3={t3} t3p={t3p}",
                b.body.solids().count(),
                b.body.faces().count()
            );
            Some(b.body)
        }
        Err(e) => {
            let s = format!("{e:?}");
            println!("{what} | ERR {}", &s[..s.len().min(150)]);
            None
        }
    }
}
/// Every operation of a body, a tool, and what they make.
fn chain(what: &str, body: &Solid, tool: &Solid, whole: f64) {
    let v = vol(body);
    if (v - whole).abs() > 1e-6 * whole {
        println!("{what} | fixture volume {v} against {whole}");
    }
    let cut = say(
        &format!("{what} cut"),
        topo::subtract(body, tool, tol()),
        f64::NAN,
    );
    let met = say(
        &format!("{what} met"),
        topo::intersect(body, tool, tol()),
        f64::NAN,
    );
    let (Some(cut), Some(met)) = (cut, met) else {
        return;
    };
    let (vc, vm) = (vol(&cut), vol(&met));
    if (vc + vm - whole).abs() > 1e-6 * whole {
        println!("{what} | WRONG parts {vc}+{vm} against {whole}");
    }
    say(
        &format!("{what} cut-met"),
        topo::subtract(&cut, &met, tol()),
        vc,
    );
    say(
        &format!("{what} met-cut"),
        topo::subtract(&met, &cut, tol()),
        vm,
    );
    say(
        &format!("{what} cut^met"),
        topo::intersect(&cut, &met, tol()),
        0.0,
    );
    for (o, a, b) in [("cm", &cut, &met), ("mc", &met, &cut)] {
        let what = format!("{what} {o}");
        let Some(one) = say(&format!("{what} cup"), topo::union(a, b, tol()), whole) else {
            continue;
        };
        let again = say(
            &format!("{what} cup-tool"),
            topo::subtract(&one, tool, tol()),
            vc,
        );
        say(
            &format!("{what} cup^tool"),
            topo::intersect(&one, tool, tol()),
            vm,
        );
        say(
            &format!("{what} cup-met"),
            topo::subtract(&one, &met, tol()),
            vc,
        );
        say(
            &format!("{what} cup+tool-back"),
            topo::union(&one, body, tol()),
            whole,
        );
        if let Some(again) = again {
            say(
                &format!("{what} twice"),
                topo::union(&again, &met, tol()),
                whole,
            );
        }
    }
}
struct Fam {
    name: String,
    body: Solid,
    whole: f64,
    /// Radius and height of the joint, its centre at `(0, 0, z)`.
    r: f64,
    z: f64,
    /// Reach of a tool.
    far: f64,
}
/// Revolved bodies, whose axis is turned from `y` to `z`.
fn turned_up(b: topo::Body<f64>) -> Solid {
    moved(
        &finished("rev", b, tol()),
        turn(UnitVec3::exact_x(), FRAC_PI_2),
    )
}
fn rev(name: &str, v: &[(f64, f64, f64)], r: f64, z: f64, whole: f64) -> Fam {
    let v = v.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect();
    Fam {
        name: name.into(),
        body: turned_up(revolved_about_y(v, Revolution::Full, tol())),
        whole,
        r,
        z,
        far: 20.0,
    }
}
/// Whether the run is of the family `name`.
fn asked(name: &str) -> bool {
    std::env::args().nth(2).is_none_or(|n| n == name)
}
fn cone(r0: f64, r1: f64, h: f64) -> f64 {
    PI * h * (r0 * r0 + r0 * r1 + r1 * r1) / 3.0
}
fn families() -> Vec<Fam> {
    let mut out = Vec::new();
    let mut tube = |name: &str,
                    r: f64,
                    bore: Option<f64>,
                    split,
                    line: f64,
                    bends: &[((f64, f64), f64, f64)]| {
        if !asked(name) {
            return;
        }
        let mut legs = Vec::new();
        if line > 0.0 {
            legs.push(PathLeg::Line { length: line });
        }
        legs.extend(bends.iter().map(|&(t, ring, a)| bend(t, ring, a)));
        let len = line + bends.iter().map(|b| b.1 * b.2).sum::<f64>();
        out.push(Fam {
            name: name.into(),
            body: pipe(r, bore, split, &legs),
            whole: PI * (r * r - bore.map_or(0.0, |b| b * b)) * len,
            r,
            z: line,
            far: 20.0,
        });
    };
    let x = (1.0, 0.0);
    tube("thin", 0.25, Some(0.2), 0.3, 1.0, &[(x, 1.0, 1.0)]);
    tube("foil", 0.25, Some(0.249), 0.0, 1.0, &[(x, 1.0, 1.0)]);
    tube("fat", 0.95, None, 0.3, 1.0, &[(x, 1.0, 1.0)]);
    tube("long", 0.05, None, 0.7, 1.0, &[(x, 3.0, 0.5)]);
    tube(
        "quarter",
        0.25,
        None,
        FRAC_PI_2,
        1.0,
        &[(x, 1.0, FRAC_PI_2)],
    );
    tube("curl", 0.25, None, 0.3, 1.0, &[(x, 1.0, 4.5)]);
    tube(
        "line-s",
        0.25,
        None,
        0.3,
        1.0,
        &[(x, 1.0, 0.7), ((-1.0, 0.0), 1.0, 0.7)],
    );
    tube(
        "line-twist",
        0.25,
        None,
        0.3,
        1.0,
        &[(x, 1.0, 0.7), ((0.0, 1.0), 1.0, 0.7)],
    );
    let a = 0.4_f64; // the cone's half angle
    let (c, s) = (a.cos(), a.sin());
    let h = 1.0;
    let r0 = c + h * a.tan();
    let cap = 1.0 - s;
    if asked("cone-ball") {
        out.push(rev(
            "cone-ball",
            &[
                (0.0, s - h, 0.0),
                (r0, s - h, 0.0),
                (c, s, ((FRAC_PI_2 - a) / 4.0).tan()),
                (0.0, 1.0, 0.0),
            ],
            c,
            s,
            cone(r0, c, h) + PI * cap * cap * (3.0 - cap) / 3.0,
        ));
    }
    let q = 0.3; // a rounded rim
    if asked("rounded") {
        out.push(rev(
            "rounded",
            &[
                (0.0, -1.0, 0.0),
                (1.0, -1.0, 0.0),
                (1.0, 0.0, (PI / 8.0).tan()),
                (1.0 - q, q, 0.0),
                (0.0, q, 0.0),
            ],
            1.0,
            0.0,
            PI + PI * (1.0 - q).powi(2) * q
                + 2.0 * PI * PI * q * q / 4.0 * (1.0 - q + 4.0 * q / (3.0 * PI)),
        ));
    }
    // A cylinder running into a flare, a joint concave on one side.
    if asked("flare") {
        out.push(rev(
            "flare",
            &[
                (0.0, -1.0, 0.0),
                (1.0, -1.0, 0.0),
                (1.0, 0.0, -(PI / 8.0).tan()),
                (1.0 + q, q, 0.0),
                (1.0 + q, 1.0, 0.0),
                (0.0, 1.0, 0.0),
            ],
            1.0,
            0.0,
            PI + PI * (1.0 + q).powi(2)
                - 2.0 * PI * PI * q * q / 4.0 * (1.0 + q - 4.0 * q / (3.0 * PI))
                - PI * ((1.0 + q).powi(2) - (1.0 + q).powi(2)),
        ));
    }
    // Two balls' worth: a torus tyre running into a ball.
    if asked("rod-ball") {
        out.push(rev(
            "rod-ball",
            &[
                (0.0, -1.0, 0.0),
                (1.0, -1.0, 0.0),
                (1.0, 0.0, (PI / 8.0).tan()),
                (0.0, 1.0, 0.0),
            ],
            1.0,
            0.0,
            PI + 2.0 / 3.0 * PI,
        ));
    }
    out
}
fn tools(f: &Fam) -> Vec<(String, Solid)> {
    let (r, z, far) = (f.r, f.z, f.far);
    let full = [(-far, -far), (far, -far), (far, far), (-far, far)];
    let mut out = Vec::new();
    for y in [0.4, -0.7, 0.0, 0.97] {
        out.push((format!("y>{y}"), slab(&full, y * r, far)));
    }
    let round = |t: f64| turn(UnitVec3::exact_z(), t);
    if f.name.contains("ball") || f.name == "rounded" || f.name == "flare" {
        for t in [0.5, 2.0] {
            out.push((
                format!("y>.3@{t}"),
                moved(&slab(&full, 0.3 * r, far), round(t)),
            ));
        }
        // Notches whose far plane is square to the axis, past the joint.
        for (w, up) in [(0.2, 0.1), (0.5, 0.0), (-0.3, 0.02)] {
            let o = [
                (-far, z - 0.3),
                (far, z - 0.3),
                (far, z + up * r),
                (-far, z + up * r),
            ];
            out.push((format!("notch{w}/{up}"), slab(&o, w * r, far)));
            out.push((
                format!("notch{w}/{up}@1"),
                moved(&slab(&o, w * r, far), round(1.0)),
            ));
        }
    } else {
        // Notches whose far plane goes through the bend's axis at `x = ring`.
        let ring = if f.name == "long" { 3.0 } else { 1.0 };
        for (w, lean) in [(0.2, 0.1), (0.5, 0.0), (-0.3, 0.02), (0.9, 0.05)] {
            let tip = |x: f64| z + (ring - x) * f64::tan(lean);
            let (a, b) = (-2.0 * r, (2.0 * r).min(0.99 * ring));
            let o = [(a, z - 0.3), (b, z - 0.3), (b, tip(b)), (a, tip(a))];
            out.push((format!("notch{w}/{lean}"), slab(&o, w * r, far)));
        }
        // Between two planes along the pipe.
        out.push(("mid".into(), slab(&full, -0.2 * r, 0.35 * r)));
    }
    out
}
fn elbow() -> Solid {
    pipe(
        0.25,
        None,
        0.3,
        &[PathLeg::Line { length: 1.0 }, bend((1.0, 0.0), 1.0, 1.0)],
    )
}
fn doors(a: &Solid, b: &Solid) -> String {
    let mut n = std::collections::BTreeMap::new();
    for (k, d) in topo::boolean::rim_door(a, b, tol()) {
        *n.entry(format!("{k:?}:{d:?}")).or_insert(0) += 1;
    }
    format!("{n:?}")
}
/// The two parts cut by planes `k` eps apart: their arcs of the joint overlap
/// by that, abut, or stand apart.
fn overlap() {
    let far = 20.0;
    let full = [(-far, -far), (far, -far), (far, far), (-far, far)];
    let e = tol().eps();
    let rod = rev(
        "rod",
        &[
            (0.0, -1.0, 0.0),
            (1.0, -1.0, 0.0),
            (1.0, 0.0, (PI / 8.0).tan()),
            (0.0, 1.0, 0.0),
        ],
        1.0,
        0.0,
        5.0 / 3.0 * PI,
    );
    for (name, body, r, whole) in [
        ("elbow", elbow(), 0.25, PI * 0.0625 * 2.0),
        ("rod", rod.body, 1.0, rod.whole),
    ] {
        for y in [0.4, 0.0] {
            for k in [
                -20.0, -12.0, -8.0, -5.0, -2.0, -1.0, -0.5, 0.0, 0.3, 0.7, 1.0, 1.5, 2.0, 3.0, 5.0,
                8.0, 10.0, 12.0, 15.0, 20.0,
            ] {
                let met = topo::intersect(&body, &slab(&full, y * r, far), tol());
                let cut = topo::subtract(&body, &slab(&full, y * r + k * e, far), tol());
                let (Ok(BooleanResult::Body(met)), Ok(BooleanResult::Body(cut))) = (met, cut)
                else {
                    println!("{name} y>{y} k={k} | parts refuse");
                    continue;
                };
                println!("{name} y>{y} k={k} doors {}", doors(&cut.body, &met.body));
                let want = if k < 0.0 {
                    whole + k * e * 2.0 * r
                } else {
                    whole
                };
                say(
                    &format!("{name} y>{y} k={k} cm"),
                    topo::union(&cut.body, &met.body, tol()),
                    want,
                );
                say(
                    &format!("{name} y>{y} k={k} mc"),
                    topo::union(&met.body, &cut.body, tol()),
                    want,
                );
            }
        }
    }
}
/// A part moved off its place by `k` eps.
fn shifted() {
    let far = 20.0;
    let full = [(-far, -far), (far, -far), (far, far), (-far, far)];
    let e = tol().eps();
    let body = elbow();
    let tool = slab(&full, 0.1, far);
    let cut = say("cut", topo::subtract(&body, &tool, tol()), f64::NAN).unwrap();
    let met = say("met", topo::intersect(&body, &tool, tol()), f64::NAN).unwrap();
    let d = 0.5_f64.sqrt();
    for k in [0.1, 0.5, 0.9, 1.0, 1.5, 3.0, 9.0, 11.0, 20.0, 100.0] {
        for (x, y, z) in [
            (1.0, 0.0, 0.0),
            (-1.0, 0.0, 0.0),
            (0.0, 1.0, 0.0),
            (0.0, -1.0, 0.0),
            (0.0, 0.0, 1.0),
            (0.0, 0.0, -1.0),
            (d, d, 0.0),
            (-d, -d, 0.0),
            (0.0, d, -d),
        ] {
            let m = moved(&met, shift(k * e * x, k * e * y, k * e * z));
            let what = format!("k={k} ({x:.1},{y:.1},{z:.1})");
            say(
                &format!("{what} cm"),
                topo::union(&cut, &m, tol()),
                f64::NAN,
            );
            say(
                &format!("{what} mc"),
                topo::union(&m, &cut, tol()),
                f64::NAN,
            );
        }
    }
}
/// Bends that come back on their own straight, the two sharing points of the
/// joint, or none of it.
fn curls() {
    for (r, ring, angle) in [
        (0.8, 2.0, 5.6),
        (0.8, 2.0, 5.3),
        (0.8, 2.0, 5.0),
        (0.8, 2.0, 4.6),
        (0.3, 1.0, 5.6),
        (0.3, 1.0, 5.3),
        (0.6, 0.7, 5.9),
    ] {
        for split in [0.4, 1.3, 2.3] {
            let straight = moved(
                &pipe(r, None, split, &[PathLeg::Line { length: 4.0 }]),
                shift(0.0, 0.0, -4.0),
            );
            let bent = pipe(r, None, split, &[bend((1.0, 0.0), ring, angle)]);
            let sum = vol(&straight) + vol(&bent);
            for (y, h) in [
                (0.2, 0.4),
                (0.0, 0.1),
                (-0.5, 0.05),
                (0.7, 0.05),
                (0.2, 0.01),
            ] {
                let y = y * r;
                let what = format!("curl r{r} R{ring} a{angle} s{split} y{y:.2} h{h}");
                let w = 1.5 * r;
                let s1 = topo::subtract(&straight, &boxed((-w, w), (y, 4.0), (-h, 2.0)), tol());
                let b1 = topo::subtract(
                    &bent,
                    &boxed((-w, w.min(0.9 * ring)), (-4.0, y), (-2.0, h)),
                    tol(),
                );
                let (Ok(BooleanResult::Body(s1)), Ok(BooleanResult::Body(b1))) = (s1, b1) else {
                    println!("{what} | parts refuse");
                    continue;
                };
                let apart = vol(&s1.body) + vol(&b1.body);
                println!(
                    "{what} apart={apart:.6} sum={sum:.6} doors {}",
                    doors(&s1.body, &b1.body)
                );
                say(
                    &format!("{what} sb"),
                    topo::union(&s1.body, &b1.body, tol()),
                    f64::NAN,
                );
                say(
                    &format!("{what} bs"),
                    topo::union(&b1.body, &s1.body, tol()),
                    f64::NAN,
                );
                say(
                    &format!("{what} s^b"),
                    topo::intersect(&s1.body, &b1.body, tol()),
                    f64::NAN,
                );
                say(
                    &format!("{what} s-b"),
                    topo::subtract(&s1.body, &b1.body, tol()),
                    f64::NAN,
                );
            }
        }
    }
}
/// Planes that lean across the joint, one set of them through a tangent of
/// the joint's circle.
fn tilted() {
    for f in families() {
        if !f.name.contains("ball") {
            continue;
        }
        let full = [(-20.0, -20.0), (20.0, -20.0), (20.0, 20.0), (-20.0, 20.0)];
        for lean in [0.3, -0.3, 0.8, -0.8] {
            for off in [1.0, 1.0 + 3.0 * tol().eps(), 0.999, 0.9, 0.5, -0.4] {
                let tool = moved(&slab(&full, 0.0, 20.0), turn(UnitVec3::exact_x(), lean));
                let tool = moved(&tool, shift(0.0, off * f.r, f.z));
                chain(
                    &format!("{} lean{lean} off{off}", f.name),
                    &f.body,
                    &tool,
                    f.whole,
                );
            }
        }
    }
}
/// A round body in sectors about its axis, united in every rotation of their
/// order: several pairs share a point of the joint, and the rest none of it.
fn sectors() {
    for f in families() {
        if f.z == 1.0 {
            continue;
        }
        for n in [3_u32, 4, 5] {
            let step = 2.0 * PI / f64::from(n);
            let parts: Vec<Option<Solid>> = (0..n)
                .map(|i| {
                    let at = |a: f64| (Point2::new(30.0 * a.cos(), 30.0 * a.sin()), 0.0);
                    let a = 0.2 + step * f64::from(i);
                    let o = vec![(Point2::new(0.0, 0.0), 0.0), at(a), at(a + step)];
                    let plane = SketchPlane::from_frame(shift(0.0, 0.0, -20.0));
                    let p = Profile::new(plane, vec![bulge_loop(o)])
                        .validate(tol())
                        .unwrap();
                    let d = Extrusion::Distance {
                        depth: 40.0,
                        side: ExtrudeSide::Along,
                        slide: None,
                    };
                    let tool = extrude(&p, d, tol()).unwrap().body;
                    let what = format!("{} sector {i}/{n}", f.name);
                    say(
                        &what,
                        topo::intersect(&f.body, &tool, tol()),
                        f.whole / f64::from(n),
                    )
                })
                .collect();
            for order in [
                [0, 1, 2, 3, 4],
                [0, 2, 1, 3, 4],
                [2, 0, 3, 1, 4],
                [4, 3, 2, 1, 0],
                [1, 3, 0, 2, 4],
            ] {
                let order: Vec<usize> = order.into_iter().filter(|&i| i < n as usize).collect();
                let mut one = parts[order[0]].clone();
                for (k, &i) in order.iter().enumerate().skip(1) {
                    let (Some(a), Some(b)) = (&one, &parts[i]) else {
                        break;
                    };
                    #[allow(clippy::cast_precision_loss)]
                    let want = f.whole * (k + 1) as f64 / f64::from(n);
                    let what = format!("{} {n} sectors {order:?} step {k}", f.name);
                    one = say(&what, topo::union(a, b, tol()), want);
                }
            }
        }
    }
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    std::panic::set_hook(Box::new(|why| println!("panic {why}")));
    let run = |what: &str, f: &dyn Fn()| {
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).is_err() {
            println!("{what} | PANIC");
        }
    };
    match args.get(1).map_or("", String::as_str) {
        "overlap" => run("overlap", &overlap),
        "tilted" => run("tilted", &tilted),
        "sectors" => run("sectors", &sectors),
        "shifted" => run("shifted", &shifted),
        "curls" => run("curls", &curls),
        "families" => {
            for f in families() {
                if args.get(2).is_some_and(|n| *n != f.name) {
                    continue;
                }
                for (t, tool) in tools(&f) {
                    let what = format!("{} {t}", f.name);
                    run(&what, &|| chain(&what, &f.body, &tool, f.whole));
                }
            }
        }
        other => println!("no family {other:?}"),
    }
}
