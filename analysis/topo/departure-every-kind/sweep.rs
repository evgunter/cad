//! Booleans of a block, or a rod, whose vertex stands on a cone's or a
//! spline's wall, each volume held against one worked out apart from the
//! kernel. `README.md` beside this file says how it is run.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]

use geom_core::{Affine3, Mat3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{corners, prism_at, revolved_about_y, stacked_at};
use topo::{AtRestBody, Body, BooleanError, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

fn finished(body: Body<f64>) -> Option<AtRestBody<f64>> {
    topo::finish(topo::Built::of(body), tol()).ok()
}

type V = Vec3<f64>;
type P = Point3<f64>;

/// Where a corner is put on a wall: the point, the wall's ruling there, the
/// wall's other tangent and its outward normal.
struct At(&'static str, P, V, V, V);

struct Host {
    name: &'static str,
    body: AtRestBody<f64>,
    holds: Box<dyn Fn(P) -> bool + Sync>,
    at: Vec<At>,
}

fn frame(name: &'static str, p: P, ruling: V, normal: V) -> At {
    let (r, n) = (ruling.normalize(), normal.normalize());
    At(name, p, r, n.cross(r), n)
}

/// The frustum about `y`: radius 1 at `y = 0`, `½` at `y = 1`.
fn frustum() -> Host {
    let radius = |y: f64| 1.0 - 0.5 * y;
    let b = revolved_about_y(
        corners(&[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0), (0.0, 1.0)]),
        sweep::Revolution::Full,
        tol(),
    );
    let on = |name, y: f64, turn: f64| {
        let (s, c) = turn.sin_cos();
        let (out, up) = (Vec3::new(c, 0.0, s), Vec3::unit_y());
        let p = Point3::origin() + out * radius(y) + up * y;
        frame(name, p, up - out * 0.5, out + up * 0.5)
    };
    Host {
        name: "cone",
        body: finished(b).unwrap(),
        holds: Box::new(move |p| (0.0..=1.0).contains(&p.y) && p.x.hypot(p.z) <= radius(p.y)),
        at: vec![
            on("low rim", 0.0, 0.7),
            on("top rim", 1.0, 0.7),
            on("seam", 0.0, 0.0),
            on("wall", 0.4, 0.7),
            on("on seam", 0.4, 0.0),
        ],
    }
}

/// The unit cylinder lofted over `z` in `[0, 1]`: four spline walls.
fn round() -> Host {
    let on = |name, z: f64, turn: f64| {
        let (s, c) = turn.sin_cos();
        frame(
            name,
            Point3::new(c, s, z),
            Vec3::unit_z(),
            Vec3::new(c, s, 0.0),
        )
    };
    Host {
        name: "round loft",
        body: finished(sweep::test_support::lofted_cylinder(1.0, tol())).unwrap(),
        holds: Box::new(|p| (0.0..=1.0).contains(&p.z) && p.x.hypot(p.y) <= 1.0),
        at: vec![
            on("low rim", 0.0, 0.7),
            on("top rim", 1.0, 0.7),
            on("joint", 0.0, 0.0),
            on("wall", 0.4, 0.7),
            on("on joint", 0.4, 0.0),
        ],
    }
}

/// The block `x, z ∈ [−1, 1]`, `−2 ≤ y ≤ x·z`: its top is ruled both ways.
fn saddle() -> Host {
    let section = |s: f64| {
        vec![
            <profile::ProfileLoop<f64> as profile::RawLoop<f64>>::polygon(
                [(-1.0, -2.0), (1.0, -2.0), (1.0, s), (-1.0, -s)].map(|(x, y)| Point2::new(x, y)),
            ),
        ]
    };
    let b = sweep::loft_body::<f64>(
        &[section(-1.0), section(1.0)],
        &stacked_at(&[-1.0, 1.0]),
        &sweep::LoftMatch::InOrder,
        1,
        tol(),
    )
    .unwrap()
    .body
    .into_body();
    let on = |name, x: f64, z: f64| {
        frame(
            name,
            Point3::new(x, x * z, z),
            Vec3::new(1.0, z, 0.0),
            Vec3::new(-z, 1.0, -x),
        )
    };
    Host {
        name: "saddle",
        body: finished(b).unwrap(),
        holds: Box::new(|p| {
            p.x.abs() <= 1.0 && p.z.abs() <= 1.0 && p.y >= -2.0 && p.y <= p.x * p.z
        }),
        at: vec![
            on("side", -1.0, 0.3),
            on("corner", -1.0, -1.0),
            on("cap", 0.2, -1.0),
            on("wall", 0.2, 0.3),
        ],
    }
}

/// Three squares lofted at degree 2, the middle one wider: walls that bend
/// along `z` and not across.
fn barrel() -> Host {
    let half = |z: f64| 1.0 + 1.2 * z * (1.0 - z);
    let sections: Vec<sweep::Section> = [0.0, 0.5, 1.0]
        .map(|z| {
            let h = half(z);
            vec![
                <profile::ProfileLoop<f64> as profile::RawLoop<f64>>::polygon(
                    [(-h, -h), (h, -h), (h, h), (-h, h)].map(|(x, y)| Point2::new(x, y)),
                ),
            ]
        })
        .into();
    let b = sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&[0.0, 0.5, 1.0]),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    )
    .unwrap()
    .body
    .into_body();
    let on = |name, y: f64, z: f64| {
        let slope = 1.2 * (1.0 - 2.0 * z);
        let (p, n) = (Point3::new(half(z), y, z), Vec3::new(1.0, 0.0, -slope));
        frame(name, p, Vec3::unit_y(), n)
    };
    Host {
        name: "barrel",
        body: finished(b).unwrap(),
        holds: Box::new(move |p| {
            (0.0..=1.0).contains(&p.z) && p.x.abs().max(p.y.abs()) <= half(p.z)
        }),
        at: vec![
            on("low rim", 0.2, 0.0),
            on("corner", 1.0, 0.0),
            on("middle", 0.2, 0.5),
            on("wall", 0.2, 0.3),
        ],
    }
}

/// A partner in its own frame: a prism on `section` over `[0, long]`.
struct Partner {
    section: Vec<(Point2<f64>, f64)>,
    long: f64,
    /// Whether a point of the plane is in the section.
    holds: fn(f64, f64) -> bool,
    /// The section's box.
    side: ((f64, f64), (f64, f64)),
}

fn block() -> Partner {
    Partner {
        section: corners(&[(0.0, 0.0), (0.31, 0.0), (0.31, 0.23), (0.0, 0.23)]),
        long: 0.27,
        holds: |_, _| true,
        side: ((0.0, 0.31), (0.0, 0.23)),
    }
}

/// A half disc of radius 0.2 on the first axis, its corner at the origin.
fn half_disc() -> Partner {
    Partner {
        section: vec![(Point2::new(0.0, 0.0), 0.0), (Point2::new(0.4, 0.0), 1.0)],
        long: 0.27,
        holds: |x, y| (x - 0.2).hypot(y) <= 0.2,
        side: ((0.0, 0.4), (0.0, 0.2)),
    }
}

/// `|host ∩ partner|` by the partner's lines along its third axis, each
/// followed through the host.
fn overlap(host: &Host, partner: &Partner, place: &Affine3<f64>) -> f64 {
    const N: u32 = 90;
    const M: u32 = 60;
    let ((x0, x1), (y0, y1)) = partner.side;
    let mut sum = 0.0;
    for (i, j) in (0..N).flat_map(|i| (0..N).map(move |j| (i, j))) {
        let u = x0 + (x1 - x0) * (f64::from(i) + 0.5) / f64::from(N);
        let v = y0 + (y1 - y0) * (f64::from(j) + 0.5) / f64::from(N);
        if !(partner.holds)(u, v) {
            continue;
        }
        let at = |w: f64| (host.holds)(place.transform_point(Point3::new(u, v, w)));
        let place = |k: u32| partner.long * f64::from(k) / f64::from(M);
        let mut from = at(0.0);
        for k in 0..M {
            let (a, b) = (place(k), place(k + 1));
            let to = at(b);
            sum += match (from, to) {
                (true, true) => b - a,
                (false, false) => 0.0,
                _ => {
                    let (mut same, mut other) = (a, b);
                    for _ in 0..40 {
                        let m = 0.5 * (same + other);
                        if at(m) == from { same = m } else { other = m }
                    }
                    if from { same - a } else { b - same }
                }
            };
            from = to;
        }
    }
    sum * (x1 - x0) * (y1 - y0) / f64::from(N * N)
}

fn volume(body: &AtRestBody<f64>) -> Option<f64> {
    topo::mass_properties(body, tol(), topo::test_support::resolution(1e-5))
        .ok()
        .map(|m| m.enclosure.volume)
}

fn outcome(got: Result<BooleanResult<f64>, BooleanError>) -> String {
    match got {
        Ok(BooleanResult::Empty) => "0".into(),
        Ok(BooleanResult::Body(b)) => {
            volume(&b.body).map_or("unmeasured".into(), |v| format!("{v:.9}"))
        }
        Err(e) => format!("refused {:?}", e.kind()),
    }
}

fn main() {
    let only = std::env::var("ONLY").unwrap_or_default();
    std::panic::set_hook(Box::new(|_| {}));
    let mut poses: Vec<Box<dyn Fn() -> String + Sync>> = Vec::new();
    let hosts: &'static [Host] =
        Box::leak(vec![frustum(), round(), saddle(), barrel()].into_boxed_slice());
    let partners: &'static [(&str, Partner)] =
        Box::leak(vec![("block", block()), ("half disc", half_disc())].into_boxed_slice());
    let angles = [
        0.0,
        0.5,
        1.2,
        core::f64::consts::FRAC_PI_2,
        2.5,
        core::f64::consts::PI,
        4.2,
    ];
    let tilts = [0.0, 1e-7, -1e-7, 1e-4, -1e-4, 1e-2, -1e-2, 0.2, -0.2];
    let rolls = [
        0.0,
        0.4,
        core::f64::consts::FRAC_PI_2,
        2.2,
        core::f64::consts::PI,
        4.0,
    ];
    for host in hosts {
        let own = volume(&host.body).unwrap();
        for at in &host.at {
            for (kind, partner) in partners {
                for angle in angles {
                    for tilt in tilts {
                        for roll in rolls {
                            let tag = format!(
                                "{}|{}|{kind}|{angle:.2}|{tilt:e}|{roll:.2}",
                                host.name, at.0
                            );
                            if !tag.contains(&only) {
                                continue;
                            }
                            poses.push(Box::new(move || {
                                pose(&tag, host, own, at, partner, (angle, tilt, roll))
                            }));
                        }
                    }
                }
            }
        }
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let threads = std::env::var("THREADS").map_or(2, |n| n.parse().unwrap());
    let step = std::env::var("STEP").map_or(1, |n| n.parse().unwrap());
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                loop {
                    let k = next.fetch_add(step, std::sync::atomic::Ordering::Relaxed);
                    let Some(pose) = poses.get(k) else { break };
                    print!("{}", pose());
                }
            });
        }
    });
}

/// The partner's first axis leaves the wall's point along the wall, `angle`
/// round from its ruling, raised by `tilt`, and the partner is turned by
/// `roll` about it.
fn pose(
    tag: &str,
    host: &Host,
    own: f64,
    &At(_, p, ruling, across, normal): &At,
    partner: &Partner,
    (angle, tilt, roll): (f64, f64, f64),
) -> String {
    use std::fmt::Write as _;
    let along = ruling * angle.cos() + across * angle.sin();
    let e = (along + normal * tilt).normalize();
    let side = e.cross(normal).normalize();
    let up = side.cross(e);
    let f = side * roll.cos() + up * roll.sin();
    let place = Affine3 {
        linear: Mat3::from_cols(e, f, e.cross(f)),
        translation: p - Point3::origin(),
    };
    let body = prism_at(partner.section.clone(), 0.0, partner.long, tol());
    let Ok(body) = topo::transform_rigid(&body, &geom_core::test_support::rigid(&place, tol()))
    else {
        return format!("{tag}|no partner\n");
    };
    let Some(tool) = finished(body) else {
        return format!("{tag}|no partner\n");
    };
    let theirs = volume(&tool).unwrap();
    let both = overlap(host, partner, &place);
    let mut out = String::new();
    type Op =
        fn(&AtRestBody<f64>, &AtRestBody<f64>, Tol) -> Result<BooleanResult<f64>, BooleanError>;
    let runs: [(&str, Op, bool, f64); 6] = [
        ("h+t", topo::union, false, own + theirs - both),
        ("t+h", topo::union, true, own + theirs - both),
        ("h&t", topo::intersect, false, both),
        ("t&h", topo::intersect, true, both),
        ("h-t", topo::subtract, false, own - both),
        ("t-h", topo::subtract, true, theirs - both),
    ];
    for (op, run, turned, want) in runs {
        let (x, y) = if turned {
            (&tool, &host.body)
        } else {
            (&host.body, &tool)
        };
        let got =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| outcome(run(x, y, tol()))))
                .unwrap_or("panicked".into());
        let _ = writeln!(out, "{tag}|{op}|{want:.9}|{got}");
    }
    out
}
