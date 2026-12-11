//! **A shell's role read off its volume is one read at every door**: the
//! structural walk, measured in closed form, and the certified walk,
//! measured through the quadrature lane, certify their sign through
//! the same interval re-derivation, so on every body the closed form
//! computes they read the same role and refuse alike. Bodies the other
//! rows do not hold: slabs and needles near and far from the origin,
//! turned off the axes, a void anchored far from its faces, shells
//! inside shells, thin drums, each also inside out.
//!
//! Each line reads the volume's role directly ([`shell_volume_role`]),
//! the fallback the role reader takes where no aimed ray reads, and the
//! doors whole (`validate_geometric` and its structural twin).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::{Band, Decide, Dual64, Point3, Tol};

use crate::body::Body;
use crate::props::{AtRestPolicy, QuadLane, ShellRole, shell_volume_role};
use crate::test_support_fixtures::{brick, mapped_cube, seamless_drum};

/// Each body by name, `None` where its fixture refuses at this ε.
type Built<T> = Vec<(String, Option<Body<T>>)>;

/// A `w × w × t` slab at `x0` whose six carrier planes are re-anchored
/// `far` metres along themselves: the same body, each face's record
/// anchored far from the face.
fn far_anchored<T: Decide + AtRestPolicy>(x0: f64, w: f64, t: f64, far: f64, tol: Tol) -> Body<T> {
    let mut body = brick::<T>((x0, x0 + w), (0.0, w), (0.0, t), tol);
    let surfaces: Vec<_> = body.faces().map(|(_, f)| f.surface).collect();
    for key in surfaces {
        let surface = body.surface_mut(key).unwrap();
        let Surface::Plane { frame } = surface.clone() else {
            panic!("a brick's faces are planes");
        };
        let (origin, normal, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
        let along = (u_ref + normal.cross(u_ref) * T::from_f64(0.37)) * T::from_f64(far);
        *surface = Surface::Plane {
            frame: geom::Frame::new(origin + along, normal, u_ref),
        };
    }
    body
}

/// The brick `l × w × h` turned about `(37, −21, 13)` by 0.7 rad and
/// moved to `at`: every coordinate rounds.
fn turned<T: Decide + AtRestPolicy>(l: f64, w: f64, h: f64, at: [f64; 3], tol: Tol) -> Body<T> {
    let (x, y, z) = {
        let n = (37.0_f64 * 37.0 + 21.0 * 21.0 + 13.0 * 13.0).sqrt();
        (37.0 / n, -21.0 / n, 13.0 / n)
    };
    let (s, c) = 0.7_f64.sin_cos();
    let k = 1.0 - c;
    let r = [
        [c + x * x * k, x * y * k - z * s, x * z * k + y * s],
        [y * x * k + z * s, c + y * y * k, y * z * k - x * s],
        [z * x * k - y * s, z * y * k + x * s, c + z * z * k],
    ];
    mapped_cube::<T>(
        move |a, b, c| {
            let p = [a * l, b * w, c * h];
            let at = |i: usize| r[i][0] * p[0] + r[i][1] * p[1] + r[i][2] * p[2] + at[i];
            Point3::new(T::from_f64(at(0)), T::from_f64(at(1)), T::from_f64(at(2)))
        },
        tol,
    )
}

/// `shells` filed under one solid, each reverted where its flag says.
fn nested<T: Decide + AtRestPolicy + geom_brep::ScalarLanes>(
    shells: Vec<(Body<T>, bool)>,
) -> Body<T> {
    let mut body = Body::<T>::new();
    for (shell, void) in shells {
        let shell = if void { shell.revert().unwrap() } else { shell };
        crate::graft_disjoint_all_keyed(&mut body, &shell).unwrap();
    }
    body.merge_all_solids().unwrap();
    body
}

/// The battery's bodies at `T`, upright; each is read inside out too.
fn bodies<T: Decide + AtRestPolicy + geom_brep::ScalarLanes>(tol: Tol) -> Built<T> {
    let e = tol.eps();
    let mut out: Built<T> = Vec::new();
    // A body the fixture itself cannot build at this ε is recorded, not read.
    let mut push = |name: String, f: &dyn Fn() -> Body<T>| {
        out.push((
            name,
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).ok(),
        ));
    };
    for x0 in [0.0, 1e3] {
        for m in [10.5, 100.0] {
            let t = m * e;
            push(format!("slab {m}ε at x {x0:e}"), &|| {
                brick::<T>((x0, x0 + 1.0), (0.0, 1.0), (0.0, t), tol)
            });
            push(format!("needle {m}ε at x {x0:e}"), &|| {
                brick::<T>((x0, x0 + 1.0), (0.0, t), (0.0, t), tol)
            });
            push(format!("turned needle {m}ε at x {x0:e}"), &|| {
                turned::<T>(1.0, t, t, [x0 + 0.3, -0.2, 0.5], tol)
            });
            push(format!("turned slab {m}ε at x {x0:e}"), &|| {
                turned::<T>(1.0, 1.0, t, [x0 + 0.3, -0.2, 0.5], tol)
            });
        }
        push(format!("far-anchored slab 100 nm at x {x0:e}"), &|| {
            far_anchored::<T>(x0, 1e-3, 1e-7, 5e3, tol)
        });
        push(
            format!("far-anchored void 100 nm in a brick at x {x0:e}"),
            &|| {
                nested(vec![
                    (
                        brick::<T>((x0 - 1.0, x0 + 1.0), (-1.0, 1.0), (-1.0, 1.0), tol),
                        false,
                    ),
                    (far_anchored::<T>(x0, 1e-3, 1e-7, 5e3, tol), true),
                ])
            },
        );
        push(format!("shells inside shells at x {x0:e}"), &|| {
            nested(vec![
                (
                    brick::<T>((x0 - 4.0, x0 + 4.0), (-4.0, 4.0), (-4.0, 4.0), tol),
                    false,
                ),
                (
                    brick::<T>((x0 - 3.0, x0 + 3.0), (-3.0, 3.0), (-3.0, 3.0), tol),
                    true,
                ),
                (
                    brick::<T>((x0 - 2.0, x0 + 2.0), (-2.0, 2.0), (-2.0, 2.0), tol),
                    false,
                ),
                (
                    brick::<T>((x0 - 1.0, x0 + 1.0), (-1.0, 1.0), (-1.0, 100.0 * e), tol),
                    true,
                ),
            ])
        });
    }
    for m in [10.5, 100.0] {
        let t = m * e;
        push(format!("thin drum r 1 h {m}ε"), &|| {
            seamless_drum::<T>(1.0, t, tol)
        });
        push(format!("needle drum r {m}ε h 1"), &|| {
            seamless_drum::<T>(t, 1.0, tol)
        });
    }
    out
}

/// A read as one word: the role, or the refusal's variant.
fn word<E: std::fmt::Debug>(read: &Result<ShellRole, E>) -> String {
    match read {
        Ok(role) => format!("{role:?}"),
        Err(e) => {
            let d = format!("{e:?}");
            let head: String = d
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            // A volume refusal names its limit; keep it.
            let limit = ["WorldOrigin", "Quadrature", "Scalar"]
                .into_iter()
                .find(|l| {
                    d.contains(&format!("limit: Some({l})")) || d.contains(&format!("limit: {l}"))
                })
                .map_or(String::new(), |l| format!("({l})"));
            format!("{head}{limit}")
        }
    }
}

/// Each body's shells, upright and inside out: `(name, shell index,
/// structural, certified)` at `T`.
fn volume_roles<T: Decide + AtRestPolicy + geom_brep::ScalarLanes>(
    tol: Tol,
    certified: Option<T::QuadLane>,
) -> Vec<(String, usize, String, String)> {
    let band = Band::linear(tol).unwrap();
    let mut rows = Vec::new();
    for (name, body) in bodies::<T>(tol) {
        let Some(body) = body else {
            rows.push((name, 0, "FixtureRefuses".into(), "FixtureRefuses".into()));
            continue;
        };
        for (how, body) in [
            ("", Some(body.clone())),
            ("inside-out ", body.revert().ok()),
        ] {
            let Some(body) = body else {
                rows.push((
                    format!("{how}{name}"),
                    0,
                    "NoRevert".into(),
                    "NoRevert".into(),
                ));
                continue;
            };
            for (i, (shell, _)) in body.shells().enumerate() {
                let structural = shell_volume_role(&body, shell, band, tol, None);
                let certified = shell_volume_role(&body, shell, band, tol, certified);
                rows.push((
                    format!("{how}{name}"),
                    i,
                    word(&structural),
                    word(&certified),
                ));
            }
        }
    }
    rows
}

/// The doors whole at `f64`: `(name, structural, certified)`, each the
/// verdicts' variant names.
fn door_reads(tol: Tol) -> Vec<(String, String, String)> {
    let names = |r: Result<(), Vec<crate::ValidationError>>| match r {
        Ok(()) => "Ok".to_string(),
        Err(errors) => errors
            .iter()
            .map(|e| {
                let d = format!("{e:?}");
                d.chars()
                    .take_while(|c| c.is_alphanumeric())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("+"),
    };
    let mut rows = Vec::new();
    for (name, body) in bodies::<f64>(tol) {
        let Some(body) = body else { continue };
        for (how, body) in [
            ("", Some(body.clone())),
            ("inside-out ", body.revert().ok()),
        ] {
            let Some(body) = body else { continue };
            rows.push((
                format!("{how}{name}"),
                names(crate::validate::validate_geometric_structural(&body, tol)),
                names(crate::validate_geometric(&body, tol)),
            ));
        }
    }
    rows
}

/// **The structural and certified volume reads agree, shell by shell,
/// at every certifying scalar; and the doors whole agree at `f64`.**
/// Every line is printed (`--nocapture`) before the rows are compared,
/// so one run is the whole table.
#[test]
fn the_structural_and_certified_role_reads_agree_on_the_battery() {
    let tol = Tol::witness();
    let mut disagree = Vec::new();
    let mut table = |scalar: &str, rows: Vec<(String, usize, String, String)>| {
        for (name, shell, structural, certified) in rows {
            println!("role\t{scalar}\t{name}\tshell {shell}\t{structural}\t{certified}");
            if structural != certified {
                disagree.push(format!(
                    "{scalar} {name} shell {shell}: {structural} vs {certified}"
                ));
            }
        }
    };
    table("f64", volume_roles::<f64>(tol, Some(QuadLane::certified())));
    table(
        "Interval",
        volume_roles::<geom_core::interval::Interval>(tol, Some(QuadLane::certified())),
    );
    table(
        "Sym<f64>",
        volume_roles::<geom_core::Sym<f64>>(tol, Some(QuadLane::certified())),
    );
    #[cfg(feature = "probe")]
    table(
        "Probe",
        volume_roles::<geom_core::Probe>(tol, Some(QuadLane::certified())),
    );
    for (name, structural, certified) in door_reads(tol) {
        println!("door\tf64\t{name}\t\t{structural}\t{certified}");
        if structural != certified {
            disagree.push(format!("door {name}: {structural} vs {certified}"));
        }
    }
    assert!(
        disagree.is_empty(),
        "the doors disagree:\n{}",
        disagree.join("\n")
    );
}

/// **A dual's volume role against its base's**, shell by shell: printed
/// for the record of what a dual reads where no ray does.
#[test]
#[ignore = "a measurement: cargo nextest run -p topo --all-features --run-ignored only -E 'test(a_duals_volume_roles_against_its_base)' --no-capture"]
fn a_duals_volume_roles_against_its_base() {
    let tol = Tol::witness();
    let plain = volume_roles::<f64>(tol, Some(QuadLane::certified()));
    let dual = volume_roles::<Dual64>(tol, None);
    assert_eq!(plain.len(), dual.len(), "one row per shell at each scalar");
    for ((name, shell, _, base), (_, _, own, _)) in plain.into_iter().zip(dual) {
        let mark = if base == own { "same" } else { "DIFFERS" };
        println!("dual\t{name}\tshell {shell}\tf64 {base}\tDual64 {own}\t{mark}");
    }
}
