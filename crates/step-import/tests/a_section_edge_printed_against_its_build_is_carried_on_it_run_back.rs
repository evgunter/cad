//! **A marched section's edge imports whichever way the file runs it.**
//!
//! A peg of radius 5 stands on a drum of radius 10 whose axis crosses
//! its own (mm). The two arcs they meet along are cylinder × cylinder
//! sections, which import marches. The march runs an arc in a sense of
//! its own, so stating each arc in both senses makes one of the two run
//! against the build, which then takes the built spline run back
//! (`geom::NurbsCurve3::reversed`), on a negative domain.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Curve3;
use geom_core::Tol;
use step_import::{ImportOptions, StepImport, import_step};

/// The peg's radius, the drum's, and the peg's height (mm).
const PEG: f64 = 5.0;
const DRUM: f64 = 10.0;
const TOP: f64 = 20.0;
/// The azimuths the peg's wall is split at: no symmetry plane of the
/// section holds either.
const SPLITS: [f64; 2] = [0.3, 2.7];
/// The spans each printed arc is fitted on: its cubic lies within the
/// declared 1e-5 mm of the section.
const SPANS: usize = 48;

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

/// The peg on its drum, each arc of the section stated against the
/// peg's azimuth where `against`.
fn peg(against: bool) -> String {
    let mut t = Text(Vec::new());
    let ends = [SPLITS[0], SPLITS[1], SPLITS[0] + core::f64::consts::TAU];
    let (z, x) = ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let wall_frame = t.frame([0.0; 3], z, x);
    let wall = t.add(format!("CYLINDRICAL_SURFACE('',#{wall_frame},{PEG:?})"));
    let drum_frame = t.frame([0.0; 3], x, z);
    let drum = t.add(format!("CYLINDRICAL_SURFACE('',#{drum_frame},{DRUM:?})"));
    let cap_frame = t.frame([0.0, 0.0, TOP], z, x);
    let cap = t.add(format!("PLANE('',#{cap_frame})"));
    let circle = t.add(format!("CIRCLE('',#{cap_frame},{PEG:?})"));
    let up = t.add("DIRECTION('',(0.,0.,1.))".to_owned());
    let up = t.add(format!("VECTOR('',#{up},1.)"));

    let mut low = Vec::new();
    let mut high = Vec::new();
    let mut struts = Vec::new();
    for a in SPLITS {
        let foot = section(a).0;
        let p = t.point(foot);
        low.push(t.add(format!("VERTEX_POINT('',#{p})")));
        let q = t.point([foot[0], foot[1], TOP]);
        high.push(t.add(format!("VERTEX_POINT('',#{q})")));
        let line = t.add(format!("LINE('',#{p},#{up})"));
        struts.push(t.add(format!(
            "EDGE_CURVE('',#{},#{},#{line},.T.)",
            low[low.len() - 1],
            high[high.len() - 1]
        )));
    }
    let (mut arcs, mut rims, mut faces) = (Vec::new(), Vec::new(), Vec::new());
    for i in [0, 1] {
        let j = 1 - i;
        let (from, to, a, b) = if against {
            (ends[i + 1], ends[i], low[j], low[i])
        } else {
            (ends[i], ends[i + 1], low[i], low[j])
        };
        let spline = section_spline(&mut t, from, to);
        arcs.push(t.add(format!("EDGE_CURVE('',#{a},#{b},#{spline},.T.)")));
        rims.push(t.add(format!(
            "EDGE_CURVE('',#{},#{},#{circle},.T.)",
            high[i], high[j]
        )));
        faces.push(t.face(
            &[
                (arcs[i], !against),
                (struts[j], true),
                (rims[i], false),
                (struts[i], false),
            ],
            wall,
            true,
        ));
    }
    faces.push(t.face(&[(rims[0], true), (rims[1], true)], cap, true));
    faces.push(t.face(&[(arcs[1], against), (arcs[0], against)], drum, false));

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
    let product = t.add(format!("PRODUCT('peg','peg','',(#{product_context}))"));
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
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('a peg on a drum'),'2;1');\n\
         FILE_NAME('peg','2026-12-23T00:00:00',(''),(''),'','','');\n\
         FILE_SCHEMA(('AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }'));\nENDSEC;\nDATA;\n",
    );
    for (i, body) in t.0.iter().enumerate() {
        out += &format!("#{} = {body};\n", i + 1);
    }
    out + "ENDSEC;\nEND-ISO-10303-21;\n"
}

/// The peg's volume, `∫ (TOP − √(DRUM² − y²)) dA` over its disc, by the
/// midpoint rule in `y = PEG·sin a`, whose integrand is periodic and
/// smooth in `a`, so the rule converges past rounding.
fn volume_mm3() -> f64 {
    let n = 2000;
    let h = core::f64::consts::PI / f64::from(n);
    (0..n)
        .map(|k| {
            let (s, c) = (-core::f64::consts::FRAC_PI_2 + h * (f64::from(k) + 0.5)).sin_cos();
            let z = (DRUM * DRUM - PEG * PEG * s * s).sqrt();
            2.0 * (PEG * c).powi(2) * (TOP - z) * h
        })
        .sum()
}

/// **Both statements of the peg import to one body**: the file's census,
/// the peg's volume, and between the two each arc carried once on the
/// march's own spline and once on that spline run back.
#[test]
fn a_section_edge_imports_in_either_sense() {
    let mut run_back = Vec::new();
    for against in [false, true] {
        let what = if against { "against" } else { "along" };
        let StepImport::Solid { body, .. } =
            import_step(&peg(against), &ImportOptions::default(), Tol::witness())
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
            (4, 6, 4),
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
        let splines: Vec<bool> = body
            .edges()
            .filter_map(|(_, e)| body.get_curve_geom(e.curve)?.certified())
            .filter_map(|c| match c.carrier() {
                Curve3::Nurbs(n) => Some(n.domain().0 < 0.0),
                _ => None,
            })
            .collect();
        assert_eq!(splines.len(), 2, "{what}: both arcs are marched splines");
        run_back.extend(splines);
    }
    assert_eq!(
        run_back.iter().filter(|&&back| back).count(),
        2,
        "each arc runs against the march in one of the two files: {run_back:?}"
    );
}
