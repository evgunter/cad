//! **Hunt for valid bodies the rest ask refuses**: everyday bodies made by
//! booleans, sweeps, lofts, shells and blends, each asked
//! `topo::clearance::embedded` whole at `f64`. One body, one size and
//! some poses a run, each pose capped, `PROBE_MUT=rest_off` without the ask:
//! `rest_ask_hunt <family> <size> <pose,pose..> [cap s]`; `rest_ask_hunt list`
//! names the families.
#![allow(clippy::all, clippy::pedantic)]
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom_core::{Band, Point2, Point3, RigidMotion, Tol, Vec3};
use profile::ProfileLoop;
use sweep::test_support::{extruded, revolved_about_y, sketch_at, tube_frame};
use sweep::{PathLeg, Revolution, RevolveAxis, TubeWindow, tube_along_arc, tube_along_arc_hollow};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use topo::{AtRestBody, Body};

type B = Body<f64>;
type V = Vec<(Point2<f64>, f64)>;
fn tol() -> Tol {
    Tol::witness()
}
fn b(pts: &[(f64, f64, f64)]) -> V {
    pts.iter().map(|&(x, y, k)| (Point2::new(x, y), k)).collect()
}
fn circle(x: f64, y: f64, r: f64, ccw: bool) -> V {
    let k = if ccw { 1.0 } else { -1.0 };
    b(&[(x + r, y, k), (x - r, y, k)])
}
/// A profile extruded from `z0` up by `h`.
fn ex(loops: Vec<V>, z0: f64, h: f64) -> B {
    let l = loops.into_iter().map(profile::test_support::bulge_loop).collect();
    extruded(sketch_at(z0), l, h, tol())
}
fn boxed(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> B {
    let v = b(&[(x.0, y.0, 0.), (x.1, y.0, 0.), (x.1, y.1, 0.), (x.0, y.1, 0.)]);
    ex(vec![v], z.0, z.1 - z.0)
}
/// A rod about z, |z| ≤ h.
fn rod(r: f64, h: f64) -> B {
    ex(vec![circle(0., 0., r, true)], -h, 2.0 * h)
}
fn rev(v: &[(f64, f64, f64)]) -> B {
    revolved_about_y(b(v), Revolution::Full, tol())
}
fn ball(r: f64) -> B {
    rev(&[(0., -r, 1.0), (0., r, 0.)])
}
/// A cone about z, radius `r0` at the foot z = 0, `r1` at z = h.
fn cone(r0: f64, r1: f64, h: f64) -> B {
    let c = if r1 == 0.0 {
        rev(&[(0., 0., 0.), (r0, 0., 0.), (0., h, 0.)])
    } else {
        rev(&[(0., 0., 0.), (r0, 0., 0.), (r1, h, 0.), (0., h, 0.)])
    };
    mv(c, Vec3::unit_x(), FRAC_PI_2, [0., 0., 0.])
}
fn donut(big: f64, r: f64) -> B {
    let d = rev(&[(big + r, 0., 1.0), (big - r, 0., 1.0)]);
    mv(d, Vec3::unit_x(), FRAC_PI_2, [0., 0., 0.])
}
/// The donut of `torus_doors_join`: parted along its top and bottom circles
/// into an inner and an outer half, where [`donut`] is parted along its
/// equators.
fn donut_io(big: f64, r: f64) -> B {
    let d = rev(&[(big, -r, 1.0), (big, r, 1.0)]);
    mv(d, Vec3::unit_x(), FRAC_PI_2, [0., 0., 0.])
}
fn mv(a: B, axis: Vec3<f64>, by: f64, s: [f64; 3]) -> B {
    let m = RigidMotion::rotation_about_normalized_axis(Point3::new(0., 0., 0.), axis, by)
        .and_then(|m| m.translated(Vec3::new(s[0], s[1], s[2])))
        .unwrap();
    topo::transform_rigid(&a, &m).unwrap()
}
fn at(a: B, s: [f64; 3]) -> B {
    mv(a, Vec3::unit_z(), 0.0, s)
}
/// A rod along x / y / slanted from z by `a` about x.
fn along_x(a: B) -> B {
    mv(a, Vec3::unit_y(), FRAC_PI_2, [0., 0., 0.])
}
fn along_y(a: B) -> B {
    mv(a, Vec3::unit_x(), FRAC_PI_2, [0., 0., 0.])
}
fn slant(a: B, by: f64) -> B {
    mv(a, Vec3::unit_x(), by, [0., 0., 0.])
}
fn fin(body: B) -> AtRestBody<f64> {
    topo::finish(topo::Built::of(body), tol()).unwrap_or_else(|e| panic!("finish: {e:?}"))
}
fn op(o: char, a: B, c: B) -> B {
    let (a, c) = (fin(a), fin(c));
    let r = match o {
        '+' => topo::union(&a, &c, tol()),
        '-' => topo::subtract(&a, &c, tol()),
        _ => topo::intersect(&a, &c, tol()),
    };
    r.unwrap_or_else(|e| panic!("boolean {o}: {e:?}")).body().expect("not empty").body.clone().into_body()
}
fn elbow(sec: f64, big: f64, t: f64, hollow: Option<f64>) -> B {
    let f = tube_frame(Point3::new(0., 0., 0.), Vec3::unit_y(), Vec3::unit_x(), tol());
    let w = TubeWindow::Arc { t0: 0.0, t1: t };
    match hollow {
        None => tube_along_arc::<f64>(f, big, w, sec, tol()).unwrap().body.into_body(),
        Some(i) => tube_along_arc_hollow::<f64>(f, big, w, sec, i, tol()).unwrap().body.into_body(),
    }
}
fn sq(h: f64) -> V {
    b(&[(-h, -h, 0.), (h, -h, 0.), (h, h, 0.), (-h, h, 0.)])
}
/// The circle of radius `r` as four quarter arcs, starting where `sq` does.
fn quarters(r: f64) -> V {
    let q = (PI / 8.0).tan();
    let c = r * 0.5f64.sqrt();
    b(&[(-c, -c, q), (c, -c, q), (c, c, q), (-c, c, q)])
}
fn turned2(v: V, a: f64) -> V {
    let (s, c) = a.sin_cos();
    v.into_iter().map(|(p, k)| (Point2::new(c * p.x - s * p.y, s * p.x + c * p.y), k)).collect()
}
fn loft(secs: Vec<(V, f64)>, deg: usize) -> B {
    let zs: Vec<f64> = secs.iter().map(|s| s.1).collect();
    let sections: Vec<Vec<ProfileLoop<f64>>> =
        secs.into_iter().map(|s| vec![profile::test_support::bulge_loop(s.0)]).collect();
    sweep::loft_body::<f64>(&sections, &sweep::test_support::stacked_at(&zs), deg, tol())
        .unwrap_or_else(|e| panic!("loft: {e:?}"))
        .body
        .into_body()
}
fn shelled(a: B, t: f64, open_top: bool) -> B {
    let a = fin(a);
    // The planar face farthest up z, where one is opened.
    let mut open = vec![];
    if open_top {
        let mut best = (f64::NEG_INFINITY, None);
        for (k, _) in a.faces() {
            let vs = face_points(&a, k);
            if vs.is_empty() {
                continue;
            }
            let lo = vs.iter().map(|p| p.z).fold(f64::INFINITY, f64::min);
            if lo > best.0 {
                best = (lo, Some(k));
            }
        }
        open.extend(best.1);
    }
    topo::shell_open(&a, t, &open, tol()).unwrap_or_else(|e| panic!("shell: {e:?}")).body.into_body()
}
fn face_points(a: &B, k: topo::FaceKey) -> Vec<Point3<f64>> {
    let mut out = vec![];
    for (e, _) in a.edges() {
        if topo::edge_faces(a, e).contains(&k) {
            out.extend(edge_ends(a, e));
        }
    }
    out
}
fn edge_ends(a: &B, e: topo::EdgeKey) -> Vec<Point3<f64>> {
    let c = a.edge(e).and_then(topo::EdgeView::certified).unwrap();
    let s = c.restated_spec();
    let m = 0.5 * (s.param_start + s.param_end);
    [s.param_start, m, s.param_end].iter().map(|&t| s.carrier.eval(t)).collect()
}
/// Blends the edges whose sampled points all satisfy `pick`.
fn blend(a: B, fillet: bool, r: f64, pick: impl Fn(&Point3<f64>) -> bool) -> B {
    let a = fin(a);
    let es: Vec<_> =
        a.edges().map(|(e, _)| e).filter(|&e| edge_ends(&a, e).iter().all(|p| pick(p))).collect();
    assert!(!es.is_empty(), "no edge picked");
    if fillet {
        sweep::fillet::fillet_edges(&a, &es, r, tol()).unwrap_or_else(|e| panic!("fillet: {e:?}")).body.into_body()
    } else {
        sweep::chamfer::chamfer_edges(&a, &es, r, tol()).unwrap_or_else(|e| panic!("chamfer: {e:?}")).body.into_body()
    }
}
fn path(profile_: V, legs: &[PathLeg<f64>]) -> B {
    let p = profile::Profile::new(sketch_at(0.0), vec![profile::test_support::bulge_loop(profile_).into()])
        .validate(tol())
        .unwrap();
    sweep::path_sweep(&p, legs, tol()).unwrap_or_else(|e| panic!("path: {e:?}")).body.into_body()
}

type Fam = (String, Box<dyn Fn(f64) -> B>);
fn families() -> Vec<Fam> {
    let mut v: Vec<Fam> = vec![];
    let mut add = |n: String, f: Box<dyn Fn(f64) -> B>| v.push((n, f));
    macro_rules! fam { ($n:expr, $f:expr) => { add($n.to_string(), Box::new($f)) }; }

    // Class 2: a rod's cross hole, its radius a share of the rod's.
    for s in [0.1, 0.4, 0.8] {
        fam!(format!("crossbore{s}"), move |z| op('-', rod(0.5 * z, z), along_y(rod(0.5 * s * z, z))));
    }
    // Class 1: the donut R = 1, r = 1/4 (the torus of `torus_doors_join` at
    // half size), by a rod parallel to its axis or square to it.
    for o in ['+', '-', '&'] {
        for (n, x, y, rc) in [
            ("shadow", 1.0, 0.0, 0.1), ("shadow-thin", 1.0, 0.0, 0.025), ("shadow-wide", 1.0, 0.0, 0.2),
            ("offline", 0.95, 0.25, 0.1), ("across", 1.0, 0.0, 0.35), ("inner", 0.75, 0.0, 0.1),
            ("outer", 1.25, 0.0, 0.1), ("side", 1.1, 0.0, 0.1), ("side2", 0.9, 0.0, 0.05),
        ] {
            fam!(format!("donutz-{n}{o}"), move |z| op(o, donut(z, 0.25 * z), at(rod(rc * z, 0.5 * z), [x * z, y * z, 0.])));
        }
        for (n, x, rc) in [("equator", 1.225, 0.1), ("equator-thin", 1.24, 0.03), ("deep", 1.15, 0.2), ("round", 1.0, 0.1)] {
            fam!(format!("donuty-{n}{o}"), move |z| op(o, donut(z, 0.25 * z), at(along_y(rod(rc * z, 0.5 * z)), [x * z, 0., 0.])));
        }
    }
    for o in ['+', '-', '&'] {
        for (n, x, y, rc) in [
            ("shadow", 1.0, 0.0, 0.1), ("shadow-wide", 1.0, 0.0, 0.2), ("offline", 0.95, 0.25, 0.1),
            ("across", 1.0, 0.0, 0.35), ("across-tight", 1.0, 0.0, 0.27), ("across-off", 1.05, 0.0, 0.35),
            ("across-wide", 1.0, 0.0, 0.45), ("inner", 0.75, 0.0, 0.1), ("outer", 1.25, 0.0, 0.1),
        ] {
            fam!(format!("iodonutz-{n}{o}"), move |z| op(o, donut_io(z, 0.25 * z), at(rod(rc * z, 0.5 * z), [x * z, y * z, 0.])));
        }
        fam!(format!("iodonuty-equator{o}"), move |z| op(o, donut_io(z, 0.25 * z), at(along_y(rod(0.05 * z, 0.5 * z)), [1.225 * z, 0., 0.])));
    }
    // The lathe's spline placement (`germ_sphere_torus_placements`), at size 1.
    for o in ['+', '-', '&'] {
        fam!(format!("moved-ball{o}"), move |z| {
            let ball = mv(ball(0.5 * z), Vec3::new(0.3, 1.0, 0.2).normalize(), 1.1, [0.42 * z, -0.15 * z, 0.3 * z]);
            op(o, donut(0.6 * z, 0.2 * z), ball)
        });
    }
    // Pipes.
    for o in ['+', '-', '&'] {
        for r in [0.2, 0.35, 0.5] {
            fam!(format!("cross{r}{o}"), move |z| op(o, rod(0.5 * z, z), along_y(rod(r * z, z))));
            fam!(format!("tee{r}{o}"), move |z| op(o, rod(0.5 * z, z), at(along_y(rod(r * z, 0.5 * z)), [0., 0.6 * z, 0.])));
        }
        fam!(format!("slantpipe{o}"), move |z| op(o, rod(0.5 * z, 1.5 * z), slant(rod(0.25 * z, 1.5 * z), 0.9)));
        fam!(format!("offcross{o}"), move |z| op(o, rod(0.5 * z, z), at(along_y(rod(0.15 * z, z)), [0.2 * z, 0., 0.])));
        fam!(format!("breakout-rod{o}"), move |z| op(o, rod(0.5 * z, z), at(along_y(rod(0.2 * z, z)), [0.42 * z, 0., 0.])));
        // Balls, cones and boxes.
        fam!(format!("two-balls{o}"), move |z| op(o, ball(0.5 * z), at(ball(0.4 * z), [0.5 * z, 0., 0.])));
        fam!(format!("ball-plate{o}"), move |z| op(o, boxed((-z, z), (-z, z), (-0.5 * z, 0.)), at(ball(0.4 * z), [0., 0., 0.1 * z])));
        fam!(format!("ball-rod{o}"), move |z| op(o, ball(0.5 * z), rod(0.2 * z, z)));
        fam!(format!("ball-offrod{o}"), move |z| op(o, ball(0.5 * z), at(rod(0.1 * z, z), [0.2 * z, 0., 0.])));
        fam!(format!("rod-side-ball{o}"), move |z| op(o, rod(0.5 * z, z), at(ball(0.3 * z), [0.5 * z, 0., 0.])));
        fam!(format!("cone-crossrod{o}"), move |z| op(o, cone(0.5 * z, 0.2 * z, z), at(along_y(rod(0.1 * z, z)), [0., 0., 0.4 * z])));
        fam!(format!("cone-offrod{o}"), move |z| op(o, cone(0.5 * z, 0.2 * z, z), at(rod(0.05 * z, 2.0 * z), [0.25 * z, 0., 0.])));
        fam!(format!("rod-sidecone{o}"), move |z| op(o, rod(0.5 * z, z), at(along_y(cone(0.05 * z, 0.3 * z, 0.5 * z)), [0., -0.25 * z, 0.])));
        fam!(format!("box-slantrod{o}"), move |z| op(o, boxed((-z, z), (-z, z), (-0.3 * z, 0.3 * z)), slant(rod(0.2 * z, 2.0 * z), 0.5)));
        fam!(format!("box-breakout{o}"), move |z| op(o, boxed((0., z), (0., z), (0., 0.5 * z)), at(rod(0.2 * z, z), [0.95 * z, 0.5 * z, 0.2 * z])));
        fam!(format!("box-slantbreak{o}"), move |z| op(o, boxed((0., z), (0., z), (0., z)), at(slant(rod(0.15 * z, 2.0 * z), 0.6), [0.5 * z, 0.8 * z, 0.7 * z])));
        fam!(format!("elbow-rod{o}"), move |z| op(o, elbow(0.2 * z, z, 1.5, None), at(rod(0.08 * z, 0.5 * z), [0.7 * z, 0., 0.7 * z])));
        fam!(format!("elbow-box{o}"), move |z| op(o, elbow(0.2 * z, z, 1.5, None), boxed((0.4 * z, 1.5 * z), (-0.1 * z, 0.5 * z), (0.3 * z, 1.5 * z))));
        fam!(format!("elbow-slantcut{o}"), move |z| op(o, elbow(0.2 * z, z, 1.5, None),
            mv(boxed((-2.0 * z, 2.0 * z), (-2.0 * z, 2.0 * z), (0., 3.0 * z)), Vec3::unit_y(), 0.4, [0., 0., 0.5 * z])));
        fam!(format!("donut-box{o}"), move |z| op(o, donut(z, 0.25 * z), boxed((0.8 * z, 2.0 * z), (-0.6 * z, 0.4 * z), (-0.1 * z, 0.5 * z))));
        fam!(format!("donut-ball{o}"), move |z| op(o, donut(z, 0.25 * z), at(ball(0.3 * z), [1.1 * z, 0., 0.1 * z])));
    }
    // Shop features.
    fam!("dome-box", |z| op('+', boxed((-z, z), (-z, z), (-0.5 * z, 0.)), ball(0.6 * z)));
    fam!("dome-cap", |z| op('&', boxed((-z, z), (-z, z), (0., z)), ball(0.6 * z)));
    fam!("keyway", |z| op('-', rod(0.5 * z, z), boxed((-0.1 * z, 0.1 * z), (0.35 * z, z), (-0.4 * z, 0.4 * z))));
    fam!("keyway-through", |z| op('-', rod(0.5 * z, z), boxed((-0.1 * z, 0.1 * z), (0.35 * z, z), (-2.0 * z, 2.0 * z))));
    let slot = |z: f64| b(&[(-0.4 * z, -0.12 * z, 0.), (0.4 * z, -0.12 * z, 1.), (0.4 * z, 0.12 * z, 0.), (-0.4 * z, 0.12 * z, 1.)]);
    fam!("slot-plate", move |z| op('-', boxed((-z, z), (-z, z), (0., 0.4 * z)), ex(vec![slot(z)], 0.2 * z, z)));
    fam!("slot-rod", move |z| op('-', rod(0.5 * z, z), at(along_x(ex(vec![slot(z)], 0.3 * z, z)), [0., 0., 0.])));
    fam!("slot-rod-through", move |z| op('-', rod(0.5 * z, z), along_x(ex(vec![slot(z)], -z, 2.0 * z))));
    fam!("milled-flat", |z| op('-', rod(0.5 * z, z), boxed((-z, z), (0.35 * z, z), (0., 2.0 * z))));
    fam!("slant-end", |z| op('-', rod(0.5 * z, z), slant(boxed((-3.0 * z, 3.0 * z), (-3.0 * z, 3.0 * z), (0.3 * z, 4.0 * z)), 0.6)));
    fam!("countersink-rod", |z| {
        let h = op('-', rod(0.5 * z, z), along_y(rod(0.1 * z, z)));
        op('-', h, at(along_y(cone(0.05 * z, 0.3 * z, 0.4 * z)), [0., -0.35 * z, 0.]))
    });
    fam!("blind-hole-rod", |z| op('-', rod(0.5 * z, z), at(along_y(rod(0.15 * z, 0.5 * z)), [0., 0.6 * z, 0.])));
    fam!("drill-point", |z| op('-', boxed((-z, z), (-z, z), (0., z)),
        mv(rev(&[(0., 0.4 * z, 0.), (0.2 * z, 0.5 * z, 0.), (0.2 * z, 2.0 * z, 0.), (0., 2.0 * z, 0.)]), Vec3::unit_x(), FRAC_PI_2, [0., 0., 0.])));
    fam!("pipe-tee-hollow", |z| {
        let o = op('+', rod(0.5 * z, z), at(along_y(rod(0.3 * z, 0.5 * z)), [0., 0.6 * z, 0.]));
        let i = op('+', rod(0.4 * z, 2.0 * z), at(along_y(rod(0.2 * z, z)), [0., 1.1 * z, 0.]));
        op('-', o, i)
    });
    fam!("two-crossholes", |z| op('-', op('-', rod(0.5 * z, z), at(along_y(rod(0.1 * z, z)), [0., 0., 0.3 * z])), along_x(rod(0.1 * z, z))));
    fam!("hollow-crosshole", |z| op('-', ex(vec![circle(0., 0., 0.5 * z, true), circle(0., 0., 0.35 * z, false)], -z, 2.0 * z), along_y(rod(0.1 * z, z))));
    fam!("hollow-halfhole", |z| op('-', ex(vec![circle(0., 0., 0.5 * z, true), circle(0., 0., 0.35 * z, false)], -z, 2.0 * z), at(along_y(rod(0.1 * z, 0.5 * z)), [0., 0.6 * z, 0.])));
    // Shells.
    for open in [false, true] {
        let o = if open { "-open" } else { "" };
        fam!(format!("shell-box{o}"), move |z| shelled(boxed((0., z), (0., z), (0., z)), 0.1 * z, open));
        fam!(format!("shell-rod{o}"), move |z| shelled(rod(0.5 * z, z), 0.05 * z, open));
        fam!(format!("shell-cone{o}"), move |z| shelled(cone(0.5 * z, 0.3 * z, z), 0.05 * z, open));
        fam!(format!("shell-elbow{o}"), move |z| shelled(elbow(0.2 * z, z, 1.5, None), 0.03 * z, open));
        fam!(format!("shell-dome{o}"), move |z| shelled(op('&', boxed((-z, z), (-z, z), (-z, 0.2 * z)), ball(0.6 * z)), 0.05 * z, open));
        fam!(format!("shell-halfrod{o}"), move |z| shelled(ex(vec![b(&[(-0.5 * z, 0., 0.), (0.5 * z, 0., 1.0)])], 0., z), 0.05 * z, open));
    }
    fam!("shell-ball", |z| shelled(ball(0.5 * z), 0.05 * z, false));
    fam!("shell-donut", |z| shelled(donut(z, 0.25 * z), 0.05 * z, false));
    // Blends by the kernel's own verbs, on a box [0, z]^3 and rods.
    for fil in [true, false] {
        let n = if fil { "fillet" } else { "chamfer" };
        let e = |z: f64| 1e-6 * z;
        fam!(format!("{n}-box-edge"), move |z| blend(boxed((0., z), (0., z), (0., z)), fil, 0.1 * z, move |p| p.x < e(z) && p.y < e(z)));
        fam!(format!("{n}-box-corner3"), move |z| blend(boxed((0., z), (0., z), (0., z)), fil, 0.1 * z, move |p|
            (p.x < e(z)) as u8 + (p.y < e(z)) as u8 + (p.z < e(z)) as u8 >= 2));
        fam!(format!("{n}-box-all"), move |z| blend(boxed((0., z), (0., z), (0., z)), fil, 0.1 * z, |_| true));
        fam!(format!("{n}-box-top"), move |z| blend(boxed((0., z), (0., z), (0., z)), fil, 0.1 * z, move |p| p.z > z - e(z)));
        fam!(format!("{n}-rod-rim"), move |z| blend(rod(0.5 * z, z), fil, 0.1 * z, move |p| p.z > z - e(z)));
        fam!(format!("{n}-hole-rim"), move |z| {
            let h = ex(vec![sq(0.5 * z), circle(0., 0., 0.2 * z, false)], 0., 0.5 * z);
            blend(h, fil, 0.05 * z, move |p| p.z > 0.5 * z - e(z) && p.x.hypot(p.y) < 0.21 * z)
        });
        fam!(format!("{n}-boss-foot"), move |z| {
            let h = op('+', boxed((-z, z), (-z, z), (-0.5 * z, 0.)), at(rod(0.4 * z, 0.5 * z), [0., 0., 0.3 * z]));
            blend(h, fil, 0.1 * z, move |p| p.z.abs() < e(z) && p.x.hypot(p.y) < 0.41 * z)
        });
        fam!(format!("{n}-ell-inside"), move |z| {
            let l = b(&[(0., 0., 0.), (z, 0., 0.), (z, 0.4 * z, 0.), (0.4 * z, 0.4 * z, 0.), (0.4 * z, z, 0.), (0., z, 0.)]);
            blend(ex(vec![l], 0., z), fil, 0.1 * z, move |p| (p.x - 0.4 * z).abs() < e(z) && (p.y - 0.4 * z).abs() < e(z))
        });
    }
    // Swept tubes along a bend, cut square and slanted.
    for t in [0.5, 1.57, 3.0, 5.5] {
        fam!(format!("elbow{t}"), move |z| elbow(0.2 * z, z, t, None));
        fam!(format!("elbow-hollow{t}"), move |z| elbow(0.2 * z, z, t, Some(0.15 * z)));
    }
    let bend = |sec: fn(f64) -> V, angle: f64| move |z: f64| path(sec(z), &[
        PathLeg::Line { length: z },
        PathLeg::Turn { axis: RevolveAxis { origin: Point2::new(-z, 0.), dir: geom_core::Vec2::new(0., 1.) }, angle: -angle },
        PathLeg::Line { length: z },
    ]);
    for a in [0.4, FRAC_PI_2, 2.5] {
        fam!(format!("path-round{a:.1}"), bend(|z| circle(0., 0., 0.2 * z, true), a));
        fam!(format!("path-square{a:.1}"), bend(|z| sq(0.2 * z), a));
        fam!(format!("path-dee{a:.1}"), bend(|z| b(&[(-0.2 * z, -0.2 * z, 0.), (0.2 * z, -0.2 * z, 1.0), (0.2 * z, 0.2 * z, 0.), (-0.2 * z, 0.2 * z, 0.)]), a));
    }
    // Lofts.
    for t in [0.0, 0.3, 0.8, 1.4] {
        fam!(format!("loft-sq-circle{t}"), move |z| loft(vec![(sq(0.5 * z), 0.), (turned2(quarters(0.4 * z), t), z)], 1));
        fam!(format!("loft-sq-sq{t}"), move |z| loft(vec![(sq(0.5 * z), 0.), (turned2(sq(0.3 * z), t), z)], 1));
        fam!(format!("loft-three{t}"), move |z| loft(vec![(sq(0.5 * z), 0.), (turned2(quarters(0.35 * z), 0.5 * t), z), (turned2(sq(0.5 * z), t), 2.0 * z)], 2));
        fam!(format!("loft-circle-circle{t}"), move |z| loft(vec![(quarters(0.5 * z), 0.), (turned2(quarters(0.3 * z), t), z)], 1));
    }
    fam!("loft-small-top", |z| loft(vec![(sq(0.5 * z), 0.), (sq(0.005 * z), z)], 1));
    fam!("loft-hole", |z| op('-', loft(vec![(sq(0.5 * z), 0.), (quarters(0.4 * z), z)], 1), at(along_y(rod(0.1 * z, z)), [0., 0., 0.5 * z])));
    fam!("loft-cut", |z| op('-', loft(vec![(sq(0.5 * z), 0.), (quarters(0.4 * z), z)], 1), slant(boxed((-3. * z, 3. * z), (-3. * z, 3. * z), (0.5 * z, 4. * z)), 0.3)));
    // The corpus's loft prism, two flared walls and two flat ones, all splines:
    // `h` its half width. A partner across a wall at the floor's rim meets it
    // in an arc from rim to rim, an open spline.
    let prism = |h: f64| {
        let trap = b(&[(-1.375 * h, -h, 0.), (1.375 * h, -h, 0.), (h, h, 0.), (-h, h, 0.)]);
        loft(vec![(sq(h), 0.), (trap, h), (sq(h), 2.0 * h)], 2)
    };
    let twist = |z: f64| loft(vec![(sq(0.5 * z), 0.), (turned2(sq(0.35 * z), 0.4), z)], 1);
    let round = |z: f64| loft(vec![(quarters(0.5 * z), 0.), (turned2(quarters(0.35 * z), 0.3), z)], 1);
    let sqround = |z: f64| loft(vec![(sq(0.5 * z), 0.), (quarters(0.4 * z), z)], 1);
    for o in ['+', '-', '&'] {
        fam!(format!("open-prism-rodx{o}"), move |z| op(o, prism(0.5 * z), along_x(rod(0.15 * z, z))));
        fam!(format!("open-prism-rodz{o}"), move |z| op(o, prism(0.5 * z), at(rod(0.15 * z, 0.4 * z), [0.55 * z, 0.05 * z, 0.])));
        fam!(format!("open-prism-cone{o}"), move |z| op(o, prism(0.5 * z), at(cone(0.25 * z, 0., 0.5 * z), [0.45 * z, 0.05 * z, -0.1 * z])));
        fam!(format!("open-prism-ball{o}"), move |z| op(o, prism(0.5 * z), at(ball(0.2 * z), [0.5 * z, 0.05 * z, 0.05 * z])));
        fam!(format!("open-prism-donut{o}"), move |z| op(o, prism(0.5 * z), at(donut(0.3 * z, 0.1 * z), [0.55 * z, 0.05 * z, 0.02 * z])));
        // Parted at its top and bottom circles, which the wall then crosses.
        fam!(format!("open-prism-iodonut{o}"), move |z| op(o, prism(0.5 * z), at(donut_io(0.3 * z, 0.1 * z), [0.55 * z, 0.05 * z, 0.02 * z])));
        fam!(format!("open-prism-iodonut-high{o}"), move |z| op(o, prism(0.5 * z), at(donut_io(0.3 * z, 0.1 * z), [0.65 * z, 0.05 * z, 0.4 * z])));
        fam!(format!("open-twist-iodonut{o}"), move |z| op(o, twist(z), at(donut_io(0.3 * z, 0.08 * z), [0.5 * z, 0.03 * z, 0.02 * z])));
        fam!(format!("open-twist-rod{o}"), move |z| op(o, twist(z), at(rod(0.12 * z, 0.4 * z), [0.48 * z, 0.03 * z, 0.])));
        fam!(format!("open-twist-cone{o}"), move |z| op(o, twist(z), at(cone(0.2 * z, 0., 0.5 * z), [0.48 * z, 0.03 * z, -0.1 * z])));
        fam!(format!("open-twist-donut{o}"), move |z| op(o, twist(z), at(donut(0.3 * z, 0.08 * z), [0.5 * z, 0.03 * z, 0.02 * z])));
        fam!(format!("open-round-donut{o}"), move |z| op(o, round(z), at(donut(0.3 * z, 0.08 * z), [0.5 * z, 0.03 * z, 0.02 * z])));
        fam!(format!("open-round-cone{o}"), move |z| op(o, round(z), at(cone(0.2 * z, 0., 0.5 * z), [0.48 * z, 0.03 * z, -0.1 * z])));
    }
    // Lofts with holes, bosses and cuts.
    fam!("holed-sqround-axial", move |z| op('-', sqround(z), rod(0.15 * z, 2.0 * z)));
    fam!("holed-twist-axial", move |z| op('-', twist(z), rod(0.12 * z, 2.0 * z)));
    fam!("holed-round-axial", move |z| op('-', round(z), rod(0.2 * z, 2.0 * z)));
    fam!("holed-prism-axial", move |z| op('-', prism(0.5 * z), rod(0.2 * z, 2.0 * z)));
    fam!("holed-prism-blind", move |z| op('-', prism(0.5 * z), at(rod(0.15 * z, 0.3 * z), [0.1 * z, 0., z])));
    fam!("holed-prism-square", move |z| op('-', prism(0.5 * z), boxed((-0.2 * z, 0.2 * z), (-0.2 * z, 0.2 * z), (-z, 2.0 * z))));
    fam!("holed-prism-cross", move |z| op('-', prism(0.5 * z), at(along_x(rod(0.12 * z, z)), [0., 0., 0.5 * z])));
    fam!("holed-prism-crossflat", move |z| op('-', prism(0.5 * z), at(along_y(rod(0.12 * z, z)), [0., 0., 0.5 * z])));
    fam!("boss-prism-flared", move |z| op('+', prism(0.5 * z), at(along_x(rod(0.12 * z, 0.4 * z)), [0.5 * z, 0., 0.5 * z])));
    fam!("boss-prism-flat", move |z| op('+', prism(0.5 * z), at(along_y(rod(0.12 * z, 0.4 * z)), [0., 0.5 * z, 0.5 * z])));
    fam!("boss-prism-square", move |z| op('+', prism(0.5 * z), boxed((0.2 * z, z), (-0.1 * z, 0.1 * z), (0.4 * z, 0.6 * z))));
    fam!("boss-twist", move |z| op('+', twist(z), at(along_x(rod(0.08 * z, 0.4 * z)), [0.5 * z, 0., 0.4 * z])));
    fam!("boss-top-sqround", move |z| op('+', sqround(z), at(rod(0.2 * z, 0.3 * z), [0., 0., z])));
    fam!("cut-prism-level", move |z| op('-', prism(0.5 * z), boxed((-2. * z, 2. * z), (-2. * z, 2. * z), (0.6 * z, 3. * z))));
    fam!("cut-prism-slant", move |z| op('-', prism(0.5 * z), at(slant(boxed((-3. * z, 3. * z), (-3. * z, 3. * z), (0., 4. * z)), 0.3), [0., 0., 0.6 * z])));
    fam!("cut-prism-bite", move |z| op('-', prism(0.5 * z), boxed((0.2 * z, 2. * z), (0.1 * z, 2. * z), (0.4 * z, 3. * z))));
    fam!("cut-sqround-level", move |z| op('-', sqround(z), boxed((-2. * z, 2. * z), (-2. * z, 2. * z), (0.6 * z, 3. * z))));
    fam!("cut-twist-half", move |z| op('-', twist(z), boxed((0.05 * z, 2. * z), (-2. * z, 2. * z), (-z, 3. * z))));
    fam!("cut-round-half", move |z| op('-', round(z), boxed((0.05 * z, 2. * z), (-2. * z, 2. * z), (-z, 3. * z))));
    // Part turns.
    for t in [0.5, 2.0, 3.14159, 5.0] {
        let part = move |v: &[(f64, f64, f64)]| revolved_about_y(b(v), Revolution::Partial(t), tol());
        fam!(format!("part-ring{t}"), move |z| part(&[(0.5 * z, 0., 0.), (z, 0., 0.), (z, 0.3 * z, 0.), (0.5 * z, 0.3 * z, 0.)]));
        fam!(format!("part-cone{t}"), move |z| part(&[(0., 0., 0.), (0.5 * z, 0., 0.), (0., z, 0.)]));
        fam!(format!("part-round{t}"), move |z| part(&[(z, 0., 1.0), (0.6 * z, 0., 1.0)]));
        fam!(format!("part-slanted{t}"), move |z| part(&[(0.5 * z, 0., 0.), (z, 0.2 * z, 0.), (0.8 * z, 0.7 * z, 0.4), (0.4 * z, 0.5 * z, 0.)]));
    }
    v
}

fn pose(n: usize) -> Option<RigidMotion<f64>> {
    let o = Point3::new(0., 0., 0.);
    let m = |axis: Vec3<f64>, a: f64| RigidMotion::rotation_about_normalized_axis(o, axis.normalize(), a).unwrap();
    match n {
        0 => None,
        1 => Some(m(Vec3::new(1., 2., 3.), 0.7)),
        // Shifts without a turn, by half a metre, 50 mm and 5 mm; then turns
        // about the origin shifted by the same.
        20..=25 => {
            let d = [0.5, 0.05, 0.005][(n - 20) % 3];
            let m = if n < 23 {
                m(Vec3::unit_z(), 0.0)
            } else {
                m(Vec3::new(1., 2., 3.), 0.7)
            };
            Some(m.translated(Vec3::new(0.6 * d, -0.7 * d, 0.4 * d)).unwrap())
        }
        // Ten metres off, shifted and then turned as well.
        26 | 27 => {
            let m = if n == 26 { m(Vec3::unit_z(), 0.0) } else { m(Vec3::new(1., 2., 3.), 0.7) };
            Some(m.translated(Vec3::new(6., -7., 4.)).unwrap())
        }
        // Poses about a point off the body: 10 is `rest_ask_review_probe`'s
        // "turned", and those after it turn about other axes.
        n if n >= 10 => {
            let a = (n - 10) as f64;
            let (axis, by) = if n == 10 {
                (Vec3::new(1., 2., 3.), 0.7)
            } else {
                (Vec3::new((1.7 * a).sin(), (2.9 * a).cos(), (0.6 * a).sin() + 0.1), 0.37 * a)
            };
            let c = Point3::new(0.3, -0.2, 0.1);
            Some(RigidMotion::rotation_about_normalized_axis(c, axis.normalize(), by).unwrap())
        }
        n => {
            let a = n as f64;
            Some(m(Vec3::new((1.7 * a).sin(), (2.9 * a).cos(), (0.6 * a).sin() + 0.1), 0.37 * a))
        }
    }
}

/// `body` asked whole. Past `cap` seconds the run says so and gives its later
/// poses to a process of their own.
fn asked(what: &str, body: &AtRestBody<f64>, mode: &str, cap: u64, later: Vec<String>) {
    let t = std::time::Instant::now();
    let (done, wait) = std::sync::mpsc::channel::<()>();
    let said = format!("ROW {what} | {mode} | {cap} | CAPPED");
    let watch = std::thread::spawn(move || {
        use std::sync::mpsc::RecvTimeoutError::Timeout;
        if wait.recv_timeout(std::time::Duration::from_secs(cap)) == Err(Timeout) {
            println!("{said}");
            if !later[2].is_empty() {
                let me = std::env::current_exe().unwrap();
                // In this process's place: the capped ask must not run on
                // beside the poses after it.
                let _ = std::os::unix::process::CommandExt::exec(
                    std::process::Command::new(me).args(&later),
                );
            }
            std::process::exit(0);
        }
    });
    let mut faces: Vec<_> = body.faces().map(|(k, _)| k).collect();
    // `ONLY=i,j`: the torus faces of those places alone, as
    // `torus_doors_join`'s last row asks two.
    if let Ok(only) = std::env::var("ONLY") {
        faces.retain(|&f| topo::query::face_surface_kind(body, f) == Some(geom::SurfaceKind::Torus));
        println!("TORUS FACES {faces:?}");
        faces = only.split(',').filter_map(|i| faces.get(i.parse::<usize>().unwrap()).copied()).collect();
    }
    let r = embedded(
        &body.geometric(),
        faces,
        Band::linear(tol()).unwrap(),
        Budgets { max_cell_depth: DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 65_536 },
    );
    let v = match &r.verdict {
        Embedding::Embedded => "Embedded".to_string(),
        Embedding::Crosses(c) => format!("Crosses {:?}", c.faces()),
        Embedding::Refused(e) => format!("Refused {e:?}"),
    };
    println!("ROW {what} | {mode} | {:.3} | {v}", t.elapsed().as_secs_f64());
    drop(done);
    watch.join().unwrap();
}

/// `n` random stations about each edge of each curved face that is no spline,
/// from a few bands off it to its own size, each placed by the point door at a
/// body's band and at the band a certified trim is placed at.
fn sides(name: &str, size: f64, body: &B, n: usize) {
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    let mut unit = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    let bands = [Band::linear(tol()).unwrap(), Band::new(5e-10, 1e-9).unwrap()];
    let edges: Vec<_> = body.edges().map(|(e, _)| e).collect();
    for (face, _) in body.faces().map(|(k, f)| (k, f)).collect::<Vec<_>>() {
        let surface = body.face(face).unwrap().surface().unwrap();
        let kind = surface.kind();
        let Some(frame) = surface.frame() else { continue };
        if matches!(kind, geom::SurfaceKind::Plane) {
            continue;
        }
        for &e in edges.iter().filter(|&&e| topo::edge_faces(body, e).contains(&face)) {
            let spec = body.edge(e).and_then(topo::EdgeView::certified).unwrap().restated_spec();
            for i in 0..n {
                let ends = i % 3 == 0;
                let share = if ends { (i / 3 % 2) as f64 } else { unit() };
                let p = spec.carrier.eval(spec.param_start + (spec.param_end - spec.param_start) * share);
                let (x, y, z) = frame.local(p);
                let rho = x.hypot(y);
                let u = y.atan2(x);
                let v = match kind {
                    geom::SurfaceKind::Torus | geom::SurfaceKind::Sphere => {
                        let ring = if kind == geom::SurfaceKind::Torus { ring_of(surface) } else { 0.0 };
                        z.atan2(rho - ring)
                    }
                    _ => {
                        let at = |v: f64| frame.local(surface.eval_at(0.0, v)).2;
                        (z - at(0.0)) / (at(1.0) - at(0.0))
                    }
                };
                let long = matches!(kind, geom::SurfaceKind::Torus | geom::SurfaceKind::Sphere);
                let off = |unit: &mut dyn FnMut() -> f64| {
                    let far = 10f64.powf(-9.0 + unit() * (9.0 + (0.5 * size).log10()));
                    if unit() < 0.5 { -far } else { far }
                };
                let du = off(&mut unit) / rho.max(1e-3 * size);
                let dv = off(&mut unit) / if long { 0.25 * size } else { 1.0 };
                let (du, dv) = match i % 4 { 1 => (du, 0.0), 2 => (0.0, dv), _ => (du, dv) };
                let q = surface.eval_at(u + du, v + dv);
                for (b, band) in bands.iter().enumerate() {
                    let said = match topo::curved_face_containment(body, face, q, *band) {
                        Ok(a) => format!("{a:?}"),
                        Err(_) => "REFUSED".to_string(),
                    };
                    println!("AT {name} {size} {kind:?} {:?} {face:?} {e:?} {i} {b} | {said}", stored_kind(&spec.carrier));
                }
            }
        }
    }
}

/// A carrier's kind, an open spline told from one stored closed on itself.
fn stored_kind(c: &geom::Curve3<f64>) -> String {
    match c {
        geom::Curve3::Nurbs(_) => "OpenSpline".to_string(),
        c => format!("{:?}", c.kind()),
    }
}

/// A ring torus's major radius, off its chart.
fn ring_of(surface: &geom::Surface<f64>) -> f64 {
    let frame = surface.frame().unwrap();
    let rho = |v: f64| frame.local(surface.eval_at(0.0, v)).0;
    0.5 * (rho(0.0) + rho(PI))
}

fn main() {
    let arg: Vec<String> = std::env::args().collect();
    let fams = families();
    if arg[1] == "list" {
        fams.iter().for_each(|(n, _)| println!("{n}"));
        return;
    }
    let size: f64 = arg[2].parse().unwrap();
    let cap: u64 = arg.get(4).map_or(180, |c| c.parse().unwrap());
    let f = &fams.iter().find(|(n, _)| *n == arg[1]).expect("a family of that name").1;
    if arg[3] == "sides" {
        return sides(&arg[1], size, &fin(f(size)), arg[4].parse().unwrap());
    }
    // What refuses here is the building or the finish, not the ask.
    let w = format!("{} z={size}", arg[1]);
    let said = w.clone();
    std::panic::set_hook(Box::new(move |i| {
        let m: String = i.to_string().replace('\n', " ").chars().take(1500).collect();
        println!("NOTBUILT {said} | {m}");
    }));
    let start = std::time::Instant::now();
    let Ok(body) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(size))) else { return };
    println!("BUILT {w} | {:.3} faces {}", start.elapsed().as_secs_f64(), body.faces().count());
    // The switch is the kernel's own; the shell verb asks the same question
    // as it builds, so a mode is a process and never a part of one.
    let mode = match std::env::var("PROBE_MUT") {
        Ok(m) if m.contains("rest_off") => "off",
        _ => "on",
    };
    let poses: Vec<&str> = arg[3].split(',').collect();
    for (i, p) in poses.iter().enumerate() {
        let placed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            fin(match pose(p.parse().unwrap()) {
                None => body.clone(),
                Some(m) => topo::transform_rigid(&body, &m).unwrap(),
            })
        }));
        if let Ok(placed) = placed {
            let later = vec![arg[1].clone(), arg[2].clone(), poses[i + 1..].join(","), cap.to_string()];
            asked(&format!("{w} p={p}"), &placed, mode, cap, later);
        }
    }
}
