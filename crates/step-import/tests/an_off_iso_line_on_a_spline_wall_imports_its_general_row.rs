//! **An imported straight edge that runs off-iso across a B-spline wall
//! takes its `General` row.**
//!
//! The file is a hand-emitted tetrahedron. Its base is a degree 2 × 2
//! B-spline wall, the parabolic cylinder `(u, v) ↦ (u, v, ¼ (u − v)²)`,
//! ruled along `u = v + s`, so recognition leaves it a spline and its
//! diagonal `u = v` is the straight line `(t, t, 0)`. The diagonal is a
//! `LINE` shared with the slanted plane through `(0, 0, 0)`,
//! `(1, 1, 0)` and `(1, 0, 1)`; the wall's two boundary edges are exact
//! parabolas on the planes `y = 0` and `x = 1`.
//!
//! The diagonal adopts at the `Intersection` rung, which the ladder
//! offers first: the plane × NURBS certificate takes its line carrier,
//! whose chart image on the wall is straight. The pcurve re-mint then
//! derives its image on the wall. No row or column of the wall holds
//! the line a quarter span in, so the mint stores its `General` image,
//! which certifies against the wall: the import ships, every wall row
//! stored, and tier 3 re-certifies them.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use step_import::{ImportOptions, StepImport, import_step};

pub(crate) type P = (f64, f64, f64);

/// A hand-emitted STEP file's entities.
pub(crate) struct W(pub(crate) Vec<String>);

impl W {
    pub(crate) fn emit(&mut self, body: String) -> u64 {
        let id = self.0.len() as u64 + 1;
        self.0.push(format!("#{id} = {body}"));
        id
    }
    pub(crate) fn pt(&mut self, p: P) -> u64 {
        self.emit(format!(
            "CARTESIAN_POINT('', ({}, {}, {}));",
            f(p.0),
            f(p.1),
            f(p.2)
        ))
    }
    pub(crate) fn dir(&mut self, d: P) -> u64 {
        self.emit(format!(
            "DIRECTION('', ({}, {}, {}));",
            f(d.0),
            f(d.1),
            f(d.2)
        ))
    }
    pub(crate) fn vert(&mut self, p: P) -> u64 {
        let c = self.pt(p);
        self.emit(format!("VERTEX_POINT('', #{c});"))
    }
    pub(crate) fn edge(&mut self, v1: u64, p1: P, v2: u64, p2: P) -> u64 {
        let line = self.line(p1, p2);
        self.edge_on(v1, v2, line)
    }
    pub(crate) fn edge_on(&mut self, v1: u64, v2: u64, line: u64) -> u64 {
        self.emit(format!("EDGE_CURVE('', #{v1}, #{v2}, #{line}, .T.);"))
    }
    pub(crate) fn line(&mut self, p1: P, p2: P) -> u64 {
        let d = (p2.0 - p1.0, p2.1 - p1.1, p2.2 - p1.2);
        let n = (d.0 * d.0 + d.1 * d.1 + d.2 * d.2).sqrt();
        let c = self.pt(p1);
        let dir = self.dir((d.0 / n, d.1 / n, d.2 / n));
        let vec = self.emit(format!("VECTOR('', #{dir}, 1.0);"));
        self.emit(format!("LINE('', #{c}, #{vec});"))
    }
    pub(crate) fn parabola(&mut self, v1: u64, v2: u64, cps: [P; 3]) -> u64 {
        let ids: Vec<String> = cps.iter().map(|&c| format!("#{}", self.pt(c))).collect();
        let curve = self.emit(format!(
            "B_SPLINE_CURVE_WITH_KNOTS('', 2, ({}), .UNSPECIFIED., .F., .F., (3, 3), (0.0, 1.0), .UNSPECIFIED.);",
            ids.join(", ")
        ));
        self.emit(format!("EDGE_CURVE('', #{v1}, #{v2}, #{curve}, .T.);"))
    }
    pub(crate) fn face(&mut self, surf: u64, sense: &str, uses: &[(u64, bool)]) -> u64 {
        let oes: Vec<String> = uses
            .iter()
            .map(|&(ec, fwd)| {
                let s = if fwd { ".T." } else { ".F." };
                format!(
                    "#{}",
                    self.emit(format!("ORIENTED_EDGE('', *, *, #{ec}, {s});"))
                )
            })
            .collect();
        let lp = self.emit(format!("EDGE_LOOP('', ({}));", oes.join(", ")));
        let b = self.emit(format!("FACE_OUTER_BOUND('', #{lp}, .T.);"));
        self.emit(format!("ADVANCED_FACE('', (#{b}), #{surf}, {sense});"))
    }
    pub(crate) fn placement(&mut self, at: P, n: P, r: P) -> u64 {
        let c = self.pt(at);
        let z = self.dir(n);
        let xr = self.dir(r);
        self.emit(format!("AXIS2_PLACEMENT_3D('', #{c}, #{z}, #{xr});"))
    }
    pub(crate) fn plane(&mut self, at: P, n: P, r: P) -> u64 {
        let ax = self.placement(at, n, r);
        self.emit(format!("PLANE('', #{ax});"))
    }
    /// The file of the solid the closed shell of `faces` bounds.
    pub(crate) fn solid(mut self, faces: &[u64]) -> String {
        let fl: Vec<String> = faces.iter().map(|k| format!("#{k}")).collect();
        let shell = self.emit(format!("CLOSED_SHELL('', ({}));", fl.join(", ")));
        let brep = self.emit(format!("MANIFOLD_SOLID_BREP('tetra', #{shell});"));
        let ax = self.placement((0.0, 0.0, 0.0), (0.0, 0.0, 1.0), (1.0, 0.0, 0.0));
        let lu = self.emit("( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT($, .METRE.) );".into());
        let au = self.emit("( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($, .RADIAN.) );".into());
        let su = self.emit("( NAMED_UNIT(*) SI_UNIT($, .STERADIAN.) SOLID_ANGLE_UNIT() );".into());
        let um = self.emit(format!("UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.0E-9), #{lu}, 'distance_accuracy_value', '');"));
        let ctx = self.emit(format!("( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{um})) GLOBAL_UNIT_ASSIGNED_CONTEXT((#{lu}, #{au}, #{su})) REPRESENTATION_CONTEXT('Context #1', '3D') );"));
        let rep = self.emit(format!(
            "ADVANCED_BREP_SHAPE_REPRESENTATION('', (#{ax}, #{brep}), #{ctx});"
        ));
        let app = self.emit(
            "APPLICATION_CONTEXT('core data for automotive mechanical design processes');".into(),
        );
        self.emit(format!("APPLICATION_PROTOCOL_DEFINITION('international standard', 'automotive_design', 2000, #{app});"));
        let pc = self.emit(format!("PRODUCT_CONTEXT('', #{app}, 'mechanical');"));
        let prod = self.emit(format!("PRODUCT('tetra', 'tetra', '', (#{pc}));"));
        let pdf = self.emit(format!("PRODUCT_DEFINITION_FORMATION('', '', #{prod});"));
        let pdc = self.emit(format!(
            "PRODUCT_DEFINITION_CONTEXT('part definition', #{app}, 'design');"
        ));
        let pd = self.emit(format!("PRODUCT_DEFINITION('design', '', #{pdf}, #{pdc});"));
        let pds = self.emit(format!("PRODUCT_DEFINITION_SHAPE('', '', #{pd});"));
        self.emit(format!("SHAPE_DEFINITION_REPRESENTATION(#{pds}, #{rep});"));
        format!(
            "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''), '2;1');\nFILE_NAME('tetra.step', '1970-01-01T00:00:00', (''), (''), 'probe', '', '');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN {{ 1 0 10303 214 1 1 1 1 }}'));\nENDSEC;\nDATA;\n{}\nENDSEC;\nEND-ISO-10303-21;\n",
            self.0.join("\n")
        )
    }
}

pub(crate) fn f(x: f64) -> String {
    format!("{x:.17e}")
}

fn tetra_step() -> String {
    tetra_step_with(None)
}

/// [`tetra_step`], its diagonal stated whole, or as two collinear
/// `EDGE_CURVE`s on the one diagonal `LINE` that meet at `(m, m, 0)`, a
/// vertex nothing else meets.
pub(crate) fn tetra_step_with(m: Option<f64>) -> String {
    let mut w = W(Vec::new());
    let (o, x, q, a): (P, P, P, P) = (
        (0.0, 0.0, 0.0),
        (1.0, 0.0, 0.25),
        (1.0, 1.0, 0.0),
        (1.0, 0.0, 1.0),
    );
    let (vo, vx, vq, va) = (w.vert(o), w.vert(x), w.vert(q), w.vert(a));
    let c = 0.25;
    let oq = match m {
        None => vec![w.edge(vo, o, vq, q)],
        Some(m) => {
            let vm = w.vert((m, m, 0.0));
            let diagonal = w.line(o, q);
            vec![w.edge_on(vo, vm, diagonal), w.edge_on(vm, vq, diagonal)]
        }
    };
    let xq = w.parabola(vx, vq, [x, (1.0, 0.5, 0.0), q]);
    let ox = w.parabola(vo, vx, [o, (0.5, 0.0, 0.0), x]);
    let xa = w.edge(vx, x, va, a);
    let ao = w.edge(va, a, vo, o);
    let qa = w.edge(vq, q, va, a);
    // The wall: the parabolic cylinder (u, v) -> (u, v, c (u - v)^2),
    // ruled along u = v + s, so its diagonal u = v is the straight
    // line (t, t, 0). Normal ~ +z.
    let (a2, b2) = ([0.0, 0.0, 1.0], [0.0, 0.5, 1.0]);
    let mut rows = Vec::new();
    for i in 0..3 {
        let mut row = Vec::new();
        for j in 0..3 {
            let z = c * (a2[i] - 2.0 * b2[i] * b2[j] + a2[j]);
            row.push(format!("#{}", w.pt((b2[i], b2[j], z))));
        }
        rows.push(format!("({})", row.join(", ")));
    }
    let wall = w.emit(format!(
        "B_SPLINE_SURFACE_WITH_KNOTS('', 2, 2, ({}), .UNSPECIFIED., .F., .F., .F., (3, 3), (3, 3), (0.0, 1.0), (0.0, 1.0), .UNSPECIFIED.);",
        rows.join(", ")
    ));
    let s3 = 1.0 / 3f64.sqrt();
    let s2 = 1.0 / 2f64.sqrt();
    let p_y0 = w.plane(o, (0.0, -1.0, 0.0), (1.0, 0.0, 0.0));
    let p_x1 = w.plane(x, (1.0, 0.0, 0.0), (0.0, 1.0, 0.0));
    let p_slant = w.plane(o, (-s3, s3, s3), (s2, s2, 0.0));
    let along: Vec<_> = oq.iter().map(|&e| (e, true)).collect();
    let back: Vec<_> = oq.iter().rev().map(|&e| (e, false)).collect();
    let faces = [
        w.face(
            wall,
            ".F.",
            &[along, vec![(xq, false), (ox, false)]].concat(),
        ),
        w.face(p_y0, ".T.", &[(ox, true), (xa, true), (ao, true)]),
        w.face(p_x1, ".T.", &[(xq, true), (qa, true), (xa, false)]),
        w.face(
            p_slant,
            ".T.",
            &[vec![(ao, false), (qa, false)], back].concat(),
        ),
    ];
    w.solid(&faces)
}

#[test]
fn the_tetrahedron_imports_and_its_diagonal_takes_a_general_row() {
    let StepImport::Solid { body, .. } =
        import_step(tetra_step(), &ImportOptions::default(), Tol::witness())
            .unwrap_or_else(|e| panic!("the tetrahedron imports: {e_at}", e_at = e.render()))
    else {
        panic!("the tetrahedron is a solid")
    };
    let mut wall = Vec::new();
    for (he, h) in body.half_edges() {
        let face = body.face_of_half_edge(he).unwrap();
        let surface = body.face_surface(face);
        if !matches!(surface, Ok(geom::Surface::Nurbs(_))) {
            continue;
        }
        let curve = body
            .get_curve_geom(body.get_edge(h.edge).unwrap().curve)
            .and_then(topo::CurveGeom::certified)
            .unwrap();
        let line = matches!(curve.carrier(), geom::Curve3::Line(_));
        if line {
            assert!(
                matches!(
                    curve.description(),
                    geom_brep::EdgeDescription::Intersection { .. }
                ) && !curve.authority().is_declared(),
                "{he:?}: the diagonal adopts at the Intersection rung: {:?}",
                curve.description()
            );
        }
        let row = body
            .pcurve(he)
            .unwrap_or_else(|| panic!("{he:?}: every wall row is stored"));
        wall.push((line, matches!(row.pcurve(), topo::Pcurve::Fitted(_))));
    }
    wall.sort_unstable();
    assert_eq!(
        wall,
        vec![(false, false), (false, false), (true, true)],
        "the wall's three rows: its two parabolas exact, its diagonal line the general lane's fit"
    );
    assert_eq!(
        topo::validate_geometric(&*body, Tol::witness()),
        Ok(()),
        "tier 3 re-certifies the imported body"
    );
    // The wall's General diagonal bounds it against the slanted plane:
    // the departure arm reads the wall along that row, and at the
    // diagonal's ends the iso parabolas meet it at the wall's line
    // corners, so the body reads embedded at rest.
    let faces: Vec<_> = body.faces().map(|(k, _)| k).collect();
    let at_rest = topo::finish(topo::Built::of((*body).clone()), Tol::witness())
        .unwrap_or_else(|e| panic!("the tetrahedron finishes: {e:?}"));
    let report = topo::clearance::embedded(
        &at_rest.geometric(),
        faces,
        geom_core::Band::linear(Tol::witness()).expect("a band"),
        topo::clearance::Budgets {
            max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
            max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
        },
    );
    assert_eq!(
        report.verdict,
        topo::clearance::Embedding::Embedded,
        "the tetrahedron is embedded at rest: {report:?}"
    );
}

/// One step of a body turned step by step, as a jog or an animation
/// moves it: 7 degrees about `(1, 1, 1)`.
fn jog() -> geom_core::RigidMotion<f64> {
    let band = geom_core::Band::linear(Tol::witness()).expect("a band");
    let axis = geom_core::UnitVec3::new(
        geom_core::Vec3::new(1.0, 1.0, 1.0),
        geom_core::test_support::StandIn::Reading,
        band,
    )
    .expect("a unit axis");
    geom_core::RigidMotion::rotation(axis, 7f64.to_radians()).expect("a rotation")
}

/// The row of each line edge whose stored row on a spline wall is a fit,
/// with its span, written out so that two agree only to the bit.
fn fitted_lines(body: &topo::Body<f64>) -> Vec<String> {
    body.half_edges()
        .filter_map(|(he, h)| {
            let on = body.face_of_half_edge(he)?;
            let row = body.pcurve(he)?;
            let curve = body
                .get_curve_geom(body.get_edge(h.edge)?.curve)
                .and_then(topo::CurveGeom::certified)?;
            (matches!(body.face_surface(on), Ok(geom::Surface::Nurbs(_)))
                && matches!(row.pcurve(), topo::Pcurve::Fitted(_))
                && matches!(**curve.stored_carrier(), geom::Curve3::Line(_)))
            .then(|| format!("{:?} {:?}", row.pcurve(), row.params()))
        })
        .collect()
}

/// **The imported diagonal keeps its fitted row, to the bit, through
/// every move.** The tetrahedron is finished and turned by [`jog`]
/// through the finished door (`FinishedBody::moved_by`) two hundred
/// times, as an animation moves it. A motion changes no parameter on a
/// line, so the row, a net on the wall's own chart, is the image's too:
/// it is not derived again. The turned body re-certifies at tier 3 and
/// tessellates, the reader that refuses a spline face's half-edge with no
/// row; and its mirror image, whose rows are derived again, holds one row
/// on the diagonal and re-certifies.
///
/// Mutant it reds: a map that divides the line's direction by its length
/// and drops the row for the door to fit again.
#[test]
fn a_jogged_diagonal_keeps_its_fitted_row() {
    let tol = Tol::witness();
    let StepImport::Solid { body, .. } = import_step(tetra_step(), &ImportOptions::default(), tol)
        .unwrap_or_else(|e| panic!("the tetrahedron imports: {e_at}", e_at = e.render()))
    else {
        panic!("the tetrahedron is a solid")
    };
    let row = fitted_lines(&body);
    assert_eq!(row.len(), 1, "the diagonal's one fitted row on the wall");
    let motion = jog();
    let mut at = topo::finish(topo::Built::of((*body).clone()), tol)
        .unwrap_or_else(|e| panic!("the tetrahedron finishes: {e:?}"));
    for n in 1..=200 {
        at = topo::FinishedBody::moved_by(&at, &topo::Isometry::Proper(motion), tol)
            .unwrap_or_else(|e| panic!("step {n}: the door moves it: {e:?}"));
        assert_eq!(fitted_lines(&at), row, "step {n}: the row is kept");
    }
    assert_eq!(
        topo::validate_geometric(&*at, tol),
        Ok(()),
        "tier 3 re-certifies the turned body"
    );
    assert!(
        mesh::tessellate(&at, 1e-2, tol).is_ok(),
        "the turned body tessellates"
    );
    let mirror = topo::Reflection::across(
        geom_core::Point3::new(0.1, -0.2, 0.3),
        geom_core::Vec3::new(1.0, 2.0, 3.0),
        tol,
    )
    .expect("a mirror plane");
    let image = topo::FinishedBody::moved_by(&at, &topo::Isometry::Improper(mirror), tol)
        .unwrap_or_else(|e| panic!("the mirror door moves it: {e:?}"));
    assert_eq!(fitted_lines(&image).len(), 1, "the image's row is derived");
    assert_eq!(
        topo::validate_geometric(&*image, tol),
        Ok(()),
        "tier 3 re-certifies the mirror image"
    );
}
