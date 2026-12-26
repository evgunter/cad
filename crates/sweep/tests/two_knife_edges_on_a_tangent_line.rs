//! **Two edges on a tangent line, told apart by how their sheets bend.**
//! Where a plane and a cylinder's wall touch along a line, the material
//! beside the line is read off which side of each other the sheets bend
//! to (`topo`'s tier 3′, through `line_wedges`): every sheet leaves the
//! line along one of two rays, and the first order orders none of them.
//!
//! - Material in both thin wedges is two knife edges, plane | wall each,
//!   and passes; so do two solids' knife edges back to back.
//! - The two half planes an edge per wall makes there overlap where the
//!   thin wedges are material, and are disjoint where they are void.
//! - Two knife edges on one side of the line share material where one
//!   horn holds the other, and none where one ends at the wall the other
//!   starts from.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use profile::SketchPlane;
use sweep::test_support::{at_rest, prism_on, sketch_from_axes};
use topo::construction::{Construct, FaceSurface, MefSite};
use topo::{
    Body, BooleanError, Cell, CensusContact, ContactRecords, EdgeKey, FaceKey, SolidContainment,
    ValidationError, VoidContainment, VoidEvidence, insert_void, validate_geometric,
    validate_pseudomanifold,
};

pub(crate) fn tol() -> Tol {
    Tol::witness()
}

/// Where a section stands and how large it is: a frame, whose `x` runs
/// along the plane, `−y` into the material and `z` along the line, and a
/// scale.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pose {
    pub(crate) turned: bool,
    pub(crate) scale: f64,
}

pub(crate) const POSES: [Pose; 4] = [
    Pose {
        turned: false,
        scale: 1.0,
    },
    Pose {
        turned: true,
        scale: 1.0,
    },
    Pose {
        turned: false,
        scale: 12.5,
    },
    Pose {
        turned: true,
        scale: 0.25,
    },
];

impl Pose {
    fn frame(self) -> (Point3<f64>, [Vec3<f64>; 3]) {
        if self.turned {
            let (u, v) = (Vec3::new(0.6, 0.48, 0.64), Vec3::new(-0.8, 0.36, 0.48));
            (Point3::new(0.3, -0.7, 0.2), [u, v, u.cross(v)])
        } else {
            let axes = [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()];
            (Point3::origin(), axes)
        }
    }

    /// The point at `(x, y, z)` of the section's frame, in its scale.
    pub(crate) fn at(self, [x, y, z]: [f64; 3]) -> Point3<f64> {
        let (o, [u, v, w]) = self.frame();
        o + (u * x + v * y + w * z) * self.scale
    }

    /// The outline `verts` (`x`, `y`, the bulge of the segment that
    /// leaves there) over `z ∈ [from, to]`.
    pub(crate) fn prism(self, verts: &[(f64, f64, f64)], (from, to): (f64, f64)) -> Body<f64> {
        let (_, [u, v, _]) = self.frame();
        let plane: SketchPlane<f64> = sketch_from_axes(self.at([0.0, 0.0, from]), u, v, tol());
        let verts = verts
            .iter()
            .map(|&(x, y, bulge)| (Point2::new(x * self.scale, y * self.scale), bulge))
            .collect();
        prism_on(plane, verts, (to - from) * self.scale, tol())
    }
}

/// The bulge of a quarter turn.
fn quarter() -> f64 {
    std::f64::consts::FRAC_PI_8.tan()
}

/// The circle of radius `r` that touches the plane `y = 0` at the origin
/// from below, a vertex there and one opposite.
pub(crate) fn disc(r: f64) -> [(f64, f64, f64); 2] {
    [(0.0, 0.0, 1.0), (0.0, -2.0 * r, 1.0)]
}

/// The horn between the plane `y = 0` and the circle of radius `r` below
/// it, on the side `x·side > 0`, its cusp at the origin: along the plane
/// to `x = r`, down to the circle, and back up a quarter of it.
fn horn(r: f64, side: f64) -> [(f64, f64, f64); 3] {
    if side > 0.0 {
        [(0.0, 0.0, -quarter()), (r, -r, 0.0), (r, 0.0, 0.0)]
    } else {
        [(0.0, 0.0, 0.0), (-r, 0.0, 0.0), (-r, -r, -quarter())]
    }
}

/// The two records a contact of tier 3′ names, where it is one of cells.
fn cells(e: &ValidationError) -> Option<(Cell, Cell)> {
    let ValidationError::UnrecordedContact { contact, .. } = e else {
        return None;
    };
    Some(match *contact {
        CensusContact::VertexVertex { a, b } => (Cell::Vertex(a), Cell::Vertex(b)),
        CensusContact::VertexOnFace { vertex, face } => (Cell::Vertex(vertex), Cell::Face(face)),
        CensusContact::VertexOnEdge { vertex, edge } => (Cell::Vertex(vertex), Cell::Edge(edge)),
        CensusContact::EdgeEdgeOverlap { a, b } | CensusContact::EdgeEdgeCross { a, b, .. } => {
            (Cell::Edge(a), Cell::Edge(b))
        }
        CensusContact::EdgeFaceOverlap { edge, face } => (Cell::Edge(edge), Cell::Face(face)),
        CensusContact::ConformalPatch { ref finding }
        | CensusContact::FaceFaceTangent { ref finding } => {
            (Cell::Face(finding.pair.a), Cell::Face(finding.pair.b))
        }
        _ => return None,
    })
}

/// Tier 3′ of `body` once every contact it finds is recorded, less the
/// curved faces of two solids it does not examine
/// (`work/restread/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`),
/// and whether two edges lying along each other were among the contacts.
fn recorded_verdict(body: &Body<f64>) -> (Vec<ValidationError>, bool) {
    let mut pairs: Vec<(Cell, Cell)> = Vec::new();
    loop {
        let records = topo::test_support::records(body, pairs.iter().copied());
        let errors = validate_pseudomanifold(body, &records, tol())
            .err()
            .unwrap_or_default();
        let new: Vec<_> = errors
            .iter()
            .filter_map(cells)
            .filter(|pair| !pairs.contains(pair))
            .collect();
        if new.is_empty() {
            let rest = errors
                .into_iter()
                .filter(|e| !matches!(e, ValidationError::CensusUndecidable { .. }))
                .collect();
            let edges = |pair: &(Cell, Cell)| matches!(pair, (Cell::Edge(_), Cell::Edge(_)));
            return (rest, pairs.iter().any(edges));
        }
        pairs.extend(new);
    }
}

/// Holds `body`'s coincident edges to `overlap`: their wedges definitely
/// overlapping, or read and nothing refusing.
fn holds(what: &str, body: &Body<f64>, overlap: bool) {
    let (rest, read) = recorded_verdict(body);
    if overlap {
        assert!(
            rest.iter()
                .any(|e| matches!(e, ValidationError::CoincidentWedgesOverlap { .. })),
            "{what}: {rest:?}"
        );
    } else {
        assert!(read, "{what}: two edges lie along each other");
        assert_eq!(rest, [], "{what}");
    }
}

/// `body`'s volume, taken with its two coincident edges on record.
fn volume(body: &Body<f64>) -> f64 {
    let pairs = validate_pseudomanifold(body, &ContactRecords::default(), tol())
        .expect_err("the two edges are on no record");
    let records = topo::test_support::records(body, pairs.iter().filter_map(cells));
    let built = topo::Built::of(body.clone()).recording(records);
    let body = topo::finish(built, tol()).expect("the recorded body finishes");
    topo::test_support::pinned_volume("the knifed block", &body, tol()).volume
}

/// `cavity` inserted into `body`'s one solid.
fn hollowed(mut body: Body<f64>, cavity: Body<f64>) -> Body<f64> {
    let (solid, _) = body.solids().next().unwrap();
    let evidence = VoidEvidence {
        shells: cavity
            .shells()
            .map(|(k, _)| (k, VoidContainment::Probed(SolidContainment::In)))
            .collect(),
    };
    insert_void(&mut body, solid, cavity, &evidence).expect("the void door takes the rod");
    body
}

/// The one edge of `body` running between `a` and `b`.
fn edge_between(body: &Body<f64>, a: Point3<f64>, b: Point3<f64>) -> EdgeKey {
    let near = |v, p: Point3<f64>| {
        let at = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        (at - p).norm() < 1e-5
    };
    let found: Vec<_> = body
        .edges()
        .filter(|(e, _)| {
            let (start, end) = body.edge_vertices(*e).unwrap();
            (near(start, a) && near(end, b)) || (near(start, b) && near(end, a))
        })
        .map(|(e, _)| e)
        .collect();
    let [edge] = found[..] else {
        panic!("one edge between {a:?} and {b:?}, got {found:?}");
    };
    edge
}

/// **Material in both thin wedges, as two knife edges**: a block with a
/// vaulted cavity that touches its top from inside along a line ending
/// inside the top at both ends. The wall's edge on the line is doubled,
/// and the face between the two is the top's zero-area ring, so each of
/// the two is top | wall.
fn knifed(pose: Pose) -> Body<f64> {
    let block = pose.prism(
        &[
            (-3.0, -4.0, 0.0),
            (3.0, -4.0, 0.0),
            (3.0, 0.0, 0.0),
            (-3.0, 0.0, 0.0),
        ],
        (-1.0, 2.0),
    );
    // Two walls of unequal radii, so the edge between them on the line is
    // no seam of one face.
    let vault = [
        (0.0, 0.0, quarter()),
        (-1.0, -1.0, 0.0),
        (-1.0, -2.0, 0.0),
        (0.75, -2.0, 0.0),
        (0.75, -0.75, quarter()),
    ];
    let mut body = hollowed(block, pose.prism(&vault, (0.0, 1.0)));
    let ends = [pose.at([0.0; 3]), pose.at([0.0, 0.0, 1.0])];
    let seam = edge_between(&body, ends[0], ends[1]);
    let rims = [[-3.0, 0.0, -1.0], [3.0, 0.0, 2.0]]
        .map(|end| edge_between(&body, pose.at([3.0, 0.0, -1.0]), pose.at(end)));
    let faces = |body: &Body<f64>, e: EdgeKey| -> [FaceKey; 2] {
        let edge = body.get_edge(e).unwrap();
        [edge.he_plus, edge.he_minus].map(|he| body.face_of_half_edge(he).unwrap())
    };
    let [front, side] = rims.map(|e| faces(&body, e));
    let top = front
        .into_iter()
        .find(|f| side.contains(f))
        .expect("the two edges of the block's top share it");
    let he = body.get_edge(seam).unwrap().he_plus;
    let next = body.get_half_edge(he).unwrap().next;
    let (from, to) = {
        let (start, end) = body.edge_vertices(seam).unwrap();
        let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        (at(start), at(end))
    };
    let sliver = body
        .mef(
            MefSite::Chords { he1: he, he2: next },
            geom_brep::EdgeCurveSpec::line_between(from, to),
            FaceSurface::Inherit,
            tol(),
        )
        .expect("the wall's edge doubles");
    let of = |f: FaceKey| body.get_face(f).unwrap().surface;
    let tangent = |wall: FaceKey| geom_brep::EdgeDescriptionSpec::TangentIntersection {
        pair: geom_brep::SurfacePair::new(of(top), of(wall)),
        witness: from + (to - from) * 0.5,
    };
    let walls = [seam, sliver.edge].map(|e| {
        let wall = faces(&body, e)
            .into_iter()
            .find(|&f| f != sliver.face)
            .unwrap();
        (e, tangent(wall))
    });
    body.kfmrh_describing(top, sliver.face, &walls, tol())
        .expect("the face between the two edges is a ring of the top");
    body
}

/// Every pose of the knifed block is tier-3 valid and passes tier 3′ with
/// its two edges on record, the one contact tier 3′ finds without it.
#[test]
fn material_in_both_thin_wedges_passes_as_two_knife_edges() {
    for pose in POSES {
        let body = knifed(pose);
        assert_eq!(validate_geometric(&body, tol()), Ok(()), "{pose:?}: tier 3");
        let unrecorded = validate_pseudomanifold(&body, &ContactRecords::default(), tol())
            .expect_err("the two edges are on no record");
        assert!(
            matches!(
                unrecorded[..],
                [ValidationError::UnrecordedContact {
                    contact: CensusContact::EdgeEdgeOverlap { .. },
                    ..
                }]
            ),
            "{pose:?}: {unrecorded:?}"
        );
        holds(&format!("{pose:?}"), &body, false);
        let s = pose.scale;
        let volume = volume(&body);
        let vault = (1.0 + 0.75 * 0.75) * std::f64::consts::FRAC_PI_4 + 1.0 + 0.75 * 1.25;
        let want = (72.0 - vault) * s * s * s;
        assert!(
            (volume - want).abs() < 1e-9 * want,
            "{pose:?}: volume {volume}, want {want}"
        );
    }
}

/// The horn between the circles of radii `outer` and `inner < outer` that
/// touch `y = 0` at the origin from below, on the side `x > 0`, a quarter
/// radian of each.
fn between_circles(outer: f64, inner: f64) -> [(f64, f64, f64); 3] {
    let end = |r: f64| (r * 0.25_f64.sin(), r * (0.25_f64.cos() - 1.0));
    let bulge = (0.25_f64 / 4.0).tan();
    let ((xi, yi), (xo, yo)) = (end(inner), end(outer));
    [(0.0, 0.0, -bulge), (xi, yi, 0.0), (xo, yo, bulge)]
}

/// Two solids in one body, each a horn with its cusp on one line: back to
/// back, or one starting at the wall the other ends on, they share
/// nothing; one inside the other, their wedges overlap. A cavity's knife
/// slit shares nothing with a horn inside the cavity, and overlaps one
/// that reaches past its walls.
#[test]
fn two_horns_on_one_line_share_material_only_where_one_holds_the_other() {
    let block = [
        (-4.0, -5.0, 0.0),
        (4.0, -5.0, 0.0),
        (4.0, 4.0, 0.0),
        (-4.0, 4.0, 0.0),
    ];
    for pose in POSES {
        let solid = |verts: &[(f64, f64, f64)]| pose.prism(verts, (0.0, 1.0));
        let slit = |r| hollowed(pose.prism(&block, (-1.0, 2.0)), solid(&horn(r, 1.0)));
        let (thick, inside) = (solid(&horn(1.0, 1.0)), solid(&between_circles(3.0, 2.0)));
        for (name, host, guest, overlap) in [
            ("back to back", &thick, &solid(&horn(1.0, -1.0)), false),
            (
                "back to back, unequal",
                &thick,
                &solid(&horn(0.5, -1.0)),
                false,
            ),
            (
                "one on the other's wall",
                &thick,
                &solid(&between_circles(1.0, 0.5)),
                false,
            ),
            ("one in the other", &thick, &inside, true),
            ("one over the other", &inside, &thick, true),
            ("a slit and a horn in it", &slit(1.0), &inside, false),
            ("a slit and a horn past it", &slit(2.5), &inside, true),
        ] {
            let mut body = host.clone();
            topo::graft_disjoint(&mut body, guest).unwrap();
            holds(&format!("{pose:?}, {name}"), &body, overlap);
        }
    }
}

/// **An edge per wall, on a line two walls touch along**, reads disjoint
/// where the thin wedges between the walls are void, two rods side by
/// side, and overlapping where they are material, a rod's cavity against
/// the wall of the rod it is in: the two half planes are one first order
/// in both. On a line so short that the bend over its own length is
/// inside the band, the walls' reach across it reads the same.
#[test]
fn an_edge_per_wall_overlaps_where_the_thin_wedges_are_material() {
    let short = (3e4 * tol().eps()).max(1e-6);
    for pose in POSES {
        for long in [1.0, short] {
            let what = format!("{pose:?}, over {long:e}");
            let rod = |r: f64| pose.prism(&disc(r), (0.0, long));
            for r in [1.0, 0.3] {
                // A rod above the plane, touching it at the origin.
                let above = pose.prism(&[(0.0, 0.0, 1.0), (0.0, 2.0 * r, 1.0)], (0.0, long));
                let mut side_by_side = rod(1.0);
                topo::graft_disjoint(&mut side_by_side, &above).unwrap();
                holds(&format!("{what}, two rods, {r}"), &side_by_side, false);
            }
            // The Boolean's form of the same line, at its result gate.
            let [fat, thin] = [2.0, 1.0].map(|r| at_rest(&rod(r), tol()));
            let cut = topo::subtract(&fat, &thin, tol());
            assert!(
                matches!(
                    cut,
                    Err(BooleanError::LineWedges {
                        fault: topo::LineWedgeFault::Overlap { .. },
                        ..
                    })
                ),
                "{what}: {cut:?}"
            );
        }
        let nested = hollowed(
            pose.prism(&disc(2.0), (0.0, 1.0)),
            pose.prism(&disc(1.0), (0.25, 0.75)),
        );
        holds(&format!("{pose:?}, nested"), &nested, true);
    }
}
