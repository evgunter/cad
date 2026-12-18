//! Reviewer probe: a wedge of a ball between two planes through one chord,
//! its sphere face a lens of width `w`, through `import_step`.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, clippy::disallowed_methods)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]
#![allow(missing_docs)]

use geom_core::Tol;
use step_import::{ImportOptions, StepImport, import_step};

type V3 = [f64; 3];
fn add(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn mul(a: V3, s: f64) -> V3 { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: V3, b: V3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V3, b: V3) -> V3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn unit(a: V3) -> V3 { mul(a, 1.0 / dot(a, a).sqrt()) }
fn f(p: V3) -> String { format!("({:.17E},{:.17E},{:.17E})", p[0], p[1], p[2]) }

/// `r` and `w` in the file's unit (mm); `d` the lens's middle direction, `t` its chord's.
fn wedge(r: f64, w: f64, half: f64, d: V3, t: V3, centre: V3, unc: f64) -> String {
    let (d, t) = (unit(d), unit(t));
    let g = cross(d, t);
    let p = add(mul(d, half.cos()), mul(t, -half.sin()));
    let q = add(mul(d, half.cos()), mul(t, half.sin()));
    let phi = w / (2.0 * r * (1.0 - half.cos()));
    let n1 = add(mul(g, phi.cos()), mul(d, phi.sin()));
    let n2 = add(mul(g, -phi.cos()), mul(d, phi.sin()));
    let circle = |n: V3| {
        let h = dot(p, n);
        (add(centre, mul(n, r * h)), r * (1.0 - h * h).sqrt())
    };
    let ((c1, r1), (c2, r2)) = (circle(n1), circle(n2));
    let (pp, qq) = (add(centre, mul(p, r)), add(centre, mul(q, r)));
    let x1 = unit([pp[0] - c1[0], pp[1] - c1[1], pp[2] - c1[2]]);
    let x2 = unit([qq[0] - c2[0], qq[1] - c2[1], qq[2] - c2[2]]);
    let neg = |a: V3| mul(a, -1.0);
    format!(
        "ISO-10303-21;
HEADER;
FILE_DESCRIPTION(('review probe'),'2;1');
FILE_NAME('probe','2026-10-29T00:00:00',('r'),('r'),'r','r','');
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
#17 = CARTESIAN_POINT('',{pp});
#18 = VERTEX_POINT('',#17);
#19 = CARTESIAN_POINT('',{qq});
#20 = VERTEX_POINT('',#19);
#21 = CARTESIAN_POINT('',{c1});
#22 = DIRECTION('',{n1});
#23 = DIRECTION('',{x1});
#24 = AXIS2_PLACEMENT_3D('',#21,#22,#23);
#25 = CIRCLE('',#24,{r1:.17E});
#26 = EDGE_CURVE('',#18,#20,#25,.T.);
#27 = CARTESIAN_POINT('',{c2});
#28 = DIRECTION('',{n2});
#29 = DIRECTION('',{x2});
#30 = AXIS2_PLACEMENT_3D('',#27,#28,#29);
#31 = CIRCLE('',#30,{r2:.17E});
#32 = EDGE_CURVE('',#20,#18,#31,.T.);
#33 = DIRECTION('',{t});
#34 = VECTOR('',#33,1.);
#35 = LINE('',#17,#34);
#36 = EDGE_CURVE('',#18,#20,#35,.T.);
#40 = CARTESIAN_POINT('',{centre});
#41 = DIRECTION('',(0.,0.,1.));
#42 = DIRECTION('',(1.,0.,0.));
#43 = AXIS2_PLACEMENT_3D('',#40,#41,#42);
#44 = SPHERICAL_SURFACE('',#43,{r:.17E});
#45 = DIRECTION('',{m1});
#46 = AXIS2_PLACEMENT_3D('',#21,#45,#23);
#47 = PLANE('',#46);
#48 = DIRECTION('',{m2});
#49 = AXIS2_PLACEMENT_3D('',#27,#48,#29);
#50 = PLANE('',#49);
#51 = ORIENTED_EDGE('',*,*,#26,.T.);
#52 = ORIENTED_EDGE('',*,*,#32,.T.);
#53 = EDGE_LOOP('',(#51,#52));
#54 = FACE_OUTER_BOUND('',#53,.T.);
#60 = ADVANCED_FACE('',(#54),#44,.T.);
#61 = ORIENTED_EDGE('',*,*,#26,.F.);
#62 = ORIENTED_EDGE('',*,*,#36,.T.);
#63 = EDGE_LOOP('',(#61,#62));
#64 = FACE_OUTER_BOUND('',#63,.T.);
#70 = ADVANCED_FACE('',(#64),#47,.T.);
#71 = ORIENTED_EDGE('',*,*,#32,.F.);
#72 = ORIENTED_EDGE('',*,*,#36,.F.);
#73 = EDGE_LOOP('',(#71,#72));
#74 = FACE_OUTER_BOUND('',#73,.T.);
#80 = ADVANCED_FACE('',(#74),#50,.T.);
#95 = ( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) );
#96 = ( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) );
#97 = ( NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT() );
#98 = UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE({unc:.3E}),#95,'distance_accuracy_value','confusion accuracy');
#99 = ( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#98)) GLOBAL_UNIT_ASSIGNED_CONTEXT((#95,#96,#97)) REPRESENTATION_CONTEXT('Context #1','3D Context with UNIT and UNCERTAINTY') );
ENDSEC;
END-ISO-10303-21;
",
        pp = f(pp), qq = f(qq), c1 = f(c1), c2 = f(c2), n1 = f(n1), n2 = f(n2), x1 = f(x1), x2 = f(x2),
        t = f(t), centre = f(centre), m1 = f(neg(n1)), m2 = f(neg(n2)),
    )
}

fn main() {
    let tol = Tol::witness();
    println!("tol {tol:?}");
    let poses: [(V3, V3); 3] = [
        ([0.8, 0.0, 0.6], [0.0, 1.0, 0.0]),
        ([0.5, 0.5, 0.4], [0.3, -0.5, 0.25]),
        ([-0.3, 0.7, -0.5], [0.7, 0.3, 0.0]),
    ];
    for (r, centre) in [(10.0, [0.0, 0.0, 0.0]), (1000.0, [0.0, 0.0, 0.0]), (10.0, [1000.0, -500.0, 250.0]), (0.25, [0.0, 0.0, 0.0])] {
        for (pi, (d, t)) in poses.iter().enumerate() {
            let t = { let dd = unit(*d); let tt = *t; let k = dot(tt, dd); unit([tt[0] - k * dd[0], tt[1] - k * dd[1], tt[2] - k * dd[2]]) };
            for e in -26..=0 {
                // widths in mm, half-decade steps from 1e-13 mm to 1 mm
                let w = 10f64.powf(e as f64 / 2.0);
                if w > 0.05 * r { continue; }
                let text = wedge(r, w, 0.3, *d, t, centre, 1e-7);
                let out = match import_step(&text, &ImportOptions::default(), tol) {
                    Ok(StepImport::Solid { body, .. }) => match topo::validate_geometric(&*body, tol) {
                        Ok(()) => "imported+tier3".to_string(),
                        Err(e) => format!("imported, tier3 refuses: {}", format!("{e:?}").chars().take(110).collect::<String>()),
                    },
                    Ok(_) => "imported (not a solid)".to_string(),
                    Err(e) => format!("refused: {}", e.render().replace('\n', " ").chars().take(230).collect::<String>()),
                };
                println!("r{r}/c{}/pose{pi}/w{w:.3e}\t{out}", centre[0]);
            }
        }
    }
}
