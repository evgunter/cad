//! **A marched section's edge imports whichever way the file runs it.**
//!
//! A wedge of a peg of radius 5 stands on a drum of radius 10 whose
//! axis crosses the peg's (mm). The arc they meet along is a cylinder ×
//! cylinder section, which import marches in a sense of its own. Where
//! the printed arc runs against the march, the edge takes the built
//! spline run back (`geom::NurbsCurve3::reversed`), on a negative
//! domain. Which statement that is follows from the march, so the file
//! states the arc each way in turn.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Curve3;
use geom_core::Tol;
use step_import::{ImportOptions, StepImport, import_step};

/// The peg's radius, the drum's, and the peg's height (mm).
const PEG: f64 = 5.0;
const DRUM: f64 = 10.0;
const TOP: f64 = 20.0;
/// The azimuths the wedge's wall runs between.
const FROM: f64 = 0.6;
const TO: f64 = 1.0;
/// The spans the printed arc is fitted on: its cubic lies within the
/// declared 1e-5 mm of the section.
const SPANS: usize = 8;

/// A STEP data section under construction, one entity a line.
struct Text(Vec<String>);

impl Text {
    fn add(&mut self, body: String) -> usize {
        self.0.push(body);
        self.0.len()
    }

    fn point(&mut self, [x, y, z]: [f64; 3]) -> usize {
        self.add(format!("CARTESIAN_POINT('',({x:?},{y:?},{z:?}))"))
    }

    fn vertex(&mut self, at: [f64; 3]) -> usize {
        let p = self.point(at);
        self.add(format!("VERTEX_POINT('',#{p})"))
    }

    /// The straight edge from `a` to `b`, `along` a unit direction.
    fn segment(&mut self, (a, at): (usize, [f64; 3]), b: usize, along: [f64; 3]) -> usize {
        let p = self.point(at);
        let [x, y, z] = along;
        let d = self.add(format!("DIRECTION('',({x:?},{y:?},{z:?}))"));
        let v = self.add(format!("VECTOR('',#{d},1.)"));
        let line = self.add(format!("LINE('',#{p},#{v})"));
        self.edge(a, b, line)
    }

    fn edge(&mut self, a: usize, b: usize, curve: usize) -> usize {
        self.add(format!("EDGE_CURVE('',#{a},#{b},#{curve},.T.)"))
    }

    fn frame(&mut self, at: [f64; 3], axis: [f64; 3], u: [f64; 3]) -> usize {
        let p = self.point(at);
        let [a, u] =
            [axis, u].map(|[x, y, z]| self.add(format!("DIRECTION('',({x:?},{y:?},{z:?}))")));
        self.add(format!("AXIS2_PLACEMENT_3D('',#{p},#{a},#{u})"))
    }

    fn face(&mut self, edges: &[(usize, bool)], surface: usize, along: bool) -> usize {
        let flag = |b: bool| if b { ".T." } else { ".F." };
        let uses: Vec<String> = edges
            .iter()
            .map(|&(e, f)| {
                let u = self.add(format!("ORIENTED_EDGE('',*,*,#{e},{})", flag(f)));
                format!("#{u}")
            })
            .collect();
        let edge_loop = self.add(format!("EDGE_LOOP('',({}))", uses.join(",")));
        let bound = self.add(format!("FACE_OUTER_BOUND('',#{edge_loop},.T.)"));
        self.add(format!(
            "ADVANCED_FACE('',(#{bound}),#{surface},{})",
            flag(along)
        ))
    }
}

/// The section at the peg's azimuth `a`, and its derivative there.
fn section(a: f64) -> ([f64; 3], [f64; 3]) {
    let (s, c) = a.sin_cos();
    let z = (DRUM * DRUM - PEG * PEG * s * s).sqrt();
    (
        [PEG * c, PEG * s, z],
        [-PEG * s, PEG * c, -PEG * PEG * s * c / z],
    )
}

/// The section from azimuth `from` to `to` as a C¹ cubic through its
/// own points and tangents.
fn section_spline(t: &mut Text, from: f64, to: f64) -> usize {
    #[allow(clippy::cast_precision_loss)]
    let h = (to - from) / SPANS as f64;
    #[allow(clippy::cast_precision_loss)]
    let at = |k: usize| section(from + h * k as f64);
    let step =
        |(p, d): ([f64; 3], [f64; 3]), s: f64| [0, 1, 2].map(|i| d[i].mul_add(s * h / 3.0, p[i]));
    let mut net = vec![at(0).0];
    for k in 0..SPANS {
        net.extend([step(at(k), 1.0), step(at(k + 1), -1.0)]);
    }
    net.push(at(SPANS).0);
    let net: Vec<String> = net
        .into_iter()
        .map(|p| format!("#{}", t.point(p)))
        .collect();
    let mults: Vec<&str> = (0..=SPANS)
        .map(|k| if k == 0 || k == SPANS { "4" } else { "2" })
        .collect();
    let knots: Vec<String> = (0..=SPANS).map(|k| format!("{k}.")).collect();
    t.add(format!(
        "B_SPLINE_CURVE_WITH_KNOTS('',3,({}),.UNSPECIFIED.,.F.,.F.,({}),({}),.UNSPECIFIED.)",
        net.join(","),
        mults.join(","),
        knots.join(",")
    ))
}

/// The wedge on its drum, bounded by the planes `x = x(TO)` and
/// `y = y(FROM)`, its section arc stated against the peg's azimuth where
/// `against`.
fn wedge(against: bool) -> String {
    let mut t = Text(Vec::new());
    let (x, z) = ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    let (mx, my) = ([-1.0, 0.0, 0.0], [0.0, -1.0, 0.0]);
    let (from, to) = (section(FROM).0, section(TO).0);
    let corner = [to[0], from[1], from[2]];
    let feet = [from, to, corner];
    let tops = feet.map(|[px, py, _]| [px, py, TOP]);

    let wall_frame = t.frame([0.0; 3], z, x);
    let wall = t.add(format!("CYLINDRICAL_SURFACE('',#{wall_frame},{PEG:?})"));
    let drum_frame = t.frame([0.0; 3], x, z);
    let drum = t.add(format!("CYLINDRICAL_SURFACE('',#{drum_frame},{DRUM:?})"));
    let cap_frame = t.frame([0.0, 0.0, TOP], z, x);
    let cap = t.add(format!("PLANE('',#{cap_frame})"));
    let x_side = t.frame(corner, mx, z);
    let x_side = t.add(format!("PLANE('',#{x_side})"));
    let y_side = t.frame(corner, my, z);
    let y_side = t.add(format!("PLANE('',#{y_side})"));

    let low = feet.map(|p| t.vertex(p));
    let high = tops.map(|p| t.vertex(p));
    let struts = [0, 1, 2].map(|i| t.segment((low[i], feet[i]), high[i], z));
    let arc = if against {
        let spline = section_spline(&mut t, TO, FROM);
        t.edge(low[1], low[0], spline)
    } else {
        let spline = section_spline(&mut t, FROM, TO);
        t.edge(low[0], low[1], spline)
    };
    // The drum's own circle and ruling on the two side planes.
    let hoop = t.frame([corner[0], 0.0, 0.0], x, z);
    let hoop = t.add(format!("CIRCLE('',#{hoop},{DRUM:?})"));
    let hoop = t.edge(low[1], low[2], hoop);
    let ruling = t.segment((low[2], feet[2]), low[0], x);
    let rim = t.add(format!("CIRCLE('',#{cap_frame},{PEG:?})"));
    let rim = t.edge(high[0], high[1], rim);
    let x_top = t.segment((high[1], tops[1]), high[2], my);
    let y_top = t.segment((high[2], tops[2]), high[0], x);

    let faces = [
        t.face(
            &[
                (arc, !against),
                (struts[1], true),
                (rim, false),
                (struts[0], false),
            ],
            wall,
            true,
        ),
        t.face(
            &[
                (hoop, true),
                (struts[2], true),
                (x_top, false),
                (struts[1], false),
            ],
            x_side,
            true,
        ),
        t.face(
            &[
                (ruling, true),
                (struts[0], true),
                (y_top, false),
                (struts[2], false),
            ],
            y_side,
            true,
        ),
        t.face(&[(rim, true), (x_top, true), (y_top, true)], cap, true),
        t.face(
            &[(arc, against), (ruling, false), (hoop, false)],
            drum,
            false,
        ),
    ];

    let faces: Vec<String> = faces.iter().map(|f| format!("#{f}")).collect();
    let shell = t.add(format!("CLOSED_SHELL('',({}))", faces.join(",")));
    let brep = t.add(format!("MANIFOLD_SOLID_BREP('',#{shell})"));
    let mm = t.add("( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) )".to_owned());
    let rad = t.add("( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) )".to_owned());
    let sr = t.add("( NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT() )".to_owned());
    let eps = t.add(format!(
        "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-05),#{mm},'distance_accuracy_value','')"
    ));
    let context = t.add(format!(
        "( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{eps})) \
         GLOBAL_UNIT_ASSIGNED_CONTEXT((#{mm},#{rad},#{sr})) REPRESENTATION_CONTEXT('','3D') )"
    ));
    let shape = t.add(format!(
        "ADVANCED_BREP_SHAPE_REPRESENTATION('',(#{wall_frame},#{brep}),#{context})"
    ));
    let app = t.add("APPLICATION_CONTEXT('automotive design')".to_owned());
    let product_context = t.add(format!("PRODUCT_CONTEXT('',#{app},'mechanical')"));
    let product = t.add(format!("PRODUCT('wedge','wedge','',(#{product_context}))"));
    let formation = t.add(format!("PRODUCT_DEFINITION_FORMATION('','',#{product})"));
    let design = t.add(format!(
        "PRODUCT_DEFINITION_CONTEXT('part definition',#{app},'design')"
    ));
    let definition = t.add(format!(
        "PRODUCT_DEFINITION('design','',#{formation},#{design})"
    ));
    let of = t.add(format!("PRODUCT_DEFINITION_SHAPE('','',#{definition})"));
    t.add(format!("SHAPE_DEFINITION_REPRESENTATION(#{of},#{shape})"));

    let mut out = String::from(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('a wedge on a drum'),'2;1');\n\
         FILE_NAME('wedge','2026-12-23T00:00:00',(''),(''),'','','');\n\
         FILE_SCHEMA(('AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }'));\nENDSEC;\nDATA;\n",
    );
    for (i, body) in t.0.iter().enumerate() {
        out += &format!("#{} = {body};\n", i + 1);
    }
    out + "ENDSEC;\nEND-ISO-10303-21;\n"
}

/// The wedge's volume, `∫ (√(PEG² − y²) − x(TO))·(TOP − √(DRUM² − y²)) dy`
/// from `y(FROM)` to `y(TO)`, by Simpson's rule in the azimuth.
fn volume_mm3() -> f64 {
    let n = 400;
    let h = (TO - FROM) / f64::from(n);
    let f = |k: i32| {
        let [x, _, z] = section(FROM + h * f64::from(k)).0;
        (x - PEG * TO.cos()) * (TOP - z) * x
    };
    let inner: f64 = (1..n)
        .map(|k| if k % 2 == 1 { 4.0 } else { 2.0 } * f(k))
        .sum();
    (f(0) + inner + f(n)) * h / 3.0
}

/// **Both statements of the wedge import to one body**: the file's
/// census, the wedge's volume and the arc's own sense, on a spline run
/// back.
#[test]
fn a_section_edge_imports_in_either_sense() {
    let run_back = [false, true].map(|against| {
        let what = if against { "against" } else { "along" };
        let StepImport::Solid { body, .. } =
            import_step(&wedge(against), &ImportOptions::default(), Tol::witness())
                .unwrap_or_else(|e| panic!("{what}: {}", e.render()))
        else {
            panic!("{what}: a solid was expected")
        };
        assert_eq!(
            (
                body.faces().count(),
                body.edges().count(),
                body.vertices().count()
            ),
            (5, 9, 6),
            "{what}: the file's census"
        );
        let measured = topo::mass_properties(
            &body,
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .unwrap_or_else(|e| panic!("{what}: {}", e.render(geom_brep::recourse::Reading::AtRest)))
        .enclosure;
        let (got, want) = (measured.volume * 1e9, volume_mm3());
        assert!(
            (got - want).abs() <= measured.volume_pad.mul_add(1e9, 1e-9 * want),
            "{what}: volume {got} mm³ against {want}, pad {} m³",
            measured.volume_pad
        );
        let splines: Vec<_> = body
            .edges()
            .filter_map(|(_, e)| body.get_curve_geom(e.curve)?.certified())
            .filter_map(|c| match c.carrier() {
                Curve3::Nurbs(n) => Some((n.domain(), c.params())),
                _ => None,
            })
            .collect();
        let [((lo, _), (t0, t1))] = splines[..] else {
            panic!("{what}: the arc is the one marched spline: {splines:?}")
        };
        assert!(t0 < t1, "{what}: the edge runs forward on its carrier");
        lo < 0.0
    });
    assert!(
        run_back.contains(&true),
        "the fixture reaches the reversal: a carrier on a negative domain"
    );
}
