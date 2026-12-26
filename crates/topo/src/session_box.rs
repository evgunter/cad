//! **The session box** (D4 ¶4; `crates/geom-core/README.md`, "The
//! session box"): one predicate over the region a body occupies. The box
//! bounds each coordinate
//! (`[tolerance.units]`), so it is a cube, and the measure is the
//! largest `|coordinate|`. Once the box holds the region, each face's
//! and each certified edge's carrier is asked its stored extent against
//! the session box scaled by the run's rounding reach over its diagonal
//! ([`faces_past_reach`]; "Stored lengths").
//!
//! **A finish asks the covers that it makes for its body's boxes first**
//! ([`within_its_boxes`]; [`crate::face_boxes::Finishing`]), and where they
//! show the body in the box, nothing more is read of the region. Where they
//! do not, and at every other door, the region is read two ways, by the one
//! fold [`reach_of`] over the body's vertices, edges and faces as they
//! stand:
//!
//! - **From outside, by its cover**: each face's region bounded by its
//!   carrier and its boundary alone (`cover::face_cover_unproven`, which
//!   reads no decision). Only where that reaches past the box, each face's
//!   own cover (`cover::face_cover`, its proven constraints met in), and
//!   toward each face of the box that cover passes, the lesser of its
//!   reach and the face's support that way (`cover::face_reach_along`).
//!   A face with no cover is a region the box cannot bound.
//! - **From inside, by points known to lie on it**: each vertex, each
//!   certified edge's own points over its span, toward each face of
//!   the box (`geom_brep::edge_coordinate_along_below`, exact on lines
//!   and on every conic arc, a circle's or an ellipse's, whose cover's
//!   box is its own coordinate range), and each face's points where its
//!   extremes need not be on its boundary (`cover::face_extreme_points`,
//!   each placed on the face).
//!
//! A body is in the box only where that outside bound is
//! (`geom_brep::SessionBoxRead::Reach`). Where the bound reaches past it, a body with a
//! point past it is refused as past the box (`geom_brep::SessionBoxRead::Point`,
//! [`ValidationError::OutsideSessionBox`]); one whose bound alone reaches
//! past it is refused as a limit
//! ([`ValidationError::SessionBoxUnshown`],
//! [`ValidationError::SessionBoxUncovered`]). The finished-body gate,
//! tier 3′, every move's image and the door that places a body
//! ([`in_session_box_at`]) all ask it, the gate and tier 3′ before
//! their checks: each refusal is reported alone, a face with no cover
//! with the cover's own refusal.
//!
//! **What is decided before the box admits.** Stage 1, the carriers and
//! boundaries, decides nothing but its own margin. Stage 3, the points on
//! the body, admits nothing: it chooses which refusal. Stage 2 admits on
//! each face's own cover and support, and a finish on the covers alone,
//! which is stage 2's reading before any support narrows a wall: so it
//! admits no body that stage 2 refuses. A cover's proven
//! constraints rest on band decisions taken on the face's own data:
//! lengths read as their own margins (a vertex's distance from a cone's
//! apex, a corner's station along a cone's axis, a torus's radii), the
//! chart walk's rows levered at their carrier, a sphere's seam levered at
//! its ball, and the placements of its carrier's crests, which stage 3
//! takes too, lengths (a crest's distance off the carrier, off each
//! edge). None of them is levered at the session box's extent, which only
//! this module's own decisions read. Every datum they read lies in the
//! face's stage-1 region, so a verdict among them is sound wherever that
//! region's reach is within the run's rounding reach
//! (`Tolerance::rounding_reach`, at least the box's diagonal). A face
//! whose carrier's stored extent is past the scaled box is refused by
//! name, a limit of the kernel ([`faces_past_reach`]; the geom-core
//! README, "Stored lengths"); a carrier held about a point of its piece
//! is asked that point alone, and a cone's apex is not asked. The rest of
//! the residue is `work/oneround/the-session-boxs-undecided-margins-admit.md`'s.

use geom::Surface;
use geom::cover::{BoxAxes, Cover};
use geom_brep::session_box::{BoxReach, BoxRefusal, cover_reach};
use geom_core::{Band, Decide, Point3};
use slotmap::SecondaryMap;

use crate::body::Body;
use crate::cover::EdgeUncovered;
use crate::entity::{EdgeKey, FaceKey};
use crate::face_boxes::Subject;
use crate::validate::ValidationError;

/// **One axis of the world**, as a face of the session box is named.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BoxAxis {
    /// `x`.
    X,
    /// `y`.
    Y,
    /// `z`.
    Z,
}

/// **One face of the session box**: an axis, and which end of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BoxWall {
    /// The axis the face is square to.
    pub axis: BoxAxis,
    /// Whether the face is at the axis's positive end.
    pub positive: bool,
}

impl BoxWall {
    /// The six faces, `+x`, `-x`, `+y`, `-y`, `+z`, `-z`.
    pub const ALL: [Self; 6] = [
        Self::of(BoxAxis::X, true),
        Self::of(BoxAxis::X, false),
        Self::of(BoxAxis::Y, true),
        Self::of(BoxAxis::Y, false),
        Self::of(BoxAxis::Z, true),
        Self::of(BoxAxis::Z, false),
    ];

    const fn of(axis: BoxAxis, positive: bool) -> Self {
        Self { axis, positive }
    }

    /// Its place in [`Self::ALL`].
    const fn slot(self) -> usize {
        let first = match self.axis {
            BoxAxis::X => 0,
            BoxAxis::Y => 2,
            BoxAxis::Z => 4,
        };
        if self.positive { first } else { first + 1 }
    }

    /// A point's coordinate toward this face: its own along the axis, or
    /// that negated at the negative end.
    fn along<T: Decide>(self, p: Point3<T>) -> T {
        let c = match self.axis {
            BoxAxis::X => p.x,
            BoxAxis::Y => p.y,
            BoxAxis::Z => p.z,
        };
        if self.positive { c } else { -c }
    }

    /// The unit direction toward this face: [`Self::along`] is a point's
    /// coordinate along it.
    fn outward<T: Decide>(self) -> geom_core::Vec3<T> {
        let axis = match self.axis {
            BoxAxis::X => geom_core::Vec3::unit_x(),
            BoxAxis::Y => geom_core::Vec3::unit_y(),
            BoxAxis::Z => geom_core::Vec3::unit_z(),
        };
        if self.positive { axis } else { -axis }
    }
}

impl core::fmt::Display for BoxWall {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let sign = if self.positive { '+' } else { '-' };
        let axis = match self.axis {
            BoxAxis::X => 'x',
            BoxAxis::Y => 'y',
            BoxAxis::Z => 'z',
        };
        write!(f, "{sign}{axis}")
    }
}

/// **A face of the session box a body reaches past, and by how much**:
/// the box's decision on that face, its margin the box's extent less the
/// body's farthest coordinate toward it (negative). A reporting value: it
/// says which way the body went out, since a refused body is not drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PastWall {
    /// The face.
    pub wall: BoxWall,
    /// The box's extent less the reach toward it, metres (negative).
    pub margin: geom_core::MarginDiag,
}

/// **Every face of the session box a body reaches past**, in
/// [`BoxWall::ALL`]'s order: never empty.
#[derive(Clone, Debug, PartialEq)]
pub struct PastWalls(Vec<PastWall>);

impl PastWalls {
    /// The faces, `None` where there are none.
    #[must_use]
    pub fn new(walls: Vec<PastWall>) -> Option<Self> {
        (!walls.is_empty()).then_some(Self(walls))
    }

    /// Each face, in [`BoxWall::ALL`]'s order.
    pub fn iter(&self) -> impl Iterator<Item = &PastWall> {
        self.0.iter()
    }
}

impl core::fmt::Display for PastWalls {
    /// "+x by 40 m, -y by 3 m": each face, and how far past it.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        for (i, past) in self.0.iter().enumerate() {
            let join = if i == 0 { "" } else { ", " };
            write!(
                f,
                "{join}{} by {} m",
                past.wall,
                past.margin.readable_below_zero()
            )?;
        }
        Ok(())
    }
}

/// **Where the session box found a body past it**
/// ([`crate::ValidationError::OutsideSessionBox`],
/// [`crate::ValidationError::SessionBoxUnshown`]): the faces it reaches
/// past, and whether a point of the body was shown past them or only the
/// kernel's bound on its faces reaches there.
#[derive(Clone, Debug, PartialEq)]
pub enum BoxFinding {
    /// A point known to lie on the body is past these faces.
    Outside(PastWalls),
    /// The kernel's bound on the body's faces reaches past these faces,
    /// and no point it reads on the body does: the body may lie inside.
    Unshown(PastWalls),
}

impl BoxFinding {
    /// The faces the body, or the kernel's bound on it, reaches past.
    #[must_use]
    pub fn walls(&self) -> &PastWalls {
        match self {
            Self::Outside(walls) | Self::Unshown(walls) => walls,
        }
    }

    /// The finding, as the gate reports it.
    #[must_use]
    pub fn into_finding(self) -> ValidationError {
        match self {
            Self::Outside(walls) => ValidationError::OutsideSessionBox { walls },
            Self::Unshown(walls) => ValidationError::SessionBoxUnshown { walls },
        }
    }
}

impl core::fmt::Display for BoxFinding {
    /// What the box found, with no recourse: the recourse is the door's
    /// that put the body there.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let extent = geom_core::tolerance::SESSION_BOX_EXTENT;
        match self {
            Self::Outside(walls) => write!(
                f,
                "the body reaches past the {extent:e} m session box ({walls}), which no \
                 coordinate of a model may exceed (D4 ¶4)"
            ),
            Self::Unshown(walls) => write!(
                f,
                "the kernel's bound on the body's faces reaches past the {extent:e} m session \
                 box ({walls}), though no point read on the body does: the body may lie inside \
                 it, and a tighter bound is not built yet"
            ),
        }
    }
}

impl crate::NotFinished {
    /// **The box's finding, where it is all this refusal holds**: a body
    /// or its cover past the session box, reported alone. Otherwise the
    /// refusal itself, a face with no cover among it, whose recourse is
    /// its cause's.
    ///
    /// # Errors
    ///
    /// The refusal, unchanged, where it holds anything else.
    pub fn into_box_finding(self) -> Result<BoxFinding, Self> {
        match self.as_slice() {
            [
                ValidationError::OutsideSessionBox { .. }
                | ValidationError::SessionBoxUnshown { .. },
            ] => match self.into_findings().pop() {
                Some(ValidationError::OutsideSessionBox { walls }) => {
                    Ok(BoxFinding::Outside(walls))
                }
                Some(ValidationError::SessionBoxUnshown { walls }) => {
                    Ok(BoxFinding::Unshown(walls))
                }
                _ => unreachable!("the one finding was matched above"),
            },
            _ => Err(self),
        }
    }
}

/// **A body's farthest coordinate toward each face of the session box**
/// ([`BoxWall::ALL`]'s order), each never below zero: the per-face read
/// of a reach the box's refusal reports.
#[derive(Clone, Copy, Debug)]
struct Walls<T>([T; 6]);

impl<T: Decide> Walls<T> {
    fn zero() -> Self {
        Self([T::zero(); 6])
    }

    fn by(f: impl Fn(BoxWall) -> T) -> Self {
        Self(BoxWall::ALL.map(f))
    }

    fn of_point(p: Point3<T>) -> Self {
        Self::by(|w| w.along(p))
    }

    /// The farthest of a world box's two corners toward each face.
    fn of_box((lo, hi): (Point3<T>, Point3<T>)) -> Self {
        Self::by(|w| w.along(lo).max(w.along(hi)))
    }

    fn max(self, other: Self) -> Self {
        let (a, b) = (self.0, other.0);
        Self(core::array::from_fn(|i| a[i].max(b[i])))
    }

    /// The farthest toward any face: the largest `|coordinate|`.
    #[cfg(test)]
    fn farthest(self) -> T {
        self.0.into_iter().fold(T::zero(), T::max)
    }
}

/// The box decided face by face, as it bounds each coordinate: the
/// session box's one rule ([`geom_brep::session_box::region_in_box`]) read
/// per face, so each refusal says which faces it reaches past.
impl<T: Decide> BoxReach for Walls<T> {
    type Past = PastWalls;

    /// **The faces `name`'s decision finds definitely past**, each with
    /// its margin. `None` where none is.
    fn past_the_box<N: geom_core::decision::Names>(self, name: N, band: Band) -> Option<PastWalls> {
        PastWalls::new(
            BoxWall::ALL
                .into_iter()
                .zip(self.0)
                .filter_map(|(wall, reach)| {
                    geom_brep::session_box::past_the_box_as(name, reach, band)
                        .map(|margin| PastWall { wall, margin })
                })
                .collect(),
        )
    }

    fn reads_finite(&self) -> bool {
        self.0.iter().all(|&x| x.is_bounded())
    }
}

/// **`body`'s largest `|coordinate|`, bounded from below**: each vertex's
/// point and each certified edge's largest `|coordinate|` over its own
/// span, every one a coordinate of a point of the body. The fold's
/// inside read of the vertices and edges ([`Reads::points`]).
#[cfg(test)]
fn body_reach<T: geom_brep::ScalarLanes>(body: &Body<T>) -> T {
    unmoved_reads(body, edge_cover_where).points.farthest()
}

/// **What the one fold reads of a body as it stands.**
#[derive(Clone, Debug)]
struct Reads<T> {
    /// The farthest coordinate toward each face of the box of points
    /// known to lie on the body: its vertices and its certified edges'
    /// own points.
    points: Walls<T>,
    /// The largest `|coordinate|` of its vertices and of each face's
    /// region bounded by its carrier and boundary alone; every face with
    /// no such cover where one has none.
    cover: Result<T, Vec<(FaceKey, crate::cover::FaceUncovered)>>,
}

/// [`reach_of`] over the body as it stands, each edge's cover read by
/// `cover_of_edge`: no map, so nothing refuses.
fn unmoved_reads<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    cover_of_edge: impl Fn(
        &geom_brep::EdgeCurve<T>,
        (Point3<T>, Point3<T>),
    ) -> Result<Cover<T>, EdgeUncovered>,
) -> Reads<T> {
    match reach_of::<T, core::convert::Infallible>(
        body,
        |p| p,
        |_| Ok(None),
        |_| Ok(None),
        cover_of_edge,
    ) {
        Ok(reads) => reads,
        Err(never) => match never {},
    }
}

/// **[`Reads`] of `body` where it stands under `motion`**, the body
/// unmoved: the one fold over the data `transform::map_isometry`
/// writes into the image. Each vertex's point goes through the motion's
/// affine; each certified edge's stored carrier through `map_carrier_stretched`,
/// its reading over its span re-taken on the image
/// (`EdgeCurve::carried`); its two ends through the affine; each face's
/// carrier through `transform::surface_at`. So it reads the image's own
/// quantities, from the image's own data, which a placement holds
/// without building the image.
///
/// # Errors
///
/// A carrier the motion does not map ([`crate::TransformError`]), which
/// the image's map refuses too.
fn reads_at<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    motion: &geom_core::RigidMotion<T>,
) -> Result<Reads<T>, crate::TransformError> {
    let iso = crate::Isometry::Proper(*motion);
    let map = iso.to_affine();
    reach_of(
        body,
        |p| map.transform_point(p),
        |curve| placed_edge(&iso, curve).map(Some),
        |surface| crate::transform::surface_at(motion, surface).map(Some),
        edge_cover_where,
    )
}

/// **An edge where it stands under `iso`, as the image holds it**: its
/// stored carrier mapped (`map_carrier_stretched`) and its reading over
/// its span, stretched as the map stretched the carrier's parameter,
/// re-taken on the image (`EdgeCurve::carried`), as
/// `transform::map_isometry` writes it. On a periodic cubic the reading
/// is a clamped view of the loop, and mapping that view instead rounds
/// differently. Only the carrier and its reading are read off it: the
/// description and authority are the source's, unmapped.
///
/// # Errors
///
/// A carrier the motion does not map.
fn placed_edge<T: Decide>(
    iso: &crate::Isometry<T>,
    curve: &geom_brep::EdgeCurve<T>,
) -> Result<geom_brep::EdgeCurve<T>, crate::TransformError> {
    let (carrier, stretch) = crate::transform::map_carrier_stretched(iso, curve.stored_carrier())?;
    Ok(curve.carried(
        geom_brep::StatedCurve::new(carrier),
        stretch,
        curve.description().clone(),
        curve.authority(),
    ))
}

/// **One edge's cover where it stands**, off its two ends as they stand:
/// a line's segment between them, a curve's carrier over its span hulled
/// with them (`cover::edge_cover_over`, the image's `Body::edge_cover`).
fn edge_cover_where<T: Decide>(
    curve: &geom_brep::EdgeCurve<T>,
    ends: (Point3<T>, Point3<T>),
) -> Result<Cover<T>, EdgeUncovered> {
    // cover-reader: refuses — each edge's cover with its ends as they stand (as stored, or as the image holds them under a motion): read from below on lines and conic arcs, where its box is the edge's own coordinate range, so a point past the box is a true point; elsewhere the edge's samples are read and the cover only bounds its faces' hulls from above, where a looser one refuses a body in the box as a limit, never as past it
    crate::cover::edge_cover_over(curve.carrier(), curve.cover_span(), ends)
}

/// **The one reach fold**, over the body's data as `place`, `curve_of`
/// and `surface_of` carry it into the space it is read in: each vertex's
/// placed point; each certified edge's cover `cover_of_edge` of the edge
/// with its two placed ends ([`edge_cover_where`] in every caller but a
/// row's), and its farthest coordinate toward each face of the box over
/// its span, read from below off it (`geom_brep::edge_coordinate_along_below`); and each face's
/// region bounded by its placed carrier and its boundary, the hull of
/// those edges' covers and its placed points
/// (`cover::face_cover_unproven`). `curve_of` and `surface_of` give the
/// carrier as it stands there, or `None` where it stands as stored. An
/// edge with no cover reads its own sampled points, so one missing
/// reading never silences the rest of the body.
fn reach_of<T: geom_brep::ScalarLanes, E>(
    body: &Body<T>,
    place: impl Fn(Point3<T>) -> Point3<T>,
    curve_of: impl Fn(&geom_brep::EdgeCurve<T>) -> Result<Option<geom_brep::EdgeCurve<T>>, E>,
    surface_of: impl Fn(&Surface<T>) -> Result<Option<Surface<T>>, E>,
    cover_of_edge: impl Fn(
        &geom_brep::EdgeCurve<T>,
        (Point3<T>, Point3<T>),
    ) -> Result<Cover<T>, EdgeUncovered>,
) -> Result<Reads<T>, E> {
    let vertices = points_only(body, &place);
    let mut points = vertex_walls(body, &place);
    let mut covers: SecondaryMap<EdgeKey, Result<Cover<T>, EdgeUncovered>> = SecondaryMap::new();
    for view in body.edge_views() {
        let (e, data) = (view.key(), view.record());
        let Some(stored) = view.certified() else {
            continue;
        };
        let moved = curve_of(stored)?;
        let curve = moved.as_ref().unwrap_or(stored);
        let end = |he, which| place(crate::cover::edge_end_point(body, e, he, which));
        let ends = (end(data.he_plus, "he_plus"), end(data.he_minus, "he_minus"));
        let cover = cover_of_edge(curve, ends);
        points = points.max(edge_walls(curve, cover.as_ref().ok()));
        covers.insert(e, cover);
    }
    let cover = faces_reach(body, vertices, |f| {
        let Ok(stored) = f.surface() else {
            return Ok(Err(crate::cover::FaceUncovered::pending()));
        };
        let moved = surface_of(stored)?;
        let surface = moved.as_ref().unwrap_or(stored);
        // cover-reader: refuses — a face's region bounded by its carrier and boundary alone, read first at every move and placement and at every finish that its covers do not admit: where it reaches past the box the face's own cover is read, so looseness here costs that read and never a verdict
        Ok(crate::cover::face_cover_unproven(
            surface,
            // cover-reader: examines — whether a face has an outline, read only to pass to face_cover_unproven as face_cover reads it, so the stage-1 bound and the face's own cover read one boundary rule; it bounds nothing itself
            crate::cover::outer_bounds(f),
            geom::cover::Apex::MayHold,
            || {
                // cover-reader: refuses — a ruled face's boundary hull where it stands, the base of its region's bound from above: looser refuses more as a limit, after the face's own cover is read
                crate::cover::boundary_cover_by(body, f, &place, |edge| {
                    covers
                        .get(edge.key())
                        .cloned()
                        .unwrap_or(Err(EdgeUncovered::Scaffold))
                })
            },
        ))
    })?;
    Ok(Reads { points, cover })
}

/// **The largest `|coordinate|` of every face's cover**, as `read`
/// reads each, from `from` up: the fold over a body's faces that admits. Where a
/// face has no cover, every such face, each with its cover's refusal.
fn faces_reach<T: geom_brep::ScalarLanes, E>(
    body: &Body<T>,
    from: T,
    mut read: impl FnMut(crate::live::FaceView<'_, T>) -> Result<crate::cover::FaceCovered<T>, E>,
) -> Result<Result<T, Vec<(FaceKey, crate::cover::FaceUncovered)>>, E> {
    let mut far = from;
    let mut uncovered = Vec::new();
    for (face, _) in body.faces() {
        match read(body.proven_face(face))? {
            Ok(cover) => far = far.max(cover_reach(&cover)),
            Err(why) => uncovered.push((face, why)),
        }
    }
    Ok(if uncovered.is_empty() {
        Ok(far)
    } else {
        Err(uncovered)
    })
}

/// **A certified edge's own points, toward each face of the box**
/// (`geom_brep::edge_coordinate_along_below`), off its cover's box where
/// it has one.
fn edge_walls<T: geom_brep::ScalarLanes>(
    curve: &geom_brep::EdgeCurve<T>,
    cover: Option<&Cover<T>>,
) -> Walls<T> {
    let alongs = BoxWall::ALL.map(|wall| move |p| wall.along(p));
    let [a, b, c, d, e, f] = &alongs;
    Walls(geom_brep::edge_coordinate_along_below(
        curve.carrier(),
        curve.params(),
        cover.map(|c| c.box_in(&BoxAxes::World)),
        [a, b, c, d, e, f],
    ))
}

/// `body`'s vertices as `place` sets them, toward each face of the box.
fn vertex_walls<T: Decide>(body: &Body<T>, place: impl Fn(Point3<T>) -> Point3<T>) -> Walls<T> {
    body.vertices()
        .map(|(v, data)| Walls::of_point(place(body.point_of(v, data))))
        .fold(Walls::zero(), Walls::max)
}

/// The largest `|coordinate|` of `body`'s vertices as `place` sets them.
fn points_only<T: Decide>(body: &Body<T>, place: impl Fn(Point3<T>) -> Point3<T>) -> T {
    let origin = Point3::origin();
    body.vertices()
        .map(|(v, data)| (place(body.point_of(v, data)) - origin).norm_inf())
        .fold(T::zero(), T::max)
}

/// **`geom_brep::SessionBoxRead::Reach`**: whether `body` lies in the session box
/// (a finish's covers, [`within_its_boxes`]; else [`reach_of`] unmoved, then
/// [`past_its_carriers`]), and then whether
/// its faces' and edges' carriers' stored extents are past the scaled box
/// ([`faces_past_reach`]). Only a definitely
/// negative margin refuses: geometry within the band of the box's edge
/// is in it.
///
/// # Errors
///
/// [`ValidationError::OutsideSessionBox`], naming each face of the box
/// a point on the body is definitely past and its margin there, or a
/// limit: [`ValidationError::SessionBoxUnshown`], naming each face the
/// cover is definitely past, or [`ValidationError::SessionBoxUncovered`];
/// for a body in the box, [`ValidationError::PastRoundingReach`] naming
/// each face, or edge of a face, whose carrier's stored extent is past
/// the scaled box.
pub(crate) fn in_session_box<'b, T: geom_brep::ScalarLanes>(
    body: impl Into<Subject<'b, T>>,
    band: Band,
) -> Result<(), Vec<ValidationError>> {
    let subject = body.into();
    let body = subject.body();
    if !within_its_boxes(subject, band) {
        let reads = unmoved_reads(body, edge_cover_where);
        if !within(&reads.cover, band) {
            past_its_carriers(body, reads.points, band)?;
        }
    }
    let past = faces_past_reach(
        body,
        |_| Ok::<_, core::convert::Infallible>(None),
        |_| Ok(None),
        band,
    )
    .unwrap_or_else(|never| match never {});
    if past.is_empty() { Ok(()) } else { Err(past) }
}

/// **Whether the covers a finish makes show its body in the box**: every
/// vertex, and the world box of every face's own cover. It is what
/// [`past_its_carriers`] reads before any face's support narrows a wall,
/// decided at once over the six, so it admits no body that one refuses.
/// `false` says nothing of the body: no finish holds it, a face has no
/// cover, or the bound is not finite, reaches past the box, or is not
/// decided against it.
fn within_its_boxes<T: geom_brep::ScalarLanes>(subject: Subject<'_, T>, band: Band) -> bool {
    let Some(world) = subject.finishing().and_then(|made| made.world(band)) else {
        return false;
    };
    let reach = points_only(subject.body(), |p| p).max(geom::cover::box_reach(world));
    let within = geom_brep::session_box::within_the_box_as;
    reach.is_bounded() && within(geom_brep::SessionBoxRead::Reach, reach, band)
}

/// **`geom_brep::SessionBoxRead::Reach` of `body` where it stands under `motion`**:
/// [`in_session_box`] of its image, read off the body unmoved
/// ([`reads_at`]) where its carriers and boundaries bound it in the box,
/// and off the image (`transform::map_isometry`) only where they do not.
///
/// # Errors
///
/// [`crate::MoveError::Map`] where the motion does not map a carrier;
/// [`crate::MoveError::NotFinished`] holding the box's finding.
pub(crate) fn in_session_box_at<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    motion: &geom_core::RigidMotion<T>,
    band: Band,
) -> Result<(), crate::MoveError> {
    let reads = reads_at(body, motion).map_err(crate::MoveError::Map)?;
    if !within(&reads.cover, band) {
        let image = crate::transform::map_isometry(body, &crate::Isometry::Proper(*motion))
            .map_err(crate::MoveError::Map)?
            .body;
        past_its_carriers(&image, reads.points, band)
            .map_err(|findings| crate::MoveError::NotFinished(crate::NotFinished::new(findings)))?;
    }
    let iso = crate::Isometry::Proper(*motion);
    let past = faces_past_reach(
        body,
        |surface| crate::transform::surface_at(motion, surface).map(Some),
        |curve| placed_edge(&iso, curve).map(Some),
        band,
    )
    .map_err(crate::MoveError::Map)?;
    if past.is_empty() {
        Ok(())
    } else {
        Err(crate::MoveError::NotFinished(crate::NotFinished::new(past)))
    }
}

/// **Each face whose carrier, where `surface_of` places it, has its
/// stored extent past the scaled box, and each certified edge whose
/// carrier, where `curve_of` places it, does**
/// ([`geom_brep::session_box::stored_past_reach`]; the geom-core README,
/// "Stored lengths"), asked once the box holds the body's region: a body
/// past the box has the box's finding. An edge is asked here as well as
/// at its certification: a motion places its carrier where no
/// certification asked it, and an edge carried onto a body unasked is
/// asked at the gate. It is named with a face it bounds.
///
/// # Errors
///
/// A carrier `surface_of` or `curve_of` does not place.
fn faces_past_reach<T: geom_brep::ScalarLanes, E>(
    body: &Body<T>,
    surface_of: impl Fn(&Surface<T>) -> Result<Option<Surface<T>>, E>,
    curve_of: impl Fn(&geom_brep::EdgeCurve<T>) -> Result<Option<geom_brep::EdgeCurve<T>>, E>,
    band: Band,
) -> Result<Vec<ValidationError>, E> {
    let mut past = Vec::new();
    // The two skips below hide no carrier of a body that finishes: a face
    // with no surface yet is refused by tier 3's check 1
    // (`ValidationError::UncertifiableSurface`), an edge with no carrier by
    // tier 2 (`ValidationError::NoCarrierAtRest`).
    for (face, _) in body.faces() {
        let Ok(stored) = body.proven_face(face).surface() else {
            continue;
        };
        let moved = surface_of(stored)?;
        let surface = moved.as_ref().unwrap_or(stored);
        if let Some(reach) =
            geom_brep::session_box::stored_past_reach(surface.stored_extent(), band)
        {
            past.push(ValidationError::PastRoundingReach {
                face,
                edge: None,
                past: reach,
            });
        }
    }
    for view in body.edge_views() {
        let Some(stored) = view.certified() else {
            continue;
        };
        let moved = curve_of(stored)?;
        let curve = moved.as_ref().unwrap_or(stored);
        let record = view.record();
        let face = [record.he_plus, record.he_minus]
            .into_iter()
            .find_map(|he| body.face_of_half_edge(he));
        if let (Some(face), Some(reach)) = (
            face,
            geom_brep::session_box::stored_past_reach(curve.stored_carrier().stored_extent(), band),
        ) {
            past.push(ValidationError::PastRoundingReach {
                face,
                edge: Some(view.key()),
                past: reach,
            });
        }
    }
    Ok(past)
}

/// Whether a cover's reach decides its region in the box: anything but a
/// definitely negative margin, and no face left uncovered.
fn within<T: Decide>(
    cover: &Result<T, Vec<(FaceKey, crate::cover::FaceUncovered)>>,
    band: Band,
) -> bool {
    cover.as_ref().is_ok_and(|&reach| {
        geom_brep::session_box::past_the_box_as(geom_brep::SessionBoxRead::Reach, reach, band)
            .is_none()
    })
}

/// **`geom_brep::SessionBoxRead::Reach` of points the caller measured**, each reach
/// toward a face of the box bounded from above by `slack` past them: the
/// one decision [`in_session_box`] makes, over geometry that is no body
/// ([`crate::points_in_session_box`]). A NaN coordinate reads as past
/// both faces of its axis, never as no reach.
///
/// # Errors
///
/// [`ValidationError::OutsideSessionBox`], with the faces it reaches
/// past.
pub(crate) fn points_reach_in_session_box(
    points: impl IntoIterator<Item = Point3<f64>>,
    slack: f64,
    band: Band,
) -> Result<(), ValidationError> {
    let unread = |c: f64| if c.is_nan() { f64::INFINITY } else { c };
    let reach = points
        .into_iter()
        .map(|p| Walls::by(|wall| unread(wall.along(p))))
        .fold(Walls::zero(), Walls::max);
    match Walls::by(|wall| reach.0[wall.slot()] + slack)
        .past_the_box(geom_brep::SessionBoxRead::Reach, band)
    {
        None => Ok(()),
        Some(walls) => Err(ValidationError::OutsideSessionBox { walls }),
    }
}

/// **The box past `body`'s carriers and boundaries**, which reach past
/// it: each face's own cover ([`crate::cover::face_cover`]) bounds the
/// body from outside, met toward each face of the box it reaches past
/// with the face's own support that way
/// ([`crate::cover::face_reach_along`]), and where that too reaches past,
/// the points known to lie on it decide which refusal it is. `points` is
/// the fold's inside read of the vertices and edges ([`Reads::points`]);
/// each face's extremes are read here
/// ([`crate::cover::face_extreme_points`]). The box is decided face by
/// face, so each refusal says which faces it reaches past.
fn past_its_carriers<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    points: Walls<T>,
    band: Band,
) -> Result<(), Vec<ValidationError>> {
    let mut cover = vertex_walls(body, |p| p);
    let mut uncovered = Vec::new();
    for (face, _) in body.faces() {
        // cover-reader: refuses — each face's own cover, read only where the carrier and boundary bound reaches past the box: a looser one refuses as a limit (SessionBoxUnshown) a body that lies in the box, never as past it, since past the box is read off points on the body
        match crate::cover::face_cover(body, face, band) {
            Ok(c) => {
                let mut reach = Walls::of_box(c.box_in(&BoxAxes::World));
                for wall in BoxWall::ALL {
                    let toward = &mut reach.0[wall.slot()];
                    let past = geom_brep::session_box::past_the_box_as;
                    if past(geom_brep::SessionBoxRead::Reach, *toward, band).is_some() {
                        *toward =
                            // cover-reader: refuses — the face's reach toward the one wall its cover passes, the lesser of its cover's and its support's: a looser one refuses as a limit a body that lies in the box, never as past it
                            crate::cover::face_reach_along(body, face, &c, wall.outward(), band);
                    }
                }
                cover = cover.max(reach);
            }
            Err(why) => uncovered.push((face, why)),
        }
    }
    let cover = if uncovered.is_empty() {
        Ok(cover)
    } else {
        Err(uncovered)
    };
    let inside = || {
        // cover-reader: refuses — points placed on the face, read from below: a point not placed on the face is dropped, so fewer points turn a past-the-box refusal into a limit and never admit
        body.faces()
            .flat_map(|(face, _)| crate::cover::face_extreme_points(body, face, band))
            .map(Walls::of_point)
            .fold(points, Walls::max)
    };
    geom_brep::session_box::region_in_box(cover, inside, band).map_err(|refusal| match refusal {
        BoxRefusal::Point { margin: walls } => vec![ValidationError::OutsideSessionBox { walls }],
        BoxRefusal::Unshown { margin: walls } => vec![ValidationError::SessionBoxUnshown { walls }],
        BoxRefusal::Uncovered(faces) => faces
            .into_iter()
            .map(|(face, why)| ValidationError::SessionBoxUncovered {
                face,
                cause: crate::validate::UncoveredCause::of(body, face, &why),
                why,
            })
            .collect(),
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    /// **`points_in_session_box` reads its slack outward and a NaN as
    /// past**: points half a slack short of the box's edge refuse,
    /// points well inside admit, and a NaN coordinate refuses.
    #[test]
    fn points_read_with_their_slack_outward_and_a_nan_as_past() {
        use geom_core::tolerance::SESSION_BOX_EXTENT;
        let tol = geom_core::Tol::witness();
        let slack = 1.0e-2;
        let at = |x: f64| [Point3::new(x, 0.0, 0.0)];
        assert!(
            crate::points_in_session_box(at(SESSION_BOX_EXTENT - slack / 2.0), slack, tol).is_err(),
            "half a slack short of the edge reaches past it"
        );
        assert!(
            crate::points_in_session_box(at(SESSION_BOX_EXTENT / 2.0), slack, tol).is_ok(),
            "well inside"
        );
        assert!(
            crate::points_in_session_box([Point3::new(0.0, f64::NAN, 0.0)], 0.0, tol).is_err(),
            "a NaN coordinate is past the box"
        );
    }

    /// **The box's refusal names each face it reaches past, in
    /// `BoxWall::ALL`'s order, and by how much**: points 40 m past the
    /// `+x` face and 3 m past the `-y` face, and none past the others,
    /// read as exactly those two, and the sentence says both.
    #[test]
    fn the_refusal_names_each_face_and_its_overshoot() {
        let tol = geom_core::Tol::witness();
        let points = [
            Point3::new(1040.0, 0.0, 999.0),
            Point3::new(0.0, -1003.0, -999.0),
        ];
        let found = crate::points_in_session_box(points, 0.0, tol).unwrap_err();
        let [ValidationError::OutsideSessionBox { walls }] = found.as_slice() else {
            panic!("the box's finding alone: {found:?}");
        };
        let read: Vec<_> = walls
            .iter()
            .map(|p| {
                (
                    p.wall.to_string(),
                    p.margin.readable_below_zero().to_string(),
                )
            })
            .collect();
        assert_eq!(
            read,
            [
                ("+x".to_owned(), "40".to_owned()),
                ("-y".to_owned(), "3".to_owned())
            ],
            "{found}"
        );
        assert!(
            found
                .to_string()
                .contains("session box (+x by 40 m, -y by 3 m)"),
            "{found}"
        );
    }

    use super::*;
    use crate::test_support_fixtures::brick;
    use geom_core::Tol;

    /// A brick over `x`, `y`, `z` that reaches past the session box,
    /// which certification refuses at its first edge: the brick built at
    /// the origin and its image translated there by
    /// `transform::map_isometry`, which asks nothing, so the box's later
    /// asks meet it.
    fn beyond(x: (f64, f64), y: (f64, f64), z: (f64, f64), tol: Tol) -> Body<f64> {
        let home = brick::<f64>((0.0, x.1 - x.0), (0.0, y.1 - y.0), (0.0, z.1 - z.0), tol);
        let to = geom_core::RigidMotion::translation(geom_core::Vec3::new(x.0, y.0, z.0)).unwrap();
        crate::transform::map_isometry(&home, &crate::Isometry::Proper(to))
            .unwrap()
            .body
    }

    /// **The fold reads an edge's own points**: a drum of radius 100 m
    /// and height 1 m (`seamless_drum`, each rim one closed circle at one
    /// vertex), turned a quarter about `z` so both vertices stand at `+y`,
    /// and carried out to centre `x = 905` as images
    /// (`transform::map_isometry`, which asks no certification), so only
    /// the finished-body gate reads it. Its rims reach 1005 m at their
    /// `+x` middles, on no vertex (each at `(905, 100)`) and on no face
    /// extreme (a cylinder and its two planar caps have none): refused
    /// past the box at `+x` by 5 m (`OutsideSessionBox`). *Breaks if* the
    /// fold drops the edges' own points (`reach_of`'s `edge_walls`): the
    /// cover alone then reaches past and the gate reads the limit,
    /// `SessionBoxUnshown`.
    #[test]
    fn a_rim_whose_middle_alone_is_past_the_box_is_refused_past_it() {
        let tol = Tol::witness();
        let drum = crate::test_support_fixtures::seamless_drum::<f64>(100.0, 1.0, tol);
        let band = geom_core::Band::linear(tol).unwrap();
        let z = geom_core::UnitVec3::new(
            geom_core::Vec3::unit_z(),
            geom_core::test_support::StandIn::Reading,
            band,
        )
        .unwrap();
        let turn = geom_core::RigidMotion::rotation(z, core::f64::consts::FRAC_PI_2).unwrap();
        let out =
            geom_core::RigidMotion::translation(geom_core::Vec3::new(905.0, 0.0, 0.0)).unwrap();
        let image = [turn, out].into_iter().fold(drum, |body, motion| {
            crate::transform::map_isometry(&body, &crate::Isometry::Proper(motion))
                .unwrap()
                .body
        });
        let errors = crate::validate::validate_geometric(&image, tol).unwrap_err();
        let [ValidationError::OutsideSessionBox { walls }] = &errors[..] else {
            panic!("past the box, by the rims' own points: {errors:?}");
        };
        let read: Vec<_> = walls
            .iter()
            .map(|p| {
                (
                    p.wall.to_string(),
                    p.margin.readable_below_zero().to_string(),
                )
            })
            .collect();
        assert_eq!(read.len(), 1, "{read:?}");
        assert_eq!(read[0].0, "+x", "{read:?}");
        assert!(read[0].1.starts_with('5'), "5 m past at +x: {read:?}");
    }

    fn refusal(body: &Body<f64>) -> Option<ValidationError> {
        crate::validate::validate_geometric(body, Tol::witness())
            .err()
            .and_then(|errors| {
                errors
                    .into_iter()
                    .find(|e| matches!(e, ValidationError::OutsideSessionBox { .. }))
            })
    }

    /// **A body past the session box is refused at the finished-body
    /// gate, alone and by name; one inside it, up to its edge, is not.**
    /// A metre brick 2 km out has its largest coordinate at 2001 m, 1001 m
    /// past the box; at 950 m out, 951 m. Red against the mutant "the gate asks nothing", and
    /// against one reading only the vertices of a body inside.
    #[test]
    fn a_body_past_the_session_box_is_refused_at_the_finished_body_gate() {
        let tol = Tol::witness();
        let far = beyond((2e3, 2e3 + 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let errors = crate::validate::validate_geometric(&far, tol).unwrap_err();
        let [ValidationError::OutsideSessionBox { walls }] = &errors[..] else {
            panic!("the box refusal, alone: {errors:?}");
        };
        let said = errors[0].to_string();
        assert!(
            said.contains("1e3 m session box (+x by 1001 m),"),
            "the sentence names the face and the overshoot: {said}"
        );
        let [past] = &walls.iter().collect::<Vec<_>>()[..] else {
            panic!("the +x face alone: {walls:?}");
        };
        assert!(
            past.wall == BoxWall::ALL[0]
                && past
                    .margin
                    .readable_below_zero()
                    .to_string()
                    .starts_with("1001"),
            "the +x face, by 1001 m: {said}"
        );
        for x in [0.0, 950.0, -950.0] {
            let near = brick::<f64>((x, x + 1.0), (0.0, 1.0), (0.0, 1.0), tol);
            assert!(refusal(&near).is_none(), "a brick at {x} m is in the box");
            assert!(
                body_reach(&near) < geom_core::tolerance::SESSION_BOX_EXTENT,
                "{x}"
            );
        }
    }

    /// **Tier 3′ asks the box as tier 3 does**: with no contact record
    /// tier 3′ is tier 3 exactly, so the same brick 2 km out is refused
    /// by tier 3′'s own path, alone and by name, and one at the origin is
    /// not. *Breaks if* tier 3′'s battery skips tier 3's gate, which
    /// passes the far brick.
    #[test]
    fn tier_3_prime_refuses_a_body_past_the_session_box_as_tier_3_does() {
        let tol = Tol::witness();
        // No contact record: the door's own signature names the type.
        let records = Default::default();
        let far = beyond((2e3, 2e3 + 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let errors = crate::validate::validate_pseudomanifold(&far, &records, tol).unwrap_err();
        assert!(
            matches!(&errors[..], [ValidationError::OutsideSessionBox { .. }]),
            "the box refusal, alone: {errors:?}"
        );
        let near = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        assert!(crate::validate::validate_pseudomanifold(&near, &records, tol).is_ok());
    }

    /// **The box is a cube, not a ball**: a brick in the box's corner,
    /// every coordinate within `[900, 999]` m, lies `≈ 1.73` km from the
    /// origin and is in the box; pushed one metre past it along one axis,
    /// it is not. Red against the mutant reading the Euclidean distance.
    #[test]
    fn a_body_in_the_boxs_corner_is_in_it() {
        let tol = Tol::witness();
        let corner = brick::<f64>((900.0, 999.0), (900.0, 999.0), (900.0, 999.0), tol);
        assert!(
            refusal(&corner).is_none(),
            "every coordinate is within 1 km"
        );
        assert_eq!(body_reach(&corner), 999.0);
        let past = beyond((900.0, 1001.0), (900.0, 999.0), (900.0, 999.0), tol);
        assert!(refusal(&past).is_some(), "x reaches 1001 m");
    }

    /// **A missing edge reading silences nothing**: with every edge's
    /// cover withheld, the edges read their own samples, and a body with
    /// a vertex past the box still reads past it. Red against an edge
    /// with no cover reading poison, which `max` carries through the whole
    /// fold so that no sign decides and nothing is refused.
    #[test]
    fn an_uncovered_edge_leaves_the_rest_of_the_reach() {
        let tol = Tol::witness();
        let far = beyond((1.1e3, 1.1e3 + 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let reach = unmoved_reads(&far, |_, _| Err(EdgeUncovered::Ends))
            .points
            .farthest();
        assert!(reach >= 1.1e3 + 1.0, "{reach}");
    }

    /// **A placement's reach is its image's, to the bit**
    /// ([`reads_at`] against [`unmoved_reads`] of the moved body, points and cover): a
    /// brick and a sphere cap (its rim a circle arc, read off its cover)
    /// under a motion off every axis, and a brick 900 m out moved back to
    /// the origin, where an edge's unmapped ends would hull its cover 900 m
    /// out. *Breaks if* the placed reading
    /// reads other data than the image's ask (a vertex alone, an edge's
    /// cover without its mapped ends, an unmapped carrier). A periodic
    /// cubic edge, whose stored loop and clamped reading differ, is
    /// pinned one level down
    /// ([`a_periodic_edges_placed_reach_is_its_images_to_the_bit`]): no
    /// body fixture has periodic cubic edges, and at the body both reads
    /// run through the one fold [`reach_of`], so the edge's mapping is
    /// the only place the two could differ.
    #[test]
    fn a_placements_reach_is_its_images_to_the_bit() {
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let axis = geom_core::UnitVec3::new(
            geom_core::Vec3::new(1.0, 2.0_f64.sqrt(), 3.0_f64.sqrt()),
            geom_core::test_support::StandIn::Reading,
            band,
        )
        .unwrap();
        let motion =
            geom_core::RigidMotion::translation(geom_core::Vec3::new(637.0, -251.25, 82.5))
                .unwrap()
                .compose(geom_core::RigidMotion::rotation(axis, 0.7).unwrap())
                .unwrap();
        // A body far out moved in toward the origin: its unmapped ends,
        // 900 m out, would set an edge's hull past everything the image
        // reaches.
        let home =
            geom_core::RigidMotion::translation(geom_core::Vec3::new(-900.0, 0.0, 0.0)).unwrap();
        let cases = [
            (
                brick::<f64>((0.0, 1.0), (0.0, 2.0), (0.0, 0.5), tol),
                motion,
            ),
            (crate::test_support_fixtures::sphere_cap(0.3, tol).0, motion),
            (
                brick::<f64>((900.0, 901.0), (0.0, 2.0), (0.0, 0.5), tol),
                home,
            ),
        ];
        for (body, motion) in &cases {
            let image = crate::transform::map_isometry(body, &crate::Isometry::Proper(*motion))
                .unwrap()
                .body;
            let (placed, imaged) = (
                reads_at(body, motion).unwrap(),
                unmoved_reads(&image, edge_cover_where),
            );
            assert_eq!(
                placed.points.0.map(f64::to_bits),
                imaged.points.0.map(f64::to_bits),
                "the placement reads its image's points toward each face"
            );
            assert_eq!(
                placed.cover.unwrap().to_bits(),
                imaged.cover.unwrap().to_bits(),
                "the placement reads its image's cover"
            );
        }
        assert!(
            body_reach(
                &crate::transform::map_isometry(&cases[2].0, &crate::Isometry::Proper(home))
                    .unwrap()
                    .body
            ) < 10.0,
            "the far brick moved home reaches a few metres"
        );
    }

    /// **A periodic cubic edge is placed as the image re-reads it, to the
    /// bit**: forty edges, each a span of one closed periodic cubic in a
    /// plane, the spans straddling its knots, under a motion off every
    /// axis. Each edge's reach as the placement reads it ([`placed_edge`]
    /// then its cover's world box, [`edge_cover_where`]) is its image's: the edge planted
    /// in a brick and the brick mapped by `transform::map_isometry`. The body-level row cannot hold
    /// one: no body fixture has periodic cubic edges. *Breaks if* the
    /// placement maps the edge's clamped view instead, which rounds off
    /// the image's on some of the spans; the row counts those, so the
    /// contrast is shown and not assumed.
    #[test]
    fn a_periodic_edges_placed_reach_is_its_images_to_the_bit() {
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let axis = geom_core::UnitVec3::new(
            geom_core::Vec3::new(1.0, 2.0_f64.sqrt(), 3.0_f64.sqrt()),
            geom_core::test_support::StandIn::Reading,
            band,
        )
        .unwrap();
        let motion =
            geom_core::RigidMotion::translation(geom_core::Vec3::new(637.0, -251.25, 82.5))
                .unwrap()
                .compose(geom_core::RigidMotion::rotation(axis, 0.7).unwrap())
                .unwrap();
        let iso = crate::Isometry::Proper(motion);
        let map = iso.to_affine();
        let points: Vec<Point3<f64>> = (0..40)
            .map(|i| {
                let a = core::f64::consts::TAU * f64::from(i) / 40.0;
                Point3::new(0.6 * a.cos() + 0.1 * (3.0 * a).cos(), 0.4 * a.sin(), 0.0)
            })
            .collect();
        let net = geom::PeriodicNurbs3::interpolate(&points).unwrap();
        let carrier = geom::Curve3::Periodic(std::sync::Arc::new(net));
        let mut view_differs = 0;
        for k in 0..40 {
            let t0 = (f64::from(k) + 0.37) / 40.0;
            let t1 = t0 + 1.0 / 40.0;
            // A certified edge over the span, its carrier then replaced
            // by the loop as a map replaces one (`EdgeCurve::carried`):
            // the loop stored, its clamped view over the span the
            // reading. No door certifies a periodic cubic on one plane.
            let arc = geom::Curve3::circle(
                Point3::origin(),
                geom_core::Vec3::unit_z(),
                geom_core::Size::fixture(1.0),
                geom_core::Vec3::unit_x(),
            );
            let spec = geom_brep::EdgeCurveSpec::arc_of_circle(
                geom_brep::StatedCurve::new(arc.clone()),
                t0,
                t1,
            )
            .unwrap();
            let span = geom_brep::EdgeCurve::certify(
                spec,
                arc.eval(t0),
                arc.eval(t1),
                |_| Err(crate::SurfaceMiss::Stale),
                geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                band,
                geom_brep::NurbsLane::certified(),
            )
            .unwrap_or_else(|e| panic!("span {k} certifies: {e:?}"));
            let curve = span.carried(
                geom_brep::StatedCurve::new(carrier.clone()),
                1.0,
                span.description().clone(),
                span.authority(),
            );
            assert!(
                !matches!(curve.carrier(), geom::Curve3::Periodic(_)),
                "the reading is a clamped view of the loop"
            );
            let ends = (
                map.transform_point(carrier.eval(t0)),
                map.transform_point(carrier.eval(t1)),
            );
            // The image as the transform writes it: the edge planted in a
            // brick's arena and the brick mapped (`map_isometry`).
            let mut host = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
            let edge = host.edges().map(|(e, _)| e).next().unwrap();
            let key = host.get_edge(edge).unwrap().curve;
            *host.curves.get_mut(key).unwrap() = crate::null::CurveGeom::Certified(curve.clone());
            let moved = crate::transform::map_isometry(&host, &iso).unwrap().body;
            let Some(crate::null::CurveGeom::Certified(image)) = moved.curves.get(key) else {
                panic!("span {k}: the image holds the edge's curve");
            };
            let reach = |c: &geom_brep::EdgeCurve<f64>| {
                edge_walls(c, edge_cover_where(c, ends).ok().as_ref())
                    .0
                    .map(f64::to_bits)
            };
            let placed = reach(&placed_edge(&iso, &curve).unwrap());
            let imaged = reach(image);
            assert_eq!(placed, imaged, "span {k}");
            let viewed = crate::transform::map_carrier(&iso, curve.carrier()).unwrap();
            let viewed = curve.carried(
                geom_brep::StatedCurve::new(viewed),
                1.0,
                curve.description().clone(),
                curve.authority(),
            );
            if reach(&viewed) != imaged {
                view_differs += 1;
            }
        }
        assert!(
            view_differs > 0,
            "the clamped view's map rounds off the image's on some span"
        );
    }

    /// **The reach is never short of a vertex's coordinate**: a long thin
    /// bar along x whose eight corners lie at 1.2 km is past the box.
    #[test]
    fn the_reach_holds_every_vertex() {
        let tol = Tol::witness();
        // No 2.4 km bar along an axis stands in the box, so it is built
        // along the xy diagonal, its ends 849 m out, and its image turned
        // onto x by `transform::map_isometry`, which asks nothing.
        let band = geom_core::Band::linear(tol).unwrap();
        let z = geom_core::UnitVec3::new(
            geom_core::Vec3::unit_z(),
            geom_core::test_support::StandIn::Reading,
            band,
        )
        .unwrap();
        let turn = |a: f64| geom_core::RigidMotion::rotation(z, a).unwrap();
        let diagonal = turn(core::f64::consts::FRAC_PI_4);
        let bar = crate::test_support_fixtures::mapped_cube::<f64>(
            |x, y, z| diagonal.transform_point(Point3::new(2.4e3 * x - 1.2e3, y, z)),
            tol,
        );
        let long = crate::transform::map_isometry(
            &bar,
            &crate::Isometry::Proper(turn(-core::f64::consts::FRAC_PI_4)),
        )
        .unwrap()
        .body;
        assert!(body_reach(&long) > 1.2e3 - 1e-9, "{}", body_reach(&long));
        assert!(
            refusal(&long).is_some(),
            "corners at 1.2 km are past the box"
        );
    }

    /// **A seamless frustum band does not hold its apex, wherever the
    /// apex stands**: a cone face bounded by its two full rims, each one
    /// circle winding the axis, with no seam edge (as a file states a
    /// frustum wall). A wall of radius 1 m tapered 1 mm over 10 m, at the
    /// origin, has its apex 10 km off; a band of the unit cone, its apex
    /// 0.2 m and 0.4 m past the box, every rim point inside it. Both are in
    /// the box, at the gate's ask and through a motion, at every ε: a
    /// cone's apex is not asked of its stored extent (the geom-core
    /// README, "Stored lengths"). *Breaks if* a face
    /// with two winding loops on one nappe is read as holding its apex
    /// (then the slender wall refuses as a limit 9 km past the box).
    #[test]
    fn a_seamless_frustum_band_does_not_hold_its_apex() {
        use crate::test_support_fixtures::{seamless_cone_band, seamless_cone_band_on};
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let (slender, _) = seamless_cone_band_on((-1.0e4, 1.0e-4), 0.0, 10.0, tol);
        // The box admits the slender wall, and its apex 10 km off is not
        // asked.
        let past_reach_alone = |got: &Result<(), Vec<ValidationError>>| got.is_ok();
        let got = in_session_box(&slender, band);
        assert!(
            past_reach_alone(&got),
            "the slender wall at the origin: {got:?}"
        );
        let still =
            geom_core::RigidMotion::translation(geom_core::Vec3::new(0.0, 0.0, 0.0)).unwrap();
        let got = in_session_box_at(&slender, &still, band);
        let findings = match &got {
            Ok(()) => Ok(()),
            Err(crate::MoveError::NotFinished(nf)) => Err(nf.as_slice().to_vec()),
            Err(other) => panic!("placed where it stands: {other:?}"),
        };
        assert!(
            past_reach_alone(&findings),
            "placed where it stands: {got:?}"
        );
        let (unit, _) = seamless_cone_band(0.5, 1.5, tol);
        for dz in [-1000.2, -1000.4] {
            let at =
                geom_core::RigidMotion::translation(geom_core::Vec3::new(0.0, 0.0, dz)).unwrap();
            let image = crate::transform::map_isometry(&unit, &crate::Isometry::Proper(at))
                .unwrap()
                .body;
            assert_eq!(
                in_session_box(&image, band),
                Ok(()),
                "the unit band, apex at {dz}"
            );
            assert!(
                in_session_box_at(&unit, &at, band).is_ok(),
                "placed, apex at {dz}"
            );
        }
    }

    /// **A cone cap whose apex alone is past the box is refused past it**:
    /// the cap of the cone of half-angle 0.5 bounded by its rim at height
    /// 1, which holds its apex with no vertex there ([`cone_cap`]), moved
    /// so the apex stands 0.5 m and 1 m past the box and the rim inside
    /// it. Refused past the box by exactly that, at the gate's ask and
    /// at the placing door; with the apex 0.5 m inside, it is in the box.
    /// *Breaks if* the cone's unproven region drops its apex (stage 1 then
    /// admits the cap), or the inside read drops the apex candidate (then
    /// it refuses as a limit).
    ///
    /// [`cone_cap`]: crate::test_support_fixtures::cone_cap
    #[test]
    fn a_cone_cap_whose_apex_alone_is_past_the_box_is_refused_past_it() {
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let (cap, _) = crate::test_support_fixtures::cone_cap(0.5, 1.0, tol);
        for (dz, past) in [(-1000.5, Some(0.5)), (-1001.0, Some(1.0)), (-999.5, None)] {
            let at =
                geom_core::RigidMotion::translation(geom_core::Vec3::new(0.0, 0.0, dz)).unwrap();
            let image = crate::transform::map_isometry(&cap, &crate::Isometry::Proper(at))
                .unwrap()
                .body;
            let gate = in_session_box(&image, band);
            let door = in_session_box_at(&cap, &at, band).err().map(|e| match e {
                crate::MoveError::NotFinished(found) => found.into_findings(),
                other => panic!("the door maps the cap: {other:?}"),
            });
            match past {
                Some(past) => {
                    for (what, got) in [
                        ("gate", gate.err().and_then(|f| f.into_iter().next())),
                        ("door", door.and_then(|f| f.into_iter().next())),
                    ] {
                        let Some(ValidationError::OutsideSessionBox { walls }) = got else {
                            panic!("{what}: the apex is {past} m past: {got:?}");
                        };
                        let [wall] = &walls.iter().collect::<Vec<_>>()[..] else {
                            panic!("{what}: the -z face alone: {walls:?}");
                        };
                        let said = wall.margin.readable_below_zero().to_string();
                        assert!(
                            wall.wall == BoxWall::ALL[5]
                                && said.parse::<f64>().is_ok_and(|m| (m - past).abs() < 1e-9),
                            "{what}: the -z face, by {past} m: {said}"
                        );
                    }
                }
                None => assert!(gate.is_ok() && door.is_none(), "the apex 0.5 m inside"),
            }
        }
    }

    /// **A face with no cover refuses at the gate, alone, every such face
    /// named, each in words true of it**, before any of tier 3's checks
    /// runs, at tier 3, at tier 3′ and at a finish's tier 3. One body per cause that reaches
    /// the gate:
    ///
    /// - a cube whose six faces are still pending: six findings, each
    ///   "no surface described yet", ending in the placeholder's
    ///   recourse (describe the surface);
    /// - a brick with one face's surface a described bilinear net holding
    ///   a NaN: "its description holds invalid numbers", the defect
    ///   ending;
    /// - a brick with one face's surface a cylinder whose axis is NaN
    ///   (a frame squared from a zero axis): "stores an axis that is not
    ///   a direction", the defect ending. Only geom's ruled rule refuses
    ///   this face (`Surface::face_region`'s axis guard): without it the
    ///   face reads its boundary's hull, in the box, and check 1 names it
    ///   instead;
    /// - a brick with one vertex at NaN: its three faces, each "an end
    ///   vertex of the edge is not a finite point, on the boundary of a
    ///   face", the defect ending.
    /// - the same brick with the vertex at `+∞`: the same three findings,
    ///   not "past the box": a point that is no finite number is no
    ///   point past it, and moving the geometry is no way through;
    /// - a brick with one face's surface a described net holding an
    ///   infinite control point: "stores a control point that is not a
    ///   finite number", the defect ending.
    ///
    /// A lone-vertex loop whose point is NaN never reaches the box: tier 2
    /// refuses it as scaffolding first, as it does a face no loop bounds
    /// and a null edge. *Breaks if* the box's refusal is deferred behind
    /// the checks or reported beside them, names fewer faces than have no
    /// cover, or says another cause's words.
    #[test]
    fn a_face_with_no_cover_refuses_at_the_gate_alone_by_its_cause() {
        let tol = Tol::witness();
        let swap = |surface: Surface<f64>| {
            let mut body = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
            let face = body.faces().next().unwrap().0;
            let key = body.get_face(face).unwrap().surface;
            *body.surfaces.get_mut(key).unwrap() = crate::SurfaceSlot::plain(surface).unwrap();
            body
        };
        let net = crate::test_support_fixtures::declined_cube::<f64>(tol).body;
        let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let mut control: Vec<Point3<f64>> = (0..4)
            .map(|i| Point3::new(f64::from(i % 2), f64::from(i / 2), 0.0))
            .collect();
        control[1].x = f64::NAN;
        let described = swap(Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(kv.clone(), kv, control, vec![1.0; 4]).unwrap(),
        )));
        let axis = swap(Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::origin(),
                geom_core::Vec3::zero(),
                geom_core::Vec3::unit_x(),
            ),
            radius: geom::Radius::fixture(1.0, tol),
        });
        let mut edge = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let corner = edge.vertices().next().unwrap().1.point;
        *edge.points.get_mut(corner).unwrap() = Point3::new(f64::NAN, 0.0, 0.0);
        let mut far = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let corner = far.vertices().next().unwrap().1.point;
        *far.points.get_mut(corner).unwrap() = Point3::new(f64::INFINITY, 0.0, 0.0);
        let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let mut control: Vec<Point3<f64>> = (0..4)
            .map(|i| Point3::new(f64::from(i % 2), f64::from(i / 2), 0.0))
            .collect();
        control[2].y = f64::INFINITY;
        let infinite = swap(Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(kv.clone(), kv, control, vec![1.0; 4]).unwrap(),
        )));
        let defect = geom_core::KERNEL_OR_FILE_DEFECT_ENDING;
        let records = Default::default();
        for (what, body, faces, says, ends) in [
            (
                "the pending cube",
                &net,
                6,
                "a face has no surface described yet: it is still pending",
                geom_brep::recourse::PENDING_SURFACE_RECOURSE,
            ),
            (
                "the described net holding a NaN",
                &described,
                1,
                "a face's surface description holds invalid numbers",
                defect,
            ),
            (
                "the NaN-axis cylinder",
                &axis,
                1,
                "a cylindrical face's surface stores an axis that is",
                defect,
            ),
            (
                "the infinitely cornered brick",
                &far,
                3,
                "an end vertex of the edge is not a finite point, on the boundary of a face",
                defect,
            ),
            (
                "the described net holding an infinity",
                &infinite,
                1,
                "a face's surface description stores a control point that is not a finite number",
                defect,
            ),
            (
                "the NaN-cornered brick",
                &edge,
                3,
                "an end vertex of the edge is not a finite point, on the boundary of a face",
                defect,
            ),
        ] {
            for (tier, errors) in [
                ("tier 3", crate::validate::validate_geometric(body, tol)),
                (
                    "tier 3′",
                    crate::validate::validate_pseudomanifold(body, &records, tol),
                ),
            ] {
                let errors = errors.expect_err(what);
                // A finish makes its boxes first, and refuses in these words.
                let ways = crate::validate::tier_3_both_ways(body, tol);
                let said = Err(format!("{errors:?}"));
                assert!(ways.iter().all(|way| way.found == said), "{what}: {ways:?}");
                assert!(
                    errors.len() == faces
                        && errors
                            .iter()
                            .all(|e| matches!(e, ValidationError::SessionBoxUncovered { .. })),
                    "{what}, {tier}: the box's refusal of {faces} faces, alone: {errors:?}"
                );
                for error in &errors {
                    let said = error.render(geom_brep::recourse::Reading::AtRest);
                    assert!(
                        said.starts_with(says)
                            && said.contains("session box")
                            && said.ends_with(ends),
                        "{what}, {tier}: {said}"
                    );
                }
            }
        }
        let (mut ring, _, lone) = crate::test_support_fixtures::box_with_a_lone_ring(tol);
        let at = ring.get_vertex(lone).unwrap().point;
        *ring.points.get_mut(at).unwrap() = Point3::new(f64::NAN, 0.5, 1.0);
        let errors = crate::validate::validate_geometric(&ring, tol).unwrap_err();
        assert!(
            matches!(&errors[..], [ValidationError::ScaffoldingEmptyLoop { .. }]),
            "tier 2 refuses the lone ring before the box: {errors:?}"
        );
    }

    /// **An edge's carrier is asked where a motion places it, and at the
    /// gate** (`faces_past_reach`): a unit box's edge along `x`, re-carried
    /// on its own line stored from an origin about 400 m inside the scaled
    /// box behind it (the box the door asks a stored extent against), is
    /// in the session box and its stored origin inside the scaled box where
    /// it stands; a translation of 800 m along the edge leaves the box's
    /// geometry in the box and carries the stored origin about 400 m past
    /// the scaled box. The move refuses naming the edge, and the body carried by
    /// the same translation through the construction-state map
    /// (`transform_rigid`, which asks nothing) is refused at the gate's
    /// box ask the same way. *Breaks if* a move asks an edge's stored
    /// carrier, or the gate asks faces alone.
    #[test]
    fn an_edges_carrier_carried_past_the_reach_is_refused_naming_the_edge() {
        use geom_brep::{EdgeCurve, EdgeCurveSpec};
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let unit = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let mut body = crate::test_support_fixtures::quad_prism(&unit, 1.0, tol);
        let (edge, a, b) = body
            .edge_views()
            .find_map(|view| {
                let (e, record) = (view.key(), view.record());
                let a = crate::cover::edge_end_point(&body, e, record.he_plus, "he_plus");
                let b = crate::cover::edge_end_point(&body, e, record.he_minus, "he_minus");
                (a.y == b.y && a.z == b.z && a.x != b.x).then_some((e, a, b))
            })
            .expect("the box has an edge along x");
        let dir = geom_core::UnitVec3::checked((b - a) / (b - a).norm());
        let behind = geom_core::tolerance::stored_extent_bound(band.zero(), band.k()) - 400.0;
        let length = (b - a).norm();
        let spec = EdgeCurveSpec {
            carrier: geom_brep::StatedCurve::new(geom::Curve3::Line(geom::Line {
                origin: a - dir.get() * behind,
                dir,
            })),
            param_start: behind,
            param_end: behind + length,
            ..EdgeCurveSpec::line_between(a, b)
        };
        let carried = EdgeCurve::certify(
            spec,
            a,
            b,
            |_| Err(geom_brep::SurfaceMiss::Stale),
            geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band,
            geom_brep::NurbsLane::certified(),
        )
        .expect("the re-carried edge certifies");
        let key = body.add_curve(carried);
        let old = core::mem::replace(&mut body.get_edge_mut(edge).unwrap().curve, key);
        assert!(
            body.remove_curve_if_orphaned(old),
            "the edge's old carrier goes"
        );
        let named = |findings: &[ValidationError]| {
            findings.iter().any(|f| {
                matches!(
                    f,
                    ValidationError::PastRoundingReach { edge: Some(e), past, .. }
                        if *e == edge && past.what == geom::StoredPoint::LineOrigin
                )
            })
        };
        assert_eq!(in_session_box(&body, band), Ok(()), "where it stands");
        let shift = geom_core::RigidMotion::translation(-dir.get() * 800.0).unwrap();
        match in_session_box_at(&body, &shift, band) {
            Err(crate::MoveError::NotFinished(refused)) => {
                let findings = refused.into_findings();
                assert!(named(&findings), "the move names the edge: {findings:?}");
            }
            other => panic!("the move refuses at the reach: {other:?}"),
        }
        let moved = crate::transform_rigid(&body, &shift).unwrap();
        let findings = in_session_box(&moved, band).expect_err("the gate refuses");
        assert!(named(&findings), "the gate names the edge: {findings:?}");
    }

    /// **A face's carrier is asked where a motion places it**
    /// (`in_session_box_at`): a unit box's face whose normal is `z`,
    /// re-carried on its own plane stored from an origin about 400 m inside
    /// the scaled box along `−x` (the box the door asks a stored extent
    /// against), is inside it where it stands; a translation of 800 m
    /// along `−x` leaves the box in the box and carries the stored origin
    /// about 400 m past the scaled box, so
    /// the move refuses naming the face. *Breaks if* a move asks the
    /// stored surface and not its image (review 2's motion mutant), at
    /// every ε. Carried out of the box, it is the box's to refuse, and the
    /// reach is not asked.
    #[test]
    fn a_faces_carrier_carried_past_the_reach_by_a_move_is_refused() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let unit = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let mut body = crate::test_support_fixtures::quad_prism(&unit, 1.0, tol);
        let behind = geom_core::tolerance::stored_extent_bound(band.zero(), band.k()) - 400.0;
        let (face, frame) = body
            .faces()
            .find_map(|(f, _)| match body.proven_face(f).surface() {
                Ok(Surface::Plane { frame }) if frame.axis().z.abs() == 1.0 => Some((f, *frame)),
                _ => None,
            })
            .expect("the box has a face across z");
        let far = geom::Frame::new(
            frame.origin() - geom_core::Vec3::unit_x() * behind,
            frame.axis(),
            frame.u_ref(),
        );
        let key = body.add_surface(Surface::Plane { frame: far });
        let old = core::mem::replace(&mut body.get_face_mut(face).unwrap().surface, key);
        assert!(
            body.remove_surface_if_orphaned(old),
            "the face's old carrier goes"
        );
        assert_eq!(in_session_box(&body, band), Ok(()), "where it stands");
        let shift =
            geom_core::RigidMotion::translation(geom_core::Vec3::unit_x() * -800.0).unwrap();
        match in_session_box_at(&body, &shift, band) {
            Err(crate::MoveError::NotFinished(refused)) => {
                let findings = refused.into_findings();
                assert!(
                    findings.iter().any(|f| matches!(
                        f,
                        ValidationError::PastRoundingReach { face: g, edge: None, past }
                            if *g == face && past.what == geom::StoredPoint::PlaneOrigin
                    )),
                    "the move names the face: {findings:?}"
                );
            }
            other => panic!("the move refuses at the reach: {other:?}"),
        }
        // Carried 2 km, the body leaves the box as well: the box's refusal
        // stands alone, and the reach is not asked (the door's order).
        let out = geom_core::RigidMotion::translation(geom_core::Vec3::unit_x() * -2000.0).unwrap();
        match in_session_box_at(&body, &out, band) {
            Err(crate::MoveError::NotFinished(refused)) => {
                let findings = refused.into_findings();
                assert!(
                    !findings.is_empty()
                        && findings
                            .iter()
                            .all(|f| matches!(f, ValidationError::OutsideSessionBox { .. })),
                    "past the box, the box's refusal alone: {findings:?}"
                );
            }
            other => panic!("the move refuses at the box: {other:?}"),
        }
        // The same image, unchecked, at the validate gate.
        let image = crate::transform::map_isometry(&body, &crate::Isometry::Proper(out))
            .unwrap()
            .body;
        let findings = in_session_box(&image, band).expect_err("past the box");
        assert!(
            findings
                .iter()
                .all(|f| matches!(f, ValidationError::OutsideSessionBox { .. })),
            "at the gate, past the box, the box's refusal alone: {findings:?}"
        );
    }
}
