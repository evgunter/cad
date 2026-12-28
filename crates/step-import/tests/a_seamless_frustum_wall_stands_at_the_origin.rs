//! **A frustum wall stated as a STEP file states it, with no seam**: a
//! conical face bounded by two ring loops, each one closed circle edge
//! winding the axis, and the two discs they bound. Its cone's apex is
//! wherever the taper puts it, and a slender wall's apex is past the
//! session box. The face lies between its two rings on one nappe, so it
//! does not hold its apex (`topo::cover`'s cone arm reads that, and
//! `topo`'s `a_seamless_frustum_band_does_not_hold_its_apex` pins it on a
//! body Euler operators build).
//!
//! The import door re-mints such a band seamed, its seam a ruling of the
//! cone between the two rings.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use step_import::{ImportOptions, StepImport, import_step};

/// The seamless frustum, millimetres: rings of radius `r0` at `z = 0`
/// and `r1` at `z = h`, the cone between them, the discs closing it.
fn seamless_frustum(r0: f64, r1: f64, h: f64) -> String {
    let semi = ((r0 - r1) / h).atan();
    let f = |x: f64| format!("{x:?}");
    format!(
        "ISO-10303-21;
HEADER;
FILE_DESCRIPTION(('a seamless frustum'),'2;1');
FILE_NAME('frustum','2026-11-21T00:00:00',(''),(''),'','','');
FILE_SCHEMA(('AUTOMOTIVE_DESIGN {{ 1 0 10303 214 1 1 1 1 }}'));
ENDSEC;
DATA;
#1 = APPLICATION_PROTOCOL_DEFINITION('international standard','automotive_design',2000,#2);
#2 = APPLICATION_CONTEXT('core data for automotive mechanical design processes');
#3 = SHAPE_DEFINITION_REPRESENTATION(#4,#10);
#4 = PRODUCT_DEFINITION_SHAPE('','',#5);
#5 = PRODUCT_DEFINITION('design','',#6,#9);
#6 = PRODUCT_DEFINITION_FORMATION('','',#7);
#7 = PRODUCT('frustum','frustum','',(#8));
#8 = PRODUCT_CONTEXT('',#2,'mechanical');
#9 = PRODUCT_DEFINITION_CONTEXT('part definition',#2,'design');
#10 = ADVANCED_BREP_SHAPE_REPRESENTATION('',(#14,#15),#47);
#11 = CARTESIAN_POINT('',(0.,0.,0.));
#12 = DIRECTION('',(0.,0.,1.));
#13 = DIRECTION('',(1.,0.,0.));
#14 = AXIS2_PLACEMENT_3D('',#11,#12,#13);
#15 = MANIFOLD_SOLID_BREP('',#16);
#16 = CLOSED_SHELL('',(#30,#40,#46));
#17 = CARTESIAN_POINT('',({r0},0.,0.));
#18 = VERTEX_POINT('',#17);
#19 = CIRCLE('',#14,{r0});
#20 = EDGE_CURVE('',#18,#18,#19,.T.);
#21 = CARTESIAN_POINT('',({r1},0.,{h}));
#22 = VERTEX_POINT('',#21);
#23 = CARTESIAN_POINT('',(0.,0.,{h}));
#24 = AXIS2_PLACEMENT_3D('',#23,#12,#13);
#25 = CIRCLE('',#24,{r1});
#26 = EDGE_CURVE('',#22,#22,#25,.T.);
#27 = DIRECTION('',(0.,0.,-1.));
#28 = AXIS2_PLACEMENT_3D('',#11,#27,#13);
#29 = CONICAL_SURFACE('',#28,{r0},{semi});
#30 = ADVANCED_FACE('',(#33,#36),#29,.T.);
#31 = ORIENTED_EDGE('',*,*,#20,.T.);
#32 = EDGE_LOOP('',(#31));
#33 = FACE_OUTER_BOUND('',#32,.T.);
#34 = ORIENTED_EDGE('',*,*,#26,.F.);
#35 = EDGE_LOOP('',(#34));
#36 = FACE_BOUND('',#35,.T.);
#37 = ORIENTED_EDGE('',*,*,#20,.F.);
#38 = EDGE_LOOP('',(#37));
#39 = FACE_OUTER_BOUND('',#38,.T.);
#40 = ADVANCED_FACE('',(#39),#41,.F.);
#41 = PLANE('',#14);
#42 = ORIENTED_EDGE('',*,*,#26,.T.);
#43 = EDGE_LOOP('',(#42));
#44 = FACE_OUTER_BOUND('',#43,.T.);
#45 = PLANE('',#24);
#46 = ADVANCED_FACE('',(#44),#45,.T.);
#48 = ( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) );
#49 = ( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) );
#50 = ( NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT() );
#51 = UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-07),#48,'distance_accuracy_value','confusion accuracy');
#47 = ( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#51)) GLOBAL_UNIT_ASSIGNED_CONTEXT((#48,#49,#50)) REPRESENTATION_CONTEXT('Context #1','3D Context with UNIT and UNCERTAINTY') );
ENDSEC;
END-ISO-10303-21;
",
        r0 = f(r0),
        r1 = f(r1),
        h = f(h),
        semi = f(semi),
    )
}

/// **The seamless frustum imports to a body the box admits at the
/// origin**, whatever its taper: 0.1 m over 10 m (apex 100 m off) and
/// 1 mm over 10 m (apex 10 km off, past the box), its volume the
/// frustum's own. At the least ε the seam's residual on the cone whose apex
/// is 10 km off is that apex's rounding, which the band does not decide, and
/// the import refuses it. *Breaks if* the box refuses such a wall, or the
/// door does.
#[test]
fn a_seamless_frustum_wall_imports_inside_the_box() {
    let tol = Tol::witness();
    for (what, r1) in [("tapered 0.1 m", 900.0), ("tapered 1 mm", 999.0)] {
        let text = seamless_frustum(1000.0, r1, 10_000.0);
        let imported = import_step(&text, &ImportOptions::default(), tol);
        if r1 == 999.0 && tol.eps() < 1e-11 {
            let refusal = imported.err().map(|e| e.render()).unwrap_or_default();
            assert!(
                refusal.contains(
                    "a face's boundary could not be mapped onto its surface: the boundary is \
                     undecided"
                ),
                "{what}: the seam's residual is in the band: {refusal}"
            );
            continue;
        }
        let StepImport::Solid { body, .. } =
            imported.unwrap_or_else(|e| panic!("{what}: imports: {}", e.render()))
        else {
            panic!("{what}: imports as a solid");
        };
        assert_eq!(
            topo::validate_geometric(&body, tol),
            Ok(()),
            "{what}: the wall at the origin is a finished body"
        );
        let r1 = r1 * 1e-3;
        let want = 10.0 * core::f64::consts::PI / 3.0 * (1.0 + r1 + r1 * r1);
        let got = topo::test_support::pinned_volume(what, &body, tol).volume;
        assert!(
            (got - want).abs() < 1e-9 * want,
            "{what}: {got} m³, not {want}"
        );
    }
}

/// [`seamless_frustum`] seamed: one cone face bounded by one loop, the
/// bottom ring, a seam up the generator at `x = r0`, the top ring back
/// and the seam down. The seam is a `LINE`, or the same segment as a
/// degree-1 `B_SPLINE_CURVE_WITH_KNOTS`.
fn seamed_frustum(r0: f64, r1: f64, h: f64, spline_seam: bool) -> String {
    let f = |x: f64| format!("{x:?}");
    let seam = if spline_seam {
        "#60 = B_SPLINE_CURVE_WITH_KNOTS('',1,(#17,#21),.UNSPECIFIED.,.F.,.F.,(2,2),(0.,1.),.UNSPECIFIED.);"
            .to_owned()
    } else {
        format!(
            "#61 = DIRECTION('',({},0.,{}));\n#62 = VECTOR('',#61,1.);\n#60 = LINE('',#17,#62);",
            f(r1 - r0),
            f(h)
        )
    };
    let loops = "#30 = ADVANCED_FACE('',(#33),#29,.T.);
#64 = ORIENTED_EDGE('',*,*,#63,.T.);
#65 = ORIENTED_EDGE('',*,*,#63,.F.);
#32 = EDGE_LOOP('',(#31,#64,#34,#65));
#33 = FACE_OUTER_BOUND('',#32,.T.);";
    let text = seamless_frustum(r0, r1, h);
    let start = text.find("#30 = ADVANCED_FACE").expect("the cone face");
    let end = text.find("#37 = ").expect("the bottom disc's edge");
    let kept: String = text[start..end]
        .lines()
        .filter(|l| l.starts_with("#31 ") || l.starts_with("#34 "))
        .map(|l| format!("{l}\n"))
        .collect();
    format!(
        "{}{seam}\n#63 = EDGE_CURVE('',#18,#22,#60,.T.);\n{kept}{loops}\n{}",
        &text[..start],
        &text[end..]
    )
}

/// **A seamed slender frustum imports to a body the box admits at the
/// origin, its apex far past the box**, whether its seam is a line or
/// a degree-1 B-spline: rings of 100 mm and 99.95 mm, 1 m apart, so the
/// cone's apex is 2 km off, twice the session box, which is the box the
/// session-box door reads a stored extent against at the least ε. The cone face's lift is decided, so its
/// cover is its boundary's hull and holds no apex (`topo::cover`'s cone
/// arm: the apex joins only a face whose lift or apex incidence is not
/// decided). *Breaks if* the cone arm keeps the apex of such a face
/// (then the box refuses it as the limit 1 km past), or the door comes
/// to refuse the file.
#[test]
fn a_seamed_slender_frustum_imports_inside_the_box_with_its_apex_far_past_it() {
    let tol = Tol::witness();
    for (what, spline) in [("a line seam", false), ("a spline seam", true)] {
        let text = seamed_frustum(100.0, 99.95, 1000.0, spline);
        let StepImport::Solid { body, .. } = import_step(&text, &ImportOptions::default(), tol)
            .unwrap_or_else(|e| panic!("{what}: imports: {}", e.render()))
        else {
            panic!("{what}: imports as a solid");
        };
        assert_eq!(
            topo::validate_geometric(&body, tol),
            Ok(()),
            "{what}: the wall at the origin is a finished body"
        );
    }
}

/// **A seamed tank whose apex stands thousands of kilometres off
/// imports**: 100 m in radius, narrowing 0.3 mm over 10 m, its apex about
/// 3,300 km below, past the box the session-box door reads a stored
/// extent against at 1e-9 (731 km). A cone's apex is not asked, and the
/// seam's line is held in the session box. At the least ε the wall's
/// own rounding refuses it first. Its second round trip prints what its
/// first did ([`assert_fixed_point`]). *Breaks if* the
/// importer anchors a cone's ruling at the apex, which the door then
/// asks as the line's origin.
#[test]
fn a_seamed_tank_whose_apex_is_past_the_scaled_box_imports() {
    let tol = Tol::witness();
    let text = seamed_frustum(100_000.0, 99_999.7, 10_000.0, false);
    let got = import_step(&text, &ImportOptions::default(), tol);
    if tol.eps() <= test_utils::least_eps() {
        let refused = got.err().map(|e| e.render());
        assert!(
            refused
                .as_ref()
                .is_some_and(|e| !e.contains("its carrier stores")),
            "the least ε: refused by its residual, not its extent: {refused:?}"
        );
        return;
    }
    let StepImport::Solid { body, .. } = got.unwrap_or_else(|e| panic!("imports: {}", e.render()))
    else {
        panic!("imports as a solid");
    };
    assert_eq!(topo::validate_geometric(&body, tol), Ok(()));
    assert_fixed_point("the tank", &text, tol);
}

/// **`text`'s second round trip prints what its first did, byte for
/// byte**: imported and exported three times, the last two exports are
/// one text.
fn assert_fixed_point(what: &str, text: &str, tol: Tol) {
    let trip = |text: &str| {
        let StepImport::Solid { body, .. } = import_step(text, &ImportOptions::default(), tol)
            .unwrap_or_else(|e| panic!("{what}: imports: {}", e.render()))
        else {
            panic!("{what}: imports as a solid");
        };
        step_export::step_string(&body, &step_export::StepOptions::default(), tol)
            .unwrap_or_else(|e| panic!("{what}: exports: {e:?}"))
    };
    let first = trip(&trip(text));
    assert_eq!(first, trip(&first), "{what}: the second round trip moved");
}

/// **A cylinder whose file places its axis point 5 km down its axis
/// imports, and its second round trip prints what its first did**: 1 m in
/// radius and 10 m tall at the origin, on an axis tilted off every
/// coordinate direction, so the seam's line is held at its point nearest
/// the world's origin and every coordinate of that point is rounded. At the least
/// ε the box itself is the bound on a stored point, and the cylinder is
/// refused for its own axis point. *Breaks if* a far axis point makes the
/// anchor move from trip to trip, or at the least ε the seam's line is
/// asked at that point before the wall is.
#[test]
fn a_seamed_cylinder_on_a_far_axis_point_is_a_fixed_point() {
    let tol = Tol::witness();
    let text = far_axis_cylinder();
    if tol.eps() <= test_utils::least_eps() {
        let refused = import_step(&text, &ImportOptions::default(), tol)
            .err()
            .map(|e| e.render());
        assert!(
            refused
                .as_ref()
                .is_some_and(|e| e.contains("stores an axis point")),
            "the least ε: refused for the axis point: {refused:?}"
        );
        return;
    }
    assert_fixed_point("the cylinder", &text, tol);
}

/// [`seamed_frustum`] of one radius, 1 m, over 10 m, turned onto the axis
/// `(1, 2, 2)/3`, its wall a `CYLINDRICAL_SURFACE` whose placement stands
/// 5 km down that axis.
fn far_axis_cylinder() -> String {
    let (axis, across) = (
        "(0.3333333333333333,0.6666666666666666,0.6666666666666666)",
        "(0.6666666666666666,0.3333333333333333,-0.6666666666666666)",
    );
    let mm = |along: f64, out: f64| {
        let at = |a: f64, u: f64| format!("{:?}", (along * a + out * u) / 3.0);
        format!("({},{},{})", at(1.0, 2.0), at(2.0, 1.0), at(2.0, -2.0))
    };
    let (r, h) = (1000.0, 10_000.0);
    let mut text = seamed_frustum(r, r, h, false);
    for (from, to) in [
        (
            "DIRECTION('',(0.,0.,1.))".to_owned(),
            format!("DIRECTION('',{axis})"),
        ),
        (
            "DIRECTION('',(1.,0.,0.))".to_owned(),
            format!("DIRECTION('',{across})"),
        ),
        (
            "#61 = DIRECTION('',(0.0,0.,10000.0))".to_owned(),
            format!("#61 = DIRECTION('',{axis})"),
        ),
        (
            "CARTESIAN_POINT('',(1000.0,0.,0.))".to_owned(),
            format!("CARTESIAN_POINT('',{})", mm(0.0, r)),
        ),
        (
            "CARTESIAN_POINT('',(1000.0,0.,10000.0))".to_owned(),
            format!("CARTESIAN_POINT('',{})", mm(h, r)),
        ),
        (
            "CARTESIAN_POINT('',(0.,0.,10000.0))".to_owned(),
            format!("CARTESIAN_POINT('',{})", mm(h, 0.0)),
        ),
        (
            "#29 = CONICAL_SURFACE('',#28,1000.0,0.0);".to_owned(),
            format!(
                "#70 = CARTESIAN_POINT('',{});\n#28 = AXIS2_PLACEMENT_3D('',#70,#12,#13);\n#29 = CYLINDRICAL_SURFACE('',#28,1000.0);",
                mm(-5e6, 0.0)
            ),
        ),
        (
            "#27 = DIRECTION('',(0.,0.,-1.));\n#28 = AXIS2_PLACEMENT_3D('',#11,#27,#13);\n"
                .to_owned(),
            String::new(),
        ),
    ] {
        assert_eq!(text.matches(&from).count(), 1, "the file states {from}");
        text = text.replace(&from, &to);
    }
    text
}
