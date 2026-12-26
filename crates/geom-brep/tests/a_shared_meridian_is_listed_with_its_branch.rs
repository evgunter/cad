//! **A cylinder and a ring torus of one radius, the cylinder's axis on the
//! torus's core circle, list the meridian that they share and the branch
//! that they cross along** (`geom_brep::pair_section::shared_meridian`):
//! four arcs between the two neutral points, where `κ_rel` is zero, the
//! meridian's two marked as a touch and the branch's two carried.
//!
//! Every expected value here is taken from the torus's own equation, and
//! none from the closed form that the kernel reads.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use geom::Surface;
use geom_brep::{
    CarriedSection, ClassCarrier, ComponentShape, NodeSides, PairSection, PairSide, SectionRead,
    SiteReading, SsiLane,
};
use geom_core::test_support::Placed;
use geom_core::{Point3, Tol, Vec3};

/// A pose of the class before it is placed: the torus `(R, r)` about `y`
/// through the origin, the cylinder along `±z` through `(±R, 0, 0)`.
#[derive(Clone, Copy, Debug)]
struct Pose {
    big_r: f64,
    r: f64,
    /// Which side of the torus's axis the cylinder touches.
    side: f64,
    /// Which way the cylinder's axis runs.
    along: f64,
    at: Placed,
}

impl Pose {
    fn torus(self) -> Surface<f64> {
        Surface::Torus {
            frame: geom::Frame::new(
                self.at.point(Point3::origin()),
                self.at.vec(Vec3::unit_y()),
                self.at.vec(Vec3::unit_x()),
            ),
            ring: geom::RingTorus::fixture(self.big_r, self.r, Tol::witness()),
        }
    }

    /// The cylinder, `out` farther from the torus's axis than the core and
    /// `wider` than the tube.
    fn cylinder(self, out: f64, wider: f64) -> Surface<f64> {
        Surface::Cylinder {
            frame: geom::Frame::new(
                self.at
                    .point(Point3::new(self.side * (self.big_r + out), 0.0, 0.7)),
                self.at.vec(Vec3::new(0.0, 0.0, self.along)),
                self.at.vec(Vec3::unit_x()),
            ),
            radius: geom::Radius::fixture(self.r + wider, Tol::witness()),
        }
    }

    /// `p`'s signed distance from the torus, positive outside.
    fn off_torus(self, p: Point3<f64>) -> f64 {
        let q = p - self.at.point(Point3::origin());
        let y = q.dot(self.at.vec(Vec3::unit_y()));
        let x = q.dot(self.at.vec(Vec3::unit_x()));
        let z = q.dot(self.at.vec(Vec3::unit_z()));
        (x.hypot(z) - self.big_r).hypot(y) - self.r
    }

    /// `p`'s signed distance from the cylinder, positive outside.
    fn off_cylinder(self, p: Point3<f64>) -> f64 {
        let q = p - self.at.point(Point3::new(self.side * self.big_r, 0.0, 0.0));
        let y = q.dot(self.at.vec(Vec3::unit_y()));
        let x = q.dot(self.at.vec(Vec3::unit_x()));
        x.hypot(y) - self.r
    }
}

/// Both places of the torus, both ways of the axis, upright and turned, at
/// three scales and three slendernesses.
fn poses() -> impl Iterator<Item = Pose> {
    [(3.0, 1.0), (0.3, 0.1), (45.0, 20.0), (1.0, 0.9)]
        .into_iter()
        .flat_map(|(big_r, r)| {
            [1.0, -1.0].into_iter().flat_map(move |side| {
                [1.0, -1.0].into_iter().flat_map(move |along| {
                    [Placed::identity(), Placed::oblique()].map(|at| Pose {
                        big_r,
                        r,
                        side,
                        along,
                        at,
                    })
                })
            })
        })
}

fn section(a: &Surface<f64>, b: &Surface<f64>, what: &str) -> PairSection<f64> {
    match geom_brep::pair_section(a, b, None, Some(SsiLane::marched()), band()) {
        Ok(SectionRead::Built(section)) => section,
        read => panic!("{what}: the value builds, got {read:?}"),
    }
}

/// The two operands in the order asked, and the torus's place in it.
fn ordered(pose: Pose, torus_first: bool) -> ([Surface<f64>; 2], PairSide) {
    let (t, c) = (pose.torus(), pose.cylinder(0.0, 0.0));
    if torus_first {
        ([t, c], PairSide::First)
    } else {
        ([c, t], PairSide::Second)
    }
}

/// **The class lists two arcs of the meridian and two of the branch, joined
/// at the two neutral points**, on every pose and in both orders, and the
/// set winds about both surfaces. In each sector of a node the surface that
/// the value says is above is the one that the two distances say is.
/// A side read the wrong way round, or alternating as at a crossing: red.
#[test]
fn the_meridian_and_the_branch_are_listed_with_their_nodes() {
    for pose in poses() {
        for torus_first in [true, false] {
            let what = format!("{pose:?}, torus first {torus_first}");
            let ([a, b], torus) = ordered(pose, torus_first);
            let read = section(&a, &b, &what);
            let listed = read.counted().expect("the class counts its arcs");
            let touching = |k: usize| matches!(listed[k].carrier, ClassCarrier::Touching { .. });
            assert_eq!(
                (0..listed.len()).map(touching).collect::<Vec<_>>(),
                [true, true, false, false],
                "{what}"
            );
            assert!(
                listed
                    .iter()
                    .all(|c| matches!(c.shape, ComponentShape::Open { .. })),
                "{what}"
            );
            let [set] = read.node_sets() else {
                panic!("{what}: one set, got {:?}", read.node_sets());
            };
            assert_eq!(set.winds, [true, true], "{what}");
            assert_eq!(read.nodes().len(), 2, "{what}");
            for node in read.nodes() {
                assert_eq!(node.sides, NodeSides::Across(torus), "{what}");
                assert!(pose.off_torus(node.point).abs() < 1e-12 * pose.big_r);
                assert!(pose.off_cylinder(node.point).abs() < 1e-12 * pose.big_r);
                for sector in 0..4 {
                    // Well within the branch's `w² < 4Rx` where `x > 0`.
                    let l = pose.r * 0.02;
                    let x = if matches!(sector, 0 | 3) { l } else { -l };
                    let w = if sector < 2 { 0.5 * l } else { -0.5 * l };
                    let q = node.point + node.lines[0] * x + node.lines[1] * w;
                    // The lower of the two distances along the outward
                    // normal is the outer surface's.
                    let torus_above = pose.off_torus(q) < pose.off_cylinder(q);
                    let want = if torus_above { torus } else { torus.other() };
                    assert_eq!(node.above_in(sector), Some(want), "{what}, sector {sector}");
                }
            }
        }
    }
}

fn carried(pose: Pose, torus_first: bool, what: &str) -> CarriedSection<f64> {
    let ([a, b], _) = ordered(pose, torus_first);
    section(&a, &b, what)
        .carry(Some(SsiLane::marched()), band())
        .unwrap_or_else(|e| panic!("{what}: the class carries, got {e:?}"))
}

/// **The branch is carried node to node, on both surfaces within the
/// band**, and a site reads what it stands on: a point of the branch its
/// arc, a point of the meridian an arc marked as a touch, a neutral point
/// the node.
#[test]
fn the_branch_is_carried_between_the_nodes() {
    let zero = band().zero();
    let poses: Vec<Pose> = poses().collect();
    // One pose of each slenderness, over both places of the torus, both
    // ways of the axis, both placements and both orders.
    for (k, torus_first) in [(0, true), (13, false), (18, false), (31, true)] {
        let pose = poses[k];
        let what = format!("{pose:?}, torus first {torus_first}");
        let carried = carried(pose, torus_first, &what);
        assert_eq!(
            (0..carried.components().len())
                .map(|k| carried.touches(k))
                .collect::<Vec<_>>(),
            [true, true, false, false],
            "{what}"
        );
        for (k, c) in carried.components().iter().enumerate() {
            let (t0, t1) = c.span();
            for i in 0..=64 {
                let p = c
                    .carrier()
                    .curve()
                    .eval(t0 + (t1 - t0) * f64::from(i) / 64.0);
                let off = pose.off_torus(p).abs().max(pose.off_cylinder(p).abs());
                assert!(off <= zero, "{what}, arc {k} at {i}: {off:e} off a surface");
            }
            let mid = c.carrier().curve().eval(t0 + (t1 - t0) * 0.4);
            match carried.site(mid, band()) {
                Ok(SiteReading::OnArc(foot)) => assert_eq!(foot.component, k, "{what}"),
                read => panic!("{what}, arc {k}: its own point reads {read:?}"),
            }
        }
        for node in carried.nodes() {
            assert!(
                matches!(carried.site(node.point, band()), Ok(SiteReading::AtNode(_))),
                "{what}: a neutral point is its node"
            );
        }
    }
}

/// **A pair a hair off the class is never read as the class past the band,
/// and is typed inside it.** The cylinder moves off the core circle or
/// widens past the tube: under the band's zero the pair is the class, and
/// between the band's two edges it is refused, or stays the bare tangency.
/// Well past them the reading is the pair's own without the class:
/// no node, and no arc marked as a touch. No step panics or lists the
/// class's arcs on a pair that is off it.
#[test]
fn a_pair_a_hair_off_the_class_is_typed() {
    let b = band();
    let (zero, escalate) = (b.zero(), b.escalate());
    let pose = Pose {
        big_r: 3.0,
        r: 1.0,
        side: 1.0,
        along: 1.0,
        at: Placed::oblique(),
    };
    for sign in [1.0, -1.0] {
        for by_radius in [false, true] {
            for off in [
                0.5 * zero,
                0.5 * (zero + escalate),
                2.0 * escalate,
                100.0 * escalate,
            ] {
                let d = sign * off;
                let c = if by_radius {
                    pose.cylinder(0.0, d)
                } else {
                    pose.cylinder(d, 0.0)
                };
                let what = format!("off by {d:e}, by radius {by_radius}");
                let read =
                    geom_brep::pair_section(&c, &pose.torus(), None, Some(SsiLane::marched()), b);
                let of_the_class = matches!(
                    &read,
                    Ok(SectionRead::Built(s)) if !s.nodes().is_empty()
                );
                assert_eq!(of_the_class, off < zero, "{what}: {read:?}");
                if off < zero {
                    let Ok(SectionRead::Built(s)) = &read else {
                        unreachable!()
                    };
                    // Half the band off, the class's curves stay within the
                    // band of both surfaces or the carry says that they do
                    // not.
                    if sign > 0.0
                        && let Ok(carried) = s.carry(Some(SsiLane::marched()), b)
                    {
                        for c in carried.components() {
                            let (t0, t1) = c.span();
                            for i in 0..=32 {
                                let t = t0 + (t1 - t0) * f64::from(i) / 32.0;
                                let p = c.carrier().curve().eval(t);
                                assert!(pose.off_torus(p).abs() <= escalate, "{what}");
                            }
                        }
                    }
                } else if off < escalate {
                    let bare = match &read {
                        Ok(SectionRead::Built(s)) => matches!(
                            s.counted(),
                            Some([c]) if matches!(c.carrier, ClassCarrier::Unminted(_))
                        ),
                        Ok(SectionRead::Elsewhere(_)) => false,
                        Err(_) => true,
                    };
                    assert!(bare, "{what}: undecided, got {read:?}");
                }
            }
        }
    }
}
