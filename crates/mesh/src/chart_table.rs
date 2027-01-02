//! **One row per chart**: what the mesh knows about the chart a face
//! that is not a plane is meshed on. A row is built once per face
//! ([`ChartRow::of`]), and the chart lane and the chord pass read it.
//! The table states once:
//!
//! - its **steps** for a deviation target ([`ChartRow::steps`]): on each
//!   chart axis, the step the chart's cell bound needs, `+∞` along a
//!   ruling (a cylinder's or a cone's `v`), where no cell bound reads the
//!   extent. The chord pass's one rule (`chords::tighten`) holds every
//!   boundary chord to one step;
//! - on an analytic chart, the **lattice** the chart lane lays from those
//!   steps: the rows it lays over a face's `v` window
//!   ([`AnalyticRow::lattice_rows`]: that step's; on the cone every
//!   `ρ_max` times the columns' counted width, square in 3-D at the face's
//!   widest radius and graded to the row's own radius; none on the
//!   cylinder), with
//!   **the floor of one row** on a strip the lane says lies on one
//!   meridian, and the plane its triangulation runs in: the chart in its
//!   **metric** ([`AnalyticRow::trimmed_metric`]), or on the cone its
//!   **development** ([`AnalyticRow::development`]);
//! - the per-triangle **certificate** ([`ChartRow::cert`], `crate::cert`
//!   and the spline cell table), with the magnitude it rounds at;
//! - on an analytic chart, its **singular points** and the rows they are
//!   ([`AnalyticRow::singular_points`], below), and its **fold read**
//!   ([`AnalyticRow::folded`]).
//!
//! Two facts about a face's polygon are the lane's, read off the trim
//! polygon, and not the table's: whether its boundary lies on one
//! meridian (`trimmed::on_one_meridian`, the floor's flag), and **the
//! pole guard** on the lattice's columns, no vertex at two chart places
//! with exactly one column between them, cured by the least column count
//! that clears it (`trimmed::repeat_columns`, which states the argument).
//!
//! A row carries the face's own window where a chart's steps read one: a
//! cone's largest radius, a sphere's latitude nearest the equator, and a
//! spheroid's latitudes nearest and farthest from it ([`ChartRow::of`]).
//! The torus's steps read no window (`sizing::torus_grid_steps` says
//! why), and the cylinder's and the spline's need none.
//!
//! # Singular points and the rows they are
//!
//! A chart's singular point is one point `S(u, v_s)` for every `u`: a
//! sphere's and a spheroid's poles at `v = ±π/2`, a cone's apex at the `v` it stands from the circle the cone is
//! held at (`geom::Cone::apex_v`), a spindle
//! sheet's apexes at `v = ±v*` (a horn's one cusp, at both copies). The
//! row reads them from `topo::chart::Chart::poles`, their one home
//! beneath which is `geom_brep::chart_singularity`, and adds what is the
//! mesh's: where the row sits in the chart's `v` domain ([`RowEnd`]). A
//! cylinder and a torus have none. A spline chart's are its collapsed
//! sides, which the row does not carry: the chart lane reads them from
//! the home (`trimmed::CollapsedSides`).
//!
//! Whether a loop vertex IS a singular point is a fact about the body,
//! decided once, where the kernel decides it:
//! `geom_brep::chart_singularity::vertex_at_singular_point`, their 3-D
//! distance against the run's band ([`AnalyticRow::is_singular`]). It is
//! the decision the loop's lift takes when it turns the face there
//! (`topo::pcurves`' `singular_at`), so the chart lane reads the lift's
//! own structure and no threshold of its own, in a quantity that moves
//! with neither scale nor pose. The chart lane's rule at such a vertex
//! is `trimmed::singular_row_shape`'s.

use geom::Surface;
use geom_core::Indeterminate;
use geom_core::predicate::Band;
use geom_core::{Point3, Vec3};
use topo::{Body, FaceKey};

use crate::cert;
use crate::nurbs_cert::{
    FaceBounds, Lean, NurbsCellGrid, RowSteps, face_cells, lattice_budget, lattice_metric,
};
use crate::sizing::{
    ceil_count, cone_grid_step, sagitta_step, sphere_grid_steps, spheroid_grid_steps,
    torus_grid_steps, turn_step,
};
use crate::types::TessellateError;
use geom_brep::ChartAxis;

/// What the mesh knows about one face's chart (module docs). The spline
/// row borrows the face's certified cell table from the chord pass's
/// memo ([`FaceBounds`]).
pub(crate) enum ChartRow<'a> {
    /// A cylinder of either kind, cone, sphere, spheroid, torus or spindle
    /// sheet.
    Analytic(AnalyticRow<'a>),
    /// A described NURBS face, or an approximating surface meshed on its
    /// fit: the certified cell table.
    Spline {
        grid: &'a NurbsCellGrid,
        /// The `v` of the collapsed row the face's development opens
        /// about, for a face that is a cone over its other side
        /// ([`Self::about`]).
        apex: Option<f64>,
    },
}

/// An analytic chart's row: its surface, the face's window on it, and
/// its singular points.
pub(crate) struct AnalyticRow<'a> {
    surface: &'a Surface<f64>,
    /// The surface's kind and data, with the face's window where the
    /// chart's steps read one.
    kind: Analytic,
    singular: Vec<SingularPoint>,
}

/// The analytic charts, each with what its steps and certificate read.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Analytic {
    /// A cylinder: `v` axial metres, ruled in `v`.
    Cylinder { radius: f64 },
    /// An elliptic cylinder: `u` the eccentric anomaly, `v` axial metres,
    /// ruled in `v`, with its section's longer semi-axis.
    EllipticCylinder { greatest: f64 },
    /// A cone: `v` slant metres from the circle it is held at, ruled in
    /// `v`, with the face's largest radius.
    Cone { cone: geom::Cone<f64>, rho_max: f64 },
    /// A sphere: `v` latitude, with the cosine of the face's latitude
    /// nearest the equator.
    Sphere { radius: f64, widest: f64 },
    /// A spheroid: `v` the parametric latitude, with the cosines of the
    /// face's widest and narrowest latitudes.
    Spheroid {
        radii: geom::SpheroidRadii<f64>,
        latitudes: (f64, f64),
    },
    /// A ring torus: `v` the minor angle.
    Torus { major: f64, minor: f64 },
    /// A spindle sheet: the torus's chart with a signed major radius.
    Spindle { major: f64, minor: f64 },
}

/// Where a singular point's row sits in the chart's `v` domain: at its
/// top end, its bottom end, or inside it (a cone's apex, between its two
/// nappes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RowEnd {
    Top,
    Bottom,
    Inside,
}

/// **Where a chart's slant lengths are measured from**: the `v` of a
/// cone's apex, or of the collapsed row a spline face is a cone about. A
/// cone's `v` runs from the circle it is held at, and what reads a
/// length from the apex (a triangle's certificate, the rows' spacing, the
/// development) takes it from here.
///
/// On a cone it is [`geom::Cone::slant_from_apex`], which says how good
/// the difference is. A row laid back at `v` stands a rounding of the
/// apex's `v` off, along its ruling.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Apex {
    /// The apex's `v`.
    pub v: f64,
}

impl Apex {
    /// `cone`'s apex.
    fn of(cone: &geom::Cone<f64>) -> Self {
        Self { v: cone.apex_v() }
    }

    /// The signed slant from the apex at chart `v`.
    pub(crate) fn slant(self, v: f64) -> f64 {
        v - self.v
    }

    /// The chart `v` at the signed slant `w`, [`Self::slant`] undone.
    pub(crate) fn at_slant(self, w: f64) -> f64 {
        self.v + w
    }
}

/// One singular point of a chart (module docs).
#[derive(Clone, Copy, Debug)]
pub(crate) struct SingularPoint {
    /// The point in model space.
    pub point: Point3<f64>,
    /// The row's `v`.
    pub v: f64,
    /// Where the row sits in the chart's `v` domain.
    pub end: RowEnd,
}

impl SingularPoint {
    /// Whether chart `v` lies past this row's end of the domain by more
    /// than the rounding of the chart's own evaluation there, `4ε`
    /// relative to the row's angle: a point no image the lane reads can
    /// reach but through the row. A row inside the domain has no past.
    /// Read on a sphere's and a spindle sheet's `v`, angles both.
    pub(crate) fn passed_by(self, v: f64) -> bool {
        // bare-rounding: pose — a pose read at rounding's zero, owed a decision at the band.
        let reach = self.v.abs() * (1.0 + 4.0 * f64::EPSILON);
        match self.end {
            RowEnd::Top => v > reach,
            RowEnd::Bottom => v < -reach,
            RowEnd::Inside => false,
        }
    }
}

impl<'a> ChartRow<'a> {
    /// The row of face `fk`, on `surface`: an analytic chart's
    /// ([`AnalyticRow::of`]), or a spline face's cell table from `bounds`,
    /// which the chord pass has filled.
    ///
    /// # Errors
    ///
    /// [`TessellateError::MissingEntity`] for a plane,
    /// which has no chart row, and for a spline face whose cell table the
    /// chord pass did not leave; the window readers' errors.
    pub(crate) fn of(
        body: &Body<f64>,
        fk: FaceKey,
        surface: &'a Surface<f64>,
        bounds: &'a FaceBounds,
    ) -> Result<Self, TessellateError> {
        match *surface {
            Surface::Nurbs(_) | Surface::Approx(_) => Ok(Self::Spline {
                grid: face_cells(bounds, fk)?,
                apex: None,
            }),
            Surface::Plane { .. }
            | Surface::Cylinder { .. }
            | Surface::Cone(_)
            | Surface::Sphere { .. }
            | Surface::EllipticCylinder { .. }
            | Surface::Spheroid { .. }
            | Surface::Torus { .. }
            | Surface::Spindle { .. } => Ok(Self::Analytic(AnalyticRow::of(body, fk, surface)?)),
        }
    }

    /// The steps `(h_u, h_v)` the chart's cell bound needs at deviation
    /// `target` (module docs): `+∞` along a ruling; uncapped, so a reader
    /// stepping a periodic coordinate caps them itself (why the chord pass
    /// does not is at [`torus_grid_steps`]). A spline face's are the least
    /// over its rows of cells ([`NurbsCellGrid::row_steps`]) at the lane's
    /// lattice budget ([`lattice_budget`]); its lattice is laid band by band.
    pub(crate) fn steps(&self, target: f64) -> (f64, f64) {
        match self {
            Self::Analytic(row) => row.steps(target),
            Self::Spline { grid, apex } => RowSteps::least(
                &grid.row_steps(lattice_budget(target), *apex),
                (f64::NEG_INFINITY, f64::INFINITY),
            ),
        }
    }

    /// The certificate of one triangle, with its 3-D corners `tri`, its
    /// chart corners `uv` and which corners are a singular point: the one
    /// that holds for the plane the face is triangulated in.
    pub(crate) fn cert(
        &self,
        tri: [Point3<f64>; 3],
        uv: [[f64; 2]; 3],
        singular: [bool; 3],
    ) -> f64 {
        match self {
            Self::Analytic(row) => row.cert(tri, uv, singular),
            // The cell(s) covering the triangle's chart box, possibly
            // several on either axis (`NurbsCellGrid::cert` argues the
            // straddling and half-open boundary cases).
            Self::Spline { grid, apex: None } => grid.cert(uv),
            // In the development a triangle is no chart box's.
            Self::Spline {
                grid,
                apex: Some(apex),
            } => grid.cert_about(uv, *apex),
        }
    }

    /// The chart the face is laid on: a spline face's cells'
    /// ([`NurbsCellGrid::lean`]), and an analytic face's surface's own.
    pub(crate) fn lean(&self) -> Lean {
        match self {
            Self::Spline { grid, .. } => grid.lean(),
            Self::Analytic(_) => Lean::default(),
        }
    }

    /// The point of `surface`, the row's, at `(u, v)` of the chart the face
    /// is laid on.
    pub(crate) fn point(&self, surface: &Surface<f64>, uv: (f64, f64)) -> Point3<f64> {
        let (u, v) = self.lean().own(uv);
        surface.eval(u, v)
    }

    /// The row of a spline face whose development opens about the
    /// collapsed row at `apex`, `None` where it has none. An analytic
    /// row's apex is its chart's own.
    pub(crate) fn about(self, apex: Option<f64>) -> Self {
        match self {
            Self::Spline { grid, .. } => Self::Spline { grid, apex },
            analytic @ Self::Analytic(_) => analytic,
        }
    }

    /// The `v` of the collapsed row a spline face's development opens
    /// about ([`Self::about`]).
    pub(crate) fn spline_apex(&self) -> Option<f64> {
        match self {
            Self::Spline { apex, .. } => *apex,
            Self::Analytic(_) => None,
        }
    }
}

impl<'a> AnalyticRow<'a> {
    /// The row of face `fk` on the analytic `surface`, reading its window
    /// from its outer loop ([`crate::sizing::cone_face_rho_max`],
    /// [`crate::sizing::sphere_face_widest_cos`],
    /// [`crate::sizing::spheroid_face_latitudes`]) and its singular points
    /// from its chart.
    ///
    /// # Errors
    ///
    /// [`TessellateError::MissingEntity`] for a plane or a spline surface,
    /// which have no analytic row; the window readers' errors.
    pub(crate) fn of(
        body: &Body<f64>,
        fk: FaceKey,
        surface: &'a Surface<f64>,
    ) -> Result<Self, TessellateError> {
        let kind = match *surface {
            Surface::Cone(cone) => Analytic::Cone {
                cone,
                rho_max: crate::sizing::cone_face_rho_max(body, fk, &cone)?,
            },
            Surface::Sphere { radius, .. } => Analytic::Sphere {
                radius: radius.get(),
                widest: crate::sizing::sphere_face_widest_cos(body, fk, surface)?,
            },
            Surface::Spheroid { frame, radii } => Analytic::Spheroid {
                radii,
                latitudes: crate::sizing::spheroid_face_latitudes(body, fk, frame, radii)?,
            },
            _ => Self::with_no_window(surface)?,
        };
        Self::with_kind(surface, kind)
    }

    /// The kind of an analytic `surface` whose steps read no window.
    fn with_no_window(surface: &Surface<f64>) -> Result<Analytic, TessellateError> {
        match *surface {
            Surface::Cylinder { radius, .. } => Ok(Analytic::Cylinder {
                radius: radius.get(),
            }),
            Surface::EllipticCylinder { section, .. } => Ok(Analytic::EllipticCylinder {
                greatest: section.greatest(),
            }),
            Surface::Torus { ring, .. } => Ok(Analytic::Torus {
                major: ring.major_radius(),
                minor: ring.minor_radius(),
            }),
            Surface::Spindle { sheet, .. } => {
                let (major, minor) = sheet.radii();
                Ok(Analytic::Spindle { major, minor })
            }
            Surface::Cone(_) | Surface::Sphere { .. } | Surface::Spheroid { .. } => {
                Err(TessellateError::MissingEntity {
                    what: "the window of a cone, a sphere or a spheroid face",
                })
            }
            Surface::Plane { .. } | Surface::Nurbs(_) | Surface::Approx(_) => {
                Err(TessellateError::MissingEntity {
                    what: "an analytic chart row for a plane or a spline surface",
                })
            }
        }
    }

    /// A unit row's: [`Self::of`] with `window` handed in and not read off
    /// a face. It is a cone's largest radius and a sphere's or a spheroid's
    /// widest latitude cosine, a spheroid's running on to the pole.
    #[cfg(test)]
    pub(crate) fn new(surface: &'a Surface<f64>, window: f64) -> Result<Self, TessellateError> {
        let kind = match *surface {
            Surface::Cone(cone) => Analytic::Cone {
                cone,
                rho_max: window,
            },
            Surface::Sphere { radius, .. } => Analytic::Sphere {
                radius: radius.get(),
                widest: window,
            },
            Surface::Spheroid { radii, .. } => Analytic::Spheroid {
                radii,
                latitudes: (window, 0.0),
            },
            _ => Self::with_no_window(surface)?,
        };
        Self::with_kind(surface, kind)
    }

    /// The row of `surface`, of the `kind` that it is: its singular points
    /// from `topo::chart::Chart::poles`, each with where its row sits in
    /// the chart's `v` domain.
    fn with_kind(surface: &'a Surface<f64>, kind: Analytic) -> Result<Self, TessellateError> {
        let chart = topo::chart::Chart::of(surface).ok_or(TessellateError::MissingEntity {
            what: "an analytic surface's chart",
        })?;
        let singular = chart
            .poles()
            .into_iter()
            .map(|(point, v)| SingularPoint {
                point,
                v,
                // A cone's apex is between its nappes, wherever along them
                // `v` is measured from.
                end: if matches!(kind, Analytic::Cone { .. }) {
                    RowEnd::Inside
                } else if v > 0.0 {
                    RowEnd::Top
                } else if v < 0.0 {
                    RowEnd::Bottom
                } else {
                    RowEnd::Inside
                },
            })
            .collect();
        Ok(Self {
            surface,
            kind,
            singular,
        })
    }

    /// **The chart's kind, with what its steps and certificate read.**
    pub(crate) fn kind(&self) -> Analytic {
        self.kind
    }

    /// The steps the chart's cell bound needs at `target` ([`ChartRow::steps`]).
    pub(crate) fn steps(&self, target: f64) -> (f64, f64) {
        match self.kind() {
            // The elliptic wall's sag over a step of its anomaly is at most
            // the longer semi-axis's circle's ([`cert::cert_elliptic_cylinder`]).
            Analytic::Cylinder { radius } | Analytic::EllipticCylinder { greatest: radius } => {
                (sagitta_step(target, radius), f64::INFINITY)
            }
            Analytic::Cone { cone, rho_max } => {
                (cone_grid_step(target, cone.slope(), rho_max), f64::INFINITY)
            }
            Analytic::Sphere { radius, widest } => sphere_grid_steps(target, radius, widest),
            Analytic::Spheroid { radii, latitudes } => {
                spheroid_grid_steps(target, radii, latitudes)
            }
            Analytic::Torus { major, minor } | Analytic::Spindle { major, minor } => {
                torus_grid_steps(target, major, minor)
            }
        }
    }

    /// The widest piece of a window on chart axis `axis` at the step
    /// `step`: on an angle's axis no wider than the angular cap
    /// (`sizing::turn_step`), on a length's the step itself. Which axis is
    /// an angle is the surface's answer ([`Surface::angle_periods`], its
    /// one home).
    pub(crate) fn width(&self, axis: ChartAxis, step: f64) -> f64 {
        let angle = self
            .surface
            .angle_periods()
            .is_some_and(|(u, v)| match axis {
                ChartAxis::U => u.is_some(),
                ChartAxis::V => v.is_some(),
            });
        if angle { turn_step(step) } else { step }
    }

    /// The count of a window of `span` on chart axis `axis` at the step
    /// `step`: the ceiling over [`Self::width`].
    ///
    /// # Errors
    ///
    /// `sizing::ceil_count`'s.
    pub(crate) fn axis_count(
        &self,
        axis: ChartAxis,
        span: f64,
        step: f64,
    ) -> Result<usize, TessellateError> {
        ceil_count(span, self.width(axis, step))
    }

    /// **The interior rows of the chart lane's lattice over the face's
    /// `v` window `(v0, v1)`**, ascending, from `hu`, the width its
    /// columns are counted at ([`Self::width`] on `u`), and `hv`, the cell
    /// step ([`Self::steps`]). On a cone the row step is `ρ_max·hu`
    /// metres, square in 3-D at the face's largest radius at that width,
    /// and shapes the triangulation without moving a bound; it reads the
    /// width, not the step, which may be `+∞`. A cone's rows are laid
    /// only on a face the lane does not walk (`crate::ruled_walk`).
    ///
    /// **The cylinder, circular or elliptic: none.** Argued: every line `u = const` is straight
    /// on the surface, so a triangle's deviation is set by its span round
    /// the axis (`cert::cert_cylinder`), which a row does not shorten,
    /// while rows multiply the triangles. With no row there is no lattice
    /// node, the lane triangulates the face's boundary points, and nothing
    /// bounds a triangle's span but where those points lie: a triangle
    /// joining two boundary features across free wall can be wider than
    /// the target's column, its certificate refuses, and the lane's
    /// correction (`crate::correction`) puts a point on one of its sides
    /// and triangulates again; `mesh`'s
    /// `rowless_cylinders::two_holes_some_columns_apart_mesh_and_the_wider_gaps_by_the_correction`
    /// holds that. Measured, debug, against the rows this replaced: over
    /// the `mesh` suite (ε 10⁻⁹, 10⁻⁶ and 10⁻¹²) and `sweep`'s meshing
    /// modules (the default ε) no cylinder face newly refuses, and 1,751
    /// faces fall from 3.2 million triangles to 0.2 million; on notched
    /// and holed pipe walls a face takes 1.0 to 1.5 times the rectangle
    /// lane's triangles over the iso-rectangles it divides into, where the
    /// rows made 1.2 to 223 times.
    ///
    /// The sphere, the spheroid, the torus and the spindle sheet: uniform, `v1 − v0`
    /// counted at `hv` on its axis ([`Self::axis_count`]) gaps.
    ///
    /// **The cone: uniform in `√|w|`**, `w` the slant from the apex
    /// ([`Apex`]), in `⌈2·(√w₁ − √w₀)·√v_w/hv⌉`
    /// gaps, `v_w = hv/(hu·sin α)` the slant the row step was laid at (the
    /// face's widest). Two rows at roots `s` and `s + Δs` then stand
    /// `Δs·(2s + Δs) ≤ hv·√(v_m/v_w)` apart, `v_m` the slant midway
    /// between them in `s`: `hv` at the widest radius, shorter toward the
    /// apex, and at most twice the uniform count over a window. The
    /// chart lane then grades the gaps of a cone face whose span lets a
    /// triangle reach far round the axis (`trimmed::reach_graded`).
    ///
    /// *What is proved.* A chord of 3-D length `L` from radius `ρ₁` to a
    /// larger one, `Δu` round the axis, sags at most
    /// `cos α·L²/(4ρ₁·(1 + |cos(Δu/2)|))` (`cert::cone_chord_sag`, with
    /// `L² ≥ 4ρ₁ρ₂·sin²(Δu/2)`). At `L = hv·√(ρ₁/ρ_max)` that is
    /// `cos α·ρ_max·hu²/(4·(1 + |cos(Δu/2)|))`: the lattice's own sag at
    /// its widest radius, to second order in `hu`, for a chord along the
    /// surface (`Δu → 0`), and up to twice it for one half a turn round.
    ///
    /// *What is the rule's choice.* That gap, the length of the chord the
    /// target allows along the surface at the gap's own radius, is laid
    /// between rows. Nothing proves a triangle beside the boundary has no
    /// side longer than a gap, or none far round the axis: the rows shape
    /// the triangulation, and the certificate decides, adding a point
    /// where a triangle reads over δ (`crate::correction`). Rows
    /// uniform in `v` lay that
    /// gap at the widest radius alone; beside a small end the first row
    /// then stands many such chords from the boundary, the triangulation
    /// joins it to boundary points far round the axis, and a face ending
    /// near its apex holds triangles truly past δ.
    ///
    /// **No row within the radius every chord certifies at.** A chord
    /// with an end at radius `ρ` sags under `2·cos α·ρ`
    /// (`cert::cone_chord_sag`: `sin² ≤ 1`, and the other radius is under
    /// the sum), so where that is within the lattice's own sag at its
    /// widest radius, a row adds triangles and moves no bound.
    ///
    /// **The floor: one row on a strip whose boundary lies on one
    /// meridian** (`one_meridian`, the lane's `trimmed::on_one_meridian`:
    /// every boundary point at one end of the box in `u`, and the same
    /// points at both ends, so the box is one meridian seen at both ends
    /// of the chart). With no row every
    /// triangle of such a strip joins copies of one point, and the face
    /// has none; one row at the middle of the window puts the columns'
    /// nodes off that meridian, and one is all it takes: no margin
    /// (`[mesh.sizing]`).
    ///
    /// # Errors
    ///
    /// `sizing::ceil_count`'s, for a count past `sizing::MAX_COUNT`.
    pub(crate) fn lattice_rows(
        &self,
        (v0, v1): (f64, f64),
        (hu, hv): (f64, f64),
        one_meridian: bool,
    ) -> Result<Vec<f64>, TessellateError> {
        let rows = self.rows_at_steps((v0, v1), (hu, hv))?;
        Ok(if one_meridian && rows.is_empty() {
            vec![geom_core::mid_param(v0, v1)]
        } else {
            rows
        })
    }

    /// The rows [`Self::lattice_rows`] lays before its floor.
    fn rows_at_steps(
        &self,
        (v0, v1): (f64, f64),
        (hu, hv): (f64, f64),
    ) -> Result<Vec<f64>, TessellateError> {
        #[allow(clippy::cast_precision_loss)]
        let lerp = |a: f64, b: f64, j: usize, n: usize| a + (b - a) * (j as f64 / n as f64);
        match self.kind() {
            Analytic::Cone {
                cone,
                rho_max: lever,
            } => {
                let (slope, apex) = (cone.slope(), Apex::of(&cone));
                let hv = lever * hu;
                // `√|w|` signed: one formula for a window on either nappe
                // (a face lies on one, and its window may end at the apex).
                let root = |w: f64| w.signum() * w.abs().sqrt();
                let (s0, s1) = (root(apex.slant(v0)), root(apex.slant(v1)));
                let widest = hv / (hu * slope.sin());
                let n = ceil_count(2.0 * (s1 - s0) * widest.sqrt(), hv)?;
                // `2·cos α·ρ ≤ cos α·ρ_max·(1 − cos(hu/2))`, in slants.
                let certified = 0.5 * cert::cone_chord_sag(1.0, widest, widest, hu);
                Ok((1..n)
                    .map(|j| {
                        let s = lerp(s0, s1, j, n);
                        s * s.abs()
                    })
                    .filter(|w| w.abs() > certified)
                    .map(|w| apex.at_slant(w))
                    .collect())
            }
            Analytic::Cylinder { .. } | Analytic::EllipticCylinder { .. } => Ok(Vec::new()),
            Analytic::Sphere { .. }
            | Analytic::Spheroid { .. }
            | Analytic::Torus { .. }
            | Analytic::Spindle { .. } => {
                let n = self.axis_count(ChartAxis::V, v1 - v0, hv)?;
                Ok((1..n).map(|j| lerp(v0, v1, j, n)).collect())
            }
        }
    }

    /// **The lattice's own metric**: the lattice metric `k`
    /// (`nurbs_cert::lattice_metric`) of the realized cells of a uniform
    /// lattice of `nu × nv` cells over the chart box `(u0, u1) × (v0, v1)`,
    /// `(Δu/nu)/(Δv/nv)` to the nearest power of two, on every chart. A
    /// cone's lattice square in 3-D is a strip of aspect about `1/ρ_max` in
    /// the chart, a torus's is `√(r/(R + r))`, and a sphere's is within
    /// `2√2` of one (`sizing::sphere_grid_steps`). A cylinder lays no
    /// row, so the chart lane reads this
    /// at `nv = 1` and its aspect is the column step over the window's
    /// whole height ([`Self::trimmed_metric`] says what that plane is
    /// for).
    pub(crate) fn cell_metric(
        &self,
        (u0, u1): (f64, f64),
        (v0, v1): (f64, f64),
        (nu, nv): (usize, usize),
    ) -> f64 {
        #[allow(clippy::cast_precision_loss)]
        let aspect = ((u1 - u0) / nu as f64) / ((v1 - v0) / nv as f64);
        lattice_metric(std::iter::once(aspect))
    }

    /// **The metric the chart lane's triangulation runs in**: the
    /// lattice's own ([`Self::cell_metric`]) on every chart but the
    /// sphere, whose is the chart's own at the box's mid latitude,
    /// `(u·cos v, v)` to the nearest power of two: there a small face's
    /// boundary circle is near round, so a triangle on its points alone
    /// (an ear, or a side across several chord steps) usually has the
    /// face's interior points in its circumcircle and the CDT does not
    /// make it, which leaves the join fewer sides two faces both make
    /// (`crate::join`).
    ///
    /// **On a spheroid** the lattice's own is the plane its steps' lemma
    /// is read in: a triangle on the boundary's points stays within one
    /// cell while the lattice's aspect in the plane is under `2√2`
    /// (`sizing::sphere_grid_steps`), and in its own metric that aspect is
    /// within `√2` of one, whatever the steps are. A prolate face from the
    /// equator to a pole asks columns far wider than its rows.
    ///
    /// **On a cylinder** the lane lays no row ([`Self::lattice_rows`]), so
    /// it reads this at `nv = 1`: the aspect is the column step over the
    /// window's whole height, points enter the triangulation at `(u/k, v)`,
    /// a column the height of the window reads as a square cell, and a
    /// triangle across one column from rim to rim is as well shaped there
    /// as any — so the triangulation prefers strips joining the two rims a
    /// column at a time, which is the shape whose span round the axis the
    /// target bounds. `k` is rounded to a power of two, so the plane
    /// changes in steps of two as the window's height grows.
    ///
    /// **Measured against the two alternatives** (debug, the correction
    /// on, the fuzz seed pinned; `mesh`, `sweep`'s meshing modules, and
    /// 900 two-hole cells over gap 1.0 to 3.0 columns): the cylinder's own
    /// development, `k = 1/r`, which is an isometry, and the metric this
    /// lane read when it laid rows, whose rows were square in 3-D and
    /// whose `k` is therefore `1/r` too up to the rounding. They are one
    /// alternative, and both lose. The cells are `r = 1` at δ/r 10⁻¹, 10⁻²
    /// and 10⁻³ and `r = 10⁻³` and `10` at δ/r 10⁻², 180 each, and this
    /// plane meshes all 900 with 0 or 4 points inserted. Under either
    /// alternative the 180 at δ 10⁻³ refuse `CertificateExceeded` with the
    /// correction's budget spent (2.7·δ to 27.6·δ); the 540 at δ/r 10⁻²
    /// mesh with 47 to 177 points more, and the 180 at δ/r 10⁻¹ with 0 to
    /// 33 more; 16 `mesh` rows and 16 `sweep` rows are red. There a
    /// column is `1/r` of the window's height in the CDT's own
    /// coordinates, the face reads as a tall strip, and the triangulation
    /// prefers triangles spanning several columns — the shape whose span
    /// round the axis nothing bounds.
    pub(crate) fn trimmed_metric(
        &self,
        (u0, u1): (f64, f64),
        (v0, v1): (f64, f64),
        (nu, nv): (usize, usize),
    ) -> f64 {
        match self.kind() {
            Analytic::Sphere { .. } => lattice_metric(std::iter::once(
                1.0 / geom_core::Real::cos(geom::mid_param(v0, v1)),
            )),
            Analytic::Cylinder { .. }
            | Analytic::EllipticCylinder { .. }
            | Analytic::Cone { .. }
            | Analytic::Spheroid { .. }
            | Analytic::Torus { .. }
            | Analytic::Spindle { .. } => self.cell_metric((u0, u1), (v0, v1), (nu, nv)),
        }
    }

    /// The certificate of one triangle ([`ChartRow::cert`]).
    pub(crate) fn cert(
        &self,
        tri: [Point3<f64>; 3],
        uv: [[f64; 2]; 3],
        singular: [bool; 3],
    ) -> f64 {
        match *self.surface {
            Surface::Cylinder { frame, radius, .. } => {
                cert::cert_cylinder(frame.origin(), frame.axis(), radius.get(), tri)
            }
            Surface::EllipticCylinder { frame, section } => {
                cert::cert_elliptic_cylinder(&frame, section, tri)
            }
            Surface::Sphere { frame, radius, .. } => {
                cert::cert_sphere(frame.origin(), radius.get(), tri)
            }
            Surface::Spheroid { frame, radii } => cert::cert_spheroid(frame, radii, tri),
            Surface::Cone(cone) => {
                let apex = Apex::of(&cone);
                let slants = uv.map(|[u, v]| [u, apex.slant(v)]);
                cert::cert_cone(cone.slope(), slants, singular)
            }
            Surface::Torus { ring, .. } => {
                cert::cert_torus(ring.major_radius(), ring.minor_radius(), uv)
            }
            Surface::Spindle { sheet, .. } => {
                let (major_radius, minor_radius) = sheet.radii();
                cert::cert_spindle(major_radius, minor_radius, uv, singular)
            }
            Surface::Plane { .. } | Surface::Nurbs(_) | Surface::Approx(_) => {
                unreachable!("AnalyticRow::new holds a surface with an analytic row")
            }
        }
    }

    /// The chart's singular points (module docs), none for a cylinder of
    /// either kind or a
    /// torus.
    pub(crate) fn singular_points(&self) -> &[SingularPoint] {
        &self.singular
    }

    /// **Whether the point `p` is one of the chart's singular points**,
    /// decided where the kernel decides it
    /// (`geom_brep::chart_singularity::vertex_at_singular_point`, their
    /// 3-D distance at `band`): `true` where it decides zero to one,
    /// `false` where it decides every one clear.
    ///
    /// # Errors
    ///
    /// The escalation where no point decides zero and one is in the band:
    /// a vertex the lane cannot place on or off the singular point at
    /// this run's band. The lift was minted at the body's band and turns
    /// the face at a vertex it decided on, so reading an escalation as
    /// "off" would put the polygon's sides where the lift's are not;
    /// `trimmed`'s `singular_vertices` refuses the face typed instead
    /// (`SphereTrimCause::SingularUndecided`).
    pub(crate) fn is_singular(&self, p: Point3<f64>, band: Band) -> Result<bool, Indeterminate> {
        at_a_singular_point(self.singular.iter().map(|s| s.point), p, band)
    }

    /// Whether a triangle with `normal` and corners `tri` is folded
    /// against its face on this chart under `sense`
    /// ([`crate::validate::folded`]), `singular` marking the corners the
    /// lane decided are on a singular point: such a corner is not read
    /// where the chart has no normal at its singular points
    /// ([`Self::normal_at_singular_points`]).
    pub(crate) fn folded(
        &self,
        sense: geom_brep::FaceSense,
        normal: Vec3<f64>,
        tri: [Point3<f64>; 3],
        singular: [bool; 3],
    ) -> bool {
        let none = !self.normal_at_singular_points();
        let no_normal = singular.map(|s| s && none);
        crate::validate::folded(self.surface, sense, normal, tri, no_normal)
    }

    /// **Whether the surface has an outward normal at its chart's singular
    /// points**, one fact for every singular point of a chart: a sphere's
    /// and a spheroid's poles have one; a cone's apex and a spindle
    /// sheet's apexes, where the implicit form's gradient vanishes, do
    /// not. On a sphere and a spheroid the pole's normal moves no answer
    /// of [`Self::folded`]: a triangle with a corner at the pole is wound
    /// alike at all three.
    pub(crate) fn normal_at_singular_points(&self) -> bool {
        matches!(
            self.surface,
            Surface::Sphere { .. } | Surface::Spheroid { .. }
        )
    }

    /// **Whether the chart lane's arm on this chart chords its boundary
    /// to its lattice** (`chords::tighten`): whether the chord pass bounds
    /// a boundary edge's chart steps by the arm's steps ([`Self::steps`]),
    /// so its points fall no farther apart than the lattice's. Every arm's
    /// but the cylinder's, whose boundary is chorded at its target alone
    /// (`work/tesslane/the-trimmed-cylinder-arm-chords-its-boundary-to-no-lattice.md`).
    /// This is not [`Self::lattice_rows`]' "no row": it decides the
    /// boundary's points, not the interior's, held while the cylinder still
    /// laid rows, and is read by the chord pass, which runs before any
    /// window is known.
    pub(crate) fn chorded_to_lattice(&self) -> bool {
        match self.kind() {
            Analytic::Cylinder { .. } | Analytic::EllipticCylinder { .. } => false,
            Analytic::Cone { .. }
            | Analytic::Sphere { .. }
            | Analytic::Spheroid { .. }
            | Analytic::Torus { .. }
            | Analytic::Spindle { .. } => true,
        }
    }

    /// **The plane the chart lane's triangulation runs in, where it is
    /// not the chart**: on the cone, its development, answered as
    /// `sin α`, the factor that turns the chart's azimuth `u` into the
    /// development's angle, and the [`Apex`] its radius, the slant length,
    /// is measured from. The cone is the one row whose surface is
    /// developable with a singular point the chart spreads over a row: a
    /// ruling is a straight line of the surface, so the apex and two
    /// points of one ruling are one line in 3-D, while the chart puts
    /// the apex copy anywhere along its row and a Delaunay triangulation
    /// of the chart can join them into a triangle of zero area. In the
    /// development the apex is one point and the ruling a ray from it,
    /// so the triangulation never can (`crate::trimmed`, "The
    /// development"). The sphere's and the spheroid's meridians are arcs, the
    /// cylinder has no singular point, and the torus and spindle are not developable:
    /// none of them, nor the spline row, answers.
    pub(crate) fn development(&self) -> Option<(f64, Apex)> {
        match self.kind() {
            Analytic::Cone { cone, .. } => Some((cone.slope().sin(), Apex::of(&cone))),
            Analytic::Cylinder { .. }
            | Analytic::EllipticCylinder { .. }
            | Analytic::Sphere { .. }
            | Analytic::Spheroid { .. }
            | Analytic::Torus { .. }
            | Analytic::Spindle { .. } => None,
        }
    }
}

/// **Whether `p` is one of the singular `points`** at `band`, decided in
/// their order: `true` where one is decided zero distance from `p`,
/// `false` where every one is decided clear, the escalation where none
/// is decided zero and one is in the band. The one read of a vertex on a
/// singular point, which [`AnalyticRow::is_singular`] and
/// the chart lane's read of a spline chart's collapsed sides
/// (`trimmed::CollapsedSides`) make.
pub(crate) fn at_a_singular_point(
    points: impl Iterator<Item = Point3<f64>>,
    p: Point3<f64>,
    band: Band,
) -> Result<bool, Indeterminate> {
    let mut undecided = None;
    for point in points {
        match geom_brep::chart_singularity::vertex_at_singular_point(p, point, band) {
            Ok(true) => return Ok(true),
            Ok(false) => {}
            Err(e) => undecided = Some(e),
        }
    }
    undecided.map_or(Ok(false), Err)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::AnalyticRow;
    use geom::Surface;
    use geom_brep::ChartAxis;
    use geom_core::{Point3, Vec3};

    /// **Which chart axis is an angle, through the counts.** A whole turn
    /// at a vacuous step on each axis of each analytic kind: eight pieces
    /// on an angle's axis (the angular cap), one on a length's (a
    /// cylinder's and a cone's `v`, metres along a ruling). A kind whose
    /// `v` is miscounted as a length, or a ruling's as an angle, reds here.
    #[test]
    fn a_whole_turn_counts_eight_on_an_angles_axis_and_one_on_a_lengths() {
        let frame = || geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let tol = geom_core::Tol::witness();
        let kinds = [
            (
                "cylinder",
                Surface::Cylinder {
                    frame: frame(),
                    radius: geom::Radius::fixture(1.0, tol),
                },
                (8, 1),
            ),
            (
                "elliptic cylinder",
                Surface::EllipticCylinder {
                    frame: frame(),
                    section: geom::SectionAxes::fixture(0.5, 1.0, tol),
                },
                (8, 1),
            ),
            (
                "cone",
                Surface::Cone(geom::Cone::at_apex(
                    frame(),
                    geom::ConeSlope::fixture_half_angle(0.4),
                )),
                (8, 1),
            ),
            (
                "sphere",
                Surface::Sphere {
                    frame: frame(),
                    radius: geom::Radius::fixture(1.0, tol),
                },
                (8, 8),
            ),
            (
                "spheroid",
                Surface::Spheroid {
                    frame: frame(),
                    radii: geom::SpheroidRadii::fixture(1.0, 0.5, tol),
                },
                (8, 8),
            ),
            (
                "torus",
                Surface::Torus {
                    frame: frame(),
                    ring: geom::RingTorus::fixture(2.0, 0.6, tol),
                },
                (8, 8),
            ),
            (
                "spindle",
                Surface::Spindle {
                    frame: frame(),
                    sheet: geom::SpindleSheet::fixture(0.5, 1.0, tol),
                },
                (8, 8),
            ),
        ];
        let tau = core::f64::consts::TAU;
        for (what, surface, want) in kinds {
            let row = AnalyticRow::new(&surface, 1.0).unwrap();
            let count = |axis| row.axis_count(axis, tau, f64::INFINITY).unwrap();
            assert_eq!(
                (count(ChartAxis::U), count(ChartAxis::V)),
                want,
                "{what}: a whole turn on each axis"
            );
        }
    }

    /// One cone of slope `k` whose radius is `1` at the origin, held at its
    /// apex and at the circles `0` and `0.5` up its wall, each with the `v`
    /// it reads the origin's circle at.
    fn held_three_ways(k: f64) -> [(Surface<f64>, f64); 3] {
        let slope = geom::ConeSlope::fixture(k);
        let frame = |h: f64| {
            geom::Frame::new(
                Point3::new(0.0, 0.0, h),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            )
        };
        let circle = |h: f64| {
            let r = geom::Radius::fixture(1.0 + k * h, geom_core::Tol::witness());
            (geom::Cone::at_circle(frame(h), r, slope), h)
        };
        let up = (1.0 / k, geom::Cone::at_apex(frame(-1.0 / k), slope));
        [(up.1, -up.0), circle(0.0), circle(0.5)]
            .map(|(cone, h)| (Surface::Cone(cone), -h / slope.cos()))
    }

    /// The slopes the rows below read, a slender wall's among them.
    const SLOPES: [f64; 4] = [0.4, 1e-2, 1e-5, 1.2e-7];

    /// **A cone's certificate is one answer wherever the cone is held**:
    /// on a rim's chord with its third corner up the narrowing wall, the
    /// chord's own sag, `cos α·(1 − cos(Δu/2))` at the unit rim, from the
    /// apex and from two circles alike. A certificate that takes `v` for
    /// the slant from the apex reads the unit rim's chord as one at the
    /// apex, whose sag is zero.
    #[test]
    fn a_cones_certificate_is_one_answer_wherever_it_is_held() {
        for k in SLOPES {
            for (surface, rim) in held_three_ways(k) {
                let Surface::Cone(cone) = surface else {
                    unreachable!("the rows hold cones")
                };
                let row = AnalyticRow::new(&surface, 1.0).unwrap();
                for du in [1e-2, 0.3, 1.1] {
                    let uv = [[0.2, rim], [0.2 + du, rim], [0.2 + 0.5 * du, rim - 0.5]];
                    let tri = uv.map(|[u, v]| surface.eval(u, v));
                    let sag = cone.slope().cos() * 2.0 * (0.25 * du).sin().powi(2);
                    let bound = row.cert(tri, uv, [false; 3]);
                    assert!(
                        (bound - sag).abs() <= 1e-9 * sag,
                        "k = {k:e}, {:?}, Δu = {du}: {bound:e} for a sag of {sag:e}",
                        cone.hold()
                    );
                }
            }
        }
    }

    /// **A cone's lattice rows stand where they stand wherever it is
    /// held**, and its apex's row is inside the chart's `v` domain.
    #[test]
    fn a_cones_rows_stand_at_one_place_wherever_it_is_held() {
        for k in SLOPES {
            let mut first: Option<Vec<f64>> = None;
            for (surface, rim) in held_three_ways(k) {
                let row = AnalyticRow::new(&surface, 1.0).unwrap();
                assert_eq!(row.singular_points()[0].end, super::RowEnd::Inside);
                let rows: Vec<f64> = row
                    .lattice_rows((rim - 1.0, rim), (0.1, 0.1), false)
                    .unwrap()
                    .into_iter()
                    .map(|v| v - rim)
                    .collect();
                assert!(rows.len() > 5, "k = {k:e}: {} rows", rows.len());
                // A row of the slender wall is laid back from its apex,
                // `1/k` away, to a rounding of that.
                let off = 1e-13 + 4.0 * f64::EPSILON / k;
                let want = first.get_or_insert_with(|| rows.clone());
                assert_eq!(rows.len(), want.len(), "k = {k:e}");
                for (got, want) in rows.iter().zip(want) {
                    assert!((*got - *want).abs() <= off, "k = {k:e}: {got} for {want}");
                }
            }
        }
    }

    /// **An elliptic wall's step holds its sag to the target all round**: a
    /// step of the anomaly about the flat side sags as the longer
    /// semi-axis's circle does, and spends the target there.
    ///
    /// Mutant: the shorter semi-axis's step, ten times too wide a sag.
    #[test]
    fn an_elliptic_walls_step_holds_the_target_at_the_flat_side() {
        let target = 1e-3;
        for (a, b) in [(5.0, 0.5), (0.5, 5.0)] {
            let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
            let section = geom::SectionAxes::fixture(a, b, geom_core::Tol::witness());
            let wall = Surface::EllipticCylinder { frame, section };
            let (step, along) = AnalyticRow::new(&wall, 1.0).unwrap().steps(target);
            assert_eq!(along, f64::INFINITY);
            let sag = |u: f64| {
                let [p, q] = [u - 0.5 * step, u + 0.5 * step].map(|u| wall.eval(u, 0.0));
                crate::cert::cert_elliptic_cylinder(
                    &frame,
                    section,
                    [p, q, wall.eval(u - 0.5 * step, 1.0)],
                )
            };
            let worst = (0..64)
                .map(|i| sag(f64::from(i) * core::f64::consts::TAU / 64.0))
                .fold(0.0, f64::max);
            assert!(worst <= target * (1.0 + 1e-9), "({a}, {b}): {worst}");
            assert!(worst >= 0.9 * target, "({a}, {b}): {worst} spends little");
        }
    }

    /// **The cone's and the torus's certificates hold their triangles'
    /// true deviation.** On triangles laid in each chart (spans from a
    /// lattice cell's to a wide one's, at several places, on a cone with
    /// and without its apex as a corner, on a ring torus across its inner
    /// and outer sides), the true distance from the surface, sampled on a
    /// 300-point barycentric grid of each triangle and read in the
    /// surface's closed form, is at most the row's certificate
    /// ([`AnalyticRow::cert`]). A certificate that under-reports, scaled
    /// by `0.01` or zeroed on either arm, reds here; the mesh rows cannot
    /// see that, since a lattice sized at its own steps keeps the true
    /// deviation under δ whatever the certificate says.
    #[test]
    fn the_cone_and_torus_certificates_hold_the_true_deviation() {
        let origin = Point3::new(0.3, -0.2, 0.7);
        let axis = Vec3::new(1.0, 2.0, 2.0) * (1.0 / 3.0);
        let u_ref = Vec3::new(2.0, -1.0, 0.0) * (1.0 / 5f64.sqrt());
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(origin, axis, u_ref),
            geom::ConeSlope::fixture_half_angle(0.4),
        ));
        let torus = Surface::Torus {
            frame: geom::Frame::new(origin, axis, u_ref),
            ring: geom::RingTorus::fixture(2.0, 0.6, geom_core::Tol::witness()),
        };
        let distance = |surface: &Surface<f64>, p: Point3<f64>| -> f64 {
            let split = |w: Vec3<f64>| {
                let h = w.dot(axis);
                (h, (w - axis * h).norm())
            };
            match *surface {
                Surface::Cone(cone) => {
                    let slope = cone.slope();
                    let (h, rho) = split(p - origin);
                    let (s, c) = (slope.sin(), slope.cos());
                    [1.0, -1.0]
                        .map(|sign| {
                            let t = (rho * s + h * sign * c).max(0.0);
                            (rho - t * s).hypot(h - t * sign * c)
                        })
                        .into_iter()
                        .fold(f64::INFINITY, f64::min)
                }
                Surface::Torus { ring, .. } => {
                    let major_radius = ring.major_radius();
                    let minor_radius = ring.minor_radius();
                    let (h, rho) = split(p - origin);
                    ((rho - major_radius).hypot(h) - minor_radius).abs()
                }
                _ => unreachable!("the row's two surfaces"),
            }
        };
        let mut checked = 0;
        for (surface, vs) in [(&cone, [0.0, 0.3, 2.5]), (&torus, [-2.5, 0.2, 2.9])] {
            let row = AnalyticRow::new(surface, 3.0).unwrap();
            for u0 in [0.0, 1.3, 4.1] {
                for v0 in vs {
                    for (du, dv) in [(0.05, 0.05), (0.3, 0.1), (0.8, 0.5), (0.2, 1.2)] {
                        for flip in [false, true] {
                            let uv = if flip {
                                [[u0, v0], [u0 + du, v0 + dv], [u0, v0 + dv]]
                            } else {
                                [[u0, v0], [u0 + du, v0], [u0 + du, v0 + dv]]
                            };
                            let apex =
                                uv.map(|[_, v]| matches!(surface, Surface::Cone(_)) && v == 0.0);
                            let tri = uv.map(|[u, v]| surface.eval(u, v));
                            let bound = row.cert(tri, uv, apex);
                            const N: usize = 23;
                            let mut worst = 0.0f64;
                            for i in 0..=N {
                                for j in 0..=N - i {
                                    #[allow(clippy::cast_precision_loss)]
                                    let (x, y) = (i as f64 / N as f64, j as f64 / N as f64);
                                    let z = 1.0 - x - y;
                                    let p = Point3::new(
                                        x * tri[0].x + y * tri[1].x + z * tri[2].x,
                                        x * tri[0].y + y * tri[1].y + z * tri[2].y,
                                        x * tri[0].z + y * tri[1].z + z * tri[2].z,
                                    );
                                    worst = worst.max(distance(surface, p));
                                }
                            }
                            assert!(
                                worst <= bound * (1.0 + 1e-9) + 1e-14,
                                "{:?} triangle {uv:?}: true deviation {worst:e} past its \
                                 certificate {bound:e}",
                                surface.kind()
                            );
                            checked += usize::from(worst > 1e-6);
                        }
                    }
                }
            }
        }
        assert!(
            checked > 100,
            "the triangles deviate measurably ({checked}), so a scaled certificate reds"
        );
    }

    /// **What the cone arm's rows hold** ([`AnalyticRow::lattice_rows`]),
    /// read by geometry and not by the rule's own arithmetic. On cones
    /// from a needle to flat, over windows from a frustum's to one starting
    /// `10⁻⁶` of the way up, on either nappe, with `T` the lattice's sag at
    /// its widest radius:
    ///
    /// - **a chord no longer than a gap sags within its share of `T`.**
    ///   From a row (or the window's end) at radius `ρ_a` to any point at
    ///   a larger radius within the 3-D length of the gap above it, `Δu`
    ///   round the axis, the chord's largest distance from the cone
    ///   (searched along the chord) is at most
    ///   `T·(ρ_m/ρ_a)·2/(1 + |cos(Δu/2)|)`, `ρ_m` the gap's mid-root
    ///   radius, times `(hu/4)²/sin²(hu/4)` (`cos α·ρ_max·hu²/8` over `T`,
    ///   under 1.3 %). Rows uniform in `v`, or half as many, red here;
    /// - **no coarser row set does**: the widest gap in `√v` is within one
    ///   gap in the count of `hv/(2·√v_w)`, and the gap at the widest
    ///   radius is the lattice step. Twice the rows red here;
    /// - **the floor is where every chord certifies.** No row lies at a
    ///   radius `ρ` with `2·cos α·ρ ≤ T`, the first kept row is the first
    ///   past it, and a chord from under that radius to anywhere sags
    ///   within `T`. A floor twice as high, or none, reds here;
    /// - the rows ascend strictly inside the window, and the other
    ///   nappe's are their mirror image.
    ///
    /// Every other arm's rows are uniform in `v`.
    #[test]
    fn the_cone_arms_rows_stand_a_certified_chord_apart() {
        let frame = (
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        // The largest distance from the cone along the chord between two
        // of its points, each `(u, v)`: a ternary search of a concave
        // function of the chord's parameter.
        let sag = |alpha: f64, a: (f64, f64), b: (f64, f64)| -> f64 {
            let (sin, cos) = alpha.sin_cos();
            let at = |(u, v): (f64, f64)| (v * sin * u.cos(), v * sin * u.sin(), v * cos);
            let (p, q) = (at(a), at(b));
            let off = |t: f64| {
                let (x, y, z) = (
                    p.0 + (q.0 - p.0) * t,
                    p.1 + (q.1 - p.1) * t,
                    p.2 + (q.2 - p.2) * t,
                );
                sin * z - cos * x.hypot(y)
            };
            let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
            for _ in 0..70 {
                let (m1, m2) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
                if off(m1) < off(m2) {
                    lo = m1;
                } else {
                    hi = m2;
                }
            }
            off(0.5 * (lo + hi))
        };
        let mut rng = test_utils::fuzz::start("cone_rows");
        let (mut gaps_read, mut under_floor) = (0usize, 0usize);
        for half_angle in [0.002, 0.4, core::f64::consts::FRAC_PI_4, 1.4] {
            let cone = Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(frame.0, frame.1, frame.2),
                geom::ConeSlope::fixture_half_angle(half_angle),
            ));
            for (widest, low, target) in [
                (2.0_f64, 1.0, 1e-3),
                (2.0, 0.0, 1e-3),
                (1.5, 1.5e-6, 2.5e-5),
                (300.0, 0.02, 1e-2),
            ] {
                let what = format!("α {half_angle}, window ({low}, {widest}), target {target}");
                let (sin, cos) = half_angle.sin_cos();
                let row = AnalyticRow::new(&cone, widest * sin).unwrap();
                // A column of the step's own width, and the row step the
                // cone arm lays from it.
                let (hu, cell) = row.steps(target);
                let rows = row.lattice_rows((low, widest), (hu, cell), false).unwrap();
                let hv = widest * sin * hu;
                // The lattice's own sag at its widest radius: the rim
                // chord across one column there.
                let lattice_sag = sag(half_angle, (0.0, widest), (hu, widest));
                assert!(
                    rows.windows(2).all(|w| w[0] < w[1])
                        && rows.iter().all(|&v| v > low && v < widest),
                    "{what}: the rows ascend inside the window"
                );
                // `cos α·ρ_max·hu²/8` over that sag: the lemma's bound is
                // the first, 1.6 % above the second at the angular cap.
                let second_order = (0.25 * hu / (0.25 * hu).sin()).powi(2);
                let floor = 0.5 * lattice_sag / (sin * cos);
                assert!(
                    rows.iter().all(|&v| v > floor * (1.0 - 1e-9)),
                    "{what}: a row within the slant {floor:e} every chord certifies at"
                );
                let stops: Vec<f64> = core::iter::once(low)
                    .chain(rows.iter().copied())
                    .chain(core::iter::once(widest))
                    .collect();
                let root_step = hv / (2.0 * widest.sqrt());
                let mut widest_root_gap = 0.0_f64;
                for pair in stops.windows(2) {
                    let (below, above) = (pair[0], pair[1]);
                    if below <= floor {
                        // The gap the floor leaves: every chord from under
                        // it certifies.
                        for _ in 0..20 {
                            let from = (0.0, floor * rng.unit());
                            let to = (rng.range(-3.0, 3.0), widest * rng.unit());
                            let found = sag(half_angle, from, to);
                            assert!(
                                found <= lattice_sag * (1.0 + 1e-9),
                                "{what}: a chord from {from:?} to {to:?} sags {found:e}, past                                  {lattice_sag:e}"
                            );
                            under_floor += 1;
                        }
                        continue;
                    }
                    widest_root_gap = widest_root_gap.max(above.sqrt() - below.sqrt());
                    let gap = above - below;
                    let mid = (0.5 * (above.sqrt() + below.sqrt())).powi(2);
                    for _ in 0..3 {
                        // A point at a larger slant within the gap's 3-D
                        // length of the lower row's point.
                        let up = gap * rng.unit();
                        let reach = ((gap * gap - up * up).max(0.0)).sqrt();
                        let to_v = below + up;
                        let half = (0.5 * reach / (sin * (below * to_v).sqrt())).min(1.0);
                        let du = 2.0 * half.asin() * rng.unit();
                        let found = sag(half_angle, (0.0, below), (du, to_v));
                        let share = (mid / below) * 2.0 / (1.0 + (0.5 * du).cos().abs());
                        assert!(
                            found <= lattice_sag * share * second_order * (1.0 + 1e-9),
                            "{what}: from the row at {below:e}, a chord {du:e} round to                              {to_v:e} sags {found:e}, past {share} of {lattice_sag:e}"
                        );
                    }
                    gaps_read += 1;
                }
                if rows.len() > 3 {
                    #[allow(clippy::cast_precision_loss)]
                    let count = stops.len() as f64;
                    assert!(
                        widest_root_gap <= root_step * (1.0 + 1e-12)
                            && widest_root_gap >= root_step * (1.0 - 1.0 / (count - 2.0)),
                        "{what}: the widest gap in √v, {widest_root_gap:e}, is the step                          {root_step:e} less at most one gap's share"
                    );
                    let top = widest - rows[rows.len() - 1];
                    assert!(
                        top <= hv && top >= hv * (1.0 - 2.0 / (count - 2.0)),
                        "{what}: the gap at the widest radius, {top:e}, is the lattice                          step {hv:e}"
                    );
                    let before = (rows[0].sqrt() - widest_root_gap).max(0.0).powi(2);
                    assert!(
                        before <= low * (1.0 + 1e-9) || before <= floor,
                        "{what}: the first kept row {:e} is the first past the floor                          {floor:e}",
                        rows[0]
                    );
                }
                let mirrored = row
                    .lattice_rows((-widest, -low), (hu, cell), false)
                    .unwrap();
                assert!(
                    mirrored.len() == rows.len()
                        && mirrored
                            .iter()
                            .rev()
                            .zip(&rows)
                            .all(|(m, v)| (m + v).abs() <= 1e-12 * widest),
                    "{what}: the v < 0 nappe's rows are the mirror image"
                );
            }
        }
        assert!(
            gaps_read > 500 && under_floor > 100,
            "gaps ({gaps_read}) and chords from under the floor ({under_floor}) were read"
        );
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(frame.0, frame.1, frame.2),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let row = AnalyticRow::new(&cylinder, f64::NAN).unwrap();
        assert_eq!(
            row.lattice_rows((1.0, 2.0), (0.1, 0.3), false).unwrap(),
            Vec::<f64>::new(),
            "a cylinder lays no row"
        );
    }
}
