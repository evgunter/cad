//! **Sites along a section conic, in their own order**: the fixture of the
//! two rows that say a lane walks them so, the Boolean's foot order
//! (`boolean::join::join_walk_order_rows`) and the split's walk
//! (`splitting::walk_order_rows`). Each lane is held to the sites' own
//! order, so the two are one order.
//!
//! The conics are the section value's own: a circle on a sphere
//! (plane × sphere), tilted ellipses on a cylinder (plane × cylinder),
//! a torus's meridian and concentric circles (plane × torus), and a
//! tilted ellipse and an axis-normal circle on an oblique cone with its
//! apex moved (plane × cone), carried ([`geom_brep::pair_section`]).
//!
//! The sites, listed counter-clockwise from the germ: one mid-arc; a
//! pair thirty bands apart on the flank; a pair straddling the conic's
//! own seam (`θ = ±π`, where the split's walk starts); a pair straddling
//! the germ's half-turn; a pair straddling the carried component's seam;
//! and two behind. Each straddling pair sits fifteen bands either side,
//! clear of the band's escalation edge ([`Band::escalate`]). Every lane
//! takes them in one scrambled insertion order, so none inherits the
//! answer from its input.
//!
//! Each set is read twice: on the conic, then with every site moved
//! within the band off it, across it in the section plane and to
//! alternate sides, so neighbours sit up to two band widths apart across
//! the conic.
// census-origin: crates/topo/src/boolean/join_walk_order_rows.rs (the fixture both lanes read)

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_core::{Band, Point3, Tol, Vec3};

pub(crate) fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A site: its point and its unit tangent along the walk.
pub(crate) type Site = (Point3<f64>, Vec3<f64>);

/// The conic's axis line, through its centre, which sites move across the
/// conic by.
pub(crate) fn frame(conic: &Curve3<f64>) -> geom::Line<f64> {
    match conic {
        Curve3::Ellipse(_) | Curve3::Circle(_) => conic.frame().map(|f| f.axis_line()),
        _ => None,
    }
    .unwrap_or_else(|| panic!("not a conic: {conic:?}"))
}

/// The point at eccentric anomaly `t` and the unit tangent `sense`
/// (`±1`) of counter-clockwise there.
pub(crate) fn at(conic: &Curve3<f64>, t: f64, sense: f64) -> Site {
    let (p, d) = conic.ders1(t);
    (p, d * (sense / d.norm()))
}

/// `t` moved `bands` bands of arc along the conic.
pub(crate) fn on(conic: &Curve3<f64>, t: f64, bands: f64) -> f64 {
    t + bands * band().zero() / conic.ders1(t).1.norm()
}

/// The sites' parameters, counter-clockwise from the germ at `t0`
/// (module docs), with `extra` pairs straddling further parameters.
pub(crate) fn sites(conic: &Curve3<f64>, t0: f64, extra: &[f64]) -> Vec<f64> {
    use core::f64::consts::{PI, TAU};
    let flank = t0 + 1.6;
    let half = t0 + PI;
    let mut ts = vec![t0 + 0.8, flank, on(conic, flank, 30.0)];
    for &mid in [PI, half].iter().chain(extra) {
        ts.extend([on(conic, mid, -15.0), on(conic, mid, 15.0)]);
    }
    ts.extend([t0 + 4.6, t0 + 5.5]);
    let ccw = |t: f64| (t - t0).rem_euclid(TAU);
    ts.sort_by(|a, b| ccw(*a).total_cmp(&ccw(*b)));
    for w in ts.windows(2) {
        let arc = (ccw(w[1]) - ccw(w[0])) * conic.ders1(w[0]).1.norm() / band().zero();
        assert!(arc > 25.0, "fixture: sites {w:?} only {arc} bands apart");
    }
    ts.insert(0, t0);
    ts
}

/// Insertion slot `j` holds the site `k`-th in walk order, `k = 7j + 3`
/// mod `n`: a permutation for every `n` prime to 7.
pub(crate) fn scrambled(walk: &[usize]) -> Vec<usize> {
    let n = walk.len();
    assert_ne!(n % 7, 0, "fixture: 7 must be prime to the site count");
    (0..n).map(|j| walk[(7 * j + 3) % n]).collect()
}

/// `order` (sites by insertion slot) as a cycle read from site 0.
pub(crate) fn from_germ(order: &[usize]) -> Vec<usize> {
    let mut cycle = order.to_vec();
    let g = cycle
        .iter()
        .position(|&i| i == 0)
        .expect("the germ is a site");
    cycle.rotate_left(g);
    cycle
}

/// **The pair's section, carried, and its one loop**: `a` and `b` read
/// on the section value over `region`, its one component's carrier the
/// conic the sites lie on.
pub(crate) fn carried(
    a: &Surface<f64>,
    b: &Surface<f64>,
    region: geom_brep::ExtentBall<f64>,
) -> (geom_brep::CarriedSection<f64>, Curve3<f64>) {
    carried_of(a, b, region, 1, 0)
}

/// **The pair's section, carried, and its `k`-th of `count` loops**: as
/// [`carried`], for a section of several components.
pub(crate) fn carried_of(
    a: &Surface<f64>,
    b: &Surface<f64>,
    region: geom_brep::ExtentBall<f64>,
    count: usize,
    k: usize,
) -> (geom_brep::CarriedSection<f64>, Curve3<f64>) {
    let section =
        match geom_brep::pair_section(a, b, Some(region), None::<geom_core::NoLane>, band())
            .unwrap()
        {
            geom_brep::SectionRead::Built(s) => s.carry(None::<geom_core::NoLane>, band()).unwrap(),
            geom_brep::SectionRead::Elsewhere(route) => panic!("{route:?}"),
        };
    assert_eq!(section.components().len(), count, "the section's loops");
    let conic = section.components()[k].carrier().curve().clone();
    (section, conic)
}

/// The sites on `conic` from the germ at `t0`, with a pair straddling
/// the carried component's own seam.
pub(crate) fn sites_about_the_seam(
    section: &geom_brep::CarriedSection<f64>,
    conic: &Curve3<f64>,
    t0: f64,
) -> Vec<f64> {
    sites_about_the_seam_of(section, 0, conic, t0)
}

/// [`sites_about_the_seam`], on the section's `k`-th component.
pub(crate) fn sites_about_the_seam_of(
    section: &geom_brep::CarriedSection<f64>,
    k: usize,
    conic: &Curve3<f64>,
    t0: f64,
) -> Vec<f64> {
    let seam = section.components()[k].carrier().eval(0.0);
    let split_conic = crate::chord_join::section_conic(conic.clone()).unwrap();
    sites(conic, t0, &[split_conic.param(seam)])
}

/// A tilted plane and the unit wall about `z` through `origin`, the
/// plane's normal `tilt` off the axis, and the region about them.
pub(crate) fn tilted_cut(
    tilt: f64,
    reach: f64,
) -> (Surface<f64>, Surface<f64>, geom_brep::ExtentBall<f64>) {
    let origin = Point3::new(0.3, -0.2, 0.0);
    let wall = Surface::Cylinder {
        frame: geom::Frame::new(origin, Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let normal = Vec3::new(
        tilt.sin() * 0.7f64.cos(),
        tilt.sin() * 0.7f64.sin(),
        tilt.cos(),
    );
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            origin + Vec3::unit_z() * 0.5,
            normal,
            Vec3::unit_z().cross(normal).normalize(),
        ),
    };
    let region = geom_brep::ExtentBall::fixture(origin, reach);
    (plane, wall, region)
}

/// The ring `R = 2`, `r = 0.5` about a turned axis through a point off
/// the origin, the plane `cut(centre, axis, side)` builds against it, and
/// the region about them.
pub(crate) fn torus_cut(
    cut: impl Fn(Point3<f64>, Vec3<f64>, Vec3<f64>) -> (Point3<f64>, Vec3<f64>),
) -> (Surface<f64>, Surface<f64>, geom_brep::ExtentBall<f64>) {
    let centre = Point3::new(0.4, -0.3, 0.2);
    let axis = Vec3::new(1.0, 2.0, 2.0).normalize();
    let side = axis.orthonormal_basis().0;
    let torus = Surface::Torus {
        frame: geom::Frame::new(centre, axis, side),
        ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
    };
    let (origin, normal) = cut(centre, axis, side);
    let plane = Surface::Plane {
        frame: geom::Frame::new(origin, normal, normal.orthonormal_basis().0),
    };
    (plane, torus, geom_brep::ExtentBall::fixture(centre, 4.0))
}

/// The cone of half-angle `1/2` about the oblique axis `(1, 2, 2)/3`, its
/// apex moved off the origin, the plane `cut(apex, axis)` builds against
/// it, and the region about them.
pub(crate) fn cone_cut(
    cut: impl Fn(Point3<f64>, Vec3<f64>) -> (Point3<f64>, Vec3<f64>),
) -> (Surface<f64>, Surface<f64>, geom_brep::ExtentBall<f64>) {
    let apex = Point3::new(0.4, -0.3, 0.2);
    let axis = Vec3::new(1.0, 2.0, 2.0).normalize();
    let cone = Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(apex, axis, axis.orthonormal_basis().0),
        geom::ConeSlope::fixture_half_angle(0.5),
    ));
    let (origin, normal) = cut(apex, axis);
    let plane = Surface::Plane {
        frame: geom::Frame::new(origin, normal, normal.orthonormal_basis().0),
    };
    (
        plane,
        cone,
        geom_brep::ExtentBall::fixture(apex + axis, 4.0),
    )
}

/// An ellipse of aspect 30 on a cylinder (plane × cylinder), carried,
/// and the cylinder.
pub(crate) fn steep() -> (Surface<f64>, geom_brep::CarriedSection<f64>, Curve3<f64>) {
    let (plane, wall, region) = tilted_cut((1.0f64 / 30.0).acos(), 64.0);
    let (section, conic) = carried(&plane, &wall, region);
    (wall, section, conic)
}

/// One reading of a conic's sites: walked `sense` (`±1` of
/// counter-clockwise), each site moved `off` band widths across the conic,
/// to alternate sides.
pub(crate) struct Walked {
    /// The sites' own order that way, from the germ.
    pub(crate) walk: Vec<usize>,
    /// The site each insertion slot holds ([`scrambled`]).
    pub(crate) slots: Vec<usize>,
    /// Each site, by its index.
    pub(crate) at: Vec<Site>,
    /// Whether each site starts at an above end.
    pub(crate) down: Vec<bool>,
}

pub(crate) fn walked(conic: &Curve3<f64>, ts: &[f64], sense: f64, off: f64) -> Walked {
    let n = ts.len();
    let walk: Vec<usize> = if sense > 0.0 {
        (0..n).collect()
    } else {
        core::iter::once(0).chain((1..n).rev()).collect()
    };
    let mut down = vec![false; n];
    for (k, &i) in walk.iter().enumerate() {
        down[i] = k % 2 == 0;
    }
    let site = |i: usize| {
        let (p, ahead) = at(conic, ts[i], sense);
        let side = if i.is_multiple_of(2) { off } else { -off };
        let across = frame(conic).dir.get().cross(ahead).normalize();
        (p + across * (side * band().zero()), ahead)
    };
    Walked {
        slots: scrambled(&walk),
        at: (0..n).map(site).collect(),
        walk,
        down,
    }
}

/// What a lane does with one conic of the fixture: its name, its wall and
/// section, the conic, and the sites' parameters.
pub(crate) type Hold<'h> =
    dyn Fn(&str, (&Surface<f64>, &geom_brep::CarriedSection<f64>), &Curve3<f64>, &[f64]) + 'h;

/// Holds a lane to the sites' own order on one conic: walked each way, on
/// it and off it.
pub(crate) fn each_way<E: core::fmt::Debug>(
    name: &str,
    conic: &Curve3<f64>,
    ts: &[f64],
    lane: impl Fn(&Walked) -> Result<Vec<usize>, E>,
) {
    for (sense, way) in [(1.0, "ccw"), (-1.0, "cw")] {
        for (off, place) in [(0.0, "on"), (0.9, "off")] {
            let read = walked(conic, ts, sense, off);
            let got = lane(&read)
                .unwrap_or_else(|e| panic!("{name} {way} {place} the conic: refused: {e:?}"));
            assert_eq!(
                got, read.walk,
                "{name} {way} {place} the conic: an order that is not the sites' own"
            );
        }
    }
}

/// **Off the conic on a steep flank, a lane may refuse but never orders
/// the sites otherwise.** An ellipse of aspect 30 on a cylinder, where
/// `cot ψ` at the flank (`θ = π/4`) is about 15, so a site moved within
/// the band across the conic moves its foot parameter and the split's
/// eccentric anomaly alike by many band widths. A flank pair `Δ` bands
/// apart, moved to opposite sides, between the germ and one more site:
/// wherever the lane orders the four, it is the sites' own order; each pair
/// that close may instead refuse. Far enough apart, it orders them.
pub(crate) fn off_a_steep_flank<E: core::fmt::Debug>(
    lane: impl Fn(
        (&Surface<f64>, &geom_brep::CarriedSection<f64>),
        &Curve3<f64>,
        &Walked,
    ) -> Result<Vec<usize>, E>,
) {
    use core::f64::consts::FRAC_PI_4;
    let (wall, section, conic) = steep();
    for bands in [12.0, 16.0, 24.0, 32.0, 48.0, 64.0, 96.0, 128.0] {
        let ts = [-1.0, FRAC_PI_4, on(&conic, FRAC_PI_4, bands), 2.5];
        for sense in [1.0, -1.0] {
            for off in [0.9, -0.9] {
                let at = format!("Δ {bands} bands, sense {sense:+}, off {off:+}");
                let read = walked(&conic, &ts, sense, off);
                match lane((&wall, &section), &conic, &read) {
                    Ok(got) => assert_eq!(got, read.walk, "{at}: the sites ordered otherwise"),
                    Err(e) => assert!(bands < 128.0, "{at}: far apart, a lane orders: {e:?}"),
                }
            }
        }
    }
}

/// A tilted ellipse on a cylinder (plane × cylinder): aspect 2, so the
/// flank is live.
pub(crate) fn tilted_ellipse_on_a_cylinder(hold: &Hold<'_>) {
    let (plane, wall, region) = tilted_cut(60f64.to_radians(), 4.0);
    let (section, conic) = carried(&plane, &wall, region);
    assert!(matches!(conic, Curve3::Ellipse(_)), "{conic:?}");
    let ts = sites_about_the_seam(&section, &conic, 0.4);
    hold("ellipse", (&wall, &section), &conic, &ts);
}

/// A circle on a sphere (plane × sphere).
pub(crate) fn circle_on_a_sphere(hold: &Hold<'_>) {
    let center = Point3::new(0.1, 0.2, -0.3);
    let n = Vec3::new(1.0, -2.0, 2.0).normalize();
    let sphere = Surface::Sphere {
        frame: geom::Frame::new(center, Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.5, geom_core::Tol::witness()),
    };
    let plane = Surface::Plane {
        frame: geom::Frame::new(center + n * 0.6, n, Vec3::unit_z().cross(n).normalize()),
    };
    let (section, conic) = carried(&plane, &sphere, geom_brep::ExtentBall::fixture(center, 2.0));
    assert!(matches!(conic, Curve3::Circle(_)), "{conic:?}");
    let ts = sites_about_the_seam(&section, &conic, 0.4);
    hold("circle", (&sphere, &section), &conic, &ts);
}

/// A meridian circle on a torus (plane × torus, the plane holding the
/// axis), on each of the section's two circles: the closed pose carried on
/// the section value.
pub(crate) fn meridian_circles_on_a_torus(hold: &Hold<'_>) {
    let (plane, torus, region) = torus_cut(|centre, axis, side| (centre, axis.cross(side)));
    for k in 0..2 {
        let (section, conic) = carried_of(&plane, &torus, region, 2, k);
        assert!(matches!(conic, Curve3::Circle(_)), "{conic:?}");
        let ts = sites_about_the_seam_of(&section, k, &conic, 0.4);
        hold(
            &format!("meridian circle {k}"),
            (&torus, &section),
            &conic,
            &ts,
        );
    }
}

/// A concentric circle on a torus (plane × torus, the plane square to the
/// axis off the centre), on the inner circle and the outer.
pub(crate) fn concentric_circles_on_a_torus(hold: &Hold<'_>) {
    let (plane, torus, region) = torus_cut(|centre, axis, _| (centre + axis * 0.2, axis));
    for k in 0..2 {
        let (section, conic) = carried_of(&plane, &torus, region, 2, k);
        assert!(matches!(conic, Curve3::Circle(_)), "{conic:?}");
        let ts = sites_about_the_seam_of(&section, k, &conic, 0.4);
        hold(
            &format!("concentric circle {k}"),
            (&torus, &section),
            &conic,
            &ts,
        );
    }
}

/// A tilted ellipse on a cone (plane × cone): the plane a unit up the
/// oblique axis of [`cone_cut`], its normal turned `0.8` off the axis
/// (short of the parabola's `π/2 − 1/2`, so the flank is live).
pub(crate) fn tilted_ellipse_on_a_cone(hold: &Hold<'_>) {
    let (plane, cone, region) = cone_cut(|apex, axis| {
        let side = axis.orthonormal_basis().0;
        let normal = axis * 0.8f64.cos() + side * 0.8f64.sin();
        (apex + axis, normal)
    });
    let (section, conic) = carried(&plane, &cone, region);
    assert!(matches!(conic, Curve3::Ellipse(_)), "{conic:?}");
    let ts = sites_about_the_seam(&section, &conic, 0.4);
    hold("cone ellipse", (&cone, &section), &conic, &ts);
}

/// An axis-normal circle on a cone (plane × cone, the plane square to the
/// oblique axis of [`cone_cut`]).
pub(crate) fn axis_normal_circle_on_a_cone(hold: &Hold<'_>) {
    let (plane, cone, region) = cone_cut(|apex, axis| (apex + axis * 1.5, axis));
    let (section, conic) = carried(&plane, &cone, region);
    assert!(matches!(conic, Curve3::Circle(_)), "{conic:?}");
    let ts = sites_about_the_seam(&section, &conic, 0.4);
    hold("cone circle", (&cone, &section), &conic, &ts);
}
