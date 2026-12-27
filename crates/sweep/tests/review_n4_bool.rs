//! Review probe: `$N4_IN` holds chains of booleans of a spheroid and boxes,
//! `$N4_OUT` gets what each step measures or refuses.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_2;
use geom_core::{Affine3, Point3, Tol, Vec3};
use std::fmt::Write as _;
use sweep::Revolution;
use sweep::test_support::{brick, finished, spheroid_zone};
use topo::{AtRestBody, BooleanResult};

fn moved(body: AtRestBody<f64>, m: &[f64], tol: Tol) -> AtRestBody<f64> {
    if m.iter().all(|x| *x == 0.0) {
        return body;
    }
    let turn = Affine3::translation(Vec3::new(m[0], m[1], m[2]))
        * if m[6] == 0.0 {
            Affine3::translation(Vec3::new(0.0, 0.0, 0.0))
        } else {
            Affine3::rotation_about_axis(
                Point3::origin(),
                Vec3::new(m[3], m[4], m[5]).normalize(),
                m[6],
            )
        };
    let rigid = geom_core::test_support::rigid(&turn, tol);
    finished("moved", topo::transform_rigid(&body, &rigid).unwrap(), tol)
}

fn moved_axis(m: &[f64]) -> Vec3<f64> {
    let y = Vec3::new(0.0, 1.0, 0.0);
    if m[6] == 0.0 {
        return y;
    }
    Affine3::rotation_about_axis(
        Point3::origin(),
        Vec3::new(m[3], m[4], m[5]).normalize(),
        m[6],
    )
    .transform_vec(y)
}

fn volume(b: &AtRestBody<f64>, tol: Tol) -> String {
    match topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)) {
        Ok(m) => format!("{:e} {:e}", m.enclosure.volume, m.enclosure.volume_pad),
        Err(e) => format!("NOVOL {}", format!("{e:?}").replace(['\n', ' '], "_")),
    }
}

fn short(e: String) -> String {
    e.replace(['\n', ' '], "_").chars().take(700).collect()
}

fn run(row: &str, tol: Tol) -> String {
    let mut parts = row.split('|');
    let mut head = parts.next().unwrap().split_whitespace();
    let ops: Vec<char> = head.next().unwrap().chars().collect();
    let h: Vec<f64> = head.map(|t| t.parse().unwrap()).collect();
    let egg = finished(
        "egg",
        spheroid_zone::<f64>((h[0], h[1]), (-FRAC_PI_2, FRAC_PI_2), Revolution::Full, tol),
        tol,
    );
    let mut body = moved(egg, &h[2..9], tol);
    let mut o = format!("{} ;", volume(&body, tol));
    for (op, b) in ops.iter().zip(parts) {
        let b: Vec<f64> = b.split_whitespace().map(|t| t.parse().unwrap()).collect();
        if *op == 'o' {
            // The highest plane face offset by `b[0]`.
            let mut moved: topo::Body<f64> = (*body).clone();
            let axis = moved_axis(&h[2..9]);
            let cap = moved
                .faces()
                .filter_map(|(f, face)| match moved.get_surface(face.surface).unwrap() {
                    geom::Surface::Plane { frame }
                        if frame.axis().cross(axis).norm() < 1e-9 =>
                    {
                        Some((f, (frame.origin() - Point3::origin()).dot(axis)))
                    }
                    _ => None,
                })
                .max_by(|x, y| x.1.total_cmp(&y.1))
                .unwrap()
                .0;
            match topo::replace_face_offset(
                &mut moved,
                cap,
                b[0],
                tol,
                geom_core::WorkAllowance::ONE,
            ) {
                Err(e) => {
                    write!(o, " ERR {}", short(format!("{e:?}"))).unwrap();
                    return o;
                }
                Ok(_) => match <f64 as topo::AtRestPolicy>::finish(topo::Built::of(moved), tol) {
                    Err(e) => {
                        write!(o, " UNFINISHED {}", short(format!("{e:?}"))).unwrap();
                        return o;
                    }
                    Ok(b) => body = b,
                },
            }
            write!(o, " OK {} {} ;", body.faces().count(), volume(&body, tol)).unwrap();
            continue;
        }
        if *op == 's' {
            let plane = topo::test_support::split_plane(
                Point3::new(b[0], b[1], b[2]),
                Vec3::new(b[3], b[4], b[5]),
                tol,
            );
            match topo::split(&body, &plane, tol) {
                Err(e) => write!(o, " ERR {}", short(format!("{e:?}"))).unwrap(),
                Ok(r) => {
                    let v = |p: Option<&AtRestBody<f64>>| p.map_or("-".into(), |b| volume(b, tol));
                    write!(o, " SPLIT {} {}", v(r.above.body()), v(r.below.body())).unwrap();
                }
            }
            return o;
        }
        let mut other = finished(
            "box",
            brick::<f64>((b[0], b[1]), (b[2], b[3]), (b[4], b[5]), tol),
            tol,
        );
        // A turn of the box about its own origin ahead of the common one.
        if b.len() > 6 {
            other = moved(other, &b[6..13], tol);
        }
        let other = moved(other, &h[2..9], tol);
        let made = match op {
            '-' => topo::subtract(&body, &other, tol),
            'r' => topo::subtract(&other, &body, tol),
            '&' => topo::intersect(&body, &other, tol),
            _ => topo::union(&body, &other, tol),
        };
        match made {
            Err(e) => {
                write!(o, " ERR {}", short(format!("{e:?}"))).unwrap();
                write!(o, " SAYS {}", short(format!("{e}"))).unwrap();
                return o;
            }
            Ok(BooleanResult::Empty) => {
                o.push_str(" EMPTY");
                return o;
            }
            Ok(done) => {
                let made = done.body().unwrap().body.clone();
                if let Err(e) = topo::validate(&made) {
                    write!(o, " INVALID {}", short(format!("{e:?}"))).unwrap();
                    return o;
                }
                body = made;
                write!(o, " OK {} {} ;", body.faces().count(), volume(&body, tol)).unwrap();
            }
        }
    }
    o
}

#[test]
fn n4_bool() {
    let Ok(path) = std::env::var("N4_IN") else { return };
    let tol = Tol::witness();
    let mut out = String::new();
    for row in std::fs::read_to_string(path).unwrap().lines() {
        let got = std::panic::catch_unwind(|| run(row, tol)).unwrap_or_else(|e| {
            let s = e
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| e.downcast_ref::<&str>().map(|s| (*s).to_string()))
                .unwrap_or_default();
            format!("; PANIC {}", short(s))
        });
        writeln!(out, "{got}").unwrap();
    }
    std::fs::write(std::env::var("N4_OUT").unwrap(), out).unwrap();
}

/// The cut bodies' volumes over boxes hold the closed form.
#[test]
fn n4_interval() {
    use geom_core::{Interval, test_support::RawEnds as _};
    let tol = Tol::witness();
    for (a, c) in [(1.0, 1.5), (1.5, 1.0), (1.0, 100.0), (100.0, 1.0)] {
        let egg = finished(
            "egg",
            spheroid_zone::<Interval>((a, c), (-FRAC_PI_2, FRAC_PI_2), Revolution::Full, tol),
            tol,
        );
        for t in [-0.9, -0.3, 0.0, 0.6, 0.999] {
            let slab = finished(
                "slab",
                brick::<Interval>((-3.0 * a, 3.0 * a), (t * c, 3.0 * c), (-3.0 * a, 3.0 * a), tol),
                tol,
            );
            let whole = 4.0 / 3.0 * core::f64::consts::PI * a * a * c;
            let cap = whole * (1.0 - t) * (1.0 - t) * (2.0 + t) / 4.0;
            for (name, want, made) in [
                ("&", cap, topo::intersect(&egg, &slab, tol)),
                ("-", whole - cap, topo::subtract(&egg, &slab, tol)),
            ] {
                let made = match made {
                    Ok(made) => made,
                    Err(e) => {
                        println!("N4I {a} {c} {t} {name} refused {}", short(format!("{e:?}")));
                        continue;
                    }
                };
                let body = made.body().unwrap().body.clone();
                let body = finished("cut", body, tol);
                match topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol)) {
                    Ok(m) => {
                        let b = m.enclosure.volume_bracket();
                        let slack = 1e-15 * want;
                        println!(
                            "N4I {a} {c} {t} {name} want {want:e} holds {} width {:e}",
                            b.lo() <= want + slack && want - slack <= b.hi(),
                            (b.hi() - b.lo()) / want
                        );
                    }
                    Err(e) => println!("N4I {a} {c} {t} {name} unmeasured {e:?}"),
                }
            }
        }
    }
}
