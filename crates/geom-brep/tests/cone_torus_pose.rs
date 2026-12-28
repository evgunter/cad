//! **Cone × torus off the axis** (`geom_brep::ConeTorusPose`,
//! `ssi::cone_torus_ssi`): the pose's readings against oracles that do
//! not read them.
//!
//! - A **tangent** pose is built in closed form: a torus whose core
//!   passes through the point `r` along a generator's normal, square to
//!   it there, touches the cone at the generator's point, where both
//!   residuals vanish and the normals are opposite. The gap decides it
//!   `Zero`, and the same torus moved off along the normal reads clear.
//! - The **apex** on the torus is read against the torus's own residual
//!   round the cone's two small circles about the apex: it changes sign
//!   there exactly where the cone crosses the torus at the apex, a node,
//!   and holds one sign where the apex is an isolated touch.
//! - A **crossing** pose (the meridian triangle's cone against its
//!   torus) and a **clear** one are marched, every sampled point of each
//!   certified branch read on both surfaces by the oracle's own forms,
//!   and the clear one's torus sampled whole against the cone.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/pair_section/cone_torus.rs",
    "crates/geom-brep/src/pair_section/gap.rs",
    "crates/geom-brep/tests/shared/",
    "crates/geom/src/surfaces/cone_slope.rs",
    "crates/geom-core/src/exact.rs",
];

use core::f64::consts::{FRAC_PI_4, FRAC_PI_6, TAU};
use geom::Surface;
use geom_brep::ssi::{self, SsiError};
use geom_brep::{
    ApexContact, Components, ConeTorusPose, KtStance, PairPose, SectionError, SectionRead, TorusGap,
};
use geom_core::{Point3, Vec3};

use crate::shared::tol::band;

fn p(x: f64, y: f64, z: f64) -> Point3<f64> {
    Point3::new(x, y, z)
}

fn cone(apex: Point3<f64>, axis: Vec3<f64>, half_angle: f64) -> Surface<f64> {
    let axis = axis.normalize();
    Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(apex, axis, axis.orthonormal_basis().0),
        geom::ConeSlope::fixture_half_angle(half_angle),
    ))
}

fn torus(center: Point3<f64>, axis: Vec3<f64>, big: f64, small: f64) -> Surface<f64> {
    let axis = axis.normalize();
    Surface::Torus {
        frame: geom::Frame::new(center, axis, axis.orthonormal_basis().0),
        ring: geom::RingTorus::fixture(big, small, geom_core::Tol::witness()),
    }
}

/// The oracle's torus residual: distance from the core circle less `r`.
fn torus_distance(t: &Surface<f64>, q: Point3<f64>) -> f64 {
    let Surface::Torus { frame, ring } = *t else {
        unreachable!()
    };
    let major_radius = ring.major_radius();
    let minor_radius = ring.minor_radius();
    let (c, a) = (frame.origin(), frame.axis().normalize());
    let w = q - c;
    let h = w.dot(a);
    let rho = (w - a * h).norm();
    ((rho - major_radius).powi(2) + h.powi(2)).sqrt() - minor_radius
}

/// The oracle's double-cone residual, its elevation
/// `ρ cos α − |h| sin α`, the signed distance from the double cone.
fn cone_elevation(k: &Surface<f64>, q: Point3<f64>) -> f64 {
    let Surface::Cone(cone) = *k else {
        unreachable!()
    };
    let slope = cone.slope();
    let (apex, d) = (cone.apex(), cone.axis().normalize());
    let w = q - apex;
    let h = w.dot(d);
    let rho = (w - d * h).norm();
    rho * slope.cos() - h.abs() * slope.sin()
}

fn decided(k: &Surface<f64>, t: &Surface<f64>) -> ConeTorusPose<f64> {
    ConeTorusPose::decide(k, t, band())
        .expect("a cone and a torus")
        .unwrap_or_else(|e| panic!("the pose refused: {e:?}"))
}

fn gap(pose: &ConeTorusPose<f64>) -> TorusGap<f64> {
    match pose.stance() {
        KtStance::Apart(gap) => gap,
        other => panic!("not an apart pose: {other:?}"),
    }
}

/// The tangent fixture: cone apex at the origin about `z`, `α = 30°`;
/// the generator point `x` at slant `3` in the `xz` half-plane, its
/// outward normal `n`; the torus `R = 2`, `r = 1/2` whose core passes
/// through `x + (r + lift)·n`, square there to `n` and to `y`, its centre
/// `R` back along `n`. `lower` mirrors it through `z = 0`, onto the
/// lower nappe, where the sweep's other branch (`ρ cos α + h sin α`)
/// reads it.
fn tangent_fixture(lift: f64, lower: bool) -> (Surface<f64>, Surface<f64>, Point3<f64>, Vec3<f64>) {
    let alpha = FRAC_PI_6;
    let (s, c) = alpha.sin_cos();
    let m = if lower { -1.0 } else { 1.0 };
    let x = p(3.0 * s, 0.0, m * 3.0 * c);
    let n = Vec3::new(c, 0.0, -m * s);
    let (big, small) = (2.0, 0.5);
    let core = x + n * (small + lift);
    let center = core - n * big;
    let axis = n.cross(Vec3::unit_y());
    (
        cone(Point3::origin(), Vec3::unit_z(), alpha),
        torus(center, axis, big, small),
        x,
        n,
    )
}

/// **A torus built tangent to the cone reads `Zero` on its gap**, on
/// either nappe (so on each of the sweep's two branches) and in either
/// order, and the door refuses it as the pair's tangency before
/// any rung; lifted off along the normal it reads transverse. The
/// oracle checks the contact itself: both residuals vanish at `x` and
/// the torus's normal there is the cone's, reversed.
#[test]
fn a_torus_built_tangent_to_the_cone_reads_its_gap_zero() {
    for lower in [false, true] {
        tangent_row(lower);
    }
}

fn tangent_row(lower: bool) {
    let (k, t, x, n) = tangent_fixture(0.0, lower);
    assert!(
        torus_distance(&t, x).abs() < 1e-14 && cone_elevation(&k, x).abs() < 1e-14,
        "the oracle: the contact point lies on both"
    );
    for pose in [decided(&k, &t), decided(&t, &k)] {
        assert!(
            matches!(gap(&pose), TorusGap::Tangent { .. }),
            "the tangent torus (lower nappe: {lower}) reads its gap Zero: {:?}",
            pose.stance()
        );
        assert!(pose.tangency().is_some(), "the pose names its tangency");
    }
    let domain = PairPose::ConeTorus(decided(&k, &t)).domain();
    let got = ssi::cone_torus_ssi(&k, &t, domain, band());
    assert!(
        matches!(
            got,
            Err(SsiError::PairTangent {
                pair: ssi::TangentPair::ConeTorus,
                ..
            })
        ),
        "the door refuses the tangency before any rung: {got:?}"
    );
    let (k, t, _, _) = tangent_fixture(0.05, lower);
    assert!(
        (torus_distance(&t, x) - 0.05).abs() < 1e-14 && cone_elevation(&k, x + n * 0.5) > 0.0,
        "the oracle: the lifted torus stands its lift off the contact"
    );
    assert!(
        matches!(gap(&decided(&k, &t)), TorusGap::Transverse),
        "the lifted torus reads transverse"
    );
}

/// How the torus's residual changes sign round the cone's two circles of
/// slant `slant` about the apex: the number of sign changes on each.
fn sign_changes_about_apex(k: &Surface<f64>, t: &Surface<f64>, slant: f64) -> [usize; 2] {
    let Surface::Cone(cone) = *k else {
        unreachable!()
    };
    let (apex, d) = (cone.apex(), cone.axis().normalize());
    let (u, v) = d.orthonormal_basis();
    let (s, c) = cone.slope().sin_cos();
    let mut changes = [0; 2];
    for (nappe, sense) in [1.0, -1.0].into_iter().enumerate() {
        let at = |k: usize| {
            let phi = TAU * k as f64 / 4096.0;
            let q = apex + d * (sense * slant * c) + (u * phi.cos() + v * phi.sin()) * (slant * s);
            torus_distance(t, q).signum()
        };
        changes[nappe] = (0..4096).filter(|&k| at(k) != at(k + 1)).count();
    }
    changes
}

/// **An apex on the torus is a node where the torus crosses the cone
/// there, a touch where it does not.** Torus `R = 2`, `r = 1` about `z`,
/// the apex on its outer equator `(3, 0, 0)`: a cone about `z` (its
/// rulings in the tangent plane `x = 3`) is a node, one about `x` (the
/// tangent plane meets it at the apex alone) a touch. The oracle: the
/// torus's residual round the cone's small circles about the apex
/// changes sign four times in all at the node, never at the touch. The
/// section refuses typed, naming which, and the door does not march it.
#[test]
fn an_apex_on_the_torus_reads_node_or_touch_as_the_torus_crosses_it() {
    let t = torus(Point3::origin(), Vec3::unit_z(), 2.0, 1.0);
    let apex = p(3.0, 0.0, 0.0);
    // `|d·n|` for a cone axis in the `xz` plane `q` along the normal
    // `x̂`: the form's threshold is `sin α = 1/2`, so rows just either
    // side of it pin the threshold (`cos α` there would read both a
    // node).
    let tilted = |q: f64| Vec3::new(q, 0.0, (1.0 - q * q).sqrt());
    for (name, axis, node) in [
        ("node", Vec3::unit_z(), true),
        ("touch", Vec3::unit_x(), false),
        ("node just inside sin α", tilted(0.45), true),
        ("touch just past sin α", tilted(0.55), false),
    ] {
        let k = cone(apex, axis, FRAC_PI_6);
        let changes = sign_changes_about_apex(&k, &t, 1e-3);
        assert_eq!(
            changes.iter().sum::<usize>() == 4,
            node,
            "{name}: the oracle's sign changes {changes:?}"
        );
        let pose = decided(&k, &t);
        let read = match pose.stance() {
            KtStance::Apex(ApexContact::Node) => true,
            KtStance::Apex(ApexContact::Touch) => false,
            other => panic!("{name}: not an apex pose: {other:?}"),
        };
        assert_eq!(read, node, "{name}: the pose's form");
        assert!(
            pose.tangency().is_none(),
            "{name}: no apex contact is a tangency"
        );
        let section = geom_brep::pair_section(&k, &t, None, None::<geom_core::NoLane>, band());
        assert!(
            matches!(section, Err(SectionError::RoutesToGeneralRung { .. })),
            "{name}: the section refuses typed: {section:?}"
        );
        let got = ssi::cone_torus_ssi(&k, &t, PairPose::ConeTorus(pose).domain(), band());
        assert!(
            matches!(got, Err(SsiError::UnsupportedCertificate { .. })),
            "{name}: the door does not march it: {got:?}"
        );
    }
}

/// **A ruling in the torus's tangent plane at the apex refuses**, as
/// contact of higher order (C5's node clause: a degenerate form refuses),
/// never as a tangency: the pose refuses `ApexRuling`, the section value
/// refuses it as not built, the C5 gate does not serve it, and the door
/// does not march it. The cone's axis makes `|d·n| = sin α` with the
/// torus's normal at the apex.
#[test]
fn a_ruling_in_the_tangent_plane_at_the_apex_refuses() {
    let t = torus(Point3::origin(), Vec3::unit_z(), 2.0, 1.0);
    let (s, c) = FRAC_PI_6.sin_cos();
    let k = cone(p(3.0, 0.0, 0.0), Vec3::new(s, 0.0, c), FRAC_PI_6);
    let pose = ConeTorusPose::decide(&k, &t, band()).expect("a cone and a torus");
    assert!(
        matches!(pose, Err(geom_brep::ConeTorusRefusal::ApexRuling { .. })),
        "the pose refuses the ruling: {pose:?}"
    );
    let section = geom_brep::pair_section(&k, &t, None, None::<geom_core::NoLane>, band());
    assert!(
        matches!(section, Err(SectionError::RoutesToGeneralRung { .. })),
        "the section refuses it as not built: {section:?}"
    );
    let reach = geom_brep::Reach::Ball(geom_brep::ExtentBall::of_covered(t.cover().as_ref().ok()));
    let gate = geom_brep::intersect::route_pose(&k, &t, &reach, band());
    assert!(
        matches!(&gate, Ok(r) if !r.implemented),
        "the gate does not serve it: {gate:?}"
    );
    let domain = geom_brep::ssi::SsiDomain {
        center: Point3::origin(),
        half_extent: 3.5,
        extent: 7.0,
        floor_scale: 1.0,
    };
    let got = ssi::cone_torus_ssi(&k, &t, domain, band());
    assert!(
        matches!(got, Err(SsiError::UnsupportedCertificate { .. })),
        "the door does not march it: {got:?}"
    );
}

/// The torus `R = 2`, `r = 1` about `z` at `(0, 0, 2)`, and a cone at
/// the origin whose axis is tilted `tilt` off `z` and whose apex stands
/// `e` off the torus's axis along `x`.
fn near_coaxial(tilt: f64, e: f64) -> (Surface<f64>, Surface<f64>) {
    (
        cone(p(e, 0.0, 0.0), Vec3::new(tilt, 0.0, 1.0), FRAC_PI_4),
        torus(p(0.0, 0.0, 2.0), Vec3::unit_z(), 2.0, 1.0),
    )
}

/// **The axis is read over the torus's ball, the tilt and the offset in
/// the band.** A tilt that reads `Zero` at the lever over the torus's
/// ball (`2(R + r)` from a pivot at its centre) and no offset is the
/// coaxial pose, its slack the swing that tilt moves the cone by across
/// the ball, nonzero; the turn of the coaxial arm's own reading (the
/// torus centre's station along the axis from the pivot, times `sin²`)
/// adds to it. With an offset in the band beside that swing the pose is
/// undecided on the axis. Red where the tilt or the swing is dropped,
/// or read at another lever.
#[test]
fn a_tilt_and_an_offset_in_the_band_read_the_axis_pose() {
    let zero = band().zero();
    let lever = 2.0 * 3.0;
    let tilt = 0.4 * zero / lever;
    let (k, t) = near_coaxial(tilt, 0.0);
    match decided(&k, &t).stance() {
        KtStance::Coaxial { slack } => assert!(
            slack > 0.0 && slack < zero,
            "the coaxial slack is the tilt's swing, in the band: {slack:e}"
        ),
        other => panic!("a tilt in the band reads coaxial: {other:?}"),
    }
    let (k, t) = near_coaxial(tilt, 0.9 * zero);
    let got = ConeTorusPose::decide(&k, &t, band()).expect("a cone and a torus");
    assert!(
        matches!(
            got,
            Err(geom_brep::ConeTorusRefusal::Undecided {
                question: geom_brep::KtQuestion::Axis,
                ..
            })
        ),
        "an offset in the band beside the swing is undecided on the axis: {got:?}"
    );
    // Well past the band the same tilt is a general pose, marched.
    let (k, t) = near_coaxial(1e3 * zero, 0.0);
    assert!(
        matches!(decided(&k, &t).stance(), KtStance::Apart(_)),
        "a tilt past the band is the general pose"
    );
}

/// **A coaxial cone is the closed form's**: the section value reads it
/// elsewhere, and the door does not march it.
#[test]
fn a_coaxial_cone_is_read_elsewhere() {
    let t = torus(p(0.0, 0.0, 1.0), Vec3::unit_z(), 2.0, 0.5);
    let k = cone(Point3::origin(), Vec3::unit_z(), FRAC_PI_4);
    let pose = decided(&k, &t);
    assert!(
        matches!(pose.stance(), KtStance::Coaxial { .. }),
        "{:?}",
        pose.stance()
    );
    let read = geom_brep::pair_section(&k, &t, None, None::<geom_core::NoLane>, band());
    assert!(matches!(read, Ok(SectionRead::Elsewhere(_))), "{read:?}");
    let got = ssi::cone_torus_ssi(&k, &t, PairPose::ConeTorus(pose).domain(), band());
    assert!(matches!(got, Err(SsiError::WrongLane { .. })), "{got:?}");
}

/// The worst of each oracle residual over every certified branch.
fn worst(out: &geom_brep::SsiOutcome, k: &Surface<f64>, t: &Surface<f64>) -> [f64; 2] {
    let mut worst = [0.0f64; 2];
    for branch in &out.branches {
        let (t0, t1) = branch.params();
        for i in 0..=256 {
            let q = branch.carrier().eval(t0 + (t1 - t0) * f64::from(i) / 256.0);
            worst[0] = worst[0].max(cone_elevation(k, q).abs());
            worst[1] = worst[1].max(torus_distance(t, q).abs());
        }
    }
    worst
}

/// **The traced oracle's count**: the components of the double cone's
/// zero set on the torus `R`, `r` about `y` at the origin, read on its
/// own chart `(φ, θ)` (the core angle in the `xz` plane, the tube angle)
/// as the connected runs of grid cells whose corners' elevations change
/// sign, the chart's two periods joined. It reads no pose and no march.
fn zero_set_components(k: &Surface<f64>, big: f64, small: f64) -> usize {
    let (n, m) = (720usize, 360usize);
    let g = |i: usize, j: usize| {
        let (phi, theta) = (
            TAU * (i % n) as f64 / n as f64,
            TAU * (j % m) as f64 / m as f64,
        );
        let rho = big + small * theta.cos();
        cone_elevation(k, p(rho * phi.cos(), small * theta.sin(), rho * phi.sin())) > 0.0
    };
    let signs: Vec<Vec<bool>> = (0..=n)
        .map(|i| (0..=m).map(|j| g(i, j)).collect())
        .collect();
    let crossed = |i: usize, j: usize| {
        let c = [
            signs[i][j],
            signs[i + 1][j],
            signs[i][j + 1],
            signs[i + 1][j + 1],
        ];
        c.iter().any(|&b| b) && c.iter().any(|&b| !b)
    };
    let mut parent: Vec<usize> = (0..n * m).collect();
    fn find(parent: &mut [usize], x: usize) -> usize {
        let mut r = x;
        while parent[r] != r {
            r = parent[r];
        }
        let mut y = x;
        while parent[y] != r {
            let next = parent[y];
            parent[y] = r;
            y = next;
        }
        r
    }
    let cells: Vec<bool> = (0..n * m).map(|c| crossed(c / m, c % m)).collect();
    for c in 0..n * m {
        if !cells[c] {
            continue;
        }
        let (i, j) = (c / m, c % m);
        for (di, dj) in [(1, 0), (0, 1), (1, 1), (1, m - 1)] {
            let d = ((i + di) % n) * m + (j + dj) % m;
            if cells[d] {
                let (a, b) = (find(&mut parent, c), find(&mut parent, d));
                parent[a] = b;
            }
        }
    }
    let mut roots: Vec<usize> = (0..n * m)
        .filter(|&c| cells[c])
        .map(|c| find(&mut parent, c))
        .collect();
    roots.sort_unstable();
    roots.dedup();
    roots.len()
}

/// **The meridian triangle's cone crosses its torus, marched and
/// certified.** The torus `R = 2`, `r = 1` about `y`; the cone of the
/// triangle's edge from `(1, 0)` to `(1/2, 1/2)` revolved about the line
/// through `(2, 0, 0)` along `z`: apex `(2, 0, 1)`, `α = 45°`, its rim
/// circle the torus's meridian circle at `(2, 0, 0)`. The pose is apart
/// and transverse, the section marched; every branch certifies, its
/// samples on both surfaces by the oracle's forms, their count the
/// traced oracle's ([`zero_set_components`]), and one of them is that
/// meridian circle.
#[test]
fn the_meridian_triangles_cone_crosses_its_torus_certified() {
    let t = torus(Point3::origin(), Vec3::unit_y(), 2.0, 1.0);
    let k = cone(p(2.0, 0.0, 1.0), -Vec3::unit_z(), FRAC_PI_4);
    let pose = decided(&k, &t);
    assert!(
        matches!(gap(&pose), TorusGap::Transverse),
        "{:?}",
        pose.stance()
    );
    let read = geom_brep::pair_section(&k, &t, None, None::<geom_core::NoLane>, band());
    let Ok(SectionRead::Built(section)) = read else {
        panic!("built: {read:?}")
    };
    assert!(matches!(section.components(), Components::Marched));
    {
        let out = ssi::cone_torus_ssi(&k, &t, section.pose().domain(), band())
            .unwrap_or_else(|e| panic!("the door marches the crossing: {e}"));
        eprintln!(
            "the meridian cone: {} branches, {} cells examined",
            out.branches.len(),
            out.exhaustiveness.examined
        );
        let traced = zero_set_components(&k, 2.0, 1.0);
        assert_eq!(
            out.branches.len(),
            traced,
            "the march finds every component the traced oracle does"
        );
        let [wk, wt] = worst(&out, &k, &t);
        assert!(
            wk <= band().zero() && wt <= band().zero(),
            "sampled residuals {wk:e} (cone), {wt:e} (torus) past the band"
        );
        let on_meridian = |q: Point3<f64>| {
            q.z.abs() <= band().zero()
                && ((q - p(2.0, 0.0, 0.0)).norm() - 1.0).abs() <= band().zero()
        };
        assert!(
            out.branches.iter().any(|b| {
                let (t0, t1) = b.params();
                (0..=64)
                    .all(|i| on_meridian(b.carrier().eval(t0 + (t1 - t0) * f64::from(i) / 64.0)))
            }),
            "one branch is the meridian circle"
        );
    }
}

/// **A cone clear of the torus finds nothing, accounted.** A tilted cone
/// standing off a torus: the oracle samples the whole torus and finds
/// the cone's elevation one-signed and clear of zero; the pose reads
/// transverse, and the door marches no branch.
#[test]
fn a_cone_clear_of_the_torus_finds_nothing() {
    let t = torus(Point3::origin(), Vec3::unit_z(), 2.0, 0.5);
    let k = cone(p(8.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 1.0), FRAC_PI_6);
    let Surface::Torus { frame, .. } = t else {
        unreachable!()
    };
    let (u, v) = (frame.u_ref(), frame.axis().cross(frame.u_ref()));
    let least = (0..256)
        .flat_map(|i| (0..64).map(move |j| (i, j)))
        .map(|(i, j)| {
            let (phi, theta) = (TAU * f64::from(i) / 256.0, TAU * f64::from(j) / 64.0);
            let radial = u * phi.cos() + v * phi.sin();
            let q = Point3::origin()
                + radial * (2.0 + 0.5 * theta.cos())
                + frame.axis() * (0.5 * theta.sin());
            cone_elevation(&k, q)
        })
        .fold(f64::INFINITY, f64::min);
    assert!(least > 1.0, "the oracle: the torus stands clear ({least})");
    let pose = decided(&k, &t);
    assert!(matches!(gap(&pose), TorusGap::Transverse));
    let out = ssi::cone_torus_ssi(&k, &t, PairPose::ConeTorus(pose).domain(), band())
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(out.branches.is_empty(), "no branch");
}

/// **The table routes the pair to its door.**
#[test]
fn the_table_routes_cone_torus_to_its_door() {
    let arm = geom_brep::route(geom::SurfaceKind::Cone, geom::SurfaceKind::Torus);
    assert!(arm.implemented, "{}", arm.note);
    assert!(arm.note.contains("cone_torus_ssi"), "{}", arm.note);
}

/// **The coaxial door names the cone's side in either order**: the value
/// answers `ConeTorusCoaxial` with the cone first, then second, and the
/// door reads the cone × torus closed form both ways. A door that names
/// the first operand the cone whatever the order (it then hands the torus
/// to the cone's seat and refuses `WrongLane`): red.
#[test]
fn a_coaxial_cone_torus_names_the_cone_side_in_either_order() {
    use geom_brep::{ClosedDoor, ClosedSection, DoorReach, PairSide, Reach};
    let t = torus(p(0.0, 0.0, 1.0), Vec3::unit_z(), 2.0, 0.5);
    let k = cone(Point3::origin(), Vec3::unit_z(), FRAC_PI_4);
    let reach = Reach::fixture(Point3::origin(), 10.0);
    for (a, b, side) in [(&k, &t, PairSide::First), (&t, &k, PairSide::Second)] {
        let read = geom_brep::pair_section(a, b, None, None::<geom_core::NoLane>, band());
        let Ok(SectionRead::Elsewhere(door @ ClosedDoor::ConeTorusCoaxial { cone })) = read else {
            panic!("the coaxial door: {read:?}")
        };
        assert_eq!(cone, side, "the cone's side");
        let got = door.read(a, b, DoorReach::Region(&reach), band());
        assert!(
            matches!(got, Ok(ClosedSection::ConeTorus(_))),
            "{side:?}: the closed form reads it, got {got:?}"
        );
    }
}

/// **A coaxial tube in band of tangency escalates at the gate**: a ring
/// torus `(2, r)` about the cone's axis at height `2.5`, `r` midway
/// between the band's zero and its escalation past the tube centre's
/// distance `|R cos α − z sin α|` from the near generator, read both ways
/// round. The value reads the pose
/// coaxial and the gate reads the door, whose tangency row is in band. A
/// gate that serves a coaxial cone × torus without reading its door:
/// red.
#[test]
fn a_coaxial_tube_in_band_of_tangency_escalates_at_the_gate() {
    let (s, c) = FRAC_PI_4.sin_cos();
    let touch = (2.0 * c - 2.5 * s).abs();
    let t = torus(
        p(0.0, 0.0, 2.5),
        Vec3::unit_z(),
        2.0,
        touch + 0.5 * (band().zero() + band().escalate()),
    );
    let k = cone(Point3::origin(), Vec3::unit_z(), FRAC_PI_4);
    let reach = geom_brep::Reach::fixture(Point3::origin(), 10.0);
    for (a, b) in [(&k, &t), (&t, &k)] {
        let got = geom_brep::intersect::route_pose(a, b, &reach, band());
        assert!(
            matches!(got, Err(geom_brep::SectionError::Escalated(_))),
            "in band of tangency, escalated: {got:?}"
        );
    }
}

/// **The gate levers a coaxial door at the farther anchor**: a torus
/// `(2, ½)` on the cone's axis 400 up, tilted by `θ`, read over a ball
/// about the torus's centre of radius `2.5`. The value reads the pose
/// coaxial over the torus's ball. The door's tilt row, levered at the
/// ball's far side from the apex (about `402.5`), reads `θ` definitely
/// tilted and routes the pose to the general rung: refused. Levered from
/// the torus's centre (`2.5`), it would read coaxial and serve it. A
/// lever taken at the nearer anchor: red.
#[test]
fn the_gate_levers_a_coaxial_door_at_the_farther_anchor() {
    let theta = 3.0 * band().escalate() / 402.5;
    let t = torus(
        p(0.0, 0.0, 400.0),
        Vec3::new(theta.sin(), 0.0, theta.cos()),
        2.0,
        0.5,
    );
    let k = cone(Point3::origin(), Vec3::unit_z(), FRAC_PI_4);
    assert!(
        matches!(decided(&k, &t).stance(), KtStance::Coaxial { .. }),
        "the value reads the pose coaxial"
    );
    let reach = geom_brep::Reach::Ball(geom_brep::ExtentBall::fixture(p(0.0, 0.0, 400.0), 2.5));
    for (a, b) in [(&k, &t), (&t, &k)] {
        let got = geom_brep::intersect::route_pose(a, b, &reach, band());
        assert!(
            matches!(got, Ok(ref r) if !r.implemented),
            "definitely tilted at the apex's lever, refused: {got:?}"
        );
    }
}
