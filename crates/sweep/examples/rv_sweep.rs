//! Booleans of a block, or a rod, whose vertex stands on a cone's or a
//! spline's wall, each volume held against one worked out apart from the
//! kernel. `README.md` beside this file says how it is run.
#![allow(
    unused,
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    missing_docs
)]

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
    depth: Box<dyn Fn(P) -> f64 + Sync>,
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
        depth: Box::new(move |p| {
            p.y.min(1.0 - p.y)
                .min((radius(p.y) - p.x.hypot(p.z)) * 0.8944)
        }),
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
        depth: Box::new(|p| p.z.min(1.0 - p.z).min(1.0 - p.x.hypot(p.y))),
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
        depth: Box::new(|p| {
            (1.0 - p.x.abs())
                .min(1.0 - p.z.abs())
                .min(p.y + 2.0)
                .min((p.x * p.z - p.y) * 0.577)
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
        depth: Box::new(move |p| {
            p.z.min(1.0 - p.z)
                .min((half(p.z) - p.x.abs().max(p.y.abs())) * 0.64)
        }),
        at: vec![
            on("low rim", 0.2, 0.0),
            on("corner", 1.0, 0.0),
            on("middle", 0.2, 0.5),
            on("wall", 0.2, 0.3),
        ],
    }
}

/// A cone with its apex at y = 2 kept: corners near the apex.
fn pointed() -> Host {
    let radius = |y: f64| 1.0 - 0.5 * y;
    let b = revolved_about_y(
        corners(&[(0.0, 0.0), (1.0, 0.0), (0.0, 2.0)]),
        sweep::Revolution::Full,
        tol(),
    );
    let on = |name, y: f64, turn: f64| {
        let (s, c) = turn.sin_cos();
        let (out, up) = (Vec3::new(c, 0.0, s), Vec3::unit_y());
        frame(
            name,
            Point3::origin() + out * radius(y) + up * y,
            up - out * 0.5,
            out + up * 0.5,
        )
    };
    Host {
        name: "pointed",
        body: finished(b).unwrap(),
        holds: Box::new(move |p| (0.0..=2.0).contains(&p.y) && p.x.hypot(p.z) <= radius(p.y)),
        depth: Box::new(move |p| p.y.min((radius(p.y) - p.x.hypot(p.z)) * 0.8944)),
        at: vec![
            on("near apex", 1.9, 0.7),
            on("nearer apex", 1.999, 0.7),
            on("wall", 1.7, 0.7),
        ],
    }
}
/// A block with a conical hole: the wall's material is outside the cone.
fn hole() -> Host {
    let radius = |y: f64| 1.0 - 0.5 * y;
    let b = revolved_about_y(
        corners(&[(1.0, 0.0), (3.0, 0.0), (3.0, 1.0), (0.5, 1.0)]),
        sweep::Revolution::Full,
        tol(),
    );
    let on = |name, y: f64, turn: f64| {
        let (s, c) = turn.sin_cos();
        let (out, up) = (Vec3::new(c, 0.0, s), Vec3::unit_y());
        frame(
            name,
            Point3::origin() + out * radius(y) + up * y,
            up - out * 0.5,
            -out - up * 0.5,
        )
    };
    Host {
        name: "hole",
        body: finished(b).unwrap(),
        holds: Box::new(move |p| {
            let r = p.x.hypot(p.z);
            (0.0..=1.0).contains(&p.y) && r <= 3.0 && r >= radius(p.y)
        }),
        depth: Box::new(move |p| {
            let r = p.x.hypot(p.z);
            p.y.min(1.0 - p.y)
                .min(3.0 - r)
                .min((r - radius(p.y)) * 0.8944)
        }),
        at: vec![
            on("low rim", 0.0, 0.7),
            on("top rim", 1.0, 0.7),
            on("wall", 0.4, 0.7),
            on("on seam", 0.4, 0.0),
        ],
    }
}
/// A waisted loft: walls that bend the other way, strongly.
fn waist() -> Host {
    let half = |z: f64| 1.0 - 2.4 * z * (1.0 - z);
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
        let slope = -2.4 * (1.0 - 2.0 * z);
        frame(
            name,
            Point3::new(half(z), y, z),
            Vec3::unit_y(),
            Vec3::new(1.0, 0.0, -slope),
        )
    };
    Host {
        name: "waist",
        body: finished(b).unwrap(),
        holds: Box::new(move |p| {
            (0.0..=1.0).contains(&p.z) && p.x.abs().max(p.y.abs()) <= half(p.z)
        }),
        depth: Box::new(move |p| {
            p.z.min(1.0 - p.z)
                .min((half(p.z) - p.x.abs().max(p.y.abs())) * 0.38)
        }),
        at: vec![
            on("low rim", 0.2, 0.0),
            on("corner", 1.0, 0.0),
            on("middle", 0.2, 0.5),
            on("wall", 0.2, 0.3),
        ],
    }
}

// the lens turned so its arc leaves along the first axis: cos, sin of 2 atan 0.2
const CF: f64 = 0.96 / 1.04;
const SF: f64 = 0.4 / 1.04;
/// A cylinder of radius 0.5, as the cone's twin.
fn cyl() -> Host {
    let b = revolved_about_y(
        corners(&[(0.0, 0.0), (0.5, 0.0), (0.5, 2.0), (0.0, 2.0)]),
        sweep::Revolution::Full,
        tol(),
    );
    let on = |name, y: f64, turn: f64| {
        let (s, c) = turn.sin_cos();
        let (out, up) = (Vec3::new(c, 0.0, s), Vec3::unit_y());
        frame(name, Point3::origin() + out * 0.5 + up * y, up, out)
    };
    Host {
        name: "cyl",
        body: finished(b).unwrap(),
        holds: Box::new(move |p| (0.0..=2.0).contains(&p.y) && p.x.hypot(p.z) <= 0.5),
        depth: Box::new(move |p| p.y.min(2.0 - p.y).min(0.5 - p.x.hypot(p.z))),
        at: vec![on("wall", 1.0, 0.7), on("low rim", 0.0, 0.7)],
    }
}
struct Partner {
    kind: &'static str,
    section: Vec<(Point2<f64>, f64)>,
    long: f64,
    depth: fn(f64, f64) -> f64,
    side: (f64, f64),
}
fn partners() -> Vec<Partner> {
    vec![
        Partner {
            kind: "block",
            section: corners(&[(0.0, 0.0), (0.31, 0.0), (0.31, 0.23), (0.0, 0.23)]),
            long: 0.27,
            depth: |x, y| x.min(0.31 - x).min(y).min(0.23 - y),
            side: (0.31, 0.23),
        },
        Partner {
            kind: "half disc",
            section: vec![(Point2::new(0.0, 0.0), 0.0), (Point2::new(0.4, 0.0), 1.0)],
            long: 0.27,
            depth: |x, y| (0.2 - (x - 0.2).hypot(y)).min(y),
            side: (0.4, 0.2),
        },
        // a wedge whose corner is sharp: 60 degrees
        Partner {
            kind: "wedge",
            section: corners(&[(0.0, 0.0), (0.4, 0.0), (0.2, 0.34641016)]),
            long: 0.15,
            depth: |x, y| {
                y.min(0.8660254 * x - 0.5 * y)
                    .min(0.8660254 * (0.4 - x) - 0.5 * y)
            },
            side: (0.4, 0.34641016),
        },
        // the arc is the edge that leaves the corner along the wall
        Partner {
            kind: "lens",
            section: [((0.0, 0.0), 0.2), ((0.4, 0.0), 0.0), ((0.2, 0.3), 0.0)]
                .map(|((x, y), b): ((f64, f64), f64)| {
                    (Point2::new(x * CF - y * SF, x * SF + y * CF), b)
                })
                .to_vec(),
            long: 0.15,
            depth: |x, y| {
                let (x, y) = (x * CF + y * SF, y * CF - x * SF); // chord below bulged: sagitta .2*.2=.04, R=(.04+.0016)/(.08)=.52, centre (.2,.48)
                let a = if y > 0.0 {
                    1.0
                } else {
                    0.52 - (x - 0.2).hypot(y - 0.48)
                };
                let b = (0.3 * x - 0.2 * y) / 0.36055512754;
                let c = (0.3 * (0.4 - x) - 0.2 * y) / 0.36055512754;
                a.min(b).min(c)
            },
            side: (0.4, 0.45),
        },
    ]
}

fn mass(body: &AtRestBody<f64>) -> Option<(f64, String)> {
    let v = topo::mass_properties(body, tol(), topo::test_support::resolution(1e-9))
        .or_else(|_| topo::mass_properties(body, tol(), topo::test_support::resolution(1e-6)))
        .ok()?
        .enclosure
        .volume;
    let b = body;
    Some((
        v,
        format!(
            "f{}e{}v{}",
            b.faces().count(),
            b.edges().count(),
            b.vertices().count()
        ),
    ))
}
enum Got {
    Empty,
    Body(f64, String),
    Bad(String),
}
fn outcome(run: impl FnOnce() -> Result<BooleanResult<f64>, BooleanError>) -> Got {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)) {
        Err(_) => Got::Bad("PANICKED".into()),
        Ok(Ok(BooleanResult::Empty)) => Got::Empty,
        Ok(Ok(BooleanResult::Body(b))) => {
            mass(&b.body).map_or(Got::Bad("unmeasured".into()), |(v, t)| Got::Body(v, t))
        }
        Ok(Err(e)) => Got::Bad(if std::env::var("LONG").is_ok() {
            format!("refused {:?} {e:?}", e.kind())
                .chars()
                .take(400)
                .collect()
        } else {
            format!("refused {:?}", e.kind())
        }),
    }
}
fn pose(
    tag: &str,
    host: &Host,
    own: f64,
    &At(_, p, ruling, across, normal): &At,
    partner: &Partner,
    (angle, tilt, roll): (f64, f64, f64),
    mirror: bool,
    moved: Option<&Affine3<f64>>,
) -> String {
    use std::fmt::Write as _;
    let p = p + normal
        * (std::env::var("OFF").map_or(0.0, |o| o.parse::<f64>().unwrap()) * tol().eps());
    let along = ruling * angle.cos() + across * angle.sin();
    let e = (along + normal * tilt).normalize();
    let side = e.cross(normal).normalize();
    let up = side.cross(e);
    let f = side * roll.cos() + up * roll.sin();
    let g = e.cross(f);
    let _ = mirror;
    let place = Affine3 {
        linear: Mat3::from_cols(e, f, g),
        translation: p - Point3::origin(),
    };
    let body = prism_at(partner.section.clone(), 0.0, partner.long, tol());
    let Ok(body) = topo::transform_rigid(&body, &geom_core::test_support::rigid(&place, tol()))
    else {
        return format!("{tag}|no partner\n");
    };
    let Some(mut tool) = finished(body) else {
        return format!("{tag}|no partner\n");
    };
    let mut hb = None;
    if let Some(m) = moved {
        let rg = geom_core::test_support::rigid(m, tol());
        let t = |b: &AtRestBody<f64>| topo::transform_rigid(b, &rg).ok().and_then(finished);
        let (Some(a), Some(b)) = (t(&host.body), t(&tool)) else {
            return format!("{tag}|no move\n");
        };
        hb = Some(a);
        tool = b;
    }
    let hb = hb.as_ref().unwrap_or(&host.body);
    let theirs = mass(&tool).unwrap().0;
    // deepest point of the overlap and of the partner outside, points crowded to the corner
    let (mut ind, mut outd) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    const N: i32 = 22;
    let sp = |k: i32, l: f64| l * (0.45f64).powi(k);
    let mut both = 0.0;
    for i in 0..N {
        for j in 0..N {
            for k in 0..N {
                for (fu, fv) in [(1.0, 1.0), (1.0, -1.0)] {
                    let (u, v, w) = (
                        sp(i, partner.side.0 * 0.97),
                        fv * sp(j, partner.side.1 * 0.97) * fu,
                        sp(k, partner.long * 0.97),
                    );
                    let pd = (partner.depth)(u, v).min(w).min(partner.long - w);
                    if pd <= 0.0 {
                        continue;
                    }
                    let hd = (host.depth)(place.transform_point(Point3::new(u, v, w)));
                    ind = ind.max(pd.min(hd));
                    outd = outd.max(pd.min(-hd));
                }
            }
        }
    }
    // even samples for a rough volume
    const M: i32 = 48;
    let (a, b) = (partner.side.0, partner.side.1);
    let vlo = if partner.kind == "lens" {
        -0.045
    } else if partner.kind == "half disc" {
        -0.2
    } else {
        0.0
    };
    for i in 0..M {
        for j in 0..M {
            for k in 0..M {
                let (u, v, w) = (
                    a * (i as f64 + 0.5) / M as f64,
                    vlo + (b - vlo) * (j as f64 + 0.5) / M as f64,
                    partner.long * (k as f64 + 0.5) / M as f64,
                );
                let sdisc = if partner.kind == "half disc" {
                    0.2 - (u - 0.2).hypot(v)
                } else {
                    1.0
                };
                let _ = sdisc;
                if (partner.depth)(u, v) > 0.0
                    && (host.holds)(place.transform_point(Point3::new(u, v, w)))
                {
                    both += 1.0;
                }
            }
        }
    }
    both *= a * (b - vlo) * partner.long / (M as f64).powi(3);
    let h = hb;
    let r = [
        outcome(|| topo::union(h, &tool, tol())),
        outcome(|| topo::union(&tool, h, tol())),
        outcome(|| topo::intersect(h, &tool, tol())),
        outcome(|| topo::intersect(&tool, h, tol())),
        outcome(|| topo::subtract(h, &tool, tol())),
        outcome(|| topo::subtract(&tool, h, tol())),
    ];
    let v = |k: usize| match &r[k] {
        Got::Empty => Some(0.0),
        Got::Body(v, _) => Some(*v),
        Got::Bad(_) => None,
    };
    let t = |k: usize| match &r[k] {
        Got::Empty => "empty".to_string(),
        Got::Body(v, t) => format!("{v:.10} {t}"),
        Got::Bad(w) => w.clone(),
    };
    let mut why = Vec::new();
    let eps = tol().eps();
    let near = |a: Option<f64>, b: Option<f64>| match (a, b) {
        (Some(a), Some(b)) => (a - b).abs() < 1e-7 + 30.0 * eps,
        _ => true,
    };
    let sum = |a: Option<f64>, b: Option<f64>| a.zip(b).map(|(a, b)| a + b);
    if !near(v(0), v(1)) || !near(v(2), v(3)) {
        why.push("orders");
    }
    for i in [2, 3] {
        for u in [0, 1] {
            if !near(sum(v(i), v(u)), Some(own + theirs)) {
                why.push("u+i");
            }
        }
        if !near(sum(v(i), v(4)), Some(own)) {
            why.push("h-t");
        }
        if !near(sum(v(i), v(5)), Some(theirs)) {
            why.push("t-h");
        }
    }
    for (i, w) in [
        (2, both),
        (3, both),
        (5, theirs - both),
        (0, own + theirs - both),
        (1, own + theirs - both),
        (4, own - both),
    ] {
        if let Some(g) = v(i) {
            if (g - w).abs() > 4e-4 {
                why.push("volume");
            }
        }
    }
    for i in [2, 3] {
        if matches!(r[i], Got::Empty) && ind > 40.0 * eps {
            why.push("EMPTY&");
        }
        if matches!(r[i], Got::Body(..)) && ind < 0.0 {
            why.push("body& of nothing?");
        }
    }
    if matches!(r[5], Got::Empty) && outd > 40.0 * eps {
        why.push("EMPTY-");
    }
    for (a, b) in [(0, 1), (2, 3)] {
        if let (Got::Body(_, x), Got::Body(_, y)) = (&r[a], &r[b]) {
            if x != y {
                why.push("cells");
            }
        }
    }
    let mut out = String::new();
    let flag = if why.is_empty() {
        "ok".to_string()
    } else {
        why.sort();
        why.dedup();
        format!("FLAG {}", why.join(","))
    };
    for (k, op) in ["h+t", "t+h", "h&t", "t&h", "h-t", "t-h"]
        .iter()
        .enumerate()
    {
        let _ = writeln!(
            out,
            "{tag}|{op}|{flag} ind {ind:.1e} outd {outd:.1e} both {both:.5}|{}",
            t(k)
        );
    }
    out
}
fn main() {
    let only = std::env::var("ONLY").unwrap_or_default();
    std::panic::set_hook(Box::new(|_| {}));
    let hosts: &'static [Host] = Box::leak(
        vec![
            frustum(),
            round(),
            saddle(),
            barrel(),
            waist(),
            pointed(),
            hole(),
            cyl(),
        ]
        .into_boxed_slice(),
    );
    let ps: &'static [Partner] = Box::leak(partners().into_boxed_slice());
    let pi = core::f64::consts::PI;
    let angles = [0.0, 0.3, 0.9, pi / 2.0, 2.0, pi, 3.9, 1.5 * pi, 5.5];
    let tilts = [
        0.0, 1e-6, -1e-6, 1e-5, -1e-5, 3e-5, -3e-5, 1e-4, -1e-4, 3e-4, -3e-4, 1e-3, -1e-3, 3e-3,
        -3e-3, 0.03, -0.03, 0.5, -0.5,
    ];
    let rolls = [0.0, 0.7, pi / 2.0, 2.0, pi, 3.6, 1.5 * pi, 5.3];
    let axis = Vec3::new(0.3, -0.5, 0.8).normalize();
    let rot = Mat3::rotation_about(axis, 1.1);
    let mv: &'static Affine3<f64> = Box::leak(Box::new(Affine3 {
        linear: rot,
        translation: Vec3::new(130.0, -70.0, 55.0),
    }));
    let far = std::env::var("MOVED").is_ok();
    let mut poses: Vec<(String, Box<dyn Fn(&str) -> String + Sync + Send>)> = Vec::new();
    for host in hosts {
        let own = mass(&host.body).unwrap().0;
        for at in &host.at {
            for partner in ps {
                for angle in angles {
                    for tilt in tilts {
                        for roll in rolls {
                            let tag = format!(
                                "{}|{}|{}|{angle:.2}|{tilt:e}|{roll:.2}",
                                host.name, at.0, partner.kind
                            );
                            if !tag.contains(&only) {
                                continue;
                            }
                            poses.push((
                                tag,
                                Box::new(move |tag| {
                                    pose(
                                        tag,
                                        host,
                                        own,
                                        at,
                                        partner,
                                        (angle, tilt, roll),
                                        false,
                                        far.then_some(mv),
                                    )
                                }),
                            ));
                        }
                    }
                }
            }
        }
    }
    let step: usize = std::env::var("STEP").map_or(1, |n| n.parse().unwrap());
    let from: usize = std::env::var("FROM").map_or(0, |n| n.parse().unwrap());
    let threads: usize = std::env::var("THREADS").map_or(4, |n| n.parse().unwrap());
    eprintln!(
        "{} poses, eps {:e}",
        poses.len().div_ceil(step),
        tol().eps()
    );
    let next = std::sync::atomic::AtomicUsize::new(from);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                loop {
                    let k = next.fetch_add(step, std::sync::atomic::Ordering::Relaxed);
                    let Some((tag, f)) = poses.get(k) else { break };
                    print!("{}", f(tag));
                }
            });
        }
    });
}
