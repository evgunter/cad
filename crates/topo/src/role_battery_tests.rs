//! **A shell's role read off its volume is one read at every door**: the
//! structural walk, measured in closed form, and the certified walk,
//! measured through the quadrature lane, certify their sign through the
//! same interval re-derivation, so on every body the closed form
//! computes they read the same role, the role the body was built with,
//! and refuse alike. Bodies the other rows do not hold: slabs and
//! needles near the origin and near the session box's edge, turned off
//! the axes, a void anchored far from its faces, shells inside shells,
//! thin drums, each also inside out.
//!
//! At a dual, whose lane holds no values, the role is read off the
//! walk's sums against their stated rounding bound (`rounding_bound`):
//! the rows below pin that arm too.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Decide, Dual64, Point3, Tol};

use crate::body::Body;
use crate::props::{
    AtRestPolicy, Budget, FaceWalk, MassPropsError, QuadLane, Settle, ShellClassifyError,
    ShellRole, SignCertificate, SignLimit, shell_volume_role,
};
use crate::test_support_fixtures::{brick, seamless_drum, turned_brick};
use crate::tier3_tests::far_anchored_slab;

/// One of the battery's bodies, upright: its name, the body (`None`
/// where its fixture refuses at this ε), whether each shell, in arena
/// order, bounds a cavity, and its net volume.
struct Case<T: Decide> {
    name: String,
    body: Option<Body<T>>,
    voids: Vec<bool>,
    volume: f64,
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
/// The far pose sits inside the session box (its extent is 1e3 m), so
/// the doors read it.
fn bodies<T: Decide + AtRestPolicy + geom_brep::ScalarLanes>(tol: Tol) -> Vec<Case<T>> {
    let e = tol.eps();
    let mut out: Vec<Case<T>> = Vec::new();
    // A body the fixture itself cannot build at this ε is recorded, not read.
    let mut push = |name: String, voids: Vec<bool>, volume: f64, f: &dyn Fn() -> Body<T>| {
        out.push(Case {
            name,
            body: std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).ok(),
            voids,
            volume,
        });
    };
    for x0 in [0.0, 900.0] {
        for m in [10.5, 100.0] {
            let t = m * e;
            push(format!("slab {m}ε at x {x0}"), vec![false], t, &|| {
                brick::<T>((x0, x0 + 1.0), (0.0, 1.0), (0.0, t), tol)
            });
            push(
                format!("needle {m}ε at x {x0}"),
                vec![false],
                t * t,
                &|| brick::<T>((x0, x0 + 1.0), (0.0, t), (0.0, t), tol),
            );
            push(
                format!("turned needle {m}ε at x {x0}"),
                vec![false],
                t * t,
                &|| turned_brick::<T>([1.0, t, t], [x0 + 0.3, -0.2, 0.5], tol),
            );
            push(
                format!("turned slab {m}ε at x {x0}"),
                vec![false],
                t,
                &|| turned_brick::<T>([1.0, 1.0, t], [x0 + 0.3, -0.2, 0.5], tol),
            );
        }
        let slab = 1e-3 * 1e-3 * 1e-7;
        push(
            format!("far-anchored slab 100 nm at x {x0}"),
            vec![false],
            slab,
            &|| far_anchored_slab::<T>(x0, 1e-3, 1e-7, 5e3, tol),
        );
        push(
            format!("far-anchored void 100 nm in a brick at x {x0}"),
            vec![false, true],
            8.0 - slab,
            &|| {
                nested(vec![
                    (
                        brick::<T>((x0 - 1.0, x0 + 1.0), (-1.0, 1.0), (-1.0, 1.0), tol),
                        false,
                    ),
                    (far_anchored_slab::<T>(x0, 1e-3, 1e-7, 5e3, tol), true),
                ])
            },
        );
        let flat = 4.0 * (1.0 + 100.0 * e);
        push(
            format!("shells inside shells at x {x0}"),
            vec![false, true, false, true],
            512.0 - 216.0 + 64.0 - flat,
            &|| {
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
            },
        );
    }
    let pi = std::f64::consts::PI;
    for m in [10.5, 100.0] {
        let t = m * e;
        push(
            format!("thin drum r 1 h {m}ε"),
            vec![false],
            pi * t,
            &|| seamless_drum::<T>(1.0, t, tol),
        );
        push(
            format!("needle drum r {m}ε h 1"),
            vec![false],
            pi * t * t,
            &|| seamless_drum::<T>(t, 1.0, tol),
        );
    }
    out
}

/// A volume read as one word: the role, or the refusal by its variant,
/// a sign left unresolved by its limit.
fn word(read: &Result<ShellRole, ShellClassifyError>) -> String {
    match read {
        Ok(role) => format!("{role:?}"),
        Err(ShellClassifyError::SignUnresolved { limit, .. }) => {
            format!("SignUnresolved({limit:?})")
        }
        Err(ShellClassifyError::Props { .. }) => "Props".into(),
        Err(ShellClassifyError::ZeroVolume { .. }) => "ZeroVolume".into(),
        Err(ShellClassifyError::Straddles { .. }) => "Straddles".into(),
        Err(ShellClassifyError::Escalated { .. }) => "Escalated".into(),
        Err(other) => format!("{other}"),
    }
}

/// One shell's reads: `(name, shell index, structural, certified,
/// the role it was built with)`.
type Row = (
    String,
    usize,
    Result<ShellRole, ShellClassifyError>,
    Result<ShellRole, ShellClassifyError>,
    ShellRole,
);

/// Each body's shells, upright and inside out, read at `T` through the
/// closed form (`None`) and through `certified`.
fn volume_roles<T: Decide + AtRestPolicy + geom_brep::ScalarLanes>(
    tol: Tol,
    certified: Option<T::QuadLane>,
) -> (Vec<Row>, Vec<String>) {
    let band = Band::linear(tol).unwrap();
    let (mut rows, mut unbuilt) = (Vec::new(), Vec::new());
    for case in bodies::<T>(tol) {
        let Some(body) = case.body else {
            unbuilt.push(case.name);
            continue;
        };
        for (inside_out, how) in [(false, ""), (true, "inside-out ")] {
            let body = if inside_out {
                body.revert().expect("the body reverts")
            } else {
                body.clone()
            };
            for (i, (shell, _)) in body.shells().enumerate() {
                let built = if case.voids[i] != inside_out {
                    ShellRole::Void
                } else {
                    ShellRole::Outer
                };
                rows.push((
                    format!("{how}{}", case.name),
                    i,
                    shell_volume_role(&body, shell, band, tol, None),
                    shell_volume_role(&body, shell, band, tol, certified),
                    built,
                ));
            }
        }
    }
    (rows, unbuilt)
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
    for case in bodies::<f64>(tol) {
        let Some(body) = case.body else { continue };
        for (how, body) in [("", body.clone()), ("inside-out ", body.revert().unwrap())] {
            rows.push((
                format!("{how}{}", case.name),
                names(crate::validate::validate_geometric_structural(&body, tol)),
                names(crate::validate_geometric(&body, tol)),
            ));
        }
    }
    rows
}

/// **The structural and certified volume reads agree, shell by shell,
/// at every certifying scalar, none is left to the dual's limit
/// (`SignLimit::Scalar`), and each role either reads is the one the body
/// was built with; and the doors whole agree at `f64`.** Every line
/// is printed (`--no-capture`) before the rows are compared, so one run
/// is the whole table.
#[test]
fn the_structural_and_certified_role_reads_agree_on_the_battery() {
    let tol = Tol::witness();
    let mut wrong = Vec::new();
    let mut read = 0usize;
    let mut table = |scalar: &str, (rows, unbuilt): (Vec<Row>, Vec<String>)| {
        for name in unbuilt {
            println!("role\t{scalar}\t{name}\t\tFixtureRefuses\tFixtureRefuses");
        }
        for (name, shell, structural, certified, built) in rows {
            let (s, c) = (word(&structural), word(&certified));
            println!("role\t{scalar}\t{name}\tshell {shell}\t{s}\t{c}");
            if s != c {
                wrong.push(format!("{scalar} {name} shell {shell}: {s} vs {c}"));
            }
            for (door, got) in [("structural", &structural), ("certified", &certified)] {
                // A certifying scalar reads its sign through its own lane,
                // so no read of it is the dual's limit.
                if let Err(ShellClassifyError::SignUnresolved {
                    limit: SignLimit::Scalar,
                    ..
                }) = got
                {
                    wrong.push(format!(
                        "{scalar} {name} shell {shell}: {door} reads uncertified"
                    ));
                }
                if let Ok(role) = got {
                    read += 1;
                    if *role != built {
                        wrong.push(format!(
                            "{scalar} {name} shell {shell}: {door} reads {role:?}, built {built:?}"
                        ));
                    }
                }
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
            wrong.push(format!("door {name}: {structural} vs {certified}"));
        }
    }
    assert!(read > 0, "the battery decided no role");
    assert!(
        wrong.is_empty(),
        "the reads disagree:\n{}",
        wrong.join("\n")
    );
}

/// **A predicate on a structural certificate settles on its volume's
/// interval re-derivation**: each body the structural door validates
/// hands back its certificate, and `AtMost`, `AtLeast` and `Contains`
/// asked of it against bounds about the body's volume settle to what the
/// volume says, or stop unsettled. Every line is printed before the
/// verdicts are compared.
#[test]
fn predicates_on_a_structural_certificate_settle_to_the_volume() {
    use crate::props::{SettleVerdict, Stop};
    let tol = Tol::witness();
    let mut wrong = Vec::new();
    let mut settled = 0usize;
    for case in bodies::<f64>(tol) {
        let Some(body) = case.body else { continue };
        let Ok(_) = crate::validate::validate_geometric_certificate_structural(&body, tol) else {
            println!("pred\t{}\tunvalidated", case.name);
            continue;
        };
        let v = case.volume;
        let asks: Vec<(String, Settle<f64>, Option<bool>)> =
            [0.5, 1.0 - 1e-3, 1.0 - 1e-9, 1.0 + 1e-9, 1.0 + 1e-3, 2.0]
                .into_iter()
                .flat_map(|k| {
                    let b = v * k;
                    [
                        (
                            format!("AtMost {k}V"),
                            Settle::AtMost {
                                bound: b,
                                name: "battery_at_most",
                            },
                            Some(v <= b),
                        ),
                        (
                            format!("AtLeast {k}V"),
                            Settle::AtLeast {
                                bound: b,
                                name: "battery_at_least",
                            },
                            Some(v >= b),
                        ),
                    ]
                })
                .chain(
                    [(0.5, 2.0), (1.0 - 1e-6, 1.0 + 1e-6), (2.0, 3.0)]
                        .into_iter()
                        .map(|(lo, hi)| {
                            (
                                format!("Contains [{lo}V, {hi}V]"),
                                Settle::Contains {
                                    lo: v * lo,
                                    hi: v * hi,
                                    name: "battery_contains",
                                },
                                Some(v * lo <= v && v <= v * hi),
                            )
                        }),
                )
                .collect();
        for (what, settle, truth) in asks {
            let answer = crate::validate::validate_geometric_certificate_structural(&body, tol)
                .expect("the structural door validated it above")
                .measure(settle.within(crate::test_support::pinned_budget()))
                .map(|m| m.stop);
            let said = match &answer {
                Ok(Stop::Settled(SettleVerdict::Holds(h))) => format!("Holds({h})"),
                Ok(stop) => format!("{stop:?}"),
                Err(e) => {
                    let d = format!("{e:?}");
                    format!(
                        "Err({})",
                        d.chars()
                            .take_while(|c| c.is_alphanumeric())
                            .collect::<String>()
                    )
                }
            };
            println!("pred\t{}\t{what}\t{said}", case.name);
            if let Ok(Stop::Settled(SettleVerdict::Holds(h))) = answer {
                settled += 1;
                if Some(h) != truth {
                    wrong.push(format!(
                        "{} {what}: settles {h}, the volume says {truth:?}",
                        case.name
                    ));
                }
            }
        }
    }
    assert!(settled > 0, "no predicate settled");
    assert!(
        wrong.is_empty(),
        "a predicate settled against the volume:\n{}",
        wrong.join("\n")
    );
}

/// **A dual's structural door reads a needle as its base does**: no
/// aimed ray reads the needle and its sums at the dual do not decide its
/// sign, so its role is read at the base on the body copied out
/// ([`crate::props::AtRestPolicy::role_walk_at_base`]), and the needle
/// validates at both scalars. Red with the dual's base reading gone: the
/// dual refuses `VolumeSignUnresolved { Scalar }`.
#[test]
fn a_duals_structural_door_reads_a_needle_as_its_base() {
    let tol = Tol::witness();
    if (tol.eps() - 1e-9).abs() > 1e-15 {
        test_utils::vacuity::stood_down("eps is not 1e-9", "the dual's needle read");
        return;
    }
    let w = crate::test_support_fixtures::needle_width(tol);
    let needle = brick::<Dual64>((0.0, 1.0), (0.0, w), (0.0, w), tol);
    assert_eq!(
        crate::validate::validate_geometric_structural(&needle, tol),
        Ok(()),
        "the dual reads the needle at its base"
    );
    let plain = brick::<f64>((0.0, 1.0), (0.0, w), (0.0, w), tol);
    assert_eq!(
        crate::validate::validate_geometric_structural(&plain, tol),
        Ok(())
    );
}

/// **The far-anchored slab's role at a dual is its base's**: the stated
/// bound is levered from the face, not from the record's far origin
/// (`[geom-brep.face-anchored.bound]`).
#[test]
fn a_dual_reads_the_far_anchored_slab() {
    let tol = Tol::witness();
    if tol.eps() > 1e-9 {
        test_utils::vacuity::stood_down("eps above 1e-9", "the far-anchored slab at a dual");
        return;
    }
    let band = Band::linear(tol).unwrap();
    let body = far_anchored_slab::<Dual64>(0.0, 1e-3, 1e-7, 5e3, tol);
    for (what, body, want) in [
        ("upright", body.clone(), ShellRole::Outer),
        ("inside out", body.revert().unwrap(), ShellRole::Void),
    ] {
        let shell = body.shells().next().unwrap().0;
        assert_eq!(
            shell_volume_role(&body, shell, band, tol, None),
            Ok(want),
            "{what}"
        );
    }
}

/// **A dual's sign over a poisoned body refuses on its copy, not as
/// open**: a cube whose every plane's origin is NaN, measured at a dual
/// under the sign predicate, is read at the base on the body copied out,
/// which the base refuses on an edge of a NaN plane; an open sign would
/// stop in the band or for want of rounds.
#[test]
fn a_duals_poisoned_sign_refuses_on_its_copy() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let nan = <Dual64 as geom_core::Real>::from_f64(f64::NAN);
    let mut cube = brick::<Dual64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
    for surface in cube.surfaces.values_mut() {
        if let crate::SurfaceSlot::Described(geom::Surface::Plane { frame, .. }) = surface {
            *frame = frame.with_origin(Point3::new(nan, nan, nan));
        }
    }
    let faces = crate::query::all_faces(&cube);
    let question =
        crate::test_support::gate_sign::<Dual64>().within(crate::test_support::pinned_budget());
    let read = crate::props::measure_to(&cube, &faces, band, tol, question).map(|(stop, _)| stop);
    assert!(
        matches!(read, Err(MassPropsError::BaseUncopied { .. })),
        "a NaN body's sign refuses on its copy: {read:?}"
    );
}

/// A record for `a-roles-certificate-has-no-body-that-tells-it-from-the-bare-sum`,
/// pinned to what the certificate does today: at ε 1e-12 a needle
/// cylinder `r = 10.5ε`, `h = 1`, turned off the axes, whose `f64`
/// closed-form sum is `π r² h` to 12 digits and whose interval
/// re-derivation holds zero, so its role is refused where the sum
/// decides it.
#[test]
fn the_certificate_is_open_where_the_sum_decides() {
    let tol = Tol::witness();
    if (tol.eps() - 1e-12).abs() > 1e-18 {
        test_utils::vacuity::stood_down("eps is not 1e-12", "the tilted needle drum");
        return;
    }
    let band = Band::linear(tol).unwrap();
    let r = crate::test_support_fixtures::needle_width(tol);
    let turn = geom_core::test_support::rigid(
        &geom_core::Affine3::rotation_about_axis(
            Point3::new(0.0, 0.0, 0.0),
            geom_core::Vec3::new(1.0, 2.0, 3.0),
            0.9,
        ),
        tol,
    );
    let body = crate::transform_rigid(&seamless_drum::<f64>(r, 1.0, tol), &turn).unwrap();
    let shell = body.shells().next().unwrap().0;
    let faces = body.get_shell(shell).map_or(&[][..], |s| &s.faces[..]);
    let sum = SignCertificate::at_round_zero(
        &body,
        faces,
        band,
        tol,
        None,
        FaceWalk::Mapped,
        Budget::KERNEL,
    )
    .unwrap()
    .props()
    .volume;
    let exact = std::f64::consts::PI * r * r;
    assert!(
        ((sum - exact) / exact).abs() < 1e-12,
        "{sum:e} vs {exact:e}"
    );
    assert!(
        shell_volume_role(&body, shell, band, tol, None).is_err(),
        "the certificate decides it now: re-state this row"
    );
}

/// **A dual's volume role against its base's**, shell by shell: printed
/// for the record of what a dual reads where no ray does.
#[test]
#[ignore = "a measurement: cargo nextest run -p topo --all-features --run-ignored only -E 'test(a_duals_volume_roles_against_its_base)' --no-capture"]
fn a_duals_volume_roles_against_its_base() {
    let tol = Tol::witness();
    let (plain, _) = volume_roles::<f64>(tol, Some(QuadLane::certified()));
    let (dual, _) = volume_roles::<Dual64>(tol, None);
    assert_eq!(plain.len(), dual.len(), "one row per shell at each scalar");
    for ((name, shell, _, base, _), (_, _, own, _, _)) in plain.into_iter().zip(dual) {
        let (base, own) = (word(&base), word(&own));
        let mark = if base == own { "same" } else { "DIFFERS" };
        println!("dual\t{name}\tshell {shell}\tf64 {base}\tDual64 {own}\t{mark}");
    }
}

/// **A dual's volume role is its base's on every shell of the battery**,
/// upright and inside out: where no ray reads a shell, the dual's read of
/// its volume's sign is `f64`'s through the certified lane, role or
/// refusal. Red with the dual's base reading gone (ε 1e-9: 18 shells
/// refuse `SignUnresolved(Scalar)`; 1e-12: 12), and with the base read
/// in another band than the members' (8 shells at every ε).
#[test]
fn a_duals_volume_roles_are_its_bases_on_the_battery() {
    let tol = Tol::witness();
    let (plain, _) = volume_roles::<f64>(tol, Some(QuadLane::certified()));
    let (dual, _) = volume_roles::<Dual64>(tol, None);
    assert_eq!(plain.len(), dual.len(), "one row per shell at each scalar");
    let differ: Vec<String> = plain
        .into_iter()
        .zip(dual)
        .filter_map(|((name, shell, _, base, _), (_, _, own, _, _))| {
            let (base, own) = (word(&base), word(&own));
            (base != own).then(|| format!("{name} shell {shell}: f64 {base}, Dual64 {own}"))
        })
        .collect();
    assert!(differ.is_empty(), "{differ:#?}");
}
