//! **A solid spheroid against a plane-faced body, through the public
//! boolean**: a slab square to its axis over a pole builds under every op,
//! at ratios from a hundredth to a hundred, and measures its closed form,
//! as does a brick wholly inside; a cut whose rim is no parallel, a curved
//! partner, and a blend or a shell of the result refuse typed.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};
use geom::Curve3;
use geom_brep::OffsetError;
use geom_core::{Affine3, Interval, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::blend::{BlendError, BlendRefusal};
use sweep::test_support::{brick, finished, revolved_about_y, spheroid_zone};
use topo::{AtRestBody, BooleanError, BooleanResult, ReplaceFaceError, ShellError};

fn tol() -> Tol {
    Tol::witness()
}

/// Prolate and oblate, near a sphere and far from one; the widest only
/// where a coordinate's rounding stays under ε.
fn radii() -> impl Iterator<Item = (f64, f64)> {
    [
        (1.0, 1.5),
        (1.5, 1.0),
        (0.01, 1.0),
        (1.0, 0.01),
        (1.0, 100.0),
        (100.0, 1.0),
    ]
    .into_iter()
    .filter(|&(a, c): &(f64, f64)| tol().eps() > 1e-10 || a.max(c) < 10.0)
}

/// The solid spheroid of radius `a` across y and `c` along it, about the
/// origin.
fn egg((a, c): (f64, f64)) -> AtRestBody<f64> {
    let whole = spheroid_zone::<f64>((a, c), (-FRAC_PI_2, FRAC_PI_2), Revolution::Full, tol());
    finished("egg", whole, tol())
}

/// The brick of these sides, `x` and `z` in the radius across the axis and
/// `y` in the one along it.
fn block((a, c): (f64, f64), [x, y, z]: [(f64, f64); 3]) -> AtRestBody<f64> {
    let by = |(lo, hi): (f64, f64), r: f64| (lo * r, hi * r);
    finished(
        "block",
        brick::<f64>(by(x, a), by(y, c), by(z, a), tol()),
        tol(),
    )
}

/// `body` turned about a skew line and moved off the origin.
fn moved(body: &AtRestBody<f64>) -> AtRestBody<f64> {
    let turn = Affine3::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.1),
        Vec3::new(0.3, 0.5, 0.7).normalize(),
        0.83,
    ) * Affine3::translation(Vec3::new(0.7, -3.1, 0.4));
    let rigid = geom_core::test_support::rigid(&turn, tol());
    finished("moved", topo::transform_rigid(body, &rigid).unwrap(), tol())
}

type Op = fn(&AtRestBody<f64>, &AtRestBody<f64>, Tol) -> Result<BooleanResult<f64>, BooleanError>;

/// `op` of the two at rest, measured: its volume is `want` within the
/// measure's own bound, and rounding that no bound at `f64` charges, a part
/// of the `parts` that it is summed from. A slab here is up to sixty times
/// as long as it is wide, and its corners round at its length, which over
/// its side faces is some hundreds of roundings of its volume.
#[track_caller]
fn measures(
    at: &str,
    op: Op,
    (a, b): (&AtRestBody<f64>, &AtRestBody<f64>),
    (want, parts): (f64, f64),
) {
    let made = op(a, b, tol()).unwrap_or_else(|e| panic!("{at}: {e:?}"));
    let made = made.body().unwrap_or_else(|| panic!("{at}: empty"));
    let made = finished(at, made.body.clone(), tol());
    let read = topo::mass_properties(&made, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap_or_else(|e| panic!("{at}: {e:?}"))
        .enclosure;
    let slack = read.volume_pad + 1e-13 * parts;
    assert!(
        (read.volume - want).abs() <= slack,
        "{at}: {} against {want}, bound {}",
        read.volume,
        read.volume_pad
    );
}

/// The spheroid of `radii` and the slab between the heights `from` and
/// `to`, in its polar radius, over one pole of it: the `first` ops on the
/// two each measure their closed form.
#[track_caller]
fn cut_by_a_slab(radii: (f64, f64), (from, to): (f64, f64), placed: bool, first: usize) {
    let (mut whole, mut slab) = (
        egg(radii),
        block(radii, [(-3.0, 3.0), (from, to), (-3.0, 3.0)]),
    );
    if placed {
        (whole, slab) = (moved(&whole), moved(&slab));
    }
    let unit = radii.0 * radii.0 * radii.1;
    let (solid, slab_solid) = (4.0 / 3.0 * PI * unit, 36.0 * (to - from) * unit);
    // The cap past the sine `t`.
    let t: f64 = if from.abs() < 1.0 { from } else { -to };
    let cap = solid * t3(t);
    let parts = solid + slab_solid;
    let (e, s) = ((&whole, &slab), (&slab, &whole));
    let ops: [(&str, Op, _, f64); 4] = [
        ("egg ∖ slab", topo::subtract, e, solid - cap),
        ("∩", topo::intersect, e, cap),
        ("slab ∖ egg", topo::subtract, s, slab_solid - cap),
        ("∪", topo::union, e, parts - cap),
    ];
    for (name, op, of, want) in ops.into_iter().take(first) {
        let at = format!("{radii:?}, slab {from}..{to}, moved {placed}: {name}");
        measures(&at, op, of, (want, parts));
    }
}

/// **A slab over a pole takes the cap off a spheroid**, and what is left
/// measures its closed form.
#[test]
fn a_slab_takes_the_cap_off_a_spheroid() {
    cut_by_a_slab((1.0, 1.5), (0.6, 3.0), false, 1);
}

/// **It builds under ∪, both ∖ and ∩ at every ratio**, over either pole, short of the equator and
/// past it, and moved.
#[test]
fn a_slab_over_a_pole_builds_at_every_ratio() {
    for radii in radii() {
        for run in [(0.6, 3.0), (-0.35, 3.0), (-3.0, -0.6)] {
            for placed in [false, true] {
                cut_by_a_slab(radii, run, placed, 4);
            }
        }
    }
}

/// **A thin cap comes off at every ratio**, over either pole: from twenty
/// tolerances high, where its rim is well clear of the pole. At the finest
/// tolerance a coordinate's rounding moves so shallow a rim by more than it,
/// on a sphere too.
///
/// Mutant: the rim's sense on the chart metered at the equator's radius.
#[test]
fn a_thin_cap_comes_off_either_pole() {
    if tol().eps() < 1e-10 {
        return;
    }
    for radii in radii() {
        for high in [20.0, 100.0, 300.0, 1e3, 1e5] {
            let from = 1.0 - high * tol().eps() / radii.1;
            if from > 0.9 {
                cut_by_a_slab(radii, (from, 3.0), false, 4);
                cut_by_a_slab(radii, (-3.0, -from), false, 4);
            }
        }
    }
}

/// **A plane that leans by half the tolerance along the wall builds**, at the
/// equator and near a pole. Near a pole, where the wall is nearly level, a
/// plane that leans by less than the tolerance over its section meets it many
/// tolerances from the parallel: that builds, or is undecided, or is an aslant
/// cut, whose rim's image is not written yet. A cap no deeper than the band is
/// left out.
///
/// Mutant: the lean metered at the section's own radius, which ends in the
/// refusal of a kernel's fault near a pole.
#[test]
fn a_plane_square_within_the_tolerance_builds_or_is_undecided() {
    let mut odd = Vec::new();
    for radii in radii() {
        let (a, c) = radii;
        let whole = egg(radii);
        for part in [0.0, 0.5, 0.99, -0.9999] {
            if c * (1.0 - f64::abs(part)) < 20.0 * tol().eps() {
                continue;
            }
            let rim = a * f64::sqrt(1.0 - part * part);
            // The wall's radius of curvature about the axis.
            let along = rim.hypot(part * a * a / c);
            for (steps, lever, placed) in [
                (0.5, along, false),
                (0.5, along, true),
                (0.5, rim, false),
                (0.95, rim, true),
            ] {
                let lean = steps * tol().eps() / lever;
                let turn = Affine3::translation(Vec3::new(0.0, c * part, 0.0))
                    * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), lean);
                let rigid = geom_core::test_support::rigid(&turn, tol());
                let half = block(radii, [(-1.5, 1.5), (0.0, 2.2), (-1.5, 1.5)]);
                let half = topo::transform_rigid(&half, &rigid).unwrap();
                let half = finished("half", half, tol());
                let pair = if placed {
                    (moved(&whole), moved(&half))
                } else {
                    (whole.clone(), half)
                };
                let at = format!("{radii:?} at {part}, {steps} ε over {lever}, moved {placed}");
                if let Err(e) = topo::subtract(&pair.0, &pair.1, tol()) {
                    let square = lean * along < 0.6 * tol().eps();
                    let refused = match &e {
                        BooleanError::Escalated { .. } => true,
                        BooleanError::ResultInvalid { .. } => {
                            let e = format!("{e:?}");
                            e.contains("gap: Unwritten") || e.contains("error: Escalated {")
                        }
                        _ => false,
                    };
                    if square || !refused {
                        odd.push(format!("{at}: {e:?}"));
                    }
                }
            }
        }
    }
    assert!(odd.is_empty(), "{}: {odd:#?}", odd.len());
}

/// **A slab on a fresh cut's face builds**, narrower than the cut.
#[test]
fn a_slab_flush_on_a_fresh_cut_builds() {
    for radii in radii() {
        let unit = radii.0 * radii.0 * radii.1;
        let left = 4.0 / 3.0 * PI * unit * (1.0 - t3(0.6));
        let over = block(radii, [(-3.0, 3.0), (0.6, 3.0), (-3.0, 3.0)]);
        let cut = topo::subtract(&egg(radii), &over, tol()).unwrap();
        let cut = finished("cut", cut.body().unwrap().body.clone(), tol());
        let slab = block(radii, [(-0.3, 0.3), (0.6, 1.1), (-0.3, 0.3)]);
        let want = left + 0.18 * unit;
        measures(
            &format!("{radii:?}"),
            topo::union,
            (&cut, &slab),
            (want, want),
        );
    }
}

/// **A brick whose corner is on the wall is cut out, or refused by the face's
/// kind**: the corner within the tolerance of the spheroid, inside and out,
/// at ratios to a hundred. The corner is that vertex's own contact, and an
/// edge's crossing beside it is not a second one. A coarse tolerance is wide
/// of the bend at a far ratio, and is read at the near one alone.
///
/// Mutant: a line's run on a spheroid unread, which refuses most and ends in
/// a kernel bug at some of thirty to one.
#[test]
fn a_brick_with_its_corner_on_the_wall_is_cut_out() {
    let (mut built, mut refused) = (0, 0);
    for (a, c) in [(1.0, 1.5), (1.0, 30.0), (1.0, 100.0), (100.0, 1.0)] {
        if !(1e-10..1e-7).contains(&tol().eps()) && f64::max(a, c) > 10.0 {
            continue;
        }
        let (whole, unit) = (egg((a, c)), a * a * c);
        for (x, y, z) in [
            (0.48, 0.6, 0.64),
            (0.64, 0.48, 0.6),
            (2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0),
            (6.0 / 7.0, 2.0 / 7.0, 3.0 / 7.0),
            (1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0),
            (2.0 / 3.0, 2.0 / 3.0, 1.0 / 3.0),
        ] {
            let normal = Vec3::new(x / a, y / c, z / a).normalize();
            for out in [-0.9, 0.0, 0.4, 0.9] {
                let corner = Point3::new(a * x, c * y, a * z) + normal * (out * tol().eps());
                let from = -0.15;
                let sides = [
                    (from * a, corner.x),
                    (from * c, corner.y),
                    (from * a, corner.z),
                ];
                let brick = finished(
                    "brick",
                    brick::<f64>(sides[0], sides[1], sides[2], tol()),
                    tol(),
                );
                let bite: f64 = sides.iter().map(|(lo, hi)| hi - lo).product();
                let at = format!("({a}, {c}), ({x}, {y}, {z}), {out} ε out");
                match topo::subtract(&whole, &brick, tol()) {
                    Ok(_) => {
                        let want = 4.0 / 3.0 * PI * unit - bite;
                        measures(&at, topo::subtract, (&whole, &brick), (want, want));
                        built += 1;
                    }
                    Err(BooleanError::CurvedBooleanUnsupported { kind, .. }) => {
                        assert_eq!(kind, geom::SurfaceKind::Spheroid, "{at}");
                        refused += 1;
                    }
                    Err(other) => panic!("{at}: {other:?}"),
                }
            }
        }
    }
    assert!(built > 6 * refused, "{built} built, {refused} refused");
}

/// The share of a ball past the height `t` of its radius.
fn t3(t: f64) -> f64 {
    (1.0 - t).powi(2) * (2.0 + t) / 4.0
}

/// **A brick wholly inside builds**: the spheroid under ∪, the brick under
/// ∩, nothing under the brick less the spheroid, and a cavity of the
/// brick's volume under the spheroid less it. One wholly clear is a second
/// lump under ∪, and shares nothing.
#[test]
fn a_brick_wholly_inside_or_clear_builds_under_every_op() {
    for radii in radii() {
        let whole = egg(radii);
        let solid = 4.0 / 3.0 * PI * radii.0 * radii.0 * radii.1;
        let unit = radii.0 * radii.0 * radii.1;
        let inside = block(radii, [(-0.3, 0.31), (-0.3, 0.35), (-0.32, 0.3)]);
        let small = 0.61 * 0.65 * 0.62 * unit;
        // Within the spheroid's box, past its wall.
        let clear = block(radii, [(0.7, 0.9), (0.7, 0.9), (0.7, 0.9)]);
        let cube = 0.2_f64.powi(3) * unit;
        for placed in [false, true] {
            let put = |b: &AtRestBody<f64>| if placed { moved(b) } else { b.clone() };
            let (e, i, c) = (&put(&whole), &put(&inside), &put(&clear));
            let at = |op: &str| format!("{radii:?}, moved {placed}: {op}");
            measures(&at("∪ inside"), topo::union, (e, i), (solid, solid));
            measures(&at("∩ inside"), topo::intersect, (e, i), (small, solid));
            measures(
                &at("∖ inside"),
                topo::subtract,
                (e, i),
                (solid - small, solid),
            );
            let none = topo::subtract(i, e, tol());
            assert!(matches!(none, Ok(BooleanResult::Empty)), "{none:?}");
            measures(&at("∪ clear"), topo::union, (e, c), (solid + cube, solid));
            measures(&at("∖ clear"), topo::subtract, (e, c), (solid, solid));
            let none = topo::intersect(e, c, tol());
            assert!(matches!(none, Ok(BooleanResult::Empty)), "{none:?}");
        }
    }
}

/// **The same cuts build over a box**, each finished at rest there. At a
/// fine ε the measure's boxes about a parallel of a spheroid far from round
/// are wider than the band, so only the rounder two are asked.
#[test]
fn a_slab_and_a_brick_build_at_interval() {
    let asked = if tol().eps() > 1e-10 { 6 } else { 2 };
    for (a, c) in radii().take(asked) {
        let whole = finished(
            "egg",
            spheroid_zone::<Interval>((a, c), (-FRAC_PI_2, FRAC_PI_2), Revolution::Full, tol()),
            tol(),
        );
        for (from, to) in [(0.6, 3.0), (-0.3, 0.35)] {
            let wide = if to > 1.0 { 3.0 } else { 0.3 };
            let across = (-wide * a, wide * a);
            let other = finished(
                "block",
                brick::<Interval>(across, (from * c, to * c), across, tol()),
                tol(),
            );
            let at = format!("({a}, {c}) by {from}..{to}");
            for made in [
                topo::union(&whole, &other, tol()),
                topo::intersect(&whole, &other, tol()),
                topo::subtract(&whole, &other, tol()),
            ] {
                let made = made.unwrap_or_else(|e| panic!("{at}: {e:?}"));
                let made = made.body().unwrap_or_else(|| panic!("{at}: empty"));
                let _at_rest = finished(&at, made.body.clone(), tol());
            }
        }
    }
}

/// **What is not built yet refuses typed**, under every op: a rim that is
/// no parallel, however slight its slope, and a curved partner.
///
/// Mutant: an aslant section read as the parallel beside it, which builds
/// a rim off the plane.
#[test]
fn an_aslant_rim_and_a_curved_partner_refuse_typed() {
    let shifted = |b: &AtRestBody<f64>| {
        let by = Affine3::translation(Vec3::new(0.7, 0.1, 0.2));
        let rigid = geom_core::test_support::rigid(&by, tol());
        finished("shifted", topo::transform_rigid(b, &rigid).unwrap(), tol())
    };
    let rod = revolved_about_y(
        [(0.0, -4.0), (0.3, -4.0), (0.3, 4.0), (0.0, 4.0)]
            .map(|(x, y)| (Point2::new(x, y), 0.0))
            .to_vec(),
        Revolution::Full,
        tol(),
    );
    let rod = finished("rod", rod, tol());
    for radii in [(1.0, 1.5), (1.5, 1.0)] {
        let whole = egg(radii);
        let mut poses = Vec::new();
        for tilt in [0.5, 1e-2, 1e4 * tol().eps()] {
            let turn = Affine3::rotation_about_axis(
                Point3::origin(),
                Vec3::new(1.0, 0.2, 0.7).normalize(),
                tilt,
            ) * Affine3::translation(Vec3::new(0.0, 0.3, 0.0));
            let half = brick::<f64>((-9.0, 9.0), (0.0, 9.0), (-9.0, 9.0), tol());
            let rigid = geom_core::test_support::rigid(&turn, tol());
            let half = topo::transform_rigid(&half, &rigid).unwrap();
            poses.push((
                format!("half-space tilted {tilt}"),
                finished("half", half, tol()),
            ));
        }
        for (name, x) in [("off the seam", (-2.0, -0.5)), ("on the seam", (0.5, 2.0))] {
            let across = block(radii, [x, (-0.3, 0.35), (-0.32, 0.3)]);
            poses.push((format!("brick through the wall {name}"), across));
        }
        poses.push(("a ball".into(), shifted(&egg((1.0, 1.0)))));
        poses.push(("a rod".into(), shifted(&rod)));
        poses.push(("a spheroid".into(), shifted(&egg((1.0, 1.5)))));
        for (name, other) in &poses {
            for (op, run) in [
                ("∪", topo::union as Op),
                ("∖", topo::subtract as Op),
                ("∩", topo::intersect as Op),
            ] {
                let at = format!("{radii:?} {op} {name}");
                match run(&whole, other, tol()) {
                    Err(
                        BooleanError::CurvedBooleanUnsupported { .. }
                        | BooleanError::CurvedPierceUnsupported { .. }
                        | BooleanError::GermFrameUnsupported { .. },
                    ) => {}
                    // The rim's image, which says that it is not written yet.
                    Err(e @ BooleanError::ResultInvalid { .. }) => {
                        assert!(format!("{e:?}").contains("gap: Unwritten"), "{at}: {e:?}");
                    }
                    other => panic!("{at}: {other:?}"),
                }
            }
        }
    }
}

/// **A cut spheroid's rim takes no blend and its body no shell**, each
/// refused typed.
#[test]
fn a_blend_and_a_shell_of_a_cut_spheroid_refuse_typed() {
    for radii in [(1.0, 1.5), (1.5, 1.0)] {
        let slab = block(radii, [(-3.0, 3.0), (0.6, 3.0), (-3.0, 3.0)]);
        let cut = topo::subtract(&egg(radii), &slab, tol()).unwrap();
        let cut = finished("cut", cut.body().unwrap().body.clone(), tol());
        let level = 0.6 * radii.1;
        let rim: Vec<_> = cut
            .edges()
            .filter(|(_, e)| {
                let curve = cut.get_curve_geom(e.curve).unwrap();
                let circle = curve.certified().map(|c| c.carrier().clone());
                matches!(circle, Some(Curve3::Circle(k)) if (k.frame().origin().y - level).abs() < 1e-9)
            })
            .map(|(e, _)| e)
            .collect();
        assert!(!rim.is_empty());
        let blended = sweep::blend::fillet_edges(&cut, &rim, 0.05, tol());
        assert!(
            matches!(
                &blended,
                Err(BlendRefusal {
                    error: BlendError::SpineUnsupported { .. },
                    ..
                })
            ),
            "{:?}",
            blended.map(drop)
        );
        let shelled = topo::shell(&cut, 0.05, tol(), geom_core::WorkAllowance::ONE).map(drop);
        let Err(ShellError::Face { error, .. }) = &shelled else {
            panic!("{shelled:?}");
        };
        let of_kind = matches!(
            &**error,
            ReplaceFaceError::Offset {
                error: OffsetError::Spheroid,
                ..
            }
        );
        assert!(of_kind, "{error:?}");
    }
}
