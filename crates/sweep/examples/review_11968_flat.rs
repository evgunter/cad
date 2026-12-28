//! Review of PR 11968's mend: flat elliptic walls in bodies, extruded, cut
//! and combined at `Interval`, one line for each outcome, to set beside main's.
//! `review_11968_flat <shard> <shards>`
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::panic,
    missing_docs
)]
use geom_core::test_support::RawEnds as _;
use geom_core::{Decide, Interval, Point2, Real, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::test_support::shear::HalfSpace;
use sweep::{Extrusion, extrude};
use topo::splitting::split;
type Body = topo::AtRestBody<Interval>;
fn say<T>(r: &Result<T, String>) -> String {
    match r {
        Ok(_) => "ok".into(),
        Err(e) if std::env::var("ONLY").is_ok() => e.clone(),
        Err(e) => e.chars().take(170).collect(),
    }
}
fn mass(b: &Body, tol: Tol) -> String {
    match topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)) {
        Ok(m) => format!(
            "volume {:.7} width {:.0e}",
            0.5 * (m.enclosure.volume.lo() + m.enclosure.volume.hi()),
            m.enclosure.volume.hi() - m.enclosure.volume.lo()
        ),
        Err(e) => format!("NO MASS {e}").chars().take(170).collect(),
    }
}
fn guard<T, E: std::fmt::Display + std::fmt::Debug>(
    f: impl FnOnce() -> Result<T, E>,
) -> Result<T, String> {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(x)) => Ok(x),
        Ok(Err(e)) => {
            if std::env::var("ONLY").is_ok() {
                println!(
                    "{}",
                    format!("{e:?}").chars().take(2500).collect::<String>()
                );
            }
            Err(format!("{e}"))
        }
        Err(_) => Err("PANIC".into()),
    }
}
fn at<T: Real>(x: f64) -> T {
    T::from_f64(x)
}
fn main() {
    let a: Vec<usize> = std::env::args()
        .skip(1)
        .map(|x| x.parse().unwrap())
        .collect();
    std::panic::set_hook(Box::new(|_| {}));
    let tol = Tol::witness();
    println!("eps {:e}", tol.eps());
    let shapes: [(&str, Vec<(f64, f64, f64)>); 4] = [
        ("disc", vec![(1.0, 0.0, 1.0), (-1.0, 0.0, 1.0)]),
        (
            "obround",
            vec![
                (-1.0, -0.5, 0.0),
                (1.0, -0.5, 1.0),
                (1.0, 0.5, 0.0),
                (-1.0, 0.5, 1.0),
            ],
        ),
        ("lens", vec![(0.8, 0.0, 0.4), (-0.8, 0.0, 0.6)]),
        ("wide disc", vec![(3.0, 0.0, 1.0), (-3.0, 0.0, 1.0)]),
    ];
    // `MORE=1`: many azimuths, for the rate of a rare refusal.
    let azimuths: Vec<f64> = if std::env::var("MORE").is_ok() {
        (0..24).map(|i| 0.05 + 0.2617 * f64::from(i)).collect()
    } else {
        vec![0.0, 0.9, 1.5707963267948966, 2.7]
    };
    let mut job = 0;
    for (name, loop_) in &shapes {
        for flat in [3.0, 8.0, 12.0, 20.0, 40.0] {
            for az in azimuths.iter().copied() {
                job += 1;
                if job % a[1] != a[0] {
                    continue;
                }
                let v = [flat * az.cos(), flat * az.sin(), 1.0];
                let sketch = Profile::new(
                    SketchPlane::<Interval>::xy(),
                    vec![bulge_loop(
                        loop_
                            .iter()
                            .map(|&(x, y, b)| (Point2::new(at(x), at(y)), at(b)))
                            .collect(),
                    )],
                )
                .validate(tol)
                .unwrap();
                let post = guard(|| {
                    extrude(
                        &sketch,
                        Extrusion::Vector(Vec3::new(at(v[0]), at(v[1]), at(v[2]))),
                        tol,
                    )
                });
                let what = format!("{name} 1:{flat} az {az:.2}");
                if std::env::var("ONLY").is_ok_and(|only| only != what) {
                    continue;
                }
                let Ok(post) = post else {
                    println!("{what} extrude: {}", say(&post));
                    continue;
                };
                let Ok(post) = guard(|| {
                    topo::take::<Interval>(&std::sync::Arc::new(post.body), tol)
                        .map_err(|e| format!("{e:?}"))
                }) else {
                    println!("{what}: not at rest");
                    continue;
                };
                println!("{what} whole: {}", mass(&post, tol));
                let mid = v.map(|c| 0.5 * c);
                let len = v[0].hypot(v[1]).hypot(v[2]);
                let axis = v.map(|c| c / len);
                let across = [-az.sin(), az.cos(), 0.0];
                let up = [
                    axis[1] * across[2] - axis[2] * across[1],
                    axis[2] * across[0] - axis[0] * across[2],
                    axis[0] * across[1] - axis[1] * across[0],
                ];
                let mix = |p: f64, q: f64, r: f64| {
                    [0, 1, 2].map(|i| axis[i] * p + across[i] * q + up[i] * r)
                };
                for (cut, n) in [
                    ("level", [0.0, 0.0, 1.0]),
                    ("square", axis),
                    ("leaned across", mix(1.0, 0.7, 0.0)),
                    ("leaned up", mix(1.0, 0.0, 0.6)),
                    ("leaned", mix(0.6, 0.5, -0.4)),
                    ("steep", mix(0.15, 0.8, 0.5)),
                    ("along", mix(0.0, 0.3, 1.0)),
                ] {
                    let h = HalfSpace::new(mid, n);
                    let got = guard(|| split(&*post, &h.split_plane(tol), tol));
                    match &got {
                        Ok(s) => println!(
                            "{what} cut {cut}: {} | {}",
                            s.above.body().map_or("none".into(), |b| mass(b, tol)),
                            s.below.body().map_or("none".into(), |b| mass(b, tol))
                        ),
                        Err(_) => println!("{what} cut {cut}: {}", say(&got)),
                    }
                }
                let brick = topo::test_support::finished(
                    "t",
                    sweep::test_support::brick::<Interval>(
                        (mid[0] - 0.9, mid[0] + 0.7),
                        (mid[1] - 0.6, mid[1] + 0.8),
                        (0.2, 0.85),
                        tol,
                    ),
                    tol,
                );
                for op in 0..3 {
                    let got = guard(|| match op {
                        0 => topo::union(&*post, &brick, tol),
                        1 => topo::intersect(&*post, &brick, tol),
                        _ => topo::subtract(&*post, &brick, tol),
                    });
                    println!(
                        "{what} brick {op}: {}",
                        match &got {
                            Ok(topo::BooleanResult::Body(b)) => mass(&b.body, tol),
                            Ok(_) => "empty".into(),
                            Err(_) => say(&got),
                        }
                    );
                }
            }
        }
    }
}
