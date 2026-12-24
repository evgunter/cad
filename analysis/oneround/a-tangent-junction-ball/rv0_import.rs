//! Item 0 probe: a ball with two flat faces whose circles touch at one
//! point P (the two planes meet along a line tangent to the sphere at P),
//! through `import_step`; then tessellation and mass properties.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::nursery,
    clippy::disallowed_methods
)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]
#![allow(missing_docs)]

use geom_core::Tol;
use step_import::{ImportOptions, StepImport, import_step};

type V3 = [f64; 3];
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn mul(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit(a: V3) -> V3 {
    mul(a, 1.0 / dot(a, a).sqrt())
}
fn f(p: V3) -> String {
    format!("({:.17E},{:.17E},{:.17E})", p[0], p[1], p[2])
}

/// Ball of radius `r` at `centre`, axis `axis`; P = centre + r·u; the two
/// planes contain the line through P along `t` (tangent to the sphere),
/// with normals cos β·u ± sin β·w, w = u × t: the caps they cut off have
/// angular radii `b1`, `b2` and touch at P. `gap` moves plane 2 along its
/// normal (0: tangent; > 0: the circles part; < 0: they cross — control).
fn ball_two_flats(r: f64, centre: V3, axis: V3, u: V3, t: V3, b1: f64, b2: f64) -> String {
    let (u, t) = (unit(u), unit(t));
    let w = cross(u, t);
    let n1 = add(mul(u, b1.cos()), mul(w, b1.sin()));
    let n2 = add(mul(u, b2.cos()), mul(w, -b2.sin()));
    let p = add(centre, mul(u, r));
    let c1 = add(centre, mul(n1, r * b1.cos()));
    let c2 = add(centre, mul(n2, r * b2.cos()));
    let (r1, r2) = (r * b1.sin(), r * b2.sin());
    let x1 = unit([p[0] - c1[0], p[1] - c1[1], p[2] - c1[2]]);
    let x2 = unit([p[0] - c2[0], p[1] - c2[1], p[2] - c2[2]]);
    let ax = unit(axis);
    let refd = unit(cross(
        ax,
        if ax[0].abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        },
    ));
    format!(
        "ISO-10303-21;
HEADER;
FILE_DESCRIPTION(('probe'),'2;1');
FILE_NAME('probe','2026-12-18T00:00:00',('r'),('r'),'r','r','');
FILE_SCHEMA(('AUTOMOTIVE_DESIGN {{ 1 0 10303 214 1 1 1 1 }}'));
ENDSEC;
DATA;
#1 = APPLICATION_PROTOCOL_DEFINITION('international standard','automotive_design',2000,#2);
#2 = APPLICATION_CONTEXT('core data for automotive mechanical design processes');
#3 = SHAPE_DEFINITION_REPRESENTATION(#4,#10);
#4 = PRODUCT_DEFINITION_SHAPE('','',#5);
#5 = PRODUCT_DEFINITION('design','',#6,#9);
#6 = PRODUCT_DEFINITION_FORMATION('','',#7);
#7 = PRODUCT('probe','probe','',(#8));
#8 = PRODUCT_CONTEXT('',#2,'mechanical');
#9 = PRODUCT_DEFINITION_CONTEXT('part definition',#2,'design');
#10 = ADVANCED_BREP_SHAPE_REPRESENTATION('',(#14,#15),#99);
#11 = CARTESIAN_POINT('',(0.,0.,0.));
#12 = DIRECTION('',(0.,0.,1.));
#13 = DIRECTION('',(1.,0.,0.));
#14 = AXIS2_PLACEMENT_3D('',#11,#12,#13);
#15 = MANIFOLD_SOLID_BREP('',#16);
#16 = CLOSED_SHELL('',(#60,#70,#80));
#17 = CARTESIAN_POINT('',{p});
#18 = VERTEX_POINT('',#17);
#21 = CARTESIAN_POINT('',{c1});
#22 = DIRECTION('',{n1});
#23 = DIRECTION('',{x1});
#24 = AXIS2_PLACEMENT_3D('',#21,#22,#23);
#25 = CIRCLE('',#24,{r1:.17E});
#26 = EDGE_CURVE('',#18,#18,#25,.T.);
#27 = CARTESIAN_POINT('',{c2});
#28 = DIRECTION('',{n2});
#29 = DIRECTION('',{x2});
#30 = AXIS2_PLACEMENT_3D('',#27,#28,#29);
#31 = CIRCLE('',#30,{r2:.17E});
#32 = EDGE_CURVE('',#18,#18,#31,.T.);
#40 = CARTESIAN_POINT('',{centre});
#41 = DIRECTION('',{ax});
#42 = DIRECTION('',{refd});
#43 = AXIS2_PLACEMENT_3D('',#40,#41,#42);
#44 = SPHERICAL_SURFACE('',#43,{r:.17E});
#46 = AXIS2_PLACEMENT_3D('',#21,#22,#23);
#47 = PLANE('',#46);
#49 = AXIS2_PLACEMENT_3D('',#27,#28,#29);
#50 = PLANE('',#49);
#51 = ORIENTED_EDGE('',*,*,#26,.F.);
#52 = ORIENTED_EDGE('',*,*,#32,.F.);
#53 = EDGE_LOOP('',(#51,#52));
#54 = FACE_OUTER_BOUND('',#53,.T.);
#60 = ADVANCED_FACE('',(#54),#44,.T.);
#61 = ORIENTED_EDGE('',*,*,#26,.T.);
#63 = EDGE_LOOP('',(#61));
#64 = FACE_OUTER_BOUND('',#63,.T.);
#70 = ADVANCED_FACE('',(#64),#47,.T.);
#71 = ORIENTED_EDGE('',*,*,#32,.T.);
#73 = EDGE_LOOP('',(#71));
#74 = FACE_OUTER_BOUND('',#73,.T.);
#80 = ADVANCED_FACE('',(#74),#50,.T.);
#95 = ( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) );
#96 = ( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) );
#97 = ( NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT() );
#98 = UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.000E-7),#95,'distance_accuracy_value','confusion accuracy');
#99 = ( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#98)) GLOBAL_UNIT_ASSIGNED_CONTEXT((#95,#96,#97)) REPRESENTATION_CONTEXT('Context #1','3D Context with UNIT and UNCERTAINTY') );
ENDSEC;
END-ISO-10303-21;
",
        p = f(p), c1 = f(c1), c2 = f(c2), n1 = f(n1), n2 = f(n2), x1 = f(x1), x2 = f(x2),
        centre = f(centre), ax = f(ax), refd = f(refd),
    )
}

fn main() {
    let tol = Tol::witness();
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("one") {
        let text = ball_two_flats(
            10.0,
            [0.0; 3],
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            0.5,
            0.5,
        );
        match import_step(&text, &ImportOptions::default(), tol) {
            Ok(_) => println!("imported"),
            Err(e) => println!("{}", e.render()),
        }
        return;
    }
    if args.get(1).map(String::as_str) == Some("dump") {
        print!(
            "{}",
            ball_two_flats(
                10.0,
                [0.0; 3],
                [0.0, 0.0, 1.0],
                [1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0],
                0.5,
                0.5
            )
        );
        return;
    }
    // (axis, u, t): the poles off the face's boundary in each.
    let poses: [(&str, V3, V3, V3); 3] = [
        (
            "poles-clear",
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
        ),
        (
            "tilted",
            [0.3, 0.4, 0.866],
            [0.8, -0.6, 0.0],
            [0.36, 0.48, -0.8],
        ),
        ("axis-x", [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
    ];
    for (r, centre) in [
        (10.0, [0.0; 3]),
        (1000.0, [0.0; 3]),
        (10.0, [300.0, -200.0, 50.0]),
    ] {
        for (name, axis, u, t) in poses {
            let t = {
                let uu = unit(u);
                let k = dot(t, uu);
                unit([t[0] - k * uu[0], t[1] - k * uu[1], t[2] - k * uu[2]])
            };
            for (b1, b2) in [(0.5, 0.5), (0.3, 0.9), (1.2, 0.2), (0.05, 0.05)] {
                let text = ball_two_flats(r, centre, axis, u, t, b1, b2);
                let out = match import_step(&text, &ImportOptions::default(), tol) {
                    Ok(StepImport::Solid { body, .. }) => {
                        let mesh = match mesh::tessellate(&body, 0.01 * r, tol) {
                            Ok(m) => format!(
                                "mesh ok ({} tris)",
                                m.patches.iter().map(|p| p.triangles.len()).sum::<usize>()
                            ),
                            Err(e) => format!(
                                "mesh refuses: {}",
                                format!("{e:?}").chars().take(100).collect::<String>()
                            ),
                        };
                        format!("imported (tier 3 passed); {mesh}")
                    }
                    Ok(_) => "imported (not a solid)".to_string(),
                    Err(e) => format!(
                        "refused: {}",
                        e.render()
                            .replace('\n', " ")
                            .chars()
                            .take(260)
                            .collect::<String>()
                    ),
                };
                println!("r{r}/c{}/{name}/b{b1},{b2}\t{out}", centre[0]);
            }
        }
    }
}
