//! **A recorded edge in another solid's face licenses the coincidence and
//! not the side** (`crates/topo/README.md`, C2): with the overlap and its two
//! ends recorded, the census and the gate each say where the two materials
//! overlap, or refuse the sides as undecided.
#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{corners, prism_on, revolved_about_y_at, sketch_from_axes};
use topo::{Body, Cell, CensusContact, ContactRecords, ValidationError};

fn tol() -> Tol {
    Tol::witness()
}

type Section = Vec<(f64, f64, f64)>;

fn two(a: &Body<f64>, b: &Body<f64>) -> Body<f64> {
    let mut m = a.clone();
    topo::graft_disjoint(&mut m, b).unwrap();
    m
}

fn prism(section: &Section, z: f64, h: f64) -> Body<f64> {
    let plane = sketch_from_axes(
        Point3::new(0.0, 0.0, z),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        tol(),
    );
    let verts = section.iter().map(|&(x, y, b)| (Point2::new(x, y), b));
    prism_on(plane, verts.collect(), h, tol())
}

/// Three sections whose arc dips into the block's top beside the edge that
/// lies in it, by 5e-7 to 3e-6.
fn dips() -> [(Section, Section); 3] {
    [
        (
            vec![
                (0.0, 0.0, 0.0),
                (-0.005481702755766581, 0.01890988466250788, 0.0),
                (-1.6630930583063055, 0.9430468350931784, 0.2647744967338014),
            ],
            vec![
                (-0.05989068668566425, 0.0, 0.0),
                (-0.052979726328140284, -0.02150992211606963, 0.0),
                (0.30721192486883814, -0.02150992211606963, 0.0),
                (0.30721192486883814, 0.06790539426136624, 0.0),
                (0.05957219682032908, 0.06790539426136624, 0.0),
                (0.000458912319711936, 0.0, 0.0),
            ],
        ),
        (
            vec![
                (0.0, 0.0, 0.06045583664629101),
                (0.06699197342147839, 0.09537497405920692, 0.0),
                (
                    -0.027759417726279975,
                    0.0008610102476207405,
                    0.016307218878286695,
                ),
            ],
            vec![
                (-0.1563068775446596, 0.0, 0.0),
                (-0.1798744584883863, -0.8264555419111551, 0.0),
                (-0.04724342648940792, -0.8264555419111551, 0.0),
                (0.057543026485245646, 0.0, 0.0),
            ],
        ),
        (
            vec![
                (0.0, 0.0, 0.0),
                (-0.013473793949367274, 0.13105927467339804, 0.0),
                (
                    -0.07883428203269344,
                    0.0014922402997720194,
                    0.009974592784591757,
                ),
            ],
            vec![
                (-0.07212576294768253, 0.0, 0.0),
                (-0.06460107524086688, -0.03418707000394932, 0.0),
                (0.3316002526495987, -0.03418707000394932, 0.0),
                (0.2981322124994566, 0.0, 0.0),
            ],
        ),
    ]
}

/// A rod of radius 0.2 and a longer block whose top holds the rod's seam: at
/// rest on it, or sunk in it where the block is turned about the seam.
fn rod_and_block(turn: f64) -> Body<f64> {
    let rod = revolved_about_y_at(
        corners::<f64>(&[(0.0, 0.0), (0.2, 0.0), (0.2, 1.0), (0.0, 1.0)]),
        Revolution::Full,
        tol(),
    );
    let (radial, round) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
    let up = round * f64::sin(turn) - radial * f64::cos(turn);
    let block = prism_on(
        sketch_from_axes(
            Point3::new(0.2, -0.5, 0.0),
            up.cross(Vec3::new(0.0, 1.0, 0.0)),
            up,
            tol(),
        ),
        corners::<f64>(&[(-1.0, -0.5), (1.0, -0.5), (1.0, 0.0), (-1.0, 0.0)]),
        2.0,
        tol(),
    );
    two(&block, &rod)
}

fn records_of(body: &Body<f64>, found: &[ValidationError], ends: bool) -> ContactRecords {
    let pairs = found.iter().filter_map(|e| match e {
        ValidationError::UnrecordedContact { contact, .. } => match *contact {
            CensusContact::EdgeFaceOverlap { edge, face } => {
                Some((Cell::Edge(edge), Cell::Face(face)))
            }
            CensusContact::VertexOnFace { vertex, face } if ends => {
                Some((Cell::Vertex(vertex), Cell::Face(face)))
            }
            CensusContact::EdgeEdgeCross { a, b, .. } if ends => {
                Some((Cell::Edge(a), Cell::Edge(b)))
            }
            _ => None,
        },
        _ => None,
    });
    topo::test_support::records(body, pairs)
}

/// What the census and the gate say of `body` once each edge that lies in a
/// face of the other solid is recorded, with its two ends or alone.
fn read(what: &str, body: Body<f64>, ends: bool) -> [(&'static str, Vec<ValidationError>); 2] {
    let bare = topo::validate_pseudomanifold(&body, &ContactRecords::default(), tol())
        .err()
        .unwrap_or_default();
    let records = records_of(&body, &bare, ends);
    let count = if ends { 3 } else { 1 };
    assert_eq!(records.rows().len(), count, "{what}: an overlap, its ends");
    let census = topo::validate_pseudomanifold(&body, &records, tol());
    let gate = topo::finish(topo::Built::of(body).recording(records), tol());
    [
        ("census", census.err().unwrap_or_default()),
        (
            "gate",
            gate.err()
                .map_or_else(Vec::new, |found| found.as_slice().to_vec()),
        ),
    ]
}

fn overlaps(found: &[ValidationError]) -> bool {
    let named = |e: &ValidationError| {
        matches!(
            e,
            ValidationError::TouchInterference {
                a: Cell::Edge(_),
                b: Cell::Face(_),
                ..
            }
        )
    };
    found.iter().any(named)
}

fn undecided(found: &[ValidationError]) -> bool {
    let named =
        |e: &ValidationError| matches!(e, ValidationError::FaceThroughEdgeWedgeUndecided { .. });
    found.iter().any(named)
}

/// The dips are past the band, so either refusal is right: an overlap where
/// the reading gets that far, and undecided where it does not.
#[test]
fn a_wall_dipping_beside_its_recorded_edge_does_not_pass() {
    for (i, (a, b)) in dips().iter().enumerate() {
        for (z, h) in [(-0.5, 2.0), (0.25, 0.5)] {
            let what = format!("dip {i}, block from {z}");
            let body = two(&prism(b, z, h), &prism(a, 0.0, 1.0));
            for ends in [true, false] {
                for (door, found) in read(&what, body.clone(), ends) {
                    assert!(
                        overlaps(&found) || undecided(&found),
                        "{what}, ends {ends}, at the {door}: {found:?}"
                    );
                }
            }
        }
    }
}

/// The gate finishes the rod at rest. The census cannot place either solid by
/// its corners there, which all lie on the other, and says nothing of the
/// recorded edge.
#[test]
fn a_rod_sunk_by_its_recorded_seam_is_named() {
    let [(_, census), (_, gate)] = read("at rest", rod_and_block(0.0), true);
    assert!(gate.is_empty(), "at rest, at the gate: {gate:?}");
    assert!(
        !overlaps(&census) && !undecided(&census),
        "at rest, at the census: {census:?}"
    );
    for turn in [0.3, core::f64::consts::FRAC_PI_2, core::f64::consts::PI] {
        for ends in [true, false] {
            for (door, found) in read("sunk", rod_and_block(turn), ends) {
                assert!(
                    overlaps(&found),
                    "turned {turn}, ends {ends}, at the {door}: {found:?}"
                );
            }
        }
    }
}
