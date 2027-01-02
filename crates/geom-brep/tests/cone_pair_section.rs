//! **A cone against an oblique cylinder, another cone or a sphere on the
//! section value** (`geom_brep::pair_section`): the unit cone (apex at the
//! origin, axis `z`, `α = π/4`, `ρ = |z|`) against the poses of `topo`'s
//! `section_cert_cone_pair_rows`, read over a region (a sphere over its
//! own ball), each row both ways round and pinned against a traced
//! section; and the general components carried, marched from their
//! witnesses (`ssi::march_cone_ruled`), every sample of every carrier on
//! both surfaces.
//!
//! The oracle ([`traced`]) shares no code with the value: it solves the
//! partner's implicit equation along each of a dense fan of the cone's
//! rulings in closed form, keeps the roots inside the region, and joins
//! roots on neighbouring rulings, and the two roots of one ruling, that
//! stand within a link of each other. Each connected cluster is one
//! component inside the region, or one node-joined set; a cluster of
//! roots at the apex alone is the apex touch, which a sign change does
//! not see. Every row asserts its shapes, its count against the trace,
//! each witness on both carriers and on its own cluster, and each cut end
//! on the region's boundary.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_3, FRAC_PI_4, TAU};
use geom::Surface;
use geom_brep::ssi::{self, SsiError};
use geom_brep::{
    CarriedSection, CarryError, CarryRefusal, ClassCarrier, Coincident, ComponentShape, ExtentBall,
    NoCarrier, PairPose, PairSection, SectionDecision, SectionError, SectionRead, SsiLane,
};
use geom_core::{Band, Point3, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn p(x: f64, y: f64, z: f64) -> Point3<f64> {
    Point3::new(x, y, z)
}

fn cone_about(apex: Point3<f64>, axis: Vec3<f64>, alpha: f64) -> Surface<f64> {
    let axis = axis.normalize();
    Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(apex, axis, axis.orthonormal_basis().0),
        geom::ConeSlope::fixture_half_angle(alpha),
    ))
}

fn unit_cone() -> Surface<f64> {
    cone_about(Point3::origin(), Vec3::unit_z(), FRAC_PI_4)
}

fn sphere(center: Point3<f64>, r: f64) -> Surface<f64> {
    Surface::Sphere {
        frame: geom::Frame::new(center, Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

fn cylinder(origin: Point3<f64>, axis: Vec3<f64>, r: f64) -> Surface<f64> {
    let axis = axis.normalize();
    Surface::Cylinder {
        frame: geom::Frame::new(origin, axis, axis.orthonormal_basis().0),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

/// The region every row reads over unless it names its own.
fn region() -> ExtentBall<f64> {
    ExtentBall::fixture(Point3::origin(), 5.0)
}

fn read(
    a: &Surface<f64>,
    b: &Surface<f64>,
    region: ExtentBall<f64>,
) -> Result<SectionRead<f64>, SectionError> {
    geom_brep::pair_section(a, b, Some(region), None::<geom_core::NoLane>, band())
}

fn built(a: &Surface<f64>, b: &Surface<f64>, region: ExtentBall<f64>) -> PairSection<f64> {
    match read(a, b, region) {
        Ok(SectionRead::Built(section)) => section,
        other => panic!("expected the section, got {other:?}"),
    }
}

// -------------------------------------------------------------------
// The traced oracle
// -------------------------------------------------------------------

/// The roots `t` of the partner's equation along `x(t) = b + t·v`, `v`
/// unit, in closed form: against a cylinder `|(x − o) × d|² = r²`,
/// against a cone `((x − k)·d)² = cos²α |x − k|²`, against a sphere
/// `|x − c|² = R²`.
fn roots_along(partner: &Surface<f64>, b: Point3<f64>, v: Vec3<f64>) -> Vec<f64> {
    let (a2, a1, a0) = match *partner {
        Surface::Cylinder { frame, radius } => {
            let d = frame.axis().normalize();
            let (w, vv) = ((b - frame.origin()).cross(d), v.cross(d));
            (
                vv.dot(vv),
                2.0 * w.dot(vv),
                w.dot(w) - radius.get() * radius.get(),
            )
        }
        Surface::Cone(cone) => {
            let d = cone.axis().normalize();
            let c2 = cone.slope().cos().powi(2);
            let w = b - cone.apex();
            let (dw, dv) = (d.dot(w), d.dot(v));
            (
                dv * dv - c2,
                2.0 * (dw * dv - c2 * w.dot(v)),
                dw * dw - c2 * w.dot(w),
            )
        }
        Surface::Sphere { frame, radius } => {
            let w = b - frame.origin();
            (
                v.dot(v),
                2.0 * w.dot(v),
                w.dot(w) - radius.get() * radius.get(),
            )
        }
        _ => panic!("the oracle reads a cylinder, a cone or a sphere partner"),
    };
    // A ruling through an apex on the partner, in its tangent plane,
    // has a double root there, which rounding reads a hair below zero:
    // the rows are of unit scale, so `1e-14` is far past that rounding
    // and far inside every discriminant the rows read off zero.
    let disc = a1 * a1 - 4.0 * a2 * a0;
    if disc < -1e-14 {
        return Vec::new();
    }
    let disc = disc.max(0.0);
    let q = -0.5 * (a1 + a1.signum() * disc.sqrt());
    let mut out = Vec::new();
    if a2 != 0.0 {
        out.push(q / a2);
    }
    // `q` at rounding's scale is that double root at the apex, which
    // `q/a2` already places: `a0/q` would read rounding over rounding.
    if q.abs() > 1e-12 {
        out.push(a0 / q);
    }
    out
}

/// The traced section of the cone `cone` against `partner` inside
/// `region`: clusters of points, each a component (or a node-joined set)
/// inside the region, and whether each is the apex alone.
struct Trace {
    points: Vec<Point3<f64>>,
    ruling_of: Vec<usize>,
    cluster: Vec<usize>,
    apex_only: Vec<bool>,
    link: f64,
}

/// The rulings the trace solves along.
const RULINGS: usize = 40_000;

/// **The points' clusters**: each joined to the points within `link` on
/// its own ruling and the next (the last ruling to the first), those not
/// `kept` left out (labelled `usize::MAX`); and the cluster count.
fn clusters(
    points: &[Point3<f64>],
    ruling_of: &[usize],
    link: f64,
    kept: &dyn Fn(Point3<f64>) -> bool,
) -> (Vec<usize>, usize) {
    let mut parent: Vec<usize> = (0..points.len()).collect();
    let mut by_ruling: Vec<Vec<usize>> = vec![Vec::new(); RULINGS];
    for (i, &k) in ruling_of.iter().enumerate() {
        if kept(points[i]) {
            by_ruling[k].push(i);
        }
    }
    for k in 0..RULINGS {
        let next = (k + 1) % RULINGS;
        for &i in &by_ruling[k] {
            for &j in by_ruling[k].iter().chain(&by_ruling[next]) {
                if i != j && (points[i] - points[j]).norm() <= link {
                    let (ri, rj) = (find(&mut parent, i), find(&mut parent, j));
                    parent[ri] = rj;
                }
            }
        }
    }
    let mut label = vec![usize::MAX; points.len()];
    let mut count = 0;
    let cluster = (0..points.len())
        .map(|i| {
            if !kept(points[i]) {
                return usize::MAX;
            }
            let r = find(&mut parent, i);
            if label[r] == usize::MAX {
                label[r] = count;
                count += 1;
            }
            label[r]
        })
        .collect();
    (cluster, count)
}

fn find(parent: &mut [usize], i: usize) -> usize {
    let mut r = i;
    while parent[r] != r {
        r = parent[r];
    }
    let mut j = i;
    while parent[j] != r {
        let next = parent[j];
        parent[j] = r;
        j = next;
    }
    r
}

fn traced(
    cone: &Surface<f64>,
    partner: &Surface<f64>,
    region: ExtentBall<f64>,
    link: f64,
) -> Trace {
    let Surface::Cone(cone) = *cone else {
        panic!("the oracle rules a cone")
    };
    let (apex, axis) = (cone.apex(), cone.axis().normalize());
    let (n, m) = axis.orthonormal_basis();
    let (s, c) = cone.slope().sin_cos();
    let (centre, radius) = (region.center(), region.radius());
    let mut points = Vec::new();
    let mut ruling_of = Vec::new();
    for k in 0..RULINGS {
        #[allow(clippy::cast_precision_loss)]
        let phi = TAU * k as f64 / RULINGS as f64;
        let v = axis * c + (n * phi.cos() + m * phi.sin()) * s;
        for t in roots_along(partner, apex, v) {
            let x = apex + v * t;
            if (x - centre).norm() < radius {
                points.push(x);
                ruling_of.push(k);
            }
        }
    }
    let (cluster, clusters) = clusters(&points, &ruling_of, link, &|_| true);
    let mut apex_only = vec![true; clusters];
    for (i, x) in points.iter().enumerate() {
        if (*x - apex).norm() > link {
            apex_only[cluster[i]] = false;
        }
    }
    Trace {
        points,
        ruling_of,
        cluster,
        apex_only,
        link,
    }
}

impl Trace {
    /// The cluster a point stands within `link` of, if exactly one.
    fn cluster_at(&self, x: Point3<f64>, link: f64) -> Vec<usize> {
        let mut near: Vec<usize> = self
            .points
            .iter()
            .zip(&self.cluster)
            .filter(|(q, _)| (**q - x).norm() <= link)
            .map(|(_, &c)| c)
            .collect();
        near.sort_unstable();
        near.dedup();
        near
    }

    /// **The trace's stretches between nodes**: its points farther than
    /// `radius` from every node re-clustered, so a node-joined set falls
    /// into one cluster per arc; the stretch each of `witnesses` stands
    /// on, where exactly one.
    fn stretches(
        &self,
        nodes: &[Point3<f64>],
        radius: f64,
        witnesses: &[Point3<f64>],
    ) -> Vec<Option<usize>> {
        let kept = |x: Point3<f64>| nodes.iter().all(|n| (x - *n).norm() > radius);
        let (cluster, _) = clusters(&self.points, &self.ruling_of, self.link, &kept);
        witnesses
            .iter()
            .map(|w| {
                let mut near: Vec<usize> = self
                    .points
                    .iter()
                    .zip(&cluster)
                    .filter(|(q, c)| **c != usize::MAX && (**q - *w).norm() <= self.link)
                    .map(|(_, &c)| c)
                    .collect();
                near.sort_unstable();
                near.dedup();
                (near.len() == 1).then(|| near[0])
            })
            .collect()
    }

    /// The clusters that are not the apex alone.
    fn components(&self) -> usize {
        self.apex_only.iter().filter(|a| !**a).count()
    }
}

/// **What a row reads**, its shapes counted: loops, open components cut
/// by the region, open components ending at a node, points, and the
/// node-joined sets.
#[derive(Debug, PartialEq, Eq, Default)]
struct Shapes {
    loops: usize,
    cut: usize,
    noded: usize,
    points: usize,
    sets: usize,
}

/// **The row's section, checked against the trace** (module docs): the
/// cone `cone` first and then second, the same shapes both ways round.
fn checked(
    cone: &Surface<f64>,
    partner: &Surface<f64>,
    region: ExtentBall<f64>,
    link: f64,
) -> (Shapes, PairSection<f64>) {
    let trace = traced(cone, partner, region, link);
    let mut seen = None;
    for (a, b) in [(cone, partner), (partner, cone)] {
        let section = built(a, b, region);
        let listed = section.counted().expect("a cone pair's section is counted");
        let mut shapes = Shapes {
            sets: section.node_sets().len(),
            ..Shapes::default()
        };
        let mut clusters = Vec::new();
        // A touch is an isolated point the trace's roots may or may not
        // reach (a double root, read at rounding): its cluster, where it
        // has one, is the point's.
        let mut touched = Vec::new();
        let in_set = |i: usize| section.node_sets().iter().any(|s| s.arcs.contains(&i));
        for (i, c) in listed.iter().enumerate() {
            let w = c.witness.expect("every listed component is witnessed");
            for s in [a, b] {
                let r = geom_brep::implicit_residual(s, w);
                assert!(
                    r.abs() <= 1e-9,
                    "witness {w:?} of component {i} is {r:e} off {s:?}"
                );
            }
            assert!(
                (w - region.center()).norm() <= region.radius(),
                "witness {w:?} outside the region"
            );
            match c.shape {
                ComponentShape::Loop => shapes.loops += 1,
                ComponentShape::Point => {
                    shapes.points += 1;
                    touched.extend(trace.cluster_at(w, link));
                    continue;
                }
                ComponentShape::Open { ends } => {
                    if ends.nodes.nodes().iter().any(Option::is_some) {
                        shapes.noded += 1;
                    } else {
                        assert!(ends.cut, "an open component with no node is cut");
                        shapes.cut += 1;
                    }
                }
            }
            // A cut end is placed until its side of the boundary stops
            // deciding, its reading's enclosure within the band's
            // escalation edge of it: a few of those off it. A coarse
            // ceiling over every pose this file lists, its residuals
            // too; the rows that march a cut section read the measured
            // `2·` (`cut_ends_meet_the_marchs_ends`), on the poses
            // measured there.
            let placed = 10.0 * band().escalate();
            for x in c.cut_ends.into_iter().flatten() {
                let off = (x - region.center()).norm() - region.radius();
                assert!(
                    off.abs() <= placed,
                    "cut end {x:?} stands {off:e} off the region's boundary"
                );
                for s in [a, b] {
                    let r = geom_brep::implicit_residual(s, x);
                    assert!(r.abs() <= placed, "cut end {x:?} is {r:e} off {s:?}");
                }
            }
            let near = trace.cluster_at(w, link);
            assert_eq!(
                near.len(),
                1,
                "witness {w:?} of component {i} on one traced cluster: {near:?}"
            );
            if !in_set(i) {
                clusters.push(near[0]);
            }
        }
        for set in section.node_sets() {
            let first = listed[set.arcs[0]].witness.unwrap();
            clusters.push(trace.cluster_at(first, link)[0]);
            // Each arc of the set on its own stretch of the trace, the
            // nodes cut out. A witness within `radius + link` of a node
            // is skipped, so a wrong-arc witness close by a node passes
            // here; the seam row's ray-toward-witness test pins that case
            // (work/sectcone/checked-is-blind-to-a-wrong-arc-witness-by-a-node.md).
            let nodes: Vec<Point3<f64>> = section.nodes().iter().map(|n| n.point).collect();
            let witnesses: Vec<Point3<f64>> = set
                .arcs
                .iter()
                .map(|&k| listed[k].witness.unwrap())
                .collect();
            let radius = 4.0 * link;
            let mut on: Vec<usize> = Vec::new();
            for (w, stretch) in witnesses
                .iter()
                .zip(trace.stretches(&nodes, radius, &witnesses))
            {
                if nodes.iter().any(|n| (*w - *n).norm() <= radius + link) {
                    // A witness by a node reads no stretch of its own.
                    continue;
                }
                let stretch = stretch
                    .unwrap_or_else(|| panic!("arc witness {w:?} on no one stretch of the trace"));
                assert!(
                    !on.contains(&stretch),
                    "two arcs of a node-joined set on one stretch of the trace: {witnesses:?}"
                );
                on.push(stretch);
            }
        }
        let distinct = {
            let mut c = clusters.clone();
            c.sort_unstable();
            c.dedup();
            c.len()
        };
        assert_eq!(
            distinct,
            clusters.len(),
            "each component on its own traced cluster: {clusters:?}"
        );
        touched.sort_unstable();
        touched.dedup();
        touched.retain(|c| !trace.apex_only[*c] && !clusters.contains(c));
        assert_eq!(
            clusters.len(),
            trace.components() - touched.len(),
            "the components (each node-joined set one) against the traced clusters"
        );
        match &seen {
            None => seen = Some((shapes, section)),
            Some((first, _)) => assert_eq!(&shapes, first, "the same shapes both ways round"),
        }
    }
    seen.unwrap()
}

/// Every non-point component's carrier is the general rung's.
fn general(section: &PairSection<f64>) -> bool {
    section
        .counted()
        .unwrap()
        .iter()
        .filter(|c| c.shape != ComponentShape::Point)
        .all(|c| matches!(c.carrier, ClassCarrier::General))
}

// -------------------------------------------------------------------
// Cone × oblique cylinder
// -------------------------------------------------------------------

/// **A rod biting the cone's side cuts one null loop**: the rod about
/// `y = 1.3, z = 1` along `x`, radius `0.4`, its axis outside the cone.
/// The bite's pose (`topo`'s `a_rod_biting_the_side_cuts_one_null_loop`).
/// A sweep that reads the discriminant's two branch points as anything
/// but one arc: red.
#[test]
fn a_rod_biting_the_side_cuts_one_null_loop() {
    let bite = cylinder(p(0.0, 1.3, 1.0), Vec3::unit_x(), 0.4);
    let (shapes, section) = checked(&unit_cone(), &bite, region(), 0.05);
    assert_eq!(
        shapes,
        Shapes {
            loops: 1,
            ..Shapes::default()
        }
    );
    assert!(general(&section), "the loop is the march's");
    assert!(section.tangency().is_none() && section.nodes().is_empty());
    let loop_ = &section.counted().unwrap()[0];
    assert_eq!(loop_.winds, [false, false], "a null loop claims no winding");
}

/// **A rod through the cone cuts two loops**, the discriminant's four
/// branch points two arcs: the rod about `y = 0, z = 1` along `x`, radius
/// `0.2`.
#[test]
fn a_rod_through_the_cone_cuts_two_loops() {
    let rod = cylinder(p(0.0, 0.0, 1.0), Vec3::unit_x(), 0.2);
    let (shapes, _) = checked(&unit_cone(), &rod, region(), 0.05);
    assert_eq!(
        shapes,
        Shapes {
            loops: 2,
            ..Shapes::default()
        }
    );
}

/// **A fat steep wall about the apex cuts one loop round each nappe**: the
/// axis leans `0.3` rad off `z` through `(0.1, 0, 0)`, radius `1`. The
/// discriminant is positive round the whole turn, so each sheet is one
/// loop, on the nappe its `t` keeps, and each winds about both. A
/// sweep reading one sheet, or both on one nappe: red.
#[test]
fn a_fat_steep_wall_cuts_one_loop_round_each_nappe() {
    let lean = 0.3f64;
    let wall = cylinder(
        p(0.1, 0.0, 0.0),
        Vec3::new(lean.sin(), 0.0, lean.cos()),
        1.0,
    );
    let (shapes, section) = checked(&unit_cone(), &wall, region(), 0.05);
    assert_eq!(
        shapes,
        Shapes {
            loops: 2,
            ..Shapes::default()
        }
    );
    let mut nappes: Vec<bool> = section
        .counted()
        .unwrap()
        .iter()
        .map(|c| {
            assert_eq!(
                c.winds,
                [true, true],
                "each loop winds about the cone and the wall"
            );
            c.witness.unwrap().z > 0.0
        })
        .collect();
    nappes.sort_unstable();
    assert_eq!(nappes, [false, true], "one loop on each nappe");
}

/// **A rod clear of the cone has an empty section**: about `y = 5, z = 1`
/// along `x`, radius `0.4`. A sweep that reads a component where the
/// discriminant is negative round the turn: red.
#[test]
fn a_rod_clear_of_the_cone_has_no_section() {
    let clear = cylinder(p(0.0, 5.0, 1.0), Vec3::unit_x(), 0.4);
    let (shapes, section) = checked(&unit_cone(), &clear, region(), 0.05);
    assert_eq!(shapes, Shapes::default());
    assert!(section.decided().is_empty(), "nothing decided Zero");
}

/// **A region across the bite cuts its loop into an arc with two cut
/// ends**: the region about `(0, 1.3, 1)` of radius `0.6`, which the
/// loop runs out of. A sweep that lists the loop whole, or loses a cut
/// end: red.
#[test]
fn a_region_across_the_bite_cuts_its_loop_open() {
    let bite = cylinder(p(0.0, 1.3, 1.0), Vec3::unit_x(), 0.4);
    let region = ExtentBall::fixture(p(0.0, 1.3, 1.0), 0.6);
    let (shapes, section) = checked(&unit_cone(), &bite, region, 0.02);
    assert!(
        shapes.cut >= 1 && shapes.loops == 0,
        "the loop cut open: {shapes:?}"
    );
    assert!(
        section
            .counted()
            .unwrap()
            .iter()
            .all(|c| c.cut_ends.is_some()),
        "each arc carries its two cut ends"
    );
}

/// **A rod grazing the cone is decided tangent, its crossings nodes**:
/// the rod about `y = 0, z = 1` along `x` of radius `1/√2` touches the
/// cone at `(0, ±1/2, 1/2)`, two double roots of the discriminant, which
/// is positive elsewhere: the two sheets cross at each. Each crossing is
/// decided `Zero` on the rulings' clearance ceiling and listed as a node
/// (C5), each sheet cut there into two arcs ending at both nodes: four
/// arcs, one node-joined set, which the trace sees as one component. A
/// sweep that escalates the double root, or lists a loop per sheet: red.
#[test]
fn a_rod_grazing_the_cone_is_decided_tangent() {
    let graze = cylinder(p(0.0, 0.0, 1.0), Vec3::unit_x(), FRAC_1_SQRT_2);
    let (shapes, section) = checked(&unit_cone(), &graze, region(), 0.05);
    assert_eq!(
        shapes,
        Shapes {
            noded: 4,
            sets: 1,
            ..Shapes::default()
        }
    );
    let tangency = section.tangency().expect("the graze is decided a tangency");
    assert_eq!(
        tangency.decision,
        SectionDecision::Tangency(geom_brep::RulingRead::Tangency.erased())
    );
    assert_eq!(section.nodes().len(), 2, "a node at each crossing");
    for node in section.nodes() {
        let at = node.point;
        assert!(
            (at.y.abs() - 0.5).abs() < 1e-6 && (at.z - 0.5).abs() < 1e-6 && at.x.abs() < 1e-6,
            "a crossing at (0, ±1/2, 1/2): {at:?}"
        );
        assert!(
            node.lines[0].cross(node.lines[1]).dot(node.normal) > 0.0,
            "the second line turned counterclockwise from the first"
        );
        // The rod's outward normal there, toward (0, ±1/2, −1/2).
        let out = Vec3::new(0.0, at.y, at.z - 1.0).normalize();
        assert!(
            (node.normal - out).norm() < 1e-6,
            "the rod's normal: {node:?}"
        );
    }
    for c in section.counted().unwrap() {
        let ComponentShape::Open { ends } = c.shape else {
            panic!("an arc: {c:?}")
        };
        assert!(
            ends.nodes.nodes().iter().all(Option::is_some),
            "each arc runs from a node to a node"
        );
        // Each end's ray points into its own arc: toward its witness's
        // side of the node.
        for e in ends.nodes.both().into_iter().flatten() {
            let node = &section.nodes()[e.node];
            let ray = node.ray(e.line, e.sense);
            assert!(
                ray.dot(c.witness.unwrap() - node.point) > 0.0,
                "the arc leaves its node toward itself: {e:?}"
            );
        }
    }
}

/// **A rod touching the cone from outside at one point is a point
/// component**: the rod along `x` whose wall touches the cone at
/// `(0, 1, 1)`, its axis `0.3` out along the cone's normal there. The
/// discriminant's double root is a maximum, so the touch is an isolated
/// point of the section, and nothing else is. A sweep reading the
/// maximum as an arc: red.
#[test]
fn a_rod_touching_the_cone_from_outside_is_a_point() {
    let at = p(0.0, 1.0, 1.0);
    let normal = Vec3::new(0.0, 1.0, -1.0).normalize();
    let rod = cylinder(at + normal * 0.3, Vec3::unit_x(), 0.3);
    let (shapes, section) = checked(&unit_cone(), &rod, region(), 0.05);
    assert_eq!(
        shapes,
        Shapes {
            points: 1,
            ..Shapes::default()
        }
    );
    assert!(
        section.tangency().is_some(),
        "the touch is decided a tangency"
    );
    let w = section.counted().unwrap()[0].witness.unwrap();
    assert!((w - at).norm() < 1e-4, "the touch at {w:?}");
}

/// **A narrow cone touching the unit cone at one point is decided
/// tangent**: its ruling along `x` through `(0, 1, 1)`, apex `2` back
/// along it, axis turned `±0.3` from `x` toward the unit cone's normal
/// there, `α = 0.3`, so both cones share the tangent plane at that point
/// and nowhere else. The double root is read on the cone partner's
/// clearance ceiling, `|E|/4|p₂|` by its mean value over the core. A
/// ceiling read on the form at `X*` directly, first order in the core's
/// width: red (it escalates the discriminant at the floor).
#[test]
fn a_narrow_cone_touching_the_unit_cone_is_decided_tangent() {
    let at = p(0.0, 1.0, 1.0);
    let n = Vec3::new(0.0, 1.0, -1.0).normalize();
    // Turned outward, the narrow cone meets the unit cone at the touch
    // alone; turned inward, it crosses it there, one node whose arcs
    // close round through it once and run out of the region twice. The
    // trace's link is wider than elsewhere: the far arc moves fast along
    // the rulings where they near the narrow cone's asymptotic
    // directions.
    let rows = [
        (
            1.0,
            Shapes {
                points: 1,
                ..Shapes::default()
            },
        ),
        (
            -1.0,
            Shapes {
                noded: 3,
                sets: 1,
                ..Shapes::default()
            },
        ),
    ];
    for (sign, want) in rows {
        let beta: f64 = 0.3;
        let d = Vec3::unit_x() * beta.cos() + n * (sign * beta.sin());
        let other = cone_about(at - Vec3::unit_x() * 2.0, d, beta);
        let (shapes, section) = checked(&unit_cone(), &other, region(), 0.15);
        assert_eq!(shapes, want, "sign {sign}");
        assert!(
            section.tangency().is_some(),
            "the touch at {at:?} is decided a tangency (sign {sign})"
        );
    }
}

/// **A bite read with the rod's frame far along its own axis reads the
/// same**: the rod's partner point is the apex's foot on its axis, which
/// the geometry fixes, so neither the read nor its rounding moves with
/// the frame. A partner point at the frame's origin: red at `1e4`.
#[test]
fn a_bite_reads_one_loop_wherever_the_rods_frame_stands() {
    for shift in [0.0, 1e2, 1e4, 1e5] {
        let bite = cylinder(p(shift, 1.3, 1.0), Vec3::unit_x(), 0.4);
        let section = built(&unit_cone(), &bite, region());
        let listed = section.counted().unwrap();
        assert_eq!(listed.len(), 1, "one loop with the frame at {shift:e}");
        assert_eq!(listed[0].shape, ComponentShape::Loop);
    }
}

/// **A wall through the apex, the cone's form definite on its tangent
/// plane there, is an apex touch and one loop**: the rod about
/// `y = 0, z = 0.2` along `x`, radius `0.2`, its wall through the apex
/// with tangent plane `z = 0`, which meets the cone at the apex alone.
/// The apex is decided on the wall (a coincidence, not a tangency), the
/// apex root divided out, and the one sheet left is a loop round the
/// upper nappe. A pose reading the apex `Zero` as a tangency, or the
/// sweep leaving the apex root in: red.
#[test]
fn a_wall_through_the_apex_touching_it_is_an_apex_touch() {
    let rod = cylinder(p(0.0, 0.0, 0.2), Vec3::unit_x(), 0.2);
    let (shapes, section) = checked(&unit_cone(), &rod, region(), 0.02);
    assert_eq!(
        shapes,
        Shapes {
            loops: 1,
            points: 1,
            ..Shapes::default()
        }
    );
    assert!(
        section.tangency().is_none(),
        "the apex on the wall is no tangency"
    );
    assert_eq!(
        section.coincidence().map(|(c, _)| c),
        Some(Coincident::ConeApex),
        "the apex on the wall is recorded"
    );
    let point = section
        .counted()
        .unwrap()
        .iter()
        .find(|c| c.shape == ComponentShape::Point)
        .unwrap();
    assert!(matches!(
        point.carrier,
        ClassCarrier::Unminted(NoCarrier::ApexTouch)
    ));
    assert_eq!(
        (point.witness.unwrap() - Point3::origin()).norm(),
        0.0,
        "at the apex"
    );
    assert!(section.nodes().is_empty(), "a touch is no node");
    // The divided sheet's loop winds round the upper nappe, and about the
    // rod it runs over `θ ∈ [−π/2, π/2]` and back, so it does not wind
    // there. A divided sweep that claims the partner for every loop, or
    // reads no winding on the cone: red.
    let loop_ = section
        .counted()
        .unwrap()
        .iter()
        .find(|c| c.shape == ComponentShape::Loop)
        .unwrap();
    assert_eq!(loop_.winds, [true, false], "round the cone, not the rod");
    assert!(unclaimed(&section).is_empty(), "the winding settled");
}

/// **A wall through the apex, the cone's form indefinite on its tangent
/// plane, is a node at the apex**: the wall of radius `0.5` about the
/// line through `(0.5, 0, 0)` along `y`, tangent plane `x = 0` at the
/// apex, which holds the rulings `y = ±z`. The divided sheet passes
/// through the apex twice, so the section is two arcs, one per nappe,
/// each from the node to the node, and one node-joined set; the node's
/// lines are those two rulings. A pose reading the form definite, or a
/// sweep that does not end its arcs at the node: red.
#[test]
fn a_wall_through_the_apex_crossing_it_is_a_node() {
    let wall = cylinder(p(0.5, 0.0, 0.0), Vec3::unit_y(), 0.5);
    let (shapes, section) = checked(&unit_cone(), &wall, region(), 0.02);
    assert_eq!(
        shapes,
        Shapes {
            noded: 2,
            sets: 1,
            ..Shapes::default()
        }
    );
    let [node] = section.nodes() else {
        panic!("one node: {:?}", section.nodes())
    };
    assert_eq!(
        (node.point - Point3::origin()).norm(),
        0.0,
        "the node is the apex"
    );
    assert!(
        (node.normal.x.abs() - 1.0).abs() < 1e-12,
        "the wall's normal there, ±x"
    );
    for l in node.lines {
        assert!(
            l.x.abs() < 1e-9 && (l.y.abs() - l.z.abs()).abs() < 1e-9,
            "a ruling y = ±z: {l:?}"
        );
    }
    assert!(
        node.lines[0].cross(node.lines[1]).dot(node.normal) > 0.0,
        "the second line turned counterclockwise from the first"
    );
    for c in section.counted().unwrap() {
        let ComponentShape::Open { ends } = c.shape else {
            panic!("an arc: {c:?}")
        };
        assert_eq!(
            ends.nodes.nodes(),
            [Some(0), Some(0)],
            "each arc runs from the node to the node"
        );
        assert!(!ends.cut, "the region holds each arc whole");
        // Each end's ray points along its arc's nappe.
        let up = c.witness.unwrap().z > 0.0;
        for e in ends.nodes.both().into_iter().flatten() {
            assert_eq!(
                node.ray(e.line, e.sense).z > 0.0,
                up,
                "the arc leaves along its nappe"
            );
        }
    }
}

/// **The coaxial and parallel poses read two loops**: a wall about the
/// cone's own axis (radius `1`), its circles in closed form, and one
/// parallel to it `0.3` off, swept, each one loop round each nappe; and a
/// coaxial cone from `(0, 0, 1)` of `α = 0.3`, its two circles in closed
/// form. A reading that loses a nappe: red.
#[test]
fn the_coaxial_and_parallel_poses_read_two_loops() {
    let loops = Shapes {
        loops: 2,
        ..Shapes::default()
    };
    for partner in [
        cylinder(Point3::origin(), Vec3::unit_z(), 1.0),
        cylinder(p(0.3, 0.0, 0.0), Vec3::unit_z(), 1.0),
        cone_about(p(0.0, 0.0, 1.0), Vec3::unit_z(), 0.3),
    ] {
        let (shapes, _) = checked(&unit_cone(), &partner, region(), 0.05);
        assert_eq!(shapes, loops, "{partner:?}");
    }
}

/// **A wall on the cone's axis is its two circles, in closed form**: the
/// unit cone against a radius-1 cylinder about `z`, its origin stored up
/// the axis, read both ways round. Each circle is a loop of the
/// cylinder's radius centred on the axis at `±R·cot α = ±1`, winding
/// about both carriers, its carrier the closed form's, so the section
/// carries with no march. A region about the apex of radius `½`, whose
/// window along the axis falls short of both stations, lists neither.
/// A value that
/// sweeps the pose (general carriers, which carry only through a march),
/// or mints a circle past its region's reach: red.
#[test]
fn a_wall_on_the_cones_axis_is_two_closed_circles_either_way_round() {
    let cone = unit_cone();
    let wall = cylinder(p(0.0, 0.0, 3.0), Vec3::unit_z(), 1.0);
    let stations = |section: &PairSection<f64>| -> Vec<f64> {
        let mut zs: Vec<f64> = section
            .counted()
            .expect("the coaxial circles are counted")
            .iter()
            .map(|c| {
                let ClassCarrier::Closed(geom::Curve3::Circle(circle)) = &c.carrier else {
                    panic!("a closed circle: {c:?}")
                };
                assert!(matches!(c.shape, ComponentShape::Loop), "{c:?}");
                assert_eq!(c.winds, [true, true], "winds about both: {c:?}");
                assert!((circle.radius() - 1.0).abs() < 1e-12, "{circle:?}");
                let o = circle.frame().origin();
                assert!(o.x.abs() < 1e-12 && o.y.abs() < 1e-12, "on the axis: {o:?}");
                o.z
            })
            .collect();
        zs.sort_by(f64::total_cmp);
        zs
    };
    for (label, a, b) in [("cone, wall", &cone, &wall), ("wall, cone", &wall, &cone)] {
        let section = built(a, b, region());
        let zs = stations(&section);
        assert!(
            zs.len() == 2 && (zs[0] + 1.0).abs() < 1e-12 && (zs[1] - 1.0).abs() < 1e-12,
            "({label}) the circles at ±1: {zs:?}"
        );
        let carried = section
            .carry(None::<geom_core::NoLane>, band())
            .expect("closed circles carry with no march");
        assert_eq!(carried.components().len(), 2, "({label})");
        let short = built(a, b, ExtentBall::fixture(Point3::origin(), 0.5));
        assert!(
            stations(&short).is_empty(),
            "({label}) a reach short of the station admits no circle"
        );
    }
}

/// **A coaxial wall's circles are listed where the region reaches
/// them**, as the sibling closed forms' loops are (plane × cylinder's): the
/// unit cone and a radius-1 wall about its axis, read over a ball about
/// `(0, 0, 1)` of radius ½ and over one about `(1, 0, 1)` of radius 0.3.
/// The upper circle's ball reaches each, so it is listed whole; the
/// lower circle's (about `(0, 0, −1)`, radius 1) is clear of both, so it
/// is dropped. Over the ball about `(0, 0, 0.3)` of radius 0.9 the lower
/// circle's ball meets the region, but the plane it lies in, `z = −1`,
/// does not, so it is dropped there too. Over a ball about `(3, 0, 1)` of
/// radius 0.4 the upper circle's plane is in the window, but its ball is
/// clear of the region, so neither is listed. A value that admits a circle
/// by its station's distance from the apex (both listed), lists one by its
/// plane alone, or drops one its region reaches: red.
#[test]
fn a_coaxial_walls_circles_are_listed_where_the_region_reaches_them() {
    let cone = unit_cone();
    let wall = cylinder(Point3::origin(), Vec3::unit_z(), 1.0);
    for (what, ball) in [
        (
            "a ball inside the upper circle's",
            ExtentBall::fixture(p(0.0, 0.0, 1.0), 0.5),
        ),
        (
            "a ball straddling the upper circle",
            ExtentBall::fixture(p(1.0, 0.0, 1.0), 0.3),
        ),
        (
            "a ball reaching into the lower circle's, short of its plane",
            ExtentBall::fixture(p(0.0, 0.0, 0.3), 0.9),
        ),
    ] {
        for (a, b) in [(&cone, &wall), (&wall, &cone)] {
            let section = built(a, b, ball);
            let listed = section.counted().expect("counted");
            assert_eq!(
                listed.len(),
                1,
                "{what}: the upper circle alone: {listed:?}"
            );
            let c = &listed[0];
            let ClassCarrier::Closed(geom::Curve3::Circle(circle)) = &c.carrier else {
                panic!("{what}: a closed circle: {c:?}")
            };
            assert!(
                matches!(c.shape, ComponentShape::Loop)
                    && c.cut_ends.is_none()
                    && (circle.frame().origin().z - 1.0).abs() < 1e-12,
                "{what}: the upper circle, whole: {c:?}"
            );
        }
    }
    let beside = ExtentBall::fixture(p(3.0, 0.0, 1.0), 0.4);
    for (a, b) in [(&cone, &wall), (&wall, &cone)] {
        let section = built(a, b, beside);
        let listed = section.counted().expect("counted");
        assert!(listed.is_empty(), "a ball beside the axis: {listed:?}");
    }
}

/// **A region that holds a point of both surfaces lists a circle.** A
/// cone of `α = 1e-3` whose axis passes `0.8` of the zero band off the
/// wall's: the two meet at stations `800` zeros either side of the closed
/// form's circle, so a region that ends `400` zeros past such a point
/// ends as far short of the circle's plane, and an empty section would
/// say it holds no point of both. Red where the region is held to the
/// circle's plane alone.
#[test]
fn a_region_holding_a_point_of_both_surfaces_lists_a_circle() {
    let (alpha, r) = (1e-3_f64, 0.1);
    let off = 0.8 * band().zero();
    let cone = cone_about(Point3::origin(), Vec3::unit_z(), alpha);
    let wall = cylinder(p(off, 0.0, 0.0), Vec3::unit_z(), r);
    let deep = 0.5 * off / alpha.tan();
    assert!(
        deep > 2.0 * band().escalate(),
        "past what the station alone reads"
    );
    for side in [1.0, -1.0] {
        // The surfaces' point in the axes' plane, where the wall stands
        // `r + side·off` from the cone's axis.
        let radius = r + side * off;
        let on_both = p(side * radius, 0.0, radius / alpha.tan());
        for s in [&cone, &wall] {
            let residual = geom_brep::implicit_residual(s, on_both).abs();
            assert!(residual < 0.1 * band().zero(), "{residual:e} off {s:?}");
        }
        let region =
            ExtentBall::fixture(p(side * radius, 0.0, on_both.z + side * (1.0 - deep)), 1.0);
        let section = built(&cone, &wall, region);
        let listed = section.counted().expect("counted");
        assert_eq!(listed.len(), 1, "side {side}: {listed:?}");
    }
}

/// **A wall in band of the cone's axis escalates**: tilted off it, or
/// standing off it, by three times the band's zero over the region's
/// reach from the apex (`5`), read both ways round, on the closed form's
/// own rows. A value that sweeps an in-band pose instead, or reads it
/// coaxial: red.
#[test]
fn a_wall_in_band_of_the_cones_axis_escalates() {
    let cone = unit_cone();
    let zero = band().zero();
    let theta = 3.0 * zero / 5.0;
    let rows = [
        (
            "tilted",
            cylinder(
                Point3::origin(),
                Vec3::new(theta.sin(), 0.0, theta.cos()),
                1.0,
            ),
            geom_brep::SectionPoseRead::ConeCylinderParallel.erased(),
        ),
        (
            "offset",
            cylinder(p(3.0 * zero, 0.0, 0.0), Vec3::unit_z(), 1.0),
            geom_brep::SectionPoseRead::ConeCylinderCoaxial.erased(),
        ),
    ];
    for (what, wall, predicate) in &rows {
        for (a, b) in [(&cone, wall), (wall, &cone)] {
            let got = read(a, b, region());
            assert!(
                matches!(
                    got,
                    Err(SectionError::Escalated(ref d))
                        if d.predicate.name().starts_with(predicate.name())
                ),
                "{what}: escalated on {predicate}, got {got:?}"
            );
        }
    }
}

/// **A node whose rulings stand close reads each arc end on its own
/// line**: a wall through the apex whose tangent plane holds the rulings
/// at azimuths `π/2 ± 0.2`. The sheet leaves the node along its four
/// rays, each claimed by one arc end (C5). A line chosen off the pass's
/// coarse angle, which falls to the first line in band: red.
#[test]
fn a_node_whose_rulings_stand_close_claims_each_ray_once() {
    let ruling = |phi: f64| Vec3::new(phi.cos(), phi.sin(), 1.0).normalize();
    let delta = 0.2;
    let (r0, r1) = (
        ruling(core::f64::consts::FRAC_PI_2 - delta),
        ruling(core::f64::consts::FRAC_PI_2 + delta),
    );
    let normal = r0.cross(r1).normalize();
    let wall = cylinder(Point3::origin() + normal * 0.5, (r0 + r1).normalize(), 0.5);
    // A region the arcs leave near the apex: past it, the sheet runs
    // nearly along the rulings, and a cut end there is in band at a fine
    // tolerance.
    let near = ExtentBall::fixture(Point3::origin(), 1.25);
    let section = built(&unit_cone(), &wall, near);
    assert_eq!(section.nodes().len(), 1, "one node at the apex");
    let mut rays = Vec::new();
    for c in section.counted().unwrap() {
        let ComponentShape::Open { ends } = c.shape else {
            panic!("an arc: {c:?}")
        };
        rays.extend(
            ends.nodes
                .both()
                .into_iter()
                .flatten()
                .map(|e| (e.line, e.sense)),
        );
    }
    assert_eq!(
        rays.len(),
        4,
        "the sheet leaves the node four ways: {rays:?}"
    );
    for (k, r) in rays.iter().enumerate() {
        assert!(!rays[..k].contains(r), "each ray claimed once: {rays:?}");
    }
}

/// **A section does not depend on where the cone's seam stands**: a rod
/// of radius `0.5` along `x`, tangent to the unit cone at `(0, 1/2, 1/2)`
/// and crossing it there, one node whose two lobes close either side of
/// `x = 0`. Read with the cone's seam turned to each of 48 azimuths,
/// every read lists the same arcs by their rays at the node, each arc's
/// witness on its own side of the node along its rays, and the seam
/// crossing an arc never moves a pass. A walk that places a crossing by
/// the absolute angle across the seam (its pass at the walk's wrong end,
/// an arc read on the other lobe's points, or refused): red.
#[test]
fn a_crossing_reads_the_same_wherever_the_cones_seam_stands() {
    let s = FRAC_1_SQRT_2;
    let r = 0.5;
    let rod = cylinder(p(0.0, 0.5 - r * s, 0.5 + r * s), Vec3::unit_x(), r);
    let describe = |sec: &PairSection<f64>| {
        let mut arcs: Vec<Vec<(i64, i64, i64)>> = sec
            .counted()
            .unwrap()
            .iter()
            .map(|c| {
                let ComponentShape::Open { ends } = c.shape else {
                    panic!("an arc: {c:?}")
                };
                let mut rays: Vec<(i64, i64, i64)> = ends
                    .nodes
                    .both()
                    .into_iter()
                    .flatten()
                    .map(|e| {
                        let node = &sec.nodes()[e.node];
                        let ray = node.ray(e.line, e.sense);
                        assert!(
                            ray.dot(c.witness.unwrap() - node.point) > 0.0,
                            "the arc leaves its node toward its own witness"
                        );
                        #[allow(clippy::cast_possible_truncation)]
                        let q = |x: f64| (x * 100.0).round() as i64;
                        (q(ray.x), q(ray.y), q(ray.z))
                    })
                    .collect();
                rays.sort_unstable();
                rays
            })
            .collect();
        arcs.sort();
        arcs
    };
    let mut first = None;
    for k in 0..48 {
        let seam = TAU * f64::from(k) / 48.0;
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(
                Point3::origin(),
                Vec3::unit_z(),
                Vec3::new(seam.cos(), seam.sin(), 0.0),
            ),
            geom::ConeSlope::fixture_half_angle(FRAC_PI_4),
        ));
        let section = built(&cone, &rod, region());
        assert_eq!(section.nodes().len(), 1, "seam {seam:.3}: one crossing");
        let read = describe(&section);
        match &first {
            None => first = Some(read),
            Some(first) => assert_eq!(&read, first, "seam {seam:.3}: the same arcs"),
        }
    }
    let (shapes, _) = checked(&unit_cone(), &rod, region(), 0.02);
    assert_eq!(
        shapes,
        Shapes {
            noded: 2,
            sets: 1,
            ..Shapes::default()
        }
    );
}

/// **An oblique rod's bite reads the same wherever its frame stands**:
/// the bite's rod turned off `x`, its frame `1e4` along its own axis. The
/// apex's foot on the axis carries the frame origin's rounding off the
/// oblique axis, and the charge for it keeps the read decided. A foot
/// whose rounding is not charged: red (an in-band reading at that
/// distance).
#[test]
fn an_oblique_bite_reads_the_same_wherever_its_frame_stands() {
    let d = Vec3::new(1.0, 0.2, 0.1).normalize();
    let at = |shift: f64| cylinder(p(0.0, 1.3, 1.0) + d * shift, d, 0.4);
    let count = |shift: f64| {
        let section = built(&unit_cone(), &at(shift), region());
        section
            .counted()
            .unwrap()
            .iter()
            .map(|c| c.shape)
            .collect::<Vec<_>>()
    };
    let near = count(0.0);
    assert!(!near.is_empty(), "the oblique rod bites the cone");
    for shift in [1e2, 1e4] {
        assert_eq!(count(shift), near, "the frame {shift:e} along the axis");
    }
}

// -------------------------------------------------------------------
// Cone × cone
// -------------------------------------------------------------------

/// **A narrow cone through the side cuts two loops**: apex `(−5, 0, 2)`,
/// axis `x`, `α = 0.2`, its directions all off the unit cone's, so
/// nothing runs past every bound.
#[test]
fn a_narrow_cone_through_the_side_cuts_two_loops() {
    let narrow = cone_about(p(-5.0, 0.0, 2.0), Vec3::unit_x(), 0.2);
    let region = ExtentBall::fixture(Point3::origin(), 8.0);
    let (shapes, section) = checked(&unit_cone(), &narrow, region, 0.05);
    assert_eq!(
        shapes,
        Shapes {
            loops: 2,
            ..Shapes::default()
        }
    );
    assert!(general(&section));
}

/// **Two slender cones that lean across each other read each piece once**, their
/// apexes up to 573 m from the region: a boss of half-angle `draft` and radius 1
/// at the origin, and a partner whose axis leans from the boss's and passes it
/// `off` away. The region's own lengths are all that the sweep's readings are
/// of, so at no ε is a pose short of its cells or in band.
///
/// Mutant, red: the rulings measured from the cone's apex.
#[test]
fn slender_cones_leaning_across_each_other_read_each_piece_once() {
    // The partner's radius where its axis passes the boss's, and its half-angle
    // for the boss's.
    let drafted = |draft: f64| (0.3, 0.7 * draft);
    let needle = |_: f64| (0.301, 0.1);
    type Partner = fn(f64) -> (f64, f64);
    for (draft, partner, lean, off, reach, loops) in [
        (1.0, drafted as Partner, 30.0, 0.6, 4.0, 2),
        (0.5, drafted, 90.0, 0.6, 4.0, 2),
        (0.1, drafted, 90.0, 0.37, 2.0, 2),
        (0.1, needle, 60.0, 0.13, 2.0, 2),
        (0.1, needle, 60.0, 0.81, 4.0, 1),
    ] {
        let (draft, lean) = (f64::to_radians(draft), f64::to_radians(lean));
        let boss = cone_about(p(0.0, 0.0, -1.0 / draft.tan()), Vec3::unit_z(), draft);
        let (radius, half_angle) = partner(draft);
        let axis = Vec3::new(0.0, lean.sin(), lean.cos());
        let leaning = cone_about(
            p(off, 0.0, 0.0) - axis * (radius / half_angle.tan()),
            axis,
            half_angle,
        );
        let region = ExtentBall::fixture(Point3::origin(), reach);
        let (shapes, section) = checked(&boss, &leaning, region, 0.05);
        assert_eq!(
            shapes,
            Shapes {
                loops,
                ..Shapes::default()
            },
            "draft {draft}, lean {lean}, off {off}"
        );
        assert!(general(&section));
    }
}

/// **A cone whose apex stands a hair off its partner reads the loop about that
/// apex**: a cone of half-angle 0.4 about `z`, its apex at the origin, against a
/// ball, a rod and a narrower cone whose surface passes the apex a thousand of
/// the run's ε off, outside it and inside it. The cone enters each and leaves it
/// again, in a loop about as small as that gap and a loop a metre across. A
/// region about both lists the two; one whose boundary runs twenty gaps past
/// the apex lists the small one alone, and one whose boundary runs twenty gaps
/// short of it lists neither. A ball's section is bounded, and is listed whole
/// whatever the region. The cones are read in one order: handed first, the
/// narrow one has a ruling pass the other's apex, where `E` is the square of
/// the gap between them, which stands in band.
///
/// Mutants, red: the rulings measured from a circle beside the region's centre
/// wherever the apex is; and the clearance without its mean value.
#[test]
fn a_cone_a_hair_off_its_partner_reads_the_loop_about_its_apex() {
    let cone = cone_about(Point3::origin(), Vec3::unit_z(), 0.4);
    let toward = Vec3::new(0.6, 0.0, 0.8);
    let along = Vec3::unit_y();
    let (r, narrow) = (0.7, 0.2_f64);
    let place = p(0.3, 0.2, 0.1);
    let to_apex = (place - Point3::origin()).norm();
    for gap in [1e3, -1e3].map(|k| k * band().zero()) {
        let axis = Point3::origin() - toward * (r + gap);
        for (name, partner) in [
            ("ball", sphere(axis, r)),
            ("rod", cylinder(axis, along, r)),
            (
                "cone",
                cone_about(axis - along * (r / narrow.tan()), along, narrow),
            ),
        ] {
            for (reach, loops) in [
                (4.0, 2),
                (to_apex + 20.0 * gap.abs(), 1),
                (to_apex - 20.0 * gap.abs(), 0),
            ] {
                let region = ExtentBall::fixture(place, reach);
                let loops = if name == "ball" { 2 } else { loops };
                let orders = [(&cone, &partner), (&partner, &cone)];
                let read = if name == "cone" { 1 } else { orders.len() };
                for (a, b) in orders.into_iter().take(read) {
                    let section = built(a, b, region);
                    let listed = section.counted().expect("a cone pair's section is counted");
                    let what = format!("{name}, gap {gap:e}, reach {reach}");
                    assert_eq!(listed.len(), loops, "{what}: {listed:?}");
                    for piece in listed {
                        assert_eq!(piece.shape, ComponentShape::Loop, "{what}");
                    }
                }
            }
        }
    }
}

/// **A witness stands on both surfaces to rounding where the two roots of its
/// ruling part widely**: two cones as large as a building, whose apexes stand a
/// hair off a wall. A ruling meets the wall once beside the apex and once across
/// the wall, and one of the two sums that give them cancels.
///
/// Mutant, red: each root read as the meet of both its forms.
#[test]
fn a_witness_past_an_apex_beside_the_wall_stands_on_both_surfaces() {
    // Each apex clear of the wall at the run's ε, or it is a node.
    let clear = 50.0 * band().zero();
    for (half_angle, lean, r, gap) in [
        (1.13, 0.0, 273.0, clear.max(2e-5)),
        (0.056, 0.9, 20.0, -clear.max(5e-7)),
    ] {
        let apex = p(148.0, 193.0, 129.0);
        let axis = Vec3::new(0.79, 0.03, 0.62).normalize();
        let (e, f) = axis.orthonormal_basis();
        let cone = cone_about(apex, axis, half_angle);
        let along = axis * f64::cos(lean) + f * f64::sin(lean);
        let wall = cylinder(apex + e * (r + gap), along, r);
        let size = 3.0 * r / f64::sin(half_angle);
        for (a, b) in [(&cone, &wall), (&wall, &cone)] {
            let section = built(a, b, ExtentBall::fixture(apex, size));
            let listed = section.counted().expect("a cone pair's section is counted");
            assert!(!listed.is_empty(), "half-angle {half_angle}");
            for piece in listed {
                let at = piece.witness.expect("a loop's witness");
                for surface in [&cone, &wall] {
                    let off = geom_brep::implicit_residual(surface, at);
                    assert!(off.abs() < 1e-14 * size, "{at:?} is {off:e} off");
                }
            }
        }
    }
}

/// What a drawn cone is cut by: a rod's or a ball's radius, an oval rod's two,
/// or a cone's half-angle.
#[derive(Clone, Copy)]
enum Partner {
    Rod(f64),
    Oval(f64, f64),
    Ball(f64),
    Cone(f64),
}

/// A cone and its partner as drawn, each on its own frame, in the region and at
/// the ε they are read in.
struct Drawn {
    eps: f64,
    /// Apex, axis and half-angle.
    cone: ([f64; 3], [f64; 3], f64),
    at: [f64; 3],
    axis: [f64; 3],
    seam: [f64; 3],
    partner: Partner,
    region: ([f64; 3], f64),
    cone_first: bool,
    pieces: usize,
}

/// Each pose's section is counted, and holds its pieces.
fn counted_as_drawn(poses: &[Drawn]) {
    let tol = Tol::witness();
    let point = |[x, y, z]: [f64; 3]| p(x, y, z);
    let along = |[x, y, z]: [f64; 3]| Vec3::new(x, y, z);
    for (k, drawn) in poses.iter().enumerate() {
        let (apex, axis, half_angle) = drawn.cone;
        let axis = along(axis);
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(point(apex), axis, axis.orthonormal_basis().0),
            geom::ConeSlope::fixture_half_angle(half_angle),
        ));
        let frame = geom::Frame::new(point(drawn.at), along(drawn.axis), along(drawn.seam));
        let partner = match drawn.partner {
            Partner::Rod(r) => Surface::Cylinder {
                frame,
                radius: geom::Radius::fixture(r, tol),
            },
            Partner::Oval(u, v) => Surface::EllipticCylinder {
                frame,
                section: geom::SectionAxes::fixture(u, v, tol),
            },
            Partner::Ball(r) => Surface::Sphere {
                frame,
                radius: geom::Radius::fixture(r, tol),
            },
            Partner::Cone(half_angle) => Surface::Cone(geom::Cone::at_apex(
                frame,
                geom::ConeSlope::fixture_half_angle(half_angle),
            )),
        };
        let (a, b) = if drawn.cone_first {
            (&cone, &partner)
        } else {
            (&partner, &cone)
        };
        let region = ExtentBall::fixture(point(drawn.region.0), drawn.region.1);
        let band = Band::linear_at(tol, drawn.eps).expect("a drawn ε's linear band");
        let read = geom_brep::pair_section(a, b, Some(region), None::<geom_core::NoLane>, band);
        let Ok(SectionRead::Built(section)) = read else {
            panic!("pose {k}: {read:?}");
        };
        let listed = section.counted().expect("a cone pair's section is counted");
        assert_eq!(listed.len(), drawn.pieces, "pose {k}: {listed:?}");
    }
}

/// **A section is read where the band is as wide as the cells**: seven poses, most
/// with a stretch of the turn in the band of one of the sweep's readings wider
/// than every cut it would try. A cut inside that stretch would hold the cells
/// either side of it undecided to the floor, and the stretch itself, which no cut
/// narrows, is read in parts. The pieces are as 60 digits count them, a ball's
/// over its whole section; but the third's apex stands a tenth of its ε off the
/// rod, a node, which parts two pieces into four.
///
/// Mutants, red: a cell of a sheet or of the clearance cut at its middle where
/// the band holds every place tried; the stretch read whole; a part of it whose
/// rulings miss the partner read as meetings; every ruling measured from the
/// circle; the discriminant's terms met unfactored; and the turn of the
/// partner's equation at the circle left out of its slope.
#[test]
#[allow(clippy::excessive_precision)]
fn a_section_is_read_where_the_band_is_as_wide_as_the_cells() {
    counted_as_drawn(&[
        // A cut off the ball stands in band at every place tried.
        Drawn {
            eps: 1e-6,
            cone: (
                [
                    5.351402612193401e-5,
                    6.416303923675857e-4,
                    3.509513435554914e-4,
                ],
                [
                    3.4128537756316746e-2,
                    8.126237481148256e-1,
                    -5.817885242168568e-1,
                ],
                1.4249119872442856e-1,
            ),
            at: [
                5.074066731915746e-3,
                2.4370211683094625e-2,
                -1.890298770982122e-2,
            ],
            axis: [
                2.068615382500511e-1,
                8.288418185862639e-1,
                -5.198360739266151e-1,
            ],
            seam: [
                6.490792903590713e-1,
                2.812975343898245e-1,
                7.068010837379707e-1,
            ],
            partner: Partner::Rod(4.6814125829822335e-4),
            region: (
                [
                    5.119643238418142e-3,
                    2.432467288114997e-2,
                    -1.8633054198614045e-2,
                ],
                7.565699269833819e-4,
            ),
            cone_first: false,
            pieces: 2,
        },
        // The stretch in band holds rulings that miss the partner.
        Drawn {
            eps: 1e-6,
            cone: (
                [
                    -3.053370747129698e-4,
                    1.1166050018179808e-4,
                    4.114117616249726e-4,
                ],
                [
                    -4.76712957458247e-1,
                    5.131042224475729e-2,
                    -8.77560252495791e-1,
                ],
                6.7933207171748e-2,
            ),
            at: [
                1.4898309638556739e-2,
                6.776218894874162e-4,
                2.797232275914246e-2,
            ],
            axis: [
                7.475558048144159e-1,
                1.512537967481407e-1,
                6.467477156183414e-1,
            ],
            seam: [
                5.963551456965979e-1,
                2.7587320236737006e-1,
                -7.538265824556479e-1,
            ],
            partner: Partner::Ball(3.218569005143559e-4),
            region: (
                [
                    1.4765588332965443e-2,
                    9.276799088802169e-4,
                    2.7319336619786243e-2,
                ],
                1.7023091159621584e-3,
            ),
            cone_first: true,
            pieces: 1,
        },
        // A pass through the apex, its meetings read over the stretch.
        Drawn {
            eps: 1e-6,
            cone: (
                [
                    -8.450593743097727e-1,
                    5.520809549680583e-1,
                    2.6019882726688426e-2,
                ],
                [
                    -8.515627048537637e-1,
                    2.3515148577191858e-1,
                    4.685560141983034e-1,
                ],
                9.360938912943855e-1,
            ),
            at: [
                -9.311314144775723e-1,
                1.6321136488924695e0,
                -3.3391202287623956e-1,
            ],
            axis: [
                -3.302331469125937e-1,
                -4.6250748269408465e-1,
                8.228200879488702e-1,
            ],
            seam: [
                4.0150935508286645e-1,
                -8.577572601187697e-1,
                -3.210026798867601e-1,
            ],
            partner: Partner::Rod(8.45425617229447e-1),
            region: (
                [
                    -2.5604824496688847e0,
                    -7.519587961629544e-1,
                    -8.051181001610376e-1,
                ],
                2.320213081796347e0,
            ),
            cone_first: false,
            pieces: 4,
        },
        // A clearance that crosses its band slowly.
        Drawn {
            eps: 1e-9,
            cone: (
                [
                    -9.167602350858843e-1,
                    -5.820050479678598e-1,
                    -1.912607459762523e-1,
                ],
                [
                    6.440315445479393e-2,
                    -8.240887954085372e-1,
                    5.62787607342573e-1,
                ],
                8.516605361563527e-1,
            ),
            at: [
                -9.167929789497216e-1,
                -5.819020515651586e-1,
                -1.912423921755832e-1,
            ],
            axis: [
                -6.120433691063013e-1,
                -1.8022511891347448e-1,
                -7.700141692499118e-1,
            ],
            seam: [
                -1.5585943426724377e-1,
                -9.270984599826203e-1,
                3.4087575778830104e-1,
            ],
            partner: Partner::Cone(6.859688986599445e-1),
            region: (
                [
                    -6.515635465634361e0,
                    1.5123573668684658e0,
                    1.4649295189520228e0,
                ],
                2.563405858558902e0,
            ),
            cone_first: true,
            pieces: 0,
        },
        // A clearance's slope, read over the stretch.
        Drawn {
            eps: 1.37e-12,
            cone: (
                [
                    -8.814549293120553e-1,
                    8.664762028552735e-1,
                    7.793812239623628e-1,
                ],
                [
                    -1.5212317139032079e-2,
                    -1.069861332220215e-1,
                    9.941441307503964e-1,
                ],
                5.048865821325796e-1,
            ),
            at: [
                -8.814549259203509e-1,
                8.66476212338996e-1,
                7.79381234653114e-1,
            ],
            axis: [
                9.504503068827095e-1,
                -1.675439331956293e-1,
                -2.6186493578923803e-1,
            ],
            seam: [
                -2.644721866538249e-1,
                -8.785125077766859e-1,
                -3.9783191949171565e-1,
            ],
            partner: Partner::Cone(6.616007839594839e-1),
            region: (
                [
                    4.4444629412860035e0,
                    1.3737205831736006e0,
                    2.389883695093773e0,
                ],
                2.2935492260570216e0,
            ),
            cone_first: true,
            pieces: 0,
        },
        // A rod small beside its distance, its discriminant's terms measured from it.
        Drawn {
            eps: 1e-6,
            cone: (
                [
                    -3.3714881810117237e-4,
                    -6.864961972409311e-5,
                    -5.752815679749157e-4,
                ],
                [
                    -8.189317674787394e-2,
                    2.3202331720693398e-1,
                    9.692567708685e-1,
                ],
                1.1163210580918506e0,
            ),
            at: [
                1.037625999740647e-3,
                5.785706539926892e-3,
                -5.048232138539484e-3,
            ],
            axis: [
                6.375035836697772e-1,
                7.473485592374045e-1,
                -1.872413197292924e-1,
            ],
            seam: [
                7.640349978069297e-1,
                -6.445338006949088e-1,
                2.8752424035907023e-2,
            ],
            partner: Partner::Oval(5.035527038519405e-4, 0.6 * 5.035527038519405e-4),
            region: (
                [
                    1.705904023885575e-3,
                    4.209929307885606e-3,
                    -5.618714407782314e-3,
                ],
                1.9141112403819776e-3,
            ),
            cone_first: true,
            pieces: 1,
        },
        // A partner whose equation at the circle turns with the ruling.
        Drawn {
            eps: 1e-9,
            cone: (
                [
                    2.884910182573035e-1,
                    -6.371001505503999e-1,
                    9.438397687749818e-1,
                ],
                [
                    -3.4775552723907666e-1,
                    -9.334499789216069e-1,
                    8.796152639605309e-2,
                ],
                1.0736011148377707e0,
            ),
            at: [
                5.667019307878995e-1,
                -9.646331441797307e-1,
                1.8236821764725306e0,
            ],
            axis: [
                -2.841301038343821e-1,
                3.3448101329921687e-1,
                -8.985502411314531e-1,
            ],
            seam: [
                -3.06583580426264e-1,
                -9.196667201265586e-1,
                -2.453968869090861e-1,
            ],
            partner: Partner::Cone(5.4946198090375264e-2),
            region: (
                [
                    2.545544027308791e-1,
                    -6.366497108364054e-1,
                    9.481341872873492e-1,
                ],
                9.972107261313536e-1,
            ),
            cone_first: false,
            pieces: 2,
        },
    ]);
}

/// **A cut is placed outside its band, and a turn is read where a ruling meets
/// the partner**: four poses that a sweep cutting inside the band, or reading a
/// branch point among rulings that miss, leaves undecided, the last also one
/// measured from the cone's apex. The pieces are as 60 digits count them.
///
/// Mutants, red: a cell of a sheet, or of the discriminant, cut at its middle
/// where the band holds every place tried; a part whose rulings miss the partner
/// read as meetings; and every ruling measured from the apex.
#[test]
#[allow(clippy::excessive_precision)]
fn a_cut_is_placed_outside_the_band_it_decides() {
    counted_as_drawn(&[
        // A cut off the rod, in band at every place tried.
        Drawn {
            eps: 1e-6,
            cone: (
                [
                    2.0007061440554996e-1,
                    2.125542043950266e-1,
                    -4.4399292682493186e-1,
                ],
                [
                    -8.273656564521422e-1,
                    -5.475410984647513e-1,
                    -1.251591627310184e-1,
                ],
                8.358543397052438e-1,
            ),
            at: [
                3.2416279299533e-1,
                -3.1937591156346035e-3,
                -1.1876989233529902e0,
            ],
            axis: [
                -3.932974221772394e-2,
                1.814700501024718e-1,
                -9.826096846117962e-1,
            ],
            seam: [
                -3.98974682847741e-1,
                8.987291473869362e-1,
                1.8194813020115097e-1,
            ],
            partner: Partner::Rod(3.790365811838397e-1),
            region: (
                [
                    -1.1864975010852703e0,
                    1.7761538711279974e0,
                    7.332543583807138e-1,
                ],
                2.398502805046817e0,
            ),
            cone_first: true,
            pieces: 2,
        },
        // A discriminant in band at every place tried.
        Drawn {
            eps: 1e-9,
            cone: (
                [
                    -2.008318039435819e-2,
                    -9.114073631454627e-1,
                    -4.141811401868756e-2,
                ],
                [
                    1.2255388883987887e-2,
                    -3.275359176224652e-1,
                    -9.447592434639165e-1,
                ],
                8.143563238678319e-1,
            ),
            at: [
                1.8665024361779298e-1,
                -1.3417096628467817e0,
                -4.905658167263771e-1,
            ],
            axis: [
                -2.1834491135482856e-1,
                4.2050706527723036e-1,
                -8.806243851594067e-1,
            ],
            seam: [
                -3.849300852368869e-1,
                7.92118113804749e-1,
                4.736852575940376e-1,
            ],
            partner: Partner::Rod(6.331827861797974e-1),
            region: (
                [
                    -5.028842263407718e-1,
                    -1.0900973501015103e0,
                    -4.608874984683629e-2,
                ],
                2.472129322954234e0,
            ),
            cone_first: false,
            pieces: 2,
        },
        // A turn of the discriminant where the rulings miss the partner.
        Drawn {
            eps: 1e-6,
            cone: (
                [
                    -7.232303282395813e-1,
                    -2.2186231955619884e-1,
                    1.9816689871639848e-1,
                ],
                [
                    -2.3504619364388585e-1,
                    -9.440251725267613e-1,
                    -2.3145142144592526e-1,
                ],
                6.791502777488552e-1,
            ),
            at: [
                -1.3266549853657147e-1,
                2.7634468254922623e-1,
                8.821581286045316e-1,
            ],
            axis: [
                -5.707233082864291e-1,
                -4.830739730290899e-1,
                -6.640138868732218e-1,
            ],
            seam: [
                -7.978614602781281e-1,
                1.3504458404076283e-1,
                5.875202554160244e-1,
            ],
            partner: Partner::Cone(2.879438126647347e-1),
            region: (
                [
                    -6.343198049278477e-1,
                    -1.1308876132899979e0,
                    5.924722662824131e-1,
                ],
                2.9785291023867217e0,
            ),
            cone_first: false,
            pieces: 3,
        },
        // A ruling along the partner's asymptote, read from the circle.
        Drawn {
            eps: 1e-9,
            cone: (
                [
                    5.879644255079597e-1,
                    8.249956519908186e-2,
                    -2.3051171203421839e-1,
                ],
                [
                    -9.619049891798674e-2,
                    -9.811030655393139e-1,
                    1.6788139476210504e-1,
                ],
                2.2540238733393908e-1,
            ),
            at: [
                6.225964990772599e0,
                2.5761706021821013e1,
                -1.0176144997516467e1,
            ],
            axis: [
                -7.873643576961677e-1,
                -4.581666649456462e-1,
                -4.124811212192448e-1,
            ],
            seam: [
                -4.842167406504781e-1,
                8.737273370843777e-1,
                -4.6202689372696226e-2,
            ],
            partner: Partner::Cone(1.1294899539135586e0),
            region: (
                [
                    6.115530970221482e0,
                    2.5803564368789214e1,
                    -1.0202344478191888e1,
                ],
                6.53650478044836e-1,
            ),
            cone_first: true,
            pieces: 2,
        },
    ]);
}

/// **An apex on its partner is divided out of every ruling, however far the
/// region is from it**: a slender cone whose apex is on the unit cone, 4 m and
/// 14 m from a region about the unit cone's own apex. A circle beside the region
/// is the better start there, and the apex's root is divided out from the apex
/// alone: from a circle the divided sheet reads no section at all.
///
/// Mutant, red: `Carrier::against`'s apex arm not taken.
#[test]
fn an_apex_on_its_partner_far_from_the_region_is_divided_out() {
    for (far, half_angle, toward, pieces) in [
        (3.0, 0.02, p(0.0, 1.0, 0.5), 1),
        (3.0, 0.1, p(0.3, 0.2, 0.5), 2),
        (10.0, 0.02, p(0.3, 0.2, 0.5), 2),
    ] {
        let apex = p(far, 0.0, far);
        let slender = cone_about(apex, (toward - apex).normalize(), half_angle);
        let region = ExtentBall::fixture(Point3::origin(), 1.5);
        let lane = None::<geom_core::NoLane>;
        let read = geom_brep::pair_section(&slender, &unit_cone(), Some(region), lane, band());
        let Ok(SectionRead::Built(section)) = read else {
            panic!("{far} m, {half_angle} rad: {read:?}");
        };
        let listed = section.counted().expect("a cone pair's section is counted");
        assert_eq!(
            listed.len(),
            pieces,
            "{far} m, {half_angle} rad: {listed:?}"
        );
    }
}

/// **A tilted cone sharing asymptotic directions cuts unbounded branches
/// open at the region**: apex `(3, 0, 0)`, axis `z` turned `1` rad about
/// `y`, `α = π/4`. Where a ruling runs along the partner's asymptotic
/// directions its sheet leaves every bound, so that sheet is two open
/// components, each cut twice by the region; the other sheet is a loop
/// round the unit cone. A sweep that loses the asymptote (one sheet read
/// as a loop), or fails to place a cut end past it: red.
#[test]
fn a_tilted_cone_sharing_asymptotes_cuts_its_unbounded_branches_open() {
    let tilted = cone_about(
        p(3.0, 0.0, 0.0),
        Vec3::new(1f64.sin(), 0.0, 1f64.cos()),
        FRAC_PI_4,
    );
    let region = ExtentBall::fixture(Point3::origin(), 12.0);
    let (shapes, section) = checked(&unit_cone(), &tilted, region, 0.1);
    assert_eq!(
        shapes,
        Shapes {
            loops: 1,
            cut: 2,
            ..Shapes::default()
        }
    );
    for c in section.counted().unwrap() {
        if c.shape == ComponentShape::Loop {
            assert_eq!(
                c.winds,
                [true, false],
                "the loop winds about the unit cone, not about the tilted one"
            );
        } else {
            assert!(c.cut_ends.is_some(), "an unbounded branch has two cut ends");
        }
    }
}

/// **A cone whose apex lies on the unit cone is ruled from that apex**:
/// apex `(1, 0, 1)`, on the unit cone's ruling there, axis back toward
/// the origin, `α = 0.3`. The unit cone's apex stands on the partner's
/// axis, off its wall, so the partner is the side ruled, its apex root
/// divided out; the unit cone's tangent plane there holds the partner's
/// axis, so its form is indefinite on it and the apex is a node. A pose
/// that rules the unit cone (whose sweep meets a double root at the
/// partner's apex): red.
#[test]
fn a_cone_with_its_apex_on_the_other_is_ruled_from_that_apex() {
    let facing = cone_about(p(1.0, 0.0, 1.0), Vec3::new(-1.0, 0.0, -1.0), 0.3);
    let (shapes, section) = checked(&facing, &unit_cone(), region(), 0.02);
    // The divided sheet passes the apex twice and runs past every bound
    // twice, between the passes: three arcs at the node, one set, and one
    // branch the region cuts at both ends.
    assert_eq!(
        shapes,
        Shapes {
            noded: 3,
            cut: 1,
            sets: 1,
            ..Shapes::default()
        }
    );
    let [node] = section.nodes() else {
        panic!("one node: {:?}", section.nodes())
    };
    assert!(
        (node.point - p(1.0, 0.0, 1.0)).norm() < 1e-12,
        "the node is the partner's apex"
    );
}

/// **Two cones through one apex are not built here**: their section is
/// their shared rulings, read where it was read before.
#[test]
fn two_cones_through_one_apex_are_read_elsewhere() {
    let other = cone_about(Point3::origin(), Vec3::new(0.2, 1.0, 0.3), 0.4);
    assert!(matches!(
        read(&unit_cone(), &other, region()),
        Ok(SectionRead::Elsewhere(_))
    ));
    let twin = cone_about(p(1.0, 0.0, 0.0), Vec3::unit_z(), FRAC_PI_4);
    assert!(
        matches!(
            read(&unit_cone(), &twin, region()),
            Ok(SectionRead::Elsewhere(_))
        ),
        "parallel axes of one aperture: the plane conic"
    );
}

// -------------------------------------------------------------------
// Two cones on one axis
// -------------------------------------------------------------------

/// The cone of half-angle `alpha` about `axis` held at the circle `k`
/// along it from `apex`, not at its apex: the value reads the apex off
/// the held circle.
fn cone_held_at(apex: Point3<f64>, axis: Vec3<f64>, alpha: f64, k: f64) -> Surface<f64> {
    let axis = axis.normalize();
    let slope = geom::ConeSlope::fixture_half_angle(alpha);
    Surface::Cone(geom::Cone::at_circle(
        geom::Frame::new(apex + axis * k, axis, axis.orthonormal_basis().1),
        geom::Radius::fixture(k * slope.get(), Tol::witness()),
        slope,
    ))
}

/// **A coaxial pair's circles as the value lists them**: each component a
/// loop whose carrier is the closed form's circle, winding about both
/// carriers, every sample of it on both surfaces; the section carried
/// with no march, one carrier to each. The circles' stations from the
/// first cone's apex along `axis`, sorted.
fn coaxial_circles(
    what: &str,
    a: &Surface<f64>,
    b: &Surface<f64>,
    region: ExtentBall<f64>,
) -> Vec<(f64, f64)> {
    let section = built(a, b, region);
    let listed = section
        .counted()
        .expect("a coaxial cone pair's section is counted");
    let Surface::Cone(first) = a else {
        panic!("{what}: the first operand is a cone")
    };
    let (apex, axis) = (first.apex(), first.axis().normalize());
    let mut circles = Vec::new();
    for c in listed {
        let ClassCarrier::Closed(curve @ geom::Curve3::Circle(circle)) = &c.carrier else {
            panic!("{what}: a closed circle, got {c:?}")
        };
        assert_eq!(c.shape, ComponentShape::Loop, "{what}: a loop: {c:?}");
        assert_eq!(c.winds, [true, true], "{what}: winds about both: {c:?}");
        for k in 0..64 {
            let x = curve.eval(TAU * f64::from(k) / 64.0);
            for s in [a, b] {
                let r = geom_brep::implicit_residual(s, x);
                assert!(r.abs() < 1e-12, "{what}: {x:?} stands {r:e} off {s:?}");
            }
        }
        let o = circle.frame().origin() - apex;
        let h = o.dot(axis);
        assert!(
            (o - axis * h).norm() < 1e-12,
            "{what}: centred on the axis: {o:?}"
        );
        circles.push((h, circle.radius()));
    }
    let carried = section
        .carry(None::<geom_core::NoLane>, band())
        .unwrap_or_else(|e| panic!("{what}: closed circles carry with no march: {e:?}"));
    assert_eq!(
        carried.components().len(),
        listed.len(),
        "{what}: one carrier each"
    );
    circles.sort_by(|x, y| x.0.total_cmp(&y.0));
    circles
}

/// The stations and radii two coaxial double cones meet at, the second
/// apex `c` up the first's axis: `tan α₁·|h| = tan α₂·|h − c|`, solved
/// for each sign, sorted by station.
fn meridians_meet(alpha: f64, beta: f64, c: f64) -> Vec<(f64, f64)> {
    let (m1, m2) = (alpha.tan(), beta.tan());
    let mut at: Vec<(f64, f64)> = [m2 * c / (m2 - m1), m2 * c / (m1 + m2)]
        .into_iter()
        .map(|h| (h, m1 * h.abs()))
        .collect();
    at.sort_by(|x, y| x.0.total_cmp(&y.0));
    at
}

/// A coaxial pose: a name, the two cones, the region, the first cone's
/// half-angle and apex, the second's half-angle and its apex's station up
/// the first's axis, and the circles the region lists.
struct CoaxialPose {
    what: &'static str,
    one: Surface<f64>,
    two: Surface<f64>,
    region: ExtentBall<f64>,
    alpha: f64,
    beta: f64,
    c: f64,
    listed: usize,
}

/// The coaxial poses, about `axis` from `apex`.
fn coaxial_poses(apex: Point3<f64>, axis: Vec3<f64>) -> Vec<CoaxialPose> {
    let u = axis.normalize();
    let region = |at: f64, r: f64| ExtentBall::fixture(apex + u * at, r);
    let pose = |what, two, (beta, c): (f64, f64), (at, r), listed| CoaxialPose {
        what,
        one: cone_about(apex, u, FRAC_PI_4),
        two,
        region: region(at, r),
        alpha: FRAC_PI_4,
        beta,
        c,
        listed,
    };
    vec![
        pose(
            "a narrower cone up the axis",
            cone_about(apex + u, u, 0.3),
            (0.3, 1.0),
            (0.0, 5.0),
            2,
        ),
        pose(
            "the same, its axis run back",
            cone_about(apex + u, -u, 0.3),
            (0.3, 1.0),
            (0.0, 5.0),
            2,
        ),
        pose(
            "a wider cone below the apex",
            cone_about(apex - u * 1.5, u, 1.1),
            (1.1, -1.5),
            (0.0, 5.0),
            2,
        ),
        pose(
            "a cone held at a circle, not its apex",
            cone_held_at(apex + u * 2.0, u, 0.5, 0.7),
            (0.5, 2.0),
            (0.0, 6.0),
            2,
        ),
        // `h = m₂c/(m₂ − m₁)` stands near `−25`, past the region.
        pose(
            "a near aperture, its far circle past the region",
            cone_about(apex + u, u, FRAC_PI_4 - 0.02),
            (FRAC_PI_4 - 0.02, 1.0),
            (0.0, 5.0),
            1,
        ),
        // Over a ball about the near circle alone.
        pose(
            "a region about one circle",
            cone_about(apex + u, u, 0.3),
            (0.3, 1.0),
            (0.6, 0.45),
            1,
        ),
    ]
}

/// **A ball beside the axis, its window along it about the near
/// circle's plane, lists neither circle**: it stands `3` across the axis
/// from the circle of radius `0.24`, and `CircleReach`'s window alone would
/// list it.
#[test]
fn a_region_beside_the_axis_lists_no_coaxial_circle() {
    let (cone, two) = (
        unit_cone(),
        cone_about(p(0.0, 0.0, 1.0), Vec3::unit_z(), 0.3),
    );
    let beside = ExtentBall::fixture(p(3.0, 0.0, 0.24), 0.4);
    let (shapes, _) = checked(&cone, &two, beside, 0.05);
    assert_eq!(shapes, Shapes::default());
    for (x, y) in [(&cone, &two), (&two, &cone)] {
        let section = built(x, y, beside);
        assert!(
            section.counted().unwrap().is_empty(),
            "{:?}",
            section.counted()
        );
    }
}

/// **Which coaxial circles a region lists**, of those `meridians_meet`
/// solves: each whose plane the region's window along the axis holds and
/// whose ball meets the region, listed whole. The ball is about the
/// circle's centre and holds the circle, so it meets the region where the
/// centres stand nearer than the two radii summed. Read on poses whose
/// circles clear both tests by far more than the pads the value widens
/// them by.
fn coaxial_listed(
    (apex, u): (Point3<f64>, Vec3<f64>),
    (alpha, beta, c): (f64, f64, f64),
    region: ExtentBall<f64>,
) -> Vec<(f64, f64)> {
    meridians_meet(alpha, beta, c)
        .into_iter()
        .filter(|&(h, r)| {
            let w = region.center() - (apex + u * h);
            w.dot(u).abs() < region.radius() && w.norm() < region.radius() + r
        })
        .collect()
}

/// **The circles listed the other way round**, `want` on the first cone's
/// frame read on the second's: each station from the second apex along
/// its own axis, the radius the same, sorted.
fn on_the_second(
    (apex, u): (Point3<f64>, Vec3<f64>),
    second: &Surface<f64>,
    want: &[(f64, f64)],
) -> Vec<(f64, f64)> {
    let Surface::Cone(two) = second else {
        panic!("the second operand is a cone")
    };
    let (apex2, u2) = (two.apex(), two.axis().normalize());
    let mut back: Vec<(f64, f64)> = want
        .iter()
        .map(|&(h, r)| ((apex + u * h - apex2).dot(u2), r))
        .collect();
    back.sort_by(|x, y| x.0.total_cmp(&y.0));
    back
}

/// The circles `got` against the circles `want`, each station and radius
/// within `1e-12`.
fn same_circles(what: &str, got: &[(f64, f64)], want: &[(f64, f64)]) {
    assert_eq!(got.len(), want.len(), "{what}: {got:?} against {want:?}");
    for ((h, r), (wh, wr)) in got.iter().zip(want) {
        assert!(
            (h - wh).abs() < 1e-12 && (r - wr).abs() < 1e-12,
            "{what}: ({h}, {r}) against ({wh}, {wr})"
        );
    }
}

/// **Two cones on one axis meet in their circles, in closed form**
/// (`ConeDecision::ConesCoaxial`): the unit cone against a narrower cone
/// up its axis, the same with its axis run back, a wider one below the
/// apex, one held at a circle rather than at its apex, one of a near
/// aperture whose far circle stands past the region, and the first over a
/// ball about its near circle alone; read both ways round. Each lists,
/// whole, the circles of `tan α·|h| = tan β·|h − c|` whose plane the
/// region's window along the axis holds and whose ball meets the region
/// (`coaxial_listed`), as closed circles winding about both carriers,
/// every sample on both cones, carried with no march, the same circles on
/// the second cone's frame the other way round; and here, where the
/// region holds each listed circle, its count and witnesses agree with the
/// traced section (`checked`). A value that sweeps the pose (general
/// carriers), loses a nappe's circle, or lists one past the window:
/// red.
fn two_cones_on_one_axis_meet_in_their_circles(frame: &str, apex: Point3<f64>, axis: Vec3<f64>) {
    for pose in coaxial_poses(apex, axis) {
        let what = format!("{frame}, {}", pose.what);
        let (shapes, _) = checked(&pose.one, &pose.two, pose.region, 0.05);
        assert_eq!(
            shapes,
            Shapes {
                loops: pose.listed,
                ..Shapes::default()
            },
            "{what}"
        );
        let u = axis.normalize();
        let want = coaxial_listed((apex, u), (pose.alpha, pose.beta, pose.c), pose.region);
        assert_eq!(want.len(), pose.listed, "{what}: the oracle's circles");
        let got = coaxial_circles(&what, &pose.one, &pose.two, pose.region);
        same_circles(&what, &got, &want);
        // The other way round: the same circles, on the second cone's
        // frame.
        let back = coaxial_circles(&what, &pose.two, &pose.one, pose.region);
        same_circles(
            &format!("{what}, back"),
            &back,
            &on_the_second((apex, u), &pose.two, &want),
        );
    }
}

/// **A ball inside a coaxial circle lists it whole**: over a ball of
/// radius `0.1` about the near circle's centre, which holds no point of
/// the circle (radius `0.236`) but meets its ball, the circle is listed
/// whole, both ways round, on `z` and on the oblique axis
/// (`coaxial_listed`'s contract); the region holds no point of the
/// section, so this pose is read without `checked`. A listing that
/// asked the region to hold a point of the circle: red.
#[test]
fn a_ball_inside_a_coaxial_circle_lists_it_whole() {
    for (frame, apex, axis) in [
        ("on z", Point3::origin(), Vec3::unit_z()),
        ("oblique", p(0.3, -0.7, 1.1), Vec3::new(1.0, 2.0, 2.0)),
    ] {
        let u = axis.normalize();
        let (one, two) = (cone_about(apex, u, FRAC_PI_4), cone_about(apex + u, u, 0.3));
        let near = meridians_meet(FRAC_PI_4, 0.3, 1.0)
            .into_iter()
            .map(|(h, _)| h)
            .find(|&h| h > 0.0)
            .unwrap();
        let inside = ExtentBall::fixture(apex + u * near, 0.1);
        let want = coaxial_listed((apex, u), (FRAC_PI_4, 0.3, 1.0), inside);
        assert_eq!(want.len(), 1, "{frame}: the oracle lists the near circle");
        let got = coaxial_circles(frame, &one, &two, inside);
        same_circles(frame, &got, &want);
        let back = coaxial_circles(frame, &two, &one, inside);
        same_circles(frame, &back, &on_the_second((apex, u), &two, &want));
    }
}

/// [`two_cones_on_one_axis_meet_in_their_circles`] on the `z` axis from
/// the origin.
#[test]
fn two_cones_on_one_axis_meet_in_their_circles_on_z() {
    two_cones_on_one_axis_meet_in_their_circles("on z", Point3::origin(), Vec3::unit_z());
}

/// [`two_cones_on_one_axis_meet_in_their_circles`] on the oblique
/// `(1, 2, 2)` from `(0.3, −0.7, 1.1)`.
#[test]
fn two_cones_on_one_axis_meet_in_their_circles_oblique() {
    two_cones_on_one_axis_meet_in_their_circles(
        "oblique",
        p(0.3, -0.7, 1.1),
        Vec3::new(1.0, 2.0, 2.0),
    );
}

/// **A coaxial pair in band reads as its rows decide it**: a narrower cone
/// up the unit cone's axis, its apex moved off that axis by a third of the
/// band's zero (coaxial: its circles listed); by three zeros and by five
/// and a half (in band on `ConeDecision::ConesCoaxial`: swept, its two
/// loops the general rung's, as before the closed form); by three over a
/// ball clear of both circles (none listed, so the row is not read:
/// nothing built); the apex `0.9` of a zero off with the axis leaned by a
/// fraction of one, which the tilt's swing over the circles takes into the
/// band (swept); a cone of another aperture on a parallel axis `1` off
/// (swept); one whose apex stands beside the unit cone's, at its station
/// (both circles at the apex, no radius: swept); a needle pair whose near
/// circle's radius falls inside the escalation band while both apexes
/// stand off the other cone past it (escalated on
/// `ConeDecision::CoaxialCircleRadius`); and a needle whose apex stands up
/// the unit cone's axis with the unit cone's apex half a zero off it, the
/// near circle's radius a point's (refused on that row, `Pinched`, where
/// the apex margin's node reading had refused unnamed). Each both ways
/// round. Two cones on one axis through one apex stay read elsewhere, by
/// no reading (`CONES_UNCLASSIFIED`). A coaxial reading that admits an
/// in-band pose, refuses a pose the sweep builds, or lists a circle in the
/// band of a point: red.
#[test]
fn a_coaxial_cone_pair_in_band_reads_as_its_rows_decide_it() {
    let b = band();
    let cone = unit_cone();
    let up = |x: f64| cone_about(p(x, 0.0, 1.0), Vec3::unit_z(), 0.3);
    let near = up(b.zero() / 3.0);
    for (x, y) in [(&cone, &near), (&near, &cone)] {
        let section = built(x, y, region());
        let listed = section.counted().unwrap();
        assert_eq!(listed.len(), 2, "a third of a zero off: coaxial");
        assert!(
            listed
                .iter()
                .all(|c| matches!(c.carrier, ClassCarrier::Closed(_))),
            "{listed:?}"
        );
    }
    let escalated = |got: &Result<SectionRead<f64>, SectionError>, name: geom_core::Predicate| matches!(got, Err(SectionError::Escalated(d)) if d.predicate == name);
    // Swept: each listed component the general rung's, `loops` of them.
    let swept = |what: &str, x: &Surface<f64>, y: &Surface<f64>, region, loops| {
        let section = built(x, y, region);
        let listed = section.counted().unwrap();
        assert!(general(&section), "{what}: swept: {listed:?}");
        assert_eq!(listed.len(), loops, "{what}: {listed:?}");
        assert!(
            listed.iter().all(|c| c.shape == ComponentShape::Loop),
            "{what}: {listed:?}"
        );
    };
    for zeros in [3.0, 5.5] {
        let off = up(zeros * b.zero());
        for (x, y) in [(&cone, &off), (&off, &cone)] {
            swept(&format!("{zeros} zeros off"), x, y, region(), 2);
        }
    }
    let off = up(3.0 * b.zero());
    let clear = ExtentBall::fixture(p(0.0, 0.0, 3.0), 0.5);
    for (x, y) in [(&cone, &off), (&off, &cone)] {
        swept("three zeros off, the region clear of both", x, y, clear, 0);
    }
    // Leaned by `0.12` of a zero, its apex `0.9` of one off the axis, over a
    // ball of `2.5`: the tilt alone leaves the axes parallel (levered from
    // the far apex, `0.84` of a zero), but what it moves the second cone
    // over the circles (their farthest point `1.9` from its apex, `0.23` of
    // a zero) takes the unit cone's reading past the zero, into the band.
    // Read the other way round, the unit cone's apex stands `1.02` zeros
    // off the leaned axis, in band before any swing.
    let theta = 0.12 * b.zero();
    let leaned = cone_about(
        p(0.9 * b.zero(), 0.0, 1.0),
        Vec3::new(-theta.sin(), 0.0, theta.cos()),
        0.3,
    );
    let small = ExtentBall::fixture(Point3::origin(), 2.5);
    for (x, y) in [(&cone, &leaned), (&leaned, &cone)] {
        swept("leaned and off", x, y, small, 2);
    }
    // The parallel-axis cone the winding rows read, its axis `1` off.
    let beside = cone_about(p(1.0, 0.0, 0.0), Vec3::unit_z(), 0.5f64.atan());
    for (x, y) in [(&cone, &beside), (&beside, &cone)] {
        assert!(general(&built(x, y, region())), "a parallel pose is swept");
    }
    // Its apex at the unit cone's station, `1` off: `c = 0`.
    let level = cone_about(p(1.0, 0.0, 0.0), Vec3::unit_z(), 0.3);
    for (x, y) in [(&cone, &level), (&level, &cone)] {
        assert!(
            general(&built(x, y, region())),
            "an apex beside the apex is swept"
        );
    }
    // Needles of half-angles `0.01` and `0.011`: the near circle's radius
    // is about half each apex's stand-off from the other cone. The apexes
    // stand `1.6` escalation edges off or more, so the radius stands near
    // `0.84`.
    let (alpha, beta) = (0.01_f64, 0.011_f64);
    let c = 1.6 * b.escalate() / alpha.sin();
    let one = cone_about(Point3::origin(), Vec3::unit_z(), alpha);
    let two = cone_about(p(0.0, 0.0, c), Vec3::unit_z(), beta);
    let r = meridians_meet(alpha, beta, c)
        .into_iter()
        .map(|(_, r)| r)
        .fold(f64::INFINITY, f64::min);
    assert!(
        r > b.zero() && r < b.escalate(),
        "the radius {r:e} in the band"
    );
    for (x, y) in [(&one, &two), (&two, &one)] {
        let got = read(x, y, region());
        assert!(
            escalated(&got, geom_brep::ConeDecision::CoaxialCircleRadius.erased()),
            "the near circle in band: {got:?}"
        );
    }
    // Over a ball of `50`, which holds the needle's half-angle off the band
    // of zero across it.
    let needle = cone_about(p(0.0, 0.0, 1.0), Vec3::unit_z(), 0.5 * b.zero());
    let wide = ExtentBall::fixture(Point3::origin(), 50.0);
    for (x, y) in [(&cone, &needle), (&needle, &cone)] {
        let got = read(x, y, wide);
        assert!(
            matches!(&got, Err(SectionError::Pinched { predicate })
                if *predicate == geom_brep::ConeDecision::CoaxialCircleRadius.erased()),
            "the near circle a point's: {got:?}"
        );
    }
    let shared = cone_about(Point3::origin(), Vec3::unit_z(), 0.3);
    for (x, y) in [(&cone, &shared), (&shared, &cone)] {
        assert!(
            matches!(
                read(x, y, region()),
                Ok(SectionRead::Elsewhere(geom_brep::ClosedDoor::Unclassified { why, .. }))
                    if why == geom_brep::pair_section::cones::CONES_UNCLASSIFIED
            ),
            "one apex on one axis"
        );
    }
}

// -------------------------------------------------------------------
// The winding on both carriers
// -------------------------------------------------------------------

/// The windings a cone pair's section read and left unclaimed.
fn unclaimed(section: &PairSection<f64>) -> Vec<&'static str> {
    match section.pose() {
        PairPose::ConeCylinder(pose) | PairPose::ConeCone(pose) => {
            pose.unclaimed_windings().to_vec()
        }
        other => panic!("not a cone pair: {other:?}"),
    }
}

/// **Every loop's claimed winding, `[on the cone, on the partner]`**, the
/// section read both ways round and each read's claims checked to be the
/// other's exchanged, sorted. Every component of these poses is a loop.
fn windings(
    cone: &Surface<f64>,
    partner: &Surface<f64>,
    region: ExtentBall<f64>,
) -> Vec<[bool; 2]> {
    let claims = |a: &Surface<f64>, b: &Surface<f64>| {
        let section = built(a, b, region);
        assert!(unclaimed(&section).is_empty(), "every winding settled");
        let mut claims: Vec<[bool; 2]> = section
            .counted()
            .unwrap()
            .iter()
            .map(|c| {
                assert_eq!(c.shape, ComponentShape::Loop, "a loop: {c:?}");
                c.winds
            })
            .collect();
        claims.sort_unstable();
        claims
    };
    let forward = claims(cone, partner);
    let mut back: Vec<[bool; 2]> = claims(partner, cone)
        .into_iter()
        .map(|[a, b]| [b, a])
        .collect();
    back.sort_unstable();
    assert_eq!(forward, back, "the claims, both ways round");
    forward
}

/// **A cone up the unit cone's axis, moved off it and leaned**: the
/// coaxial cone of `α = 0.3` from `(0, 0, 1)`, its apex moved `0.1` off
/// the axis and its axis leaned by `0.05`, so the sweep reads it. Each of
/// its two loops still goes round both axes.
fn moved_up_the_axis() -> Surface<f64> {
    cone_about(p(0.1, 0.0, 1.0), Vec3::new(0.05, 0.0, 1.0), 0.3)
}

/// A pose, the region it is read over, and its loops' claimed windings.
type WindingRow = (&'static str, Surface<f64>, ExtentBall<f64>, Vec<[bool; 2]>);

/// **A loop round the partner claims its winding there**: each pose's
/// loops claim the winding about the partner that `topo`'s
/// `section_cert_cone_pair_rows` reads off its second chart, and which
/// `scripts/oracles/cone_pair_sections_mpmath.py` reads at 40 digits —
/// the rod through the cone, the fat steep wall, the narrow cone through
/// the side, the parallel-axis cone — and the coaxial and parallel walls
/// and a cone up the axis moved off it and leaned, whose loops are
/// parallels of the partner, or graphs over its azimuth. A sweep that
/// drops the partner's claim (every loop `[_, false]`): red on every row
/// here but the coaxial wall's, whose circles are closed form.
#[test]
fn a_loop_round_the_partner_claims_its_winding_there() {
    let cone = unit_cone();
    let rows: [WindingRow; 8] = [
        (
            "the rod through the cone",
            cylinder(p(0.0, 0.0, 1.0), Vec3::unit_x(), 0.2),
            region(),
            vec![[false, true]; 2],
        ),
        (
            "the fat steep wall",
            cylinder(
                p(0.1, 0.0, 0.0),
                Vec3::new(0.3f64.sin(), 0.0, 0.3f64.cos()),
                1.0,
            ),
            region(),
            vec![[true, true]; 2],
        ),
        (
            "the narrow cone through the side",
            cone_about(p(-5.0, 0.0, 2.0), Vec3::unit_x(), 0.2),
            ExtentBall::fixture(Point3::origin(), 8.0),
            vec![[false, true]; 2],
        ),
        (
            "the parallel-axis cone",
            cone_about(p(1.0, 0.0, 0.0), Vec3::unit_z(), 0.5f64.atan()),
            region(),
            vec![[false, true]; 2],
        ),
        (
            "the coaxial wall",
            cylinder(Point3::origin(), Vec3::unit_z(), 1.0),
            region(),
            vec![[true, true]; 2],
        ),
        (
            "a parallel wall round the cone's axis",
            cylinder(p(0.3, 0.0, 0.0), Vec3::unit_z(), 1.0),
            region(),
            vec![[true, true]; 2],
        ),
        (
            "a parallel wall beside the cone's axis",
            cylinder(p(2.0, 0.0, 0.0), Vec3::unit_z(), 0.5),
            region(),
            vec![[false, true]; 2],
        ),
        (
            "a cone up the axis, moved off it and leaned",
            moved_up_the_axis(),
            region(),
            vec![[true, true]; 2],
        ),
    ];
    for (name, partner, region, want) in rows {
        assert_eq!(windings(&cone, &partner, region), want, "{name}");
    }
}

/// **A loop clear of the partner's axis claims no winding there**: the
/// bite, and the wall across the cone's axis about the apex, whose loops
/// round each nappe never go round the wall (`topo`'s
/// `a_wall_across_the_axis_about_the_apex_is_null_on_the_wall`). A sweep
/// that claims the partner's winding for every loop, or reads a whole
/// turn off a walk that doubles back: red.
#[test]
fn a_loop_clear_of_the_partners_axis_claims_no_winding_there() {
    let cone = unit_cone();
    assert_eq!(
        windings(
            &cone,
            &cylinder(p(0.0, 1.3, 1.0), Vec3::unit_x(), 0.4),
            region()
        ),
        vec![[false, false]],
        "the bite"
    );
    assert_eq!(
        windings(
            &cone,
            &cylinder(Point3::origin(), Vec3::unit_x(), 0.5),
            region()
        ),
        vec![[true, false]; 2],
        "the wall across the axis"
    );
}

// -------------------------------------------------------------------
// Refusals and the carry
// -------------------------------------------------------------------

/// **The degenerate poses refuse typed**: no region, and a generator
/// along the cylinder's axis.
#[test]
fn the_degenerate_poses_refuse_typed() {
    let rod = cylinder(p(0.0, 1.3, 1.0), Vec3::unit_x(), 0.4);
    assert!(matches!(
        geom_brep::pair_section(&unit_cone(), &rod, None, None::<geom_core::NoLane>, band()),
        Err(SectionError::NoRegion { .. })
    ));
    let along = cylinder(p(0.5, 0.0, 0.0), Vec3::new(1.0, 0.0, 1.0), 0.3);
    assert!(matches!(
        read(&unit_cone(), &along, region()),
        Err(SectionError::Pinched {
            predicate
        }) if predicate == geom_brep::ConeDecision::GeneratorAlongAxis.erased()));
}

/// The certificate's widest node cube at `extent`,
/// `NODE_CUBE_REACH·√(ε′·extent)` at the band's escalation, and the
/// march's at its zero.
fn widest_cube(extent: f64) -> f64 {
    ssi::NODE_CUBE_REACH * (band().escalate() * extent).sqrt()
}

/// **The section of `a` and `b`, its apex node's arcs carried to the
/// apex** (C2's node end, C5): the section lists the apex's node alone,
/// at `apex`, and each listed arc is carried one to one, its carrier on
/// both surfaces within the band, its span ending at the apex at both
/// of its ends, each end leaving the apex along the ray the section
/// lists it at, read either way along the carrier, and its tube's box at
/// each node end a cube about the apex, no wider than the certificate's
/// widest at the region's diameter and not holding the arc's middle. The
/// carried section, and how many of its arcs' ends are the node's.
fn carried_to_the_apex(
    what: &str,
    (a, b): (&Surface<f64>, &Surface<f64>),
    apex: Point3<f64>,
) -> (CarriedSection<f64>, usize) {
    let widest = widest_cube(10.0);
    let section = built(a, b, region());
    assert!(
        general(&section) && section.nodes().len() == 1,
        "FIXTURE: {what}'s section has the apex's node alone"
    );
    let node = section.nodes()[0].point;
    assert!(
        (node - apex).norm() <= 1e-12,
        "FIXTURE: {what}'s node is the apex, not {node:?}"
    );
    let carried = section
        .carry(Some(SsiLane::marched()), band())
        .unwrap_or_else(|e| panic!("{what}: the carry refused: {e:?}"));
    let listed = section.counted().unwrap();
    assert_eq!(
        carried.components().len(),
        listed.len(),
        "{what}: one to one"
    );
    let mut ends = 0;
    for (c, l) in carried.components().iter().zip(listed) {
        let (ComponentShape::Open { ends: got }, ComponentShape::Open { ends: want }) =
            (c.shape, l.shape)
        else {
            panic!(
                "{what}: a node's arc is open: {:?} for {:?}",
                c.shape, l.shape
            );
        };
        let (g, w) = (got.nodes.both(), want.nodes.both());
        assert!(
            g == w || g == [w[1], w[0]],
            "{what}: the carried arc ends at {g:?}, the listed one at {w:?}"
        );
        let (t0, t1) = c.span();
        for k in 0..=64 {
            let x = c.carrier().eval(t0 + (t1 - t0) * f64::from(k) / 64.0);
            for s in [a, b] {
                let r = geom_brep::implicit_residual(s, x);
                assert!(
                    r.abs() <= band().zero(),
                    "{what}: {x:?} stands {r:e} off {s:?}"
                );
            }
        }
        let middle = c.carrier().eval(0.5 * (t0 + t1));
        for (k, (end, t)) in g.into_iter().zip([t0, t1]).enumerate() {
            let Some(end) = end else { continue };
            ends += 1;
            let at = c.carrier().eval(t);
            assert!(
                (at - apex).norm() <= 1e-9,
                "{what}: the carrier's end {k} stands {:e} from the apex",
                (at - apex).norm()
            );
            let sense = if k == 0 { 1.0 } else { -1.0 };
            let tangent = c.carrier().ders1(t).1 * sense;
            let ray = section.nodes()[end.node].ray(end.line, end.sense);
            assert!(
                tangent.dot(ray) / tangent.norm() > 0.99,
                "{what}: end {k} leaves the apex along {tangent:?}, not its ray {ray:?}"
            );
            let Some(ssi::SsiCertificate {
                tube: ssi::SsiTube::Spatial { nodes, .. },
                ..
            }) = c.certificate().and_then(|cert| cert.limbs())
            else {
                panic!("{what}: a marched arc's spatial tube");
            };
            let half = nodes[k].unwrap_or_else(|| panic!("{what}: end {k} is a node end"));
            let reach = (middle - at)
                .to_array()
                .iter()
                .fold(0.0_f64, |m, d| m.max(d.abs()));
            assert!(
                half > 0.0 && half <= widest && half < reach,
                "{what}: the cube about end {k}, of half-width {half:e}, is no wider than \
                 {widest:e} and stops short of the arc's middle, {reach:e} off"
            );
        }
    }
    (carried, ends)
}

/// **A node's arcs are carried to the apex** (C2's node end, C5): the
/// apex node of the wall through the apex, and of the sphere through it,
/// about the cone's own `z` axis and about the oblique axis `(1, 1, 1)`,
/// where the cone's enclosure over a box beside the apex is not exact,
/// each oblique pose read in both orders, two arcs each
/// ([`carried_to_the_apex`]). A march that steps over the apex onto the
/// arc's far side, a fit or a tube that stops short of the node, a cube
/// that swallows the arc, or an end that names another ray: red. A
/// section with no lane refuses the lane.
#[test]
fn a_nodes_arcs_are_carried_to_the_apex() {
    let z = unit_cone();
    let axis = Vec3::new(1.0, 1.0, 1.0).normalize();
    let side = axis.orthonormal_basis().0;
    let oblique = cone_about(Point3::origin(), axis, FRAC_PI_4);
    let (ball, wall) = (
        sphere(Point3::origin() + side * 0.5, 0.5),
        cylinder(Point3::origin() + side * 0.5, axis.cross(side), 0.5),
    );
    let poses = [
        (
            "the wall",
            &z,
            &cylinder(p(0.5, 0.0, 0.0), Vec3::unit_y(), 0.5),
        ),
        ("the sphere", &z, &sphere(p(0.5, 0.0, 0.0), 0.5)),
        ("the oblique sphere", &oblique, &ball),
        ("the oblique sphere first", &ball, &oblique),
        ("the oblique wall", &oblique, &wall),
        ("the oblique wall first", &wall, &oblique),
    ];
    for (what, a, b) in poses {
        let (carried, ends) = carried_to_the_apex(what, (a, b), Point3::origin());
        assert_eq!(
            (carried.components().len(), ends),
            (2, 4),
            "{what}: two arcs, each ending at the apex at both ends"
        );
    }
    let bite = cylinder(p(0.0, 1.3, 1.0), Vec3::unit_x(), 0.4);
    assert!(matches!(
        built(&unit_cone(), &bite, region()).carry(None::<geom_core::NoLane>, band()),
        Err(CarryError::Refused(CarryRefusal::NoLane { .. }))
    ));
}

/// **A partner through the apex near the cone's critical tilt**: a
/// sphere whose normal at the apex stands at `cos 0.70` to the axis, one
/// at `sin 0.78`, and a wall whose tangent plane at the apex holds the
/// rulings at azimuth `π/2 ± 0.2`, its normal at `0.700` to the axis, the
/// critical `cos π/4` about `0.7071`. The tangent plane cuts both nappes
/// in rulings close together, so beside the upper nappe's arcs the lower
/// nappe holds an arc through the apex a hundredth or so across, and the
/// partner's gradient turns across the certificate's widest cube far
/// enough that the cube's claim needs a narrower one. Where the march's
/// node cube, `NODE_CUBE_REACH·√(ε·extent)` about the apex, holds a
/// count's witness, that seed refuses naming the node, a component the
/// march cannot follow (`SsiError::SeedInNode`), and never a missed
/// branch; where it holds none, every arc is carried to the apex
/// ([`carried_to_the_apex`]), the cube narrowed until its claim holds.
/// At ε `1e-6` every pose's cube holds the small arc's witness, and at
/// `1e-9` and `1e-12` none does, so the row reads both arms at the
/// cube's reach. A march that skips the seed, a cube not narrowed, or one
/// claimed without its reading (whose tube then swallows the other
/// seed): red.
#[test]
fn a_partner_near_the_critical_tilt_carries_or_refuses_its_seed_in_the_node() {
    let tilt = 0.70_f64.acos();
    let ruling = |phi: f64| Vec3::new(phi.cos(), phi.sin(), 1.0).normalize();
    let (r0, r1) = (
        ruling(core::f64::consts::FRAC_PI_2 - 0.2),
        ruling(core::f64::consts::FRAC_PI_2 + 0.2),
    );
    let normal = r0.cross(r1).normalize();
    // Each partner, the extent its march reads (a sphere's diameter, the
    // region's for a wall), the components it carries and how many of
    // their ends are the node's.
    let poses = [
        (
            "the sphere at cos 0.70",
            sphere(p(0.5 * tilt.sin(), 0.0, 0.5 * tilt.cos()), 0.5),
            1.0,
            (2, 4),
        ),
        (
            "the sphere at sin 0.78",
            sphere(p(0.5 * 0.78_f64.cos(), 0.0, 0.5 * 0.78_f64.sin()), 0.5),
            1.0,
            (2, 4),
        ),
        (
            "the wall at 0.700",
            cylinder(Point3::origin() + normal * 0.5, (r0 + r1).normalize(), 0.5),
            10.0,
            (3, 4),
        ),
    ];
    for (what, partner, extent, count) in poses {
        let section = match read(&unit_cone(), &partner, region()) {
            Ok(SectionRead::Built(section)) => section,
            // At ε 1e-12 the wall's sweep reads a meeting's side of the
            // region's ball undecided (`geom_brep::RulingRead::CutStraddle`) before any
            // march: the pose's limit, filed at
            // `work/sectcone/a-wall-near-the-critical-tilt-escalates-its-ruling-cut-at-the-finest-band.md`.
            Err(SectionError::Escalated(ref d))
                if extent > 1.0
                    && band().zero() < 1e-10
                    && d.predicate == geom_brep::RulingRead::CutStraddle.erased() =>
            {
                continue;
            }
            other => panic!("{what}: expected the section, got {other:?}"),
        };
        assert!(
            general(&section) && section.nodes().len() == 1,
            "FIXTURE: {what}: the section has the apex's node alone"
        );
        let cube = ssi::NODE_CUBE_REACH * (band().zero() * extent).sqrt();
        let nearest = section
            .seeds()
            .iter()
            .map(|s| s.to_array().iter().fold(0.0_f64, |m, d| m.max(d.abs())))
            .fold(f64::INFINITY, f64::min);
        let inside = nearest < cube;
        assert!(
            (nearest - cube).abs() > 0.1 * cube && inside == (band().zero() > 1e-7),
            "FIXTURE: {what}: the nearest witness stands {nearest:e} from the apex, the march's \
             cube {cube:e} across half: inside at ε 1e-6 and clear at 1e-9 and 1e-12, by a tenth"
        );
        if inside {
            let got = section.carry(Some(SsiLane::marched()), band());
            assert!(
                matches!(
                    got,
                    Err(CarryError::Refused(CarryRefusal::March(
                        SsiError::SeedInNode { node: 0, .. }
                    )))
                ),
                "{what}: a seed in the cube of half-width {cube:e}: {got:?}"
            );
        } else {
            let (carried, ends) =
                carried_to_the_apex(what, (&unit_cone(), &partner), Point3::origin());
            assert_eq!(
                (carried.components().len(), ends),
                count,
                "{what}: every arc is carried, so many of their ends the node's"
            );
        }
    }
}

/// A cone of half-angle `alpha` about the oblique `axis` through the
/// origin, with the ball of radius `0.5` through its apex and centred
/// `0.5` along the first of the axis's orthonormal basis, and the wall
/// of that radius about the same centre along the basis's third.
fn narrow_oblique(alpha: f64, axis: Vec3<f64>) -> (Surface<f64>, Surface<f64>, Surface<f64>) {
    let axis = axis.normalize();
    let side = axis.orthonormal_basis().0;
    let centre = Point3::origin() + side * 0.5;
    (
        cone_about(Point3::origin(), axis, alpha),
        sphere(centre, 0.5),
        cylinder(centre, axis.cross(side), 0.5),
    )
}

/// **A narrow cone's node is carried by climbing its grades** (C2's node
/// end, D9): the cone of half-angle `0.2` about `(1, 1, 1)` and about
/// `(1, 2, 2)` with the ball through its apex, and of `0.4` about
/// `(1, 1, 1)` with the wall ([`narrow_oblique`]). At the coarsest grade
/// of the carrier into the apex's cube every rung of each tube is
/// refused (`SsiError::TubeProbeSilent`, each enclosure refused), at every
/// band; the climb grades it finer (`ssi`'s `finish_r3`, up to
/// [`ssi::NODE_GRADE_LEVELS`]), and each pose carries one to three levels
/// on, two arcs each ending at the apex at both ends
/// ([`carried_to_the_apex`]). A march that grades once and stops: red.
#[test]
fn a_narrow_cones_node_is_carried_by_climbing_its_grades() {
    let poses = [
        (
            "the ball, 0.2 about (1, 1, 1)",
            0.2,
            Vec3::new(1.0, 1.0, 1.0),
            false,
        ),
        (
            "the ball, 0.2 about (1, 2, 2)",
            0.2,
            Vec3::new(1.0, 2.0, 2.0),
            false,
        ),
        (
            "the wall, 0.4 about (1, 1, 1)",
            0.4,
            Vec3::new(1.0, 1.0, 1.0),
            true,
        ),
    ];
    for (what, alpha, axis, walled) in poses {
        let (cone, ball, wall) = narrow_oblique(alpha, axis);
        let partner = if walled { wall } else { ball };
        let (carried, ends) = carried_to_the_apex(what, (&cone, &partner), Point3::origin());
        assert_eq!(
            (carried.components().len(), ends),
            (2, 4),
            "{what}: two arcs, each ending at the apex at both ends"
        );
    }
}

/// **A narrow oblique cone's node is carried against a wall at every
/// band** (C2's node end): cones of half-angle `0.15`, `0.2` and `0.3`
/// about `(1, 1, 1)` with the wall through their apex
/// ([`narrow_oblique`]), two arcs each ending at the apex at both ends
/// ([`carried_to_the_apex`]). At ε `1e-6` the march's samples stand
/// widest, and a carrier with a span a sample has a box beside the
/// apex's cube about as wide as its distance from the apex, whose
/// enclosure of the cone is refused at every grade: red against one.
#[test]
fn a_narrow_oblique_cone_against_a_wall_is_carried_at_every_band() {
    for alpha in [0.15, 0.2, 0.3] {
        let what = format!("the wall, {alpha} about (1, 1, 1)");
        let (cone, _, wall) = narrow_oblique(alpha, Vec3::new(1.0, 1.0, 1.0));
        let (carried, ends) = carried_to_the_apex(&what, (&cone, &wall), Point3::origin());
        assert_eq!((carried.components().len(), ends), (2, 4), "{what}");
    }
}

/// **A partner near the critical tilt on an oblique axis is covered**
/// (C2's node end, the debug coverage of `march_cone_ruled`): the cone of
/// half-angle `π/4` about `(1, 1, 1)` with the sphere of radius `2`
/// whose normal at the apex stands at `0.69` to the axis, and the sphere
/// of radius `0.5` at `0.705`, the critical `cos π/4` about `0.7071`.
/// At ε `1e-12` each tube holds eight to twelve thousand boxes, which
/// the coverage's fixed count of cells ran out on before reading every
/// meeting, an assertion of a missed branch where every meeting was in a
/// box; the coverage now budgets its cells by the tube's boxes too
/// (`COVERAGE_CELLS_PER_BOX`), and both poses carry, two arcs each
/// ending at the apex at both ends ([`carried_to_the_apex`]). At `1e-6`
/// the sphere at `0.705` holds its small arc's witness in the march's
/// cube, which refuses naming the node (`SsiError::SeedInNode`); every
/// other pose and band carries. A coverage that stops at the fixed
/// count: red at `1e-12`.
#[test]
fn a_partner_near_the_critical_tilt_on_an_oblique_axis_is_covered() {
    let axis = Vec3::new(1.0, 1.0, 1.0).normalize();
    let side = axis.orthonormal_basis().0;
    let cone = cone_about(Point3::origin(), axis, FRAC_PI_4);
    // Each pose's normal at the apex, its sphere's radius, and whether
    // its witness stands in the march's cube at ε 1e-6.
    let poses = [
        ("the sphere at 0.69", 0.69_f64, 2.0, false),
        ("the sphere at 0.705", 0.705, 0.5, true),
    ];
    for (what, s, radius, near) in poses {
        let normal = side * (1.0 - s * s).sqrt() + axis * s;
        let ball = sphere(Point3::origin() + normal * radius, radius);
        let section = built(&cone, &ball, region());
        let cube = ssi::NODE_CUBE_REACH * (band().zero() * 2.0 * radius).sqrt();
        let nearest = section
            .seeds()
            .iter()
            .map(|s| s.to_array().iter().fold(0.0_f64, |m, d| m.max(d.abs())))
            .fold(f64::INFINITY, f64::min);
        let inside = nearest < cube;
        assert!(
            (nearest - cube).abs() > 0.1 * cube && inside == (near && band().zero() > 1e-7),
            "FIXTURE: {what}: the nearest witness stands {nearest:e} from the apex, the march's \
             cube {cube:e} across half, by a tenth"
        );
        if inside {
            let got = section.carry(Some(SsiLane::marched()), band());
            assert!(
                matches!(
                    got,
                    Err(CarryError::Refused(CarryRefusal::March(
                        SsiError::SeedInNode { node: 0, .. }
                    )))
                ),
                "{what}: a seed in the cube of half-width {cube:e}: {got:?}"
            );
        } else {
            let (carried, ends) = carried_to_the_apex(what, (&cone, &ball), Point3::origin());
            assert_eq!(
                (carried.components().len(), ends),
                (2, 4),
                "{what}: two arcs, each ending at the apex at both ends"
            );
        }
    }
}

// -------------------------------------------------------------------
// Crossing tangencies carried
// -------------------------------------------------------------------

/// **The section of `a` and `b`, its crossing tangencies' arcs carried
/// to them** (C2's node end, C5): the section lists `nodes` crossings
/// and no other node, and each listed arc is carried one to one, its
/// carrier on both surfaces within the band, each end the listing names
/// a node's standing within `1e-6` of the point the section lists it
/// at, leaving it along the ray the section lists it at, read either
/// way along the carrier, and its tube's box there a cube no wider than
/// the certificate's widest at the region's diameter and not holding
/// the arc's middle; every end at one node is one point, within
/// `1e-12`, the march's cube's. The carried section, and how many of its
/// arcs' ends are nodes'; the carry's refusal, unread.
fn crossings_carried(
    what: &str,
    (a, b): (&Surface<f64>, &Surface<f64>),
    nodes: usize,
) -> Result<(CarriedSection<f64>, usize), CarryError> {
    let widest = widest_cube(10.0);
    let section = built(a, b, region());
    assert!(
        general(&section) && section.nodes().len() == nodes,
        "FIXTURE: {what}'s section lists {nodes} crossings: {:?}",
        section.nodes()
    );
    assert!(
        section.tangency().is_some(),
        "FIXTURE: {what}'s crossings are decided tangencies"
    );
    let carried = section.carry(Some(SsiLane::marched()), band())?;
    let listed = section.counted().unwrap();
    assert_eq!(
        carried.components().len(),
        listed.len(),
        "{what}: one to one"
    );
    let mut ends = 0;
    let mut at_node: Vec<Option<Point3<f64>>> = vec![None; nodes];
    for (c, l) in carried.components().iter().zip(listed) {
        let (ComponentShape::Open { ends: got }, ComponentShape::Open { ends: want }) =
            (c.shape, l.shape)
        else {
            assert_eq!(c.shape, l.shape, "{what}: the listed shape");
            continue;
        };
        let (g, w) = (got.nodes.both(), want.nodes.both());
        assert!(
            g == w || g == [w[1], w[0]],
            "{what}: the carried arc ends at {g:?}, the listed one at {w:?}"
        );
        let (t0, t1) = c.span();
        for k in 0..=64 {
            let x = c.carrier().eval(t0 + (t1 - t0) * f64::from(k) / 64.0);
            for s in [a, b] {
                let r = geom_brep::implicit_residual(s, x);
                assert!(
                    r.abs() <= band().zero(),
                    "{what}: {x:?} stands {r:e} off {s:?}"
                );
            }
        }
        let middle = c.carrier().eval(0.5 * (t0 + t1));
        for (k, (end, t)) in g.into_iter().zip([t0, t1]).enumerate() {
            let Some(end) = end else { continue };
            ends += 1;
            let node = &section.nodes()[end.node];
            let at = c.carrier().eval(t);
            assert!(
                (at - node.point).norm() <= 1e-6,
                "{what}: the carrier's end {k} stands {:e} from its node's listed point",
                (at - node.point).norm()
            );
            match at_node[end.node] {
                None => at_node[end.node] = Some(at),
                Some(first) => assert!(
                    (at - first).norm() <= 1e-12,
                    "{what}: two ends at node {} stand {:e} apart",
                    end.node,
                    (at - first).norm()
                ),
            }
            let sense = if k == 0 { 1.0 } else { -1.0 };
            let tangent = c.carrier().ders1(t).1 * sense;
            let ray = node.ray(end.line, end.sense);
            assert!(
                tangent.dot(ray) / tangent.norm() > 0.99,
                "{what}: end {k} leaves its node along {tangent:?}, not its ray {ray:?}"
            );
            let Some(ssi::SsiCertificate {
                tube: ssi::SsiTube::Spatial { nodes: cubes, .. },
                ..
            }) = c.certificate().and_then(|cert| cert.limbs())
            else {
                panic!("{what}: a marched arc's spatial tube");
            };
            let half = cubes[k].unwrap_or_else(|| panic!("{what}: end {k} is a node end"));
            let reach = (middle - at)
                .to_array()
                .iter()
                .fold(0.0_f64, |m, d| m.max(d.abs()));
            assert!(
                half > 0.0 && half <= widest && half < reach,
                "{what}: the cube about end {k}, of half-width {half:e}, is no wider than \
                 {widest:e} and stops short of the arc's middle, {reach:e} off"
            );
        }
    }
    Ok((carried, ends))
}

/// [`crossings_carried`], carried.
fn carried_to_the_crossings(
    what: &str,
    pair: (&Surface<f64>, &Surface<f64>),
    nodes: usize,
) -> (CarriedSection<f64>, usize) {
    crossings_carried(what, pair, nodes)
        .unwrap_or_else(|e| panic!("{what}: the carry refused: {e:?}"))
}

/// The unit cone's point `(0, ½, ½)`, where every crossing row's partner
/// is tangent to it: the inward unit normal `n` there, toward the
/// cone's axis, and the generator's direction `g` through it.
fn crossing_point() -> (Point3<f64>, Vec3<f64>, Vec3<f64>) {
    (
        p(0.0, 0.5, 0.5),
        Vec3::new(0.0, -1.0, 1.0).normalize(),
        Vec3::new(0.0, 1.0, 1.0).normalize(),
    )
}

/// The rod of radius `r` tangent to the unit cone at
/// [`crossing_point`] from inside, its axis at `θ` from `x` toward the
/// generator: the cone's relative form there is
/// `√2·x² − (1/r)·u²`, `u` square to the rod's axis in the tangent
/// plane, indefinite for every `θ` short of a right angle (the
/// determinant `−√2·cos²θ/r`), so the two surfaces cross there, their
/// lines closing on the generator as `θ` nears it.
fn crossing_rod(theta: f64, r: f64) -> Surface<f64> {
    let (at, n, g) = crossing_point();
    let axis = Vec3::unit_x() * theta.cos() + g * theta.sin();
    cylinder(at + n * r, axis, r)
}

/// **A crossing is never refused for its pick of ruling**
/// (`RulingRead::TangencyRuling`). The closed form's two rulings meet in
/// two places, and a pair walked toward either is refused by an older
/// reading while the pick is still far from its band: a partner whose
/// ruling closes on the unit cone's (a rod, and a cone from 2 away), and
/// one whose apex closes on the crossing. Each refusal names one of those
/// readings ([`before_the_pick`]), each pair whose rulings have closed to
/// `1e-3` is refused, and each pair that builds has its node at the
/// crossing.
#[test]
fn a_pair_closing_on_one_ruling_is_refused_before_its_pick() {
    let (at, n, g) = crossing_point();
    let z = unit_cone();
    let across = |w: f64| g * w.cos() + Vec3::unit_x() * w.sin();
    let cone = |w: f64, beta: f64, from: f64| {
        let along = across(w);
        cone_about(at - along * from, along * beta.cos() + n * beta.sin(), beta)
    };
    let mut poses = Vec::new();
    for w in [0.9, 0.3, 0.15, 0.07, 1e-3, 1e-4, 1e-6, 1e-9, 0.0] {
        let closed = w <= 1e-3;
        let rod = cylinder(at + n * 0.2, across(w), 0.2);
        poses.push((format!("a rod at {w:e}"), rod, closed));
        poses.push((format!("a cone at {w:e}"), cone(w, 0.6, 2.0), closed));
    }
    for from in [1.0, 0.3, 0.1, 1e-3, 1e-4, 1e-6, 1e-9] {
        let near = cone(1.2, 0.2, from);
        poses.push((format!("an apex {from:e} away"), near, false));
    }
    let mut nodes = 0;
    for (what, partner, closed) in &poses {
        for (a, b) in [(&z, partner), (partner, &z)] {
            match read(a, b, region()) {
                Ok(SectionRead::Built(section)) => {
                    assert!(!closed, "{what}: built with its rulings closed");
                    for node in section.nodes() {
                        let off = (node.point - at).norm();
                        assert!(off < 1e-12, "{what}: its node is {off:e} off");
                        nodes += 1;
                    }
                }
                Ok(SectionRead::Elsewhere(_)) => {
                    assert!(!closed, "{what}: read elsewhere with its rulings closed");
                }
                Err(e) => assert!(before_the_pick(&e), "{what}: refused otherwise: {e:?}"),
            }
        }
    }
    assert!(nodes >= 8, "only {nodes} crossings were read");
}

/// Whether `e` is one of the readings asked before a crossing's ruling is
/// picked: the sweep's own, of the discriminant's double root and of where
/// the ball cuts a sheet, or its cap on the cells it parts the turn into;
/// and the pose's, of a partner's axis along a ruling, of either apex on
/// the other surface and of the cone's form there.
fn before_the_pick(e: &SectionError) -> bool {
    use geom_brep::{ConeDecision, RulingRead};
    let read = match e {
        SectionError::Spent(cap) => return cap.to_string().contains("cells of the ruling's turn"),
        SectionError::Escalated(why) => Some(why.predicate),
        SectionError::Pinched { predicate } => Some(*predicate),
        _ => None,
    };
    let before = [
        RulingRead::Tangency.erased(),
        RulingRead::Discriminant.erased(),
        RulingRead::Cut.erased(),
        RulingRead::CutStraddle.erased(),
        ConeDecision::GeneratorAlongAxis.erased(),
        ConeDecision::PartnerApexOnCone.erased(),
        ConeDecision::ApexOnPartner.erased(),
        ConeDecision::ApexForm.erased(),
    ];
    read.is_some_and(|read| before.contains(&read))
}

/// A rigid motion off the unit cone's frame: the axis turned to
/// `(1, 2, 3)` and the apex moved to `(0.3, −0.2, 0.1)`.
fn oblique(x: Point3<f64>) -> Point3<f64> {
    let o = p(0.3, -0.2, 0.1);
    o + turned(x - Point3::origin())
}

/// [`oblique`]'s rotation.
fn turned(v: Vec3<f64>) -> Vec3<f64> {
    let e3 = Vec3::new(1.0, 2.0, 3.0).normalize();
    let (e1, e2) = e3.orthonormal_basis();
    e1 * v.x + e2 * v.y + e3 * v.z
}

/// **Each order of a crossing pose carries its arcs to its crossings**
/// ([`carried_to_the_crossings`]): `nodes` crossings, each four arcs'
/// end, and `arcs` arcs.
fn carried_either_way(
    what: &str,
    (a, b): (&Surface<f64>, &Surface<f64>),
    nodes: usize,
    arcs: usize,
) {
    for (order, (a, b)) in [("", (a, b)), (", the partner first", (b, a))] {
        let what = format!("{what}{order}");
        let (carried, ends) = carried_to_the_crossings(&what, (a, b), nodes);
        assert!(
            ends >= 4 * nodes,
            "{what}: each crossing is four arcs' end, {ends} ends read"
        );
        assert_eq!(carried.components().len(), arcs, "{what}: the arcs");
    }
}

/// **A crossing tangency's arcs are carried to it** (C2's node end, C5):
/// the rod grazing the cone at `(0, ±½, ½)`, two crossings and four arcs
/// between them, in both orders ([`carried_either_way`]). A march that
/// ends no arc at a crossing's cube, a crossing read as a touch, a cube
/// the certificate does not claim, or an end that names another ray:
/// red. Before the
/// march ended an arc at a crossing, this and the rows below refused
/// `NoCarrier::ConeNode`.
#[test]
fn a_crossing_tangencys_arcs_are_carried_to_it() {
    // Pinned red since ONEROUND's PR 11605 gave the march's settle a target in
    // place: at the default ε an arc leaves its node off the node's ray, and at
    // the least ε the carry answers a desync on the ray an arc's end names
    // (`work/oneround/a-settles-new-target-moves-seven-geom-brep-slow-rows-since-pr-11605.md`).
    let eps = geom_core::Tol::witness().eps();
    test_utils::pinned_red::row(
        eps,
        &[geom_core::tolerance::DEFAULT_EPS],
        "a crossing tangencys arcs are carried to it",
        &["leaves its node along", "not its ray"],
        || {
            test_utils::pinned_red::row(
                eps,
                &[test_utils::least_eps()],
                "a crossing tangencys arcs are carried to it",
                &[
                    "the carry refused: Desync(\"a marched arc's end names another ray than its tube's last box's sector\")",
                ],
                a_crossing_tangencys_arcs_are_carried_to_it_row,
            );
        },
    );
}

/// The row [`a_crossing_tangencys_arcs_are_carried_to_it`] runs, under its pin.
fn a_crossing_tangencys_arcs_are_carried_to_it_row() {
    let graze = cylinder(p(0.0, 0.0, 1.0), Vec3::unit_x(), FRAC_1_SQRT_2);
    carried_either_way("the graze", (&unit_cone(), &graze), 2, 4);
}

/// **A crossing's two lobes are carried to it**: the rod of radius `½`
/// tangent at `(0, ½, ½)`, one crossing whose two lobes close either side
/// of it, in both orders ([`carried_either_way`]).
/// Pinned red at the least ε since PR 11605, the carry refused on a desync: `work/oneround/a-crossings-lobes-desync-at-the-least-eps-after-a-settle-reads-its-place.md`.
#[test]
fn a_crossings_lobes_are_carried_to_it() {
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[test_utils::least_eps()],
        "a_crossings_lobes_are_carried_to_it",
        &["the lobes: the carry refused", "Desync"],
        a_crossings_lobes_are_carried_to_it_row,
    );
}

fn a_crossings_lobes_are_carried_to_it_row() {
    carried_either_way("the lobes", (&unit_cone(), &crossing_rod(0.0, 0.5)), 1, 2);
}

/// **A crossing off the cone's frame is carried to it**: the lobes' pose
/// moved rigidly, its axis turned to `(1, 2, 3)` and its apex off the
/// origin, where no enclosure is exact, in both orders
/// ([`carried_either_way`]).
#[test]
fn a_moved_crossing_is_carried_to_it() {
    // Pinned red since ONEROUND's PR 11605 gave the march's settle a target in
    // place: at the default ε an arc leaves its node off the node's ray, and at
    // the least ε the carry answers a desync on the ray an arc's end names
    // (`work/oneround/a-settles-new-target-moves-seven-geom-brep-slow-rows-since-pr-11605.md`).
    let eps = geom_core::Tol::witness().eps();
    test_utils::pinned_red::row(
        eps,
        &[geom_core::tolerance::DEFAULT_EPS],
        "a moved crossing is carried to it",
        &["leaves its node along", "not its ray"],
        || {
            test_utils::pinned_red::row(
                eps,
                &[test_utils::least_eps()],
                "a moved crossing is carried to it",
                &[
                    "the carry refused: Desync(\"a marched arc's end names another ray than its tube's last box's sector\")",
                ],
                a_moved_crossing_is_carried_to_it_row,
            );
        },
    );
}

/// The row [`a_moved_crossing_is_carried_to_it`] runs, under its pin.
fn a_moved_crossing_is_carried_to_it_row() {
    let (at, n, _) = crossing_point();
    let cone = cone_about(oblique(Point3::origin()), turned(Vec3::unit_z()), FRAC_PI_4);
    let rod = cylinder(oblique(at + n * 0.5), turned(Vec3::unit_x()), 0.5);
    carried_either_way("the moved lobes", (&cone, &rod), 1, 2);
}

/// **A crossing whose lines close on the generator is carried to it**:
/// the rod at `60°` to `x` toward the generator, its relative form's
/// determinant a quarter of the lobes', in both orders
/// ([`carried_either_way`]), one crossing and three arcs: a lobe closed
/// at the crossing, and the other branch's two arcs from the crossing to
/// the region's cut, where the rod leaves the cone. At ε `1e-12` the
/// march's debug coverage check (`ruling::coverage`) reads the most cells
/// a tube box beside the crossing.
#[test]
fn a_crossing_near_the_generator_is_carried_to_it() {
    // Pinned red since ONEROUND's PR 11605 gave the march's settle a target in
    // place: at the default ε an arc leaves its node off the node's ray, and at
    // the least ε the carry answers a desync on the ray an arc's end names
    // (`work/oneround/a-settles-new-target-moves-seven-geom-brep-slow-rows-since-pr-11605.md`).
    let eps = geom_core::Tol::witness().eps();
    test_utils::pinned_red::row(
        eps,
        &[geom_core::tolerance::DEFAULT_EPS],
        "a crossing near the generator is carried to it",
        &["leaves its node along", "not its ray"],
        || {
            test_utils::pinned_red::row(
                eps,
                &[test_utils::least_eps()],
                "a crossing near the generator is carried to it",
                &[
                    "the carry refused: Desync(\"a marched arc's end names another ray than its tube's last box's sector\")",
                ],
                a_crossing_near_the_generator_is_carried_to_it_row,
            );
        },
    );
}

/// The row [`a_crossing_near_the_generator_is_carried_to_it`] runs, under its pin.
fn a_crossing_near_the_generator_is_carried_to_it_row() {
    carried_either_way(
        "the rod at 60°",
        (&unit_cone(), &crossing_rod(FRAC_PI_3, 0.5)),
        1,
        3,
    );
}

/// **A cone pair's crossing is carried to it**: a narrow cone, its apex
/// two metres back along `−x` and its axis tilted toward the unit cone's
/// inward normal by its own half-angle `0.2`, tangent to the unit cone
/// at `(0, ½, ½)` from inside along `x`, in both orders
/// ([`carried_either_way`]). At ε `1e-6` the sweep reads the crossing's
/// ceiling in the escalation band (`RulingRead::Tangency`, `1.3e-6` with the
/// unit cone first) and the section escalates before any march, typed;
/// the row
/// pins that refusal there
/// (`work/sectcone/a-narrow-cones-crossing-escalates-its-ruling-tangency-at-the-widest-band.md`).
/// Pinned red at the least ε since ONEROUND's PR 11605, the carry refused on a desync: `work/oneround/a-settles-new-target-moves-seven-geom-brep-slow-rows-since-pr-11605.md`.
#[test]
fn a_cone_pairs_crossing_is_carried_to_it() {
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[test_utils::least_eps()],
        "a_cone_pairs_crossing_is_carried_to_it",
        &["the narrow cone: the carry refused", "Desync"],
        a_cone_pairs_crossing_is_carried_to_it_row,
    );
}

fn a_cone_pairs_crossing_is_carried_to_it_row() {
    let (at, n, _) = crossing_point();
    let beta = 0.2_f64;
    let narrow = cone_about(
        at - Vec3::unit_x() * 2.0,
        Vec3::unit_x() * beta.cos() + n * beta.sin(),
        beta,
    );
    let z = unit_cone();
    if band().zero() > 1e-7 {
        for (a, b) in [(&z, &narrow), (&narrow, &z)] {
            let got = read(a, b, region());
            assert!(
                matches!(
                    &got,
                    Err(SectionError::Escalated(why)) if why.predicate == geom_brep::RulingRead::Tangency.erased()
                ),
                "the narrow cone at the widest band: {got:?}"
            );
        }
        return;
    }
    carried_either_way("the narrow cone", (&z, &narrow), 1, 2);
}

/// **A cone pair's crossing moved off the frames is carried to it**: the
/// narrow cone of [`a_cone_pairs_crossing_is_carried_to_it`] and the unit
/// cone, both turned by `0.7` about `(0.3, −0.7, 0.65)`, and both turned
/// by `1.3` about `(1, 1, 1)` and moved by `(0.2, 0.1, −0.3)`, in both
/// orders ([`carried_either_way`]). At ε `1e-6` the sweep reads the
/// crossing's ceiling in the escalation band, as unmoved, and escalates
/// `RulingRead::Tangency` before any march, typed
/// (`work/sectcone/a-narrow-cones-crossing-escalates-its-ruling-tangency-at-the-widest-band.md`);
/// at `1e-12` the row runs the first motion alone ([`at_the_finest`]).
#[test]
fn a_moved_cone_pairs_crossing_is_carried_to_it() {
    // Pinned red since ONEROUND's PR 11605 gave the march's settle a target in
    // place: at the default ε an arc leaves its node off the node's ray, and at
    // the least ε the carry answers a desync on the ray an arc's end names
    // (`work/oneround/a-settles-new-target-moves-seven-geom-brep-slow-rows-since-pr-11605.md`).
    let eps = geom_core::Tol::witness().eps();
    test_utils::pinned_red::row(
        eps,
        &[geom_core::tolerance::DEFAULT_EPS],
        "a moved cone pairs crossing is carried to it",
        &["leaves its node along", "not its ray"],
        || {
            test_utils::pinned_red::row(
                eps,
                &[test_utils::least_eps()],
                "a moved cone pairs crossing is carried to it",
                &[
                    "the carry refused: Desync(\"a marched arc's end names another ray than its tube's last box's sector\")",
                ],
                a_moved_cone_pairs_crossing_is_carried_to_it_row,
            );
        },
    );
}

/// The row [`a_moved_cone_pairs_crossing_is_carried_to_it`] runs, under its pin.
fn a_moved_cone_pairs_crossing_is_carried_to_it_row() {
    let (at, n, _) = crossing_point();
    let beta = 0.2_f64;
    let (apex, axis) = (
        at - Vec3::unit_x() * 2.0,
        Vec3::unit_x() * beta.cos() + n * beta.sin(),
    );
    let motions = [
        Motion::new([0.3, -0.7, 0.65], 0.7, [0.0; 3]),
        Motion::new([1.0, 1.0, 1.0], 1.3, [0.2, 0.1, -0.3]),
    ];
    for (i, m) in at_the_finest(&motions).iter().enumerate() {
        let z = cone_about(m.point(Point3::origin()), m.turn(Vec3::unit_z()), FRAC_PI_4);
        let narrow = cone_about(m.point(apex), m.turn(axis), beta);
        if band().zero() > 1e-7 {
            for (a, b) in [(&z, &narrow), (&narrow, &z)] {
                let got = read(a, b, region());
                assert!(
                    matches!(
                        &got,
                        Err(SectionError::Escalated(why)) if why.predicate == geom_brep::RulingRead::Tangency.erased()
                    ),
                    "the narrow cone under motion {i} at the widest band: {got:?}"
                );
            }
            continue;
        }
        carried_either_way(
            &format!("the narrow cone under motion {i}"),
            (&z, &narrow),
            1,
            2,
        );
    }
}

/// **A rigid motion**: the turn by `angle` about `axis` through the
/// origin, then the move `by`.
#[derive(Clone, Copy, Debug)]
struct Motion {
    axis: Vec3<f64>,
    angle: f64,
    by: Vec3<f64>,
}

impl Motion {
    fn new(axis: [f64; 3], angle: f64, by: [f64; 3]) -> Self {
        Self {
            axis: Vec3::new(axis[0], axis[1], axis[2]),
            angle,
            by: Vec3::new(by[0], by[1], by[2]),
        }
    }

    /// The turn of `v` (Rodrigues).
    fn turn(&self, v: Vec3<f64>) -> Vec3<f64> {
        let k = self.axis.normalize();
        let (s, c) = self.angle.sin_cos();
        v * c + k.cross(v) * s + k * (k.dot(v) * (1.0 - c))
    }

    fn point(&self, x: Point3<f64>) -> Point3<f64> {
        Point3::origin() + self.turn(x - Point3::origin()) + self.by
    }

    /// The unit cone and a rod of radius `r` about `origin` along `axis`,
    /// moved.
    fn pose(&self, (origin, axis, r): (Point3<f64>, Vec3<f64>, f64)) -> [Surface<f64>; 2] {
        [
            cone_about(
                self.point(Point3::origin()),
                self.turn(Vec3::unit_z()),
                FRAC_PI_4,
            ),
            cylinder(self.point(origin), self.turn(axis), r),
        ]
    }
}

/// **How a moved crossing pose ends**: `"carried"` to its crossings
/// ([`crossings_carried`], every check of it held, each crossing four
/// arcs' end), `"seed in node"` where a count's witness settled in a
/// node's guard, which the march refuses naming the node
/// (`SsiError::SeedInNode`, a lever), and otherwise the error read
/// whole, which no pinned outcome is: the carry's desync among it.
fn moved_outcome(what: &str, pair: (&Surface<f64>, &Surface<f64>), nodes: usize) -> String {
    match crossings_carried(what, pair, nodes) {
        Ok((_, ends)) => {
            assert!(ends >= 4 * nodes, "{what}: each crossing is four arcs' end");
            "carried".into()
        }
        Err(CarryError::Refused(CarryRefusal::March(SsiError::SeedInNode { node, .. })))
            if node < nodes =>
        {
            "seed in node".into()
        }
        Err(e) => format!("{what}: {e:?}"),
    }
}

/// The outcomes of `poses` against those `pinned` at the band in force,
/// in order, asserted whole so that one run reads every pose.
fn pin_moved(rows: &str, got: Vec<String>, pinned: &[&str]) {
    assert_eq!(
        got,
        pinned,
        "{rows} at ε {:e}: the outcomes read (left) against those pinned (right)",
        band().zero()
    );
}

/// **The motions a row runs at the band in force**: every one, but at
/// ε `1e-12` the first alone, where each moved pose marches for minutes
/// (the motion rows read `2 778`, `2 257` and `938` s whole on the hosted
/// probe, run 50225216657, every pose carried).
fn at_the_finest(motions: &[Motion]) -> &[Motion] {
    if band().zero() > 1e-10 {
        motions
    } else {
        &motions[..1]
    }
}

/// The graze's rod: along `x` about `(0, 0, 1)`, radius `1/√2`.
fn graze_rod() -> (Point3<f64>, Vec3<f64>, f64) {
    (p(0.0, 0.0, 1.0), Vec3::unit_x(), FRAC_1_SQRT_2)
}

/// The lobes' rod: tangent from inside at `(0, ½, ½)` along `x`, radius
/// `½`.
fn lobes_rod() -> (Point3<f64>, Vec3<f64>, f64) {
    let (at, n, _) = crossing_point();
    (at + n * 0.5, Vec3::unit_x(), 0.5)
}

/// **The graze moved rigidly ends carried or on a seed in a node's
/// guard, never on a desync, in both orders**: the turn by `0.7` about
/// `(0.3, −0.7, 0.65)`, and the same with the move `(0.4, −0.3, 0.2)`.
/// A count's witness there stands `4.6·10⁻³` from a crossing at ε `1e-9`,
/// outside the march's own cube and inside the certificate's widest, so
/// a march that let it seed would hand the carry a witness on every arc
/// ending at the node (`CarryError::Desync`, a fault). At ε `1e-6` and
/// `1e-9` every run refuses its seed (`SeedInNode`, a lever: a tighter
/// band narrows the guard); at `1e-12` every run is carried, and the row
/// runs the first motion alone ([`at_the_finest`]).
/// Pinned red since ONEROUND's PR 11605 (`work/oneround/a-settles-new-target-moves-seven-geom-brep-slow-rows-since-pr-11605.md`):
/// at the least ε the carry is refused on a desync, and at the default ε an arc
/// leaves its node off the node's ray, its witness standing clear of the guard.
/// The arcs stand within 2e-11 of both surfaces, and off the exact curve by three
/// ε at most, within 1e-7 of a node.
#[test]
fn a_turned_graze_carries_or_refuses_its_seed_in_a_node() {
    let eps = Tol::witness().eps();
    test_utils::pinned_red::row(
        eps,
        &[geom_core::tolerance::DEFAULT_EPS],
        "a_turned_graze_carries_or_refuses_its_seed_in_a_node",
        &["leaves its node along", "not its ray"],
        || {
            test_utils::pinned_red::row(
                eps,
                &[test_utils::least_eps()],
                "a_turned_graze_carries_or_refuses_its_seed_in_a_node",
                &[
                    "the graze under motion 0: Desync",
                    "a marched arc's end names another ray",
                ],
                a_turned_graze_carries_or_refuses_its_seed_in_a_node_row,
            );
        },
    );
}

fn a_turned_graze_carries_or_refuses_its_seed_in_a_node_row() {
    let motions = [
        Motion::new([0.3, -0.7, 0.65], 0.7, [0.0; 3]),
        Motion::new([0.3, -0.7, 0.65], 0.7, [0.4, -0.3, 0.2]),
    ];
    let mut got = Vec::new();
    for (i, m) in at_the_finest(&motions).iter().enumerate() {
        let [k, rod] = m.pose(graze_rod());
        for (order, pair) in [("", (&k, &rod)), (", the rod first", (&rod, &k))] {
            got.push(moved_outcome(
                &format!("the graze under motion {i}{order}"),
                pair,
                2,
            ));
        }
    }
    let pinned: &[&str] = if band().zero() > 1e-10 {
        &["seed in node"; 4]
    } else {
        &["carried"; 2]
    };
    pin_moved("the turned graze", got, pinned);
}

/// **Generic motions of the graze and the lobes end carried or on a seed
/// in a node's guard, never on a desync, in both orders**: turns about
/// axes off every frame plane, with and without a move. At ε `1e-6` the
/// graze under the first three motions refuses its seed in a node, in
/// both orders, and the rest carry; at `1e-9` and `1e-12` every run is
/// carried, and at `1e-12` the row runs the first motion alone
/// ([`at_the_finest`]).
#[test]
fn moved_grazes_and_lobes_carry_or_refuse_their_seeds_in_a_node() {
    // Pinned red since ONEROUND's PR 11605 gave the march's settle a target in
    // place: at the default ε an arc leaves its node off the node's ray, and at
    // the least ε the carry answers a desync on the ray an arc's end names
    // (`work/oneround/a-settles-new-target-moves-seven-geom-brep-slow-rows-since-pr-11605.md`).
    let eps = geom_core::Tol::witness().eps();
    test_utils::pinned_red::row(
        eps,
        &[geom_core::tolerance::DEFAULT_EPS],
        "moved grazes and lobes carry or refuse their seeds in a node",
        &["leaves its node along", "not its ray"],
        || {
            test_utils::pinned_red::row(
                eps,
                &[test_utils::least_eps()],
                "moved grazes and lobes carry or refuse their seeds in a node",
                &[
                    "the moved grazes and lobes at ε 1.37e-12: the outcomes read",
                    "names another ray than its tube's last box's sector",
                ],
                moved_grazes_and_lobes_carry_or_refuse_their_seeds_in_a_node_row,
            );
        },
    );
}

/// The row [`moved_grazes_and_lobes_carry_or_refuse_their_seeds_in_a_node`] runs, under its pin.
fn moved_grazes_and_lobes_carry_or_refuse_their_seeds_in_a_node_row() {
    let motions = [
        Motion::new([-2.0, 1.0, 0.5], 0.9, [0.0; 3]),
        Motion::new([1.0, 1.0, 1.0], 1.3, [0.2, 0.1, -0.3]),
        Motion::new([0.2, -1.0, 0.4], 2.4, [-0.3, 0.5, 0.1]),
        Motion::new([1.0, 0.3, -0.8], 0.45, [0.0; 3]),
    ];
    let mut got = Vec::new();
    for (i, m) in at_the_finest(&motions).iter().enumerate() {
        for (what, rod, nodes) in [("graze", graze_rod(), 2), ("lobes", lobes_rod(), 1)] {
            let [k, rod] = m.pose(rod);
            for (order, pair) in [("", (&k, &rod)), (", the rod first", (&rod, &k))] {
                got.push(moved_outcome(
                    &format!("the {what} under motion {i}{order}"),
                    pair,
                    nodes,
                ));
            }
        }
    }
    // Per motion: the graze in both orders, then the lobes.
    const C: &str = "carried";
    const S: &str = "seed in node";
    let pinned: &[&str] = if band().zero() > 1e-7 {
        &[S, S, C, C, S, S, C, C, S, S, C, C, C, C, C, C]
    } else if band().zero() > 1e-10 {
        &[C; 16]
    } else {
        &[C; 4]
    };
    pin_moved("the moved grazes and lobes", got, pinned);
}

// -------------------------------------------------------------------
// Cone × sphere
// -------------------------------------------------------------------

/// **A ball biting the cone's side cuts one null loop**: the ball of
/// radius `0.5` about `(1, 0, 1.5)`, `0.35` inside the upper nappe's
/// meridian line and `1.77` from the other, its apex `1.8` off. A pose
/// that reads the near line's distance as a tangency, or a sweep reading
/// the two branch points as anything but one arc: red.
#[test]
fn a_ball_biting_the_side_cuts_one_null_loop() {
    let ball = sphere(p(1.0, 0.0, 1.5), 0.5);
    let (shapes, section) = checked(&unit_cone(), &ball, region(), 0.02);
    assert_eq!(
        shapes,
        Shapes {
            loops: 1,
            ..Shapes::default()
        }
    );
    assert!(general(&section), "the loop is the march's");
    assert!(section.decided().is_empty(), "nothing decided Zero");
    assert!(matches!(section.pose(), PairPose::ConeSphere(_)));
    assert_eq!(section.counted().unwrap()[0].winds, [false, false]);
}

/// **A ball about the apex cuts one loop round each nappe**: the ball of
/// radius `1` about `(0.3, 0, 0.2)`, off the axis, so every ruling meets
/// it on each side of the apex. A sweep reading one sheet, or both on
/// one nappe: red.
#[test]
fn a_ball_about_the_apex_cuts_one_loop_round_each_nappe() {
    let ball = sphere(p(0.3, 0.0, 0.2), 1.0);
    let (shapes, section) = checked(&unit_cone(), &ball, region(), 0.05);
    assert_eq!(
        shapes,
        Shapes {
            loops: 2,
            ..Shapes::default()
        }
    );
    let mut nappes: Vec<bool> = section
        .counted()
        .unwrap()
        .iter()
        .map(|c| {
            assert!(c.winds[0], "each loop winds about the cone");
            c.witness.unwrap().z > 0.0
        })
        .collect();
    nappes.sort_unstable();
    assert_eq!(nappes, [false, true], "one loop on each nappe");
}

/// **A ball clear of the cone has no section**: radius `0.5` about
/// `(3, 0, 0)`, `2.1` from both lines of its meridian plane.
#[test]
fn a_ball_clear_of_the_cone_has_no_section() {
    let (shapes, section) = checked(&unit_cone(), &sphere(p(3.0, 0.0, 0.0), 0.5), region(), 0.05);
    assert_eq!(shapes, Shapes::default());
    assert!(section.decided().is_empty());
}

/// The point at slant `2` up the upper nappe's generator in `xz`, and the
/// cone's outward normal there.
fn generator_point() -> (Point3<f64>, Vec3<f64>) {
    let s = FRAC_1_SQRT_2;
    (p(2.0 * s, 0.0, 2.0 * s), Vec3::new(s, 0.0, -s))
}

/// **A ball tangent where it also crosses the double cone refuses**, and
/// each side of the tangency reads as the trace has it. Two poses on the
/// unit cone, each decided `Zero` on one line of its centre's meridian
/// plane while the other line is nearer than `R`:
///
/// - a touch beside a loop on the other nappe: centre `(2, 0, −1)`,
///   `R = 3/√2`, touching the upper nappe at `(½, 0, ½)` from outside
///   while crossing the lower one;
/// - the far line: centre `(½, 0, 2)`, `R = 2.5/√2`, `Zero` on the line
///   the centre stands farther from, the near one crossing.
///
/// Neither is one isolated point, so the value refuses by the tangency's
/// own predicate rather than list one. At `R ∓ 0.1` the pose is transverse and its section
/// agrees with the trace (`checked`): one loop and two for the touch, and
/// whatever the trace finds for the far line. A pose that lists the touch
/// alone, or drops a component either side: red.
#[test]
fn a_ball_tangent_beside_a_crossing_refuses_by_its_tangency() {
    let s = FRAC_1_SQRT_2;
    for (what, centre, r, loops) in [
        (
            "the touch beside a loop",
            p(2.0, 0.0, -1.0),
            3.0 * s,
            Some([1, 2]),
        ),
        ("the far line", p(0.5, 0.0, 2.0), 2.5 * s, None),
    ] {
        let ball = sphere(centre, r);
        for (a, b) in [(&unit_cone(), &ball), (&ball, &unit_cone())] {
            assert!(
                matches!(
                    read(a, b, region()),
                    Err(SectionError::Pinched {
                        predicate
                    }) if predicate == geom_brep::ConeDecision::SphereTangency.erased()),
                "{what}: refused by its tangency, got {:?}",
                read(a, b, region()).map(|_| ())
            );
        }
        for (k, dr) in [-0.1, 0.1].into_iter().enumerate() {
            let (shapes, section) = checked(&unit_cone(), &sphere(centre, r + dr), region(), 0.05);
            assert!(
                section.tangency().is_none() && shapes.points == 0 && shapes.noded == 0,
                "{what} at R {dr:+}: transverse, {shapes:?}"
            );
            if let Some(want) = loops {
                assert_eq!(shapes.loops, want[k], "{what} at R {dr:+}: its loops");
            }
        }
    }
}

/// **A ball touching both nappes lists both touches**: centre `(1, 0, 0)`,
/// `R = 1/√2`, the distance to both lines of its meridian plane, the
/// apex `1` off. The sphere stands nearest the double cone at both feet,
/// `(½, 0, ±½)`, so the section is those two points, each with its
/// decided tangency; at `R − 0.1` it is clear and at `R + 0.1` two
/// loops, as the trace has it. A pose keeping only the first `Zero`: red.
#[test]
fn a_ball_touching_both_nappes_lists_both_touches() {
    let r = FRAC_1_SQRT_2;
    let ball = sphere(p(1.0, 0.0, 0.0), r);
    for (a, b) in [(&unit_cone(), &ball), (&ball, &unit_cone())] {
        let section = built(a, b, region());
        let listed = section.counted().unwrap();
        assert_eq!(listed.len(), 2, "two touches: {listed:?}");
        let mut feet: Vec<Point3<f64>> = listed
            .iter()
            .map(|c| {
                assert_eq!(c.shape, ComponentShape::Point);
                assert!(matches!(
                    c.carrier,
                    ClassCarrier::Unminted(NoCarrier::Tangent)
                ));
                c.witness.unwrap()
            })
            .collect();
        feet.sort_by(|x, y| x.z.total_cmp(&y.z));
        for (got, want) in feet.iter().zip([p(0.5, 0.0, -0.5), p(0.5, 0.0, 0.5)]) {
            assert!((*got - want).norm() < 1e-9, "a foot {got:?}, not {want:?}");
        }
        assert_eq!(section.decided().len(), 2, "each touch decided");
    }
    let (clear, _) = checked(
        &unit_cone(),
        &sphere(p(1.0, 0.0, 0.0), r - 0.1),
        region(),
        0.03,
    );
    assert_eq!(clear, Shapes::default(), "shrunk, the ball is clear");
    let (two, _) = checked(
        &unit_cone(),
        &sphere(p(1.0, 0.0, 0.0), r + 0.1),
        region(),
        0.03,
    );
    assert_eq!(
        two,
        Shapes {
            loops: 2,
            ..Shapes::default()
        },
        "grown, a loop round each foot"
    );
}

/// **Both lines `Zero` with the centre inside a nappe refuses**: a cone
/// opened to `cos α = 4·escalate` (inside its convention over the
/// region), the centre `(0.01, 0, 2)` inside its upper nappe and `R = 2`.
/// Both lines of the meridian plane stand `2 sin α ± 0.01 cos α` from the
/// centre, each within the band of `R`, but the far one is the most the
/// centre's distance from the double cone reaches, not the least: the
/// contact runs within the band round the whole turn, which no two points
/// describe. Red if the two `Zero`s are listed as two touches.
#[test]
fn both_lines_zero_inside_a_nappe_refuses() {
    let cos = 4.0 * band().escalate();
    let wide = cone_about(Point3::origin(), Vec3::unit_z(), cos.acos());
    let ball = sphere(p(0.01, 0.0, 2.0), 2.0);
    for (a, b) in [(&wide, &ball), (&ball, &wide)] {
        assert!(
            matches!(
                read(a, b, region()),
                Err(SectionError::Pinched {
                    predicate
                }) if predicate == geom_brep::ConeDecision::SphereTangency.erased()),
            "refused by its tangency: {:?}",
            read(a, b, region()).map(|_| ())
        );
    }
}

/// **A ball touching the generator is decided tangent in closed form**,
/// from outside and from inside the cone: its centre `0.4` along the
/// cone's normal from a generator point either way, the oracle's own
/// construction. Each is one point with no carrier, at that generator
/// point, decided on `geom_brep::ConeDecision::SphereTangency`; the same ball moved `0.02` farther out reads clear
/// and inward crosses. A pose that misses the closed form, or places
/// the touch off the generator: red.
#[test]
fn a_ball_touching_a_generator_is_decided_tangent() {
    let (x, n) = generator_point();
    for side in [1.0, -1.0] {
        let ball = sphere(x + n * (0.4 * side), 0.4);
        for (a, b) in [(&unit_cone(), &ball), (&ball, &unit_cone())] {
            let section = built(a, b, region());
            let tangency = section.tangency().expect("decided a tangency");
            assert_eq!(
                tangency.decision,
                SectionDecision::Tangency(geom_brep::ConeDecision::SphereTangency.erased())
            );
            let [point] = section.counted().unwrap() else {
                panic!("one point: {:?}", section.counted())
            };
            assert_eq!(point.shape, ComponentShape::Point);
            assert!(matches!(
                point.carrier,
                ClassCarrier::Unminted(NoCarrier::Tangent)
            ));
            assert!(
                (point.witness.unwrap() - x).norm() < 1e-9,
                "the touch is the generator point: {:?}",
                point.witness
            );
        }
        let off = sphere(x + n * (0.42 * side), 0.4);
        assert!(
            built(&unit_cone(), &off, region()).decided().is_empty(),
            "moved off, the ball is clear"
        );
        let into = sphere(x + n * (0.3 * side), 0.4);
        let (shapes, _) = checked(&unit_cone(), &into, region(), 0.02);
        assert_eq!(shapes.loops, 1, "moved in, the ball crosses: {shapes:?}");
    }
}

/// **A ball through the apex, the cone's form indefinite on its tangent
/// plane, is a node at the apex**: radius `0.5` about `(0.5, 0, 0)`,
/// tangent plane `x = 0` there, which holds the rulings `y = ±z`. Two
/// arcs, one per nappe, from the node to the node, one set; the apex is
/// recorded a coincidence, never a tangency. A pose reading the form
/// definite: red.
#[test]
fn a_ball_through_the_apex_crossing_it_is_a_node() {
    let ball = sphere(p(0.5, 0.0, 0.0), 0.5);
    let (shapes, section) = checked(&unit_cone(), &ball, region(), 0.02);
    assert_eq!(
        shapes,
        Shapes {
            noded: 2,
            sets: 1,
            ..Shapes::default()
        }
    );
    assert!(section.tangency().is_none());
    assert_eq!(
        section.coincidence().map(|(c, _)| c),
        Some(Coincident::ConeApex)
    );
    let [node] = section.nodes() else {
        panic!("one node: {:?}", section.nodes())
    };
    assert!((node.point - Point3::origin()).norm() < 1e-12);
    assert!(
        (node.normal + Vec3::unit_x()).norm() < 1e-12,
        "the ball's outward normal, −x"
    );
}

/// **A ball through the apex, its tangent plane there meeting the cone
/// at the apex alone, is an apex touch**: radius `0.5`, its centre `0.5`
/// from the apex `0.2` rad off the axis, so the plane's normal is inside
/// the cone's half-angle. The apex is an isolated point, and the ball
/// still crosses the upper nappe in one loop. A pose reading the form
/// indefinite: red.
#[test]
fn a_ball_through_the_apex_touching_it_is_an_apex_touch() {
    let tilt = 0.2f64;
    let ball = sphere(p(0.5 * tilt.sin(), 0.0, 0.5 * tilt.cos()), 0.5);
    let (shapes, section) = checked(&unit_cone(), &ball, region(), 0.02);
    assert_eq!(
        shapes,
        Shapes {
            loops: 1,
            points: 1,
            ..Shapes::default()
        }
    );
    assert!(section.nodes().is_empty() && section.tangency().is_none());
    assert!(
        section
            .counted()
            .unwrap()
            .iter()
            .any(|c| matches!(c.carrier, ClassCarrier::Unminted(NoCarrier::ApexTouch)))
    );
}

/// **A ball on the cone's axis is read where it was read before**: the
/// coaxial circles, `cone_sphere_section`'s.
#[test]
fn a_ball_on_the_axis_is_read_elsewhere() {
    assert!(matches!(
        read(&unit_cone(), &sphere(p(0.0, 0.0, 1.5), 0.5), region()),
        Ok(SectionRead::Elsewhere(_))
    ));
}

// -------------------------------------------------------------------
// The carry
// -------------------------------------------------------------------

/// **`section` carried, every carrier on both surfaces**: the carry's
/// components one to one with the listed ones, of the same shapes, each
/// carrier's samples within `1e-7` of both operands, or within ε where
/// that is coarser, by their implicit residuals, and each listed witness on its own carried component.
fn carried_on_both(what: &str, section: &PairSection<f64>) -> CarriedSection<f64> {
    let (a, b) = section.pose().operands();
    let carried = section
        .carry(Some(SsiLane::marched()), band())
        .unwrap_or_else(|e| panic!("{what}: the carry refused: {e:?}"));
    let listed = section.counted().unwrap();
    assert_eq!(
        carried.components().len(),
        listed.len(),
        "{what}: one to one"
    );
    for (c, l) in carried.components().iter().zip(listed) {
        assert_eq!(c.shape, l.shape, "{what}: the listed shape");
        let (t0, t1) = c.span();
        for k in 0..=32 {
            let x = c.carrier().eval(t0 + (t1 - t0) * f64::from(k) / 32.0);
            for s in [a, b] {
                let r = geom_brep::implicit_residual(s, x);
                assert!(
                    r.abs() <= band().zero().max(1e-7),
                    "{what}: {x:?} stands {r:e} off {s:?}"
                );
            }
        }
        let w = l.witness.unwrap();
        let near = (0..=512)
            .map(|k| (c.carrier().eval(t0 + (t1 - t0) * f64::from(k) / 512.0) - w).norm())
            .fold(f64::INFINITY, f64::min);
        assert!(
            near < 0.02,
            "{what}: the witness {w:?} is {near} off its carrier"
        );
    }
    carried
}

/// **Each listed cut end meets its branch's end on the ball's sphere**,
/// read apart from the carry's match within the branch's pad
/// (`PairSection::carry`). Every component passed must be cut. With `K·ε`
/// the band's escalation edge and `cos` the cosine between the section's
/// tangent (`∇a × ∇b`, read at the cut end) and the sphere's normal:
///
/// - each march's end within the band's zero of the sphere;
/// - each cut end within `2·K·ε` of it. `ruling::Sweeper::settle` places
///   it within the edge plus its reading's width, which `settle` does not
///   bound: the `2·` is the measured case, not what `settle` enforces;
/// - each cut end within `(2·K·ε + zero) / cos + zero` of the march's
///   nearer end, along the section: the farthest apart two ends of one
///   crossing stand, each at its own radial bound, the last zero for the
///   march's states lying on the section to its Newton tolerance. The
///   bound holds no term of the cut end's own offset, so a cut end moved
///   along the section past it is red here whatever its radial offset.
///
/// A component the sweep left uncut, a march that ends off the sphere, or
/// a cut end past either bound: red. Two cut ends on one march's end are
/// the carry's to refuse (`PairSection::ended_by`), not this helper's.
/// The measurements are the settled item's
/// (`work/sectcone/the-cone-pair-rows-cut-end-bound-is-the-band-or-the-branchs-pad.md`).
fn cut_ends_meet_the_marchs_ends(
    what: &str,
    (a, b): (&Surface<f64>, &Surface<f64>),
    region: ExtentBall<f64>,
    carried: &CarriedSection<f64>,
    listed: &[geom_brep::SectionComponent<f64>],
) {
    for (c, l) in carried.components().iter().zip(listed) {
        cut_ends_meet_their_branchs_ends(what, (a, b), region, c, l);
    }
}

/// [`cut_ends_meet_the_marchs_ends`] for one listed component `l` and its
/// carried branch `c`.
fn cut_ends_meet_their_branchs_ends(
    what: &str,
    (a, b): (&Surface<f64>, &Surface<f64>),
    region: ExtentBall<f64>,
    c: &geom_brep::CarriedComponent<f64>,
    l: &geom_brep::SectionComponent<f64>,
) {
    let off = |x: Point3<f64>| (x - region.center()).norm() - region.radius();
    let placed = 2.0 * band().escalate();
    let ends = l
        .cut_ends
        .unwrap_or_else(|| panic!("{what}: a component listed uncut"));
    let (t0, t1) = c.span();
    let got = [c.carrier().eval(t0), c.carrier().eval(t1)];
    for g in got {
        assert!(
            off(g).abs() <= band().zero(),
            "{what}: the march ends at {g:?}, {:e} off the ball's sphere",
            off(g)
        );
    }
    for e in ends {
        assert!(
            off(e).abs() <= placed,
            "{what}: a cut end {e:?} {:e} off the ball's sphere",
            off(e)
        );
        let g = *got
            .iter()
            .min_by(|x, y| (**x - e).norm().total_cmp(&(**y - e).norm()))
            .unwrap();
        let tangent = geom_brep::implicit_gradient(a, e)
            .cross(geom_brep::implicit_gradient(b, e))
            .normalize();
        let cos = tangent.dot((e - region.center()).normalize()).abs();
        let gap = (g - e).norm();
        let bound = (placed + band().zero()) / cos + band().zero();
        assert!(
            gap <= bound,
            "{what}: a cut end {e:?} {gap:e} off the march's ends, over {bound:e} \
             (the ball's sphere met at a cosine of {cos})"
        );
    }
}

/// **A cone pair's general components are carried**, both ways round:
/// the ball's bite (one loop) and the two loops about the apex; the
/// narrow cone through the side (two loops); the rod's bite on the
/// oblique cylinder (one loop) and the region across it (two arcs, each
/// cut end its branch's end, [`cut_ends_meet_the_marchs_ends`]). A
/// march that does not find the counted components, finds one twice,
/// or traces off either surface, or a loop listed cut or an arc listed
/// uncut: red.
#[test]
fn a_cone_pairs_components_are_carried_on_both_surfaces() {
    let narrow = cone_about(p(-5.0, 0.0, 2.0), Vec3::unit_x(), 0.2);
    let bite = cylinder(p(0.0, 1.3, 1.0), Vec3::unit_x(), 0.4);
    /// What, the partner, the region, the count, and whether its
    /// components are cut.
    type Row = (&'static str, Surface<f64>, ExtentBall<f64>, usize, bool);
    let rows: [Row; 5] = [
        (
            "the ball's bite",
            sphere(p(1.0, 0.0, 1.5), 0.5),
            region(),
            1,
            false,
        ),
        (
            "the ball about the apex",
            sphere(p(0.3, 0.0, 0.2), 1.0),
            region(),
            2,
            false,
        ),
        (
            "the narrow cone",
            narrow,
            ExtentBall::fixture(Point3::origin(), 8.0),
            2,
            false,
        ),
        ("the rod's bite", bite.clone(), region(), 1, false),
        (
            "the bite cut open",
            bite,
            ExtentBall::fixture(p(0.0, 1.3, 1.0), 0.6),
            2,
            true,
        ),
    ];
    for (what, partner, region, count, cut) in rows {
        for (a, b) in [(&unit_cone(), &partner), (&partner, &unit_cone())] {
            let section = built(a, b, region);
            let listed = section.counted().unwrap();
            assert_eq!(listed.len(), count, "{what}: the count");
            let carried = carried_on_both(what, &section);
            if cut {
                cut_ends_meet_the_marchs_ends(what, (a, b), region, &carried, listed);
            } else {
                assert!(
                    listed.iter().all(|l| l.cut_ends.is_none()),
                    "{what}: a loop listed cut"
                );
            }
        }
    }
}

/// **A listed cut end meets its march's end where the ball cuts the
/// section obliquely**, both ways round ([`cut_ends_meet_the_marchs_ends`]):
/// the rod's bite on the oblique cylinder over balls that cut its two
/// arcs off the bite cut open's frame, and the bite cut open moved
/// rigidly. The balls about `(0.15, 1.2, 1.1)` and `(0, 1.3, 1)` stand
/// just inside a farthest point of a sheet from their centre (`0.688`
/// and `0.883`), so the sphere meets the arc there at a cosine of
/// `0.17` and `0.26` (read at every ε): there a radial offset stands
/// six and four times longer along the arc. Each pose lists two arcs,
/// each cut at both ends, at ε `1e-6`, `1e-9` and `1e-12`.
#[test]
fn a_listed_cut_end_meets_its_marchs_end_where_the_ball_cuts_obliquely() {
    let rod = (p(0.0, 1.3, 1.0), Vec3::unit_x(), 0.4);
    let mut poses = vec![
        (
            "the bite over the ball about (0.15, 1.2, 1.1)".to_owned(),
            [unit_cone(), cylinder(rod.0, rod.1, rod.2)],
            ExtentBall::fixture(p(0.15, 1.2, 1.1), 0.685),
        ),
        (
            "the bite over the ball about the rod's axis".to_owned(),
            [unit_cone(), cylinder(rod.0, rod.1, rod.2)],
            ExtentBall::fixture(p(0.0, 1.3, 1.0), 0.875),
        ),
    ];
    for (i, m) in [
        Motion::new([1.0, 1.0, 1.0], 1.3, [0.2, 0.1, -0.3]),
        Motion::new([0.2, -1.0, 0.4], 2.4, [-0.3, 0.5, 0.1]),
    ]
    .iter()
    .enumerate()
    {
        poses.push((
            format!("the bite cut open under motion {i}"),
            m.pose(rod),
            ExtentBall::fixture(m.point(p(0.0, 1.3, 1.0)), 0.6),
        ));
    }
    for (what, [k, rod], region) in &poses {
        for (order, (a, b)) in [("", (k, rod)), (", the rod first", (rod, k))] {
            let what = format!("{what}{order}");
            let section = built(a, b, *region);
            let listed = section.counted().unwrap();
            assert_eq!(listed.len(), 2, "{what}: the count");
            let carried = carried_on_both(&what, &section);
            cut_ends_meet_the_marchs_ends(&what, (a, b), *region, &carried, listed);
        }
    }
}

/// **How a pose by a grazing crossing ends**, read whole: `"carried"`
/// where the carry answers and every check of it holds
/// ([`carried_on_both`], and each cut component's cut ends within
/// [`cut_ends_meet_the_marchs_ends`]'s bound of its own branch's ends,
/// so a cut end read on the arc across the stretch outside the ball,
/// `0.025` m and more away, is red there); `"read in band"` where the
/// section's read escalates, `"cut ends on two arcs"` where the carry
/// refuses naming them (`CutEndsOnTwoArcs`); and otherwise the error read
/// whole, which no pinned outcome is: a desync among it. A carried pose
/// says how many cut ends lie on another arc, and how many arcs have both
/// theirs on one other arc, as the carry reads a point on an arc: the
/// ties it met ([`graze_ties`]).
fn graze_outcome(
    what: &str,
    (a, b): (&Surface<f64>, &Surface<f64>),
    region: ExtentBall<f64>,
) -> String {
    let section = match read(a, b, region) {
        Ok(SectionRead::Built(section)) => section,
        Err(SectionError::Escalated(source)) => {
            let reading = format!("{:?}", source.reading());
            return if reading.contains("RulingRead::Cut") {
                "the sweep's cut in band".into()
            } else {
                format!("{what}: {reading}")
            };
        }
        other => return format!("{what}: {other:?}"),
    };
    let listed = section.counted().unwrap();
    match section.carry(Some(SsiLane::marched()), band()) {
        Ok(_) => {
            let carried = carried_on_both(what, &section);
            for (c, l) in carried.components().iter().zip(listed) {
                if l.cut_ends.is_some() {
                    cut_ends_meet_their_branchs_ends(what, (a, b), region, c, l);
                }
            }
            for limbs in carried
                .components()
                .iter()
                .filter_map(|c| c.certificate().and_then(|held| held.limbs()))
            {
                assert!(
                    limbs.hull_sup <= band().zero(),
                    "{what}: certified within ε of both surfaces, {limbs:?}"
                );
            }
            let n = carried.components().len();
            match graze_ties(&carried, listed) {
                (0, _) => format!("{n} carried"),
                (ends, 0) => format!("{n} carried, {ends} cut ends by another arc"),
                (ends, both) => {
                    format!("{n} carried, {ends} cut ends by another arc, {both} arcs at both")
                }
            }
        }
        Err(CarryError::Refused(CarryRefusal::CutEndsOnTwoArcs { .. })) => {
            "cut ends on two arcs".into()
        }
        Err(e) => format!("{what}: {e:?}"),
    }
}

/// **The ties the carry met**, read as it reads them
/// ([`geom_brep::CarriedComponent::holds`]: within a branch's pad and in
/// its pieces, on the marched branches alone): how many cut ends
/// lie on another marched branch than their own, and how many cut
/// components have both their cut ends on one other, which only the
/// witness tells apart (`PairSection::ended_by`).
fn graze_ties(
    carried: &CarriedSection<f64>,
    listed: &[geom_brep::SectionComponent<f64>],
) -> (usize, usize) {
    let comps = carried.components();
    let marched: Vec<usize> = (0..listed.len())
        .filter(|&j| matches!(listed[j].carrier, ClassCarrier::General))
        .collect();
    let on = |j: usize, e: Point3<f64>| comps[j].holds(e, band()).unwrap();
    let (mut ends, mut both) = (0, 0);
    for (k, l) in listed.iter().enumerate() {
        let Some(cut) = l.cut_ends else { continue };
        let others = || marched.iter().copied().filter(move |&j| j != k);
        ends += cut.iter().filter(|&&e| others().any(|j| on(j, e))).count();
        both += usize::from(others().any(|j| cut.iter().all(|&e| on(j, e))));
    }
    (ends, both)
}

/// **A cut end by a grazing crossing is read on its own arc, or the
/// pose refuses typed, never desyncs**, both ways round: the ball cuts
/// the section just inside a farthest point of a loop from its centre,
/// so the loop leaves the ball over a short stretch and the two arcs
/// either side end within each other's pads (the item's pose: the
/// stretch's ends `0.025` m apart, the arcs' pads `0.049` m; the narrow
/// cone about its second loop, `0.026` m and `0.22` m; local, this box,
/// ε `1e-9`). The item's pose and its neighbours
/// (the rod's bite over balls about `(0, 1.3, 1)` of radius `0.86` to
/// `0.88288`, `0.8829` holding the loop whole), where both cut ends of
/// each arc lie on the other arc and the witness decides; the same bite
/// moved rigidly twice, and over a ball about `(0, 1.1, 1)`; the
/// bite about `(0.15, 1.2, 1.1)`, an
/// oblique rod and two cones (the narrow cone about each of its loops,
/// and a tilted cone), where one cut end of an arc is tied and the other
/// decides; and a ball's bite, whose section is read over the sphere's
/// own ball, which the region does not cut. Pinned per ε, read whole;
/// those carried are checked against both surfaces and each cut end
/// against its own branch's end ([`graze_outcome`]). Main desynced on
/// every tied pose (`a listed cut end lies on two of the march's
/// branches`).
#[test]
fn a_cut_end_by_a_grazing_crossing_is_read_on_its_own_arc() {
    let rod = (p(0.0, 1.3, 1.0), Vec3::unit_x(), 0.4);
    let bite = || cylinder(rod.0, rod.1, rod.2);
    let narrow = cone_about(p(-5.0, 0.0, 2.0), Vec3::unit_x(), 0.2);
    // The outcomes pinned at ε `1e-6`, `1e-9` and the least, the same in
    // both orders (local, this box, every pose both ways round). `ONE` and
    // `BOTH` count the ties the carry met ([`graze_ties`]).
    //
    // A pose carries the same arcs at every ε that the sweep reads it at: a
    // march ends where it crosses the sphere, which decides nothing in the
    // band. `CUT` is the sweep's own, before any march: at ε `1e-6` it cuts
    // the ruling's angle where the loop runs along the sphere, and no angle
    // that it may cut at stands the band's `1e-5` m off it, so what it reports
    // is that width. Over radius `0.8829` the loop lies whole inside, by less
    // than that.
    const CARRIED: &str = "2 carried";
    const WHOLE: &str = "1 carried";
    const ONE: &str = "2 carried, 2 cut ends by another arc";
    const BOTH: &str = "2 carried, 4 cut ends by another arc, 2 arcs at both";
    // The first loop whole, and the second's two arcs.
    const WHOLE_AND_ONE: &str = "3 carried, 2 cut ends by another arc";
    const CUT: &str = "the sweep's cut in band";
    /// What, the cone and its partner, the region, and the outcomes
    /// pinned.
    type Pose = (
        String,
        [Surface<f64>; 2],
        ExtentBall<f64>,
        [&'static str; 3],
    );
    let mut poses: Vec<Pose> = Vec::new();
    for (r, pinned) in [
        // At ε `1e-6` the radius-`0.86` bite is carried on the two arcs it
        // carries at `1e-9` and the least: their ends agree to 1.3e-10 m and
        // their lengths to 5e-9 m, and they stand at most 1.3e-8 m off either
        // surface.
        (0.86, [CARRIED, CARRIED, CARRIED]),
        (0.88, [CARRIED, CARRIED, CARRIED]),
        (0.8822, [BOTH, BOTH, BOTH]),
        (0.8825, [BOTH, BOTH, BOTH]),
        (0.88279, [BOTH, BOTH, BOTH]),
        (0.88288, [CUT, BOTH, BOTH]),
        (0.8829, [CUT, WHOLE, WHOLE]),
    ] {
        poses.push((
            format!("the bite over the ball of radius {r} about (0, 1.3, 1)"),
            [unit_cone(), bite()],
            ExtentBall::fixture(rod.0, r),
            pinned,
        ));
    }
    for (i, m) in [
        Motion::new([1.0, 1.0, 1.0], 1.3, [0.2, 0.1, -0.3]),
        Motion::new([0.2, -1.0, 0.4], 2.4, [-0.3, 0.5, 0.1]),
    ]
    .iter()
    .enumerate()
    {
        poses.push((
            format!("the bite over the ball of radius 0.88279 under motion {i}"),
            m.pose(rod),
            ExtentBall::fixture(m.point(rod.0), 0.88279),
            [BOTH, BOTH, BOTH],
        ));
    }
    for (what, partner, centre, r, pinned) in [
        (
            "the bite about (0, 1.1, 1)",
            bite(),
            p(0.0, 1.1, 1.0),
            0.8513,
            [BOTH, BOTH, BOTH],
        ),
        (
            "the bite about (0.15, 1.2, 1.1)",
            bite(),
            p(0.15, 1.2, 1.1),
            0.6871,
            [ONE, ONE, ONE],
        ),
        (
            "an oblique rod",
            cylinder(p(0.1, 1.25, 1.05), Vec3::new(1.0, 0.25, -0.15), 0.42),
            p(0.05, 1.2, 1.0),
            0.69579,
            [ONE, ONE, ONE],
        ),
        (
            "the narrow cone about its first loop",
            narrow.clone(),
            p(-1.80, 0.02, 1.88),
            0.85525,
            [CUT, ONE, ONE],
        ),
        (
            "the narrow cone over the ball reaching its second loop",
            narrow.clone(),
            p(-1.80, 0.02, 1.88),
            2.82647,
            [CUT, WHOLE_AND_ONE, WHOLE_AND_ONE],
        ),
        (
            "the narrow cone about its second loop",
            narrow,
            p(2.10, 0.03, 2.37),
            2.01345,
            [CUT, ONE, ONE],
        ),
        (
            "a tilted cone",
            cone_about(p(0.4, 1.6, 3.0), Vec3::new(0.2, -0.3, -1.0), 0.35),
            p(0.58, 0.72, 1.07),
            1.22082,
            [CUT, ONE, ONE],
        ),
        (
            "a ball's bite",
            sphere(p(1.0, 0.0, 1.5), 0.5),
            p(0.9, 0.1, 1.4),
            0.63753,
            [WHOLE, WHOLE, WHOLE],
        ),
    ] {
        poses.push((
            what.to_owned(),
            [unit_cone(), partner],
            ExtentBall::fixture(centre, r),
            pinned,
        ));
    }
    let at = if band().zero() > 1e-7 {
        0
    } else if band().zero() > 1e-10 {
        1
    } else {
        2
    };
    let (mut got, mut pinned) = (Vec::new(), Vec::new());
    for (what, [k, partner], region, outcomes) in &poses {
        for (order, pair) in [("", (k, partner)), (", the partner first", (partner, k))] {
            let what = format!("{what}{order}");
            got.push(format!("{what}: {}", graze_outcome(&what, pair, *region)));
            pinned.push(format!("{what}: {}", outcomes[at]));
        }
    }
    let pinned: Vec<&str> = pinned.iter().map(String::as_str).collect();
    pin_moved("the grazing poses", got, &pinned);
}

/// A rod of radius 0.5 and a cone whose apex stands on its wall, the region a
/// ball about one of three centres that reaches `past` beyond the apex (short
/// of it where negative): still, and moved rigidly twice.
fn apex_by_the_sphere(past: f64) -> Vec<(String, [Surface<f64>; 2], ExtentBall<f64>)> {
    let apex = p(0.5, 0.0, 0.0);
    let mut poses = Vec::new();
    for (i, m) in [
        Motion::new([1.0, 1.0, 1.0], 0.0, [0.0; 3]),
        Motion::new([1.0, 1.0, 1.0], 1.3, [0.2, 0.1, -0.3]),
        Motion::new([0.2, -1.0, 0.4], 2.4, [-0.3, 0.5, 0.1]),
    ]
    .iter()
    .enumerate()
    {
        for centre in [p(0.2, 0.3, 0.3), p(0.4, -0.3, 0.1), p(0.5, 0.05, -0.4)] {
            poses.push((
                format!("motion {i}, the ball about {centre:?} to {past:e} past the apex"),
                [
                    cone_about(m.point(apex), m.turn(Vec3::new(0.2, 1.0, 0.4)), 0.5),
                    cylinder(m.point(Point3::origin()), m.turn(Vec3::unit_z()), 0.5),
                ],
                ExtentBall::fixture(m.point(centre), (apex - centre).norm() + past),
            ));
        }
    }
    poses
}

/// **An apex that the region does not hold ends no branch**: a cone with its
/// apex on a rod, a little outside the region's ball. The arcs toward the apex
/// leave the ball before they reach it, and each ends at the sphere, also
/// where the cube that a march ends in about a node reaches into the ball.
///
/// Red where a step's chord is held against the cube before the sphere, and
/// where a march ends at an apex that the section does not list: a branch then
/// ends at a node that the section does not name. The two turned poses are red
/// also where the steps beside such an apex are not graded: no tube is then
/// decided about the arc's end.
#[test]
fn an_apex_past_the_regions_sphere_ends_no_branch() {
    let (at_1e_3, at_1e_4) = (apex_by_the_sphere(-1e-3), apex_by_the_sphere(-1e-4));
    // Still, each of the three balls; turned, in both orders.
    let mut poses: Vec<_> = at_1e_3[..3].iter().map(|pose| (pose, false)).collect();
    poses.extend([(&at_1e_3[7], false), (&at_1e_3[7], true)]);
    // At ε 1e-6 the certificate reads the cone's and the rod's tangency near
    // an end that stands nearer the apex than these, and does not decide it.
    if band().zero() < 1e-7 {
        poses.push((&at_1e_4[5], false));
    }
    for ((what, [cone, rod], region), rod_first) in poses {
        let (order, a, b) = if rod_first {
            (", the rod first", rod, cone)
        } else {
            ("", cone, rod)
        };
        let what = format!("{what}{order}");
        let Ok(SectionRead::Built(section)) = read(a, b, *region) else {
            panic!("{what}: it is read")
        };
        assert!(section.nodes().is_empty(), "{what}: no node is listed");
        let listed = section.counted().unwrap();
        let carried = carried_on_both(&what, &section);
        for (c, l) in carried.components().iter().zip(listed) {
            assert!(l.cut_ends.is_some(), "{what}: each arc is cut");
            cut_ends_meet_their_branchs_ends(&what, (a, b), *region, c, l);
        }
    }
}

/// **An apex within the band of the region's sphere is a node or a refusal
/// that names its reading**, and the march and the section never disagree on
/// which.
#[test]
fn an_apex_in_the_band_of_the_regions_sphere_desyncs_nowhere() {
    for widths in [-30.0, -3.0, 0.0, 3.0, 30.0] {
        for (what, [cone, rod], region) in apex_by_the_sphere(widths * band().zero()) {
            for (order, a, b) in [("", &cone, &rod), (", the rod first", &rod, &cone)] {
                let Ok(SectionRead::Built(section)) = read(a, b, region) else {
                    continue;
                };
                if let Err(CarryError::Desync(why)) =
                    section.carry(Some(SsiLane::marched()), band())
                {
                    panic!("{what}{order}: {why}");
                }
            }
        }
    }
}

/// **The value decides at `Interval` as it does at `f64`**, on certified
/// enclosures: the bite's one loop (the two-sheet sweep), the outside
/// touch's point (the double root's ceiling), the apex touch's point and
/// loop (the divided sweep, the apex's definite form) and the apex
/// node's two arcs (its indefinite form and passes). A step of any of
/// those read only at `f64`, or poisoned at `Interval`: red.
#[test]
fn the_value_reads_at_interval_as_at_f64() {
    use geom_core::{Interval, Real as _};
    let lift = |s: &Surface<f64>| s.fixture_at(geom_core::lift::Stated(Interval::from_computed));
    let region = ExtentBall::fixture(
        Point3::origin().map(Interval::from_computed),
        Interval::from_computed(5.0),
    );
    let at = p(0.0, 1.0, 1.0);
    let normal = Vec3::new(0.0, 1.0, -1.0).normalize();
    let rows = [
        (
            "the bite",
            cylinder(p(0.0, 1.3, 1.0), Vec3::unit_x(), 0.4),
            vec![ComponentShape::Loop],
            0,
        ),
        (
            "the outside touch",
            cylinder(at + normal * 0.3, Vec3::unit_x(), 0.3),
            vec![ComponentShape::Point],
            0,
        ),
        (
            "the apex touch",
            cylinder(p(0.0, 0.0, 0.2), Vec3::unit_x(), 0.2),
            vec![ComponentShape::Point, ComponentShape::Loop],
            0,
        ),
        (
            "the apex node",
            cylinder(p(0.5, 0.0, 0.0), Vec3::unit_y(), 0.5),
            vec![],
            1,
        ),
    ];
    for (what, partner, shapes, nodes) in rows {
        let got = geom_brep::pair_section(
            &lift(&unit_cone()),
            &lift(&partner),
            Some(region),
            None::<geom_core::NoLane>,
            band(),
        );
        let Ok(SectionRead::Built(section)) = got else {
            panic!("{what} at Interval: {got:?}")
        };
        let listed = section.counted().unwrap();
        assert_eq!(section.nodes().len(), nodes, "{what}: its nodes");
        if nodes == 0 {
            let read: Vec<_> = listed.iter().map(|c| c.shape).collect();
            assert_eq!(read, shapes, "{what}: its shapes");
        } else {
            assert_eq!(listed.len(), 2, "{what}: two arcs");
            assert_eq!(section.node_sets().len(), 1, "{what}: one set");
        }
    }
}

/// **A carried loop winds as the classification claims it does**, about
/// both carriers: the fat steep wall about the apex and a cone up the axis
/// moved off it and leaned, each swept loop claiming `[true, true]`, and
/// the narrow cone through the side, whose loops claim the partner alone,
/// carried both ways round. The carry matches each branch to its listed
/// loop by its witness and desyncs where the march's winding, read over
/// its tube about each operand's axis, misses a claim
/// (`PairSection::matched`). Each carried loop's winding agrees with its
/// claim on both carriers. Red if the carry's winding misreads a cone
/// loop (a desync), or the claim overstates it.
#[test]
fn a_carried_loop_winds_as_its_claim_on_both_carriers() {
    let rows = [
        (
            "the fat steep wall",
            cylinder(
                p(0.1, 0.0, 0.0),
                Vec3::new(0.3f64.sin(), 0.0, 0.3f64.cos()),
                1.0,
            ),
            region(),
            [true, true],
        ),
        (
            "a cone up the axis, moved off it and leaned",
            moved_up_the_axis(),
            region(),
            [true, true],
        ),
        (
            "the narrow cone through the side",
            cone_about(p(-5.0, 0.0, 2.0), Vec3::unit_x(), 0.2),
            ExtentBall::fixture(Point3::origin(), 8.0),
            [false, true],
        ),
    ];
    for (what, partner, region, claim) in rows {
        for (a, b, want) in [
            (&unit_cone(), &partner, claim),
            (&partner, &unit_cone(), [claim[1], claim[0]]),
        ] {
            let section = built(a, b, region);
            for l in section.counted().unwrap() {
                assert_eq!(l.winds, want, "{what}: the listed claim");
            }
            let carried = carried_on_both(what, &section);
            for c in carried.components() {
                assert_eq!(c.winds, want, "{what}: the carried loop winds as claimed");
            }
        }
    }
}

/// **An arc of a crossing stands within ε of the section right up to its
/// node**: a rod touching a cone from inside, at two poses, at ε 1e-9. The march
/// doubles its step out of the node and then takes one twenty times as long.
/// Each point is read against where the two walls' tangent planes at it meet,
/// past the 30 ε beside the node, where the walls name no such place.
///
/// Mutant: the cubic through the march's samples knotted at averages of their
/// parameters (`dense` in `ssi::fit`), which stands 55 ε off beside the long
/// step; and all but the first of the gaps by which an arc leaves its node
/// measured (`graded_out` in `ssi::refine`), which refuses the first pose as a
/// desync.
#[test]
fn a_crossings_arcs_stand_within_eps_of_the_section() {
    let eps = 1e-9;
    let band = Band::linear_at(Tol::witness(), eps).unwrap();
    let apex = p(0.0, 2.0, 0.0);
    for (half, r, turn, down, reach) in [
        (
            0.999_666_324_573_271_1f64,
            0.440_107_241_306_089_8f64,
            0.0f64,
            0.799_470_427_202_638_1f64,
            0.72,
        ),
        (
            0.684_647_277_059_059_6,
            0.479_292_247_704_982_35,
            0.500_174_792_793_872_6,
            1.190_479_493_105_160_3,
            1.07,
        ),
    ] {
        let along = Vec3::new(half.sin(), -half.cos(), 0.0);
        let normal = Vec3::new(half.cos(), half.sin(), 0.0);
        let node = apex + along * (down / half.cos());
        let axis = Vec3::unit_z() * turn.cos() + along * turn.sin();
        let foot = node - normal * r;
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(apex, -Vec3::unit_y(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(half),
        ));
        let rod = Surface::Cylinder {
            frame: geom::Frame::new(foot, axis, normal),
            radius: geom::Radius::fixture(r, Tol::witness()),
        };
        let off = |q: Point3<f64>| {
            let (v, w) = (q - apex, q - foot);
            let round = Vec3::new(v.x, 0.0, v.z);
            let out = w - axis * w.dot(axis);
            let f = round.norm() * half.cos() + v.y * half.sin();
            let g = out.norm() - r;
            let m = round.normalize() * half.cos() + Vec3::unit_y() * half.sin();
            let n = out.normalize();
            let k = m.cross(n);
            ((n.cross(k) * f + k.cross(m) * g) / k.dot(k)).norm()
        };
        let region = ExtentBall::fixture(node, reach);
        let what = format!("half-angle {half}");
        let read =
            geom_brep::pair_section(&cone, &rod, Some(region), None::<geom_core::NoLane>, band);
        let Ok(SectionRead::Built(section)) = read else {
            panic!("{what}: {read:?}")
        };
        let carried = (section.carry(Some(SsiLane::marched()), band))
            .unwrap_or_else(|e| panic!("{what}: the carry refused: {e:?}"));
        assert_eq!(carried.components().len(), 4, "{what}: its arcs");
        for (i, c) in carried.components().iter().enumerate() {
            let (lo, hi) = c.span();
            // Evenly along the arc, and in even ratios into each end.
            let evenly = (0..=2000).map(|k| f64::from(k) / 2000.0);
            let into = (0..400).map(|k| 0.5 * 10f64.powf(-f64::from(k) / 80.0));
            let worst = (evenly.chain(into.clone()).chain(into.map(|t| 1.0 - t)))
                .map(|t| c.carrier().curve().eval(lo + (hi - lo) * t))
                .filter(|q| q.distance(node) > 30.0 * eps)
                .map(off)
                .fold(0.0, f64::max);
            assert!(
                worst < eps,
                "{what}: arc {i} stands {:.1} eps off",
                worst / eps
            );
        }
    }
}

/// **An arc of a crossing carries its node's ray in either order of the
/// pair**: the cone of half-angle `atan ½` and a rod of radius 0.2 along `z`,
/// tangent to it from inside at five distances down its side, at ε 1e-9. Beside
/// the node the walls are nearly tangent, and a state settled on both stands
/// off the arcs by its rounding over their sine: `6e-10` at `3e-8` from it.
///
/// Mutant: the gaps by which an arc leaves its node measured as any other
/// (`graded_out` in `ssi::refine` answering none). One arc's end tangent turns
/// off its ray, and the cone first at `2.002` down refuses as a desync.
#[test]
fn a_crossings_arcs_carry_their_nodes_rays_in_either_order() {
    let band = Band::linear_at(Tol::witness(), 1e-9).unwrap();
    let apex = p(0.0, 2.0, 0.0);
    // The frames' directions round the axes are the pose's own.
    let cone = Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(apex, -Vec3::unit_y(), Vec3::unit_x()),
        geom::ConeSlope::fixture_half_angle(0.5f64.atan()),
    ));
    let normal = Vec3::new(1.0, 0.5, 0.0).normalize();
    for down in [1.0, 1.7, 1.99, 1.999, 2.002] {
        let at = apex + Vec3::new(0.5 * down, -down, 0.0);
        let rod = Surface::Cylinder {
            frame: geom::Frame::new(at - normal * 0.2, Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(0.2, Tol::witness()),
        };
        for (order, a, b) in [
            ("the cone first", &cone, &rod),
            ("the rod first", &rod, &cone),
        ] {
            let what = format!("{down} down, {order}");
            let region = ExtentBall::fixture(p(0.5, 0.5, 0.0), 2.0);
            let read = geom_brep::pair_section(a, b, Some(region), None::<geom_core::NoLane>, band);
            let Ok(SectionRead::Built(section)) = read else {
                panic!("{what}: {read:?}")
            };
            assert_eq!(section.nodes().len(), 1, "{what}: its node");
            (section.carry(Some(SsiLane::marched()), band))
                .unwrap_or_else(|e| panic!("{what}: the carry refused: {e:?}"));
        }
    }
}
