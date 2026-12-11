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
//! The reading divides by `sin ψ`, so the tangency it divides through is
//! a pose decided first: each entered face's `sin ψ`, levered at the
//! face's reach from the vertex, is decided in the band
//! ([`VERTEX_SECTION_SINE`]). Tangent there, the plane meets the face at
//! the vertex as far as the band tells, and its section has no end the
//! reading could place: the vertex refuses on it. Past it the reading
//! divides by the shallowest entered face's sine.

use geom_brep::ReferenceNormal;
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

/// K name: the straddle of [`VERTEX_SECTION_SIDE`] across the door's
/// normal against the table's (`skew`).
pub(crate) const VERTEX_SECTION_SIDE_STRADDLE: &str = "vertex_section_side_straddle";

/// K name: an entered face's `sin ψ` at the vertex, levered at the
/// face's reach from it (dimensionless): Zero is the plane tangent to
/// the face there.
pub(crate) const VERTEX_SECTION_SINE: &str = "vertex_section_sine";

/// K name: the straddle of [`VERTEX_SECTION_SINE`] across the bounds of
/// the face's reach.
pub(crate) const VERTEX_SECTION_SINE_STRADDLE: &str = "vertex_section_sine_straddle";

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

/// A door's signed offset of the vertex from the plane
/// ([`geom::plane_offset`]), and the normal it evaluated it with.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Offset<T: geom_core::Real> {
    pub value: T,
    pub normal: Vec3<T>,
}

impl<T: Decide> Offset<T> {
    /// `q`'s offset from the plane through `origin` along `normal`: the
    /// one evaluation of an offset both doors decide a vertex by.
    pub(crate) fn of(origin: Point3<T>, normal: Vec3<T>, q: Point3<T>) -> Self {
        Self {
            value: geom::plane_offset(origin, normal, q),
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
        let decided =
            decide_reported(name, Margin::of(self.value), band).map_err(VertexRefusal::Offset)?;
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
    /// Its distance from a section it would end lies in the band
    /// ([`VERTEX_SECTION_SIDE`]), or the plane is tangent to a face the
    /// section enters at the vertex, or undecided so
    /// ([`VERTEX_SECTION_SINE`]): the input's.
    Section(Indeterminate),
    /// A face the section enters gave no reach from the vertex to lever
    /// its sine at.
    Reach {
        /// The face.
        face: FaceKey,
        /// Which bound of the reach did not read, and why.
        why: FaceReach,
    },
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

/// Why a face gave no reach from the vertex ([`VertexRefusal::Reach`]).
#[derive(Debug)]
pub(crate) enum FaceReach {
    /// Its boundary gives no reach from below.
    Below(crate::cover::BoundaryReachUnread),
    /// It has no cover to read the reach from above off.
    Above(crate::cover::FaceUncovered),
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
    let on_plane =
        decide_reported(name, Margin::of(offset.value), band).map_err(VertexRefusal::Offset)?;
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
/// Each entered face's `sin ψ` is decided first, levered at the face's
/// reach from the vertex from below and from above
/// ([`VERTEX_SECTION_SINE`]): Zero, the plane is tangent to the face at
/// the vertex, and the vertex refuses on that tangency; in band, it
/// refuses as undecided. Where every sine is definite, the reading is
/// the offset over the least of them, decided under
/// [`VERTEX_SECTION_SIDE`]: Zero is ON, a definite reading puts the
/// vertex on the side its offset's sign names, and an in-band one
/// escalates with the door's lever. The door's normal and the table's
/// differ by `skew` along the vertex's reach from the plane's origin, so
/// the reading is decided at the offset less and plus it, and stands
/// where the two agree.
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
    let mut least: Option<T> = None;
    for face in entered {
        let Some(sine) = section_sine(body, (vertex, at), face, plane, band) else {
            continue;
        };
        posed_apart(body, (face, at), sine, band)?;
        least = Some(least.map_or(sine, |l| sine.min(l)));
    }
    let Some(sine) = least else {
        return Ok(on_plane);
    };
    let skew = skew(offset.normal, plane, at);
    geom_brep::extent::decide_between(
        (VERTEX_SECTION_SIDE, VERTEX_SECTION_SIDE_STRADDLE),
        Margin::of((offset.value - skew) / sine),
        Margin::of((offset.value + skew) / sine),
        band,
    )
    .map_err(VertexRefusal::Section)
}

/// The pose of `sine`, the dihedral between the plane and `face` at
/// `at`: decided past the band, levered at the face's reach from `at`
/// (from below, its boundary's, [`crate::cover::boundary_reach_below_past_scaffolding`];
/// from above, its cover's, [`crate::cover::face_reach_from`]).
///
/// # Errors
///
/// [`VertexRefusal::Section`] where the plane is tangent to the face
/// there, or the sine is undecided; [`VertexRefusal::Reach`] where the
/// face gives no reach.
fn posed_apart<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    (face, at): (FaceKey, Point3<T>),
    sine: T,
    band: Band,
) -> Result<(), VertexRefusal> {
    let reach = |why| VertexRefusal::Reach { face, why };
    let below = crate::cover::boundary_reach_below_past_scaffolding(body, face, at)
        .map_err(|e| reach(FaceReach::Below(e)))?;
    let above = crate::cover::face_reach_from(body, face, at, band)
        .map_err(|e| reach(FaceReach::Above(e)))?;
    let decided = geom_brep::decide_at_lever(
        (VERTEX_SECTION_SINE, VERTEX_SECTION_SINE_STRADDLE),
        geom_brep::LeverBounds::Between { below, above },
        |arm| Margin::levered(sine, arm),
        band,
    )
    .map_err(VertexRefusal::Section)?;
    if decided.sign == Sign::Zero {
        return Err(VertexRefusal::Section(geom_core::k_stats::gate_rejection(
            VERTEX_SECTION_SINE,
            decided,
            band,
            geom_core::SizedPass::Positive,
        )));
    }
    Ok(())
}

/// The door's normal against the table's unit normal, levered at the
/// vertex's reach from the plane's origin: how far apart the two put the
/// vertex's offset. The door's normal is the table's, or its negation,
/// up to that turn.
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

/// `sin ψ` between the plane and entered `face` at `at`; `None` where
/// the table reads the face's section in rulings, which are minted
/// straight (module docs). A face the table cannot type is read as a
/// curve, which its section is unless it is a ruling.
fn section_sine<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    (vertex, at): (VertexKey, Point3<T>),
    face: FaceKey,
    plane: SectionPlane<T>,
    band: Band,
) -> Option<T> {
    let f = body.proven_face(face);
    let wall = f.surface().ok()?.clone();
    if let Ok(Some(WallSection {
        case: SectionCase::Straight(_) | SectionCase::Tangent(_),
        ..
    })) = wall_section(body, band, plane.origin, plane.normal, face, vertex)
    {
        return None;
    }
    let g = geom_brep::implicit_gradient(&wall, at).normalize();
    Some(plane.normal.get().cross(g).norm())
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
            value: geom::plane_offset(p, n, p),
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

    /// The unit cylinder's wall over azimuth `[0, 1]` and height `[0, 1]`
    /// as a sheet, its corner vertex at `(1, 0, 0)`, and the plane
    /// through that corner at dihedral `psi` to the wall, tilted `45°`
    /// about the wall's normal so its trace enters the wall between the
    /// corner's rim (below it) and its strut (above it). The plane's
    /// origin stands a unit along it from the corner.
    fn wall_corner(psi: f64) -> (Body<f64>, VertexKey, Point3<f64>, SectionPlane<f64>) {
        use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet};
        let mut body = Body::<f64>::new();
        cyl_wall_sheet(
            &mut body,
            CylFrame::canonical(1.0),
            (0.0, 1.0),
            (0.0, 1.0),
            Tol::witness(),
        );
        let at = Point3::new(1.0, 0.0, 0.0);
        let vertex = body
            .vertex_points()
            .find(|&(_, p)| (p - at).norm() < 1e-12)
            .map(|(v, _)| v)
            .expect("the sheet's corner");
        let b = core::f64::consts::FRAC_PI_4;
        let n = Vec3::new(psi.cos(), -psi.sin() * b.sin(), psi.sin() * b.cos());
        let along = Vec3::new(0.0, b.cos(), b.sin());
        let band = Band::new(1e-9, 1e-8).unwrap();
        let plane = SectionPlane {
            origin: at + along,
            normal: UnitVec3::new(n, "a test plane's normal", band).unwrap(),
            reference: ReferenceNormal::of_split_plane(n),
        };
        (body, vertex, at, plane)
    }

    /// The corner of [`wall_corner`] read against its plane through a
    /// door whose normal is `normal`.
    fn read_corner(psi: f64, normal: Vec3<f64>) -> Result<Decided, VertexRefusal> {
        let (body, vertex, at, plane) = wall_corner(psi);
        let band = Band::new(1e-9, 1e-8).unwrap();
        let on_plane = decide_reported("bool_vertex_face_side", Margin::of(0.0), band).unwrap();
        let far = |v: VertexKey| {
            let q = body.resolve_vertex_point(v, crate::live::Proven);
            Offset::of(plane.origin, plane.normal.get(), q).side_as("bool_vertex_face_side", band)
        };
        let offset = Offset::of(plane.origin, normal, at);
        read_sections(
            (&body, &SlitTips::of(&body)),
            (vertex, at),
            || Ok(plane),
            (offset, on_plane, far),
            band,
        )
    }

    /// **A section's sine is posed at the wall's reach before the offset
    /// is divided by it.** The corner on the plane at `sin ψ = 0.3` reads
    /// ON, the section reading `0/0.3`. The wall's reach from the corner
    /// is `√(2 − 2 cos 1 + 1)` and more, so `sin ψ` read at a tenth of it
    /// is past `10ε` exactly where it is at the reach: the row runs the
    /// pose at the tenth, `ψ = 3·10ε/√2`, which a lever shorter than the
    /// reach would leave in band.
    #[test]
    fn a_sections_sine_is_posed_at_the_walls_reach() {
        for psi in [0.3f64.asin(), (3e-8 / 2f64.sqrt()).asin()] {
            let n = wall_corner(psi).3.normal.get();
            let decided = read_corner(psi, n).unwrap_or_else(|e| panic!("ψ {psi:e}: {e:?}"));
            assert_eq!(decided.sign, Sign::Zero, "ψ {psi:e}: ON");
        }
    }

    /// **The door's normal is held against the table's.** The door reads
    /// the corner's offset with the table's normal turned `1e-6` about the
    /// plane's line through the corner: its offset is the table's, zero,
    /// but the two normals part the plane by `1e-6` at the plane's origin
    /// a unit off. Over the sine `0.3`, the reading spans `±3.3e-6`, so
    /// it refuses on the straddle rather than reading ON.
    #[test]
    fn the_doors_normal_is_held_against_the_tables() {
        let psi = 0.3f64.asin();
        let (_, _, at, plane) = wall_corner(psi);
        let n = plane.normal.get();
        let line = (plane.origin - at).normalize();
        let turned = n + n.cross(line) * 1e-6;
        match read_corner(psi, turned) {
            Err(VertexRefusal::Section(diag)) => {
                assert_eq!(
                    diag.predicate,
                    Some(VERTEX_SECTION_SIDE_STRADDLE),
                    "{diag:?}"
                );
            }
            other => panic!("the straddle: {other:?}"),
        }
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
