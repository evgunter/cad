#![allow(clippy::all)]
use geom::Curve3;
use geom_core::{Affine3, Mat3, Point2};
use geom_core::{Point3, Tol, Vec3};
use profile::RawLoop;
use topo::{
    AtRestBody, BooleanResult, Cell, CensusContact, ContactRecords, ValidationError,
    validate_pseudomanifold,
};

fn tol() -> Tol {
    Tol::witness()
}

/// `arrivals` in one body, read by the census with every touch it names
/// between vertices and edges stated: the spline edges it names running
/// together, and what it still finds, past the curved face pairs of two
/// parts that it cannot read yet (`CensusUndecidable`).
fn assembled(arrivals: [&AtRestBody<f64>; 2]) -> (usize, Vec<ValidationError>) {
    let mut joined = topo::Assembled::<f64>::new();
    for arrival in arrivals {
        joined.graft_finished(arrival, None, tol()).unwrap();
    }
    let read = topo::finish_assembled(joined, tol()).expect("tier 3");
    let on_spline = |e| {
        let edge = read.body.edge(e).unwrap().certified().unwrap();
        matches!(edge.carrier(), Curve3::Nurbs(_) | Curve3::Periodic(_))
    };
    let mut rims = 0;
    let mut pairs = Vec::new();
    for found in &read.findings {
        let ValidationError::UnrecordedContact { contact, .. } = found else {
            continue;
        };
        match *contact {
            CensusContact::EdgeEdgeOverlap { a, b } => {
                rims += usize::from(on_spline(a) && on_spline(b));
                pairs.push((Cell::Edge(a), Cell::Edge(b)));
            }
            CensusContact::VertexVertex { a, b } => pairs.push((Cell::Vertex(a), Cell::Vertex(b))),
            _ => {}
        }
    }
    let stated: ContactRecords = topo::test_support::records(&read.body, pairs);
    let mut found = validate_pseudomanifold(&read.body, &stated, tol())
        .err()
        .unwrap_or_default();
    found.retain(|f| !matches!(f, ValidationError::CensusUndecidable { .. }));
    (rims, found)
}

fn body(r: BooleanResult<f64>) -> AtRestBody<f64> {
    match r {
        BooleanResult::Body(b) => b.body,
        _ => panic!(),
    }
}
fn main() {
    let tol = tol();
    let t = sweep::test_support::revolved_about_y(
        vec![(Point2::new(2.0, -0.5), 1.0), (Point2::new(2.0, 0.5), 1.0)],
        sweep::Revolution::Full,
        tol,
    );
    let t = sweep::test_support::finished("t", t, tol);
    {
        let (what, n) = ("steep", Vec3::new(1.0, 0.3, 0.2));
        let o = Point3::new(0.0, 0.1, 0.0);
        let d = n.normalize();
        let u = d.cross(Vec3::new(0.0, 1.0, 0.0)).normalize();
        let v = d.cross(u);
        let plane = profile::SketchPlane::from_frame(geom_core::test_support::rigid(
            &Affine3::from_parts(Mat3::from_cols(u, v, d), o - Point3::origin()),
            tol,
        ));
        let sq = profile::ProfileLoop::polygon([
            Point2::new(-6.0, -6.0),
            Point2::new(6.0, -6.0),
            Point2::new(6.0, 6.0),
            Point2::new(-6.0, 6.0),
        ]);
        let p = profile::Profile::new(plane, vec![sq])
            .validate(tol)
            .unwrap();
        let p = sweep::extrude(
            &p,
            sweep::Extrusion::Distance {
                depth: 12.0,
                side: sweep::ExtrudeSide::Along,
            },
            tol,
        )
        .unwrap()
        .body
        .into_body();
        let p = sweep::test_support::finished("p", p, tol);
        let (a, b) = match (topo::intersect(&t, &p, tol), topo::subtract(&t, &p, tol)) {
            (Ok(a), Ok(b)) => (body(a), body(b)),
            (a, b) => {
                println!("{what}: cut refused {:?} {:?}", a.err(), b.err());
                return;
            }
        };

        for (w, pair) in [("parts", [&a, &b]), ("twice", [&a, &a])] {
            let (rims, found) = assembled(pair);
            println!("{w}: rims {rims}, {} findings", found.len());
            for f in found {
                println!("  {:.300}", format!("{f:?}"));
            }
        }
    }
}
