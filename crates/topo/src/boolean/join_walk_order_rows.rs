//! **The boolean's foot order and the split's walk order are one order
//! along a section conic.** The boolean ranks a germ's partners on a
//! pair the section table carries by their foot parameters' travel along
//! the carried component ([`along_facing`], through [`along_sign`]); the
//! split pairs a curved face's crossings in walk order
//! ([`crate::splitting::join::conic_pairs_of_sites`], the eccentric
//! anomaly through `sort_along_runs`). Each row feeds one set of sites on
//! one conic to both, walking it either way, and asks for one cyclic
//! order. The conics are the section value's own: a circle on a sphere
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
//! the conic. On a torus's two circles a partner on the other circle is
//! never ranked: it never faces the germ.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::super::section_table::SectionTable;
use super::super::{BooleanError, HalfGerm, Locus};
use super::{Ahead, Faced, PartnerDistance, along_facing, along_sign, nearest_of};
use crate::HalfEdgeKey;
use crate::chord_join::JoinError;
use geom::{Curve3, Surface};
use geom_brep::SectionPick;
use geom_core::{Band, Point3, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A site: its point and its unit tangent along the walk.
type Site = (Point3<f64>, Vec3<f64>);

/// The conic's axis line, through its centre, which sites move across the
/// conic by.
fn frame(conic: &Curve3<f64>) -> geom::Line<f64> {
    match conic {
        Curve3::Ellipse(_) | Curve3::Circle(_) => conic.frame().map(|f| f.axis_line()),
        _ => None,
    }
    .unwrap_or_else(|| panic!("not a conic: {conic:?}"))
}

/// The point at eccentric anomaly `t` and the unit tangent `sense`
/// (`±1`) of counter-clockwise there.
fn at(conic: &Curve3<f64>, t: f64, sense: f64) -> Site {
    let (p, d) = conic.ders1(t);
    (p, d * (sense / d.norm()))
}

/// `t` moved `bands` bands of arc along the conic.
fn on(conic: &Curve3<f64>, t: f64, bands: f64) -> f64 {
    t + bands * band().zero() / conic.ders1(t).1.norm()
}

/// The sites' parameters, counter-clockwise from the germ at `t0`
/// (module docs), with `extra` pairs straddling further parameters.
fn sites(conic: &Curve3<f64>, t0: f64, extra: &[f64]) -> Vec<f64> {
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
fn scrambled(walk: &[usize]) -> Vec<usize> {
    let n = walk.len();
    assert_ne!(n % 7, 0, "fixture: 7 must be prime to the site count");
    (0..n).map(|j| walk[(7 * j + 3) % n]).collect()
}

/// `order` (sites by insertion slot) as a cycle read from site 0.
fn from_germ(order: &[usize]) -> Vec<usize> {
    let mut cycle = order.to_vec();
    let g = cycle
        .iter()
        .position(|&i| i == 0)
        .expect("the germ is a site");
    cycle.rotate_left(g);
    cycle
}

/// The candidates ranked by the join's own pick: the nearest
/// ([`nearest_of`] under [`along_sign`], free of nothing), as
/// `loose_partners` takes a germ's partner; then again over the rest.
/// Read from the germ, so the germ leads.
fn ranked(mut left: Vec<(usize, PartnerDistance<f64>)>) -> Result<Vec<usize>, BooleanError> {
    let mut out = vec![0];
    while !left.is_empty() {
        let cands = left
            .iter()
            .enumerate()
            .map(|(k, &(_, reach))| (reach, k))
            .collect();
        let sign = |c, b| along_sign(c, b, band());
        let best = nearest_of(cands, sign)?;
        let (_, k) = best.expect("a candidate is left");
        out.push(left.remove(k).0);
    }
    Ok(out)
}

/// One reading of a conic's sites by both lanes, each as a cycle of
/// site indices from the germ: walked `sense` (`±1` of counter-clockwise),
/// each site moved `off` band widths across the conic, to alternate
/// sides. `walk` is the sites' own order that way.
struct Lanes {
    walk: Vec<usize>,
    split: Result<Vec<usize>, JoinError>,
    foot: Result<Vec<usize>, BooleanError>,
}

fn lanes(
    (wall, section): (&Surface<f64>, &geom_brep::CarriedSection<f64>),
    conic: &Curve3<f64>,
    ts: &[f64],
    sense: f64,
    off: f64,
) -> Lanes {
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
    let slots = scrambled(&walk);
    let site = |i: usize| {
        let (p, ahead) = at(conic, ts[i], sense);
        let side = if i.is_multiple_of(2) { off } else { -off };
        let across = frame(conic).dir.get().cross(ahead).normalize();
        (p + across * (side * band().zero()), ahead)
    };

    let input: Vec<_> = slots
        .iter()
        .map(|&i| {
            let (p, ahead) = site(i);
            (p, down[i], if down[i] { ahead } else { -ahead })
        })
        .collect();
    let split_conic = crate::chord_join::section_conic(conic.clone()).unwrap();
    let split = crate::splitting::join::conic_pairs_of_sites(wall, &split_conic, &input, band())
        .map(|pairs| {
            let walked: Vec<usize> = pairs
                .iter()
                .flat_map(|&(a, b)| [slots[a], slots[b]])
                .collect();
            from_germ(&walked)
        });

    let (g, dir) = site(0);
    let partners = slots
        .iter()
        .filter(|&&i| i != 0)
        .map(|&i| (i, site(i)))
        .collect::<Vec<_>>();
    Lanes {
        walk,
        split,
        foot: feet(section, (g, dir), &partners).and_then(ranked),
    }
}

/// One conic, walked each way, on it and off it: the split's walk and
/// the carried lane's foot parameter, against the sites' own order.
fn hold(
    name: &str,
    (wall, section): (&Surface<f64>, &geom_brep::CarriedSection<f64>),
    conic: &Curve3<f64>,
    ts: &[f64],
) {
    let walks = [(1.0, "ccw"), (-1.0, "cw")];
    for ((sense, way), (off, place)) in walks
        .into_iter()
        .flat_map(|w| [(w, (0.0, "on")), (w, (0.9, "off"))])
    {
        let way = &format!("{way} {place} the conic");
        let read = lanes((wall, section), conic, ts, sense, off);
        let split = read
            .split
            .unwrap_or_else(|e| panic!("{name} {way}: the split's walk refused: {e:?}"));
        let foot = read
            .foot
            .unwrap_or_else(|e| panic!("{name} {way}: the foot order refused: {e:?}"));
        assert_eq!(
            foot, split,
            "{name} {way}: the carried lane's foot order and the split's walk order differ"
        );
        assert_eq!(
            split, read.walk,
            "{name} {way}: both lanes agree on an order that is not the sites' own"
        );
    }
}

/// Each partner as the carried lane reaches it from the germ: its foot
/// parameter's travel along the component ([`along_facing`]).
fn feet(
    section: &geom_brep::CarriedSection<f64>,
    (g, dir): Site,
    partners: &[(usize, Site)],
) -> Result<Vec<(usize, PartnerDistance<f64>)>, BooleanError> {
    let pillow = crate::fixtures::pillow(Tol::witness());
    let table = SectionTable::default();
    let mut halves = slotmap::SlotMap::<HalfEdgeKey, ()>::with_key();
    let geom_brep::SiteReading::OnArc(foot) =
        section.site(g, band()).map_err(super::site_refusal)?
    else {
        panic!("a site off every node")
    };
    let component = foot.component;
    let mut germ = |dir| HalfGerm {
        he: halves.insert(()),
        a_face: pillow.face_a,
        b_face: pillow.face_b,
        a_locus: Locus::InFace(pillow.face_a),
        b_locus: Locus::InFace(pillow.face_b),
        dir,
        branch: SectionPick::Component(component),
        foot: None,
    };
    let from = germ(dir);
    partners
        .iter()
        .map(|&(i, (p, ahead))| {
            let to = germ(-ahead);
            let bodies = (&table, &pillow.body, &pillow.body);
            let along = match along_facing(bodies, section, (&from, g), (&to, p), band())? {
                Faced::Along(along) => along,
                _ => panic!("site {i}: a partner facing back does not face the germ"),
            };
            let reach = PartnerDistance {
                chord: (p - g).norm(),
                ahead: Ahead::Foot(along),
            };
            Ok((i, reach))
        })
        .collect()
}

/// **The pair's section, carried, and its one loop**: `a` and `b` read
/// on the section value over `region`, its one component's carrier the
/// conic the sites lie on.
fn carried(
    a: &Surface<f64>,
    b: &Surface<f64>,
    region: geom_brep::ExtentBall<f64>,
) -> (geom_brep::CarriedSection<f64>, Curve3<f64>) {
    carried_of(a, b, region, 1, 0)
}

/// **The pair's section, carried, and its `k`-th of `count` loops**: as
/// [`carried`], for a section of several components.
fn carried_of(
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
fn sites_about_the_seam(
    section: &geom_brep::CarriedSection<f64>,
    conic: &Curve3<f64>,
    t0: f64,
) -> Vec<f64> {
    sites_about_the_seam_of(section, 0, conic, t0)
}

/// [`sites_about_the_seam`], on the section's `k`-th component.
fn sites_about_the_seam_of(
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
fn tilted_cut(tilt: f64, reach: f64) -> (Surface<f64>, Surface<f64>, geom_brep::ExtentBall<f64>) {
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

/// A tilted ellipse on a cylinder (plane × cylinder): aspect 2, so the
/// flank is live.
#[test]
fn a_tilted_ellipse_on_a_cylinder_walks_one_order_in_both_lanes() {
    let (plane, wall, region) = tilted_cut(60f64.to_radians(), 4.0);
    let (section, conic) = carried(&plane, &wall, region);
    assert!(matches!(conic, Curve3::Ellipse(_)), "{conic:?}");
    let ts = sites_about_the_seam(&section, &conic, 0.4);
    hold("ellipse", (&wall, &section), &conic, &ts);
}

/// A circle on a sphere (plane × sphere).
#[test]
fn a_circle_on_a_sphere_walks_one_order_in_both_lanes() {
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

/// The ring `R = 2`, `r = 0.5` about a turned axis through a point off
/// the origin, the plane `cut(centre, axis, side)` builds against it, and
/// the region about them.
fn torus_cut(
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

/// **A meridian circle on a torus (plane × torus, the plane holding the
/// axis) walks one order in both lanes**, on each of the section's two
/// circles: the closed pose carried on the section value, read by its
/// foot like any carried loop.
#[test]
fn a_meridian_circle_on_a_torus_walks_one_order_in_both_lanes() {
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

/// **A concentric circle on a torus (plane × torus, the plane square to
/// the axis off the centre) walks one order in both lanes**, on the inner
/// circle and the outer.
#[test]
fn a_concentric_circle_on_a_torus_walks_one_order_in_both_lanes() {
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

/// A plane `cut(centre, axis, side)` builds against the torus of
/// [`torus_cut`]: its origin and normal.
type Cut = fn(Point3<f64>, Vec3<f64>, Vec3<f64>) -> (Point3<f64>, Vec3<f64>);

/// **A partner on a torus's other circle never faces the germ** (plane ×
/// torus, the meridian and the concentric pose, each of two circles): from
/// a germ on circle `k`, a partner on the other circle, its branch the
/// component its own site reads (as a germ's branch is minted), is
/// `Apart` leaving either way, while the same two directions on the germ's
/// own circle face. A partner whose branch names the germ's circle while
/// its site lies on the other is a desync, never a facing. The sites lie
/// on the conic and moved within the band off it. A cross-circle partner
/// that faces, or a mislabelled one read as either facing or apart: red.
#[test]
fn a_partner_on_a_torus_other_circle_never_faces() {
    let cuts: [(&str, Cut); 2] = [
        ("meridian", |centre, axis, side| (centre, axis.cross(side))),
        ("concentric", |centre, axis, _| (centre + axis * 0.2, axis)),
    ];
    let pillow = crate::fixtures::pillow(Tol::witness());
    for (pose, cut) in cuts {
        let (plane, torus, region) = torus_cut(cut);
        let (section, _) = carried_of(&plane, &torus, region, 2, 0);
        let circle = |k: usize| section.components()[k].carrier().clone();
        for k in 0..2 {
            let (own, other) = (circle(k), circle(1 - k));
            for off in [0.0, 0.9] {
                let table = SectionTable::default();
                let mut halves = slotmap::SlotMap::<HalfEdgeKey, ()>::with_key();
                let mut germ = |dir, branch| HalfGerm {
                    he: halves.insert(()),
                    a_face: pillow.face_a,
                    b_face: pillow.face_b,
                    a_locus: Locus::InFace(pillow.face_a),
                    b_locus: Locus::InFace(pillow.face_b),
                    dir,
                    branch: SectionPick::Component(branch),
                    foot: None,
                };
                let moved = |conic: &Curve3<f64>, t: f64| {
                    let (p, ahead) = at(conic, t, 1.0);
                    let across = frame(conic).dir.get().cross(ahead).normalize();
                    (p + across * (off * band().zero()), ahead)
                };
                let branch_of = |p| match section.site(p, band()) {
                    Ok(geom_brep::SiteReading::OnArc(foot)) => foot.component,
                    other => panic!("{pose} {k}: a site off every node, got {other:?}"),
                };
                let (g, dir) = moved(&own, 0.4);
                assert_eq!(
                    branch_of(g),
                    k,
                    "{pose} {k}: the germ's site is on its circle"
                );
                let from = germ(dir, k);
                let bodies = (&table, &pillow.body, &pillow.body);
                for t in [0.4, 1.9, 3.5, 5.2] {
                    let at = format!("{pose}, germ on circle {k}, partner at {t}, off {off}");
                    let (p, ahead) = moved(&other, t);
                    assert_eq!(
                        branch_of(p),
                        1 - k,
                        "{at}: the partner's site is on the other circle"
                    );
                    for sense in [1.0, -1.0] {
                        let to = germ(ahead * sense, 1 - k);
                        let faced = along_facing(bodies, &section, (&from, g), (&to, p), band());
                        assert!(
                            matches!(faced, Ok(Faced::Apart)),
                            "{at}, sense {sense:+}: across the circles they never face, got {}",
                            match &faced {
                                Ok(Faced::Along(_)) => "Along".to_string(),
                                Ok(_) => "another facing".to_string(),
                                Err(e) => format!("{e:?}"),
                            }
                        );
                        let mislabelled = germ(ahead * sense, k);
                        let faced =
                            along_facing(bodies, &section, (&from, g), (&mislabelled, p), band());
                        assert!(
                            matches!(faced, Err(BooleanError::JoinDesync { .. })),
                            "{at}, sense {sense:+}: a partner's branch on the germ's circle with \
                             its site on the other is a desync, got {}",
                            match &faced {
                                Ok(_) => "a facing verdict".to_string(),
                                Err(e) => format!("{e:?}"),
                            }
                        );
                    }
                    let (q, ahead) = moved(&own, t + 1.0);
                    let faces = [1.0, -1.0].into_iter().any(|sense| {
                        let to = germ(ahead * sense, k);
                        matches!(
                            along_facing(bodies, &section, (&from, g), (&to, q), band()),
                            Ok(Faced::Along(_))
                        )
                    });
                    assert!(faces, "{at}: on the germ's own circle one direction faces");
                }
            }
        }
    }
}

/// The cone of half-angle `1/2` about the oblique axis `(1, 2, 2)/3`, its
/// apex moved off the origin, the plane `cut(apex, axis)` builds against
/// it, and the region about them.
fn cone_cut(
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

/// **A tilted ellipse on a cone (plane × cone) walks one order in both
/// lanes**: the plane a unit up the oblique axis of [`cone_cut`], its
/// normal turned `0.8` off the axis (short of the parabola's `π/2 − 1/2`,
/// so the flank is live), carried on the section value and read by its
/// foot like any carried loop.
#[test]
fn a_tilted_ellipse_on_a_cone_walks_one_order_in_both_lanes() {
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

/// **An axis-normal circle on a cone (plane × cone, the plane square to
/// the oblique axis of [`cone_cut`]) walks one order in both lanes.**
#[test]
fn an_axis_normal_circle_on_a_cone_walks_one_order_in_both_lanes() {
    let (plane, cone, region) = cone_cut(|apex, axis| (apex + axis * 1.5, axis));
    let (section, conic) = carried(&plane, &cone, region);
    assert!(matches!(conic, Curve3::Circle(_)), "{conic:?}");
    let ts = sites_about_the_seam(&section, &conic, 0.4);
    hold("cone circle", (&cone, &section), &conic, &ts);
}

/// An ellipse of aspect 30 on a cylinder (plane × cylinder), carried,
/// and the cylinder.
fn steep() -> (Surface<f64>, geom_brep::CarriedSection<f64>, Curve3<f64>) {
    let (plane, wall, region) = tilted_cut((1.0f64 / 30.0).acos(), 64.0);
    let (section, conic) = carried(&plane, &wall, region);
    (wall, section, conic)
}

/// **Off the conic on a steep flank, the lanes may refuse but never
/// order two ways.** An ellipse of aspect 30 on a cylinder, where
/// `cot ψ` at the flank (`θ = π/4`) is about 15, so a site moved within
/// the band across the conic moves its foot parameter and the split's
/// eccentric anomaly alike by many band widths. A flank pair `Δ` bands apart, moved to opposite
/// sides, between the germ and one more site: wherever a lane orders the
/// four, it is the sites' own order, and the lanes agree; each pair
/// that close may instead refuse. Far enough apart, both order.
#[test]
fn off_a_steep_flank_the_lanes_refuse_rather_than_order_two_ways() {
    use core::f64::consts::FRAC_PI_4;
    let (wall, section, conic) = steep();
    for bands in [12.0, 16.0, 24.0, 32.0, 48.0, 64.0, 96.0, 128.0] {
        let ts = [-1.0, FRAC_PI_4, on(&conic, FRAC_PI_4, bands), 2.5];
        for sense in [1.0, -1.0] {
            for off in [0.9, -0.9] {
                let at = format!("Δ {bands} bands, sense {sense:+}, off {off:+}");
                let read = lanes((&wall, &section), &conic, &ts, sense, off);
                if let Ok(split) = &read.split {
                    assert_eq!(
                        split, &read.walk,
                        "{at}: the split's walk orders the sites otherwise"
                    );
                }
                if let Ok(foot) = &read.foot {
                    assert_eq!(
                        foot, &read.walk,
                        "{at}: the carried lane's foot orders the sites otherwise"
                    );
                }
                if bands >= 128.0 {
                    assert!(
                        read.split.is_ok() && read.foot.is_ok(),
                        "{at}: far apart, both lanes order: split {:?}, foot {:?}",
                        read.split.err(),
                        read.foot.err()
                    );
                }
            }
        }
    }
}

/// **Where the split's walk cannot order a flank pair, it says so.** On
/// the steep flank, two sites twelve and sixteen bands apart, each moved
/// within the band to opposite sides of the conic, read in reverse
/// through the eccentric anomaly and decided apart; the walk then
/// refuses them as crossings that do not alternate
/// ([`crate::chord_join::ConicCrossingsCase::NotAlternating`]), a claim
/// about the face, where the cause is two sites the band cannot order.
/// Run:
/// `cargo nextest run -p topo off_a_steep_flank_the_walk_escalates --run-ignored only`.
#[test]
#[ignore = "disabled red: work/sectarms/the-splits-walk-decides-off-conic-sites-the-band-cannot-order.md"]
fn off_a_steep_flank_the_walk_escalates_where_it_cannot_order() {
    use core::f64::consts::FRAC_PI_4;
    let (wall, section, conic) = steep();
    for bands in [12.0, 16.0] {
        let ts = [-1.0, FRAC_PI_4, on(&conic, FRAC_PI_4, bands), 2.5];
        let read = lanes((&wall, &section), &conic, &ts, 1.0, 0.9);
        assert!(
            matches!(read.split, Err(JoinError::Escalated { .. })),
            "Δ {bands} bands: the walk's refusal is not an escalation: {:?}",
            read.split
        );
    }
}
