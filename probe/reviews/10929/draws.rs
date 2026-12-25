//! Draws for the review of PR 10929: a body cut by a plane that holds an
//! edge of it, each half checked at rest, summed, and held against the
//! half-space Boolean. `r10929_draws [family-substring] [random-count]`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]
use core::f64::consts::{PI, TAU};
use geom::{Curve3, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
use topo::construction::{Construct, FaceSurface, MefSite, MevSite, Rechart};
use geom_core::{Point2, Point3, Tol, Vec3};
use std::sync::Mutex;
use sweep::Revolution;
use sweep::test_support as st;
use topo::test_support::{brick, finished, seamless_drum, split_plane};
use topo::{AtRestBody, Body};

type B = AtRestBody<f64>;
type V3 = [f64; 3];
type Job = (String, Box<dyn Fn() -> Option<B> + Send + Sync>, Vec<(String, V3, V3)>);

fn tol() -> Tol {
    Tol::witness()
}
fn vol(b: &B) -> Option<(f64, f64)> {
    let at = topo::test_support::pinned_resolution(tol());
    let m = topo::mass_properties(b, tol(), at).ok()?;
    Some((m.enclosure.volume, m.enclosure.volume_pad))
}
fn fin(b: Body<f64>) -> B {
    finished("operand", b, tol())
}
fn boolean(op: char, a: &B, b: &B) -> Option<B> {
    let r = match op {
        '-' => topo::subtract(a, b, tol()),
        '+' => topo::union(a, b, tol()),
        _ => topo::intersect(a, b, tol()),
    };
    match r {
        Ok(r) => r.body().map(|b| b.body.clone()),
        Err(e) => {
            println!("BUILD refused {op}: {}", short(&format!("{e:?}")));
            None
        }
    }
}
fn bx(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> B {
    fin(brick::<f64>(x, y, z, tol()))
}
fn short(s: &str) -> String {
    s.chars().take(230).collect()
}
fn v(a: V3) -> Vec3<f64> {
    Vec3::new(a[0], a[1], a[2])
}
/// The half-space `n·(p-o) >= 0`, a box of side 14.
fn halfspace(o: V3, n: V3) -> B {
    let n = v(n).normalize();
    let t = if n.x.abs() < 0.8 { Vec3::unit_x() } else { Vec3::unit_y() };
    let u = n.cross(t).normalize();
    let w = n.cross(u);
    let sk = st::sketch_from_axes(Point3::new(o[0], o[1], o[2]), u, w, tol());
    let q = [(-7.13, -6.91), (7.07, -7.21), (6.93, 7.17), (-7.03, 6.97)];
    fin(st::prism_on(sk, q.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect(), 14.0, tol()))
}

fn run(name: &str, body: &B, tag: &str, o: V3, n: V3) -> String {
    let mut line = format!("{name} | {tag} | ");
    let plane = split_plane(Point3::new(o[0], o[1], o[2]), v(n), tol());
    let r = match topo::split(body, &plane, tol()) {
        Ok(r) => r,
        Err(e) => return line + "REFUSED " + &short(&format!("{e:?}")),
    };
    let whole = vol(body);
    let mut held = vec![];
    for p in [&r.above, &r.below] {
        match p.body() {
            None => held.push(Some((0.0, 0.0))),
            Some(h) => {
                if let Err(e) = topo::validate_geometric(h, tol()) {
                    line += &format!("NOT-AT-REST {} ", short(&format!("{e:?}")));
                }
                held.push(vol(h));
            }
        }
    }
    if let (Some(w), Some(a), Some(b)) = (whole, held[0], held[1]) {
        let off = (a.0 + b.0 - w.0).abs();
        let sum_ok = off <= a.1 + b.1 + w.1 + 1e-9;
        line += &format!("{} above {:.7} below {:.7} ", if sum_ok { "ok" } else { "SUM-WRONG" }, a.0, b.0);
        let empty = a.0 == 0.0 || b.0 == 0.0;
        if !empty && std::env::var("NO_ORACLE").is_err() {
            match std::panic::catch_unwind(|| topo::intersect(body, &halfspace(o, n), tol())) {
                Ok(Ok(k)) => match k.body().and_then(|k| vol(&k.body)) {
                    Some(k) => {
                        let d = (k.0 - a.0).abs();
                        line += if d <= 1e-6 { "oracle-agrees" } else { "ORACLE-DIFFERS" };
                        if d > 1e-6 {
                            line += &format!(" {:.7}", k.0);
                        }
                    }
                    None => line += "oracle-empty-or-unmeasured",
                },
                Ok(Err(e)) => line += &format!("oracle-refused {}", short(&format!("{e:?}"))),
                Err(_) => line += "oracle-panicked",
            }
        }
    } else {
        line += "UNMEASURED";
    }
    line
}

fn revolved(pts: &[(f64, f64, f64)], rev: Revolution<f64>) -> Option<B> {
    let p = pts.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect();
    match st::try_revolved_about_y_at(p, rev, tol()) {
        Ok(b) => Some(fin(b)),
        Err(e) => {
            println!("BUILD revolve refused {}", short(&format!("{e:?}")));
            None
        }
    }
}
fn less(b: B, bars: &[[(f64, f64); 3]]) -> Option<B> {
    bars.iter().try_fold(b, |b, &[x, y, z]| boolean('-', &b, &bx(x, y, z)))
}
/// A wedge pocket: floor and roof tilted by `s` in y, x in `xr`, y from -3 to -0.4.
fn wedge(xr: (f64, f64), z0: f64, z1: f64, s: f64) -> B {
    // in the (y, z) plane, extruded along x
    let sk = st::sketch_from_axes(
        Point3::new(xr.0, 0.0, 0.0),
        Vec3::unit_y(),
        Vec3::unit_z(),
        tol(),
    );
    let f = |y: f64, z: f64| (Point2::new(y, z + s * y), 0.0);
    fin(st::prism_on(
        sk,
        vec![f(-3.0, z0), f(-0.4, z0), f(-0.4, z1), f(-3.0, z1)],
        xr.1 - xr.0,
        tol(),
    ))
}
/// A seamless frustum between z = 0 and 2, of radius `k·(z + a)` where `k > 0`
/// and `-k·(a - z)` where `k < 0`.
fn cone(a: f64, k: f64) -> B {
    let r = |z: f64| if k > 0.0 { k * (z + a) } else { -k * (a - z) };
    let (apex, axis) = if k > 0.0 { (-a, z_axis()) } else { (a, -z_axis()) };
    let wall = Surface::Cone {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, apex), axis, x_axis()),
        half_angle: geom::HalfAngle::fixture(geom_core::Real::atan(k.abs())),
    };
    let caps = [level(0.0, false), level(2.0, true)];
    fin(seamless_band(wall, rim(0.0, r(0.0)), rim_down(2.0, r(2.0)), caps, None))
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let want = std::env::args().nth(1).unwrap_or_default();
    let count: usize = std::env::args().nth(2).map_or(0, |s| s.parse().unwrap());
    let mut jobs: Vec<Job> = vec![];
    let z = |zs: &[f64]| -> Vec<(String, V3, V3)> {
        zs.iter()
            .flat_map(|&h| {
                [1.0, -1.0].map(|u| (format!("z={h} up {u:+}"), [0.0, 0.0, h], [0.0, 0.0, u]))
            })
            .collect()
    };
    let y = |ys: &[f64]| -> Vec<(String, V3, V3)> {
        ys.iter()
            .flat_map(|&h| {
                [1.0, -1.0].map(|u| (format!("y={h} up {u:+}"), [0.0, h, 0.0], [0.0, u, 0.0]))
            })
            .collect()
    };
    let out = (-3.0, -0.5);
    let far = (0.5, 3.0);
    let mid = (-0.2, 0.2);
    let bars: Vec<(&str, Vec<[(f64, f64); 3]>, Vec<f64>)> = vec![
        ("one -y", vec![[mid, out, (0.7, 1.3)]], vec![0.7, 1.3]),
        ("one +y", vec![[mid, far, (0.7, 1.3)]], vec![0.7, 1.3]),
        ("one -x", vec![[out, mid, (0.7, 1.3)]], vec![0.7, 1.3]),
        ("one +x", vec![[far, mid, (0.7, 1.3)]], vec![0.7, 1.3]),
        ("wide past half", vec![[(-3.0, 3.0), (-3.0, 0.8), (0.7, 1.3)]], vec![0.7, 1.3]),
        ("floors level", vec![[mid, out, (0.7, 1.3)], [mid, far, (0.7, 1.1)]], vec![0.7, 1.1]),
        ("floor at roof", vec![[mid, out, (0.7, 1.3)], [mid, far, (1.3, 1.6)]], vec![0.7, 1.3]),
        (
            "four level",
            vec![
                [mid, out, (0.7, 1.3)],
                [mid, far, (0.7, 1.1)],
                [far, mid, (0.7, 1.2)],
                [out, mid, (0.4, 0.7)],
            ],
            vec![0.7, 1.1, 0.4],
        ),
        ("step pocket", vec![[mid, out, (0.7, 1.3)], [(0.0, 0.5), out, (1.0, 1.3)]], vec![0.7, 1.0, 1.3]),
        ("open at the top", vec![[mid, out, (0.7, 3.0)]], vec![0.7]),
    ];
    for (n, bs, zs) in bars {
        for (kind, k) in [("drum", 0), ("cone out", 1), ("cone in", 2), ("bore", 3)] {
            let bs = bs.clone();
            jobs.push((
                format!("pocket/{kind}/{n}"),
                Box::new(move || {
                    let base = match k {
                        0 => fin(seamless_drum::<f64>(1.0, 2.0, tol())),
                        1 => cone(2.0, 0.45),
                        2 => cone(4.5, -0.25),
                        _ => boolean(
                            '-',
                            &bx((-3.5, 3.5), (-3.5, 3.6), (-0.5, 2.5)),
                            &fin(seamless_drum::<f64>(1.0, 2.0, tol())),
                        )?,
                    };
                    less(base, &bs)
                }),
                z(&zs),
            ));
        }
    }
    // Pockets in a frustum between half-planes through its axis (a flat side
    // across a cone is a hyperbola, which no Boolean takes).
    for (cn, a, k) in [("out", 2.0, 0.45), ("in", 4.5, -0.25), ("steep", 0.2, 1.5)] {
        for (sn, secs) in [
            ("one", vec![(-0.3, 0.4, 0.7, 1.3)]),
            ("behind", vec![(2.8, 3.5, 0.7, 1.3)]),
            ("past half", vec![(0.2, 2.9, 0.7, 1.3)]),
            ("two level", vec![(-0.3, 0.4, 0.7, 1.3), (1.4, 2.0, 0.7, 1.1)]),
            ("floor at roof", vec![(-0.3, 0.4, 0.7, 1.3), (1.4, 2.0, 1.3, 1.6)]),
        ] {
            jobs.push((
                format!("sector/{cn}/{sn}"),
                Box::new(move || {
                    secs.iter().try_fold(cone(a, k), |b, &(t0, t1, z0, z1): &(f64, f64, f64, f64)| {
                        let p = |r: f64, t: f64| (Point2::new(r * t.cos(), r * t.sin()), 0.0);
                        let m = f64::midpoint(t0, t1);
                        let bar = st::prism_at(vec![p(0.15, t0), p(9.0, t0), p(12.0, m), p(9.0, t1), p(0.15, t1)], z0, z1 - z0, tol());
                        boolean('-', &b, &fin(bar))
                    })
                }),
                z(&[0.7, 1.1, 1.3]),
            ));
        }
    }
    // Bosses on a seamless wall: a foot's arc in the plane, material outside.
    for (n, bs) in [("one", vec![[mid, (-1.6, -0.5), (0.7, 1.3)]]), ("two level", vec![[mid, (-1.6, -0.5), (0.7, 1.3)], [mid, (0.5, 1.7), (0.7, 1.0)]])] {
        jobs.push((
            format!("boss/{n}"),
            Box::new(move || {
                bs.iter().try_fold(fin(seamless_drum::<f64>(1.0, 2.0, tol())), |b, &[x, y, z]| {
                    boolean('+', &b, &bx(x, y, z))
                })
            }),
            z(&[0.7, 1.0, 1.3]),
        ));
    }
    // Tilted pockets: an ellipse arc in the plane.
    for s in [0.1, -0.25, 0.4] {
        for (z0, z1, l) in [(0.8, 1.2, "")] {
            let n = [0.0, -s, 1.0];
            jobs.push((
                format!("tilted/drum s={s}{l}"),
                Box::new(move || boolean('-', &fin(seamless_drum::<f64>(1.0, 2.0, tol())), &wedge((-0.3, 0.25), z0, z1, s))),
                [z0, z1]
                    .iter()
                    .flat_map(|&h| [1.0, -1.0].map(|u| (format!("h={h} up {u:+}"), [0.0, 0.0, h], n.map(|c| c * u))))
                    .collect(),
            ));
            jobs.push((
                format!("tilted/cone s={s}"),
                Box::new(move || boolean('-', &cone(2.0, 0.45), &wedge((-0.3, 0.25), z0, z1, s))),
                [z0, z1]
                    .iter()
                    .flat_map(|&h| [1.0, -1.0].map(|u| (format!("h={h} up {u:+}"), [0.0, 0.0, h], n.map(|c| c * u))))
                    .collect(),
            ));
            jobs.push((
                format!("tilted/seamed rod s={s}"),
                Box::new(move || {
                    let rod = revolved_rod()?;
                    boolean('-', &rod, &wedge((-0.3, 0.25), z0, z1, s))
                }),
                [z0, z1]
                    .iter()
                    .flat_map(|&h| [1.0, -1.0].map(|u| (format!("h={h} up {u:+}"), [0.0, 0.0, h], n.map(|c| c * u))))
                    .collect(),
            ));
        }
    }
    // A boss with a tilted foot: an ellipse arc the section runs along.
    for s in [0.1, -0.25, 0.4] {
        for seamed in [false, true] {
            jobs.push((
                format!("tilted/boss s={s} seamed {seamed}"),
                Box::new(move || {
                    let rod = if seamed { revolved_rod()? } else { fin(seamless_drum::<f64>(1.0, 2.0, tol())) };
                    let sk = st::sketch_from_axes(Point3::new(-0.3, 0.0, 0.0), Vec3::unit_y(), Vec3::unit_z(), tol());
                    let f = |y: f64, z: f64| (Point2::new(y, z + s * y), 0.0);
                    let w = st::prism_on(sk, vec![f(-1.6, 0.8), f(-0.4, 0.8), f(-0.4, 1.2), f(-1.6, 1.2)], 0.55, tol());
                    boolean('+', &rod, &fin(w))
                }),
                [0.8, 1.2]
                    .iter()
                    .flat_map(|&h| [1.0, -1.0].map(|u| (format!("h={h} up {u:+}"), [0.0, 0.0, h], [0.0, -s * u, u])))
                    .collect(),
            ));
        }
    }
    // Two equal rods crossing: their walls meet in two ellipses, each in a plane.
    for op in ['+', '-', '*'] {
        let turned = || {
            let sk = st::sketch_from_axes(Point3::new(-1.5, 0.0, 1.0), Vec3::unit_y(), Vec3::unit_z(), tol());
            fin(st::prism_on(sk, vec![(Point2::new(-1.0, 0.0), 1.0), (Point2::new(1.0, 0.0), 1.0)], 3.0, tol()))
        };
        jobs.push((
            format!("tilted/steinmetz {op}"),
            Box::new(move || boolean(op, &{
                let c = vec![(Point2::new(-1.0, 0.0), 1.0), (Point2::new(1.0, 0.0), 1.0)];
                fin(st::prism_at(c, -0.5, 3.0, tol()))
            }, &turned())),
            [1.0, -1.0].iter().flat_map(|&t| [1.0, -1.0].map(|u| (format!("t={t} up {u:+}"), [0.0, 0.0, 1.0], [t * u, 0.0, u]))).collect(),
        ));
    }
    // A step whose tread is an arc so shallow it lies in the plane's band:
    // the caps are planar and the arc bounds them along the section line.
    for (c, b) in [(1.0, 1e-9), (1.0, -1e-9), (1.0, 1e-10), (1e-1, 1e-8), (1e-2, 1e-7), (1e-2, -1e-7), (1e-3, 1e-6), (1e-3, -1e-6), (1e-4, 1e-5), (1e-4, -1e-5), (1e-4, 1e-6)] {
        jobs.push((
            format!("shallow/chord {c:e} bulge {b:e}"),
            Box::new(move || {
                let p = |x: f64, y: f64, b: f64| (Point2::new(x, y), b);
                Some(fin(st::prism(vec![p(0., 0., 0.), p(1. + c, 0., 0.), p(1. + c, 1., b), p(1., 1., 0.), p(1., 2., 0.), p(0., 2., 0.)], 1.0, tol())))
            }),
            y(&[1.0]),
        ));
    }
    // The filed row's poses: a section that crosses no edge, and one a rim.
    jobs.push((
        "bare/drum".into(),
        Box::new(|| Some(fin(seamless_drum::<f64>(1.0, 2.0, tol())))),
        vec![("level z=1".into(), [0.0, 0.0, 1.0], [0.0, 0.0, 1.0]), ("z=0.4 leaning".into(), [0.0, 0.0, 0.4], [0.0, 0.6, 1.0])],
    ));
    // Seamed walls made by the sweeps.
    let q = (PI / 8.0).tan();
    let profiles: Vec<(&str, Vec<(f64, f64, f64)>, Vec<f64>)> = vec![
        ("cyl+cone", vec![(0., 0., 0.), (1., 0., 0.), (1., 1., 0.), (0.5, 2., 0.), (0., 2., 0.)], vec![0.5, 1.0, 1.5]),
        ("cone+cone waist", vec![(0., 0., 0.), (1., 0., 0.), (0.5, 1., 0.), (1., 2., 0.), (0., 2., 0.)], vec![1.0]),
        ("cone+cone belly", vec![(0., 0., 0.), (0.5, 0., 0.), (1., 1., 0.), (0.5, 2., 0.), (0., 2., 0.)], vec![1.0]),
        ("shoulder", vec![(0., 0., 0.), (1., 0., 0.), (1., 1., 0.), (0.5, 1., 0.), (0.5, 2., 0.), (0., 2., 0.)], vec![1.0]),
        ("shoulder+chamfer", vec![(0., 0., 0.), (1., 0., 0.), (1., 0.8, 0.), (0.8, 1., 0.), (0.5, 1., 0.), (0.5, 2., 0.), (0., 2., 0.)], vec![0.8, 1.0]),
        ("fillet", vec![(0., 0., 0.), (1., 0., 0.), (1., 0.8, q), (0.8, 1., 0.), (0.5, 1., 0.), (0.5, 2., 0.), (0., 2., 0.)], vec![0.5, 0.8, 1.0]),
        ("tube cyl+cone", vec![(0.3, 0., 0.), (1., 0., 0.), (1., 1., 0.), (0.7, 2., 0.), (0.3, 2., 0.)], vec![1.0]),
        ("tube bore step", vec![(0.3, 0., 0.), (1., 0., 0.), (1., 2., 0.), (0.6, 2., 0.), (0.6, 1., 0.), (0.3, 1., 0.)], vec![1.0]),
        ("groove", vec![(0., 0., 0.), (1., 0., 0.), (1., 0.7, 0.), (0.6, 0.7, 0.), (0.6, 1.3, 0.), (1., 1.3, 0.), (1., 2., 0.), (0., 2., 0.)], vec![0.7, 1.0, 1.3]),
    ];
    for (n, p, ys) in &profiles {
        for (rn, ang) in [("half", Some(PI)), ("quarter", Some(PI / 2.0)), ("270", Some(1.5 * PI)), ("full", None)] {
            let p = p.clone();
            jobs.push((
                format!("turned/{n}/{rn}"),
                Box::new(move || revolved(&p, ang.map_or(Revolution::Full, Revolution::Partial))),
                y(ys),
            ));
        }
    }
    // A nearly flat cone beside the cut: the departure's sine is small.
    for h in [1e-2, 1e-4, 1e-6, 1e-7, 3e-8, 1e-8, 5e-9, 3e-9, 2e-9] {
        for ang in [PI, 1.5 * PI] {
            jobs.push((
                format!("flat/h={h:e}/{ang:.2}"),
                Box::new(move || {
                    revolved(
                        &[(0., 0., 0.), (1., 0., 0.), (1., 1., 0.), (0.5, 1.0 + h, 0.), (0.5, 2., 0.), (0., 2., 0.)],
                        Revolution::Partial(ang),
                    )
                }),
                y(&[1.0, 1.0 + h]),
            ));
        }
    }
    // Small radii: the lever is the radius.
    for r in [1e-3, 1e-5, 1e-6, 1e-7, 3e-8] {
        jobs.push((
            format!("small/r={r:e}"),
            Box::new(move || {
                revolved(&[(0., 0., 0.), (r, 0., 0.), (r, 1., 0.), (0.5, 2., 0.), (0., 2., 0.)], Revolution::Partial(PI))
            }),
            y(&[1.0]),
        ));
    }
    // Seamed rods with the same pockets.
    for (n, b) in [("on -y", [mid, out, (0.7, 1.3)]), ("on +y", [mid, far, (0.7, 1.3)]), ("on +x", [far, mid, (0.7, 1.3)]), ("on -x", [out, mid, (0.7, 1.3)]), ("wide", [(-3.0, 3.0), (-3.0, 0.8), (0.7, 1.3)])] {
        jobs.push((format!("seamed/rod {n}"), Box::new(move || less(revolved_rod()?, &[b])), z(&[0.7, 1.3])));
    }
    // A spline wall whose section closes inside it, half shaved off level with the cut.
    let c = 1.301;
    for (n, lo, hi) in [("half", -3.0, 0.0), ("part", -3.0, 0.1), ("middle", -0.1, 0.1)] {
        jobs.push((
            format!("spline/shaved belly {n}"),
            Box::new(move || {
                let sec = |r: f64| {
                    vec![profile::test_support::bulge_loop(vec![
                        (Point2::new(r, 0.0), 1.0),
                        (Point2::new(-r, 0.0), 1.0),
                    ])]
                };
                let loft = sweep::loft_body::<f64>(&[sec(1.0), sec(1.4), sec(1.0)], &st::stacked_at(&[0.0, 1.0, 2.0]), 2, tol()).unwrap();
                let s = core::f64::consts::FRAC_1_SQRT_2;
                let sk = st::sketch_from_axes(Point3::new(c * s, c * s, -1.0), Vec3::new(s, s, 0.0), Vec3::new(-s, s, 0.0), tol());
                let bar = fin(st::prism_on(sk, [(0.0, lo), (3.0, lo), (3.0, hi), (0.0, hi)].iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect(), 4.0, tol()));
                boolean('-', &fin(loft.body.into_body()), &bar)
            }),
            [1.0, -1.0]
                .map(|u| (format!("up {u:+}"), [c * core::f64::consts::FRAC_1_SQRT_2, c * core::f64::consts::FRAC_1_SQRT_2, 1.0], [u, u, 0.0]))
                .to_vec(),
        ));
    }
    // Random pockets on seamless walls, cut at a random floor or roof.
    let mut s: u64 = 0x1092_9000_0001;
    let mut rnd = move |a: f64, b: f64| {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        #[allow(clippy::cast_precision_loss)]
        let t = (s >> 11) as f64 / (1u64 << 53) as f64;
        a + (b - a) * t
    };
    for i in 0..count {
        let k = 1 + rnd(0.0, 3.99) as usize;
        let shared = rnd(0.4, 1.6);
        let mut bs = vec![];
        for j in 0..k {
            let (w, m) = (rnd(0.1, 0.45), rnd(-0.4, 0.4));
            let across = (m - w, m + w);
            let deep = rnd(0.2, 0.7);
            let along = if rnd(0.0, 1.0) < 0.5 { (-3.0, -deep) } else { (deep, 3.0) };
            let h = rnd(0.1, 0.5);
            let zr = if j == 0 || rnd(0.0, 1.0) < 0.4 {
                if rnd(0.0, 1.0) < 0.5 { (shared, shared + h) } else { (shared - h, shared) }
            } else {
                let z0 = rnd(0.2, 1.6);
                (z0, z0 + h * 0.8)
            };
            let zr = (zr.0.max(0.05), zr.1.min(1.95));
            bs.push(if rnd(0.0, 1.0) < 0.5 { [across, along, zr] } else { [along, across, zr] });
        }
        let kind = i % 2;
        jobs.push((
            format!("random/{i} k={k} kind={kind}"),
            Box::new(move || less(if kind == 0 { fin(seamless_drum::<f64>(1.0, 2.0, tol())) } else { cone(2.0, 0.45) }, &bs)),
            z(&[shared]),
        ));
    }
    if want == "interval" {
        interval();
        return;
    }
    jobs.retain(|j| j.0.contains(&want));
    let next = Mutex::new(0usize);
    let lines = Mutex::new(vec![vec![]; jobs.len()]);
    std::thread::scope(|sc| {
        for _ in 0..4 {
            std::thread::Builder::new()
                .stack_size(64 << 20)
                .spawn_scoped(sc, || loop {
                    let i = {
                        let mut n = next.lock().unwrap();
                        *n += 1;
                        *n - 1
                    };
                    let Some((name, build, cuts)) = jobs.get(i) else { return };
                    let mut got = vec![];
                    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(build)) {
                        Ok(Some(b)) => {
                            for (tag, o, n) in cuts {
                                got.push(
                                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(name, &b, tag, *o, *n)))
                                        .unwrap_or_else(|_| format!("{name} | {tag} | PANIC")),
                                );
                            }
                        }
                        Ok(None) => got.push(format!("{name} | NO-BODY")),
                        Err(_) => got.push(format!("{name} | BUILD-PANIC")),
                    }
                    lines.lock().unwrap()[i] = got;
                })
                .unwrap();
        }
    });
    for l in lines.into_inner().unwrap().concat() {
        println!("{l}");
    }
}
fn revolved_rod() -> Option<B> {
    let c = vec![(Point2::new(-1.0, 0.0), 1.0), (Point2::new(1.0, 0.0), 1.0)];
    Some(fin(st::prism(c, 2.0, tol())))
}

fn z_axis() -> Vec3<f64> {
    Vec3::new(0.0, 0.0, 1.0)
}
fn x_axis() -> Vec3<f64> {
    Vec3::new(1.0, 0.0, 0.0)
}
fn rim(z: f64, r: f64) -> Curve3<f64> {
    Curve3::circle(
        Point3::new(0.0, 0.0, z),
        z_axis(),
        geom_core::Size::fixture(r),
        x_axis(),
    )
}
fn whole_turn(surface: topo::SurfaceKey, carrier: Curve3<f64>) -> EdgeCurveSpec<f64> {
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::Chart {
            surface,
            image: None,
            wrap: false,
            declared: None,
        },
        carrier,
        param_start: 0.0,
        param_end: TAU,
    }
}
fn seamless_band(
    surface: Surface<f64>,
    bottom: Curve3<f64>,
    top: Curve3<f64>,
    caps: [Surface<f64>; 2],
    strut: Option<EdgeCurveSpec<f64>>,
) -> Body<f64> {
    let tol = tol();
    let mut body = Body::<f64>::new();
    let seed = body
        .mvfs(bottom.eval(0.0), geom_brep::FaceSense::ALONG)
        .unwrap();
    let face = FaceSurface::New {
        surface,
        sense: geom_brep::FaceSense::ALONG,
    };
    let wall = body.set_face_surface(seed.face, face).unwrap();
    let lone = MefSite::Lone {
        r#loop: seed.r#loop,
    };
    let cap_b = body
        .mef(
            lone,
            whole_turn(wall, bottom.clone()),
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
    let site = MevSite::Fan {
        he1: cap_b.he_plus,
        he2: cap_b.he_plus,
    };
    let strut = match strut {
        None => body.mev_line(site, top.eval(0.0), tol).unwrap(),
        Some(spec) => body.mev(site, top.eval(0.0), spec, tol).unwrap(),
    };
    let chords = MefSite::Chords {
        he1: strut.he_minus,
        he2: strut.he_minus,
    };
    let cap_t = body
        .mef(
            chords,
            whole_turn(wall, top.clone()),
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
    body.kemr(strut.he_plus, strut.he_minus).unwrap();
    let [plane_b, plane_t] = caps;
    body.set_face_surfaces_describing(
        vec![
            Rechart::new(plane_b, cap_b.face, geom_brep::FaceSense::ALONG),
            Rechart::new(plane_t, cap_t.face, geom_brep::FaceSense::ALONG),
        ],
        &[],
        tol,
    )
    .unwrap();
    for (cap, carrier) in [(&cap_b, bottom), (&cap_t, top)] {
        let plane = body.get_face(cap.face).unwrap().surface;
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(wall, plane),
                selector: geom_brep::CurveSelector::Witness(carrier.eval(PI)),
            },
            carrier,
            param_start: 0.0,
            param_end: TAU,
        };
        body.set_edge_curve(cap.edge, spec, tol).unwrap();
    }
    topo::mint_pcurves(&mut body, tol).unwrap();
    body
}
fn level(z0: f64, up: bool) -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, z0),
            if up { z_axis() } else { -z_axis() },
            x_axis(),
        ),
    }
}
fn rim_down(z: f64, r: f64) -> Curve3<f64> {
    Curve3::circle(
        Point3::new(0.0, 0.0, z),
        -z_axis(),
        geom_core::Size::fixture(r),
        x_axis(),
    )
}

/// The same poses at `Interval`: whether each splits, or its refusal.
fn interval() {
    use geom_core::{Interval, Real as _};
    let k = <Interval as geom_core::Real>::from_f64;
    let say = |name: &str, body: &topo::AtRestBody<Interval>, o: V3, n: V3| {
        let p = split_plane(Point3::new(o[0], o[1], o[2]).map(k), v(n).map(k), tol());
        match topo::split(body, &p, tol()) {
            Ok(r) => println!("interval {name} {n:?} | splits {} {}", r.above.body().is_some(), r.below.body().is_some()),
            Err(e) => println!("interval {name} {n:?} | REFUSED {}", short(&format!("{e:?}"))),
        }
    };
    let cut = |a: &topo::AtRestBody<Interval>, b: [(f64, f64); 3]| {
        let b = finished("bar", brick::<Interval>(b[0], b[1], b[2], tol()), tol());
        topo::subtract(a, &b, tol()).map(|r| r.body().unwrap().body.clone())
    };
    let drum = finished("drum", seamless_drum::<Interval>(1.0, 2.0, tol()), tol());
    for (name, bars) in [
        ("floor -y", vec![[(-0.2, 0.2), (-3.0, -0.5), (0.7, 1.3)]]),
        ("floor -x", vec![[(-3.0, -0.5), (-0.2, 0.2), (0.7, 1.3)]]),
        ("two", vec![[(-0.2, 0.2), (-3.0, -0.5), (0.7, 1.3)], [(-0.2, 0.2), (0.5, 3.0), (0.7, 1.1)]]),
    ] {
        match bars.iter().try_fold(drum.clone(), |b, &x| cut(&b, x)) {
            Err(e) => println!("interval {name} | BUILD {}", short(&format!("{e:?}"))),
            Ok(b) => {
                for z in [0.7, 1.3] {
                    for u in [1.0, -1.0] {
                        say(&format!("{name} z={z}"), &b, [0.0, 0.0, z], [0.0, 0.0, u]);
                    }
                }
            }
        }
    }
    let p = |x: f64, y: f64| (Point2::new(k(x), k(y)), k(0.0));
    for ang in [PI, PI / 2.0] {
        for top in [0.5, 0.999] {
            let b = st::try_revolved_about_y_at::<Interval>(
                vec![p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0), p(top, 2.0), p(0.0, 2.0)],
                Revolution::Partial(k(ang)),
                tol(),
            );
            match b {
                Err(e) => println!("interval turned | BUILD {}", short(&format!("{e:?}"))),
                Ok(b) => {
                    let b = finished("turned", b, tol());
                    for u in [1.0, -1.0] {
                        say(&format!("turned {ang:.2} top {top}"), &b, [0.0, 1.0, 0.0], [0.0, u, 0.0]);
                    }
                }
            }
        }
    }
    let _ = Interval::one();
}
