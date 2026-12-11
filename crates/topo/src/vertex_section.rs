//! **A vertex read against the sections a plane ends at it**: the one
//! rule both doors that put a vertex on a plane decide it by — the
//! split's vertex sweep (`splitting::classify`) and the Boolean's
//! vertex against a planar face of the other solid
//! (`boolean::reduce`).
//!
//! A vertex `δ` off the plane is on the plane to the band when `|δ|`
//! reads Zero. The join then ends at it each section the plane cuts
//! into a face it bounds, and certifies each end against it. Where that
//! section is a curve the plane and the face's surface make, it passes
//! `δ / sin ψ` from the vertex, `ψ` the dihedral between the plane and
//! the face there: at a grazing plane the section's end lies far
//! further from the vertex than the plane does. So a vertex is on the
//! plane only where it is also on each such section, and that second
//! reading is decided here, by its own name, before anything is built
//! on it.
//!
//! Which faces a section enters from the vertex is the neighbourhood
//! star's reading of the vertex's bounds and sectors ([`crate::star`],
//! each bound's side as [`crate::splitting::bound_side`] reads it): a
//! face's corner holds the plane's trace where its two edges leave on
//! opposite sides of the plane, or where a divider inside it leaves on
//! the side its edges do not. A sector with a bound
//! in the plane holds the trace along that edge, which ends at the
//! vertex. Of the faces a section enters, a planar one is cut along a
//! line the join mints through its ends, and a cylinder or cone the
//! table (`chord_join::wall_section`) reads in rulings is cut straight
//! too; a ruling's own distance from the vertex is read where its
//! crossing is placed, not here. Every other entered face is read.
//!
//! The reading divides by `sin ψ`, so its own rounding is charged
//! through the division ([`geom_core::running::Rounded`]). It is the
//! input's reading, with its lever, only where that charge is within
//! `ε/K`. Past it, a verdict the charge cannot move still stands; the
//! rest keeps the offset's own verdict, so the join builds or ends at its
//! own gate (Ev's decision on PR 4812: a reading within the kernel's
//! own resolution refuses nothing that builds).

use geom_brep::ReferenceNormal;
use geom_core::running::Rounded;
use geom_core::{Band, Decide, Decided, Indeterminate, Margin, Point3, Sign, UnitVec3, Vec3};

use crate::body::Body;
use crate::chord_join::{SectionCase, WallSection, wall_section};
use crate::entity::{FaceKey, VertexKey};
use crate::sector_shape::SlitTips;
use crate::splitting::{EntryFault, PlaneSide, SplitReduceError, bound_side};
use crate::star::{Bound, Corner, Datum, Orbit, Star, StarFault};
use crate::validate::decide_reported;

/// K name: a vertex ON a plane read against the sections the plane cuts
/// into the faces it bounds — its offset over the sine of the shallowest
/// dihedral between the plane and such a face (metres).
pub(crate) const VERTEX_SECTION_SIDE: &str = "vertex_section_side";

/// K name: that reading's own rounding against the `ε/K` share of the
/// band (metres): Zero admits the reading as the input's.
pub(crate) const VERTEX_SECTION_RESOLUTION: &str = "vertex_section_resolution";

/// K name: that reading moved toward zero by its own rounding, where the
/// rounding is past `ε/K` (metres): only a definite side stands.
pub(crate) const VERTEX_SECTION_CLEAR: &str = "vertex_section_clear";

/// The plane a vertex is read against, as the section table and the
/// walk read it: a point on it, its unit normal, and the reference side
/// a conic's bend is read against (a split plane's own normal, or a
/// face's outward one).
#[derive(Clone, Copy, Debug)]
pub(crate) struct SectionPlane<T: geom_core::Real> {
    pub origin: Point3<T>,
    pub normal: UnitVec3<T>,
    pub reference: ReferenceNormal<T>,
}

/// A door's signed offset of the vertex from the plane, as it evaluated
/// it ([`geom::plane_offset_rounded`]), and the normal it
/// evaluated it with.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Offset<T: geom_core::Real> {
    pub value: Rounded<T>,
    pub normal: Vec3<T>,
}

impl<T: Decide> Offset<T> {
    /// `q`'s offset from the plane through `origin` along `normal`: the
    /// one evaluation of an offset both doors decide a vertex by.
    pub(crate) fn of(origin: Point3<T>, normal: Vec3<T>, q: Point3<T>) -> Self {
        Self {
            value: geom::plane_offset_rounded(origin, normal, q),
            normal,
        }
    }

    /// The offset's own side, decided under the door's `name` (a far
    /// vertex's, for the walk's line edges).
    ///
    /// # Errors
    ///
    /// [`VertexRefusal::Offset`] where it lies in the band.
    pub(crate) fn side_as(
        self,
        name: &'static str,
        band: Band,
    ) -> Result<PlaneSide, VertexRefusal> {
        let decided = decide_reported(name, Margin::of(self.value.value), band)
            .map_err(VertexRefusal::Offset)?;
        Ok(PlaneSide::of_sign(decided.sign))
    }
}

/// Why a vertex has no verdict on a plane, by the decision that
/// refused it.
#[derive(Debug)]
pub(crate) enum VertexRefusal {
    /// Its offset from the plane, or a far vertex's, lies in the band,
    /// under the door's own name: the input's.
    Offset(Indeterminate),
    /// Its admitted distance from a section it would end lies in the
    /// band ([`VERTEX_SECTION_SIDE`]): the input's.
    Section(Indeterminate),
    /// The split's record held no side for a far vertex the reading
    /// asked about.
    Walk(SplitReduceError),
    /// The star could not read a corner the reading asked about: its
    /// face's resolution, its shape, or its refinement against the
    /// plane. Each verb maps it as its own walk's fault.
    Star(StarFault),
    /// A curved edge's or a divider's side of the plane, in the corner
    /// of `face`, lies in the band.
    Side {
        /// The face whose corner the bound bounds.
        face: FaceKey,
        /// The escalation.
        diag: Indeterminate,
    },
    /// The door could not read its plane into the section table; the
    /// clause says why.
    Plane(&'static str),
}

/// Decides `vertex` of `body`, whose slit tips at rest are `tips`, at
/// point `at` and `offset` from `plane`, ON the plane, above it or
/// below it.
///
/// The offset is decided first, under the door's own `name`, as it
/// always was: an in-band offset escalates and a definite one is the
/// verdict. A Zero offset is then read against the sections the plane
/// ends at the vertex ([`read_sections`]). `plane` is read only for a
/// vertex whose offset reads Zero and that bounds a read face; `far` is
/// a far vertex's side, for the walk's line edges.
///
/// # Errors
///
/// [`VertexRefusal`].
pub(crate) fn decide_vertex_on_plane<T: geom_brep::ScalarLanes>(
    name: &'static str,
    (body, tips): (&Body<T>, &SlitTips),
    (vertex, at): (VertexKey, Point3<T>),
    plane: impl FnOnce() -> Result<SectionPlane<T>, VertexRefusal>,
    (offset, far): (
        Offset<T>,
        impl Fn(VertexKey) -> Result<PlaneSide, VertexRefusal>,
    ),
    band: Band,
) -> Result<Decided, VertexRefusal> {
    let on_plane = decide_reported(name, Margin::of(offset.value.value), band)
        .map_err(VertexRefusal::Offset)?;
    if on_plane.sign != Sign::Zero {
        return Ok(on_plane);
    }
    read_sections(
        (body, tips),
        (vertex, at),
        plane,
        (offset, on_plane, far),
        band,
    )
}

/// [`decide_vertex_on_plane`] past the offset: `on_plane` is the
/// offset's Zero verdict.
///
/// The reading is decided under [`VERTEX_SECTION_SIDE`] where its own
/// rounding admits it: Zero is ON, a definite reading puts the vertex
/// on the side its offset's sign names, and an in-band one escalates
/// with the door's lever. Where its rounding is past `ε/K`, a definite
/// side the rounding cannot move stands, and otherwise `on_plane` does;
/// a sine within its own rounding of zero leaves the rounding unbounded,
/// so `on_plane` stands.
///
/// # Errors
///
/// [`VertexRefusal`].
pub(crate) fn read_sections<T: geom_brep::ScalarLanes>(
    (body, tips): (&Body<T>, &SlitTips),
    (vertex, at): (VertexKey, Point3<T>),
    plane: impl FnOnce() -> Result<SectionPlane<T>, VertexRefusal>,
    (offset, on_plane, far): (
        Offset<T>,
        Decided,
        impl Fn(VertexKey) -> Result<PlaneSide, VertexRefusal>,
    ),
    band: Band,
) -> Result<Decided, VertexRefusal> {
    let orbit = body.vertex_orbit_linked(vertex);
    let faces: Vec<FaceKey> = orbit
        .iter()
        .map(|&he| crate::sector_face::face_of(body, vertex, he))
        .collect();
    if !faces.iter().any(|&face| read_kind(body, face, at, band)) {
        return Ok(on_plane);
    }
    let plane = plane()?;
    let entered = entered_faces((body, tips), (vertex, at), plane, &far, band)?;
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let Some(sine) = entered
        .into_iter()
        .filter_map(|face| section_sine(body, (vertex, at), face, plane, band))
        .reduce(|a, b| Rounded::select_le_zero(b.value - a.value, b, a))
    else {
        return Ok(on_plane);
    };
    // A sine within its own rounding of zero bounds no reading: the
    // plane is tangent to the face at the vertex as far as the rounding
    // tells, and a reading past any bound is past `ε/K`.
    let Some(sine) = sine.divisor("vertex_section_sine") else {
        return Ok(on_plane);
    };
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let reading = offset
        .value
        .with_charge(skew(offset.normal, plane, at))
        .quotient(sine);
    if crate::validate::resolved_as(VERTEX_SECTION_RESOLUTION, reading.error, band).is_ok() {
        return decide_reported(VERTEX_SECTION_SIDE, Margin::of(reading.value), band)
            .map_err(VertexRefusal::Section);
    }
    // Moved toward zero by its rounding: past the band there, it is past
    // it wherever the rounding put it.
    match decide_reported(
        VERTEX_SECTION_CLEAR,
        Margin::of(reading.toward_zero()),
        band,
    ) {
        Ok(off) if off.sign != Sign::Zero => Ok(off),
        _ => Ok(on_plane),
    }
}

/// The offset the door evaluated with `normal`, read against the table's
/// unit normal: their difference, levered at the vertex's reach from the
/// plane's origin. The door's normal is the table's, or its negation,
/// to the rounding of the unit normal's construction.
fn skew<T: Decide>(normal: Vec3<T>, plane: SectionPlane<T>, at: Point3<T>) -> T {
    let unit = plane.normal.get();
    let (same, opposite) = ((normal - unit).norm(), (normal + unit).norm());
    same.min(opposite) * (at - plane.origin).norm()
}

/// Whether `face` is read at `at`: a curved face with an implicit form
/// and a decided tangent plane there. A planar face's section is a line
/// through its ends; a fitted face has no implicit normal to read `ψ`
/// from, and the section the join fits in it is certified at the fit's
/// own resolution. At a cone's apex (decided as the star decides it,
/// [`crate::face_normal::cone_point`]) the wall has no tangent plane,
/// and a plane through the apex cuts the cone along rulings, which are
/// minted straight, or meets it at the apex alone. Near the axis but off
/// the apex its tangent plane is not decided either, and the star reads
/// no corner there ([`crate::star::StarFault::NearAxis`]): the face is
/// not read here, and the verb's own walk refuses the vertex typed where
/// it reads that corner. A vertex whose apex reading escalates is read,
/// and its corner's resolution refuses it.
///
/// The split refuses a sphere's or a torus's sector
/// (`neighborhood::split_star`) because the split's gate refuses those
/// kinds wherever the plane may meet them; the Boolean serves them, so
/// this reading resolves corners through [`crate::sector_face::resolve`],
/// which has an arm for every kind read here.
fn read_kind<T: Decide>(body: &Body<T>, face: FaceKey, at: Point3<T>, band: Band) -> bool {
    let f = body.proven_face(face);
    // A pending face is not read, as a spline face is not.
    let Ok(surface) = f.surface() else {
        return false;
    };
    match *surface {
        geom::Surface::Cone { frame, .. } => {
            let (apex, axis) = (frame.origin(), frame.axis_unit());
            !matches!(
                crate::face_normal::cone_point(
                    geom::Line {
                        origin: apex,
                        dir: axis
                    },
                    at,
                    band
                ),
                Ok(crate::face_normal::ConePoint::Apex | crate::face_normal::ConePoint::NearAxis)
            )
        }
        geom::Surface::Cylinder { .. }
        | geom::Surface::Sphere { .. }
        | geom::Surface::Torus { .. } => true,
        geom::Surface::Plane { .. }
        | geom::Surface::Spindle { .. }
        | geom::Surface::Nurbs(_)
        | geom::Surface::Approx(_) => false,
    }
}

/// The read faces ([`read_kind`]) whose corner at the vertex holds the
/// plane's trace (module docs): a cut, two of the corner's bounds read
/// strictly apart ([`crate::star::apart`], the star's test round a
/// vertex); a corner at one of `tips` is the face's
/// full turn round the slit's tip.
///
/// **It reads only what the question needs**: every orbit edge's side, and
/// a read face's corner ([`Orbit::corner`], refined against the plane)
/// only where both its edges leave on one strict side, so a corner or a
/// face the trace's question does not reach is never walked and none of
/// its readings can refuse the vertex. Within such a corner it stops at
/// the first divider across from its edges.
fn entered_faces<T: Decide>(
    (body, tips): (&Body<T>, &SlitTips),
    (vertex, at): (VertexKey, Point3<T>),
    plane: SectionPlane<T>,
    far: &impl Fn(VertexKey) -> Result<PlaneSide, VertexRefusal>,
    band: Band,
) -> Result<Vec<FaceKey>, VertexRefusal> {
    let orbit = Orbit::of(body, vertex).map_err(VertexRefusal::Star)?;
    let n = orbit.edges.len();
    let face_of = |i: usize| crate::sector_face::face_of(body, vertex, orbit.edges[i].he);
    let side = |bound: &Bound<T>, face: FaceKey| {
        bound_side(body, bound, plane.reference, far, band).map_err(|fault| match fault {
            EntryFault::Far(e) => e,
            EntryFault::Undecided(diag) => VertexRefusal::Side { face, diag },
        })
    };
    let edges = (0..n)
        .map(|i| side(&orbit.edges[i], face_of(i)))
        .collect::<Result<Vec<_>, _>>()?;
    let mut entered = Vec::new();
    for i in 0..n {
        let face = face_of(i);
        if !read_kind(body, face, at, band) || entered.contains(&face) {
            continue;
        }
        let (a, b) = (edges[i], edges[(i + 1) % n]);
        // A cut lies between two bounds read strictly apart: the corner's
        // two edges, or an edge and a divider inside it.
        let cut = |x: PlaneSide, y: PlaneSide| crate::star::apart(x.strict(), y.strict());
        let holds = match (a, b) {
            _ if cut(a, b) => true,
            (PlaneSide::On, _) | (_, PlaneSide::On) => false,
            _ => {
                // The corner and the edge after it, refined in the corner
                // alone.
                let Corner {
                    mut bounds,
                    mut sectors,
                } = orbit
                    .corner(body, i, tips, band)
                    .map_err(VertexRefusal::Star)?;
                let pieces = sectors.len();
                bounds.push(orbit.edges[(i + 1) % n]);
                sectors.push(sectors[pieces - 1]);
                let mut corner = Star {
                    vertex,
                    bounds,
                    sectors,
                };
                corner
                    .refine_first(pieces, &[Datum::Plane(plane.normal.get())], band)
                    .map_err(VertexRefusal::Star)?;
                let mut cut_inside = false;
                for divider in &corner.bounds[1..corner.bounds.len() - 1] {
                    if cut(side(divider, face)?, a) {
                        cut_inside = true;
                        break;
                    }
                }
                cut_inside
            }
        };
        if holds {
            entered.push(face);
        }
    }
    Ok(entered)
}

/// `sin ψ` between the plane and entered `face` at `at`, with its
/// rounding; `None` where the table reads the face's section in rulings,
/// which are minted straight (module docs). A face the table cannot
/// type is read as a curve, which its section is unless it is a ruling.
fn section_sine<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    (vertex, at): (VertexKey, Point3<T>),
    face: FaceKey,
    plane: SectionPlane<T>,
    band: Band,
) -> Option<Rounded<T>> {
    let f = body.proven_face(face);
    let wall = f.surface().ok()?.clone();
    if let Ok(Some(WallSection {
        case: SectionCase::Straight(_) | SectionCase::Tangent(_),
        ..
    })) = wall_section(body, band, plane.origin, plane.normal, face, vertex)
    {
        return None;
    }
    // The wall's unit normal, charged its gradient's evaluation and
    // normalization at a few `u` a component. Beside the offset's
    // charge over the same sine, this share decides nothing until the
    // sine is a few ulps, where the offset's has long been past `ε/K`.
    let g = geom_brep::implicit_gradient(&wall, at).normalize();
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let charge = geom_core::running::direction_rounding(T::one());
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let g = [g.x, g.y, g.z].map(|c| Rounded {
        value: c,
        error: charge,
    });
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let [x, y, z] = geom_core::running::cross(geom_core::running::exact_vec(plane.normal.get()), g);
    Some(x.hypot(y).hypot(z))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::construction::{FaceSurface, MevSite};
    use crate::star::StarFault;
    use geom_core::Tol;

    /// A needle cone's one face, of half-angle 0.01 about `+z` from the
    /// origin, holding one edge from a vertex a band's width off the axis
    /// at `z = 1e-5`, well off the apex, out along its ruling to `z = 1`.
    fn near_axis_strut() -> (Body<f64>, VertexKey, VertexKey, FaceKey) {
        let alpha: f64 = 0.01;
        let at = |z: f64| Point3::new(z * alpha.tan(), 0.0, z);
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(at(1e-5), true).unwrap();
        body.set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: geom::Surface::Cone {
                    frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                    half_angle: geom::HalfAngle::fixture(alpha),
                },
                sense: true,
            },
        )
        .unwrap();
        let far = body
            .mev_line(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                at(1.0),
                Tol::witness(),
            )
            .unwrap()
            .vertex;
        (body, seed.vertex, far, seed.face)
    }

    /// **A vertex near a cone's axis reads ON where its offset does.** The
    /// plane through it square to the axis leaves its one edge above, so
    /// the face's corner is the one the trace's question would read. Near
    /// the axis the cone has no decided tangent plane there, and the face
    /// is not read: the offset's Zero stands, as on main, and no refusal
    /// is raised for the verb's own walk to misname.
    #[test]
    fn a_vertex_near_a_cones_axis_reads_on_where_its_offset_does() {
        let (body, vertex, far_vertex, _) = near_axis_strut();
        let band = Band::new(1e-6, 1e-5).unwrap();
        let p = body.resolve_vertex_point(vertex, crate::live::Proven);
        let n = Vec3::unit_z();
        let plane = || {
            Ok(SectionPlane {
                origin: p,
                normal: UnitVec3::new(n, "a test plane's normal", band).unwrap(),
                reference: ReferenceNormal::of_split_plane(n),
            })
        };
        let offset = Offset {
            value: geom::plane_offset_rounded(p, n, p),
            normal: n,
        };
        let far = |v: VertexKey| {
            assert_eq!(v, far_vertex, "the reading asks only the edge's far end");
            Ok(PlaneSide::Above)
        };
        let decided = decide_vertex_on_plane(
            "bool_vertex_face_side",
            (&body, &SlitTips::of(&body)),
            (vertex, p),
            plane,
            (offset, far),
            band,
        )
        .unwrap();
        assert_eq!(decided.sign, Sign::Zero, "ON, as the offset reads it");
    }

    /// **A corner refusal keeps its kind through the split**: a star fault
    /// the section reading raises reaches the split as its own walk names
    /// it (the Boolean's half is
    /// `boolean::reduce::tests::a_star_fault_in_the_section_reading_is_the_booleans_own`).
    #[test]
    fn a_star_fault_in_the_section_reading_is_the_splits_own() {
        let (_, vertex, _, face) = near_axis_strut();
        let band = Band::new(1e-6, 1e-5).unwrap();
        let split = StarFault::NearAxis(face).split_refusal(vertex, band);
        assert!(
            matches!(
                split,
                SplitReduceError::VertexNearConeAxis { vertex: v, face: f, .. } if v == vertex && f == face
            ),
            "the split's: {split:?}"
        );
    }
}
