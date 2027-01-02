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
//! each bound's side as [`crate::plane_side::bound_side`] reads it): a
//! face's corner holds the plane's trace where its two edges leave on
//! opposite sides of the plane, or where the corner passes the other side
//! between them ([`crate::corner_pass`]). A corner with an edge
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
//! (`VertexSectionRead::Sine`). Tangent there, the plane meets the face at
//! the vertex as far as the band tells, and its section has no end the
//! reading could place: the vertex refuses on the tangency. Past it the
//! reading divides the vertex's offset, read with the table's normal, by
//! the shallowest entered face's sine ([`ApartSine`]).

use geom_brep::ReferenceNormal;
use geom_brep::sector_shape::{CornerTurn, corner_turn, sector_arm};
use geom_core::decision::Escalation;
use geom_core::{
    Band, Decide, Decided, Indeterminate, Margin, NonzeroSign, Point3, Sign, SizedPass, UnitVec3,
    Vec3,
};

use crate::PlaneSide;
use crate::SplitReduceError;
use crate::body::Body;
use crate::chord_join::{SectionCase, WallSection, wall_section};
use crate::corner_pass::{CornerStand, sides_passed};
use crate::entity::{FaceKey, VertexKey};
use crate::link::Dir;
use crate::link::arc::{End, On, Tie, place_in, way_past};
use crate::link::forms::{OffPlane, off_plane};
use crate::live::Proven;
use crate::plane_side::{EdgeSide, EntryFault, bound_side};
use crate::sector_shape::SlitTips;
use crate::star::{Around, Bound, Corner, Datum, Orbit, Star, StarFault};
use crate::validate::decide_reported;

geom_core::decisions! {
    /// Whether a vertex on a plane is on the sections the plane cuts
    /// there.
    pub enum VertexSectionRead {
        /// The vertex is on every section.
        Side,
        /// The plane is not tangent to a face there.
        Sine,
        /// That sine's two readings disagree.
        SineStraddle,
        /// A face both of whose edges leave along the plane is along it.
        Along,
        /// That sine's two readings disagree.
        AlongStraddle,
        /// Which side of the plane an edge that leaves along it by its own
        /// reach is on at its corner's.
        Bearing,
        /// That side's two readings disagree.
        BearingStraddle,
        /// Which side of the plane a corner goes to past an edge that leaves
        /// along it.
        Sweep,
        /// That side's two readings disagree.
        SweepStraddle,
    }
}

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
    pub(crate) fn side_as<N: geom_core::Decision>(
        self,
        name: N,
        band: Band,
    ) -> Result<PlaneSide, VertexRefusal<N>> {
        let decided =
            decide_reported(name, Margin::of(self.value), band).map_err(VertexRefusal::Offset)?;
        Ok(PlaneSide::of_sign(decided.sign))
    }
}

/// Why a vertex has no verdict on a plane, by the decision that
/// refused it. `N` is the door's own reading of an offset.
#[derive(Debug)]
pub(crate) enum VertexRefusal<N: geom_core::Decision> {
    /// Its offset from the plane, or a far vertex's, lies in the band,
    /// under the door's own name: the input's.
    Offset(Escalation<N>),
    /// Its distance from a section it would end lies in the band
    /// (`VertexSectionRead::Side`): the input's.
    Section(Escalation<VertexSectionRead>),
    /// The plane is tangent to `face` at the vertex: the face's sine
    /// there reads Zero at its reach (`VertexSectionRead::Sine`), so the
    /// section has no end to read.
    Tangent {
        /// The face the plane touches.
        face: FaceKey,
        /// Its surface's kind.
        kind: geom::SurfaceKind,
    },
    /// Whether the plane is tangent to a face the section enters at the
    /// vertex is undecided (`VertexSectionRead::Sine` in band, or its
    /// straddle): the input's.
    TangencyUndecided(Escalation<VertexSectionRead>),
    /// A face the section enters has no cover to read its reach from
    /// above off.
    Reach {
        /// The face.
        face: FaceKey,
        /// Why it has none.
        why: crate::cover::FaceUncovered,
    },
    /// The split's record held no side for a far vertex the reading
    /// asked about.
    Walk(SplitReduceError),
    /// The star could not read a corner the reading asked about: its
    /// face's resolution, or its shape. Each verb maps it as its own walk's fault.
    Star(StarFault),
    /// A curved edge's side of the plane, or what the corner of `face`
    /// passes between its edges, lies in the band.
    Side {
        /// The face whose corner it is.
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
pub(crate) fn decide_vertex_on_plane<N: geom_core::Decision, T: geom_brep::ScalarLanes>(
    name: N,
    (body, tips): (&Body<T>, &SlitTips),
    (vertex, at): (VertexKey, Point3<T>),
    plane: impl FnOnce() -> Result<SectionPlane<T>, VertexRefusal<N>>,
    (offset, far): (
        Offset<T>,
        impl Fn(VertexKey) -> Result<PlaneSide, VertexRefusal<N>>,
    ),
    band: Band,
) -> Result<Decided, VertexRefusal<N>> {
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
/// Each entered face's `sin ψ` is posed first ([`ApartSine::posed`]).
/// Where every one stands apart, the reading is the vertex's offset from
/// the table's plane over the least of them, decided under
/// `VertexSectionRead::Side`: Zero is ON, a definite reading puts the
/// vertex on the side its offset's sign names (the door's normal is the
/// table's or its negation), and an in-band one escalates with the
/// door's lever.
///
/// # Errors
///
/// [`VertexRefusal`].
pub(crate) fn read_sections<N: geom_core::Decision, T: geom_brep::ScalarLanes>(
    (body, tips): (&Body<T>, &SlitTips),
    (vertex, at): (VertexKey, Point3<T>),
    plane: impl FnOnce() -> Result<SectionPlane<T>, VertexRefusal<N>>,
    (offset, on_plane, far): (
        Offset<T>,
        Decided,
        impl Fn(VertexKey) -> Result<PlaneSide, VertexRefusal<N>>,
    ),
    band: Band,
) -> Result<Decided, VertexRefusal<N>> {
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
    let mut read = Vec::new();
    for face in entered {
        if let Some(sine) = section_sine(body, (vertex, at), face, plane, band) {
            let reach = face_reach(body, face, at, band)
                .map_err(|why| VertexRefusal::Reach { face, why })?;
            read.push((face, sine, reach));
        }
    }
    let kind = |face: FaceKey| {
        body.proven_face(face)
            .surface()
            .map_or(geom::SurfaceKind::Plane, |s| s.kind())
    };
    let Some(sine) = least_posed::<N, T>(read, kind, band)? else {
        return Ok(on_plane);
    };
    let unit = plane.normal.get();
    let sense = unit.dot(offset.normal).select_le_zero(-T::one(), T::one());
    let reading = sine.divide(sense * geom::plane_offset(plane.origin, unit, at));
    decide_reported(VertexSectionRead::Side, Margin::of(reading), band)
        .map_err(VertexRefusal::Section)
}

/// The least of the entered faces' sines, each `(face, sine, reach)`
/// posed apart at its own reach ([`ApartSine::posed`]); `None` where no
/// face is read. `kind` names a face's surface for a tangency.
///
/// # Errors
///
/// [`VertexRefusal::Tangent`] or [`VertexRefusal::TangencyUndecided`] at
/// the first face whose sine does not stand apart.
fn least_posed<N: geom_core::Decision, T: Decide>(
    read: Vec<(FaceKey, T, geom_brep::LeverBounds<T>)>,
    kind: impl Fn(FaceKey) -> geom::SurfaceKind,
    band: Band,
) -> Result<Option<ApartSine<T>>, VertexRefusal<N>> {
    let mut least: Option<ApartSine<T>> = None;
    for (face, sine, reach) in read {
        let sine = ApartSine::posed(sine, reach, band).map_err(|tangent| match tangent {
            SinePose::Zero => VertexRefusal::Tangent {
                face,
                kind: kind(face),
            },
            SinePose::Undecided(diag) => VertexRefusal::TangencyUndecided(diag),
        })?;
        least = Some(least.map_or(sine, |l| l.least(sine)));
    }
    Ok(least)
}

use apart_sine::{ApartSine, SinePose};

/// The posed sine, in a module of its own so that its one constructor is
/// the pose: the field is private here, so nothing in `vertex_section`
/// builds an [`ApartSine`] without deciding it.
mod apart_sine {
    use geom_core::decision::Escalation;
    use geom_core::{Band, Decide, Margin, Sign};

    use super::VertexSectionRead;

    /// Why a section's sine did not stand apart ([`ApartSine::posed`]).
    #[derive(Debug)]
    pub(super) enum SinePose {
        /// Zero at the face's reach: the plane is tangent to the face.
        Zero,
        /// Undecided at the face's reach.
        Undecided(Escalation<VertexSectionRead>),
    }

    /// **A section's sine posed apart from its tangency**: built only by
    /// [`ApartSine::posed`], so the reading divides only by a sine decided
    /// past the band at its face's reach.
    #[derive(Clone, Copy, Debug)]
    pub(super) struct ApartSine<T>(T);

    impl<T: Decide> ApartSine<T> {
        /// `sine`, the dihedral between the plane and a face at the vertex,
        /// decided past the band levered at `lever`, the face's reach from
        /// the vertex.
        ///
        /// # Errors
        ///
        /// The [`SinePose`] where it does not stand apart.
        pub(super) fn posed(
            sine: T,
            lever: geom_brep::LeverBounds<T>,
            band: Band,
        ) -> Result<Self, SinePose> {
            let decided = geom_brep::decide_at_lever(
                (VertexSectionRead::Sine, VertexSectionRead::SineStraddle),
                lever,
                |arm| Margin::levered(sine, arm),
                band,
            )
            .map_err(SinePose::Undecided)?;
            if decided.sign == Sign::Zero {
                return Err(SinePose::Zero);
            }
            Ok(Self(sine))
        }

        /// The lesser of two posed sines.
        pub(super) fn least(self, other: Self) -> Self {
            Self(self.0.min(other.0))
        }

        /// `length` over the sine.
        pub(super) fn divide(self, length: T) -> T {
            length / self.0
        }
    }
}

/// `face`'s reach from `at`: from below, the farthest of its boundary
/// edges' reaches, each read from below (a lone vertex, a point of the
/// face too, can only lengthen it, so passing it over keeps the bound);
/// from above, its cover's far distance ([`crate::cover::face_reach_from`]).
///
/// # Errors
///
/// Why the face has no cover, where it has none.
fn face_reach<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    at: Point3<T>,
    band: Band,
) -> Result<geom_brep::LeverBounds<T>, crate::cover::FaceUncovered> {
    // cover-reader: two-sided — the entered face's cover's far distance from the vertex is the sine's lever from above, read beside the boundary's from below: a looser cover lengthens the arm, which reads a tangency Positive sooner only where the bound from below agrees
    let above = crate::cover::face_reach_from(body, face, at, band)?;
    let below = body
        .proven_face(face)
        .boundary()
        .filter_map(|member| match member {
            crate::live::BoundaryMember::Isolated { .. } => None,
            crate::live::BoundaryMember::Edge { edge, .. } => {
                // cover-reader: two-sided — each entered face's boundary edges' reaches from the vertex, read from below and folded, are the bound from below of the lever the section's sine is posed at, which acts on every sign (Zero refuses as a tangency, Positive divides); the pose reads its bounds from below and from above and acts only where they agree, so a looser cover only widens the straddle
                crate::cover::edge_reach_bounds(body, edge, at).map(|r| r.below())
            }
        })
        .reduce(geom_core::Lever::max)
        .map_or(above, |below| below.min(above));
    Ok(geom_brep::LeverBounds::Between { below, above })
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
        geom::Surface::Cone(cone) => !matches!(
            crate::face_normal::cone_point(&cone, at, band),
            Ok(crate::face_normal::ConePoint::Apex | crate::face_normal::ConePoint::NearAxis)
        ),
        geom::Surface::Cylinder { .. }
        | geom::Surface::EllipticCylinder { .. }
        | geom::Surface::Sphere { .. }
        | geom::Surface::Spheroid { .. }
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
/// a read face's corner ([`Orbit::sector`]) only where both its edges leave
/// to one strict side, so a corner or a face the trace's question does not
/// reach is never read and none of its readings can refuse the vertex.
fn entered_faces<N: geom_core::Decision, T: Decide>(
    (body, tips): (&Body<T>, &SlitTips),
    (vertex, at): (VertexKey, Point3<T>),
    plane: SectionPlane<T>,
    far: &impl Fn(VertexKey) -> Result<PlaneSide, VertexRefusal<N>>,
    band: Band,
) -> Result<Vec<FaceKey>, VertexRefusal<N>> {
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
        let [x, y] = [a, b].map(EdgeSide::class);
        let holds = match (x, y) {
            _ if crate::star::apart(x.strict(), y.strict()) => true,
            (PlaneSide::On, _) | (_, PlaneSide::On) => false,
            _ => {
                let corner = CornerAt {
                    orbit: &orbit,
                    i,
                    edges: [a, b],
                };
                corner.passes_across((body, tips), plane.normal.get(), band)?
            }
        };
        if holds {
            entered.push(face);
        }
    }
    Ok(entered)
}

/// The corner after edge `i` of `orbit`, whose two edges leave to one side of
/// the plane.
struct CornerAt<'a, T: geom_core::Real> {
    orbit: &'a Orbit<T>,
    i: usize,
    edges: [EdgeSide; 2],
}

impl<T: Decide> CornerAt<'_, T> {
    /// Whether the corner passes the other side of the plane of unit normal
    /// `normal` between its edges ([`sides_passed`]).
    fn passes_across<N: geom_core::Decision>(
        &self,
        (body, tips): (&Body<T>, &SlitTips),
        normal: Vec3<T>,
        band: Band,
    ) -> Result<bool, VertexRefusal<N>> {
        let Self { orbit, i, edges } = *self;
        let sector = orbit.sector(body, i, band).map_err(VertexRefusal::Star)?;
        let (face, arm) = (sector.face, sector.arm);
        let shape = |fault| VertexRefusal::Star(StarFault::Shape(face, fault));
        sector_arm(arm, band).map_err(shape)?;
        let StarFace::Tangent(outward) = sector.at else {
            unreachable!("a cone read at its apex is no read face")
        };
        let n = orbit.edges.len();
        let (own, next) = (&orbit.edges[i], &orbit.edges[(i + 1) % n]);
        let dirs = (own.dir, next.dir);
        let bounds = tips.bounds(orbit.vertex, face, n == 1);
        let turn = || corner_turn(dirs, arm, outward, bounds, band).map_err(shape);
        let undecided = |diag: Escalation<VertexSectionRead>| VertexRefusal::Side {
            face,
            diag: diag.erased(),
        };
        let edge = |end| match end {
            End::Out => next.dir.get(),
            End::Back => own.dir.get(),
        };
        let next_side = edges[1].class();
        let bearing = |end| {
            let names = (
                VertexSectionRead::Bearing,
                VertexSectionRead::BearingStraddle,
            );
            arm.decide_levered(names, edge(end).dot(normal), band)
                .map_err(undecided)
        };
        let sweep = |end| {
            way_past(outward.vec(), edge(end), |on| {
                let names = (VertexSectionRead::Sweep, VertexSectionRead::SweepStraddle);
                let read = arm.decide_levered_reading(names, on.dot(normal), band);
                let read = read.map_err(undecided)?;
                read.sign.nonzero().ok_or_else(|| {
                    undecided(geom_core::k_stats::gate_rejection(
                        VertexSectionRead::Sweep,
                        read,
                        band,
                        SizedPass::NonZero,
                    ))
                })
            })
        };
        let sides = sides_passed(
            edges,
            || {
                let sine = outward.vec().cross(normal).norm();
                let names = (VertexSectionRead::Along, VertexSectionRead::AlongStraddle);
                match arm.decide_levered(names, sine, band).map_err(undecided)? {
                    Sign::Positive | Sign::Negative => return Ok(CornerStand::Across),
                    Sign::Zero => {}
                }
                // The plane is the face's tangent plane, and the face bends off it.
                let bends = off_plane(UnitVec3::along(normal), sector.bend, sector.seam, band)
                    .map_err(|why| VertexRefusal::Side {
                        face,
                        diag: why.erased(),
                    })?
                    .unwrap_or_else(|| unreachable!("a read face has an implicit form"));
                Ok(CornerStand::Along(match bends {
                    OffPlane::Same => PlaneSide::On,
                    OffPlane::Clear(side) | OffPlane::Touch(side) => match side {
                        NonzeroSign::Positive => PlaneSide::Above,
                        NonzeroSign::Negative => PlaneSide::Below,
                    },
                    OffPlane::Cross(lines) => {
                        let whole = matches!(turn()?, CornerTurn::Whole);
                        let at = |u| Dir::at(u, geom_brep::LeverBounds::Exact(sector.seam));
                        let arc = (at(next.dir), at(own.dir), whole.then_some(Tie::FullTurn));
                        let p = body.resolve_vertex_point(orbit.vertex, Proven);
                        // One in band of an edge counts as inside. The plane is
                        // tangent to the face at the corner's arm, so where that
                        // ray is off the corner the vertex is held to one section
                        // more than its own: at the face's reach the sine is in
                        // band, and refuses it, or else stands apart and asks it to
                        // be nearer to the plane than the others do.
                        let inside = |&ray: &UnitVec3<T>| {
                            let on = place_in(p, outward.vec(), arc, at(ray), band);
                            !matches!(on, Ok(On::Off | On::Out | On::Back | On::Ends))
                        };
                        let rays = lines.into_iter().flat_map(|u| [u, u.reversed()]);
                        return Ok(CornerStand::Lines {
                            from: next_side,
                            inside: rays.filter(inside).count(),
                        });
                    }
                }))
            },
            bearing,
            sweep,
            turn,
        )?;
        Ok(!sides.is_empty())
    }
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
    use crate::bound_side::Side;
    use crate::construction::{FaceSurface, MevSite};
    use geom_core::Tol;

    /// A needle cone's one face, of half-angle 0.01 about `+z` from the
    /// origin, holding one edge from a vertex a band's width off the axis
    /// at `z = 1e-5`, well off the apex, out along its ruling to `z = 1`.
    fn near_axis_strut() -> (Body<f64>, VertexKey, VertexKey, FaceKey) {
        let alpha: f64 = 0.01;
        let at = |z: f64| Point3::new(z * alpha.tan(), 0.0, z);
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(at(1e-5), geom_brep::FaceSense::ALONG).unwrap();
        body.set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: geom::Surface::Cone(geom::Cone::at_apex(
                    geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                    geom::ConeSlope::fixture_half_angle(alpha),
                )),
                sense: geom_brep::FaceSense::ALONG,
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
                normal: UnitVec3::new(n, geom_core::test_support::StandIn::Reading, band).unwrap(),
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
            VertexSectionRead::Side,
            (&body, &SlitTips::of(&body)),
            (vertex, p),
            plane,
            (offset, far),
            band,
        )
        .unwrap();
        assert_eq!(decided.sign, Sign::Zero, "ON, as the offset reads it");
    }

    /// The wall of the cylinder of radius `r` over azimuth `[0, 1]` and
    /// height `[0, r]` as a sheet, its corner vertex at `(r, 0, 0)`, and
    /// the plane through that corner at dihedral `psi` to the wall, tilted
    /// `45°` about the wall's normal so its trace enters the wall between
    /// the corner's rim (below it) and its strut (above it). The plane's
    /// origin stands `r` along it from the corner.
    fn wall_corner(psi: f64, r: f64) -> (Body<f64>, VertexKey, Point3<f64>, SectionPlane<f64>) {
        use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet};
        let mut body = Body::<f64>::new();
        cyl_wall_sheet(
            &mut body,
            CylFrame::canonical(r),
            (0.0, 1.0),
            (0.0, r),
            Tol::witness(),
        );
        let at = Point3::new(r, 0.0, 0.0);
        let vertex = body
            .vertex_points()
            .find(|&(_, p)| (p - at).norm() < 1e-12 * r)
            .map(|(v, _)| v)
            .expect("the sheet's corner");
        let b = core::f64::consts::FRAC_PI_4;
        let n = Vec3::new(psi.cos(), -psi.sin() * b.sin(), psi.sin() * b.cos());
        let along = Vec3::new(0.0, b.cos(), b.sin());
        let band = Band::new(1e-9, 1e-8).unwrap();
        let plane = SectionPlane {
            origin: at + along * r,
            normal: UnitVec3::new(n, geom_core::test_support::StandIn::Reading, band).unwrap(),
            reference: ReferenceNormal::of_split_plane(n),
        };
        (body, vertex, at, plane)
    }

    /// The corner of [`wall_corner`] at `delta` along the plane's normal
    /// read against its plane through a door whose normal is `sense`
    /// times the table's.
    fn read_corner(
        psi: f64,
        r: f64,
        delta: f64,
        sense: f64,
    ) -> Result<Decided, VertexRefusal<VertexSectionRead>> {
        let (body, vertex, at, mut plane) = wall_corner(psi, r);
        plane.origin = plane.origin + plane.normal.get() * delta;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let on_plane = decide_reported(VertexSectionRead::Side, Margin::of(0.0), band).unwrap();
        let far = |v: VertexKey| {
            let q = body.resolve_vertex_point(v, crate::live::Proven);
            Offset::of(plane.origin, plane.normal.get(), q).side_as(VertexSectionRead::Side, band)
        };
        let offset = Offset::of(plane.origin, plane.normal.get() * sense, at);
        read_sections(
            (&body, &SlitTips::of(&body)),
            (vertex, at),
            || Ok(plane),
            (offset, on_plane, far),
            band,
        )
    }

    /// **A section's sine is posed at the wall's reach before the offset
    /// is divided by it.** On a wall of radius `100`, whose reach from the
    /// corner is about `140`, `sin ψ = 3·10ε/140` stands apart and the
    /// corner reads ON; at a unit lever, or at a tenth of the reach, it
    /// would read tangent and refuse.
    #[test]
    fn a_sections_sine_is_posed_at_the_walls_reach() {
        for (r, psi) in [(1.0, 0.3f64.asin()), (100.0, (3e-8 / 140.0f64).asin())] {
            let decided =
                read_corner(psi, r, 0.0, 1.0).unwrap_or_else(|e| panic!("r {r} ψ {psi:e}: {e:?}"));
            assert_eq!(decided.sign, Sign::Zero, "r {r} ψ {psi:e}: ON");
        }
    }

    /// **The pose reads the reach it is handed, far from a unit length
    /// either way** ([`ApartSine::posed`]): `sin ψ = 2.1e-10` stands apart
    /// at a reach of `[100, 140]` and `3e-8` is tangent at `[0.01, 0.014]`,
    /// where a unit lever reads each the other way.
    #[test]
    fn a_sines_pose_reads_its_reach_either_way() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let reach = |below: f64, above: f64| geom_brep::LeverBounds::Between {
            below: geom_core::test_support::fixture_lever(below),
            above: geom_core::test_support::fixture_lever(above),
        };
        assert!(
            ApartSine::posed(2.1e-10, reach(100.0, 140.0), band).is_ok(),
            "long reach"
        );
        assert!(
            matches!(
                ApartSine::posed(3e-8, reach(0.01, 0.014), band),
                Err(SinePose::Zero)
            ),
            "short reach"
        );
    }

    /// **The reading is the table's offset, signed by the door's normal.**
    /// The corner `3ε·sin ψ` above the plane at `sin ψ = 0.3` reads `3ε`
    /// off the section, Positive through a door whose normal is the
    /// table's and Negative through one whose normal is its negation.
    #[test]
    fn the_reading_is_signed_by_the_doors_normal() {
        let psi = 0.3f64.asin();
        let delta = -3e-8 * psi.sin();
        for (sense, want) in [(1.0, Sign::Positive), (-1.0, Sign::Negative)] {
            let got =
                read_corner(psi, 1.0, delta, sense).unwrap_or_else(|e| panic!("{sense}: {e:?}"));
            assert_eq!(
                got.sign, want,
                "the door's normal {sense} times the table's"
            );
        }
    }

    /// **Every entered face's sine is posed, not only the first's**: two
    /// faces, the first apart at its reach and the second Zero at its,
    /// refuse as a tangency at the second; in the other order, at the
    /// second again.
    #[test]
    fn every_entered_faces_sine_is_posed() {
        let key = |n: u64| FaceKey::from(slotmap::KeyData::from_ffi((1 << 32) | n));
        let band = Band::new(1e-9, 1e-8).unwrap();
        let reach = geom_brep::LeverBounds::Between {
            below: geom_core::test_support::fixture_lever(1.0),
            above: geom_core::test_support::fixture_lever(2.0),
        };
        let (apart, tangent) = ((key(1), 0.3, reach), (key(2), 1e-12, reach));
        for faces in [vec![apart, tangent], vec![tangent, apart]] {
            let got =
                least_posed::<VertexSectionRead, _>(faces, |_| geom::SurfaceKind::Torus, band);
            assert!(
                matches!(got, Err(VertexRefusal::Tangent { face, .. }) if face == key(2)),
                "{got:?}"
            );
        }
        let both = least_posed::<VertexSectionRead, _>(
            vec![apart, (key(3), 0.1, reach)],
            |_| geom::SurfaceKind::Torus,
            band,
        )
        .unwrap()
        .expect("two faces read");
        assert_eq!(both.divide(1.0), 10.0, "the least of the two sines");
    }

    /// `surface`'s one face, holding one edge: the arc of the circle about
    /// `about`, along `axis` of its plane, from the point `(2, 0, 0)` over a
    /// half radian. The corner there is a whole turn. Whether the plane through
    /// the point of unit normal `n` enters it.
    fn enters(
        surface: geom::Surface<f64>,
        (about, axis): (Point3<f64>, Vec3<f64>),
        n: Vec3<f64>,
    ) -> Result<bool, VertexRefusal<VertexSectionRead>> {
        let tol = Tol::witness();
        let at = Point3::new(2.0, 0.0, 0.0);
        let out = at - about;
        let circle = geom::Curve3::circle(
            about,
            axis,
            geom_core::Size::fixture(out.norm()),
            out.normalize(),
        );
        let arc = geom_brep::EdgeCurveSpec::arc_of_circle(
            geom_brep::StatedCurve::new(circle.clone()),
            0.0,
            0.5,
        )
        .unwrap();
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(at, geom_brep::FaceSense::ALONG).unwrap();
        body.set_face_surface(
            seed.face,
            FaceSurface::New {
                surface,
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        let lone = MevSite::Lone {
            r#loop: seed.r#loop,
        };
        body.mev(lone, circle.eval(0.5), arc, tol).unwrap();
        let band = Band::linear(tol).unwrap();
        let plane = SectionPlane {
            origin: at,
            normal: UnitVec3::new(n, geom_core::test_support::StandIn::Reading, band).unwrap(),
            reference: ReferenceNormal::of_split_plane(n),
        };
        let far = |_| -> Result<PlaneSide, _> { panic!("no line edge leaves the vertex") };
        let tips = SlitTips::of(&body);
        entered_faces((&body, &tips), (seed.vertex, at), plane, &far, band)
            .map(|faces| faces == [seed.face])
    }

    /// **A plane tangent to a wall at a vertex is taken to enter it where the
    /// wall leaves the plane both ways, and nowhere else**: on the inner side of
    /// a ring, whichever way its one edge there bends, and not on its outer side,
    /// a ball or a rod, which stay on one side. Either normal of the plane reads
    /// alike. A plane that crosses the wall enters it, the edge along their line
    /// or off it. Red where the wall's two bends are read as one, or the corner's
    /// width is not asked.
    #[test]
    fn a_tangent_plane_enters_a_wall_that_leaves_it_both_ways() {
        let tol = Tol::witness();
        let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        let o = Point3::origin();
        let frame = |at| geom::Frame::new(at, z, x);
        let ring = |at, major| geom::Surface::Torus {
            frame: frame(at),
            ring: geom::RingTorus::fixture(major, 1.0, tol),
        };
        let radius = geom::Radius::fixture(2.0, tol);
        let ball = geom::Surface::Sphere {
            frame: frame(o),
            radius,
        };
        let rod = geom::Surface::Cylinder {
            frame: frame(o),
            radius,
        };
        // The equator, and the tube's circle through the point.
        let equator = (o, z);
        let tube = |x| (Point3::new(x, 0.0, 0.0), y);
        // About the origin with a tube of radius 1 the point is on the inner side
        // of a ring of radius 3; of one about `(-1, 0, 0)` of radius 2, the outer.
        let away = (Point3::new(-1.0, 0.0, 0.0), z);
        let rows = [
            ("a ring's inner side, along it", ring(o, 3.0), equator, true),
            (
                "a ring's inner side, round it",
                ring(o, 3.0),
                tube(3.0),
                true,
            ),
            (
                "a ring's outer side, along it",
                ring(away.0, 2.0),
                away,
                false,
            ),
            (
                "a ring's outer side, round it",
                ring(away.0, 2.0),
                tube(1.0),
                false,
            ),
            ("a ball", ball, equator, false),
            ("a rod", rod, equator, false),
        ];
        for (name, wall, edge, tangent) in rows {
            for sign in [1.0, -1.0] {
                let read = |n: Vec3<f64>| enters(wall.clone(), edge, n.normalize() * sign);
                let got = read(x).unwrap();
                assert_eq!(got, tangent, "{name}, tangent, {sign}");
                for n in [x + y, x + z, x - z, y + z] {
                    assert!(read(n).unwrap(), "{name}, across along {n:?}, {sign}");
                }
            }
        }
    }

    /// **A corner of two edges on one side of the plane, one of them along it,
    /// is entered where its face goes over the plane between them.** On a rod
    /// of radius 2 about `z`, at `(2, 0, 0)`, one edge goes round it and bends
    /// under the plane through that edge's tangent, and the other goes straight
    /// down. The quarter turn between them stays under the plane and the three
    /// quarters pass over it, by either normal of the plane. Red where the side
    /// that a face goes to past an edge along the plane is taken the other way.
    #[test]
    fn a_corner_beside_an_edge_along_the_plane_is_entered_where_it_goes_over() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let at = Point3::new(2.0, 0.0, 0.0);
        let (x, z) = (Vec3::unit_x(), Vec3::unit_z());
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(at, geom_brep::FaceSense::ALONG).unwrap();
        let surface = geom::Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), z, x),
            radius: geom::Radius::fixture(2.0, tol),
        };
        let sense = geom_brep::FaceSense::ALONG;
        body.set_face_surface(seed.face, FaceSurface::New { surface, sense })
            .unwrap();
        let circle = geom::Curve3::circle(Point3::origin(), z, geom_core::Size::fixture(2.0), x);
        let arc = geom_brep::EdgeCurveSpec::arc_of_circle(
            geom_brep::StatedCurve::new(circle.clone()),
            0.0,
            0.5,
        )
        .unwrap();
        let lone = MevSite::Lone {
            r#loop: seed.r#loop,
        };
        let round = body.mev(lone, circle.eval(0.5), arc, tol).unwrap();
        let down = at - z;
        let line = geom_brep::EdgeCurveSpec::line_between(at, down);
        let beside = MevSite::Fan {
            he1: round.he_plus,
            he2: round.he_plus,
        };
        body.mev(beside, down, line, tol).unwrap();
        let orbit = Orbit::of(&body, seed.vertex).unwrap();
        assert_eq!(orbit.edges.len(), 2, "the two edges");
        let tips = SlitTips::of(&body);
        for sign in [1.0, -1.0] {
            let n = (x + z).normalize() * sign;
            let (side, class) = if sign > 0.0 {
                (Side::Below, PlaneSide::Below)
            } else {
                (Side::Above, PlaneSide::Above)
            };
            for i in 0..2 {
                let edge = |k: usize| {
                    let round = orbit.edges[k % 2].dir.get().dot(z).abs() < 0.5;
                    if round {
                        EdgeSide::Held(class)
                    } else {
                        EdgeSide::Off(side)
                    }
                };
                let edges = [edge(i), edge(i + 1)];
                let corner = CornerAt {
                    orbit: &orbit,
                    i,
                    edges,
                };
                let over = corner
                    .passes_across::<VertexSectionRead>((&body, &tips), n, band)
                    .unwrap();
                // The face runs counterclockwise from the next edge to the
                // corner's own, so from the round edge to the one down it is
                // three quarters.
                assert_eq!(
                    over,
                    matches!(edges[1], EdgeSide::Held(_)),
                    "corner {i}, {sign}"
                );
            }
        }
    }

    /// **A line along which a wall crosses its tangent plane counts as inside a
    /// corner that its ray is in band of.** On the inner side of a ring of radius 3
    /// and tube 1 the wall crosses the plane tangent to it along two lines, each
    /// `atan √½` off the equator. A corner of under half a turn has its one edge short
    /// of such a line by three of the band's zeros and its other well inside it, and
    /// both under the plane by their own bends. It is entered, and it is not where the
    /// edge stops well short of the line. Red where a ray that is not told from an edge
    /// is taken to be outside.
    #[test]
    fn a_crossing_line_in_band_of_an_edge_counts_as_inside() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let at = Point3::new(2.0, 0.0, 0.0);
        let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        let line = 0.5f64.sqrt().atan();
        for (short, entered) in [(3.0 * band.zero(), true), (0.2, false)] {
            let mut body = Body::<f64>::new();
            let sense = geom_brep::FaceSense::ALONG;
            let seed = body.mvfs(at, sense).unwrap();
            let surface = geom::Surface::Torus {
                frame: geom::Frame::new(Point3::origin(), z, x),
                ring: geom::RingTorus::fixture(3.0, 1.0, tol),
            };
            body.set_face_surface(seed.face, FaceSurface::New { surface, sense })
                .unwrap();
            let lone = MevSite::Lone {
                r#loop: seed.r#loop,
            };
            let ends = [line - short, 0.1 - line].map(|a| at + y * a.cos() + z * a.sin());
            let first = body.mev_line(lone, ends[0], tol).unwrap();
            let beside = MevSite::Fan {
                he1: first.he_plus,
                he2: first.he_plus,
            };
            body.mev_line(beside, ends[1], tol).unwrap();
            let orbit = Orbit::of(&body, seed.vertex).unwrap();
            let tips = SlitTips::of(&body);
            // The ring's material is on the far side of the wall from its axis.
            let turns = |i: usize| {
                let (own, next) = (orbit.edges[i].dir.get(), orbit.edges[1 - i].dir.get());
                next.cross(own).dot(-x) > 0.0
            };
            let i = (0..2).find(|&i| turns(i)).expect("one corner is narrow");
            let corner = CornerAt {
                orbit: &orbit,
                i,
                edges: [EdgeSide::Held(PlaneSide::Below); 2],
            };
            let got = corner.passes_across::<VertexSectionRead>((&body, &tips), x, band);
            assert_eq!(got.unwrap(), entered, "{short:e} short of the line");
        }
    }
}
