//! **A faceted cone imports at the file's own uncertainty**: the review of
//! main's merge into the definite-sign branch. Each facet's neighbour
//! folds by a few degrees, and no corner of one stands past the band from
//! the other's plane, though the body is thousands of ε wide.

#![allow(clippy::unwrap_used, clippy::panic)]
use geom_core::Tol;
use std::fmt::Write as _;
use step_import::{ImportOptions, StepImport, import_step};
type P = [f64; 3];
fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: P, b: P) -> P {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit(a: P) -> P {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    [a[0] / l, a[1] / l, a[2] / l]
}
fn t(p: P) -> String {
    format!("({:?}, {:?}, {:?})", p[0], p[1], p[2])
}
/// The planar-faced solid of `faces`, each a loop of vertices outside in order.
fn step(points: &[P], faces: &[Vec<usize>], eps: f64) -> String {
    let mut s = String::from(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''), '2;1');\nFILE_NAME('part.step', '1970-01-01T00:00:00', (''), (''), 'x', '', '');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }'));\nENDSEC;\nDATA;\n",
    );
    let mut n = 0usize;
    let mut put = |s: &mut String, x: String| {
        n += 1;
        writeln!(s, "#{n} = {x};").unwrap();
        n
    };
    let verts: Vec<usize> = points
        .iter()
        .map(|&p| {
            let c = put(&mut s, format!("CARTESIAN_POINT('', {})", t(p)));
            put(&mut s, format!("VERTEX_POINT('', #{c})"))
        })
        .collect();
    let mut edges = std::collections::BTreeMap::new();
    let mut out = Vec::new();
    for f in faces {
        let mut loops = Vec::new();
        for i in 0..f.len() {
            let (a, b) = (f[i], f[(i + 1) % f.len()]);
            let key = (a.min(b), a.max(b));
            let e = *edges.entry(key).or_insert_with(|| {
                let (p, q) = (points[key.0], points[key.1]);
                let c = put(&mut s, format!("CARTESIAN_POINT('', {})", t(p)));
                let d = put(&mut s, format!("DIRECTION('', {})", t(unit(sub(q, p)))));
                let v = put(&mut s, format!("VECTOR('', #{d}, 1.0)"));
                let l = put(&mut s, format!("LINE('', #{c}, #{v})"));
                put(
                    &mut s,
                    format!(
                        "EDGE_CURVE('', #{}, #{}, #{l}, .T.)",
                        verts[key.0], verts[key.1]
                    ),
                )
            });
            loops.push(format!(
                "#{}",
                put(
                    &mut s,
                    format!(
                        "ORIENTED_EDGE('', *, *, #{e}, {})",
                        if a < b { ".T." } else { ".F." }
                    )
                )
            ));
        }
        let (p, q, r) = (
            points[f[0]],
            points[f[1]],
            points[f[f.len() / 2 + usize::from(f.len() == 3)]],
        );
        let (x, z) = (unit(sub(q, p)), unit(cross(sub(q, p), sub(r, p))));
        let c = put(&mut s, format!("CARTESIAN_POINT('', {})", t(p)));
        let (dz, dx) = (
            put(&mut s, format!("DIRECTION('', {})", t(z))),
            put(&mut s, format!("DIRECTION('', {})", t(x))),
        );
        let a = put(
            &mut s,
            format!("AXIS2_PLACEMENT_3D('', #{c}, #{dz}, #{dx})"),
        );
        let plane = put(&mut s, format!("PLANE('', #{a})"));
        let el = put(&mut s, format!("EDGE_LOOP('', ({}))", loops.join(", ")));
        let fb = put(&mut s, format!("FACE_OUTER_BOUND('', #{el}, .T.)"));
        out.push(format!(
            "#{}",
            put(&mut s, format!("ADVANCED_FACE('', (#{fb}), #{plane}, .T.)"))
        ));
    }
    let shell = put(&mut s, format!("CLOSED_SHELL('', ({}))", out.join(", ")));
    let solid = put(&mut s, format!("MANIFOLD_SOLID_BREP('part', #{shell})"));
    let c = put(&mut s, "CARTESIAN_POINT('', (0.0, 0.0, 0.0))".into());
    let (dz, dx) = (
        put(&mut s, "DIRECTION('', (0.0, 0.0, 1.0))".into()),
        put(&mut s, "DIRECTION('', (1.0, 0.0, 0.0))".into()),
    );
    let ax = put(
        &mut s,
        format!("AXIS2_PLACEMENT_3D('', #{c}, #{dz}, #{dx})"),
    );
    let m = put(
        &mut s,
        "( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT($, .METRE.) )".into(),
    );
    let r = put(
        &mut s,
        "( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($, .RADIAN.) )".into(),
    );
    let sr = put(
        &mut s,
        "( NAMED_UNIT(*) SI_UNIT($, .STERADIAN.) SOLID_ANGLE_UNIT() )".into(),
    );
    let u = put(
        &mut s,
        format!(
            "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE({eps:.6E}), #{m}, 'distance_accuracy_value', '')"
        ),
    );
    let ctx = put(
        &mut s,
        format!(
            "( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{u})) GLOBAL_UNIT_ASSIGNED_CONTEXT((#{m}, #{r}, #{sr})) REPRESENTATION_CONTEXT('Context #1', '3D') )"
        ),
    );
    let rep = put(
        &mut s,
        format!("ADVANCED_BREP_SHAPE_REPRESENTATION('', (#{ax}, #{solid}), #{ctx})"),
    );
    let ac = put(
        &mut s,
        "APPLICATION_CONTEXT('core data for automotive mechanical design processes')".into(),
    );
    let pc = put(&mut s, format!("PRODUCT_CONTEXT('', #{ac}, 'mechanical')"));
    let pr = put(&mut s, format!("PRODUCT('part', 'part', '', (#{pc}))"));
    let pf = put(
        &mut s,
        format!("PRODUCT_DEFINITION_FORMATION('', '', #{pr})"),
    );
    let pdc = put(
        &mut s,
        format!("PRODUCT_DEFINITION_CONTEXT('part definition', #{ac}, 'design')"),
    );
    let pd = put(
        &mut s,
        format!("PRODUCT_DEFINITION('design', '', #{pf}, #{pdc})"),
    );
    let ps = put(&mut s, format!("PRODUCT_DEFINITION_SHAPE('', '', #{pd})"));
    put(
        &mut s,
        format!("SHAPE_DEFINITION_REPRESENTATION(#{ps}, #{rep})"),
    );
    s.push_str("ENDSEC;\nEND-ISO-10303-21;\n");
    s
}
fn ring(r: f64, z: f64, n: usize) -> Vec<P> {
    (0..n)
        .map(|i| {
            let a = core::f64::consts::TAU * i as f64 / n as f64;
            [r * a.cos(), r * a.sin(), z]
        })
        .collect()
}
/// **A cone and a countersink of 100 facets import**, 2 mm and 3 mm in
/// radius at ε = 1e-6: every face of the file is a face of the body. A
/// facet's far corner stands 7.3ε and 8.4ε off its neighbour's plane.
#[test]
fn a_cone_and_a_countersink_of_a_hundred_facets_import() {
    let eps = Tol::witness().eps();
    let n = 100;
    let mut cone = ring(2e3 * eps, 0.0, n);
    cone.push([0.0, 0.0, 5e3 * eps]);
    let mut cone_faces: Vec<Vec<usize>> = vec![(0..n).rev().collect()];
    cone_faces.extend((0..n).map(|i| vec![i, (i + 1) % n, n]));
    let mut sink = ring(3e3 * eps, 0.0, n);
    sink.extend(ring(2e3 * eps, 1e3 * eps, n));
    let mut sink_faces: Vec<Vec<usize>> = vec![(0..n).rev().collect(), (n..2 * n).collect()];
    sink_faces.extend((0..n).map(|i| {
        let j = (i + 1) % n;
        vec![i, j, n + j, n + i]
    }));
    for (what, points, faces) in [
        ("cone", cone, cone_faces),
        ("countersink", sink, sink_faces),
    ] {
        let text = step(&points, &faces, eps);
        match import_step(&text, &ImportOptions::default(), Tol::witness()) {
            Ok(StepImport::Solid { body, .. }) => {
                assert_eq!(body.faces().count(), faces.len(), "{what}");
            }
            other => panic!("the {what} imports: {other:?}"),
        }
    }
}
