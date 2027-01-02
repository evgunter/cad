//! **The boolean's foot order along a section conic is the sites' own.**
//! The boolean ranks a germ's partners on a pair the section table carries
//! by their foot parameters' travel along the carried component
//! ([`along_facing`], through [`along_sign`]). The split walks the same
//! sites in the same order (`splitting::walk_order_rows`); the conics and
//! the sites are [`crate::conic_walk`]'s. On a torus's two circles a
//! partner on the other circle is never ranked: it never faces the germ.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::super::section_table::SectionTable;
use super::super::{BooleanError, HalfGerm, Locus};
use super::{Ahead, Faced, PartnerDistance, along_facing, along_sign, nearest_of};
use crate::HalfEdgeKey;
use crate::conic_walk::{self, Site, Walked, at, band, carried_of, frame, torus_cut};
use geom::{Curve3, Surface};
use geom_brep::SectionPick;
use geom_core::{Point3, Tol, Vec3};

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
        place: None,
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
                    place: None,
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

/// The carried lane's order of one reading's sites.
fn by_foot(
    section: &geom_brep::CarriedSection<f64>,
    read: &Walked,
) -> Result<Vec<usize>, BooleanError> {
    let partners: Vec<_> = read
        .slots
        .iter()
        .filter(|&&i| i != 0)
        .map(|&i| (i, read.at[i]))
        .collect();
    feet(section, read.at[0], &partners).and_then(ranked)
}

fn hold(
    name: &str,
    (_, section): (&Surface<f64>, &geom_brep::CarriedSection<f64>),
    conic: &Curve3<f64>,
    ts: &[f64],
) {
    conic_walk::each_way(name, conic, ts, |read| by_foot(section, read));
}

#[test]
fn a_tilted_ellipse_on_a_cylinder_is_walked_in_order() {
    conic_walk::tilted_ellipse_on_a_cylinder(&hold);
}

#[test]
fn a_circle_on_a_sphere_is_walked_in_order() {
    conic_walk::circle_on_a_sphere(&hold);
}

#[test]
fn a_meridian_circle_on_a_torus_is_walked_in_order() {
    conic_walk::meridian_circles_on_a_torus(&hold);
}

#[test]
fn a_concentric_circle_on_a_torus_is_walked_in_order() {
    conic_walk::concentric_circles_on_a_torus(&hold);
}

#[test]
fn a_tilted_ellipse_on_a_cone_is_walked_in_order() {
    conic_walk::tilted_ellipse_on_a_cone(&hold);
}

#[test]
fn an_axis_normal_circle_on_a_cone_is_walked_in_order() {
    conic_walk::axis_normal_circle_on_a_cone(&hold);
}

/// [`conic_walk::off_a_steep_flank`], by foot.
#[test]
fn off_a_steep_flank_the_feet_refuse_rather_than_order_otherwise() {
    conic_walk::off_a_steep_flank(|(_, section), _, read| by_foot(section, read));
}
