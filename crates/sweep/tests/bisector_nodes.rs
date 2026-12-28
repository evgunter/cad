//! **The nodes, built**: two equal cylinders whose axes meet at an
//! angle `θ`, both long enough that each passes through the other, so
//! both nodes `p ± r·n̂` lie inside a face of each wall. Their section,
//! the two bisector-plane ellipses, crosses itself at both nodes, and
//! every boolean of the pair builds:
//!
//! - `∩`, the Steinmetz solid, `V = 16r³/(3 sin θ)`, each node one vertex
//!   where four faces alternate between the walls (valence 4);
//! - `∪`, `V_A + V_B − V∩`, each node one valence-4 vertex;
//! - `A∖B` and `B∖A`, `V_A − V∩` and `V_B − V∩`: two solids touching at
//!   both nodes, each with its own valence-2 vertex there.
//!
//! Each operand of those rows is turned about its own axis first, so
//! neither wall's seam passes a node; the pipe cross's rows leave the
//! seams where the extrusion puts them, through the nodes, and build
//! too, each seam adding its two pieces to its node. A rod capped at the
//! axes' meeting point has its rim through both nodes, and builds: the
//! tee, and two rods both capped there, whose caps cross in a line from
//! node to node. A mouth cut steeply builds (the rest of the class of a
//! rim through a node, `rim_star_nodes`); an edge along one of the
//! section's ellipses refuses typed; and a seam or a rim near a node
//! answers alike in either operand order. Rods and bores build in every pairing: two crossing bores, a
//! slanted bore whose difference is one solid pinched to itself, and a
//! rod against a bore, each in its row below. The last row turns the rod within a hair of the bore's
//! axis, where the walls are glued and no node is read: there the
//! answer must not follow the operand order.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use crate::common::germ_pair::{cyl, repose, repose_map, spin};
use crate::common::touch_union::only_curved_within_reach;
use geom_core::{Point3, Tol, Vec3};
use sweep::test_support::finished;
use topo::{Body, BooleanResult};

/// The seam turn about each operand's own axis.
const PHI: f64 = 0.4;
/// The walls' half-length: past every point of the intersection for the
/// angles below (`(1 + |cos θ|)/sin θ < 4`).
const H: f64 = 4.0;

/// `A` about `z`, and `B` about `(0, −sin θ, cos θ)`, each of radius `r`
/// and half-length [`H`], through the origin; their nodes are `±r·x̂`.
fn pair(theta: f64, r: f64) -> (Body<f64>, Body<f64>) {
    let a = spin(&cyl(r, H), Vec3::new(0.0, 0.0, 1.0), PHI);
    let b = spin(
        &spin(&cyl(r, H), Vec3::new(0.0, 0.0, 1.0), PHI),
        Vec3::new(1.0, 0.0, 0.0),
        theta,
    );
    (a, b)
}

/// One operation's result: its solids, the valence of each vertex
/// standing on each node, by node, its 3′ and the body.
struct Built {
    solids: usize,
    at_nodes: [Vec<usize>; 2],
    /// Tier 3′ on the result's own contact records.
    three_prime: Result<(), Vec<topo::ValidationError>>,
    body: topo::AtRestBody<f64>,
}

fn built(
    r: Result<BooleanResult<f64>, topo::BooleanError>,
    nodes: [Point3<f64>; 2],
    what: &str,
) -> Built {
    let Ok(BooleanResult::Body(out)) = r else {
        panic!("{what}: the node builds, got {r:?}");
    };
    let body = &out.body;
    let tol = Tol::witness();
    let valence = |v| body.half_edges().filter(|(_, h)| h.start == v).count();
    let at = |n: Point3<f64>| {
        body.vertex_points()
            .filter(|(_, p)| (*p - n).norm() < 1e-9)
            .map(|(v, _)| valence(v))
            .collect::<Vec<_>>()
    };
    Built {
        solids: body.solids().count(),
        at_nodes: [at(nodes[0]), at(nodes[1])],
        three_prime: topo::validate_pseudomanifold(body, out.contacts(), tol).map(|_| ()),
        body: body.clone(),
    }
}

/// Every operation of the pair at angle `theta`, both operand orders,
/// against the closed forms and the node's shape.
fn assert_family(
    a: &Body<f64>,
    b: &Body<f64>,
    (theta, r): (f64, f64),
    nodes: [Point3<f64>; 2],
    what: &str,
) {
    let tol = Tol::witness();
    let (a, b) = (finished("A", a.clone(), tol), finished("B", b.clone(), tol));
    let v_wall = 2.0 * PI * r * r * H;
    let cap = 16.0 * r.powi(3) / (3.0 * theta.sin());
    let close = |got: &Built, want: f64, op: &str| assert_volume(&got.body, want, op);
    for (first, second, order) in [(&a, &b, "A, B"), (&b, &a, "B, A")] {
        let cut = |op| format!("{what} ({order}), {op}");
        let i = built(topo::intersect(first, second, tol), nodes, &cut("∩"));
        close(&i, cap, &cut("∩"));
        let u = built(topo::union(first, second, tol), nodes, &cut("∪"));
        close(&u, 2.0 * v_wall - cap, &cut("∪"));
        for (got, op) in [(&i, "∩"), (&u, "∪")] {
            assert!(
                got.three_prime.is_ok(),
                "{}: tier 3′ on its own records: {:?}",
                cut(op),
                got.three_prime
            );
            assert_eq!(got.solids, 1, "{}: one solid", cut(op));
            assert_eq!(
                got.at_nodes,
                [vec![4], vec![4]],
                "{}: each node is one vertex of valence 4",
                cut(op)
            );
        }
        let d = built(topo::subtract(first, second, tol), nodes, &cut("∖"));
        close(&d, v_wall - cap, &cut("∖"));
        assert_eq!(d.solids, 2, "{}: two solids", cut("∖"));
        assert_eq!(
            d.at_nodes,
            [vec![2, 2], vec![2, 2]],
            "{}: each node is a valence-2 vertex of each solid",
            cut("∖")
        );
        // The two solids touch at the nodes along curved faces, which
        // the census's cross-solid backstop cannot read yet
        // (`work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`):
        // that refusal is admitted, and nothing else.
        assert!(
            d.three_prime
                .as_ref()
                .err()
                .is_some_and(|errs| only_curved_within_reach(&d.body, errs)),
            "{}: tier 3′ answers the census lane's frontier alone: {:?}",
            cut("∖"),
            d.three_prime
        );
    }
}

/// **The family at several angles**, each beside its re-posed twin.
#[test]
fn equal_cylinders_with_meeting_axes_build_every_operation_at_the_closed_forms() {
    for (deg, r) in [
        (90.0_f64, 1.0),
        (60.0, 1.0),
        (120.0, 1.0),
        (35.0, 1.0),
        (60.0, 0.5),
    ] {
        let theta = deg.to_radians();
        let (a, b) = pair(theta, r);
        let nodes = [Point3::new(r, 0.0, 0.0), Point3::new(-r, 0.0, 0.0)];
        assert_family(&a, &b, (theta, r), nodes, &format!("{deg}°, r = {r}"));
    }
}

/// **The same family re-posed**: the nodes move with the operands, and
/// nothing else changes.
#[test]
fn the_family_re_posed_builds_the_same() {
    let theta = 60.0_f64.to_radians();
    let (a, b) = pair(theta, 1.0);
    let (a, b) = (repose(&a), repose(&b));
    let place = repose_map();
    let nodes = [
        place.transform_point(Point3::new(1.0, 0.0, 0.0)),
        place.transform_point(Point3::new(-1.0, 0.0, 0.0)),
    ];
    assert_family(&a, &b, (theta, 1.0), nodes, "60°, re-posed");
}

/// A rod about `z` over `z ∈ [z0, z1]`, its seam turned [`PHI`].
fn rod(z0: f64, z1: f64) -> Body<f64> {
    use sweep::{ExtrudeSide, Extrusion, extrude};
    let tol = Tol::witness();
    let lp = profile::circle(geom_core::Point2::new(0.0, 0.0), 1.0, tol).unwrap();
    let plane = profile::SketchPlane::xy_at(geom_core::Point3::new(0.0, 0.0, z0));
    let p = profile::Profile::new(plane, vec![lp.into()])
        .validate(tol)
        .unwrap();
    let b = extrude(&p, Extrusion::straight(z1 - z0, ExtrudeSide::Along), tol)
        .unwrap()
        .body;
    spin(&b, Vec3::new(0.0, 0.0, 1.0), PHI)
}

/// One pose of two rods with a rim through the nodes ([`assert_capped`]).
struct RimPose {
    /// Whether each rod is capped at the axes' meeting point.
    caps: (bool, bool),
    /// Whether each rod's seams stand at the nodes.
    seams: (bool, bool),
    /// The censuses `(V, E, F)` of `∪`, `∩`, `A∖B` and `B∖A`.
    census: [(usize, usize, usize); 4],
}

/// **A built pair with a rim through its nodes**: every operation of `a`
/// and `b`, two unit rods whose axes meet at `theta`, each over
/// `[−2, 2]` or capped at the meeting point and over `[0, 2]`, in both
/// operand orders, against the closed forms, the censuses and the nodes'
/// shape, with tiers 3 and 3′.
///
/// The closed forms: the two infinite walls share the bicylinder,
/// `16/(3 sin θ)`. One cap halves it (the point reflection in the meeting
/// point keeps both walls and swaps the cap's sides). Two caps keep the
/// piece on the inner side of both, `4(1 + cos θ)/(3 sin θ)`: the
/// bicylinder's slice at height `h` along the nodes' line is the
/// parallelogram `|s|, |t| ≤ w/sin θ` in the axes' own coordinates
/// (`w² = 1 − h²`), of which the caps keep `s + t cos θ ≥ 0`,
/// `s cos θ + t ≥ 0`, a share `(1 + cos θ)/4`.
///
/// The nodes' shape, by what lies on each result's boundary there. Of the
/// node's four arcs a capped wall reaches two, and two capped walls
/// share one. A rim's halves lie inside the other rod where its wall
/// reaches and outside beyond its cap. A seam leaves along its rod's
/// axis, outside the other rod.
///
/// - `∪`: the tee keeps its two arcs, the capped rod's seam and the
///   other's two halves; two caps keep the arc, each rim's outer half,
///   the caps' line and each seam.
/// - `∩`: valence 4 with no seam. The tee's is the two arcs and the
///   rim's halves; two caps' the arc, each rim's inner half and the
///   caps' line.
/// - `x∖y`: with `y` alone capped, the two arcs, `y`'s rim and `x`'s
///   seam halves; with `x` alone capped, the two arcs and its seam; with
///   both, the arc, `x`'s outer half, `y`'s inner, the caps' line and
///   `x`'s seam.
fn assert_capped(
    a: &Body<f64>,
    b: &Body<f64>,
    theta: f64,
    pose: &RimPose,
    nodes: [Point3<f64>; 2],
    what: &str,
) {
    let tol = Tol::witness();
    let (a, b) = (finished("A", a.clone(), tol), finished("B", b.clone(), tol));
    let volume = |capped: bool| if capped { 2.0 * PI } else { 4.0 * PI };
    let shared = match pose.caps {
        (true, true) => 4.0 * (1.0 + theta.cos()) / (3.0 * theta.sin()),
        (false, false) => panic!("{what}: a pose with no rim"),
        _ => 8.0 / (3.0 * theta.sin()),
    };
    let [u_census, i_census, ab_census, ba_census] = pose.census;
    for (x, y, (cx, cy), (sx, sy), d_census, order) in [
        (&a, &b, pose.caps, pose.seams, ab_census, "A, B"),
        (
            &b,
            &a,
            (pose.caps.1, pose.caps.0),
            (pose.seams.1, pose.seams.0),
            ba_census,
            "B, A",
        ),
    ] {
        let (sx, sy) = (usize::from(sx), usize::from(sy));
        let valence = match (cx, cy) {
            (true, true) => [4 + sx + sy, 4, 4 + sx],
            (false, true) => [2 + 2 * sx + sy, 4, 4 + 2 * sx],
            _ => [2 + sx + 2 * sy, 4, 2 + sx],
        };
        for (k, (op, r, want, census)) in [
            (
                "∪",
                topo::union(x, y, tol),
                volume(cx) + volume(cy) - shared,
                u_census,
            ),
            ("∩", topo::intersect(x, y, tol), shared, i_census),
            (
                "∖",
                topo::subtract(x, y, tol),
                volume(cx) - shared,
                d_census,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let cut = format!("{what} ({order}), {op}");
            let got = built(r, nodes, &cut);
            assert_volume(&got.body, want, &cut);
            assert_eq!(
                (
                    got.body.vertices().count(),
                    got.body.edges().count(),
                    got.body.faces().count()
                ),
                census,
                "{cut}: its census"
            );
            assert_eq!(got.solids, 1, "{cut}: one solid");
            assert_eq!(
                got.at_nodes,
                [vec![valence[k]], vec![valence[k]]],
                "{cut}: each node is one vertex of that valence"
            );
            let three = topo::validate_geometric(&got.body, tol);
            assert!(three.is_ok(), "{cut}: tier 3: {three:?}");
            assert!(
                got.three_prime.is_ok(),
                "{cut}: tier 3′ on its own records: {:?}",
                got.three_prime
            );
        }
    }
}

/// The rim poses at right angles: the tee, `A` through and `B` capped at
/// the meeting point, and both capped there, by which rods' seams stand
/// at the nodes.
fn rim_poses() -> Vec<(&'static str, Body<f64>, Body<f64>, RimPose)> {
    let across = |b: &Body<f64>| spin(b, Vec3::new(1.0, 0.0, 0.0), -PI / 2.0);
    let seam = |on: bool| if on { 0.0 } else { PHI };
    let half = (2, 4, 4);
    let mut poses = Vec::new();
    for (what, seams, census) in [
        (
            "the tee",
            (false, false),
            [(11, 16, 7), half, (8, 13, 7), (6, 8, 4)],
        ),
        (
            "the tee, the branch's seam at the nodes",
            (false, true),
            [(10, 15, 7), half, (8, 13, 7), (4, 6, 4)],
        ),
        (
            "the tee, the main's seams at the nodes",
            (true, false),
            [(10, 16, 8), half, (6, 12, 8), (6, 8, 4)],
        ),
        (
            "the tee, both rods' seams at the nodes",
            (true, true),
            [(8, 14, 8), half, (6, 12, 8), (4, 6, 4)],
        ),
    ] {
        poses.push((
            what,
            rod_at(-2.0, 2.0, seam(seams.0)),
            across(&rod_at(0.0, 2.0, seam(seams.1))),
            RimPose {
                caps: (false, true),
                seams,
                census,
            },
        ));
    }
    for (what, seams, census) in [
        (
            "both capped",
            (false, false),
            [(10, 16, 8), half, (6, 10, 6), (6, 10, 6)],
        ),
        (
            "both capped, A's seam at the nodes",
            (true, false),
            [(8, 14, 8), half, (4, 8, 6), (6, 10, 6)],
        ),
        (
            "both capped, both seams at the nodes",
            (true, true),
            [(6, 12, 8), half, (4, 8, 6), (4, 8, 6)],
        ),
    ] {
        poses.push((
            what,
            rod_at(0.0, 2.0, seam(seams.0)),
            across(&rod_at(0.0, 2.0, seam(seams.1))),
            RimPose {
                caps: (true, true),
                seams,
                census,
            },
        ));
    }
    poses
}

/// **The tee and the capped cross build with a rim through the nodes.**
/// A rod capped at the axes' meeting point has its rim circle through
/// both nodes, tangent there to the other wall. The sweep splits the rim
/// at each node, and the node is minted at that vertex with a one-sided
/// fan: the wall reaches two of the node's four rays, the two beyond the
/// rim mint no germ, and one run is left between the two that remain.
/// With both rods capped there one ray is left, and the caps cross in
/// the line from node to node, the run's other germ.
///
/// - the tee: `∪` valence 2 at each node (a corner of two arcs), `∩`
///   V2 E4 F4 with valence 4, main `∖` branch valence 4, branch `∖` main
///   valence 2;
/// - both capped: `∩` V2 E4 F4 with valence 4, the caps' line among its
///   edges.
///
/// A seam at a node adds its pieces ([`assert_capped`]). Every operation
/// in both operand orders, each pose beside its re-posed twin, at the
/// closed-form volumes, with tiers 3 and 3′.
#[test]
fn the_tee_and_the_capped_cross_build_with_a_rim_through_the_nodes() {
    let nodes = [Point3::new(1.0, 0.0, 0.0), Point3::new(-1.0, 0.0, 0.0)];
    let place = repose_map();
    for (what, a, b, pose) in rim_poses() {
        assert_capped(&a, &b, PI / 2.0, &pose, nodes, what);
        assert_capped(
            &repose(&a),
            &repose(&b),
            PI / 2.0,
            &pose,
            nodes.map(|n| place.transform_point(n)),
            &format!("{what}, re-posed"),
        );
    }
}

/// **A rim through the nodes builds at an oblique angle too**: the tee
/// and both rods capped, at 60° and 120° between the rods. Two caps keep
/// `4(1 + cos θ)/(3 sin θ)` of the bicylinder, three times as much at 60°
/// as at 120°.
#[test]
fn a_rim_through_the_nodes_builds_at_an_oblique_angle() {
    let nodes = [Point3::new(1.0, 0.0, 0.0), Point3::new(-1.0, 0.0, 0.0)];
    for deg in [60.0_f64, 120.0] {
        let theta = deg.to_radians();
        let across = |b: &Body<f64>| spin(b, Vec3::new(1.0, 0.0, 0.0), -theta);
        for (what, a, caps, census) in [
            (
                "the tee",
                rod(-2.0, 2.0),
                (false, true),
                [(11, 16, 7), (2, 4, 4), (8, 13, 7), (6, 8, 4)],
            ),
            (
                "both capped",
                rod(0.0, 2.0),
                (true, true),
                [(10, 16, 8), (2, 4, 4), (6, 10, 6), (6, 10, 6)],
            ),
        ] {
            let pose = RimPose {
                caps,
                seams: (false, false),
                census,
            };
            assert_capped(
                &a,
                &across(&rod(0.0, 2.0)),
                theta,
                &pose,
                nodes,
                &format!("{what} at {deg}°"),
            );
        }
    }
}

/// How one cell of a near-node row answered.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Answer {
    Built,
    /// The join refused to mint a piece of the section along which the
    /// walls read tangent.
    ArcTangent,
    /// The join refused to mint a piece of the section whose walls'
    /// angle reads in band.
    ArcInBand,
    /// The join refused to mint a piece of the section too short, in band,
    /// to measure its walls' angle across.
    ArcShort,
    /// An escalation, by its decision's variant.
    Escalated(core::mem::Discriminant<topo::BooleanDecision>),
    /// Any other refusal, by its kind.
    Refused(topo::BooleanErrorKind),
}

impl Answer {
    fn of(r: &Result<BooleanResult<f64>, topo::BooleanError>) -> Self {
        match r {
            Ok(_) => Self::Built,
            Err(topo::BooleanError::Join(join)) => match join.error() {
                topo::JoinError::SectionArcTangent { .. } => Self::ArcTangent,
                topo::JoinError::SectionArcEscalated { .. } => Self::ArcInBand,
                topo::JoinError::SectionArcWidthEscalated { .. } => Self::ArcShort,
                _ => Self::Refused(topo::BooleanErrorKind::Join),
            },
            Err(other) => other.escalated().map_or_else(
                || Self::Refused(other.kind()),
                |(decision, _)| Self::Escalated(core::mem::discriminant(&decision)),
            ),
        }
    }
}

/// **A rim near a node answers alike in either operand order.** Two unit
/// rods at right angles, a cap or a rim's vertex standing `k` zeros of
/// the band off a node, from within the zero, through the band, out to
/// `2·√escalate`:
///
/// - *one cap*, short of the station or past it: `B` capped `k` zeros
///   off the meeting point. Its rim's two crossings of `A`'s wall stand
///   `2k` zeros apart: Zero is the rim through the node, which builds; in
///   the band the vertex pair escalates;
/// - *the rim's vertex*, `B` through or capped at the station too: `A`
///   capped at the meeting point, its seam turned `k` zeros off the node
///   on the side `B` lies. Past the band the seam crosses `B`'s wall
///   beside the node, and the join refuses the arc between them, two
///   walls tangent at its end (`JoinError::SectionArcTangent`, and
///   `SectionArcEscalated` where their angle reads in band,
///   `work/sectarms/an-edge-within-root-band-of-a-tangency-node-has-its-transversality-escalate.md`);
/// - *the rim's vertex beyond the partner's cap*: both capped at the
///   meeting point, `A`'s seam turned off the node on the side beyond
///   `B`'s cap;
/// - *the partner's seam*: `A` capped at the meeting point, `B`'s seam
///   `k` zeros off the node;
/// - *both caps*: `A` capped at the meeting point and `B` `k` zeros past
///   it; and `B` short of it. Past the band that last pose, `B`'s wall no
///   longer holding the node, may end in a fault, `JoinDesync` in every
///   cell (`work/tang/two-caps-one-off-the-station-desync-the-join.md`):
///   it alone may, and it answers alike as every other.
///
/// Every operation in both operand orders, the differences both ways.
/// **At every offset but three, each pose answers in its six cells as
/// [`Owes`] says**: alike, built at the closed forms or refused with one
/// kind of refusal; or each by a margin, where the pose is in band of
/// more than one decision and the sweep raises the one its order reads
/// first (`work/tang/a-seam-near-a-node-on-a-rim-refuses-by-sweep-order.md`);
/// or by what the cell keeps of a lune.
///
/// **At the three offsets on an edge of the band** (one zero, `K` zeros,
/// and `√(2Kε)`, where the lune's width `d²/2` is `Kε`) each cell builds
/// at the closed form or refuses typed, and that is all it owes. There
/// the two orders read one distance off the vertex each mints on its own
/// rod's rim, and the two `f64` readings land on either side of the edge
/// by their rounding. One reading that both orders share would cure it
/// (`work/embedcorner/the-lune-at-the-band-edge-answers-by-operand-order.md`).
/// One part in a hundred to either side they answer as [`Owes`] says.
#[test]
fn a_rim_near_a_node_answers_alike_in_either_operand_order() {
    use Answer::{ArcInBand, ArcTangent, Built, Refused};
    use geom_core::ladder::Refusal;
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let (zero, escalate, root) = (band.zero(), band.escalate(), band.escalate().sqrt());
    let across = |b: &Body<f64>| spin(b, Vec3::new(1.0, 0.0, 0.0), -PI / 2.0);
    let (v_through, v_capped) = (4.0 * PI, 2.0 * PI);
    let (mut built, mut ring_refused, mut lunes, mut on_edge) = (0, 0, 0, 0);
    // An offset, the multiple of `√escalate` it is, and whether it stands
    // on an edge of the band.
    let edge = |d: f64, roots: Option<f64>| {
        [0.99, 1.0, 1.01].map(|f| (d * f, roots.map(|r| r * f), f == 1.0))
    };
    let offsets = [0.3, 0.8, 1.5, 4.0, 7.0, 15.0, 40.0]
        .map(|k| (k * zero, None, false))
        .into_iter()
        .chain([0.03, 0.3, 1.0, 2.0].map(|f| (f * root, Some(f), false)))
        .chain(edge(zero, None))
        .chain(edge(escalate, None))
        .chain(edge((2.0 * escalate).sqrt(), Some(2.0_f64.sqrt())));
    for (d, roots, at_edge) in offsets {
        let k = d / zero;
        // The shared piece beyond a plane `d` off the partner's axis.
        let beyond = {
            let s = (1.0 - d * d).sqrt();
            2.0 * (s.powi(3) / 3.0 - d * d.acos() + s)
        };
        // In zeros, past every reading of `d` itself in the band.
        let past = roots.is_some();
        for (near, a, b, (va, vb), shared) in [
            (
                Near::OneCap,
                rod(-2.0, 2.0),
                across(&rod(d, 2.0)),
                (v_through, PI * (2.0 - d)),
                beyond,
            ),
            (
                Near::OneCapPast,
                rod(-2.0, 2.0),
                across(&rod(-d, 2.0)),
                (v_through, PI * (2.0 + d)),
                16.0 / 3.0 - beyond,
            ),
            (
                Near::BothCaps,
                rod(0.0, 2.0),
                across(&rod(d, 2.0)),
                (v_capped, v_capped),
                4.0 / 3.0,
            ),
            (
                Near::BothCapsPast,
                rod(0.0, 2.0),
                across(&rod(-d, 2.0)),
                (v_capped, v_capped),
                4.0 / 3.0,
            ),
            (
                Near::RimVertex,
                rod_at(0.0, 2.0, d),
                across(&rod(-2.0, 2.0)),
                (v_capped, v_through),
                8.0 / 3.0,
            ),
            (
                Near::RimVertexCapped,
                rod_at(0.0, 2.0, d),
                across(&rod(0.0, 2.0)),
                (v_capped, v_capped),
                4.0 / 3.0,
            ),
            (
                Near::RimVertexBeyond,
                rod_at(0.0, 2.0, -d),
                across(&rod(0.0, 2.0)),
                (v_capped, v_capped),
                4.0 / 3.0,
            ),
            (
                Near::PartnersSeam,
                rod(0.0, 2.0),
                across(&rod_at(-2.0, 2.0, d)),
                (v_capped, v_through),
                8.0 / 3.0,
            ),
        ] {
            let (a, b) = (finished("A", a, tol), finished("B", b, tol));
            let cells = [
                ("A ∪ B", topo::union(&a, &b, tol), va + vb - shared),
                ("B ∪ A", topo::union(&b, &a, tol), va + vb - shared),
                ("A ∩ B", topo::intersect(&a, &b, tol), shared),
                ("B ∩ A", topo::intersect(&b, &a, tol), shared),
                ("A ∖ B", topo::subtract(&a, &b, tol), va - shared),
                ("B ∖ A", topo::subtract(&b, &a, tol), vb - shared),
            ];
            let cut = format!("{near:?}, {k} zeros off");
            let answers: Vec<Answer> = cells.iter().map(|(_, r, _)| Answer::of(r)).collect();
            let desync = Refused(topo::BooleanErrorKind::JoinDesync);
            for ((op, r, _), answer) in cells.iter().zip(&answers) {
                assert!(
                    !r.as_ref().is_err_and(|e| e.refusal().is_err())
                        || (near == Near::BothCaps && k > 30.0 && *answer == desync),
                    "{cut}, {op}: a kernel fault: {r:?}"
                );
            }
            let by_margin = || {
                cells.iter().all(|(_, r, _)| {
                    r.as_ref()
                        .is_err_and(|e| matches!(e.refusal(), Ok(Refusal::Margin(_))))
                })
            };
            let alike = answers.iter().all(|x| *x == answers[0]);
            if at_edge {
                on_edge += 1;
            } else {
                match Owes::of(near, k, roots) {
                    Owes::Alike => assert!(
                        alike,
                        "{cut}: every operation and order answers alike: {answers:?}"
                    ),
                    Owes::InBand => assert!(
                        by_margin(),
                        "{cut}: every cell refuses by its margin: {answers:?}"
                    ),
                    Owes::Lune => {
                        let lune = Refused(topo::BooleanErrorKind::ResultInvalid);
                        assert_eq!(
                            answers,
                            [lune, lune, Built, Built, Built, lune],
                            "{cut}: the cells that keep the lune refuse it, the others build"
                        );
                        // In band from `√escalate`, Zero at every offset below;
                        // at the least ε no tolerance a run admits decides a
                        // width in band, so it too stands as a limit.
                        let in_band = matches!(roots, Some(f) if f >= 1.0);
                        for (op, r, _) in &cells {
                            let Err(e) = r else {
                                continue;
                            };
                            let standing = e.refusal();
                            assert!(
                                if in_band && tol.eps() > test_utils::least_eps() {
                                    matches!(standing, Ok(Refusal::Margin(_) | Refusal::InBand))
                                } else {
                                    standing == Ok(Refusal::Limit)
                                },
                                "{cut}, {op}: the lune stands as its width reads \
                                 (in band: {in_band}): {standing:?}, {e:?}"
                            );
                        }
                        lunes += 1;
                    }
                    Owes::Unmeasured => assert!(
                        answers[..5].iter().all(|x| *x == Built)
                            && (answers[5] == Built
                                || cells[5]
                                    .1
                                    .as_ref()
                                    .is_err_and(|e| e.refusal() == Ok(Refusal::Limit))),
                        "{cut}: every cell builds, but B ∖ A may go unmeasured: {answers:?}"
                    ),
                }
                // The rim's two crossings `2k` zeros apart, in the band.
                if matches!(near, Near::OneCap | Near::OneCapPast) && (0.8..=4.0).contains(&k) {
                    assert!(
                        cells.iter().all(|(_, r, _)| matches!(
                            r.as_ref().err().and_then(topo::BooleanError::escalated),
                            Some((topo::BooleanDecision::VertexOnVertex, _))
                        )),
                        "{cut}: crossings in band of each other escalate as one vertex pair: \
                         {answers:?}"
                    );
                }
                // Between the band and `2·√escalate` the join refuses the arc
                // from the seam's crossing to the node.
                if matches!(near, Near::RimVertex | Near::RimVertexCapped) && k > 30.0 {
                    assert!(
                        answers.iter().all(|x| matches!(x, ArcTangent | ArcInBand)),
                        "{cut}: the arc beside the node is refused: {answers:?}"
                    );
                    ring_refused += 1;
                }
                // The short arc beside the node is minted at its walls' whole
                // reach, and moving its end asks nothing of it again.
                if past && matches!(near, Near::RimVertexBeyond | Near::PartnersSeam) {
                    assert!(
                        answers.iter().all(|x| *x == Built),
                        "{cut}: every cell builds: {answers:?}"
                    );
                }
                if k < 0.5 {
                    assert!(
                        answers.iter().all(|x| *x == Built),
                        "{cut}: within the zero the rim passes through the node and builds: \
                         {answers:?}"
                    );
                }
            }
            for (op, r, want) in cells {
                let Ok(r) = r else {
                    continue;
                };
                let BooleanResult::Body(out) = r else {
                    panic!("{cut}, {op}: a body");
                };
                built += 1;
                let m = topo::mass_properties(
                    &out.body,
                    tol,
                    topo::test_support::pinned_resolution(tol),
                )
                .unwrap();
                assert!(
                    (m.enclosure.volume - want).abs() <= m.enclosure.volume_pad + 1e-9,
                    "{cut}, {op}: volume {} ± {}, want {want}",
                    m.enclosure.volume,
                    m.enclosure.volume_pad
                );
            }
        }
    }
    // Eight poses within the zero, and two past the node at the six
    // offsets counted in `√escalate` off the edge, six cells each.
    assert!(built >= 48 + 72, "the poses that build build: {built}");
    assert_eq!(ring_refused, 14, "the ring's poses were read");
    assert_eq!(on_edge, 24, "eight poses on each edge of the band");
    assert_eq!(
        lunes, 7,
        "the lune refused at 10.1, 15 and 40 zeros, 0.03, 0.3, 1 and 0.99·√2·√escalate"
    );
}

/// A pose of [`a_rim_near_a_node_answers_alike_in_either_operand_order`],
/// as its doc names them.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Near {
    OneCap,
    OneCapPast,
    BothCaps,
    BothCapsPast,
    RimVertex,
    RimVertexCapped,
    RimVertexBeyond,
    PartnersSeam,
}

/// What a pose of
/// [`a_rim_near_a_node_answers_alike_in_either_operand_order`] owes off
/// the band's edges.
enum Owes {
    /// One answer in all six cells.
    Alike,
    /// The pose is in band of more than one decision, and every cell
    /// refuses by the margin of the one its order reads first.
    InBand,
    /// *One cap* from the crossings' band edge to `√(2Kε)`: the rim bulges
    /// `d²/2` out of `A`'s wall between its two crossings, so a result
    /// that keeps `B`'s cap keeps a lune that thin, and the result's gate
    /// refuses it (`[tolerance]`'s structural act). `A ∪ B`, `B ∪ A` and
    /// `B ∖ A` keep it and refuse; `A ∩ B`, `B ∩ A` and `A ∖ B` do not and
    /// build. The refusal stands as the lune's width reads: Zero, which no
    /// act built reads, stands unbuilt (`Refusal::Limit`), and in band it
    /// is the operands' ill-conditioning: ranked by its margin, or
    /// `Refusal::InBand` where the gate's other findings on the same lune
    /// carry none, and `Refusal::Limit` at the least ε, where no
    /// smaller tolerance is left to decide it (D4 ¶4).
    Lune,
    /// *One cap past the station* at `2·√escalate`: every cell builds, but
    /// where the volume's quadrature does not resolve the cap's sliver at
    /// the narrowest bands `B ∖ A` refuses as the gate's limit.
    Unmeasured,
}

impl Owes {
    /// What the pose `near`, `k` zeros off the node, owes; `roots` is the
    /// offset over `√escalate`, where it is counted in it.
    fn of(near: Near, k: f64, roots: Option<f64>) -> Self {
        let band = (0.5..=10.5).contains(&k);
        match near {
            Near::OneCap if k > 10.0 && roots.is_none_or(|f| f < 2.0_f64.sqrt()) => Self::Lune,
            Near::OneCapPast if roots == Some(2.0) => Self::Unmeasured,
            Near::RimVertexCapped | Near::RimVertexBeyond if k > 1.0 && band => Self::InBand,
            Near::PartnersSeam if band => Self::InBand,
            Near::BothCapsPast if roots.is_some_and(|f| f > 1.0 && f < 1.5) => Self::InBand,
            _ => Self::Alike,
        }
    }
}

/// **An arc beside a far node refuses as itself.** `A` is three parts
/// joined: a unit rod about `z` capped at the origin, whose rim passes
/// through the nodes it makes with `B`; a bridge; and a second unit rod
/// about `z` at `y = 5`, through, its seam turned `√escalate` off the
/// node it makes with `B` there. `B` is a unit rod about `y` through
/// both. The far rod's seam crosses `B`'s wall beside its own node, and
/// the join refuses to mint that arc, its walls' angle in band, in
/// every operation and order: nothing of it is the rim's, five units
/// away, which builds. With the far seam `2·√escalate` off, every cell
/// builds.
#[test]
fn an_arc_beside_a_far_node_refuses_as_itself() {
    let tol = Tol::witness();
    let root = geom_core::Band::linear(tol).unwrap().escalate().sqrt();
    let fin = |b: Body<f64>| finished("a part", b, tol);
    let joined = |x: Body<f64>, y: Body<f64>| {
        topo::union(&fin(x), &fin(y), tol)
            .expect("the parts join")
            .body()
            .expect("a body")
            .body
            .clone()
            .into_body()
    };
    let along_y = geom_core::test_support::rigid(
        &geom_core::Affine3::translation(Vec3::new(0.0, 5.0, 0.0)),
        tol,
    );
    let b = fin(spin(&rod(-4.0, 9.0), Vec3::new(1.0, 0.0, 0.0), -PI / 2.0));
    for (f, builds) in [(1.0, false), (2.0, true)] {
        let far = topo::transform_rigid(&rod_at(-5.0, 5.5, f * root), &along_y).unwrap();
        let bridge = sweep::test_support::brick::<f64>((-0.4, 0.4), (0.0, 5.0), (3.0, 4.0), tol);
        let a = fin(joined(joined(rod(0.0, 5.0), bridge), far));
        for (op, r) in [
            ("A ∪ B", topo::union(&a, &b, tol)),
            ("B ∪ A", topo::union(&b, &a, tol)),
            ("A ∩ B", topo::intersect(&a, &b, tol)),
            ("B ∩ A", topo::intersect(&b, &a, tol)),
            ("A ∖ B", topo::subtract(&a, &b, tol)),
            ("B ∖ A", topo::subtract(&b, &a, tol)),
        ] {
            let cut = format!("the far seam {f}·√escalate off, {op}");
            if builds {
                assert!(r.is_ok(), "{cut}: builds, got {r:?}");
                continue;
            }
            let Err(topo::BooleanError::Join(join)) = &r else {
                panic!("{cut}: the join refuses the arc, got {r:?}");
            };
            assert!(
                matches!(join.error(), topo::JoinError::SectionArcEscalated { .. }),
                "{cut}: the arc beside the far node, a chord, got {r:?}"
            );
        }
    }
}

/// A brick with a face through both nodes at the steep plane `z = 2y`,
/// less a unit rod about `z`: a bore whose mouth is an ellipse through
/// the nodes, its volume `324 − 3√5·π`.
fn steep_mouthed_bore() -> Body<f64> {
    let tol = Tol::witness();
    let brick = spin(
        &sweep::test_support::brick::<f64>((-3.0, 3.0), (-9.0, 9.0), (0.0, 3.0), tol),
        Vec3::new(1.0, 0.0, 0.0),
        2.0_f64.atan(),
    );
    bored_from(finished("the brick", brick, tol), rod(-9.0, 9.0))
}

/// **A bore's steep mouth through the nodes builds.** A mouth cut
/// steeper than the section's ellipses is a convex rim whose cap the
/// rod's wall keeps out of: along it the rod's wall lies outside the
/// bore's material, so the node mints the walls' rays alone. The bore of [`steep_mouthed_bore`]
/// against a rod about `y`, through or capped at the meeting point on
/// the mouth's side, builds every operation in both orders at the closed
/// forms: the rod and the brick share `3√5·π/2`, a slab `3` thick cut at
/// the mouth's slope, less the half bicylinder `8/3` the bore removes.
///
/// The same rod capped there on the other side has its rim's gap
/// opposite the mouth's, and the parts touch at the nodes alone
/// (`rim_star_nodes::two_rims_with_opposite_gaps_touch_at_the_nodes`).
#[test]
fn a_bores_steep_mouth_through_the_nodes_builds() {
    let tol = Tol::witness();
    let across = |b: &Body<f64>| spin(b, Vec3::new(1.0, 0.0, 0.0), -PI / 2.0);
    let bore = finished("the bore", steep_mouthed_bore(), tol);
    let v_bore = 324.0 - 3.0 * 5.0_f64.sqrt() * PI;
    let shared = 1.5 * 5.0_f64.sqrt() * PI - 8.0 / 3.0;
    for (what, r, v_rod) in [
        ("a rod through", rod(-4.0, 4.0), 8.0 * PI),
        ("a rod capped on the mouth's side", rod(-4.0, 0.0), 4.0 * PI),
    ] {
        let r = finished("the rod", across(&r), tol);
        for (op, got, want) in [
            (
                "bore ∪ rod",
                topo::union(&bore, &r, tol),
                v_bore + v_rod - shared,
            ),
            (
                "rod ∪ bore",
                topo::union(&r, &bore, tol),
                v_bore + v_rod - shared,
            ),
            ("bore ∩ rod", topo::intersect(&bore, &r, tol), shared),
            ("rod ∩ bore", topo::intersect(&r, &bore, tol), shared),
            (
                "bore ∖ rod",
                topo::subtract(&bore, &r, tol),
                v_bore - shared,
            ),
            ("rod ∖ bore", topo::subtract(&r, &bore, tol), v_rod - shared),
        ] {
            let Ok(BooleanResult::Body(out)) = got else {
                panic!("{what}, {op}: builds, got {got:?}");
            };
            let m =
                topo::mass_properties(&out.body, tol, topo::test_support::pinned_resolution(tol))
                    .unwrap();
            assert!(
                (m.enclosure.volume - want).abs() <= m.enclosure.volume_pad + 1e-9,
                "{what}, {op}: volume {} ± {}, want {want}",
                m.enclosure.volume,
                m.enclosure.volume_pad
            );
        }
    }
}

/// A unit rod about `z` over `z ∈ [z0, z1]`, its seam turned `phi`.
fn rod_at(z0: f64, z1: f64, phi: f64) -> Body<f64> {
    spin(&rod(z0, z1), Vec3::new(0.0, 0.0, 1.0), phi - PHI)
}

/// **An edge near a node crosses the partner wall through the bisector
/// planes.** Two unit rods at right angles, `A` about `z` over
/// `[−2, 2]` and `B` about `y`, nodes `±x̂`: in turn A's seam and B's
/// seam turned `δ` off the node, A's cap and B's cap standing `δ` off
/// the axes' meeting point. Each such edge meets the partner wall twice,
/// one crossing on each bisector plane, `2δ` apart. Read through the
/// wall's quadric they are a double root `δ²` deep, and every pose
/// short of `√band` refused at the crossing layer; read through the
/// planes:
///
/// - `δ` in the zero band: the two crossings are one, a node on the
///   edge. A seam or a cap's rim is split there and the node minted at
///   the split, every operation at its closed form;
/// - `δ` a few bands: their distance in band escalates `VertexOnVertex`
///   (or, at a fragment's end, `VertexOnCurvedFace`);
/// - `δ` beyond the band and short of `√band` (`30·escalate`): each
///   pierce reads the partner wall through the plane the sweep found it
///   on. A cap builds at its closed form (at ε 1e-12 its short ruling
///   refuses at its pcurve,
///   `work/pcert/a-short-ruling-on-a-cylinder-chart-mints-its-pcurve-at-the-seams-u.md`),
///   but in a cell that keeps the lune between its rim and the partner
///   wall, `δ²/2` wide, which tier 3 refuses as narrower than the zero
///   ([`keeps_the_lune`]).
///   A seam's arcs from each pierce to the node, `2δ` long at a dihedral
///   of `δ`, are described by the two walls, whose crossing angle there
///   reads `Zero` (margin `2.5e-14` for A's seam, `1.8e-13` for B's, at
///   ε 1e-9): its certification refuses `NotTransverse`
///   (`work/sectarms/an-edge-within-root-band-of-a-tangency-node-has-its-transversality-escalate.md`);
/// - `δ` past `√band` (`5·√escalate`): every operation builds at its
///   closed form.
///
/// Every operation, both operand orders, both poses, at every ε.
#[test]
fn an_edge_near_a_node_crosses_through_the_bisector_planes() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let (zero, escalate) = (band.zero(), band.escalate());
    let fine = zero < 1e-10;
    let across = |b: &Body<f64>| spin(b, Vec3::new(1.0, 0.0, 0.0), -PI / 2.0);
    let v_rod = 4.0 * PI;
    // The Steinmetz solid's piece beyond `y = d` of B's axis.
    let beyond = |d: f64| {
        let s = (1.0 - d * d).sqrt();
        2.0 * (s.powi(3) / 3.0 - d * d.acos() + s)
    };
    enum Want {
        AtTheNode,
        Escalates,
        PastThePierce,
        Builds,
    }
    for (delta, want) in [
        (0.3 * zero, Want::AtTheNode),
        (4.0 * zero, Want::Escalates),
        (30.0 * escalate, Want::PastThePierce),
        (5.0 * escalate.sqrt(), Want::Builds),
    ] {
        let poses = [
            (
                "A's seam",
                rod_at(-2.0, 2.0, delta),
                across(&rod(-2.0, 2.0)),
            ),
            (
                "B's seam",
                rod(-2.0, 2.0),
                across(&rod_at(-2.0, 2.0, delta)),
            ),
            ("A's cap", rod(delta, 2.0), across(&rod(-2.0, 2.0))),
            ("B's cap", rod(-2.0, 2.0), across(&rod(delta, 2.0))),
        ];
        for (what, a, b) in poses {
            let capped = what.ends_with("cap");
            let (va, vb) = match what {
                "A's cap" => (PI * (2.0 - delta), v_rod),
                "B's cap" => (v_rod, PI * (2.0 - delta)),
                _ => (v_rod, v_rod),
            };
            let cap = if capped { beyond(delta) } else { 16.0 / 3.0 };
            for (pose, a, b) in [
                ("direct", a.clone(), b.clone()),
                ("re-posed", repose(&a), repose(&b)),
            ] {
                let (a, b) = (finished("A", a, tol), finished("B", b, tol));
                for (order, x, y, vx, vy) in [("A, B", &a, &b, va, vb), ("B, A", &b, &a, vb, va)] {
                    for (op, r, closed) in [
                        ("∪", topo::union(x, y, tol), vx + vy - cap),
                        ("∩", topo::intersect(x, y, tol), cap),
                        ("∖", topo::subtract(x, y, tol), vx - cap),
                    ] {
                        let cut = format!("{what} δ = {delta:e}, {pose} ({order}), {op}");
                        match want {
                            Want::AtTheNode => {
                                let Ok(BooleanResult::Body(out)) = r else {
                                    panic!("{cut}: the edge through the node builds, got {r:?}");
                                };
                                assert_volume(&out.body, closed, &cut);
                            }
                            Want::Escalates => assert!(
                                matches!(
                                    r.as_ref().err().and_then(topo::BooleanError::escalated),
                                    Some((
                                        topo::BooleanDecision::VertexOnVertex
                                            | topo::BooleanDecision::Coincidence(
                                                topo::Coincide::VertexOnCurvedFace,
                                                _
                                            ),
                                        _
                                    ))
                                ),
                                "{cut}: the crossings' distance in band, got {r:?}"
                            ),
                            // A cell that keeps the cap's lune, `δ²/2` wide,
                            // refuses it at tier 3, its width in the zero.
                            Want::PastThePierce if capped && keeps_the_lune(what, order, op) => {
                                assert!(
                                    narrow(&r, true),
                                    "{cut}: the cap's lune, narrower than the zero, got {r:?}"
                                );
                            }
                            // At ε 1e-12 the ruling where the cap meets the
                            // partner wall between the two pierces mints its
                            // pcurve at the wall's seam
                            // (`work/pcert/a-short-ruling-on-a-cylinder-chart-mints-its-pcurve-at-the-seams-u.md`).
                            Want::PastThePierce if capped && fine && pose == "re-posed" => {
                                assert!(
                                    map_residual(&r),
                                    "{cut}: the short ruling's pcurve, got {r:?}"
                                );
                            }
                            // A seam's short arcs from each pierce to the node,
                            // described by the two walls, are too nearly
                            // tangent to certify.
                            Want::PastThePierce if !capped => assert!(
                                transversality_refused(&r),
                                "{cut}: the arcs to the node, too nearly tangent to certify, got \
                                 {r:?}"
                            ),
                            // Otherwise a cap builds: each pierce reads the
                            // partner wall through the plane the sweep found it
                            // on.
                            Want::PastThePierce => {
                                let Ok(BooleanResult::Body(out)) = r else {
                                    panic!("{cut}: builds, got {r:?}");
                                };
                                let m = topo::mass_properties(
                                    &out.body,
                                    tol,
                                    topo::test_support::pinned_resolution(tol),
                                )
                                .unwrap();
                                assert!(
                                    (m.enclosure.volume - closed).abs()
                                        <= m.enclosure.volume_pad + 1e-9,
                                    "{cut}: volume {} ± {}, want {closed}",
                                    m.enclosure.volume,
                                    m.enclosure.volume_pad
                                );
                            }
                            Want::Builds => {
                                let Ok(BooleanResult::Body(out)) = r else {
                                    panic!("{cut}: builds, got {r:?}");
                                };
                                // A cap `δ` off the station leaves its disc two
                                // lunes `δ²/2` wide beside the partner wall, which
                                // the mesh does not triangulate at any chord tried
                                // (`work/tesslane/a-thin-arc-bounded-face-refuses-as-corrupt-geometry-at-a-coarse-delta.md`):
                                // its volume is held to the certified bracket alone.
                                if capped {
                                    let m = topo::mass_properties(
                                        &out.body,
                                        tol,
                                        topo::test_support::pinned_resolution(tol),
                                    )
                                    .unwrap();
                                    assert!(
                                        (m.enclosure.volume - closed).abs()
                                            <= m.enclosure.volume_pad + 1e-9,
                                        "{cut}: volume {} ± {}, want {closed}",
                                        m.enclosure.volume,
                                        m.enclosure.volume_pad
                                    );
                                } else {
                                    assert_volume(&out.body, closed, &cut);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Whether a cell keeps a single cap's lune, the piece of the cap
/// between its rim and the partner wall: `∪` in either order, and the
/// capped rod less the other (`what` "A's cap" or "B's cap", `order`
/// "A, B" or "B, A").
fn keeps_the_lune(what: &str, order: &str, op: &str) -> bool {
    op == "∪" || (op == "∖" && (what == "A's cap") == (order == "A, B"))
}

/// Whether `r` refuses at the result's gate with a tie read narrow
/// (`TieRefused::Narrow`), in the zero where `zero`, else in band, and
/// with nothing else but what the same two edges leave undecided: that
/// they stand in band of each other between their two ends on one face
/// (`LoopSelfMeetingUndecided`), and the turn of a loop they stand
/// together in (`LoopTurnUndecided`).
fn narrow(r: &Result<BooleanResult<f64>, topo::BooleanError>, zero: bool) -> bool {
    use topo::{LoopTurnEdge, LoopTurnWhy, TieGap, TieRefused, ValidationError};
    let Err(topo::BooleanError::ResultInvalid { findings }) = r else {
        return false;
    };
    let pair = |a: topo::EdgeKey, b: topo::EdgeKey| (a.min(b), a.max(b));
    let tied: Vec<_> = findings
        .as_slice()
        .iter()
        .filter_map(|f| match f {
            ValidationError::TiedVertexUnread {
                cause: TieRefused::Narrow(gap),
                edges: [a, b],
                ..
            } if matches!(gap, TieGap::Zero) == zero => Some(pair(*a, *b)),
            _ => None,
        })
        .collect();
    !tied.is_empty()
        && findings.as_slice().iter().all(|f| match f {
            ValidationError::TiedVertexUnread { cause, .. } => {
                matches!(cause, TieRefused::Narrow(gap) if matches!(gap, TieGap::Zero) == zero)
            }
            ValidationError::LoopSelfMeetingUndecided {
                parts: [topo::Cell::Edge(a), topo::Cell::Edge(b)],
                ..
            } => tied.contains(&pair(*a, *b)),
            ValidationError::LoopTurnUndecided { unread, .. } => matches!(
                unread.why,
                LoopTurnWhy::Together([LoopTurnEdge::Edge(a), LoopTurnEdge::Edge(b)])
                    if tied.contains(&pair(a, b))
            ),
            _ => false,
        })
}

/// Whether `r` is the join's refusal, at its mint, of a piece of the
/// section along which the two walls read tangent
/// (`JoinError::SectionArcTangent`), or their angle reads in band
/// (`SectionArcEscalated`): a chord from a pierce to a node, `2δ` long at
/// a dihedral of about `δ`, described by the two walls
/// (`work/sectarms/an-edge-within-root-band-of-a-tangency-node-has-its-transversality-escalate.md`).
fn transversality_refused(r: &Result<BooleanResult<f64>, topo::BooleanError>) -> bool {
    matches!(Answer::of(r), Answer::ArcTangent | Answer::ArcInBand)
}

/// Whether `r` is the join's refusal to mint a chord whose faces' angle
/// is metered across an arm read in band
/// (`JoinError::SectionArcWidthEscalated`). Its cell, `A's
/// cap δ = 1e-8, direct (B, A), ∪`, comes after the cell the row's pin
/// stops at (`… direct (A, B), ∪`), so while the pin holds no run reaches
/// this reading.
fn chord_arm_refused(r: &Result<BooleanResult<f64>, topo::BooleanError>) -> bool {
    Answer::of(r) == Answer::ArcShort
}

/// Whether `r` is a pcurve's chart map refusing its residual, at the
/// merge or at rest.
fn map_residual(r: &Result<BooleanResult<f64>, topo::BooleanError>) -> bool {
    let text = format!("{r:?}");
    text.contains("Pcurve") && text.contains("MapResidual")
}

/// **U2p's acceptance poses at the witness band**: two unit rods at right
/// angles, each seam turned and each cap standing `δ ∈ {1e-8, 1e-6,
/// 1e-4}` off a node, and both operands capped, every operation, both
/// operand orders and both poses.
///
/// - Each cap at 1e-6 and 1e-4, and both caps, build at their closed
///   forms (both caps: `2X − 2X³/3 − 2δ·acos δ`, `X = √(1 − δ²)`).
/// - Each seam at 1e-6 and 1e-4 refuses its certification: the arcs from
///   each pierce to the node, `2δ` long at a dihedral of `δ`, are
///   described by the two walls, and their crossing angle reads `Zero` at
///   1e-6 (`NotTransverse`, margin `2.8e-13` for A's seam, `2.0e-12` for
///   B's) and in band at 1e-4 (`Transversality` escalated, `2.8e-9` and
///   `8.4e-9`, B's from another chord than the one that binds, whose
///   angle is `0.2795·δ²` for either seam), so a seam builds from about
///   `2e-4` ([`a_seam_builds_from_twice_root_band_off_a_node`])
///   (`work/sectarms/an-edge-within-root-band-of-a-tangency-node-has-its-transversality-escalate.md`).
/// - 1e-8 is the witness band's escalation edge (K·ε). The node stands
///   1e-8 off the seam, so its placement escalates (margin 9.99e-9); both
///   caps' sectors stand about a band apart (margins 1e-9 to 4e-9) and
///   escalate, or their rims' placement does; a single cap builds at its
///   closed form, or its rim's placement escalates where
///   its margin of about `δ` rounds inside the edge (9.999999995e-9 in one
///   re-posed order), or the chord its cap's plane cuts on the other wall,
///   `2δ` long, refuses its mint: its faces cross square, and the arm the
///   angle is metered across is the chord's half-span `δ`, read in band
///   (9.9999999e-9). D4's ε < δ < K·ε.
#[test]
fn the_near_node_poses_at_the_witness_band() {
    // Pinned red: a single cap's union and difference refuse the result's
    // ties as narrow, at 1e-6 as at 1e-8
    // (`work/green/main-red-three-sweep-slow-rows-no-open-row-holds-at-7e8131eb`, item 3).
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[1e-9],
        "the near-node poses",
        &[
            "A's cap δ = 1e-8, direct (A, B), ∪: the rim's placement or the chord's arm in \
             band, got Err(ResultInvalid { findings: NotFinished { findings: \
             [TiedVertexUnread { vertex: VertexKey(11v1), edges: [EdgeKey(7v1), EdgeKey(21v1)], \
             cause: Narrow(Zero) }",
        ],
        the_near_node_poses_at_the_witness_band_row,
    );
}

/// The row [`the_near_node_poses_at_the_witness_band`] runs, under its pin.
fn the_near_node_poses_at_the_witness_band_row() {
    let tol = Tol::witness();
    if geom_core::Band::linear(tol).unwrap().zero() != 1e-9 {
        test_utils::vacuity::stood_down(
            "the witness band only",
            "the near-node acceptance poses are stated at ε 1e-9; the band-relative \
             row `an_edge_near_a_node_crosses_through_the_bisector_planes` holds them \
             at every ε",
        );
        return;
    }
    let across = |b: &Body<f64>| spin(b, Vec3::new(1.0, 0.0, 0.0), -PI / 2.0);
    let v = |d: f64| PI * (2.0 - d);
    let beyond = |d: f64| {
        let s = (1.0 - d * d).sqrt();
        2.0 * (s.powi(3) / 3.0 - d * d.acos() + s)
    };
    // Both caps: `x² + y² ≤ 1`, `x² + z² ≤ 1`, `y ≥ d`, `z ≥ d`. At each
    // `x` the section is the square `[d, s]²`, `s = √(1 − x²)`, so the
    // piece is `∫ (s − d)² dx` over `|x| ≤ X = √(1 − d²)`.
    let both = |d: f64| {
        let x = (1.0 - d * d).sqrt();
        2.0 * x - 2.0 * x.powi(3) / 3.0 - 2.0 * d * d.acos()
    };
    for d in [1e-8, 1e-6, 1e-4] {
        let poses = [
            (
                "A's seam",
                rod_at(-2.0, 2.0, d),
                across(&rod(-2.0, 2.0)),
                4.0 * PI,
                4.0 * PI,
                16.0 / 3.0,
            ),
            (
                "B's seam",
                rod(-2.0, 2.0),
                across(&rod_at(-2.0, 2.0, d)),
                4.0 * PI,
                4.0 * PI,
                16.0 / 3.0,
            ),
            (
                "A's cap",
                rod(d, 2.0),
                across(&rod(-2.0, 2.0)),
                v(d),
                4.0 * PI,
                beyond(d),
            ),
            (
                "B's cap",
                rod(-2.0, 2.0),
                across(&rod(d, 2.0)),
                4.0 * PI,
                v(d),
                beyond(d),
            ),
            (
                "both caps",
                rod(d, 2.0),
                across(&rod(d, 2.0)),
                v(d),
                v(d),
                both(d),
            ),
        ];
        let mut single_cap_builds = 0;
        for (what, a, b, va, vb, cap) in poses {
            for (pose, a, b) in [
                ("direct", a.clone(), b.clone()),
                ("re-posed", repose(&a), repose(&b)),
            ] {
                let (a, b) = (finished("A", a, tol), finished("B", b, tol));
                for (order, x, y, vx, vy) in [("A, B", &a, &b, va, vb), ("B, A", &b, &a, vb, va)] {
                    for (op, r, closed) in [
                        ("∪", topo::union(x, y, tol), vx + vy - cap),
                        ("∩", topo::intersect(x, y, tol), cap),
                        ("∖", topo::subtract(x, y, tol), vx - cap),
                    ] {
                        let cut = format!("{what} δ = {d:e}, {pose} ({order}), {op}");
                        let seam = what.ends_with("seam");
                        if d == 1e-8 {
                            // The witness band's escalation edge.
                            let decision = r
                                .as_ref()
                                .err()
                                .and_then(topo::BooleanError::escalated)
                                .map(|(decision, _)| decision);
                            if seam {
                                // The node stands `δ` off the seam: its
                                // placement in the seam's face.
                                assert!(
                                    matches!(
                                        decision,
                                        Some(topo::BooleanDecision::Containment { .. })
                                    ),
                                    "{cut}: the node's placement in band, got {r:?}"
                                );
                                continue;
                            }
                            if what == "both caps" {
                                // A rim's placement `δ` off its boundary, or
                                // the two caps' sectors a band apart.
                                assert!(
                                    matches!(
                                        decision,
                                        Some(
                                            topo::BooleanDecision::Containment { .. }
                                                | topo::BooleanDecision::Coincidence(
                                                    topo::Coincide::Sectors
                                                        | topo::Coincide::SectorSide,
                                                    _
                                                )
                                        )
                                    ),
                                    "{cut}: a rim or the caps' sectors in band, got {r:?}"
                                );
                                continue;
                            }
                            // A single cap: its rim's placement in the
                            // partner's face, `δ` off its boundary, or the
                            // `2δ` chord the cap's plane cuts on the
                            // partner's wall, whose faces cross square
                            // across an arm of `δ`, lands either side of
                            // the edge by its rounding.
                            if r.is_err() {
                                assert!(
                                    matches!(
                                        decision,
                                        Some(topo::BooleanDecision::Containment { .. })
                                    ) || chord_arm_refused(&r),
                                    "{cut}: the rim's placement or the chord's arm in band, got \
                                     {r:?}"
                                );
                                continue;
                            }
                            single_cap_builds += 1;
                        }
                        if seam {
                            // The arcs from each pierce to the node, `2δ`
                            // long at a dihedral of `δ`, described by the
                            // two walls: too nearly tangent to certify.
                            assert!(
                                transversality_refused(&r),
                                "{cut}: the arcs to the node refuse their transversality, got \
                                 {r:?}"
                            );
                            continue;
                        }
                        let Ok(BooleanResult::Body(out)) = r else {
                            panic!("{cut}: builds, got {r:?}");
                        };
                        let m = topo::mass_properties(
                            &out.body,
                            tol,
                            topo::test_support::pinned_resolution(tol),
                        )
                        .unwrap();
                        assert!(
                            (m.enclosure.volume - closed).abs() <= m.enclosure.volume_pad + 1e-9,
                            "{cut}: volume {} ± {}, want {closed}",
                            m.enclosure.volume,
                            m.enclosure.volume_pad
                        );
                    }
                }
            }
        }
        if d == 1e-8 {
            assert!(
                single_cap_builds > 0,
                "a single cap 1e-8 off builds in at least one pose and order"
            );
        }
    }
}

/// **A single cap just past the band builds as the parting leaves it**:
/// A's or B's cap `δ = √(2·c·K·ε)` off the other rod's axis, `c` 1.1,
/// 1.2 and 1.3. The cap's rim arcs from each pierce to
/// the node lie within about `δ²/2 = c·K·ε` of the other rod's wall,
/// in band of it, and the arc's two faces leave it on opposite sides of
/// the wall: the parting's gate reads that as the arc not lying in the
/// wall (`Crossed`), the wall's side read at its carrier's foot, and
/// leaves it alone. Every op, both orders and both poses, at
/// every ε: no cell refuses at the parting (`EdgeInFace`), and each
/// that builds is at its closed form. At ε 1e-9 and 1e-6 every cell
/// builds; at 1e-12 the merge refuses some, as it does without the
/// parting. At `δ = 1e-4`, short of `√(2·K·ε)`, a cell that keeps the
/// lune between the rim and the wall ([`keeps_the_lune`]) refuses it at
/// tier 3, `5e-9` wide: in band at the witness ε, in the zero at 1e-6.
#[test]
fn a_single_cap_just_past_the_band_builds_as_the_parting_leaves_it() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    // At ε 1e-9 and coarser every cell builds; at 1e-12 the merge
    // refuses some.
    let at_witness = band.zero() >= 1e-9;
    let across = |b: &Body<f64>| spin(b, Vec3::new(1.0, 0.0, 0.0), -PI / 2.0);
    let v = |d: f64| PI * (2.0 - d);
    let beyond = |d: f64| {
        let s = (1.0 - d * d).sqrt();
        2.0 * (s.powi(3) / 3.0 - d * d.acos() + s)
    };
    let ds = [1.1, 1.2, 1.3]
        .map(|c: f64| (2.0 * c * band.escalate()).sqrt())
        .into_iter()
        .chain([1e-4]);
    for d in ds {
        for (what, a, b, va, vb) in [
            (
                "A's cap",
                rod(d, 2.0),
                across(&rod(-2.0, 2.0)),
                v(d),
                4.0 * PI,
            ),
            (
                "B's cap",
                rod(-2.0, 2.0),
                across(&rod(d, 2.0)),
                4.0 * PI,
                v(d),
            ),
        ] {
            let cap = beyond(d);
            for (pose, a, b) in [
                ("direct", a.clone(), b.clone()),
                ("re-posed", repose(&a), repose(&b)),
            ] {
                let (a, b) = (finished("A", a, tol), finished("B", b, tol));
                for (order, x, y, vx, vy) in [("A, B", &a, &b, va, vb), ("B, A", &b, &a, vb, va)] {
                    for (op, r, closed) in [
                        ("∪", topo::union(x, y, tol), vx + vy - cap),
                        ("∩", topo::intersect(x, y, tol), cap),
                        ("∖", topo::subtract(x, y, tol), vx - cap),
                    ] {
                        let cut = format!("{what} δ = {d:e}, {pose} ({order}), {op}");
                        if d == 1e-4 && at_witness && keeps_the_lune(what, order, op) {
                            let zero = d * d / 2.0 <= band.zero();
                            assert!(narrow(&r, zero), "{cut}: the cap's lune, got {r:?}");
                            continue;
                        }
                        let out = match r {
                            Ok(BooleanResult::Body(out)) => out,
                            Err(e) if !at_witness => {
                                assert!(
                                    !matches!(e, topo::BooleanError::EdgeInFace { .. }),
                                    "{cut}: the parting refuses, {e:?}"
                                );
                                continue;
                            }
                            r => panic!("{cut}: builds, got {r:?}"),
                        };
                        let m = topo::mass_properties(
                            &out.body,
                            tol,
                            topo::test_support::pinned_resolution(tol),
                        )
                        .unwrap();
                        assert!(
                            (m.enclosure.volume - closed).abs() <= m.enclosure.volume_pad + 1e-9,
                            "{cut}: volume {} ± {}, want {closed}",
                            m.enclosure.volume,
                            m.enclosure.volume_pad
                        );
                    }
                }
            }
        }
    }
}

/// **A pierce whose branch the sweep did not record reads the pierced
/// wall's tangent plane, and lies flat in it.** With every recorded
/// branch forgotten ([`topo::forget_branches`]), A's cap `30·escalate` off
/// the station reads its pierces on B's wall's tangent plane: A's wall
/// sector there has both bounds tied with that plane at first order, a
/// curved sector flat on the pierced face that the glue door did not
/// glue, which refuses `CurvedBooleanUnsupported` on A's wall, the
/// piercing face (`vtxfac::unglued_flat_sector`, C8). Read against the
/// recorded bisector plane instead, it builds.
#[test]
fn a_pierce_with_no_recorded_branch_lies_flat_in_the_tangent_plane() {
    let tol = Tol::witness();
    let d = 30.0 * geom_core::Band::linear(tol).unwrap().escalate();
    let across = |b: &Body<f64>| spin(b, Vec3::new(1.0, 0.0, 0.0), -PI / 2.0);
    let (a, b) = (
        finished("A", rod(d, 2.0), tol),
        finished("B", across(&rod(-2.0, 2.0)), tol),
    );
    topo::forget_branches(true);
    let forgotten = topo::intersect(&a, &b, tol);
    topo::forget_branches(false);
    let walls: Vec<_> = a
        .faces()
        .map(|(k, _)| k)
        .filter(|&k| a.face_surface(k).unwrap().kind() == geom::SurfaceKind::Cylinder)
        .collect();
    assert!(
        matches!(
            forgotten,
            Err(topo::BooleanError::CurvedBooleanUnsupported {
                operand: topo::Operand::A,
                face,
                kind: geom::SurfaceKind::Cylinder,
            }) if walls.contains(&face)
        ),
        "no record: A's wall sector flat on B's tangent plane, unglued, got {forgotten:?}"
    );
    let recorded = topo::intersect(&a, &b, tol);
    assert!(
        matches!(recorded, Ok(BooleanResult::Body(_))),
        "the record: builds, got {recorded:?}"
    );
}

/// **A branch capped off the station builds with its seam at the node's
/// angle**: the branch rod capped `10·√band` off the axes' meeting point
/// (`1e-3` at the witness band), its seam turned onto the node's
/// meridian, builds at its closed form in every operation. Capped at the
/// station itself its rim's vertex stands on the node, the tee's row
/// (`the_tee_and_the_capped_cross_build_with_a_rim_through_the_nodes`).
#[test]
fn a_branch_capped_off_the_station_builds_with_its_seam_at_the_nodes_angle() {
    let tol = Tol::witness();
    let across = |b: &Body<f64>| spin(b, Vec3::new(1.0, 0.0, 0.0), -PI / 2.0);
    let dz = 10.0 * geom_core::Band::linear(tol).unwrap().escalate().sqrt();
    let (a, b) = (
        finished("A", rod_at(dz, 2.0, 0.0), tol),
        finished("B", across(&rod(-2.0, 2.0)), tol),
    );
    let s = (1.0 - dz * dz).sqrt();
    let cap = 2.0 * (s.powi(3) / 3.0 - dz * dz.acos() + s);
    let (va, vb) = (PI * (2.0 - dz), 4.0 * PI);
    for (op, r, want) in [
        ("∪", topo::union(&a, &b, tol), va + vb - cap),
        ("∩", topo::intersect(&a, &b, tol), cap),
        ("A∖B", topo::subtract(&a, &b, tol), va - cap),
        ("B∖A", topo::subtract(&b, &a, tol), vb - cap),
    ] {
        let Ok(BooleanResult::Body(out)) = r else {
            panic!("capped {dz:e} off, {op}: builds, got {r:?}");
        };
        // Its cap's lunes are the mesh's
        // (`work/tesslane/a-thin-arc-bounded-face-refuses-as-corrupt-geometry-at-a-coarse-delta.md`).
        let m = topo::mass_properties(&out.body, tol, topo::test_support::pinned_resolution(tol))
            .unwrap();
        assert!(
            (m.enclosure.volume - want).abs() <= m.enclosure.volume_pad + 1e-9,
            "capped {dz:e} off, {op}: volume {} ± {}, want {want}",
            m.enclosure.volume,
            m.enclosure.volume_pad
        );
    }
}

/// **At oblique angles a seam near a node builds past `√band`**: A's
/// seam turned `δ` off a node, at 35° with `r = 1` and at 60° with
/// `r = 0.5`, crosses the partner wall at two pierces that read it
/// through their bisector plane. At `3·√band` and `5·√band` every
/// operation builds at its closed form (two equal cylinders at `θ` share
/// `16r³/(3 sin θ)`). At `δ = √band` the arcs from each pierce to the
/// node, described by the two walls, cross at an angle in the band
/// (`Transversality` escalated, margin `4.7e-9` at 35° and `1.65e-9` at
/// 60°, ε 1e-9), and every operation refuses its certification
/// (`work/sectarms/an-edge-within-root-band-of-a-tangency-node-has-its-transversality-escalate.md`).
/// Every operation, both operand orders.
#[test]
fn an_oblique_seam_near_a_node_builds() {
    let tol = Tol::witness();
    let root = geom_core::Band::linear(tol).unwrap().escalate().sqrt();
    for (deg, r) in [(35.0_f64, 1.0), (60.0, 0.5)] {
        for k in [1.0, 3.0, 5.0] {
            let delta = k * root;
            let a = spin(&cyl(r, H), Vec3::new(0.0, 0.0, 1.0), delta);
            let b = spin(
                &spin(&cyl(r, H), Vec3::new(0.0, 0.0, 1.0), PHI),
                Vec3::new(1.0, 0.0, 0.0),
                deg.to_radians(),
            );
            let (a, b) = (finished("A", a, tol), finished("B", b, tol));
            for (order, x, y) in [("A, B", &a, &b), ("B, A", &b, &a)] {
                // Two equal cylinders at `θ` share `16r³/(3 sin θ)`, and
                // each rod is `2H` long, past that shared piece.
                let rod = PI * r * r * 2.0 * H;
                let shared = 16.0 * r.powi(3) / (3.0 * deg.to_radians().sin());
                for (op, got, closed) in [
                    ("∪", topo::union(x, y, tol), 2.0 * rod - shared),
                    ("∩", topo::intersect(x, y, tol), shared),
                    ("∖", topo::subtract(x, y, tol), rod - shared),
                ] {
                    let what = format!("{deg}°, r = {r}, δ = {delta:e} ({order}), {op}");
                    if k == 1.0 {
                        assert!(
                            transversality_refused(&got),
                            "{what}: the arcs to the node refuse their transversality, got {got:?}"
                        );
                    } else {
                        let Ok(BooleanResult::Body(out)) = got else {
                            panic!("{what}: builds, got {got:?}");
                        };
                        assert_volume(&out.body, closed, &what);
                    }
                }
            }
        }
    }
}

/// A brick less a unit rod through it, its seam turned [`PHI`]: a bore,
/// the wall's face bounding the brick's material away from its axis.
fn bored(brick: [(f64, f64); 3], rod: Body<f64>) -> Body<f64> {
    let tol = Tol::witness();
    let brick = finished(
        "the brick",
        sweep::test_support::brick::<f64>(brick[0], brick[1], brick[2], tol),
        tol,
    );
    bored_from(brick, rod)
}

/// `brick` less `rod`.
fn bored_from(brick: topo::AtRestBody<f64>, rod: Body<f64>) -> Body<f64> {
    let tol = Tol::witness();
    topo::subtract(&brick, &finished("the rod", rod, tol), tol)
        .expect("the bore")
        .body()
        .expect("the bore is a body")
        .body
        .clone()
        .into_body()
}

/// A unit rod about `y`, half-length `h`, its seam turned [`PHI`].
fn rod_y(h: f64) -> Body<f64> {
    spin(
        &spin(&cyl(1.0, h), Vec3::new(0.0, 0.0, 1.0), PHI),
        Vec3::new(1.0, 0.0, 0.0),
        PI / 2.0,
    )
}

/// A built body's volume against `want`: within its certified bracket,
/// and within its mesh's chordal deficit of the mesh's enclosed volume,
/// `δ ·` the body's surface area at `δ = 2e-3`
/// (`mesh::validate::check_volume`, whose doc carries the argument), an
/// oracle independent of the quadrature. Every row that reads it holds
/// within that bound; a fitted fraction of the volume is not read, since
/// a prism inscribed at δ passes one by itself.
fn assert_volume(body: &topo::AtRestBody<f64>, want: f64, what: &str) {
    let tol = Tol::witness();
    let m = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol)).unwrap();
    assert!(
        (m.enclosure.volume - want).abs() <= m.enclosure.volume_pad + 1e-9,
        "{what}: volume {} ± {}, want {want}",
        m.enclosure.volume,
        m.enclosure.volume_pad
    );
    let mesh = mesh::tessellate(body, 2e-3, tol).expect("the result tessellates");
    // Where two solids of the result touch at a node their faces there
    // are tangent, and a chord beside the node closes a triangle on
    // each: a mesh edge four triangles hold, which the at-rest body has
    // no counterpart of. One solid is held watertight.
    if body.solids().count() == 1
        && let Err(e) = mesh::validate::check_mesh(&mesh)
    {
        panic!("{what}: a watertight mesh, got {e:?}");
    }
    mesh::validate::check_volume(&mesh, want, m.enclosure.surface_area, 2e-3)
        .unwrap_or_else(|e| panic!("{what}: the mesh's volume against the body's, {e:?}"));
}

/// **Two crossing bores build every operation**: each brick's wall
/// bounds its material away from its axis, so round each node A's
/// sectors outside B and B's inside A are both those about `±â₂`, the
/// ring the node mints. `A` is `[−2, 2]³` bored about `z`, `B` is
/// `[−1.5, 1.5] × [−3, 3] × [−1.5, 1.5]` bored about `y`, both bores of
/// unit radius through the origin; their common box is `3 × 4 × 3`,
/// which holds the bores `3π` and `4π` of it and their Steinmetz `16/3`
/// whole, so `∩ = 36 − 7π + 16/3`. Both operand orders and the re-posed
/// twin, against the closed forms and the mesh.
#[test]
fn two_crossing_bores_build_every_operation_at_the_closed_forms() {
    let tol = Tol::witness();
    let a = bored(
        [(-2.0, 2.0), (-2.0, 2.0), (-2.0, 2.0)],
        spin(&cyl(1.0, 3.0), Vec3::new(0.0, 0.0, 1.0), PHI),
    );
    let b = bored([(-1.5, 1.5), (-3.0, 3.0), (-1.5, 1.5)], rod_y(4.0));
    let (va, vb) = (64.0 - 4.0 * PI, 54.0 - 6.0 * PI);
    let cap = 36.0 - 7.0 * PI + 16.0 / 3.0;
    for (pose, a, b) in [
        ("direct", a.clone(), b.clone()),
        ("re-posed", repose(&a), repose(&b)),
    ] {
        let (a, b) = (finished("A", a, tol), finished("B", b, tol));
        for (order, x, y, vx, vy) in [("A, B", &a, &b, va, vb), ("B, A", &b, &a, vb, va)] {
            for (op, r, want) in [
                ("∪", topo::union(x, y, tol), vx + vy - cap),
                ("∩", topo::intersect(x, y, tol), cap),
                ("∖", topo::subtract(x, y, tol), vx - cap),
            ] {
                let what = format!("{pose} ({order}), {op}");
                let Ok(BooleanResult::Body(out)) = r else {
                    panic!("{what}: two crossing bores build, got {r:?}");
                };
                assert_volume(&out.body, want, &what);
            }
        }
    }
}

/// **A rod against a bore builds every operation.** The rod's face
/// bounds its material on its axis's side and the bore's away from it,
/// so round each node A's sectors and B's sectors inside the other's
/// material are the same ones, those about the rod's axis: the node's
/// ring spans them on both walls, A's struts standing In. The rod runs
/// along `y` turned about `x` to make `θ` with the bore's axis `z`, the
/// bore the brick `[−2, 2]³` less a unit rod about `z`.
///
/// - At right angles, in closed form: the rod's piece in the brick
///   holds the bicylinder whole, so `∩ = 4π − 16/3`, `∪ = 64 + 16/3`,
///   `rod ∖ bore = 4π + 16/3`, `bore ∖ rod = 64 − 8π + 16/3`.
/// - At every angle, by inclusion–exclusion within the certified
///   brackets, anchored on the operands' own closed forms `8π` and
///   `64 − 4π`, and each volume within half a percent of its mesh's.
/// - Shape: `∪` is one shell touching itself at both nodes (two
///   valence-2 vertices at each, one per cone), passing 3′; `∩` is two
///   solids touching at the nodes, its 3′ the census lane's frontier
///   and only it; `rod ∖ bore` and `bore ∖ rod` have one valence-4
///   vertex at each node and pass 3′, `bore ∖ rod` one solid and
///   `rod ∖ bore` three where the rod is steep (its piece in the hole
///   walled off from its ends by the brick) and one where it is
///   shallow (the hole's mouths join them).
///
/// Both operand orders and the re-posed twin.
#[test]
fn a_rod_against_a_bore_builds_every_operation() {
    let tol = Tol::witness();
    let measure = |b: &topo::AtRestBody<f64>| {
        let m = topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)).unwrap();
        (m.enclosure.volume, m.enclosure.volume_pad)
    };
    let bore = bored(
        [(-2.0, 2.0), (-2.0, 2.0), (-2.0, 2.0)],
        spin(&cyl(1.0, 3.0), Vec3::new(0.0, 0.0, 1.0), PHI),
    );
    let rod_at = |deg: f64| {
        spin(
            &rod_y(4.0),
            Vec3::new(1.0, 0.0, 0.0),
            PI / 2.0 - deg.to_radians(),
        )
    };
    let at_origin = [1.0, -1.0].map(|x| Point3::new(x, 0.0, 0.0));
    let r = geom_core::Affine3::rotation_about_axis(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 2.0, 3.0).normalize(),
        0.7,
    );
    let place =
        geom_core::Affine3::from_parts(r.linear, r.translation + Vec3::new(0.3, -0.45, 0.6));
    /// A pose: its name, the rod, the bored brick, the nodes, whether it
    /// is square, and how many solids `rod ∖ bore` holds.
    type Pose = (String, Body<f64>, Body<f64>, [Point3<f64>; 2], bool, usize);
    // Steep, the rod's piece in the hole is walled off from its ends by
    // the brick; shallow, the hole's mouths join them.
    let rod_pieces = |deg: f64| if (55.0..=125.0).contains(&deg) { 3 } else { 1 };
    let mut poses: Vec<Pose> = [90.0_f64, 60.0, 35.0, 150.0]
        .into_iter()
        .map(|deg| {
            (
                format!("{deg}°"),
                rod_at(deg),
                bore.clone(),
                at_origin,
                deg == 90.0,
                rod_pieces(deg),
            )
        })
        .collect();
    poses.push((
        "90°, re-posed".to_string(),
        repose(&rod_at(90.0)),
        repose(&bore),
        at_origin.map(|n| place.transform_point(n)),
        true,
        rod_pieces(90.0),
    ));
    let bicylinder = 16.0 / 3.0;
    for (what, rod, bore, nodes, square, pieces) in poses {
        let (rod, bore) = (
            finished("the rod", rod, tol),
            finished("the bore", bore, tol),
        );
        let (vr, vb) = (measure(&rod), measure(&bore));
        let close = |got: (f64, f64), want: f64, pad: f64, what: &str| {
            assert!(
                (got.0 - want).abs() <= got.1 + pad + 1e-9,
                "{what}: volume {} ± {}, want {want} ± {pad}",
                got.0,
                got.1
            );
        };
        // The rod `|y| ≤ 4` of radius 1, the brick less a unit bore
        // through it.
        close(vr, 8.0 * PI, 0.0, &format!("{what}, the rod"));
        close(vb, 64.0 - 4.0 * PI, 0.0, &format!("{what}, the bore"));
        let rb = built(
            topo::subtract(&rod, &bore, tol),
            nodes,
            &format!("{what}, rod ∖ bore"),
        );
        let br = built(
            topo::subtract(&bore, &rod, tol),
            nodes,
            &format!("{what}, bore ∖ rod"),
        );
        let (vrb, vbr) = (measure(&rb.body), measure(&br.body));
        let mut vis = Vec::new();
        for (order, x, y) in [("rod, bore", &rod, &bore), ("bore, rod", &bore, &rod)] {
            let cut = |op: &str| format!("{what} ({order}), {op}");
            let i = built(topo::intersect(x, y, tol), nodes, &cut("∩"));
            let u = built(topo::union(x, y, tol), nodes, &cut("∪"));
            let (vi, vu) = (measure(&i.body), measure(&u.body));
            close(
                (vu.0 + vi.0, vu.1 + vi.1),
                vr.0 + vb.0,
                vr.1 + vb.1,
                &cut("∪ + ∩"),
            );
            if square {
                // At right angles the rod's piece in the brick, `4π`,
                // holds the bicylinder whole.
                close(vi, 4.0 * PI - bicylinder, 0.0, &cut("∩, closed form"));
                close(vu, 64.0 + bicylinder, 0.0, &cut("∪, closed form"));
            }
            for (got, op) in [(&i, "∩"), (&u, "∪")] {
                mesh_agrees(&got.body, tol, &cut(op));
            }
            assert_eq!(
                (u.solids, u.body.shells().count(), &u.at_nodes),
                (1, 1, &[vec![2, 2], vec![2, 2]]),
                "{}: one shell touching itself at both nodes",
                cut("∪")
            );
            assert_eq!(
                (i.solids, &i.at_nodes),
                (2, &[vec![2, 2], vec![2, 2]]),
                "{}: two solids, one vertex per cone",
                cut("∩")
            );
            assert!(
                i.three_prime
                    .as_ref()
                    .is_err_and(|errs| only_curved_within_reach(&i.body, errs)),
                "{}: the census lane's frontier, and only it: {:?}",
                cut("∩"),
                i.three_prime
            );
            assert!(
                u.three_prime.is_ok(),
                "{}: 3′ {:?}",
                cut("∪"),
                u.three_prime
            );
            vis.push(vi);
        }
        for vi in vis {
            close(
                vrb,
                vr.0 - vi.0,
                vr.1 + vi.1,
                &format!("{what}, rod ∖ bore"),
            );
            close(
                vbr,
                vb.0 - vi.0,
                vb.1 + vi.1,
                &format!("{what}, bore ∖ rod"),
            );
        }
        if square {
            close(
                vrb,
                4.0 * PI + bicylinder,
                0.0,
                &format!("{what}, rod ∖ bore, closed form"),
            );
            close(
                vbr,
                64.0 - 8.0 * PI + bicylinder,
                0.0,
                &format!("{what}, bore ∖ rod, closed form"),
            );
        }
        for (got, op, solids) in [(&rb, "rod ∖ bore", pieces), (&br, "bore ∖ rod", 1)] {
            let cut = format!("{what}, {op}");
            mesh_agrees(&got.body, tol, &cut);
            assert_eq!(
                (got.solids, &got.at_nodes),
                (solids, &[vec![4], vec![4]]),
                "{cut}: its solids, valence 4 at each node"
            );
            assert!(got.three_prime.is_ok(), "{cut}: 3′ {:?}", got.three_prime);
        }
    }
}

/// A built body's measured volume against its mesh's enclosed volume,
/// within the mesh's chordal deficit, `δ ·` the body's surface area at
/// `δ = 2e-3` (`mesh::validate::check_volume`), as [`assert_volume`]
/// reads it: volume only, since the results pinch at the nodes.
fn mesh_agrees(body: &topo::AtRestBody<f64>, tol: Tol, what: &str) {
    let mesh = mesh::tessellate(body, 2e-3, tol).expect("the result tessellates");
    let m = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap_or_else(|e| panic!("{what}: the body's mass properties, {e:?}"));
    mesh::validate::check_volume(&mesh, m.enclosure.volume, m.enclosure.surface_area, 2e-3)
        .unwrap_or_else(|e| panic!("{what}: the mesh's volume against the body's, {e:?}"));
}

/// **Two crossing bores at a slant, one of them turned inside its brick**:
/// `A` is `[−2, 2]³` bored about `z`, `B` the brick
/// `[−1.5, 1.5] × [−3, 3] × [−1.5, 1.5]` bored along `y` turned about `x`
/// to make `θ` with `z`, so B's bore leaves its brick through the sides.
/// Every operation builds, both operand orders, and the re-posed twin:
///
/// - `∪` and `∩` are one solid with one valence-4 vertex at each node,
///   and pass 3′ on their own records;
/// - `A∖B` is **one solid pinched to itself at both nodes** — the pieces
///   in B's bore join the frame round it through the bore's exits — each
///   node two valence-2 vertices of one shell, one per cone, the pinch's
///   two sides touching within the shell (D1: a piece that touches itself
///   stays one solid), and it passes 3′ on its own records;
/// - `B∖A` is four solids touching at the nodes, its 3′ the census
///   lane's frontier alone.
///
/// The volumes close under inclusion–exclusion (`∪ + ∩ = V_A + V_B`,
/// `A∖B = V_A − ∩`, `B∖A = V_B − ∩`) within the certified brackets, and
/// each sits within half a percent of its mesh's enclosed volume. The
/// mesh is held to volume alone here: at a pinch the two cones' faces are
/// tangent at the node, and a coarse mesh closes one chord beside it on
/// both, an edge four triangles hold that the body has no counterpart of.
#[test]
fn slanted_bores_build_every_operation_one_difference_pinched_to_itself() {
    let tol = Tol::witness();
    let measure = |b: &topo::AtRestBody<f64>| {
        let m = topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)).unwrap();
        (m.enclosure.volume, m.enclosure.volume_pad)
    };
    let a0 = bored(
        [(-2.0, 2.0), (-2.0, 2.0), (-2.0, 2.0)],
        spin(&cyl(1.0, 3.0), Vec3::new(0.0, 0.0, 1.0), PHI),
    );
    let tilted = |deg: f64| {
        let phi = PI / 2.0 - deg.to_radians();
        bored(
            [(-1.5, 1.5), (-3.0, 3.0), (-1.5, 1.5)],
            spin(&rod_y(8.0), Vec3::new(1.0, 0.0, 0.0), phi),
        )
    };
    let mut poses = Vec::new();
    for deg in [60.0_f64, 35.0, 150.0, 12.0, 3.0] {
        poses.push((
            format!("{deg}°"),
            a0.clone(),
            tilted(deg),
            [1.0, -1.0].map(|x| Point3::new(x, 0.0, 0.0)),
        ));
    }
    let r = geom_core::Affine3::rotation_about_axis(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 2.0, 3.0).normalize(),
        0.7,
    );
    let place =
        geom_core::Affine3::from_parts(r.linear, r.translation + Vec3::new(0.3, -0.45, 0.6));
    poses.push((
        "35°, re-posed".to_string(),
        repose(&a0),
        repose(&tilted(35.0)),
        [1.0, -1.0].map(|x| place.transform_point(Point3::new(x, 0.0, 0.0))),
    ));
    for (what, a, b, nodes) in poses {
        let (a, b) = (finished("A", a, tol), finished("B", b, tol));
        let (va, vb) = (measure(&a), measure(&b));
        for (order, x, y, (vx, vy), self_pinched) in [
            ("A, B", &a, &b, (va, vb), true),
            ("B, A", &b, &a, (vb, va), false),
        ] {
            let cut = |op: &str| format!("{what} ({order}), {op}");
            let i = built(topo::intersect(x, y, tol), nodes, &cut("∩"));
            let u = built(topo::union(x, y, tol), nodes, &cut("∪"));
            let d = built(topo::subtract(x, y, tol), nodes, &cut("∖"));
            let (vi, vu, vd) = (measure(&i.body), measure(&u.body), measure(&d.body));
            let close = |got: f64, want: f64, pad: f64, op: &str| {
                assert!(
                    (got - want).abs() <= pad + 1e-9,
                    "{}: volume {got}, want {want} ± {pad}",
                    cut(op)
                );
            };
            close(vu.0 + vi.0, vx.0 + vy.0, vu.1 + vi.1 + vx.1 + vy.1, "∪ + ∩");
            close(vd.0, vx.0 - vi.0, vd.1 + vx.1 + vi.1, "∖");
            for (got, op) in [(&i, "∩"), (&u, "∪"), (&d, "∖")] {
                mesh_agrees(&got.body, tol, &cut(op));
            }
            for (got, op) in [(&i, "∩"), (&u, "∪")] {
                assert_eq!(got.solids, 1, "{}: one solid", cut(op));
                assert_eq!(
                    got.at_nodes,
                    [vec![4], vec![4]],
                    "{}: valence 4 at each node",
                    cut(op)
                );
                assert!(
                    got.three_prime.is_ok(),
                    "{}: 3′ {:?}",
                    cut(op),
                    got.three_prime
                );
            }
            assert_eq!(
                d.at_nodes,
                [vec![2, 2], vec![2, 2]],
                "{}: each node two valence-2 vertices, one per cone",
                cut("∖")
            );
            if self_pinched {
                assert_eq!(
                    (d.solids, d.body.shells().count()),
                    (1, 1),
                    "{}: one solid, one shell, pinched to itself",
                    cut("∖")
                );
                assert!(
                    d.three_prime.is_ok(),
                    "{}: 3′ {:?}",
                    cut("∖"),
                    d.three_prime
                );
            } else {
                assert_eq!(d.solids, 4, "{}: four solids", cut("∖"));
                assert!(
                    d.three_prime
                        .as_ref()
                        .err()
                        .is_some_and(|errs| only_curved_within_reach(&d.body, errs)),
                    "{}: the census lane's frontier alone: {:?}",
                    cut("∖"),
                    d.three_prime
                );
            }
        }
    }
}

/// **A pair that is no node's keeps its own route**: a pin of radius 0.9
/// in a unit bore, tilted `α` about `x`, its wall nearly parallel to the
/// bore's and never meeting it. The node pass reads every wall pair whose
/// boxes overlap, so a reading that refuses for such a pair (here the
/// parallelism, in band) must pre-empt nothing: at every `α` and every
/// operation the boolean answers what its own route does, the body, and
/// never the node reading's escalation. At the witness band and `α = 3e-9`
/// the tilt across the operation's region (`7e-9`) is in band, so the two
/// walls' section is not read, and the two faces clear the pair.
#[test]
fn a_tilted_pin_in_a_bore_keeps_its_own_route() {
    let tol = Tol::witness();
    let hole = bored(
        [(-2.0, 2.0), (-2.0, 2.0), (-2.0, 2.0)],
        spin(&cyl(1.0, 3.0), Vec3::new(0.0, 0.0, 1.0), PHI),
    );
    for alpha in [0.0_f64, 1e-11, 3e-10, 3e-9] {
        let pin = spin(
            &spin(&cyl(0.9, 3.0), Vec3::new(0.0, 0.0, 1.0), PHI),
            Vec3::new(1.0, 0.0, 0.0),
            alpha,
        );
        let (a, b) = (
            finished("the bore", hole.clone(), tol),
            finished("the pin", pin, tol),
        );
        for (op, r) in [
            ("∪", topo::union(&a, &b, tol)),
            ("∩", topo::intersect(&a, &b, tol)),
            ("bore ∖ pin", topo::subtract(&a, &b, tol)),
            ("pin ∖ bore", topo::subtract(&b, &a, tol)),
        ] {
            let what = format!("α = {alpha:e}, {op}");
            assert!(r.is_ok(), "{what}: builds, got {r:?}");
        }
    }
}

/// **A rod turned within a hair of its bore's axis answers the same in
/// either operand order.** At `θ` this small the rod's wall lies within
/// the band of the bore's along its whole length. Its rulings and the
/// bore's are read as two lines where they can meet, their overlap
/// (`geom_brep::curve_pair`'s line pose): the bore's block is four metres
/// deep, so over it a `1e-8°` tilt moves the rod's ruling `7e-10` from
/// the bore's, within the zero band, whichever of the two the sweep split
/// and however. The orders agree on the outcome, and on the decision and
/// margin of an escalation, at every band; which poses build is the
/// band's.
///
/// At the default band:
///
/// - the rod along `y` turned to `1e-9°` or `1e-8°` builds alike in ∩ and
///   ∪: within the block it lies within `7e-10` of the bore, so it is
///   glued, as at `1e-9°` (until 2026-10-15 the `1e-8°` pose escalated
///   alike, the tilt levered by the rod's whole eight metres, and by the
///   split's pieces in one order: the lever was how the sweep split the
///   edge, not where the lines can meet);
/// - the rod about `z` tilted `1e-8°` builds alike, its seam on the
///   tilt's plane (turned `0` or `π`) or a quarter turn off it;
/// - at `1e-7°` both orders escalate on one margin, but at two
///   decisions, which this row does not hold alike
///   (`work/tang/a-glued-rod-answers-differently-by-order-off-the-pinned-angles.md`).
///
/// At `1e-12` every pose but the rod along `y` at `1e-9°` escalates
/// `Coincidence(Section, Moot)` on `geom::CarrierRead::Straddle`, its margin
/// an enclosure, in both operations and both orders, the enclosures
/// differing by order.
#[test]
fn a_rod_glued_in_its_bore_answers_alike_in_either_order() {
    // Pinned red: the section straddle escalates on an enclosure, which the
    // row's comparison cannot read
    // (`work/sectarms/a-glued-rod-escalates-a-section-straddle-at-1e-12-since-the-cylinder-node-listing`).
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &[test_utils::least_eps()],
        "the glued rod",
        &[
            "Coincidence(Section, Moot)",
            geom::CarrierRead::Straddle.key(),
            "Enclosure",
        ],
        a_rod_glued_in_its_bore_answers_alike_in_either_order_row,
    );
}

/// The row [`a_rod_glued_in_its_bore_answers_alike_in_either_order`] runs, under its pin.
fn a_rod_glued_in_its_bore_answers_alike_in_either_order_row() {
    let tol = Tol::witness();
    let default_band = tol.eps() == geom_core::tolerance::DEFAULT_EPS;
    let bore = finished(
        "the bore",
        bored(
            [(-2.0, 2.0), (-2.0, 2.0), (-2.0, 2.0)],
            spin(&cyl(1.0, 3.0), Vec3::new(0.0, 0.0, 1.0), PHI),
        ),
        tol,
    );
    /// An outcome as the orders are compared: a volume, an escalation's
    /// decision and margin, or another refusal's kind.
    #[derive(Debug)]
    enum Outcome {
        Built(f64, f64),
        Escalated(String, f64),
        /// The refusal's kind, and whether it is a pcurve certificate's.
        Refused(String, bool),
    }
    let outcome = |r: Result<BooleanResult<f64>, topo::BooleanError>| match r {
        Ok(BooleanResult::Body(out)) => {
            let m =
                topo::mass_properties(&out.body, tol, topo::test_support::pinned_resolution(tol))
                    .unwrap();
            Outcome::Built(m.enclosure.volume, m.enclosure.volume_pad)
        }
        Ok(_) => Outcome::Built(0.0, 0.0),
        Err(e) => {
            if let Some((decision, diag)) = e.escalated() {
                let margin = diag
                    .margin
                    .diagnostic_f64_for_error_text()
                    .value()
                    .unwrap_or_else(|| panic!("an f64 margin: {decision:?} {diag:?}"));
                return Outcome::Escalated(format!("{decision:?}"), margin);
            }
            let text = format!("{e:?}");
            Outcome::Refused(
                text.split([' ', '{', '(']).next().unwrap().to_string(),
                text.contains("Certify {") && text.contains("ResidualExceeded"),
            )
        }
    };
    let tilted = |rod: Body<f64>, deg: f64| {
        finished(
            "the rod",
            spin(&rod, Vec3::new(1.0, 0.0, 0.0), deg.to_radians()),
            tol,
        )
    };
    let along_y = |deg: f64| tilted(rod_y(4.0), 90.0 - deg);
    let about_z = |turn: f64, deg: f64| {
        tilted(
            spin(&cyl(1.0, 4.0), Vec3::new(0.0, 0.0, 1.0), PHI + turn),
            deg,
        )
    };
    /// A pose: its name, the rod, whether the orders must agree on the
    /// escalation's decision, and whether it builds at the default band.
    type Pose = (String, topo::AtRestBody<f64>, bool, bool);
    let poses: Vec<Pose> = vec![
        ("along y, 1e-9°".into(), along_y(1e-9), true, true),
        ("along y, 1e-8°".into(), along_y(1e-8), true, true),
        ("along y, 1e-7°".into(), along_y(1e-7), false, false),
        (
            "about z, seam 0, 1e-8°".into(),
            about_z(0.0, 1e-8),
            true,
            true,
        ),
        (
            "about z, seam π, 1e-8°".into(),
            about_z(PI, 1e-8),
            true,
            true,
        ),
        (
            "about z, seam π/2, 1e-8°".into(),
            about_z(PI / 2.0, 1e-8),
            true,
            true,
        ),
    ];
    for (what, rod, one_decision, builds) in poses {
        for (op, f) in [
            (
                "∩",
                topo::intersect::<topo::AtRestBody<f64>> as fn(_, _, _) -> _,
            ),
            ("∪", topo::union::<topo::AtRestBody<f64>>),
        ] {
            let (rb, br) = (outcome(f(&rod, &bore, tol)), outcome(f(&bore, &rod, tol)));
            let alike = match (&rb, &br) {
                (Outcome::Built(v, p), Outcome::Built(w, q)) => (v - w).abs() <= p + q + 1e-9,
                (Outcome::Escalated(d, m), Outcome::Escalated(e, n)) => {
                    (!one_decision || d == e) && (m - n).abs() <= 1e-15
                }
                (Outcome::Refused(a, x), Outcome::Refused(b, y)) => {
                    a == b || (!one_decision && *x && *y)
                }
                _ => false,
            };
            assert!(
                alike,
                "{what}, {op}: (rod, bore) {rb:?}, (bore, rod) {br:?}"
            );
            if default_band {
                assert_eq!(
                    matches!(rb, Outcome::Built(..)),
                    builds,
                    "{what}, {op}: {rb:?}"
                );
            }
        }
    }
}

/// **A seam builds from about `2·√band` off a node.** Two unit rods at
/// right angles, A's seam or B's turned `δ` off a node, every operation,
/// both orders, both poses, at the witness band. The arcs from each
/// pierce to the node are described by the two walls, and the crossing
/// angle certification binds on is `0.2795·δ²` for either seam (`9.06e-9`
/// at `δ = 1.8e-4`), past the escalation edge `1e-8` from `δ ≈ 1.89e-4`:
/// at `1.8e-4` every cell refuses typed (`Transversality` escalated), at
/// `2e-4` every cell builds at its closed form (the Steinmetz solid,
/// `16/3`)
/// (`work/sectarms/an-edge-within-root-band-of-a-tangency-node-has-its-transversality-escalate.md`).
#[test]
fn a_seam_builds_from_twice_root_band_off_a_node() {
    let tol = Tol::witness();
    if geom_core::Band::linear(tol).unwrap().escalate() != 1e-8 {
        test_utils::vacuity::stood_down(
            "the witness band only",
            "the threshold is measured at ε 1e-9; the band-relative rows hold the seams' \
             refusal at every ε",
        );
        return;
    }
    let across = |b: &Body<f64>| spin(b, Vec3::new(1.0, 0.0, 0.0), -PI / 2.0);
    let (v_rod, shared) = (4.0 * PI, 16.0 / 3.0);
    for d in [1.8e-4, 2e-4] {
        for (what, a, b) in [
            ("A's seam", rod_at(-2.0, 2.0, d), across(&rod(-2.0, 2.0))),
            ("B's seam", rod(-2.0, 2.0), across(&rod_at(-2.0, 2.0, d))),
        ] {
            for (pose, a, b) in [
                ("direct", a.clone(), b.clone()),
                ("re-posed", repose(&a), repose(&b)),
            ] {
                let (a, b) = (finished("A", a, tol), finished("B", b, tol));
                for (order, x, y) in [("A, B", &a, &b), ("B, A", &b, &a)] {
                    for (op, r, closed) in [
                        ("∪", topo::union(x, y, tol), 2.0 * v_rod - shared),
                        ("∩", topo::intersect(x, y, tol), shared),
                        ("∖", topo::subtract(x, y, tol), v_rod - shared),
                    ] {
                        let cut = format!("{what} δ = {d:e}, {pose} ({order}), {op}");
                        if d < 1.89e-4 {
                            assert!(
                                transversality_refused(&r),
                                "{cut}: the arcs to the node refuse their transversality, got \
                                 {r:?}"
                            );
                            continue;
                        }
                        let Ok(BooleanResult::Body(out)) = r else {
                            panic!("{cut}: builds, got {r:?}");
                        };
                        assert_volume(&out.body, closed, &cut);
                    }
                }
            }
        }
    }
}

/// **At ε 1e-12 the glued rod escalates its section straddle in both
/// orders**, what stands behind
/// [`a_rod_glued_in_its_bore_answers_alike_in_either_order`]'s 1e-12 pin,
/// which stops at its row's first cell: the rod along `y` at `1e-8°`, ∩
/// and ∪, escalates `Coincidence(Section, Moot)` on
/// `geom::CarrierRead::Straddle` in both operand orders, its margin an
/// enclosure. Pinned red at what main produces, waiting on
/// `work/sectarms/a-glued-rod-escalates-a-section-straddle-at-1e-12-since-the-cylinder-node-listing`:
/// red when it moves, which is the day that row owes a re-measure.
/// Stands down off ε 1e-12.
#[test]
fn at_1e_12_the_glued_rod_escalates_its_section_straddle_in_both_orders() {
    let tol = Tol::witness();
    if tol.eps() != test_utils::least_eps() {
        test_utils::vacuity::stood_down(
            "ε 1e-12 only",
            "what stands behind the glued rod's 1e-12 pin; the row holds every other ε",
        );
        return;
    }
    let a = finished(
        "A",
        bored(
            [(-2.0, 2.0), (-2.0, 2.0), (-2.0, 2.0)],
            spin(&cyl(1.0, 3.0), Vec3::new(0.0, 0.0, 1.0), PHI),
        ),
        tol,
    );
    let rod = finished(
        "the rod",
        spin(
            &rod_y(4.0),
            Vec3::new(1.0, 0.0, 0.0),
            (90.0_f64 - 1e-8).to_radians(),
        ),
        tol,
    );
    for (op, f) in [
        (
            "∩",
            topo::intersect::<topo::AtRestBody<f64>> as fn(_, _, _) -> _,
        ),
        ("∪", topo::union::<topo::AtRestBody<f64>>),
    ] {
        for (order, r) in [
            ("rod, bore", f(&rod, &a, tol)),
            ("bore, rod", f(&a, &rod, tol)),
        ] {
            let text = format!("{:?}", r.map(|_| ()));
            assert!(
                text.contains("Coincidence(Section, Moot)")
                    && text.contains(geom::CarrierRead::Straddle.key())
                    && text.contains("Enclosure"),
                "along y, 1e-8°, {op} ({order}): escalates its section straddle on an enclosure, got {text}"
            );
        }
    }
}

/// A built pipe cross: every operation of `a` and `b`, two unit rods of
/// length 4 at right angles through the origin, in both operand orders,
/// against the closed forms (the bicylinder is `16/3`) and the nodes'
/// shape. `seams` is whether each operand's seams pass through the
/// nodes.
fn assert_pipe_cross(
    a: &Body<f64>,
    b: &Body<f64>,
    seams: (bool, bool),
    nodes: [Point3<f64>; 2],
    what: &str,
) {
    let tol = Tol::witness();
    let (a, b) = (finished("A", a.clone(), tol), finished("B", b.clone(), tol));
    let (v_rod, cap) = (4.0 * PI, 16.0 / 3.0);
    for (x, y, (x_seam, y_seam), order) in [
        (&a, &b, seams, "A, B"),
        (&b, &a, (seams.1, seams.0), "B, A"),
    ] {
        let cut = |op| format!("{what} ({order}), {op}");
        // A seam through a node adds its two pieces to the node's four
        // arcs.
        let through = usize::from(x_seam) + usize::from(y_seam);
        let census = |got: &Built| {
            (
                got.body.vertices().count(),
                got.body.edges().count(),
                got.body.faces().count(),
            )
        };
        let u = built(topo::union(x, y, tol), nodes, &cut("∪"));
        assert_volume(&u.body, 2.0 * v_rod - cap, &cut("∪"));
        assert_eq!(
            u.at_nodes,
            [vec![4 + 2 * through], vec![4 + 2 * through]],
            "{}: each node is one vertex, its four arcs and each seam through it",
            cut("∪")
        );
        // A turned rod's seams cross the other's wall off the nodes, at
        // four more vertices.
        assert_eq!(
            census(&u),
            if through == 2 {
                (10, 20, 12)
            } else {
                (14, 24, 12)
            },
            "{}: its census",
            cut("∪")
        );
        let i = built(topo::intersect(x, y, tol), nodes, &cut("∩"));
        assert_volume(&i.body, cap, &cut("∩"));
        assert_eq!(
            (census(&i), &i.at_nodes),
            ((2, 4, 4), &[vec![4], vec![4]]),
            "{}: the bicylinder, V2 E4 F4, no seam piece inside it",
            cut("∩")
        );
        for (got, op) in [(&u, "∪"), (&i, "∩")] {
            assert_eq!(got.solids, 1, "{}: one solid", cut(op));
            assert!(
                got.three_prime.is_ok(),
                "{}: tier 3′ on its own records: {:?}",
                cut(op),
                got.three_prime
            );
        }
        let d = built(topo::subtract(x, y, tol), nodes, &cut("∖"));
        assert_volume(&d.body, v_rod - cap, &cut("∖"));
        assert_eq!(d.solids, 2, "{}: two solids", cut("∖"));
        // Each solid keeps its two arcs at a node, and the minuend's
        // seam where it passes: the subtrahend's lies outside the result.
        let valence = 2 + usize::from(x_seam);
        assert_eq!(
            d.at_nodes,
            [vec![valence; 2], vec![valence; 2]],
            "{}: each node is a vertex of each solid, with the minuend's seam where it passes",
            cut("∖")
        );
        // Where only the subtrahend's seams pass, the minuend's own cross
        // the other wall off the nodes, at four more vertices.
        assert_eq!(
            census(&d),
            if x_seam || !y_seam {
                (8, 12, 8)
            } else {
                (12, 16, 8)
            },
            "{}: its census",
            cut("∖")
        );
        // The two solids touch at the nodes along curved faces
        // (`work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`).
        assert!(
            d.three_prime
                .as_ref()
                .err()
                .is_some_and(|errs| only_curved_within_reach(&d.body, errs)),
            "{}: tier 3′ answers the census lane's frontier alone: {:?}",
            cut("∖"),
            d.three_prime
        );
    }
}

/// **The pipe cross builds with its seams through the nodes.** An
/// extruded rod's wall is two half-cylinder faces, its two seam rulings
/// half a turn apart, so two rods at right angles as extruded put both
/// operands' seams through both nodes `±x̂`: each node is a vertex of
/// both operands, in the middle of a seam of each, with two faces of
/// each wall round it. Turning one rod about its own axis leaves the
/// other's seams there alone. The sweep splits each seam once at the
/// node, on the point the section value lists, and the node is minted at
/// those vertices:
///
/// - `∪`: one vertex of valence 8 at each node as extruded (the four
///   arcs and both seams), 6 with one rod turned;
/// - `∩`: the bicylinder, V2 E4 F4, valence 4, no seam piece in it;
/// - `∖`: two solids on one point at each node, each of valence 3 where
///   the minuend's seam passes and 2 where it does not.
///
/// Every operation in both operand orders, each pose beside its
/// re-posed twin, at the closed-form volumes.
#[test]
fn the_pipe_cross_builds_with_its_seams_through_the_nodes() {
    let across = |b: &Body<f64>| spin(b, Vec3::new(1.0, 0.0, 0.0), -PI / 2.0);
    for (what, a, b, seams) in [
        (
            "as extruded",
            rod_at(-2.0, 2.0, 0.0),
            across(&rod_at(-2.0, 2.0, 0.0)),
            (true, true),
        ),
        (
            "A's seams",
            rod_at(-2.0, 2.0, 0.0),
            across(&rod(-2.0, 2.0)),
            (true, false),
        ),
        (
            "B's seams",
            rod(-2.0, 2.0),
            across(&rod_at(-2.0, 2.0, 0.0)),
            (false, true),
        ),
    ] {
        let nodes = [Point3::new(1.0, 0.0, 0.0), Point3::new(-1.0, 0.0, 0.0)];
        assert_pipe_cross(&a, &b, seams, nodes, what);
        let place = repose_map();
        assert_pipe_cross(
            &repose(&a),
            &repose(&b),
            seams,
            nodes.map(|n| place.transform_point(n)),
            &format!("{what}, re-posed"),
        );
    }
}

/// **A seam near a node answers alike in either operand order.** Two
/// unit rods whose axes meet at `θ`, each turned about its own axis: `A`
/// by `pa`, `B` by `pb`, so each one's seams stand that far off the
/// nodes. Whether a seam passes through a node is that seam's own
/// reading, the separation `2δ/sin θ` of its two bisector-plane
/// crossings, whichever operand's edges the sweep reads first: never the
/// distance `δ` at which the other operand's crossing lands beside it,
/// which would call a seam through the node in one order and off it in
/// the other. So at every cell `∪` and `∩` build in both orders or
/// refuse in both with one kind of refusal, the cells the body lists
/// apart; a separation in the band escalates the vertex pair; and a body
/// that builds, a difference among them, stands at its closed form (the
/// two rods share `16/(3 sin θ)`), the commuting two passing tier 3′ on
/// their own records. No cell ends in a kernel fault; the cells whose
/// arc to the node the join refuses are listed, with their row.
///
/// The offsets span the zero band, the band and beyond it, in units of
/// the band's zero, at `θ = π/2`, `1`, `0.2` and `0.05`, where the same
/// offset reads forty times farther along the seam than across it.
#[test]
fn a_seam_near_a_node_answers_alike_in_either_operand_order() {
    let tol = Tol::witness();
    let zero = geom_core::Band::linear(tol).unwrap().zero();
    // What a refusal is, to the row: the decision an escalation names, or
    // the arm that refused.
    let kind = |e: &topo::BooleanError| match e.escalated() {
        Some((decision, _)) => {
            let s = format!("{decision:?}");
            s.split(|c: char| !c.is_alphanumeric())
                .next()
                .unwrap()
                .to_owned()
        }
        None => format!("{:?}", e.kind()),
    };
    let mut built = 0;
    let mut refused = std::collections::BTreeMap::<String, usize>::new();
    for theta in [PI / 2.0, 1.0, 0.2, 0.05_f64] {
        let h = 2.5 / theta.sin() + 2.0;
        let (v_rod, cap) = (2.0 * PI * h, 16.0 / (3.0 * theta.sin()));
        for (ka, kb) in [
            (0.0, 0.0),
            (0.0, 0.3),
            (0.0, 0.5),
            (0.0, 0.8),
            (0.0, 1.0),
            (0.0, 1.5),
            (0.0, 4.0),
            (0.0, 7.0),
            (0.0, 10.0),
            (0.0, 30.0),
            (0.3, -0.3),
        ] {
            let a = spin(&cyl(1.0, h), Vec3::new(0.0, 0.0, 1.0), ka * zero);
            let b = spin(
                &spin(&cyl(1.0, h), Vec3::new(0.0, 0.0, 1.0), kb * zero),
                Vec3::new(1.0, 0.0, 0.0),
                theta,
            );
            let (a, b) = (finished("A", a, tol), finished("B", b, tol));
            for (op, ab, ba, want, commutes) in [
                (
                    "∪",
                    topo::union(&a, &b, tol),
                    topo::union(&b, &a, tol),
                    2.0 * v_rod - cap,
                    true,
                ),
                (
                    "∩",
                    topo::intersect(&a, &b, tol),
                    topo::intersect(&b, &a, tol),
                    cap,
                    true,
                ),
                (
                    "∖",
                    topo::subtract(&a, &b, tol),
                    topo::subtract(&b, &a, tol),
                    v_rod - cap,
                    false,
                ),
            ] {
                let cut = format!("θ = {theta}, A off {ka} zero, B off {kb} zero, {op}");
                // B's seam past the band off the node: the arc from a
                // pierce to the node is described by two walls tangent
                // at the node, and the join refuses it
                // (`transversality_refused`'s row). Thirty zeros off it
                // always does; ten is the band's edge, where the landing
                // may still escalate first. No nearer cell refuses so,
                // and no cell ends in a kernel fault.
                for (order, r) in [("A, B", &ab), ("B, A", &ba)] {
                    // At the narrowest band alone, a body that builds may
                    // fail its at-rest volume on a chart junction in band
                    // (`work/tesslane/main-red-a-cylinder-wall-through-a-prism-corner-union-is-volume-uncomputable-at-1e-12.md`).
                    let unmeasured = zero < 1e-11
                        && r.as_ref().is_err_and(|e| {
                            matches!(e, topo::BooleanError::ResultInvalid { .. })
                                && format!("{e:?}")
                                    .contains(geom_brep::ChartLoopRead::JunctionClosed.key())
                        });
                    if unmeasured {
                        continue;
                    }
                    assert!(
                        !r.as_ref().is_err_and(|e| e.refusal().is_err()),
                        "{cut} ({order}): a kernel fault: {r:?}"
                    );
                    assert!(
                        if transversality_refused(r) {
                            kb >= 10.0
                        } else {
                            kb != 30.0
                        },
                        "{cut} ({order}): the arc to the node refuses at the listed cells \
                         alone: {r:?}"
                    );
                }
                let kinds = [&ab, &ba].map(|r| r.as_ref().err().map(kind));
                if commutes {
                    assert_eq!(
                        ab.is_ok(),
                        ba.is_ok(),
                        "{cut}: one order builds and the other refuses: {ab:?} against {ba:?}"
                    );
                    // At a twentieth of a radian an offset up to the zero
                    // lands B's two crossings on A's seam, definitely
                    // apart and each in band of the node between them:
                    // three vertices on one seam, refused by whichever
                    // reading the sweep's order reaches first
                    // (`work/tang/three-crossings-in-band-along-one-seam-refuse-by-sweep-order.md`).
                    let by_order = theta == 0.05 && ka == 0.0 && (0.3..=1.0).contains(&kb);
                    // Ten zeros off is the band's edge, where one order's
                    // landing reads an ulp inside it and escalates and
                    // the other's reads past it and goes on to the fault
                    // above.
                    let at_edge = kb == 10.0;
                    assert!(
                        by_order || at_edge || kinds[0] == kinds[1],
                        "{cut}: the two orders refuse alike: {kinds:?}"
                    );
                }
                // The separation of B's two crossings, `2δ/sin θ`, in the
                // band: each seam's own reading refuses, in either order.
                let apart = 2.0 * kb / theta.sin();
                if ka == 0.0 && apart > 1.5 && apart < 9.0 {
                    assert!(
                        kinds.iter().all(|k| k.as_deref() == Some("VertexOnVertex")),
                        "{cut}: crossings in band of each other escalate as one vertex pair: \
                         {kinds:?}"
                    );
                }
                for (order, r) in [("A, B", ab), ("B, A", ba)] {
                    let r = match r {
                        Ok(r) => r,
                        Err(e) => {
                            *refused.entry(kind(&e)).or_default() += 1;
                            continue;
                        }
                    };
                    let BooleanResult::Body(out) = r else {
                        panic!("{cut} ({order}): a body");
                    };
                    built += 1;
                    let m = topo::mass_properties(
                        &out.body,
                        tol,
                        topo::test_support::pinned_resolution(tol),
                    )
                    .unwrap();
                    assert!(
                        (m.enclosure.volume - want).abs() <= m.enclosure.volume_pad + 1e-9,
                        "{cut} ({order}): volume {} ± {}, want {want}",
                        m.enclosure.volume,
                        m.enclosure.volume_pad
                    );
                    // A difference's census stops at the lane's frontier
                    // (`the_pipe_cross_builds_with_its_seams_through_the_nodes`).
                    if commutes {
                        let three_prime =
                            topo::validate_pseudomanifold(&out.body, out.contacts(), tol);
                        assert!(
                            three_prime.is_ok(),
                            "{cut} ({order}): tier 3′ on its own records: {:?}",
                            three_prime.err()
                        );
                    }
                }
            }
        }
    }
    // The seams through the nodes build at every angle, in both orders
    // and every operation (forty-eight bodies, less the narrowest band's
    // unmeasured ones). An offset whose separation is in the band
    // escalates the vertex pair; a wider one, still in band of the
    // partner's seam across it, escalates the landing's containment.
    assert!(
        built >= 40 && refused["VertexOnVertex"] >= 48 && refused["Containment"] >= 48,
        "the cells span builds and refusals: {built} built, {refused:?}"
    );
}

/// **A seam split at a node stands on one point, bit for bit, in both
/// operands**: the section's node, and not each seam's own point. The
/// pipe cross as extruded, re-posed so that no coordinate of a node is a
/// round number: the reduction splits each operand's seams at both
/// nodes, and the vertices of both hold the node's one point, within a
/// few units in the last place of the node the pair's section value
/// lists here. (That value is read over another region than the
/// reduction's, and a node's last place turns on the region's centre.)
/// The seams' own points at the crossing's parameter differ from it in
/// the last bits, so a vertex left on its carrier would not be shared.
#[test]
fn a_seam_split_at_a_node_stands_on_the_sections_node_point() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let across = |b: &Body<f64>| spin(b, Vec3::new(1.0, 0.0, 0.0), -PI / 2.0);
    let (a, b) = (
        repose(&rod_at(-2.0, 2.0, 0.0)),
        repose(&across(&rod_at(-2.0, 2.0, 0.0))),
    );
    let wall = |body: &Body<f64>| {
        body.described_surfaces()
            .map(|(_, s)| s.clone())
            .find(|s| matches!(s, topo::Surface::Cylinder { .. }))
            .expect("a wall")
    };
    let place = repose_map();
    let region = geom_brep::ExtentBall::fixture(place.transform_point(Point3::origin()), 3.0);
    let section = match geom_brep::pair_section(
        &wall(&a),
        &wall(&b),
        Some(region),
        None::<geom_core::NoLane>,
        band,
    ) {
        Ok(geom_brep::SectionRead::Built(section)) => section,
        other => panic!("the pair's section: {other:?}"),
    };
    assert_eq!(section.nodes().len(), 2, "two nodes");
    let (a, b) = (finished("A", a, tol), finished("B", b, tol));
    let red = topo::boolean_reduce(topo::BooleanOp::Union, &a, &b, tol).expect("the reduction");
    let mut off_the_seam = 0;
    for node in section.nodes() {
        let mut shared = None;
        for (operand, body) in [("A", &red.a), ("B", &red.b)] {
            let near = body
                .vertex_points()
                .map(|(_, p)| p)
                .filter(|p| (*p - node.point).norm() < 1e-9);
            let mut met = 0;
            for p in near {
                met += 1;
                let node_point = *shared.get_or_insert(p);
                assert!(
                    p.same_bits(node_point) && (p - node.point).norm() <= 4.0 * f64::EPSILON,
                    "{operand}'s vertex {p:?} at the node {:?} is not the shared {node_point:?}",
                    node.point
                );
            }
            assert!(met > 0, "{operand} has a vertex at the node");
            let at = shared.expect("a vertex at the node");
            for (_, edge) in body.edges() {
                let Some(topo::CurveGeom::Certified(c)) = body.get_curve_geom(edge.curve) else {
                    continue;
                };
                if let geom::Curve3::Line(line) = c.carrier() {
                    let dir = line.dir.get();
                    let foot = line.origin + dir * (at - line.origin).dot(dir);
                    let off = (foot - at).norm();
                    off_the_seam += usize::from(off < 1e-9 && !foot.same_bits(at));
                }
            }
        }
    }
    assert!(
        off_the_seam > 0,
        "some seam's own point differs from its node"
    );
}

/// A unit rod about `z` over `[−2, 2]`, its seams turned `phi`, cut along
/// the bisector plane `y + z = 0` and joined again: its wall keeps the
/// cut's ellipse as an edge, an arc of the section it makes with an equal
/// rod about `y`, through both of that section's nodes.
fn mitred(phi: f64) -> Body<f64> {
    let tol = Tol::witness();
    let a = finished("the rod", rod_at(-2.0, 2.0, phi), tol);
    let brick = spin(
        &sweep::test_support::brick::<f64>((-3.0, 3.0), (0.0, 5.0), (-5.0, 5.0), tol),
        Vec3::new(1.0, 0.0, 0.0),
        PI / 4.0,
    );
    let brick = finished("the brick", brick, tol);
    let piece = |r: Result<BooleanResult<f64>, topo::BooleanError>| {
        r.expect("the cut").body().expect("a body").body.clone()
    };
    let (inside, outside) = (
        piece(topo::intersect(&a, &brick, tol)),
        piece(topo::subtract(&a, &brick, tol)),
    );
    let whole = piece(topo::union(&inside, &outside, tol));
    assert_eq!(
        (
            whole.vertices().count(),
            whole.edges().count(),
            whole.faces().count()
        ),
        (6, 10, 6),
        "the joined rod keeps the cut's ellipse"
    );
    whole.into_body()
}

/// **An edge along a branch of the section, through a node, refuses
/// typed.** The mitred rod's ellipse edge is an arc of the section
/// itself, leaving each node along one of its two tangent lines.
///
/// - With the rod's seams through the nodes too, the sweep splits a seam
///   there and the node pass reads the vertex's edges: the ellipse's
///   direction lies on a tangent line, in no sector, and the node refuses
///   `NodeUnbuilt(EdgeAlongBranch)`, naming the mitred operand.
/// - With the seams turned off, no edge crosses at the node and the
///   sweep records no vertex there; the node lies on the ellipse edge of
///   its face, and refuses `NodeUnbuilt(UntaggedBoundary)`, naming it
///   too.
///
/// Every operation, both operand orders.
#[test]
fn an_edge_along_a_branch_through_a_node_refuses_typed() {
    let tol = Tol::witness();
    let across = |b: &Body<f64>| spin(b, Vec3::new(1.0, 0.0, 0.0), -PI / 2.0);
    let b = finished("B", across(&rod(-2.0, 2.0)), tol);
    for (what, phi, along) in [("seams through", 0.0, true), ("seams off", 0.4, false)] {
        let a = finished("A", mitred(phi), tol);
        for (op, r, mitre) in [
            ("A ∪ B", topo::union(&a, &b, tol), topo::Operand::A),
            ("B ∪ A", topo::union(&b, &a, tol), topo::Operand::B),
            ("A ∩ B", topo::intersect(&a, &b, tol), topo::Operand::A),
            ("B ∩ A", topo::intersect(&b, &a, tol), topo::Operand::B),
            ("A ∖ B", topo::subtract(&a, &b, tol), topo::Operand::A),
            ("B ∖ A", topo::subtract(&b, &a, tol), topo::Operand::B),
        ] {
            let why = match &r {
                Err(topo::BooleanError::NodeUnbuilt { why, .. }) => *why,
                other => panic!("{what}, {op}: the node refuses, got {other:?}"),
            };
            let want = if along {
                topo::NodeWhy::EdgeAlongBranch(mitre)
            } else {
                topo::NodeWhy::UntaggedBoundary(mitre)
            };
            assert_eq!(why, want, "{what}, {op}");
        }
    }
}

/// **A rod in a bore, both as extruded, builds, and its union passes tier
/// 3′.** The bore is the brick `[−2, 2]³` less a unit rod about `z`, the
/// rod a unit one about `y` over `[−3, 3]`, every seam through the nodes
/// `±x̂`. Every operation builds at its closed form (the rod's piece in the
/// brick holds the bicylinder whole: `∩ = 4π − 16/3`). The union is one
/// shell touching itself at both nodes, each cone there holding the bore's
/// seam beside its two arcs: the seam cuts the bore's side of a lens that
/// the rod's side holds whole, and tier 3′ reads the two sides as the one
/// sheet they are. With the seams turned off the nodes the same union
/// passes too ([`a_rod_against_a_bore_builds_every_operation`]). The
/// intersection is two solids, the census lane's frontier alone; the
/// differences pass.
#[test]
fn a_rod_in_a_bore_as_extruded_builds_and_its_union_passes_tier_3_prime() {
    let tol = Tol::witness();
    let across = |b: &Body<f64>| spin(b, Vec3::new(1.0, 0.0, 0.0), -PI / 2.0);
    let bore = finished(
        "the bore",
        bored(
            [(-2.0, 2.0), (-2.0, 2.0), (-2.0, 2.0)],
            rod_at(-3.0, 3.0, 0.0),
        ),
        tol,
    );
    let pin = finished("the rod", across(&rod_at(-3.0, 3.0, 0.0)), tol);
    let (v_bore, v_pin, shared) = (64.0 - 4.0 * PI, 6.0 * PI, 4.0 * PI - 16.0 / 3.0);
    let nodes = [Point3::new(1.0, 0.0, 0.0), Point3::new(-1.0, 0.0, 0.0)];
    let measured = |got: &Built, want: f64, what: &str| {
        let m = topo::mass_properties(&got.body, tol, topo::test_support::pinned_resolution(tol))
            .unwrap();
        assert!(
            (m.enclosure.volume - want).abs() <= m.enclosure.volume_pad + 1e-9,
            "{what}: volume {} ± {}, want {want}",
            m.enclosure.volume,
            m.enclosure.volume_pad
        );
    };
    for (order, x, y) in [("bore, rod", &bore, &pin), ("rod, bore", &pin, &bore)] {
        let u = built(topo::union(x, y, tol), nodes, &format!("∪ ({order})"));
        measured(&u, v_bore + v_pin - shared, &format!("∪ ({order})"));
        assert!(
            u.three_prime.is_ok(),
            "∪ ({order}): tier 3′: {:?}",
            u.three_prime
        );
        let i = built(topo::intersect(x, y, tol), nodes, &format!("∩ ({order})"));
        measured(&i, shared, &format!("∩ ({order})"));
        assert!(
            i.three_prime
                .as_ref()
                .err()
                .is_some_and(|errs| only_curved_within_reach(&i.body, errs)),
            "∩ ({order}): tier 3′ answers the census lane's frontier alone: {:?}",
            i.three_prime
        );
    }
    for (what, r, want) in [
        (
            "bore ∖ rod",
            topo::subtract(&bore, &pin, tol),
            v_bore - shared,
        ),
        (
            "rod ∖ bore",
            topo::subtract(&pin, &bore, tol),
            v_pin - shared,
        ),
    ] {
        let d = built(r, nodes, what);
        measured(&d, want, what);
        assert!(
            d.three_prime.is_ok(),
            "{what}: tier 3′: {:?}",
            d.three_prime
        );
    }
}

/// Each solid of `body` is embedded, asked with tier 3's facts on it.
fn each_solid_is_embedded(what: &str, body: &topo::AtRestBody<f64>) {
    use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let of = body.geometric();
    for (solid, _) in body.solids() {
        let faces = body.faces_of_solid(solid).unwrap();
        let budgets = Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 1 << 16,
        };
        let verdict = embedded(&of, faces, band, budgets).verdict;
        assert!(
            matches!(verdict, Embedding::Embedded),
            "{what}, {solid:?}: {verdict:?}"
        );
    }
}

/// A tee: a rod through and one ending `off` its axis plane, their axes
/// meeting at `deg`, united in either operand order.
fn tee(deg: f64, off: f64, capped_first: bool) -> topo::AtRestBody<f64> {
    let tol = Tol::witness();
    let capped = spin(&rod(off, 2.0), Vec3::new(1.0, 0.0, 0.0), -deg.to_radians());
    let (a, b) = (
        finished("A", rod(-2.0, 2.0), tol),
        finished("B", capped, tol),
    );
    let (x, y) = if capped_first { (&b, &a) } else { (&a, &b) };
    let Ok(BooleanResult::Body(out)) = topo::union(x, y, tol) else {
        panic!("{deg}, {off:e}, {capped_first}: the tee's union builds");
    };
    out.body
}

/// **A tee's union holds at its nodes**: two unit rods whose axes meet, one
/// ending at the other's axis plane or `0.3` of the band's zero off it, at a
/// right angle and at `60°`, in either operand order. Their walls share both
/// bisector-plane arcs at each node, one's corner the quarter turn between
/// them and the other's the three quarters left, so they leave the node along
/// no common direction but the arcs'. Red if the pair is refused for a side
/// tier 3 had none of to keep.
#[test]
fn a_tees_union_holds_at_its_nodes() {
    let zero = geom_core::Band::linear(Tol::witness()).unwrap().zero();
    for deg in [90.0_f64, 60.0, 120.0] {
        for off in [0.0, 0.3 * zero] {
            for capped_first in [false, true] {
                let what = format!("{deg}, {off:e} off, capped first {capped_first}");
                each_solid_is_embedded(&what, &tee(deg, off, capped_first));
            }
        }
    }
}

/// A unit rod about `z` over `z ∈ [z0, z1]` whose wall is one face, its one
/// seam at azimuth `phi`.
fn one_wall_rod(z0: f64, z1: f64, phi: f64) -> Body<f64> {
    use geom_core::Arc2;
    use profile::{RawLoop, Segment};
    use sweep::{ExtrudeSide, Extrusion, extrude};
    let tol = Tol::witness();
    let rim = RawLoop::new([(
        geom_core::Point2::new(phi.cos(), phi.sin()),
        Segment::Arc(Arc2 {
            centre: geom_core::Point2::new(0.0, 0.0),
            radius: 1.0,
            sweep: 2.0 * PI,
        }),
    )]);
    let plane = profile::SketchPlane::xy_at(Point3::new(0.0, 0.0, z0));
    let p = profile::Profile::new(plane, vec![rim])
        .validate(tol)
        .unwrap();
    extrude(&p, Extrusion::straight(z1 - z0, ExtrudeSide::Along), tol)
        .unwrap()
        .body
        .into_body()
}

/// **Two walls with a seam at their node hold**: a rod about `z` over
/// `[−3, 3]` and one from its middle outwards, at a right angle and at `60°`,
/// each wall one face, with either's seam through the node `x̂` or both,
/// united and the branch less the rod, in either operand order of the union.
/// A seam there cuts its wall's corner between the two shared arcs in pieces,
/// and tier 3 reads each apart: in the union no two share a sector
/// (`topo::NoSide::NoSharedSector`), and in the difference some do, on one
/// side. Red if the question looks for one record of the whole corner, which
/// no piece is.
#[test]
fn two_walls_with_a_seam_at_their_node_hold() {
    let tol = Tol::witness();
    for deg in [90.0_f64, 60.0] {
        for (seams, [rod, branch]) in [
            ("both seams", [0.0, 0.0]),
            ("the rod's seam", [0.0, 0.3]),
            ("the branch's seam", [0.3, 0.0]),
        ] {
            let a = finished("the rod", one_wall_rod(-3.0, 3.0, rod), tol);
            let turned = spin(
                &one_wall_rod(0.0, 3.0, branch),
                Vec3::new(1.0, 0.0, 0.0),
                -deg.to_radians(),
            );
            let b = finished("the branch", turned, tol);
            for (op, r) in [
                ("rod ∪ branch", topo::union(&a, &b, tol)),
                ("branch ∪ rod", topo::union(&b, &a, tol)),
                ("branch ∖ rod", topo::subtract(&b, &a, tol)),
            ] {
                let what = format!("{deg}°, {seams}, {op}");
                let Ok(BooleanResult::Body(out)) = r else {
                    panic!("{what}: builds: {r:?}");
                };
                let of = out.body.geometric();
                let in_pieces = out.body.vertices().any(|(v, _)| {
                    let mut pairs: Vec<_> = of
                        .facts()
                        .tied_faces(v)
                        .iter()
                        .map(|c| {
                            let why = c.side().err();
                            assert!(
                                matches!(why, None | Some(topo::NoSide::NoSharedSector)),
                                "{what}, {v:?}: {why:?}"
                            );
                            c.faces()
                        })
                        .collect();
                    let read = pairs.len();
                    pairs.iter_mut().for_each(|p| p.sort_unstable());
                    pairs.sort_unstable();
                    pairs.dedup();
                    pairs.len() < read
                });
                // The rod's own seam leaves its wall outside the branch, so what
                // the difference keeps of it is one corner.
                let whole = (rod, branch, op) == (0.0, 0.3, "branch ∖ rod");
                assert_eq!(
                    in_pieces, !whole,
                    "{what}: a node whose corners a seam cuts"
                );
                each_solid_is_embedded(&what, &out.body);
            }
        }
    }
}

/// **A capped rod less an equal rod across its cap holds**: a rod of radius
/// `0.5` about `z` over `[0, 1.5]`, and over `[−1.5, 0]`, less one about `y`,
/// built by the public subtraction, as built and turned about a generic axis,
/// the walls' seams at the nodes `(±0.5, 0, 0)` and off them. The two walls
/// are tangent at a node and share one arc there, and the solid between them
/// is `z² − y²` thick to second order over the sector they share. Red if
/// tier 3 keeps no side of the two there, or the question does not read it:
/// the pair then refuses `SecondOrder` at the node.
#[test]
fn a_capped_rod_less_an_equal_rod_across_its_cap_holds() {
    let tol = Tol::witness();
    for (what, z, seam) in [
        ("above", 0.75, 0.0),
        ("above, its seams off the nodes", 0.75, 0.4),
        ("below", -0.75, 0.0),
        ("below, its seams off the nodes", -0.75, 0.4),
    ] {
        let about_z = |h| spin(&cyl(0.5, h), Vec3::unit_z(), seam);
        let up = geom_core::Affine3::translation(Vec3::new(0.0, 0.0, z));
        let up = geom_core::test_support::rigid(&up, tol);
        let rod = topo::transform_rigid(&about_z(0.75), &up).unwrap();
        let across = spin(&about_z(1.5), Vec3::unit_x(), -PI / 2.0);
        for turned in [false, true] {
            let pose = |b: &Body<f64>| {
                if turned {
                    spin(b, Vec3::new(1.0, 2.0, 3.0), 0.7)
                } else {
                    b.clone()
                }
            };
            let what = format!("{what}, turned {turned}");
            let (a, b) = (
                finished("the rod", pose(&rod), tol),
                finished("the rod across", pose(&across), tol),
            );
            let Ok(BooleanResult::Body(out)) = topo::subtract(&a, &b, tol) else {
                panic!("{what}: the cut builds");
            };
            let sides = out
                .body
                .vertices()
                .flat_map(|(v, _)| out.body.geometric().facts().tied_faces(v).to_vec())
                .filter(|c| c.side().is_ok())
                .count();
            assert!(sides >= 2, "{what}: a side at each node: {sides}");
            each_solid_is_embedded(&what, &out.body);
        }
    }
}

/// **That two corners share no sector goes with the body**
/// (`topo::NoSide::NoSharedSector`): the tee's walls, between the same two
/// arcs at each node, on the body as built, mirrored, turned, and gathered
/// beside its moved mirror image, read as tier 3 derives on each. Red if a graft, the gathering of two, a turn or a
/// mirror drops them or leaves a key behind.
#[test]
fn a_tees_corners_apart_go_with_the_body() {
    use topo::FinishedBody as _;
    let tol = Tol::witness();
    let tee = tee(90.0, 0.0, false);
    let turn = geom_core::RigidMotion::rotation(geom_core::UnitVec3::exact_z(), 0.3)
        .unwrap()
        .translated(Vec3::new(10.0, 0.5, 0.2))
        .unwrap();
    let mirror = topo::Reflection::across(Point3::new(5.0, 0.0, 0.0), Vec3::unit_x(), tol).unwrap();
    let mirrored = tee.mirrored(&mirror, tol).expect("the mirror image");
    let turned = tee
        .moved_by(&topo::Isometry::Proper(turn), tol)
        .expect("the turned tee");
    let mut both = topo::Assembled::<f64>::new();
    both.graft_finished(&tee, None, tol).expect("the tee");
    both.graft_finished(&mirrored, Some(turn), tol)
        .expect("its mirror image, moved");
    let both = topo::finish_assembled(both, tol)
        .expect("the two finish")
        .body;
    for (what, body, tees) in [
        ("as built", &tee, 1),
        ("mirrored", &mirrored, 1),
        ("turned", &turned, 1),
        ("gathered", &both, 2),
    ] {
        let (of, derived) = (body.geometric(), topo::geometric(body, tol).unwrap());
        let mut apart = 0;
        for (v, _) in body.vertices() {
            let sorted = |facts: &topo::Tier3Facts<f64>| {
                let mut at: Vec<_> = facts
                    .tied_faces(v)
                    .iter()
                    .map(|c| {
                        let why = c.side().err();
                        assert_eq!(why, Some(topo::NoSide::NoSharedSector), "{what}, {v:?}");
                        let [x, y] = [0, 1].map(|i| {
                            let mut edges = c.edges()[i];
                            edges.sort_unstable();
                            (c.faces()[i], edges)
                        });
                        if x < y { [x, y] } else { [y, x] }
                    })
                    .collect();
                at.sort_unstable();
                at
            };
            let kept = sorted(of.facts());
            assert_eq!(kept, sorted(derived.facts()), "{what}, {v:?}");
            apart += kept.iter().filter(|[x, y]| x.1 == y.1).count();
        }
        assert_eq!(apart, 2 * tees, "{what}: a pair at each node");
    }
}

/// **A cut micrometres off a node keeps no side there, and tier 3 refuses
/// nothing for it.** Two unit rods at right angles, `A` capped at the
/// meeting point, with `B`'s seam or `A`'s turned `d` off a node. In some of
/// the results two walls are tangent at a corner where one edge is about `d`
/// long and the open rim runs 2 m. The rim is decided over its own length
/// and not over the least edge, so tier 3 keeps no side of the two
/// (`topo::NoSide::SideUndecided`), and no operation is refused as an invalid
/// result: each builds.
/// That speaks of a finish that does not ask the embedding question: one
/// that does refuses the bodies it finds no side for
/// (`work/embedcorner/an-open-rim-beside-a-far-shorter-edge-at-its-corner-keeps-no-side.md`). Red if the
/// rim is read over the least edge alone, which would refuse the body, or
/// over its own alone.
#[test]
fn a_cut_micrometres_off_a_node_keeps_no_side_and_refuses_nothing() {
    let tol = Tol::witness();
    let root = geom_core::Band::linear(tol).unwrap().escalate().sqrt();
    let across = |b: &Body<f64>| spin(b, Vec3::new(1.0, 0.0, 0.0), -PI / 2.0);
    let d = 0.3 * root;
    for (what, a, b) in [
        (
            "the partner's seam",
            rod(0.0, 2.0),
            across(&rod_at(-2.0, 2.0, d)),
        ),
        (
            "the rim's vertex beyond B's cap",
            rod_at(0.0, 2.0, -d),
            across(&rod(0.0, 2.0)),
        ),
    ] {
        let (a, b) = (finished("A", a, tol), finished("B", b, tol));
        let mut unread = Vec::new();
        for (op, r) in [
            ("A ∪ B", topo::union(&a, &b, tol)),
            ("B ∪ A", topo::union(&b, &a, tol)),
            ("A ∩ B", topo::intersect(&a, &b, tol)),
            ("B ∩ A", topo::intersect(&b, &a, tol)),
            ("A ∖ B", topo::subtract(&a, &b, tol)),
            ("B ∖ A", topo::subtract(&b, &a, tol)),
        ] {
            let out = match &r {
                Ok(BooleanResult::Body(out)) => &out.body,
                other => panic!("{what}, {d:e} off, {op}: {other:?}"),
            };
            let of = out.geometric();
            let mut count = 0;
            for (v, _) in out.vertices() {
                let chord = |e| {
                    let (s, t) = out.edge_vertices(e).unwrap();
                    let at = |v| topo::readback::vertex_point(out, v).unwrap();
                    (at(s) - at(t)).norm()
                };
                for c in of.facts().tied_faces(v) {
                    if c.side().err() != Some(topo::NoSide::SideUndecided) {
                        continue;
                    }
                    let [x, y] = c.edges();
                    let own = |of: [topo::EdgeKey; 2], other: [topo::EdgeKey; 2]| {
                        of.into_iter().filter(move |e| !other.contains(e))
                    };
                    // Measured off the body's vertices, by no reading of
                    // tier 3's.
                    let least = x.into_iter().chain(y).map(chord).fold(f64::MAX, f64::min);
                    let open: Vec<f64> = own(x, y).chain(own(y, x)).map(chord).collect();
                    assert!(
                        (0.5 * d..2.0 * d).contains(&least) && open.iter().any(|l| *l > 1.0),
                        "{what}, {d:e} off, {op}: the least edge {least:e}, the open {open:?}"
                    );
                    count += 1;
                }
            }
            unread.push((op, count));
        }
        assert!(
            unread.iter().any(|(_, count)| *count > 0),
            "{what}, {d:e} off: a corner whose side is not read: {unread:?}"
        );
    }
}

/// **A plane beside the walls' crossing is refused where they never part
/// along the edge it cuts, and builds farther off.** A block about a node of
/// two unit walls, less one of them as a bore, kept on one side of a plane
/// through the node, joined to the other as a rod. The plane holds the
/// tangent direction `off` from the curve the walls cross in, so along the
/// edge it leaves the gap opens as `off·s²`, and the edge, about `21·off`
/// long, ends within ε. Tier 3 refuses the two walls there (`Narrow`),
/// though main built the body before it read them
/// (`work/embedcorner/a-valid-body-whose-edge-ends-within-the-touch-ball-of-a-tangent-corner-is-refused.md`).
/// The gap at the edge's end goes as `off³`, so `off` goes as the cube root
/// of ε. What else the pose brings near goes otherwise, so at another ε the
/// union may stop at a reading in band before any body is read; it never
/// builds. Red if a crease at the other rim is let stand for the open one, or
/// the farther plane is refused.
#[test]
fn a_plane_beside_the_walls_crossing_is_refused_where_they_never_part() {
    use sweep::test_support::brick;
    let tol = Tol::witness();
    let scale = (tol.eps() / 1e-9).cbrt();
    let across = Vec3::new(1.0, 0.0, 0.0);
    let block = brick::<f64>((0.8, 1.2), (-0.14, 0.16), (-0.15, 0.17), tol);
    let bore = finished("the bore", rod(-2.0, 2.0), tol);
    let rod = finished("the rod", spin(&rod(-2.0, 2.0), across, -PI / 2.0), tol);
    let bored = match topo::subtract(&finished("the block", block, tol), &bore, tol) {
        Ok(BooleanResult::Body(out)) => out.body,
        other => panic!("the bored block builds: {other:?}"),
    };
    let (tau, side) = (0.1_f64, 1.0);
    for (off, refused) in [(-6e-5 * scale, true), (-2e-3 * scale, false)] {
        let a = 3.0 * PI / 4.0 + off;
        let normal = Vec3::new(tau.sin(), -a.sin() * tau.cos(), a.cos() * tau.cos()) * side;
        let up = Vec3::new(0.0, 0.0, 1.0);
        let half = brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (0.0, 3.0), tol);
        let half = spin(&half, up.cross(normal).normalize(), up.dot(normal).acos());
        let to_node = geom_core::Affine3::from_parts(geom_core::Mat3::identity(), across);
        let to_node = geom_core::test_support::rigid(&to_node, tol);
        let half = topo::transform_rigid(&half, &to_node).unwrap();
        let kept = match topo::intersect(&bored, &finished("a half space", half, tol), tol) {
            Ok(BooleanResult::Body(out)) => out.body,
            other => panic!("{off:e}: the trimmed block builds: {other:?}"),
        };
        for (op, r) in [
            ("block ∪ rod", topo::union(&kept, &rod, tol)),
            ("rod ∪ block", topo::union(&rod, &kept, tol)),
        ] {
            let by_name = r.as_ref().is_err_and(|e| {
                let said = format!("{e:?}");
                let narrow = said.contains("TiedFacesUnparted") && said.contains("cause: Narrow");
                let in_band = matches!(e, topo::BooleanError::Escalated { .. });
                narrow || (in_band && tol.eps() != 1e-9)
            });
            assert_eq!(by_name, refused, "{off:e} off, {op}: {r:?}");
            assert_eq!(r.is_err(), refused, "{off:e} off, {op}: {r:?}");
        }
    }
}

/// **Two unit walls a hundredth of a radian apart are read at their nodes as
/// any are**: the lens they bound is four pieces of wall, and at each node
/// the four pairs beside each other are tangent and share no sector. Every
/// pair is parted. Red if walls so near are read as one, or a corner between
/// arcs so near square to the axes is not decided.
#[test]
fn two_walls_a_hundredth_apart_are_read_at_their_nodes() {
    let tol = Tol::witness();
    let h = 260.0;
    let b = spin(&cyl(1.0, h), Vec3::new(1.0, 0.0, 0.0), 0.01);
    let (a, b) = (finished("A", cyl(1.0, h), tol), finished("B", b, tol));
    let out = match topo::intersect(&a, &b, tol) {
        Ok(BooleanResult::Body(out)) => out.body,
        other => panic!("the lens builds: {other:?}"),
    };
    let of = out.geometric();
    for (v, _) in out.vertices() {
        let read = of.facts().tied_faces(v);
        assert_eq!(read.len(), 4, "{v:?}: {read:?}");
        for pair in read {
            let why = pair.side().err();
            assert_eq!(why, Some(topo::NoSide::NoSharedSector), "{v:?}: {pair:?}");
        }
    }
    each_solid_is_embedded("0.01 apart", &out);
}
