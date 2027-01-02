//! **An edge that ends where its spline crosses itself** is read by the faces it
//! bounds: the loop that it could take in as well lies off its own wall. Where the
//! wall holds the loop too, nothing in the file says which is meant.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::fmt::Write as _;
use std::sync::Arc;

use geom::NurbsCurve3;
use geom_core::{Point3, Tol, Vec3};
use step_import::{ImportOptions, StepImport, import_step};

fn tol() -> Tol {
    Tol::witness()
}

/// The distance the files state points as one at, in metres.
const U: f64 = 1e-6;

/// A cubic in the plane `z = 0` that crosses itself once, and the two parameters
/// it does so at. It is its own mirror image in `x = 1/2`.
fn crossing() -> (Arc<NurbsCurve3<f64>>, f64, f64) {
    let knots = [[0.0; 4], [1.0; 4]].concat();
    let knots = geom_core::spline::KnotVector::clamped(knots, 3).unwrap();
    let control = [(0.0, 0.0), (3.0, 2.0), (-2.0, 2.0), (1.0, 0.0)];
    let control = control.map(|(x, y)| Point3::new(x, y, 0.0)).to_vec();
    let n = NurbsCurve3::new(knots, control, vec![1.0; 4]).unwrap();
    let (mut lo, mut hi) = (0.01, 0.49);
    for _ in 0..100 {
        let middle = geom::mid_param(lo, hi);
        if (n.eval(middle).x - 0.5) * (n.eval(0.01).x - 0.5) > 0.0 {
            lo = middle;
        } else {
            hi = middle;
        }
    }
    (Arc::new(n), lo, 1.0 - lo)
}

/// The records of a file, and the number of the last one.
struct File {
    text: String,
    last: usize,
}

impl File {
    fn put(&mut self, record: &str) -> String {
        self.last += 1;
        writeln!(self.text, "#{}={record};", self.last).unwrap();
        format!("#{}", self.last)
    }
    fn point(&mut self, p: Point3<f64>) -> String {
        self.put(&format!(
            "CARTESIAN_POINT('',({:?},{:?},{:?}))",
            p.x, p.y, p.z
        ))
    }
    fn direction(&mut self, v: Vec3<f64>) -> String {
        self.put(&format!("DIRECTION('',({:?},{:?},{:?}))", v.x, v.y, v.z))
    }
    fn plane(&mut self, at: Point3<f64>, normal: Vec3<f64>, along: Vec3<f64>) -> String {
        let (at, n, x) = (
            self.point(at),
            self.direction(normal),
            self.direction(along),
        );
        let place = self.put(&format!("AXIS2_PLACEMENT_3D('',{at},{n},{x})"));
        self.put(&format!("PLANE('',{place})"))
    }
    /// A face on `surface` within the edges named, each with the way it is run.
    fn face(&mut self, surface: &str, edges: &[(&String, bool)]) -> String {
        let run = |way: bool| if way { ".T." } else { ".F." };
        let uses: Vec<_> = edges
            .iter()
            .map(|(e, way)| self.put(&format!("ORIENTED_EDGE('',*,*,{e},{})", run(*way))))
            .collect();
        let around = self.put(&format!("EDGE_LOOP('',({}))", uses.join(",")));
        let bound = self.put(&format!("FACE_OUTER_BOUND('',{around},.T.)"));
        self.put(&format!("ADVANCED_FACE('',({bound}),{surface},.T.)"))
    }
}

/// A prism of height 1 on a foot of four sides, of which the first runs along the
/// whole of `curve`'s record from `from` to `to`, on a wall extruded from the part
/// of the curve over `wall`, or on a plane. The sides beside it lean out from it to
/// 1 m off.
fn prism(
    curve: &NurbsCurve3<f64>,
    (from, to): (f64, f64),
    wall: Option<(f64, f64)>,
) -> (String, f64) {
    let (a, b) = (curve.eval(from), curve.eval(to));
    let along = (b - a).normalize();
    let up = Vec3::new(0.0, 0.0, 1.0);
    let inward = up.cross(along);
    let foot = [a, b, b + inward + along * 0.5, a + inward - along * 0.5];
    let area = a.distance(b) + 0.5;
    let mut file = File {
        text: String::new(),
        last: 0,
    };
    let f = &mut file;
    let corners = [0.0, 1.0].map(|z| foot.map(|p| p + up * z));
    let vertices = corners.map(|level| {
        level.map(|p| {
            let p = f.point(p);
            f.put(&format!("VERTEX_POINT('',{p})"))
        })
    });
    let spline = |f: &mut File, z: f64| {
        let points: Vec<_> = curve
            .control()
            .iter()
            .map(|&p| f.point(p + up * z))
            .collect();
        f.put(&format!(
            "B_SPLINE_CURVE_WITH_KNOTS('',3,({}),.UNSPECIFIED.,.F.,.T.,(4,4),(0.,1.),.UNSPECIFIED.)",
            points.join(",")
        ))
    };
    let line = |f: &mut File, p: Point3<f64>, q: Point3<f64>| {
        let (at, way) = (f.point(p), f.direction((q - p).normalize()));
        let way = f.put(&format!("VECTOR('',{way},1.)"));
        f.put(&format!("LINE('',{at},{way})"))
    };
    let edge = |f: &mut File, v: &String, w: &String, on: &String| {
        f.put(&format!("EDGE_CURVE('',{v},{w},{on},.T.)"))
    };
    let around = [0, 1].map(|level| {
        [0, 1, 2, 3].map(|i| {
            let next = (i + 1) % 4;
            let on = if i == 0 {
                spline(f, [0.0, 1.0][level])
            } else {
                line(f, corners[level][i], corners[level][next])
            };
            edge(f, &vertices[level][i], &vertices[level][next], &on)
        })
    });
    let risers = [0, 1, 2, 3].map(|i| {
        let on = line(f, corners[0][i], corners[1][i]);
        edge(f, &vertices[0][i], &vertices[1][i], &on)
    });
    let extruded = wall.map(|wall| {
        let (part, (lo, hi)) = curve.cut_to(wall).unwrap();
        let rows: Vec<String> = part
            .control()
            .iter()
            .map(|&p| format!("({},{})", f.point(p), f.point(p + up)))
            .collect();
        f.put(&format!(
            "B_SPLINE_SURFACE_WITH_KNOTS('',3,1,({}),.UNSPECIFIED.,.F.,.F.,.F.,(4,4),(2,2),\
         ({lo:?},{hi:?}),(0.,1.),.UNSPECIFIED.)",
            rows.join(",")
        ))
    });
    let mut faces = Vec::new();
    for i in 0..4 {
        let next = (i + 1) % 4;
        let surface = match &extruded {
            Some(surface) if i == 0 => surface.clone(),
            _ => {
                let way = (foot[next] - foot[i]).normalize();
                f.plane(foot[i], way.cross(up), way)
            }
        };
        let edges = [
            (&around[0][i], true),
            (&risers[next], true),
            (&around[1][i], false),
            (&risers[i], false),
        ];
        faces.push(f.face(&surface, &edges));
    }
    let top = f.plane(corners[1][0], up, along);
    faces.push(f.face(&top, &[0, 1, 2, 3].map(|i| (&around[1][i], true))));
    let bottom = f.plane(corners[0][0], -up, along);
    faces.push(f.face(&bottom, &[3, 2, 1, 0].map(|i| (&around[0][i], false))));
    let shell = f.put(&format!("CLOSED_SHELL('',({}))", faces.join(",")));
    let solid = f.put(&format!("MANIFOLD_SOLID_BREP('',{shell})"));
    let length = f.put("(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT($,.METRE.))");
    let angle = f.put("(NAMED_UNIT(*)PLANE_ANGLE_UNIT()SI_UNIT($,.RADIAN.))");
    let cone = f.put("(NAMED_UNIT(*)SI_UNIT($,.STERADIAN.)SOLID_ANGLE_UNIT())");
    let near = f.put(&format!(
        "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE({U:?}),{length},'','')"
    ));
    let context = f.put(&format!(
        "(GEOMETRIC_REPRESENTATION_CONTEXT(3)GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT(({near}))\
         GLOBAL_UNIT_ASSIGNED_CONTEXT(({length},{angle},{cone}))REPRESENTATION_CONTEXT('',''))"
    ));
    f.put(&format!(
        "ADVANCED_BREP_SHAPE_REPRESENTATION('',({solid}),{context})"
    ));
    let text = format!(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\n\
         FILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN'));\nENDSEC;\n\
         DATA;\n{}ENDSEC;\nEND-ISO-10303-21;\n",
        file.text
    );
    (text, area)
}

/// An edge of `length` that ends 0.3 [`U`] short of the crossing, on the pass
/// before the loop or on the one after it.
fn beside(after: bool, length: f64) -> (Arc<NurbsCurve3<f64>>, (f64, f64)) {
    let (n, a, b) = crossing();
    let speed = n.deriv(a).norm();
    let (near, far) = (0.3 * U / speed, (0.3 * U + length) / speed);
    let run = if after {
        (b + near, b + far)
    } else {
        (a - far, a - near)
    };
    (n, run)
}

/// **A side that ends at its curve's crossing is that side**, however short, on a
/// wall that the loop runs clear of, a spline's or a plane. A side that the run's
/// tolerance does not tell from none is no edge, and a spline wall no wider than
/// the file's band is no wall, whatever its curve does.
#[test]
fn a_side_that_ends_at_a_crossing_imports() {
    for after in [false, true] {
        for length in [2.0, 9.0, 15.0, 1000.0] {
            if length * U <= 10.0 * tol().eps() {
                continue;
            }
            let (n, run) = beside(after, length * U);
            let extruded = (length > 10.0).then_some(Some(run));
            for wall in [None].into_iter().chain(extruded) {
                let what = format!("{length} u, after the loop: {after}, on {wall:?}");
                let (text, volume) = prism(&n, run, wall);
                match import_step(&text, &ImportOptions::default(), tol()) {
                    Ok(StepImport::Solid { body, .. }) => {
                        let cells = [body.faces().count(), body.edges().count()];
                        assert_eq!(cells, [6, 12], "{what}");
                        let got = topo::test_support::pinned_volume("the prism", &body, tol());
                        assert!((got.volume - volume).abs() < 1e-5, "{what}: {}", got.volume);
                    }
                    Ok(other) => panic!("{what}: one solid, not {other:?}"),
                    Err(e) => panic!("{what}: {}", e.render()),
                }
            }
        }
    }
}

/// **A wall that holds the loop as well leaves the edge unsaid**, and the vertex
/// refuses.
#[test]
fn a_side_whose_wall_holds_the_loop_refuses() {
    for after in [false, true] {
        let (n, run) = beside(after, 1000.0 * U);
        let (text, _) = prism(&n, run, Some(n.domain()));
        let refused = import_step(&text, &ImportOptions::default(), tol()).unwrap_err();
        let refused = refused.render();
        for says in ["VertexToOtherPass", "cut to the edge's own stretch"] {
            assert!(refused.contains(says), "{refused}");
        }
    }
}
