//! The Part 21 emitter and the body→AP214 topology walk (crate docs
//! for the entity mapping and conformance decisions).
//!
//! # Emission order (D9: one fixed traversal, ids by first encounter)
//!
//! Solids in arena order → the solid's `Outer` shell, then its voids in
//! `Solid::shells` order → faces in
//! `Shell::faces` order → the outer loop then rings in stored order →
//! half-edges in loop-cycle (`next`) order. Vertex and edge entities
//! are minted at first encounter and cached (lookup-only maps — no
//! hash iteration on any path that shapes output). The preamble
//! (units, uncertainty, context, product chain) follows the geometry;
//! the header is a fixed template over [`StepOptions`].

use std::fmt::Write as _;

use geom::Curve3;
use geom::Surface;
use geom_core::spline::KnotVector;
use geom_core::{Point3, UnitVec3};
use topo::{
    AtRestBody, EdgeCurve, EdgeKey, EdgeView, FaceKey, LoopBoundary, LoopKey, ShellKey, ShellRole,
    VertexKey, classify_shells_of,
};

use crate::real::fmt_real;
use crate::spiric::spiric_export_spline;
use crate::{SharedIds, StepExportError, StepOptions, quoted};
use geom_core::Tol;

/// `found`, which a finished body holds: its gate refuses a body with a
/// key that does not resolve or a loop that does not close (tier 1), and
/// one with an empty loop, a pending surface or an edge with no carrier
/// (tier 2).
#[track_caller]
fn held<T>(found: Option<T>, what: core::fmt::Arguments<'_>) -> T {
    found.unwrap_or_else(|| unreachable!("a finished body does not hold {what}"))
}

/// The certified curve of `edge`.
fn certified_curve(edge: EdgeView<'_, f64>) -> &EdgeCurve<f64> {
    held(
        edge.certified(),
        format_args!("a carrier for edge {:?}", edge.key()),
    )
}

/// The Part 21 emitter: id allocation and record accumulation.
struct Writer<'a> {
    body: &'a AtRestBody<f64>,
    next_id: u64,
    data: String,
    shared: SharedIds,
    /// The file's stated uncertainty, which a spiric's spline is
    /// certified within a quarter of (`edge_curve`'s `Spiric` arm).
    eps: f64,
    /// The run's own tolerance, which a screw's wall is certified at.
    tol: Tol,
    /// The worst spiric approximation bound emitted so far, in metres;
    /// `None` until a spiric edge is written. The header states it
    /// ([`write_document`]).
    spiric_bound: Option<f64>,
    /// The worst certified distance of a screw's wall from the surface
    /// written for it, in metres; `None` until one is written. The header
    /// states it.
    screw_bound: Option<f64>,
}

/// `#id` reference list: `#1, #2, #3`.
fn refs(ids: &[u64]) -> String {
    let mut out = String::new();
    for (i, id) in ids.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        let _ = write!(out, "#{id}");
    }
    out
}

/// Formats a knot vector's runs as STEP's `(multiplicities)` /
/// `(distinct knots)` pair, both as ready-to-splice argument text.
///
/// The run-length encoding itself is `KnotVector::knot_runs`, which
/// cuts on **exact f64 equality** — knots are structure, and structure
/// identity is bitwise-value identity, never a tolerance question. So
/// the pair round-trips to an equal flat vector, and no ε enters
/// this path. What is left here is formatting: the separators and the
/// `fmt_real` refusal, which is why this walks the runs rather than
/// collecting them.
fn run_length_knots(
    knots: &KnotVector,
    context: &'static str,
) -> Result<(String, String), StepExportError> {
    let mut mults = String::new();
    let mut values = String::new();
    for (index, (value, run)) in knots.knot_runs().enumerate() {
        if index > 0 {
            mults.push_str(", ");
            values.push_str(", ");
        }
        let _ = write!(mults, "{run}");
        values.push_str(&fmt_real(value, context)?);
    }
    Ok((mults, values))
}

impl<'a> Writer<'a> {
    fn new(body: &'a AtRestBody<f64>, eps: f64, tol: Tol) -> Self {
        Self {
            tol,
            body,
            next_id: 0,
            data: String::new(),
            shared: SharedIds::default(),
            eps,
            spiric_bound: None,
            screw_bound: None,
        }
    }

    /// Appends one entity instance record and returns its id.
    fn emit(&mut self, record: &str) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        let _ = writeln!(self.data, "#{id} = {record};");
        id
    }

    /// `CARTESIAN_POINT` from a kernel point (coordinates in meters —
    /// the file's unit context is unprefixed metres, D6).
    fn cartesian_point(
        &mut self,
        p: Point3<f64>,
        context: &'static str,
    ) -> Result<u64, StepExportError> {
        let (x, y, z) = (
            fmt_real(p.x, context)?,
            fmt_real(p.y, context)?,
            fmt_real(p.z, context)?,
        );
        Ok(self.emit(&format!("CARTESIAN_POINT('', ({x}, {y}, {z}))")))
    }

    /// `DIRECTION` from a kernel unit direction, each component the stored
    /// value ([`fmt_real`]). The writer translates; it does not repair, so
    /// a direction is never renormalized here: its type says it is unit.
    fn direction(
        &mut self,
        dir: UnitVec3<f64>,
        context: &'static str,
    ) -> Result<u64, StepExportError> {
        let v = dir.get();
        let (x, y, z) = (
            fmt_real(v.x, context)?,
            fmt_real(v.y, context)?,
            fmt_real(v.z, context)?,
        );
        Ok(self.emit(&format!("DIRECTION('', ({x}, {y}, {z}))")))
    }

    /// `AXIS2_PLACEMENT_3D` from a kernel frame `(origin, axis,
    /// ref_dir)` — the shared right-handed placement every elementary
    /// surface and conic carries. Emission order is location, axis,
    /// ref_direction, placement.
    ///
    /// The three kernel fields go in **verbatim**. The derived second
    /// in-plane direction is `axis × ref_dir`, which is ISO 10303-42's
    /// `axis2_placement_3d` convention (`z = axis`, `x = ref_direction`
    /// after the standard's orthogonalization, `y = z × x`), so the
    /// placement IS the kernel frame. No renormalization, no
    /// orthogonalization, no negation: the writer translates; it does
    /// not repair.
    fn axis2_placement(
        &mut self,
        frame: &geom::Frame<f64>,
        [origin_context, axis_context, ref_context]: [&'static str; 3],
    ) -> Result<u64, StepExportError> {
        self.placement(
            (frame.origin(), frame.axis_unit(), frame.u_ref_unit()),
            [origin_context, axis_context, ref_context],
        )
    }

    /// The one `AXIS2_PLACEMENT_3D` printer: a location, an axis and a
    /// reference direction, each verbatim ([`Self::axis2_placement`]).
    fn placement(
        &mut self,
        (origin, axis, u_ref): (Point3<f64>, UnitVec3<f64>, UnitVec3<f64>),
        [origin_context, axis_context, ref_context]: [&'static str; 3],
    ) -> Result<u64, StepExportError> {
        let cp = self.cartesian_point(origin, origin_context)?;
        let a = self.direction(axis, axis_context)?;
        let r = self.direction(u_ref, ref_context)?;
        Ok(self.emit(&format!("AXIS2_PLACEMENT_3D('', #{cp}, #{a}, #{r})")))
    }

    /// `AXIS2_PLACEMENT_3D` of a conic: its centre's axis line, and its
    /// principal direction `û` as the reference direction.
    #[expect(
        clippy::disallowed_methods,
        reason = "a reporter into a centre-form format: STEP's CIRCLE and ELLIPSE are placed at their centre"
    )]
    fn conic_placement(
        &mut self,
        conic: &dyn geom::Conic<f64>,
        contexts: [&'static str; 3],
    ) -> Result<u64, StepExportError> {
        let geom::Line { origin, dir } = conic.centre().axis_line();
        self.placement((origin, dir, conic.principal_unit()), contexts)
    }

    /// `VERTEX_POINT` for a kernel vertex (first encounter mints, later
    /// encounters reuse — vertices are shared by every adjacent edge).
    fn vertex_point(&mut self, vertex: VertexKey) -> Result<u64, StepExportError> {
        if let Some(&id) = self.shared.vertex_points.get(&vertex) {
            return Ok(id);
        }
        let v = held(
            self.body.get_vertex(vertex),
            format_args!("vertex {vertex:?}"),
        );
        let p = *held(
            self.body.get_point(v.point),
            format_args!("the point of vertex {vertex:?}"),
        );
        let cp = self.cartesian_point(p, "vertex position")?;
        let id = self.emit(&format!("VERTEX_POINT('', #{cp})"));
        self.shared.vertex_points.insert(vertex, id);
        Ok(id)
    }

    /// `EDGE_CURVE` for a kernel edge: vertices from `he_plus`
    /// (start→end in carrier parameter direction, the M2 forward
    /// contract), geometry from the certified carrier, `same_sense =
    /// .T.` by that same contract.
    fn edge_curve(&mut self, edge_key: EdgeKey) -> Result<u64, StepExportError> {
        if let Some(&id) = self.shared.edge_curves.get(&edge_key) {
            return Ok(id);
        }
        let edge = held(self.body.edge(edge_key), format_args!("edge {edge_key:?}"));
        let (start_vertex, end_vertex) = held(
            self.body.edge_vertices(edge_key),
            format_args!("the vertices of edge {edge_key:?}"),
        );
        let (start, end) = (
            self.vertex_point(start_vertex)?,
            self.vertex_point(end_vertex)?,
        );
        let carrier = certified_curve(edge).carrier();
        // The curve printers — one closed match over `Curve3`, every
        // arm an EXACT native AP214 entity (crate docs, "the analytic
        // subset"). Everything around this match is carrier-agnostic.
        let curve = match *carrier {
            Curve3::Line(geom::Line { origin, dir }) => {
                let cp = self.cartesian_point(origin, "line origin")?;
                let d = self.direction(dir, "line direction")?;
                // Magnitude 1.0: `dir` is unit by its type, so the
                // STEP line parameter stays arc length in meters,
                // matching the kernel parameterization.
                let vector = self.emit(&format!("VECTOR('', #{d}, 1.0)"));
                self.emit(&format!("LINE('', #{cp}, #{vector})"))
            }
            // `circle`: P(θ) = location + radius·(cos θ·x + sin θ·y)
            // with `y = z × x` — the kernel's `Circle` formula field
            // for field, including the seam at `u_ref` (θ = 0) and the
            // right-hand winding about `axis`. Exact, native, no
            // parameter remapping.
            Curve3::Circle(conic_k) => {
                let radius = conic_k.radius();
                let placement = self
                    .conic_placement(&conic_k, ["circle centre", "circle axis", "circle u_ref"])?;
                let r = fmt_real(radius, "circle radius")?;
                self.emit(&format!("CIRCLE('', #{placement}, {r})"))
            }
            // `ellipse`: P(θ) = location + semi_axis_1·cos θ·x +
            // semi_axis_2·sin θ·y in the principal anomaly `θ`, along the
            // principal directions (`plane_basis`). That is the kernel's
            // parameter on an ellipse held at its centre; on one held on
            // its arc the kernel's parameter is `θ − θ₀`, from the anchor,
            // and the file carries no trim parameter, so nothing written
            // reads it. AP214 HAS this
            // entity: the rational-quadratic Bézier form (NURBS Book
            // §7.3, shape factor k = w₀w₂/w₁²) is NOT used — it would
            // be an equally exact but strictly worse encoding, hiding
            // the axes every reader wants and reparameterizing the
            // curve for nothing.
            Curve3::Ellipse(conic_k) => {
                let (semi_u, semi_v) = (conic_k.semi_u(), conic_k.semi_v());
                // STEP's `semi_axis_1` lies along the placement's
                // reference direction, in either order with `semi_axis_2`.
                // STEP places an ellipse at its centre and nowhere else,
                // so one held on its arc is written about its derived
                // centre, rounded at the semi-axes' scale: the file's
                // curve stands off the kernel's by that rounding (about
                // `u·a`), the format's limit.
                let placement = self.conic_placement(
                    &conic_k,
                    [
                        "ellipse centre",
                        "ellipse axis",
                        "ellipse u_ref (seam direction)",
                    ],
                )?;
                let a = fmt_real(semi_u, "ellipse semi-axis along the seam")?;
                let b = fmt_real(semi_v, "ellipse semi-axis across the seam")?;
                self.emit(&format!("ELLIPSE('', #{placement}, {a}, {b})"))
            }
            // A spiric has no STEP entity — a bicircular quartic of
            // genus 1, so no rational parameterization of it exists —
            // and its export is therefore the one APPROXIMATION this
            // writer emits, at a bound the FILE states.
            Curve3::Spiric { .. } => {
                let span = certified_curve(edge).params();
                let (spline, bound) = spiric_export_spline(self.eps, carrier, edge_key, span)?;
                self.spiric_bound = Some(match self.spiric_bound {
                    None => bound,
                    Some(worst) => worst.max(bound),
                });
                self.b_spline_curve(
                    spline.knots_f64_interim(),
                    spline.control(),
                    spline.weights(),
                )?
            }
            Curve3::Nurbs(ref payload) => self.b_spline_curve(
                payload.knots_f64_interim(),
                payload.control(),
                payload.weights(),
            )?,
            // An edge on a periodic spline is written as its clamped view
            // over the edge's span, the arm above.
            Curve3::Periodic(_) => unreachable!(
                "edge {edge_key:?} reads a whole periodic spline: `EdgeCurve::carrier` \
                 answers its clamped view over the edge"
            ),
        };
        let id = self.emit(&format!("EDGE_CURVE('', #{start}, #{end}, #{curve}, .T.)"));
        self.shared.edge_curves.insert(edge_key, id);
        Ok(id)
    }

    /// `B_SPLINE_CURVE_WITH_KNOTS` for a validated kernel NURBS
    /// carrier — the **non-rational** simple entity when every weight
    /// is exactly 1.0, otherwise the `RATIONAL_B_SPLINE_CURVE` complex
    /// instance (ISO 10303-42's rational subtype is an AND-composition,
    /// so Part 21 spells it as a complex-entity instance with the
    /// component names in alphabetical order — the same rule the unit
    /// context records already follow).
    ///
    /// Field mapping, all exact:
    ///
    /// - `degree` ← the knot vector's degree; `control_points_list` ←
    ///   the control points in stored order (one `CARTESIAN_POINT`
    ///   each, no sharing — control points are curve-private data, not
    ///   topology).
    /// - `knot_multiplicities` / `knots` ← the flat clamped knot vector
    ///   run-length-encoded by **exact f64 equality**, which is the
    ///   kernel's own multiplicity predicate (`KnotVector`'s type docs:
    ///   knots are structure, structure identity is bitwise). The
    ///   clamped-v1 invariant means the ends come out at multiplicity
    ///   `degree + 1`, exactly what `.UNSPECIFIED.` knot_spec allows.
    /// - `curve_form` is `.UNSPECIFIED.`: the kernel does not certify
    ///   polyline/circular/elliptic FORM of a NURBS carrier, and
    ///   claiming a form it has not proven would be a lie in a field
    ///   readers act on.
    /// - `closed_curve` and `self_intersect` are `.U.` (LOGICAL
    ///   unknown), for the same reason: the kernel carries no
    ///   closure/self-intersection certificate for a fitted carrier.
    ///   `.F.`/`.F.` — what most writers emit — would be an unbacked
    ///   claim; `.U.` is the honest value the type provides.
    /// - `weights_data` (rational arm) ← the stored weights, strictly
    ///   positive by construction, printed round-trip exact.
    ///
    /// Note that the weights are **f64 structure** (C6) even when the
    /// control points are not, so the rational/non-rational decision is
    /// an exact comparison, not a tolerance question.
    fn b_spline_curve(
        &mut self,
        knots: &KnotVector,
        control: &[Point3<f64>],
        weights: &[f64],
    ) -> Result<u64, StepExportError> {
        let mut points = Vec::with_capacity(control.len());
        for p in control {
            points.push(self.cartesian_point(*p, "b-spline curve control point")?);
        }
        let points = refs(&points);
        let degree = knots.degree();
        let (mults, values) = run_length_knots(knots, "b-spline curve knot")?;
        // Unit weights, not constant ones: the plain entity carries no
        // weights and reads back as `1`, so a constant `c ≠ 1` is written
        // rational to keep the description the file round-trips.
        if weights.iter().all(|w| *w == 1.0) {
            Ok(self.emit(&format!(
                "B_SPLINE_CURVE_WITH_KNOTS('', {degree}, ({points}), .UNSPECIFIED., .U., .U., \
                 ({mults}), ({values}), .UNSPECIFIED.)"
            )))
        } else {
            let mut w = String::new();
            for (i, weight) in weights.iter().enumerate() {
                if i > 0 {
                    w.push_str(", ");
                }
                w.push_str(&fmt_real(*weight, "b-spline curve weight")?);
            }
            Ok(self.emit(&format!(
                "( BOUNDED_CURVE() B_SPLINE_CURVE({degree}, ({points}), .UNSPECIFIED., .U., .U.) \
                 B_SPLINE_CURVE_WITH_KNOTS(({mults}), ({values}), .UNSPECIFIED.) CURVE() \
                 GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_CURVE(({w})) \
                 REPRESENTATION_ITEM('') )"
            )))
        }
    }

    /// `B_SPLINE_SURFACE_WITH_KNOTS` for a validated kernel NURBS
    /// surface (M6-3) — the **non-rational** simple entity when every
    /// weight is exactly 1.0, otherwise the `RATIONAL_B_SPLINE_SURFACE`
    /// complex instance (the AND-composition spelled as a
    /// complex-entity instance with component names in alphabetical
    /// order — [`Self::b_spline_curve`]'s rule, one dimension up; both
    /// arms written even though the first corpus body is non-rational,
    /// the curve writer's precedent, pinned at record level).
    ///
    /// Field mapping, all exact, mirroring the curve writer:
    ///
    /// - `u_degree`/`v_degree` ← the knot vectors' degrees;
    ///   `control_points_list` ← LIST OF LIST, outer index u (the
    ///   kernel's row-major `iu·nv + iv` layout maps row for row).
    /// - knot pairs ← run-length-encoded by **exact f64 equality**
    ///   per direction (the kernel's own multiplicity predicate).
    /// - `surface_form` is `.UNSPECIFIED.`; `u_closed`/`v_closed`/
    ///   `self_intersect` are `.U.` — the kernel certifies none of
    ///   those claims for a skinned patch, and `.U.` is the honest
    ///   LOGICAL the type provides (the curve writer's reasoning,
    ///   verbatim).
    /// - `weights_data` (rational arm) ← the stored weights as a LIST
    ///   OF LIST in the same layout, printed round-trip exact.
    fn b_spline_surface(
        &mut self,
        surface: &geom::NurbsSurface<f64>,
    ) -> Result<u64, StepExportError> {
        let (nu, nv) = surface.control_counts();
        let mut rows = Vec::with_capacity(nu);
        for iu in 0..nu {
            let mut row = Vec::with_capacity(nv);
            for iv in 0..nv {
                row.push(self.cartesian_point(
                    surface.control()[iu * nv + iv],
                    "b-spline surface control point",
                )?);
            }
            rows.push(format!("({})", refs(&row)));
        }
        let points = rows.join(", ");
        let (du, dv) = (
            surface.knots_u_f64_interim().degree(),
            surface.knots_v_f64_interim().degree(),
        );
        let (u_mults, u_values) =
            run_length_knots(surface.knots_u_f64_interim(), "b-spline surface u-knot")?;
        let (v_mults, v_values) =
            run_length_knots(surface.knots_v_f64_interim(), "b-spline surface v-knot")?;
        // Unit weights, as the curve's entity choice reads them.
        if surface.weights().iter().all(|w| *w == 1.0) {
            Ok(self.emit(&format!(
                "B_SPLINE_SURFACE_WITH_KNOTS('', {du}, {dv}, ({points}), .UNSPECIFIED., .U., \
                 .U., .U., ({u_mults}), ({v_mults}), ({u_values}), ({v_values}), .UNSPECIFIED.)"
            )))
        } else {
            let mut wrows = Vec::with_capacity(nu);
            for iu in 0..nu {
                let mut wrow = String::new();
                for iv in 0..nv {
                    if iv > 0 {
                        wrow.push_str(", ");
                    }
                    wrow.push_str(&fmt_real(
                        surface.weights()[iu * nv + iv],
                        "b-spline surface weight",
                    )?);
                }
                wrows.push(format!("({wrow})"));
            }
            let w = wrows.join(", ");
            Ok(self.emit(&format!(
                "( B_SPLINE_SURFACE({du}, {dv}, ({points}), .UNSPECIFIED., .U., .U., .U.) \
                 B_SPLINE_SURFACE_WITH_KNOTS(({u_mults}), ({v_mults}), ({u_values}), \
                 ({v_values}), .UNSPECIFIED.) BOUNDED_SURFACE() \
                 GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_SURFACE(({w})) \
                 REPRESENTATION_ITEM('') SURFACE() )"
            )))
        }
    }

    /// `conical_surface`: S(u, v) = location + (radius + v·tan
    /// α)·(cos u·x + sin u·y) + v·z, with the placement's location free
    /// to sit anywhere on the axis. The kernel holds the cone at such a
    /// point beside its radius there, so both go in verbatim: location =
    /// the held point, and the radius, `0.0` for a cone held at its apex
    /// (ISO 10303-42's WHERE rule on `conical_surface` is
    /// `radius >= 0.0`, which the kernel's radius keeps).
    ///
    /// The one field that is NOT an identity: STEP's v runs along the
    /// AXIS while the kernel's runs along the SLANT (|∂S/∂v| = 1,
    /// `Surface::Cone`'s docs). The two parameterizations of the same
    /// locus differ by the fixed factor cos α. That is invisible here:
    /// this writer emits no pcurves and no trim parameters, so only the
    /// surface LOCUS crosses the wire, and the locus is identical. (When
    /// pcurves land, the cos α factor is the thing to carry.)
    /// `semi_angle` is the angle of the kernel's slope, in radians: a
    /// file's own angle comes back to within a rounding or two of itself.
    fn conical_surface(&mut self, cone: &geom::Cone<f64>) -> Result<u64, StepExportError> {
        let placement = self.axis2_placement(
            &cone.held_frame(),
            ["cone point", "cone axis", "cone u_ref"],
        )?;
        let angle = fmt_real(cone.slope().half_angle(), "cone half-angle")?;
        let r = fmt_real(cone.radius(), "cone radius")?;
        Ok(self.emit(&format!("CONICAL_SURFACE('', #{placement}, {r}, {angle})")))
    }

    /// `SURFACE_OF_REVOLUTION` for a kernel spheroid: its half meridian at
    /// `u = 0`, turned about its polar axis.
    ///
    /// `surface_of_revolution`: S(u, v) is `swept_curve(v)` turned by `u`
    /// right-handed about `axis_position`, and its normal is `∂u × ∂v`. So
    /// `u` is the kernel's, and a meridian that runs from the south pole to
    /// the north gives the kernel's normal, outward, which is what
    /// `same_sense` is written against. The crate docs say why the meridian
    /// is no `ELLIPSE`.
    fn spheroid_surface(
        &mut self,
        frame: &geom::Frame<f64>,
        radii: geom::SpheroidRadii<f64>,
    ) -> Result<u64, StepExportError> {
        let meridian = self.half_meridian(frame, radii)?;
        let location = self.cartesian_point(frame.origin(), "spheroid centre")?;
        let direction = self.direction(frame.axis_unit(), "spheroid axis")?;
        let turned_about = self.emit(&format!("AXIS1_PLACEMENT('', #{location}, #{direction})"));
        Ok(self.emit(&format!(
            "SURFACE_OF_REVOLUTION('', #{meridian}, #{turned_about})"
        )))
    }

    /// A spheroid's meridian through `u_ref` from its south pole to its
    /// north, as one rational cubic Bézier span on `[0, 1]`. With `a` the
    /// equatorial radius, `c` the polar and `q = v(1 − v)`, it stands
    /// `a·2q / (1 − 2q)` off the axis and `c·(2v − 1) / (1 − 2q)` along it,
    /// which is the half ellipse exactly.
    ///
    /// One span, because Open CASCADE's volume integral runs across an
    /// interior knot: two quadratic spans are as exact, and it measures the
    /// whole spheroid 2.3e-4 short from them.
    fn half_meridian(
        &mut self,
        frame: &geom::Frame<f64>,
        radii: geom::SpheroidRadii<f64>,
    ) -> Result<u64, StepExportError> {
        let (equatorial, polar) = (radii.equatorial_radius(), radii.polar_radius());
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
            .unwrap_or_else(|e| unreachable!("one cubic span is a knot vector: {e}"));
        let control = [
            (0.0, -polar),
            (2.0 * equatorial, -polar),
            (2.0 * equatorial, polar),
            (0.0, polar),
        ]
        .map(|(off, along)| frame.at_local((off, 0.0, along)));
        self.b_spline_curve(&knots, &control, &[1.0, 1.0 / 3.0, 1.0 / 3.0, 1.0])
    }

    /// `EDGE_LOOP` of `ORIENTED_EDGE`s for one loop, wrapped as
    /// `FACE_OUTER_BOUND` (outer) or `FACE_BOUND` (ring), with
    /// orientation `.T.`: the stored traversal direction is already
    /// STEP's (interior-left ⇒ outer CCW / rings CW about the outward
    /// normal — crate docs). On a `reversed` face (a void's shell,
    /// [`Self::closed_shell`]) the flag is `.F.`: the loop is the same
    /// loop walked the other way, CCW about the reversed normal.
    ///
    /// **The bound orientation does not follow the face sense.**
    /// ISO 10303-42 *composes* the bound's orientation
    /// flag with the owning `face_surface.same_sense`: the bound is
    /// stated CCW about the face's outward normal, and `same_sense`
    /// says how that outward normal relates to the surface's own. Our
    /// loops carry exactly that statement already (interior-left), and
    /// [`Self::advanced_face`] emits the sense bit as `same_sense`, so
    /// the composition comes out right with the flag left alone.
    /// Flipping the flag here as well would compose the reversal twice
    /// and hand the reader an inside-out face — the same double-count
    /// hazard the tessellator's winding sites carry. `ORIENTED_EDGE`'s
    /// flag is likewise untouched: it says which half of the edge the
    /// loop traverses, a fact about the half-edge, not about the
    /// face's material side.
    fn face_bound(
        &mut self,
        loop_key: LoopKey,
        outer: bool,
        reversed: bool,
    ) -> Result<u64, StepExportError> {
        let loop_ = held(
            self.body.get_loop(loop_key),
            format_args!("loop {loop_key:?}"),
        );
        let LoopBoundary::Cycle { first } = loop_.boundary else {
            unreachable!("a finished body's loop {loop_key:?} is empty, which tier 2 refuses");
        };
        let cycle = held(
            self.body.loop_cycle(first),
            format_args!("a closed cycle for loop {loop_key:?}"),
        );
        let mut oriented = Vec::with_capacity(cycle.len());
        for he_key in cycle {
            let he = held(
                self.body.get_half_edge(he_key),
                format_args!("half-edge {he_key:?}"),
            );
            let edge_key = he.edge;
            let edge = held(
                self.body.get_edge(edge_key),
                format_args!("edge {edge_key:?}"),
            );
            let flag = if he_key == edge.he_plus {
                ".T."
            } else if he_key == edge.he_minus {
                ".F."
            } else {
                unreachable!(
                    "a finished body's half-edge {he_key:?} is neither half of its edge \
                     {edge_key:?}, which tier 1 refuses"
                );
            };
            let ec = self.edge_curve(edge_key)?;
            oriented.push(self.emit(&format!("ORIENTED_EDGE('', *, *, #{ec}, {flag})")));
        }
        let el = self.emit(&format!("EDGE_LOOP('', ({}))", refs(&oriented)));
        let kind = if outer {
            "FACE_OUTER_BOUND"
        } else {
            "FACE_BOUND"
        };
        let orientation = if reversed { ".F." } else { ".T." };
        Ok(self.emit(&format!("{kind}('', #{el}, {orientation})")))
    }

    /// `ADVANCED_FACE` for a kernel face: the surface printer first
    /// (so an out-of-subset face refuses by its surface, the primary
    /// fact, not incidentally by a boundary carrier), once per surface
    /// key, so faces wearing one surface cite one entity; then bounds
    /// (outer first, rings in stored order), then `same_sense`.
    ///
    /// **`same_sense` IS [`topo::Face::sense`]** (M5 S10). This is not
    /// a mapping the exporter computes — ISO 10303-42's
    /// `face_surface.same_sense` and the kernel's orientation bit are
    /// the same predicate ("does the face's material side agree with
    /// its surface's own normal?"), which is why S10 ratified the bit
    /// in that shape. It emits `.T.`/`.F.` directly, negated only on a
    /// `reversed` face (below).
    ///
    /// Consequently the surface's own `AXIS2_PLACEMENT_3D` keeps
    /// emitting the **chart** normal unchanged (see the `direction`
    /// call below) — that is correct *precisely because* `same_sense`
    /// now carries the flip. A reversed face must export its true
    /// surface, with the reversal stated once, in the one field STEP
    /// provides for it; negating the axis instead would export a
    /// different plane and (with `.F.`) double-count. Likewise the
    /// bounds do not follow the sense — see [`Self::face_bound`].
    ///
    /// A `reversed` face is the face with its material side turned
    /// over, as a void's shell is written ([`Self::closed_shell`]):
    /// `same_sense` negated and every bound walked backwards, the one
    /// reversal ISO 10303-42 states for a face — the surface and the
    /// edges are the face's own.
    fn advanced_face(&mut self, face_key: FaceKey, reversed: bool) -> Result<u64, StepExportError> {
        let face = held(
            self.body.get_face(face_key),
            format_args!("face {face_key:?}"),
        );
        let outer = face.outer;
        let rings = face.rings.clone();
        let surface_key = face.surface;
        // The S10 orientation bit, emitted as `same_sense` (fn docs:
        // the two are the same predicate), turned over on a void's face.
        let same_sense = if face.sense.same_sense() != reversed {
            ".T."
        } else {
            ".F."
        };
        let surface = held(
            self.body.face_surface(face_key).ok(),
            format_args!("a surface for face {face_key:?}"),
        );
        // The surface printers: every analytic kind that prints maps to
        // its exact AP214 twin, the kernel frame going in verbatim as the
        // placement (see [`Self::axis2_placement`]) — never a B-spline
        // approximation of an analytic kind (crate docs; a spheroid's
        // half meridian is an exact one). A DESCRIBED
        // NURBS surface prints natively (`Self::b_spline_surface`, the
        // loft walls).
        // The analytic arms' placement is the surface's own frame.
        let frame = || {
            surface.frame().unwrap_or_else(|| {
                unreachable!("face {face_key:?}'s surface is analytic and answers no frame")
            })
        };
        let surface_id = match *surface {
            _ if let Some(&id) = self.shared.surfaces.get(&surface_key) => id,
            Surface::Plane { .. } => {
                let placement = self
                    .axis2_placement(&frame(), ["plane origin", "plane normal", "plane u_ref"])?;
                self.emit(&format!("PLANE('', #{placement})"))
            }
            // `cylindrical_surface`: S(u, v) = location + radius·(cos
            // u·x + sin u·y) + v·z — the kernel's `Cylinder` formula
            // field for field (`origin` the v = 0 axis point, `u_ref`
            // the seam at u = 0). Both parameters keep their kernel
            // meaning (u radians, v metres).
            Surface::Cylinder { radius, .. } => {
                let placement = self.axis2_placement(
                    &frame(),
                    ["cylinder origin", "cylinder axis", "cylinder u_ref"],
                )?;
                let r = fmt_real(radius.get(), "cylinder radius")?;
                self.emit(&format!("CYLINDRICAL_SURFACE('', #{placement}, {r})"))
            }
            Surface::Cone(cone) => self.conical_surface(&cone)?,
            // `spherical_surface`: S(u, v) = centre + radius·(cos v·
            // (cos u·x + sin u·y) + sin v·z) — the kernel's `Sphere`
            // formula field for field (longitude u about the pole
            // `axis`, latitude v, seam meridian at `u_ref`).
            Surface::Sphere { radius, .. } => {
                let placement = self
                    .axis2_placement(&frame(), ["sphere centre", "sphere axis", "sphere u_ref"])?;
                let r = fmt_real(radius.get(), "sphere radius")?;
                self.emit(&format!("SPHERICAL_SURFACE('', #{placement}, {r})"))
            }
            // AP214 names no spheroid: `Self::spheroid_surface`.
            Surface::Spheroid { radii, .. } => self.spheroid_surface(&frame(), radii)?,
            // `toroidal_surface`: S(u, v) = centre + (R + r·cos v)·(cos
            // u·x + sin u·y) + r·sin v·z — the kernel's `Torus`
            // formula field for field (major azimuth u about `axis`,
            // minor angle v with v = 0 on the outer equator, seam at
            // `u_ref`).
            Surface::Torus {
                ring: torus_ring, ..
            } => {
                let major_radius = torus_ring.major_radius();
                let minor_radius = torus_ring.minor_radius();
                let placement =
                    self.axis2_placement(&frame(), ["torus centre", "torus axis", "torus u_ref"])?;
                let major = fmt_real(major_radius, "torus major radius")?;
                let minor = fmt_real(minor_radius, "torus minor radius")?;
                self.emit(&format!(
                    "TOROIDAL_SURFACE('', #{placement}, {major}, {minor})"
                ))
            }
            // `b_spline_surface_with_knots` (M6-3, walk row 12): the
            // described NURBS surface exports natively, mirroring the
            // curve writer arm for arm — the non-rational simple
            // entity when every weight is exactly 1.0, otherwise the
            // `RATIONAL_B_SPLINE_SURFACE` complex instance.
            Surface::Nurbs(ref payload) => self.b_spline_surface(payload)?,
            // `surface_of_linear_extrusion`: S(u, v) = C(u) + v·V, here the
            // section ellipse at the frame's origin and the unit axis —
            // the kernel's formula field for field, its normal `C′ × V`
            // the chart's own, away from the axis.
            Surface::EllipticCylinder { section, .. } => {
                let stated = frame();
                let placement = self.axis2_placement(
                    &stated,
                    [
                        "elliptic cylinder origin",
                        "elliptic cylinder axis",
                        "elliptic cylinder u_ref",
                    ],
                )?;
                let a = fmt_real(section.semi_u(), "elliptic cylinder semi-axis along u_ref")?;
                let b = fmt_real(section.semi_v(), "elliptic cylinder semi-axis across u_ref")?;
                let swept = self.emit(&format!("ELLIPSE('', #{placement}, {a}, {b})"));
                let along = self.direction(stated.axis_unit(), "elliptic cylinder axis")?;
                let vector = self.emit(&format!("VECTOR('', #{along}, 1.0)"));
                self.emit(&format!(
                    "SURFACE_OF_LINEAR_EXTRUSION('', #{swept}, #{vector})"
                ))
            }
            // A screw's wall has no STEP entity, as a spiric has none:
            // AP214 sweeps along a line and about an axis and by no
            // screw. So its fit is written, at the bound that its
            // certificate proves and the FILE states, and only where
            // that is within the file's own uncertainty. An offset
            // refuses TYPED: AP214 has OFFSET_SURFACE for it, so a
            // B-spline in its place would drop a surface that the format
            // can say.
            Surface::Approx(ref wall) => {
                let Some(bound) = self.screw_strays(surface_key, wall) else {
                    return Err(StepExportError::UnsupportedSurface {
                        face: face_key,
                        kind: surface.kind().name(),
                    });
                };
                if bound > self.eps || bound.is_nan() {
                    return Err(StepExportError::UnsupportedSurface {
                        face: face_key,
                        kind: "a screw's wall whose fit is further from it than the file's \
                               uncertainty",
                    });
                }
                self.screw_bound = Some(self.screw_bound.map_or(bound, |worst| worst.max(bound)));
                self.b_spline_surface(wall.fit())?
            }
            // AP214's twin is `DEGENERATE_TOROIDAL_SURFACE`, whose
            // printer is not written yet.
            Surface::Spindle { .. } => {
                return Err(StepExportError::UnsupportedSurface {
                    face: face_key,
                    kind: surface.kind().name(),
                });
            }
        };
        self.shared.surfaces.insert(surface_key, surface_id);
        let mut bounds = Vec::with_capacity(1 + rings.len());
        bounds.push(self.face_bound(outer, true, reversed)?);
        for ring in rings {
            bounds.push(self.face_bound(ring, false, reversed)?);
        }
        Ok(self.emit(&format!(
            "ADVANCED_FACE('', ({}), #{surface_id}, {same_sense})",
            refs(&bounds)
        )))
    }

    /// How far a screw's wall is from its fit, in metres: the bound of its
    /// slot's certificate where that was derived on this very wall, and of
    /// one derived here where a door moved it since. `None` on an offset.
    fn screw_strays(&self, slot: topo::SurfaceKey, wall: &geom::ApproxSurface<f64>) -> Option<f64> {
        let slot = self.body.surface_slot(slot)?;
        let read = slot.screw()?;
        let held = slot.screw_certificate().filter(|_| read.at.is_some());
        match held {
            Some(certificate) => Some(certificate.hull_sup),
            None => {
                geom_brep::certify_screw(wall.description(), wall.fit(), wall.window(), self.tol)
                    .map_or(Some(f64::INFINITY), |c| Some(c.hull_sup))
            }
        }
    }

    /// `CLOSED_SHELL` over the shell's faces (stored order), each face
    /// `reversed` or as stored ([`Self::advanced_face`]).
    fn closed_shell(
        &mut self,
        shell_key: ShellKey,
        reversed: bool,
    ) -> Result<u64, StepExportError> {
        // Never empty, as `closed_shell`'s face set (1..*) asks: tier 1
        // refuses a shell with no faces.
        let shell = held(
            self.body.get_shell(shell_key),
            format_args!("shell {shell_key:?}"),
        );
        let face_keys = shell.faces.clone();
        let mut faces = Vec::with_capacity(face_keys.len());
        for face_key in face_keys {
            faces.push(self.advanced_face(face_key, reversed)?);
        }
        Ok(self.emit(&format!("CLOSED_SHELL('', ({}))", refs(&faces))))
    }

    /// One solid per kernel solid (crate docs, "Solids, shells, and
    /// voids"): a one-shell solid is a `MANIFOLD_SOLID_BREP`, and a
    /// solid with cavities a `BREP_WITH_VOIDS` over its `Outer` shell
    /// and, per `Void`, an `ORIENTED_CLOSED_SHELL(.F.)` over the void's
    /// shell written reversed. Every multi-shell solid's roles are read
    /// ([`shell_roles`]) before anything is emitted.
    fn solid_breps(&mut self, name: &str, tol: Tol) -> Result<Vec<u64>, StepExportError> {
        let solids = self
            .body
            .solids()
            .map(|(_, solid)| match solid.shells[..] {
                [outer] => Ok((outer, Vec::new())),
                _ => shell_roles(self.body, &solid.shells, tol),
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut breps = Vec::with_capacity(solids.len());
        for (outer, voids) in solids {
            let cs = self.closed_shell(outer, false)?;
            if voids.is_empty() {
                breps.push(self.emit(&format!("MANIFOLD_SOLID_BREP({name}, #{cs})")));
                continue;
            }
            let mut oriented = Vec::with_capacity(voids.len());
            for void in voids {
                let void_cs = self.closed_shell(void, true)?;
                oriented.push(self.emit(&format!("ORIENTED_CLOSED_SHELL('', *, #{void_cs}, .F.)")));
            }
            breps.push(self.emit(&format!(
                "BREP_WITH_VOIDS({name}, #{cs}, ({}))",
                refs(&oriented)
            )));
        }
        Ok(breps)
    }
}

/// A multi-shell solid's `shells` by role, read through
/// `topo::classify_shells_of`: its one `Outer` and its `Void`s in stored
/// order, or the door's own refusal.
fn shell_roles(
    at_rest: &AtRestBody<f64>,
    shells: &[ShellKey],
    tol: Tol,
) -> Result<(ShellKey, Vec<ShellKey>), StepExportError> {
    let rows = classify_shells_of(at_rest, shells, tol).map_err(|source| {
        StepExportError::ShellUnclassified {
            source: Box::new(source),
        }
    })?;
    let role = |shell: ShellKey| {
        rows.iter()
            .find(|row| row.shell == shell)
            .unwrap_or_else(|| {
                unreachable!(
                    "classify_shells_of returned no row for shell {shell:?} of the body's \
                     own solid: the door classifies every named shell the body holds"
                )
            })
            .role
    };
    let (outers, voids): (Vec<ShellKey>, Vec<ShellKey>) = shells
        .iter()
        .partition(|&&shell| role(shell) == ShellRole::Outer);
    let [outer] = outers[..] else {
        unreachable!(
            "a multi-shell solid at rest classified {} outer shells: check 10 admits \
             exactly one (two refuse as SolidOuterShells, and with none every void \
             stands at the wrong winding)",
            outers.len()
        )
    };
    Ok((outer, voids))
}

/// Serializes the whole document (the public entry point's engine).
pub(crate) fn write_document(
    body: &AtRestBody<f64>,
    options: &StepOptions,
    tol: Tol,
) -> Result<String, StepExportError> {
    let name = quoted(&options.product_name, "product name")?;
    // **The uncertainty is decided ONCE, before any geometry.** It is
    // the budget the spiric lane's node schedule spends, so a writer
    // that validated it after the geometry pass answered two different
    // refusals for one bad option — `InvalidUncertainty` on an
    // ordinary body and "export tolerance not met" on a body with a
    // spiric edge, which is one derivation spelled twice and
    // disagreeing with itself.
    let eps = match options.uncertainty_m {
        Some(value) => {
            if !(value.is_finite() && value > 0.0) {
                return Err(StepExportError::InvalidUncertainty { value });
            }
            value
        }
        None => tol.eps(),
    };
    let mut w = Writer::new(body, eps, tol);

    // Geometry + topology.
    let breps = w.solid_breps(&name, tol)?;
    if breps.is_empty() {
        return Err(StepExportError::NothingToExport);
    }

    // World placement (the representation's own axis system — identity).
    let world_origin = w.cartesian_point(Point3::origin(), "world origin")?;
    let world_z = w.direction(UnitVec3::exact_z(), "world z")?;
    let world_x = w.direction(UnitVec3::exact_x(), "world x")?;
    let world_axis = w.emit(&format!(
        "AXIS2_PLACEMENT_3D('', #{world_origin}, #{world_z}, #{world_x})"
    ));

    // Units: unprefixed SI metres/radians/steradians (kernel-internal
    // geometry is metres, D6/D4 ¶4). Complex-instance components in
    // alphabetical order as Part 21 requires.
    let lu = w.emit("( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT($, .METRE.) )");
    let au = w.emit("( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($, .RADIAN.) )");
    let su = w.emit("( NAMED_UNIT(*) SI_UNIT($, .STERADIAN.) SOLID_ANGLE_UNIT() )");

    // Uncertainty: the run's ambient ε (or the explicit override),
    // decided above and wrapped in the LENGTH_MEASURE select as the
    // schema requires.
    let eps_str = fmt_real(eps, "uncertainty")?;
    let unc = w.emit(&format!(
        "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE({eps_str}), #{lu}, \
         'distance_accuracy_value', '')"
    ));
    let ctx = w.emit(&format!(
        "( GEOMETRIC_REPRESENTATION_CONTEXT(3) \
         GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{unc})) \
         GLOBAL_UNIT_ASSIGNED_CONTEXT((#{lu}, #{au}, #{su})) \
         REPRESENTATION_CONTEXT('Context #1', '3D') )"
    ));

    // The advanced-B-rep representation and the AP214 product chain.
    let mut items = vec![world_axis];
    items.extend_from_slice(&breps);
    let absr = w.emit(&format!(
        "ADVANCED_BREP_SHAPE_REPRESENTATION('', ({}), #{ctx})",
        refs(&items)
    ));
    let app = w.emit("APPLICATION_CONTEXT('core data for automotive mechanical design processes')");
    w.emit(&format!(
        "APPLICATION_PROTOCOL_DEFINITION('international standard', 'automotive_design', \
         2000, #{app})"
    ));
    let pctx = w.emit(&format!("PRODUCT_CONTEXT('', #{app}, 'mechanical')"));
    let prod = w.emit(&format!("PRODUCT({name}, {name}, '', (#{pctx}))"));
    let pdf = w.emit(&format!("PRODUCT_DEFINITION_FORMATION('', '', #{prod})"));
    let pdc = w.emit(&format!(
        "PRODUCT_DEFINITION_CONTEXT('part definition', #{app}, 'design')"
    ));
    let pd = w.emit(&format!("PRODUCT_DEFINITION('design', '', #{pdf}, #{pdc})"));
    let pds = w.emit(&format!("PRODUCT_DEFINITION_SHAPE('', '', #{pd})"));
    w.emit(&format!("SHAPE_DEFINITION_REPRESENTATION(#{pds}, #{absr})"));
    w.emit(&format!(
        "PRODUCT_RELATED_PRODUCT_CATEGORY('part', $, (#{prod}))"
    ));

    // Header (fixed template — FILE_SCHEMA names the AP the data
    // section actually instantiates: AP214 ed. 2).
    let file_name = quoted(
        &format!("{}.step", options.product_name),
        "product name (file name)",
    )?;
    let timestamp = quoted(&options.timestamp, "timestamp")?;
    let author = quoted(&options.author, "author")?;
    let organization = quoted(&options.organization, "organization")?;
    let originating = quoted(&options.originating_system, "originating system")?;
    // The file states its own approximation budget. Every other
    // printer emits an exact native entity, so a sentence appears
    // exactly when a spiric or a screw's wall was written and names the
    // WORST bound over the file's own — one number of each kind that a
    // reader can hold the whole document to.
    let notes: Vec<String> = [
        ("spiric edges", w.spiric_bound),
        ("screw walls", w.screw_bound),
    ]
    .into_iter()
    .filter_map(|(what, bound)| Some(format!("{what} approximated to {:e} m", bound?)))
    .map(|note| quoted(&note, "approximation note"))
    .collect::<Result<_, _>>()?;
    let description = if notes.is_empty() {
        String::from("''")
    } else {
        notes.join(", ")
    };
    Ok(format!(
        "ISO-10303-21;\n\
         HEADER;\n\
         FILE_DESCRIPTION(({description}), '2;1');\n\
         FILE_NAME({file_name}, {timestamp}, ({author}), ({organization}), \
         'step-export', {originating}, '');\n\
         FILE_SCHEMA(('AUTOMOTIVE_DESIGN {{ 1 0 10303 214 1 1 1 1 }}'));\n\
         ENDSEC;\n\
         DATA;\n\
         {}\
         ENDSEC;\n\
         END-ISO-10303-21;\n",
        w.data
    ))
}

#[cfg(test)]
mod tests {
    //! Record-level pins for the `B_SPLINE_CURVE_WITH_KNOTS` arm.
    //!
    //! These are unit tests rather than acceptance rows because **no
    //! body at rest carries a `Curve3::Nurbs` carrier**: the kernel's
    //! only mint site for one is an SSI rung-3 branch, and no public
    //! constructor reaches it in this build (the repo's single
    //! certified rung-3 edge is a hand-built scaffold in `topo`'s own
    //! suite). The arm exists because
    //! the entity is part of the curved subset the plan names and
    //! because the alternative — refusing a carrier the schema can
    //! carry exactly — would be a worse frontier than an untravelled
    //! code path. Pinning the exact record text is what keeps that path
    //! honest until a body arrives to walk it.

    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use geom::NurbsCurve3;
    use geom_core::Point3;
    use geom_core::spline::KnotVector;

    use super::*;

    /// The empty body, finished: a writer over it holds nothing, and the
    /// records under test come from the carriers handed to it.
    fn empty() -> AtRestBody<f64> {
        topo::test_support::finished(
            "the empty body",
            topo::Body::<f64>::new(),
            geom_core::Tol::witness(),
        )
    }

    /// Emits one NURBS carrier into a fresh writer and returns the
    /// final record (the entity under test; the control points are the
    /// records before it).
    fn emitted(curve: &NurbsCurve3<f64>) -> String {
        let body = empty();
        let mut w = Writer::new(
            &body,
            geom_core::Tol::witness().eps(),
            geom_core::Tol::witness(),
        );
        w.b_spline_curve(curve.knots_f64_interim(), curve.control(), curve.weights())
            .expect("a validated curve prints");
        w.data
            .lines()
            .next_back()
            .expect("at least one record")
            .to_owned()
    }

    /// A **non-rational** curve takes the simple entity: unit weights
    /// are recognized exactly (weights are f64 structure, C6 — the
    /// decision is `== 1.0`, not a tolerance), so no
    /// `RATIONAL_B_SPLINE_CURVE` composition appears.
    #[test]
    fn unit_weights_emit_the_simple_entity() {
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        let control = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, 2.0, 0.0),
            Point3::new(3.0, 2.0, 0.0),
            Point3::new(4.0, 0.0, 0.0),
        ];
        let curve = NurbsCurve3::new(knots, control, vec![1.0; 4]).unwrap();
        assert_eq!(
            emitted(&curve),
            "#5 = B_SPLINE_CURVE_WITH_KNOTS('', 3, (#1, #2, #3, #4), .UNSPECIFIED., \
             .U., .U., (4, 4), (0.0, 1.0), .UNSPECIFIED.);"
        );
    }

    /// A **rational** curve takes the complex instance, components in
    /// alphabetical order (`BOUNDED_CURVE` before `B_SPLINE_CURVE`:
    /// Part 21 orders by the entity NAME, and `O` < `_` in ASCII).
    /// The payload here is the exact quarter circle of NURBS Book
    /// Eq. 7.33 — `w₁ = cos θ` — which is also the concrete answer to
    /// "why do conics not go this way": the same arc is one `CIRCLE`
    /// record with five reals.
    #[test]
    fn mixed_weights_emit_the_rational_complex_instance() {
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let control = vec![
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(1.0, 1.0, 0.0),
            Point3::new(0.0, 1.0, 0.0),
        ];
        let w1 = core::f64::consts::FRAC_1_SQRT_2;
        let curve = NurbsCurve3::new(knots, control, vec![1.0, w1, 1.0]).unwrap();
        assert_eq!(
            emitted(&curve),
            "#4 = ( BOUNDED_CURVE() B_SPLINE_CURVE(2, (#1, #2, #3), .UNSPECIFIED., .U., .U.) \
             B_SPLINE_CURVE_WITH_KNOTS((3, 3), (0.0, 1.0), .UNSPECIFIED.) CURVE() \
             GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_CURVE((1.0, \
             0.7071067811865476, 1.0)) REPRESENTATION_ITEM('') );"
        );
    }

    /// Interior knots run-length-encode by exact equality, ends come
    /// out clamped at multiplicity `degree + 1`, and the pair
    /// reconstructs the flat vector the kernel stores.
    #[test]
    fn interior_knot_multiplicities_encode_exactly() {
        let flat = vec![0.0, 0.0, 0.0, 0.25, 0.5, 0.5, 1.0, 1.0, 1.0];
        let knots = KnotVector::clamped(flat.clone(), 2).unwrap();
        let (mults, values) = run_length_knots(&knots, "test").unwrap();
        assert_eq!(mults, "3, 1, 2, 3");
        assert_eq!(values, "0.0, 0.25, 0.5, 1.0");
        // Round trip: multiplicities × values rebuild the flat vector.
        let rebuilt: Vec<f64> = mults
            .split(", ")
            .zip(values.split(", "))
            .flat_map(|(m, v)| {
                let v: f64 = v.parse().unwrap();
                std::iter::repeat_n(v, m.parse().unwrap())
            })
            .collect();
        assert_eq!(rebuilt, flat);
    }

    /// **A cone is written where it is held**: its radius beside the
    /// placement's point, and `0.0` at the apex.
    #[test]
    fn a_cone_is_written_with_its_radius_at_the_point_it_is_held_at() {
        use geom_core::Vec3;
        let tol = geom_core::Tol::witness();
        let frame = geom::Frame::new(Point3::new(1.0, 2.0, 3.0), Vec3::unit_z(), Vec3::unit_x());
        let slope = geom::ConeSlope::fixture(0.5);
        let radius = geom::Radius::fixture(0.25, tol);
        let body = empty();
        for (cone, r) in [
            (geom::Cone::at_circle(frame, radius, slope), "0.25"),
            (geom::Cone::at_apex(frame, slope), "0.0"),
        ] {
            let mut w = Writer::new(&body, tol.eps(), tol);
            w.conical_surface(&cone).expect("a cone prints");
            assert!(w.data.contains("CARTESIAN_POINT('', (1.0, 2.0, 3.0))"));
            let record = w.data.lines().next_back().expect("a record");
            assert!(
                record.contains(&format!("CONICAL_SURFACE('', #4, {r}, ")),
                "{}",
                w.data
            );
        }
    }

    /// **The `Surface::Nurbs` arms emit.** This row pins the surface
    /// records at byte level exactly as the curve rows above pin theirs — both arms, the non-rational simple
    /// entity and the RATIONAL complex instance, even though the first
    /// corpus body is non-rational: cheap, and it keeps the arm from
    /// being dead code.
    #[test]
    fn the_nurbs_surface_arms_emit() {
        let patch = geom::NurbsSurface::new(
            KnotVector::unit_segment(core::num::NonZeroUsize::MIN),
            KnotVector::unit_segment(core::num::NonZeroUsize::MIN),
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(0.0, 1.0, 0.0),
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, 1.0, 0.25),
            ],
            vec![1.0; 4],
        )
        .expect("a validated bilinear patch");
        // Record pins, both arms (the curve pins' idiom).
        let body = empty();
        let mut w = Writer::new(
            &body,
            geom_core::Tol::witness().eps(),
            geom_core::Tol::witness(),
        );
        w.b_spline_surface(&patch).expect("non-rational arm emits");
        assert!(
            w.data.contains(
                "B_SPLINE_SURFACE_WITH_KNOTS('', 1, 1, ((#1, #2), (#3, #4)), .UNSPECIFIED., \
                 .U., .U., .U., (2, 2), (2, 2), (0.0, 1.0), (0.0, 1.0), .UNSPECIFIED.)"
            ),
            "non-rational record: {}",
            w.data
        );

        let rational = geom::NurbsSurface::new(
            KnotVector::unit_segment(core::num::NonZeroUsize::MIN),
            KnotVector::unit_segment(core::num::NonZeroUsize::MIN),
            patch.control().to_vec(),
            vec![1.0, 2.0, 1.0, 1.0],
        )
        .expect("a rational patch");
        let mut w = Writer::new(
            &body,
            geom_core::Tol::witness().eps(),
            geom_core::Tol::witness(),
        );
        w.b_spline_surface(&rational).expect("rational arm emits");
        assert!(
            w.data.contains(
                "( B_SPLINE_SURFACE(1, 1, ((#1, #2), (#3, #4)), .UNSPECIFIED., .U., .U., .U.) \
                 B_SPLINE_SURFACE_WITH_KNOTS((2, 2), (2, 2), (0.0, 1.0), (0.0, 1.0), \
                 .UNSPECIFIED.) BOUNDED_SURFACE() GEOMETRIC_REPRESENTATION_ITEM() \
                 RATIONAL_B_SPLINE_SURFACE(((1.0, 2.0), (1.0, 1.0))) \
                 REPRESENTATION_ITEM('') SURFACE() )"
            ),
            "rational record: {}",
            w.data
        );
    }
}
