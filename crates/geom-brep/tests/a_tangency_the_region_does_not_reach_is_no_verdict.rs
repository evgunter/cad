//! **A tangency the region does not reach is no verdict of the section**
//! (`geom_brep::pair_section`, `PairSection::decided`): each arm that
//! lists its tangent locus over the operation's region (plane ×
//! cylinder's tangent ruling, two cylinders' tangent ruling, outer touch,
//! pinch and bisector nodes, a cone pair's touch on its rulings, and
//! plane × cone's tangent generator) lists nothing and records no
//! tangency where the region is decided clear of that locus, keeps the
//! tangency where the region reaches it or its boundary stands within
//! the band of it, and keeps every coincidence it stood on either way.
//!
//! Every pose is read as written and again on an oblique axis with a
//! moved origin (`Placed::oblique`), in both operand orders.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4};
use geom::Surface;
use geom_brep::{Coincident, ExtentBall, PairSection, SectionRead};
use geom_core::test_support::Placed;
use geom_core::{NoLane, Point3, Vec3};

fn p(x: f64, y: f64, z: f64) -> Point3<f64> {
    Point3::new(x, y, z)
}

fn v(x: f64, y: f64, z: f64) -> Vec3<f64> {
    Vec3::new(x, y, z)
}

fn plane(at: Placed, origin: Point3<f64>, normal: Vec3<f64>) -> Surface<f64> {
    let normal = at.vec(normal.normalize());
    Surface::Plane {
        frame: geom::Frame::new(at.point(origin), normal, normal.orthonormal_basis().0),
    }
}

fn wall(at: Placed, origin: Point3<f64>, axis: Vec3<f64>, r: f64) -> Surface<f64> {
    let axis = at.vec(axis.normalize());
    Surface::Cylinder {
        frame: geom::Frame::new(at.point(origin), axis, axis.orthonormal_basis().0),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

fn cone(at: Placed, apex: Point3<f64>, axis: Vec3<f64>, alpha: f64) -> Surface<f64> {
    let axis = at.vec(axis.normalize());
    Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(at.point(apex), axis, axis.orthonormal_basis().0),
        geom::ConeSlope::fixture_half_angle(alpha),
    ))
}

fn built(
    what: &str,
    a: &Surface<f64>,
    b: &Surface<f64>,
    region: ExtentBall<f64>,
) -> PairSection<f64> {
    match geom_brep::pair_section(a, b, Some(region), None::<NoLane>, band()) {
        Ok(SectionRead::Built(section)) => section,
        other => panic!("{what}: expected the section, got {other:?}"),
    }
}

/// **Where a region stands to the locus**, `d` the distance from its
/// centre to the locus's nearest point.
#[derive(Clone, Copy, Debug)]
enum Stand {
    /// Radius `d / 2`: clear by half the distance.
    Clear,
    /// Radius `d − 8·escalate`: clear by a few times the band.
    JustClear,
    /// Radius `d`: its boundary on the locus, inside the band.
    OnIt,
}

impl Stand {
    fn radius(self, d: f64) -> f64 {
        match self {
            Self::Clear => d / 2.0,
            Self::JustClear => d - 8.0 * band().escalate(),
            Self::OnIt => d,
        }
    }
}

/// **One pose**: its two surfaces in the base frame, the nearest point
/// of its tangent locus, the side the regions stand on, how near a
/// region may come where the arm's own reading of the locus is coarser
/// than the band (`None`: a closed form, read to the band), and the
/// coincidences it stands on.
struct Pose {
    label: &'static str,
    pair: fn(Placed) -> (Surface<f64>, Surface<f64>),
    locus: Point3<f64>,
    off: Vec3<f64>,
    d: f64,
    coarse: Option<f64>,
    coincidences: &'static [Coincident],
}

/// The rod about `x` whose wall touches the unit cone at `(0, 1, 1)` from
/// outside, its axis `0.3` out along the cone's normal there.
fn rod_on_the_cone(at: Placed) -> (Surface<f64>, Surface<f64>) {
    let q = p(0.0, 1.0, 1.0);
    let n = v(0.0, 1.0, -1.0).normalize();
    (
        cone(at, Point3::origin(), Vec3::unit_z(), FRAC_PI_4),
        wall(at, q + n * 0.3, Vec3::unit_x(), 0.3),
    )
}

/// The narrow cone touching the unit cone at `(0, 1, 1)` from outside:
/// its ruling along `x` there, apex `2` back along it, axis turned `0.3`
/// toward the unit cone's outward normal, `α = 0.3`.
fn cone_on_the_cone(at: Placed) -> (Surface<f64>, Surface<f64>) {
    let q = p(0.0, 1.0, 1.0);
    let n = v(0.0, 1.0, -1.0).normalize();
    let beta: f64 = 0.3;
    (
        cone(at, Point3::origin(), Vec3::unit_z(), FRAC_PI_4),
        cone(
            at,
            q - Vec3::unit_x() * 2.0,
            Vec3::unit_x() * beta.cos() + n * beta.sin(),
            beta,
        ),
    )
}

fn poses() -> Vec<Pose> {
    vec![
        Pose {
            label: "a plane tangent to a wall along a ruling",
            pair: |at| {
                (
                    plane(at, p(1.0, 0.0, 0.0), Vec3::unit_x()),
                    wall(at, Point3::origin(), Vec3::unit_z(), 1.0),
                )
            },
            locus: p(1.0, 0.0, 0.3),
            off: Vec3::unit_x(),
            d: 4.0,
            coarse: None,
            coincidences: &[],
        },
        Pose {
            label: "parallel walls touching outside along a ruling",
            pair: |at| {
                (
                    wall(at, Point3::origin(), Vec3::unit_z(), 1.0),
                    wall(at, p(1.5, 0.0, 0.0), Vec3::unit_z(), 0.5),
                )
            },
            locus: p(1.0, 0.0, 0.3),
            off: v(0.0, 1.0, 0.0),
            d: 4.0,
            coarse: None,
            coincidences: &[],
        },
        Pose {
            label: "parallel walls touching inside along a ruling",
            pair: |at| {
                (
                    wall(at, Point3::origin(), Vec3::unit_z(), 1.0),
                    wall(at, p(0.5, 0.0, 0.0), Vec3::unit_z(), 0.5),
                )
            },
            locus: p(1.0, 0.0, 0.3),
            off: Vec3::unit_x(),
            d: 4.0,
            coarse: None,
            coincidences: &[],
        },
        Pose {
            label: "crossing walls touching outside at a point",
            pair: |at| {
                (
                    wall(at, Point3::origin(), Vec3::unit_z(), 1.0),
                    wall(at, p(0.0, 1.5, 0.0), Vec3::unit_x(), 0.5),
                )
            },
            locus: p(0.0, 1.0, 0.0),
            off: v(0.0, -1.0, 0.0),
            d: 4.0,
            coarse: None,
            coincidences: &[],
        },
        Pose {
            label: "a rod touching the cone from outside",
            pair: rod_on_the_cone,
            locus: p(0.0, 1.0, 1.0),
            off: v(0.0, -2.0, 1.0).normalize(),
            d: 20f64.sqrt(),
            coarse: Some(1e-5),
            coincidences: &[],
        },
        Pose {
            label: "a narrow cone touching the cone from outside",
            pair: cone_on_the_cone,
            locus: p(0.0, 1.0, 1.0),
            off: v(0.0, -2.0, 1.0).normalize(),
            d: 20f64.sqrt(),
            coarse: Some(1e-5),
            coincidences: &[],
        },
        Pose {
            label: "a plane through the apex tangent to the cone",
            pair: |at| {
                (
                    plane(at, Point3::origin(), v(0.0, 1.0, -1.0)),
                    cone(at, Point3::origin(), Vec3::unit_z(), FRAC_PI_4),
                )
            },
            locus: p(0.0, FRAC_1_SQRT_2, FRAC_1_SQRT_2),
            off: Vec3::unit_x(),
            d: 5.0,
            coarse: None,
            coincidences: &[Coincident::ConeApex],
        },
    ]
}

/// **Each arm drops the tangency of a locus the region is decided clear
/// of, and keeps it where the region reaches it**, in every pose
/// ([`poses`]), both frames and both orders: clear by half the distance
/// and by a few times the band, nothing listed and no tangency; the
/// boundary on the locus (inside the band, so the region may reach it),
/// and a region about the locus, the tangency kept and the locus listed.
/// The coincidences stand in every region. A cone pair's touch point is
/// the sweep's reading at its core's middle, coarser than the band
/// (measured `2.0e-7` to `3.5e-7` m off the touch in these poses, at ε
/// 1e-6, 1e-9 and 1e-12 alike), so its near region stands `1e-5` m
/// farther off than a closed form's few bands, and it has no region on
/// the touch.
///
/// Where the cone sweep's ceiling over the touch's core reads in band
/// (`RulingRead::Tangency`; the narrow cone on the oblique axis at ε
/// 1e-6, the rod there at 1e-12), the section escalates before any
/// region is read, so it escalates in every region alike, which the row
/// checks and then skips the pose
/// (`work/sectcone/a-narrow-cones-crossing-escalates-its-ruling-tangency-at-the-widest-band.md`).
///
/// Red against `decided` pushing the tangency whatever the region, in any
/// arm (the cylinder pair's `reached`, plane × cylinder's and plane ×
/// cone's, the cone sweep's `held` filter).
#[test]
fn a_tangency_the_region_is_clear_of_is_no_verdict() {
    let escalated = |r: &Result<SectionRead<f64>, geom_brep::SectionError>| {
        matches!(
            r,
            Err(geom_brep::SectionError::Escalated(diag))
                if diag.predicate == Some(geom_brep::RulingRead::Tangency.erased())
        )
    };
    let mut skipped = Vec::new();
    for pose in poses() {
        for at in [Placed::identity(), Placed::oblique()] {
            let (a, b) = (pose.pair)(at);
            let centre = at.point(pose.locus - pose.off.normalize() * pose.d);
            let mut regions: Vec<(String, ExtentBall<f64>, bool)> = Vec::new();
            for stand in [Stand::Clear, Stand::JustClear, Stand::OnIt] {
                let r = match (stand, pose.coarse) {
                    (Stand::JustClear, Some(coarse)) => stand.radius(pose.d) - coarse,
                    (Stand::OnIt, Some(coarse)) => stand.radius(pose.d) + coarse,
                    _ => stand.radius(pose.d),
                };
                let kept = matches!(stand, Stand::OnIt);
                regions.push((format!("{stand:?}"), ExtentBall::fixture(centre, r), kept));
            }
            regions.push((
                "reached".to_owned(),
                ExtentBall::fixture(at.point(pose.locus), 2.0),
                true,
            ));
            for (order, x, y) in [("a, b", &a, &b), ("b, a", &b, &a)] {
                let read =
                    |region| geom_brep::pair_section(x, y, Some(region), None::<NoLane>, band());
                if pose.coarse.is_some() && escalated(&read(regions[regions.len() - 1].1)) {
                    skipped.push((pose.label, at.angle, order));
                    for (stand, region, _) in &regions {
                        assert!(
                            escalated(&read(*region)),
                            "{}, {at:?}, {stand}, {order}: escalates in every region",
                            pose.label
                        );
                    }
                    continue;
                }
                for (stand, region, kept) in &regions {
                    let what = format!("{}, {at:?}, {stand}, {order}", pose.label);
                    let section = built(&what, x, y, *region);
                    assert_eq!(
                        section.tangency().is_some(),
                        *kept,
                        "{what}: the tangency {}: {:?}",
                        if *kept { "kept" } else { "dropped" },
                        section.decided()
                    );
                    let listed = section.counted().expect("a closed form counts");
                    assert_eq!(
                        !listed.is_empty(),
                        *kept,
                        "{what}: the locus listed where the tangency is kept: {listed:?}"
                    );
                    let records: Vec<_> = section.coincidences().map(|(c, _)| c).collect();
                    assert_eq!(records, pose.coincidences, "{what}: the coincidences");
                }
            }
        }
    }
    // The measured escalations: one cone pose on the oblique axis, in
    // its two orders, at ε 1e-6 or at 1e-12 (none at the default).
    assert!(
        skipped.len() <= 2 && skipped.iter().all(|&(_, angle, _)| angle != 0.0),
        "at most one cone pose escalates, on the oblique axis: {skipped:?}"
    );
}

/// **The cylinder pair's pinch and bisector drop their tangency where the
/// region is clear of the pair**: the thinner wall touching the fatter
/// from inside, and two equal walls on meeting axes, against a ball of
/// radius 0.1 at `(0, 0, 30)`, both frames and both orders: nothing
/// listed, no tangency, and the bisector's two coincidences kept. Red
/// against the cylinder pair keeping `pose.tangency()` whatever its
/// listing.
#[test]
fn the_pinch_and_the_bisector_drop_their_tangency_clear_of_the_region() {
    for at in [Placed::identity(), Placed::oblique()] {
        let far = ExtentBall::fixture(at.point(p(0.0, 0.0, 30.0)), 0.1);
        let fat = wall(at, Point3::origin(), Vec3::unit_z(), 1.0);
        let turned = Vec3::unit_z() * 0.4f64.cos() + Vec3::unit_x() * 0.4f64.sin();
        let poses = [
            (
                "the pinch",
                fat.clone(),
                wall(at, p(0.0, 0.5, 0.0), Vec3::unit_x(), 0.5),
                vec![],
            ),
            (
                "the bisector",
                wall(at, Point3::origin(), Vec3::unit_z(), 0.5),
                wall(at, p(0.6, 0.0, 0.0), turned, 0.5),
                vec![Coincident::CylinderRadii, Coincident::CylinderAxesMeet],
            ),
        ];
        for (label, a, b, coincidences) in &poses {
            for (order, x, y) in [("a, b", a, b), ("b, a", b, a)] {
                let what = format!("{label}, {at:?}, {order}");
                let near = built(
                    &what,
                    x,
                    y,
                    ExtentBall::fixture(at.point(Point3::origin()), 2.0),
                );
                assert!(near.tangency().is_some(), "{what}: reached, the tangency");
                let section = built(&what, x, y, far);
                assert!(
                    section.counted().is_some_and(<[_]>::is_empty),
                    "{what}: nothing listed"
                );
                assert!(section.tangency().is_none(), "{what}: no tangency");
                let records: Vec<_> = section.coincidences().map(|(c, _)| c).collect();
                assert_eq!(&records, coincidences, "{what}: the coincidences");
            }
        }
    }
}

/// The rod about `x` through `(0, 0, 1)`, radius `1/√2`, against the unit
/// cone: tangent to it at `(0, ±½, ½)`, where the two branches
/// `x = ±√2·(z − ½)` of the section cross (two crossing touches).
fn rod_across_the_cone(at: Placed) -> (Surface<f64>, Surface<f64>) {
    (
        cone(at, Point3::origin(), Vec3::unit_z(), FRAC_PI_4),
        wall(at, p(0.0, 0.0, 1.0), Vec3::unit_x(), FRAC_1_SQRT_2),
    )
}

/// The `Tangency` verdicts among a section's: one per touch it keeps.
fn tangencies(section: &PairSection<f64>) -> usize {
    section
        .decided()
        .iter()
        .filter(|z| z.decision.kind() == geom_brep::ZeroKind::Tangency)
        .count()
}

/// **Arcs inside the region beside crossings past it carry, with no
/// tangency**: the rod across the cone ([`rod_across_the_cone`]) against
/// a ball of radius 0.6 at `(1.2, 0, 1.5)`, which cuts one arc of the
/// branch `x = √2·(z − ½)` over the rod's top and holds neither crossing,
/// both frames and both orders. The section lists that one cut arc, no
/// node and no verdict, and the carry marches it, the reader of the
/// tangency (`ssi::march_cone_ruled`, through `PairSection::carry`)
/// taking the pose as a transverse `Sheets` pose: one carried component.
/// On main the two crossings' verdicts stood beside no listed node, and
/// the carry refused as `SsiError::WrongLane`.
///
/// Red against the cone sweep pushing every touch's verdict (no `held`
/// filter), or a crossing's whatever the region.
#[test]
fn arcs_inside_the_region_beside_crossings_past_it_carry() {
    for at in [Placed::identity(), Placed::oblique()] {
        let (a, b) = rod_across_the_cone(at);
        let region = ExtentBall::fixture(at.point(p(1.2, 0.0, 1.5)), 0.6);
        for (order, x, y) in [("a, b", &a, &b), ("b, a", &b, &a)] {
            let what = format!("{at:?}, {order}");
            let section = built(&what, x, y, region);
            // The carry first: the reader the verdict list reaches.
            let carried = section
                .carry(Some(geom_brep::SsiLane::marched()), band())
                .unwrap_or_else(|e| panic!("{what}: the carry refused: {e:?}"));
            assert_eq!(carried.components().len(), 1, "{what}: one carried arc");
            assert!(
                section.decided().is_empty(),
                "{what}: no verdict: {:?}",
                section.decided()
            );
            let listed = section.counted().expect("the sweep counts");
            assert!(
                matches!(listed, [c] if c.cut_ends.is_some()),
                "{what}: one cut arc: {listed:?}"
            );
            assert!(section.nodes().is_empty(), "{what}: no node");
        }
    }
}

/// **A crossing the region does not hold leaves no verdict, one it holds
/// keeps its own**: the rod across the cone ([`rod_across_the_cone`])
/// against a ball of radius 0.3 about the crossing at `(0, ½, ½)`, which
/// the other, at `(0, −½, ½)`, stands 1 m from, both frames and both
/// orders: one `RulingRead::Tangency` verdict and one node, the held
/// crossing's. Against a ball about both, two verdicts and two nodes.
///
/// Red against the sweep keeping a crossing's verdict whatever the
/// region (`t.crossing || held(t.at)`): two verdicts beside one node.
#[test]
fn a_crossing_the_region_does_not_hold_leaves_no_verdict() {
    let ruling_tangency = geom_brep::RulingRead::Tangency.erased();
    for at in [Placed::identity(), Placed::oblique()] {
        let (a, b) = rod_across_the_cone(at);
        let one = ExtentBall::fixture(at.point(p(0.0, 0.5, 0.5)), 0.3);
        let both = ExtentBall::fixture(at.point(p(0.0, 0.0, 0.5)), 0.8);
        for (order, x, y) in [("a, b", &a, &b), ("b, a", &b, &a)] {
            for (label, region, n) in [("one", one, 1), ("both", both, 2)] {
                let what = format!("{at:?}, {order}, {label}");
                let section = built(&what, x, y, region);
                assert_eq!(
                    tangencies(&section),
                    n,
                    "{what}: a verdict per held crossing: {:?}",
                    section.decided()
                );
                assert!(
                    section.decided().iter().all(|z| matches!(
                        z.decision,
                        geom_brep::SectionDecision::Tangency(name) if name == ruling_tangency
                    )),
                    "{what}: the sweep's verdicts: {:?}",
                    section.decided()
                );
                assert_eq!(section.nodes().len(), n, "{what}: a node per held crossing");
            }
        }
    }
}

/// **The bisector's arcs the region cuts short of its nodes carry, with
/// no tangency**: two equal walls on meeting axes (the bisector row's
/// pose, [`the_pinch_and_the_bisector_drop_their_tangency_clear_of_the_region`])
/// against a ball of radius 0.2 at `(0.5, 0, −1.52)`, on both walls and
/// clear of both nodes, both frames and both orders: the four half
/// ellipses listed whole and flagged cut, no node, no
/// tangency, the two coincidences kept, and the four carried.
///
/// Red against the cylinder pair keeping the bisector's tangency where
/// any component is listed (its `listed` read off the listing, as the
/// other stances', in place of the nodes).
#[test]
fn the_bisectors_arcs_short_of_its_nodes_carry_with_no_tangency() {
    for at in [Placed::identity(), Placed::oblique()] {
        let turned = Vec3::unit_z() * 0.4f64.cos() + Vec3::unit_x() * 0.4f64.sin();
        let a = wall(at, Point3::origin(), Vec3::unit_z(), 0.5);
        let b = wall(at, p(0.6, 0.0, 0.0), turned, 0.5);
        let region = ExtentBall::fixture(at.point(p(0.5, 0.0, -1.52)), 0.2);
        for (order, x, y) in [("a, b", &a, &b), ("b, a", &b, &a)] {
            let what = format!("{at:?}, {order}");
            let section = built(&what, x, y, region);
            let listed = section.counted().expect("the sweep counts");
            assert!(
                listed.len() == 4
                    && listed.iter().all(|c| matches!(
                        c.shape,
                        geom_brep::ComponentShape::Open { ends } if ends.cut
                    )),
                "{what}: four cut arcs: {listed:?}"
            );
            assert!(section.nodes().is_empty(), "{what}: no node");
            assert!(section.tangency().is_none(), "{what}: no tangency");
            let records: Vec<_> = section.coincidences().map(|(c, _)| c).collect();
            assert_eq!(
                records,
                [Coincident::CylinderRadii, Coincident::CylinderAxesMeet],
                "{what}: the coincidences"
            );
            let carried = section
                .carry(Some(geom_brep::SsiLane::marched()), band())
                .unwrap_or_else(|e| panic!("{what}: the carry refused: {e:?}"));
            assert_eq!(carried.components().len(), 4, "{what}: four carried arcs");
        }
    }
}
