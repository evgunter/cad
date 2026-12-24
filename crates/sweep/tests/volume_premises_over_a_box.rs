//! **A curved face's closed-form premises are decided once, at the
//! scalar its body lives at** (`topo::props`' `Round::certify`,
//! `rederive_faces`).
//!
//! At a scalar that rounds, check 7 reads a volume's sign off an
//! interval re-derivation of the role walk's faces, which runs each
//! closed form again at the interval scalar over the face's geometry
//! lifted. At a scalar whose own sums are enclosures it reads the walk's
//! own sum: run again, the closed form would ask each premise of the
//! value channel alone, where a rim radius less its wall's is `r − r`,
//! as wide as the box.
//!
//! No door builds a curved body over a box today (each refuses at edge
//! certification), so a fixture is built at an exact parameter and its
//! stored geometry restated (`topo::test_support::restate_geometry`):
//! a radius as a boxed parameter, or a datum written wrong.
//!
//! A cone has no row. Its walk refuses over a box at
//! `geom_brep::ChartLoopRead::JunctionClosed` before any premise is read again
//! (`work/nearpoint/a-cones-chart-junction-gap-is-wide-over-a-box-on-its-axial-position.md`),
//! and so do a cylinder bounded by rulings and a sphere of boxed
//! radius, at `geom_brep::MeridianRead::OnSurface`
//! (`work/boxfinish/a-radial-distance-and-a-rulings-azimuth-recover-the-radius-through-a-root.md`)
//! and `geom_brep::SphereFaceRead::CircleFit`
//! (`work/boxfinish/a-spheres-circle-fit-recovers-the-radius-through-a-root.md`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::cell::Cell;
use geom_core::test_support::RawEnds as _;

use geom_core::{
    CertifiedBounds, Interval, ParamSymbol, Point2, Real, RigidMotion, Sym, SymBudget, Tol, Vec3,
};
use sweep::Revolution;
use sweep::test_support::revolved_about_y_at;
use topo::test_support::{
    Stored, closed_form_reads, restate_geometry, seamless_drum, volume_role_reading,
};
use topo::{Body, CertifiedPolicy};

type Boxed = Sym<Interval>;

/// The nominal radius: dyadic, and equal to no other stored number of a
/// fixture, so a stored scalar that reads it is the radius.
const R: f64 = 0.8125;
/// Where the placed fixtures sit along their axis.
const A: f64 = 3.0;

/// One stored value restated: in `arena` (every arena where `None`), a
/// scalar reading `key` becomes `to`.
type Restated<T> = (Option<Stored>, f64, T);

fn near<T: CertifiedBounds>(x: T, key: f64) -> bool {
    (x.lo() - key).abs() <= 1e-12 && (x.hi() - key).abs() <= 1e-12
}

/// `body` with each stored scalar the table names restated, and how
/// many it restated.
fn restated<T: Real + CertifiedBounds>(
    mut body: Body<T>,
    table: &[Restated<T>],
) -> (Body<T>, usize) {
    let hits = Cell::new(0usize);
    restate_geometry(&mut body, |arena, x| {
        for &(only, key, to) in table {
            if only.is_none_or(|a| a == arena) && near(x, key) {
                hits.set(hits.get() + 1);
                return to;
            }
        }
        x
    });
    (body, hits.get())
}

fn boxed<Out>(read: impl FnOnce(&dyn Fn(&str, f64, f64) -> Boxed) -> Out) -> Out {
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    geom_core::sym::with_session(budget, || {
        read(&|name, lo, hi| {
            if lo == hi {
                return Boxed::from_f64(lo);
            }
            Sym::param_over(
                ParamSymbol::new(test_utils::symbol_id(name)),
                Interval::from_bounds(lo, hi),
                lo,
                hi,
            )
        })
    })
    .0
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Wall {
    Cylinder,
    Torus,
    Sphere,
}

/// The wall's body at the nominal, and its table at parameter `p`.
fn fixture<T: CertifiedPolicy + CertifiedBounds>(wall: Wall, p: T, tol: Tol) -> (Body<T>, usize) {
    let c = T::from_f64;
    match wall {
        Wall::Cylinder => restated(
            seamless_drum::<T>(R, 1.0, tol),
            &[(None, R, p), (None, -R, -p)],
        ),
        Wall::Torus => restated(
            revolved_about_y_at::<T>(
                vec![
                    (Point2::new(c(2.0 - R), c(0.0)), c(1.0)),
                    (Point2::new(c(2.0 + R), c(0.0)), c(1.0)),
                ],
                Revolution::Full,
                tol,
            ),
            &[
                (None, R, p),
                (None, -R, -p),
                (None, 2.0 + R, c(2.0) + p),
                (None, 2.0 - R, c(2.0) - p),
                (None, -2.0 - R, c(-2.0) - p),
                (None, -2.0 + R, c(-2.0) + p),
            ],
        ),
        // A half ball, its sphere face bounded by two meridians: a full
        // revolve's ball is one face with no circle for the premise to
        // read.
        Wall::Sphere => restated(
            revolved_about_y_at::<T>(
                vec![
                    (Point2::new(c(0.0), c(A - R)), c(1.0)),
                    (Point2::new(c(0.0), c(A + R)), c(0.0)),
                ],
                Revolution::Partial(c(core::f64::consts::PI)),
                tol,
            ),
            &[
                (None, A, p),
                (None, A + R, p + c(R)),
                (None, A - R, p - c(R)),
            ],
        ),
    }
}

fn nominal(wall: Wall) -> f64 {
    match wall {
        Wall::Cylinder | Wall::Torus => R,
        Wall::Sphere => A,
    }
}

const WALLS: [Wall; 3] = [Wall::Cylinder, Wall::Torus, Wall::Sphere];

/// The premise the closed form run again loses over a box on `wall`.
fn lost(wall: Wall) -> &'static str {
    match wall {
        Wall::Cylinder | Wall::Torus => geom_brep::RimRead::Fit.key(),
        Wall::Sphere => geom_brep::SphereFaceRead::CircleOn.key(),
    }
}

/// A box on the parameter, a tenth wide.
const HALF: f64 = 0.05;

/// The width `wall`'s volume reads at over that box today, rounded up:
/// a reading wider than this has lost something.
fn ceiling(wall: Wall) -> f64 {
    match wall {
        Wall::Cylinder => 1.0959,
        Wall::Torus => 26.768,
        Wall::Sphere => 1.0e-12,
    }
}

/// **A curved wall over a box wider than the band finishes its volume
/// role walk at the symbolic box scalar, and the volume it reads holds
/// every member's**: a seamless cylinder and a torus of boxed radius, a
/// sphere of boxed position, each read at the box's two ends and its
/// middle. A member's volume is its closed form ([`exact`]: the drum
/// `π p²`, the torus `4π² p²`, the half ball `(2/3)π R³` at every
/// position), and it lies in the box's bracket and in the member's own
/// `f64` one.
///
/// Each fixture is one the closed form run again refuses, which the row
/// reads first (`closed_form_reads`), so it cannot pass on a body the
/// change does not touch. The volume is also held to the width it reads
/// at today ([`ceiling`]), since holding every member gets easier as an
/// enclosure widens.
///
/// Red where every scalar reads the re-derivation (the closed form run
/// again over the lifted geometry): the walk refuses
/// `VolumeUncomputable` at `geom_brep::RimRead::Fit` `[-0.1, 0.1]` on the
/// cylinder.
///
/// The bracket held is the sum's value channel
/// (`volume_role_reading`), not the read door's enclosure the certified
/// sign is read off.
#[test]
fn a_boxed_curved_wall_reads_a_volume_that_holds_every_members() {
    let tol = Tol::witness();
    for wall in WALLS {
        let n = nominal(wall);
        let members = [n - HALF, n, n + HALF];
        for p in members {
            let (body, hits) = fixture::<f64>(wall, p, tol);
            assert!(hits > 0, "{wall:?}: the member's table restated nothing");
            let (role, (m_lo, m_hi)) = volume_role_reading(&body, tol)
                .unwrap_or_else(|e| panic!("{wall:?} at f64 {p}: {e:?}"));
            assert_eq!(role, Some(topo::ShellRole::Outer), "{wall:?} at f64 {p}");
            let v = exact(wall, p);
            assert!(
                m_lo <= v + slack(v) && v - slack(v) <= m_hi,
                "{wall:?} at f64 {p}: [{m_lo}, {m_hi}] misses its exact volume {v}"
            );
        }
        boxed(|param| {
            let (body, hits) = fixture::<Boxed>(wall, param("boxed", n - HALF, n + HALF), tol);
            assert!(hits > 0, "{wall:?}: the box's table restated nothing");
            let reads = closed_form_reads(&body, tol).unwrap();
            assert!(
                reads.iter().any(|read| matches!(
                    &read.lifted,
                    Err(refusal) if format!("{refusal:?}").contains(lost(wall))
                )),
                "{wall:?}: the closed form run again refuses no face at {}: {reads:?}",
                lost(wall)
            );
            let (role, (lo, hi)) = volume_role_reading(&body, tol)
                .unwrap_or_else(|e| panic!("{wall:?} over the box: the walk refuses: {e:?}"));
            assert_eq!(role, Some(topo::ShellRole::Outer), "{wall:?} over the box");
            assert!(
                hi - lo <= ceiling(wall),
                "{wall:?}: the box's volume [{lo}, {hi}] is wider than {}",
                ceiling(wall)
            );
            for p in members {
                let v = exact(wall, p);
                assert!(
                    lo <= v + slack(v) && v - slack(v) <= hi,
                    "{wall:?}: the box's volume [{lo}, {hi}] misses member {p}'s exact {v}"
                );
            }
        });
    }
}

/// The exact volume of `wall`'s member at `p`: the drum `π p²` (height
/// 1), the torus `4π² p²` (a circle of radius `p` about a centre 2 from
/// the axis), the half ball `(2/3)π R³` wherever it sits.
fn exact(wall: Wall, p: f64) -> f64 {
    use core::f64::consts::PI;
    match wall {
        Wall::Cylinder => PI * p * p,
        Wall::Torus => 4.0 * PI * PI * p * p,
        Wall::Sphere => 2.0 / 3.0 * PI * R * R * R,
    }
}

/// The few ulps [`exact`]'s own `f64` arithmetic may be off by.
fn slack(v: f64) -> f64 {
    1e-13 * v.abs()
}

/// **Over a box the drum's volume is its walk's own sum**, read at the
/// symbolic box scalar: its caps and its wall summed as the walk took
/// them, which keeps the radius the faces share. Re-derived face by face
/// in interval arithmetic it read `[1.5338833, 2.6297088]`, each cap's
/// term bracketed apart from the wall's; the walk's own sum, read at its
/// ends, is `[1.8213056, 2.3422864]` against the members'
/// `[1.8265340, 2.3370578]`. Red where those ends are the sum's own
/// number's, `[1.7414568, 2.4221352]`.
#[test]
fn a_drums_boxed_volume_is_its_walks_own_sum() {
    let tol = Tol::witness();
    boxed(|param| {
        let (body, _) = fixture::<Boxed>(Wall::Cylinder, param("boxed", R - HALF, R + HALF), tol);
        let (_, (lo, hi)) = volume_role_reading(&body, tol).unwrap();
        let walked = (1.821_305_615_995_204, 2.342_286_397_715_519_3);
        assert!(
            (lo - walked.0).abs() <= 1e-9 && (hi - walked.1).abs() <= 1e-9,
            "the drum's boxed volume reads [{lo}, {hi}], not {walked:?}"
        );
        let (least, most) = (
            exact(Wall::Cylinder, R - HALF),
            exact(Wall::Cylinder, R + HALF),
        );
        assert!(
            lo <= least + slack(least) && most - slack(most) <= hi,
            "the drum's boxed volume [{lo}, {hi}] misses a member of [{least}, {most}]"
        );
    });
}

/// **Where both read, the walk's sums are the closed form run again**:
/// every curved face's flux and area, over a box an eighth of `ε` wide
/// (inside the band, so the lifted run decides its premises). At the
/// interval scalar the two agree to the bit, since the walk's sums are
/// that arithmetic. At the symbolic box scalar a sum is read at its
/// expression's ends (ERROR-DESIGN E12), which the lifted run, an
/// interval arithmetic, does not have: the walked reading lies inside the
/// lifted one, and meets the enclosure each member's own `f64` body reads.
///
/// Red where the walk's sums at an enclosing scalar drift from the
/// closed form's arithmetic (`topo::test_support::closed_form_reads`
/// lifts them as they stand).
#[test]
fn the_walks_sums_are_the_closed_form_run_again_where_both_read() {
    let tol = Tol::witness();
    let half = 0.125 * tol.eps();
    let same = |what: &str, reads: Vec<topo::test_support::ClosedFormRead>| {
        assert!(!reads.is_empty(), "{what}: no curved closed-form face");
        for read in reads {
            let lifted = read
                .lifted
                .unwrap_or_else(|e| panic!("{what}: the lifted run refuses in band: {e:?}"));
            let walked = read.walked.expect("an exact-witness scalar reads the walk");
            for (walked, lifted) in walked.iter().zip(lifted) {
                assert!(
                    walked.0.to_bits() == lifted.0.to_bits()
                        && walked.1.to_bits() == lifted.1.to_bits(),
                    "{what} {:?}: walked {walked:?}, lifted {lifted:?}",
                    read.face
                );
            }
        }
    };
    let inside = |what: &str,
                  reads: Vec<topo::test_support::ClosedFormRead>,
                  members: &[Vec<topo::test_support::ClosedFormRead>]| {
        assert!(!reads.is_empty(), "{what}: no curved closed-form face");
        for (at, read) in reads.iter().enumerate() {
            let lifted = read
                .lifted
                .as_ref()
                .expect("the lifted run decides in band");
            let walked = read.walked.expect("an exact-witness scalar reads the walk");
            for (k, (walked, lifted)) in walked.iter().zip(lifted).enumerate() {
                assert!(
                    lifted.0 <= walked.0 && walked.0 <= walked.1 && walked.1 <= lifted.1,
                    "{what} {:?}: walked {walked:?} leaves lifted {lifted:?}",
                    read.face
                );
                for member in members {
                    assert_eq!(member[at].face, read.face, "{what}: one face, one key");
                    let member = member[at].lifted.as_ref().expect("a member reads")[k];
                    assert!(
                        walked.0 <= member.1 && member.0 <= walked.1,
                        "{what} {:?}: walked {walked:?} misses the member {member:?}",
                        read.face
                    );
                }
            }
        }
    };
    for wall in WALLS {
        let n = nominal(wall);
        let members = [n - half, n, n + half].map(|p| {
            let (body, _) = fixture::<f64>(wall, p, tol);
            closed_form_reads(&body, tol).unwrap()
        });
        let (body, _) = fixture::<Interval>(wall, Interval::from_bounds(n - half, n + half), tol);
        same(
            &format!("{wall:?} at the interval scalar"),
            closed_form_reads(&body, tol).unwrap(),
        );
        boxed(|param| {
            let (body, _) = fixture::<Boxed>(wall, param("narrow", n - half, n + half), tol);
            inside(
                &format!("{wall:?} at the symbolic scalar"),
                closed_form_reads(&body, tol).unwrap(),
                &members,
            );
        });
        let (body, _) = fixture::<f64>(wall, n, tol);
        assert!(
            closed_form_reads(&body, tol)
                .unwrap()
                .iter()
                .all(|read| read.walked.is_none() && read.lifted.is_ok()),
            "{wall:?}: `f64` rounds, so its faces are read by the closed form run again"
        );
    }
}

/// **At a scalar that rounds, the certified volume is the closed form
/// run again at the interval scalar**, not the walk's rounded sums: a
/// torus and a sphere at `f64`, every face of each curved and in closed
/// form, read a volume as wide as the same body's at the interval
/// scalar, whose width is that arithmetic's rounding.
///
/// Red where a scalar that rounds reads its walk's own sum: the `f64`
/// volume is then the walk's one rounded sum, an ulp wide.
#[test]
fn a_rounding_scalars_volume_is_the_closed_form_run_again() {
    let tol = Tol::witness();
    // The whole ball, every face curved: the half ball the other rows
    // read carries a plane face.
    fn whole<T: CertifiedPolicy + CertifiedBounds>(wall: Wall, p: T, tol: Tol) -> Body<T> {
        match wall {
            Wall::Sphere => sweep::test_support::ball_poled_y::<T>(
                T::from_f64(R),
                Vec3::new(T::from_f64(0.0), p, T::from_f64(0.0)),
                tol,
            ),
            _ => fixture::<T>(wall, p, tol).0,
        }
    }
    for wall in [Wall::Torus, Wall::Sphere] {
        let n = nominal(wall);
        let width = |(_, (lo, hi)): (Option<topo::ShellRole>, (f64, f64))| hi - lo;
        let rounded = width(volume_role_reading(&whole::<f64>(wall, n, tol), tol).unwrap());
        let body = whole::<Interval>(wall, Interval::from_f64(n), tol);
        let enclosed = width(volume_role_reading(&body, tol).unwrap());
        assert!(
            enclosed > 0.0,
            "{wall:?}: the interval scalar's volume is a point"
        );
        assert!(
            rounded >= 0.5 * enclosed,
            "{wall:?}: the f64 volume is {rounded:e} wide, the interval scalar's {enclosed:e}"
        );
    }
}

/// How far a false premise's datum is written off: a thousandth, far
/// past the band at every `ε` row.
const OFF: f64 = 1.0e-3;

/// The seamless drum placed off the origin, so its axis has coordinates
/// no other datum shares.
fn placed_drum<T: CertifiedPolicy + CertifiedBounds>(tol: Tol) -> Body<T> {
    let c = T::from_f64;
    topo::transform_rigid(
        &seamless_drum::<T>(R, 1.0, tol),
        &RigidMotion::translation(Vec3::new(c(7.0), c(11.0), c(13.0))).unwrap(),
    )
    .unwrap()
}

/// A half cylinder through the revolve door: its wall is a face bounded
/// by rulings, the far one at `x = −R`. (A full revolve's wall is one
/// face whose one seam sits at `x = R`, beside the rims' radius.)
fn ruled_cylinder<T: CertifiedPolicy + CertifiedBounds>(tol: Tol) -> Body<T> {
    let c = T::from_f64;
    let at = |x: f64, y: f64| (Point2::new(c(x), c(y)), c(0.0));
    revolved_about_y_at::<T>(
        vec![at(0.0, 0.0), at(R, 0.0), at(R, 1.0), at(0.0, 1.0)],
        Revolution::Partial(c(core::f64::consts::PI)),
        tol,
    )
}

/// A body whose premise `named` is false by [`OFF`], with the radius
/// `r` where its scalar boxes one.
fn false_premise<T: CertifiedPolicy + CertifiedBounds>(
    named: &str,
    r: T,
    tol: Tol,
) -> (Body<T>, usize) {
    let c = T::from_f64;
    match named {
        // The wall's radius is not its rims'.
        n if n == geom_brep::RimRead::Fit.key() => restated(
            seamless_drum::<T>(R, 1.0, tol),
            &[
                (Some(Stored::Surface), R, r + c(OFF)),
                (None, R, r),
                (None, -R, -r),
            ],
        ),
        // Both rims' centres stand off the wall's axis.
        n if n == geom_brep::CylinderFaceRead::CircleOffAxis.key() => restated(
            placed_drum::<T>(tol),
            &[
                (Some(Stored::Curve), 7.0, c(7.0 + OFF)),
                (None, R, r),
                (None, 7.0 + R, c(7.0) + r),
            ],
        ),
        // One ruling stands outside the wall.
        n if n == geom_brep::MeridianRead::OnSurface.key() => restated(
            ruled_cylinder::<T>(tol),
            &[(Some(Stored::Curve), -R, c(-R - OFF))],
        ),
        other => panic!("no fixture for {other}"),
    }
}

/// A refusal's kind and the premise it names.
fn refusal_of<V: core::fmt::Debug>(read: &Result<V, topo::MassPropsError>) -> (String, String) {
    let Err(refusal) = read else {
        return ("reads".into(), format!("{read:?}"));
    };
    let text = format!("{refusal:?}");
    let kind = ["Escalated", "OffSurface", "NotIsoRectangle"]
        .into_iter()
        .find(|kind| text.contains(kind))
        .unwrap_or("other");
    let named = text
        .split('"')
        .find(|part| geom_brep::props::decided_by_props(part));
    (kind.into(), named.unwrap_or("none").into())
}

/// **A face whose premise is false at every member is refused at every
/// scalar, the premise named, with the refusal's kind as it is today**:
/// a wall whose radius is not its rims' (`geom_brep::RimRead::Fit`), rims whose
/// centres stand off the axis (`geom_brep::CylinderFaceRead::CircleOffAxis`) and a
/// ruling off the wall (`geom_brep::MeridianRead::OnSurface`), each by a
/// thousandth.
///
/// At an exact parameter (`f64`, the interval scalar, the symbolic
/// scalar) the refusal is definite, `OffSurface`. Over a box on the
/// radius a tenth wide, at the interval scalar it is `Escalated`: the
/// margin reads on the value channel as wide as the box. At the
/// symbolic scalar the read door reads the margin's expression, a
/// nonzero constant over the box, and the refusal is definite again. The
/// wall off its rims is read there at the interval scalar and at the
/// symbolic one; the rims off the axis at the symbolic one only, since
/// the interval scalar refuses the true `geom_brep::RimRead::Fit` first. The ruling is read at an exact parameter only, since a ruled
/// wall's true premise is not yet read over a box (the module's last
/// paragraph).
///
/// `geom_brep::RimRead::CenterOnAxis` has no row of its own: it measures the
/// rim centre's distance from the axis, the quantity
/// `geom_brep::CylinderFaceRead::CircleOffAxis` is asked for first, so no body is
/// false on it alone.
///
/// Red, for each premise, where `cylinder_boundary` does not ask it
/// (its `require_zero` taken out): the body reads a volume; and where a
/// refusal's kind moves at any scalar or box.
#[test]
fn a_false_premise_is_refused_at_every_scalar() {
    let tol = Tol::witness();
    let refused = |what: &str, named: &str, kind: &str, read| {
        assert_eq!(
            refusal_of(&read),
            (kind.to_owned(), named.to_owned()),
            "{what}, false on {named}: {read:?}"
        );
    };
    // Each premise with its kind over the box at the interval scalar and
    // at the symbolic one, where it is read there.
    for (named, at_interval, at_symbolic) in [
        (
            geom_brep::RimRead::Fit.key(),
            Some("Escalated"),
            Some("OffSurface"),
        ),
        (
            geom_brep::CylinderFaceRead::CircleOffAxis.key(),
            None,
            Some("OffSurface"),
        ),
        (geom_brep::MeridianRead::OnSurface.key(), None, None),
    ] {
        let (body, hits) = false_premise::<f64>(named, R, tol);
        assert!(hits > 0, "{named}: the table restated nothing");
        refused("f64", named, "OffSurface", volume_role_reading(&body, tol));
        let (body, _) = false_premise::<Interval>(named, Interval::from_f64(R), tol);
        refused(
            "the interval scalar, exact",
            named,
            "OffSurface",
            volume_role_reading(&body, tol),
        );
        boxed(|param| {
            let (body, _) = false_premise::<Boxed>(named, param("exact", R, R), tol);
            refused(
                "the symbolic scalar, exact",
                named,
                "OffSurface",
                volume_role_reading(&body, tol),
            );
        });
        if let Some(kind) = at_interval {
            let r = Interval::from_bounds(R - HALF, R + HALF);
            let (body, _) = false_premise::<Interval>(named, r, tol);
            refused(
                "the interval scalar over the box",
                named,
                kind,
                volume_role_reading(&body, tol),
            );
        }
        if let Some(kind) = at_symbolic {
            boxed(|param| {
                let (body, _) =
                    false_premise::<Boxed>(named, param("boxed", R - HALF, R + HALF), tol);
                refused(
                    "the symbolic scalar over the box",
                    named,
                    kind,
                    volume_role_reading(&body, tol),
                );
            });
        }
    }
}

/// **A rim that fits its wall only at the nominal is not accepted over a
/// box that separates them**: the rims' radius and the wall's are two
/// parameters over one box. Their difference is no identity, so the
/// symbolic scalar leaves `geom_brep::RimRead::Fit` open, and the walk refuses
/// before anything is read off it. The same body at the nominal, where
/// the two are equal, reads its volume.
///
/// Red where an undecided premise passes at the walk's scalar
/// (`require_zero` taking an escalation as zero): the body reads a
/// volume over the box.
#[test]
fn a_rim_that_fits_only_at_the_nominal_is_not_accepted_over_a_box() {
    let tol = Tol::witness();
    let table = |rims: Boxed, wall: Boxed| {
        [
            (Some(Stored::Surface), R, wall),
            (None, R, rims),
            (None, -R, -rims),
        ]
    };
    boxed(|param| {
        let (body, hits) = restated(
            seamless_drum::<Boxed>(R, 1.0, tol),
            &table(param("exact", R, R), param("exact", R, R)),
        );
        assert!(hits > 0, "the table restated nothing");
        assert!(
            volume_role_reading(&body, tol).is_ok(),
            "equal at the nominal, the body reads its volume"
        );
        let (body, _) = restated(
            seamless_drum::<Boxed>(R, 1.0, tol),
            &table(
                param("rims", R - HALF, R + HALF),
                param("wall", R - HALF, R + HALF),
            ),
        );
        let read = volume_role_reading(&body, tol);
        let Err(refusal) = &read else {
            panic!("two radii over one box read a volume: {read:?}");
        };
        let text = format!("{refusal:?}");
        assert!(
            text.contains("Escalated") && text.contains(geom_brep::RimRead::Fit.key()),
            "refused, but not as an open geom_brep::RimRead::Fit: {text}"
        );
    });
}
