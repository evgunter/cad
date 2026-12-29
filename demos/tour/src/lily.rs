//! **The fairy lantern** (*Calochortus pulchellus*, the Mount Diablo
//! globe lily): a nodding, closed globular YELLOW flower hanging from
//! a slender arching stem, with three long spreading sepals and
//! lance-shaped basal leaves.
//!
//! # What the kernel can and cannot say about a plant
//!
//! A plant is a *tapering, G1-continuous, branching tube system with
//! doubly-curved membranes on the ends*. This scene says as much of one
//! as the kernel can, and [`wall_probes`] asks live for the shapes the
//! plant wanted beyond that, in the [`crate::walls::wall`] style.
//!
//! What the lily IS:
//!
//! - the **rootstock** ([`rootstock`]), the plant's underground half: a
//!   **corm** — the swollen stem-base a *Calochortus* rises from each
//!   spring — bored at the stem's own diameter, threaded on the
//!   straight basal internode, the **foot**, and unioned with it along
//!   the bore.
//! - the **stem**: two tubes, each a torus segment said in world
//!   coordinates, laid along two circular arcs that a turtle walks so
//!   that they share a tangent where they meet, and unioned on the disc
//!   they meet in. The **pedicel** that carries the bud is a third tube,
//!   which leaves the stem at the same fork.
//! - the open **flower**, a lantern: a full revolve whose wall is a
//!   sphere zone truncated at both poles — a wide belly, a NECK cone
//!   narrowing to a throat disk the arch's tube exactly fills, and a
//!   puckered conical mouth closing to a small disk, the rim where
//!   the globe meets the pucker rolled by `fillet_edges` into a torus
//!   band. The neck cone is cut at the arch's radius, at the station
//!   whose tangent the flower's axis is, so the flower and the stem
//!   meet along one shared circle ([`weld_circle`]).
//! - the **bud**: one pre-tepal, a PARTIAL revolve of the same
//!   meridian, its belly stretched along the axis into an ovoid,
//!   through 156 degrees about an axis leaned off the bud's own, and
//!   its copies a third and two thirds of a turn round. They nest like
//!   a pinwheel and share the attachment point, so the tips splay the
//!   way a bud on the turn parts at the point while still held at the
//!   neck.
//! - the two short **leaves**: one keeled blade and its mirror image
//!   across the stem ([`across_the_stem`]). The blade is a thin
//!   LANCEOLATE section — two circular arcs meeting at two sharp
//!   margins, an unequal ridge and keel across the chord — swept along
//!   a gently arching circular arc ([`SweptLeaf`]).
//! - the long basal **leaf** and the three **sepals**: the same section
//!   LOFTED, so that it tapers and rolls on the way, which a sweep of
//!   one rigid section cannot. The long leaf is one loft from sheath to
//!   tip: the sheath curls down and out of the middle of the stem, and
//!   the blade arches over the other way, along the ground, turning 160
//!   degrees, eased hard toward the tip. The sepals are one blade
//!   standing tangent to the globe and its two copies round the
//!   flower's axis.
//!
//!   What the loft cannot do is close the tip to a POINT (a zero-width
//!   section has no chord — see [`Plan::tip`]). The tip lenses are
//!   therefore small but real, and left visibly so.
//!
//! Proportions are chosen, not measured: a stylized lily that the
//! kernel can state exactly beats a literal one it must approximate.
//!
//! **What "exact" claims, precisely.** For every piece but the lofted
//! blades it claims the surface KIND *and* the stored PARAMETERS: a
//! stem wall is a `Surface::Torus`, not a spline fit of one, it exports
//! as `TOROIDAL_SURFACE`, and its centre, axis, `u_ref` and radii are
//! the numbers this module passed in.
//!
//! The lofted blades are FITTED: a skin is a spline surface through its
//! sampled stations. The SEPALS' tangency to the globe is not fitted,
//! though: the stand-off is the section's own keel and the non-entry is
//! a two-line argument on [`sepals`], checked on the built solids by
//! `review_probes::the_sepals_stand_outside_the_globe_they_are_tangent_to`.
//!
//! # The layer the scene is composed at
//!
//! Every builder here is generic over the run scalar `S`, and every
//! number in the scene is an authored `f64`. A number enters `S` where
//! it is written, through `pncad::authoring` ([`real`], [`deg`],
//! [`p2`]/`v2`/`p3`/`v3`, or `map(real)` on an authored point or
//! direction), and what the scene computes from it (the turtle's walk,
//! the bud's axes, the blades' frames) is computed at `S`, through the
//! kernel's own vector algebra. A sketch plane is a frame, minted at
//! `S` from those.
//!
//! What stays at `f64`: the numbers a section or a profile is drawn
//! from, which enter `S` at the sketch point; and a lofted blade's eased
//! share, a fractional power, which `S` has no function for. Readback
//! runs the other way: a stored `Point3<S>` becomes `f64` through
//! `map(S::f)`, once, where narration begins.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use pncad::sweep::ExtrudeSide;
use pncad::topo::LeafBody as _;

use pncad::geom_core::{Affine3, Mat3, Point3, RigidMotion, UnitVec3, Vec3};
use pncad::prelude::{Start, SurfaceKind, SurfaceKindSet, query, start};
use pncad::profile::{ArcSweep, Center, ConstructedLoop, SketchPlane, Stretched, Via};
use pncad::sweep::blend::fillet_edges;
use pncad::sweep::{
    Extrusion, PathLeg, Revolution, RevolveAxis, TubeWindow, WedgeFrames, extrude, loft_body,
    path_sweep, revolve, revolved_caps, tube_along_arc,
};
use pncad::topo::{
    AtRestBody, Body, BooleanBody, BooleanError, ContactRecords, EdgeKey, Isometry, SectionUnbuilt,
};

use crate::booleans::{check, expect_seamed, finished, try_union};
use crate::scalar::{Scalar, axis_frame, sketch_frame};
use crate::{SceneBody, TourStop, View};
use pncad::authoring::{p2, p3, real, v2, v3, validated};
use pncad::geom_core::{Tol, Turns};

// ---------------------------------------------------------------
// The turtle: a G1 chain of circular arcs in the world xz-plane.
// ---------------------------------------------------------------

/// A planar frame in the world xz-plane: a point and a unit tangent,
/// both with `y = 0`. The stem chain is a walk of these.
#[derive(Clone, Copy, Debug)]
struct Turtle<S: Scalar> {
    /// Position.
    p: Point3<S>,
    /// Unit tangent.
    t: Vec3<S>,
}

/// One arc of the walk, in the form [`tube_arc`] consumes: the ring
/// centre, the unit radial from that centre to the arc's START, the
/// ring radius, and the signed turn in degrees (positive = left, i.e.
/// the counterclockwise sense of the xz-plane drawn with +x right and
/// +z up). The ring and the turn are the authored numbers.
#[derive(Clone, Copy, Debug)]
struct ArcSpec<S: Scalar> {
    center: Point3<S>,
    radial: Vec3<S>,
    ring: f64,
    turn: f64,
}

/// The turtle's own rotation: the walk's positive sense is
/// counterclockwise in the xz-plane drawn with +x right and +z up,
/// which is the right-handed rotation about **−ŷ** — the axis
/// [`ArcSpec`] states as the walk's convention and [`tube_arc`] hands
/// the kernel for a left turn. Said about +ŷ with the angle negated,
/// so the matrix is the kernel's own.
fn spin<S: Scalar>(turn: S) -> Mat3<S> {
    Mat3::rotation_about(Vec3::unit_y(), -turn)
}

impl<S: Scalar> Turtle<S> {
    /// Turns through `turn` degrees on a ring of radius `ring`,
    /// returning the arc and the advanced turtle. Positive `turn`
    /// curves left (centre on the left of travel).
    fn arc(self, ring: f64, turn: f64) -> (ArcSpec<S>, Self) {
        // The left normal of the travel direction is `t x ŷ`; the
        // centre sits one ring radius along it, signed by the turn.
        let n = if turn >= 0.0 {
            self.t.cross(Vec3::unit_y())
        } else {
            Vec3::unit_y().cross(self.t)
        };
        let center = self.p + n * real(ring);
        let radial = (self.p - center) / real(ring);
        let rotate = spin(deg(turn));
        let advanced = rotate * radial;
        (
            ArcSpec {
                center,
                radial,
                ring,
                turn,
            },
            Self {
                p: center + advanced * real(ring),
                t: rotate * self.t,
            },
        )
    }
}

// ---------------------------------------------------------------
// Builders
// ---------------------------------------------------------------

/// The revolve axis every lily piece uses: the sketch frame's own
/// origin, along +v. Each builder chooses the FRAME so that this one
/// axis lands where the piece needs it — the kernel's revolve takes
/// its axis in sketch coordinates, so placement is a frame choice,
/// not an argument.
fn sketch_axis<S: Scalar>() -> RevolveAxis<S> {
    RevolveAxis {
        origin: p2(0.0, 0.0),
        dir: v2(0.0, 1.0),
    }
}

/// One of the plant's stem tubes: the body, and the frames of its two
/// end discs, each on the tube's spine with the spine's tangent for its
/// normal, as the tube door recorded them.
pub struct Tube<S: Scalar> {
    pub body: AtRestBody<S>,
    pub caps: WedgeFrames<S>,
}

/// A circular tube of radius `tube` along the arc, said in world
/// coordinates through [`tube_along_arc`], which stores every argument
/// as it is given.
///
/// The axis is `-ŷ` for a left turn and `+ŷ` for a right one, because a
/// right-handed rotation about `-ŷ` runs COUNTERCLOCKWISE in the
/// xz-plane drawn with +x right and +z up, which is the turtle's
/// positive sense; so the traversed window is always `[0, |turn|]` from
/// the start radial.
fn tube_arc<S: Scalar>(spec: ArcSpec<S>, tube: f64, tol: Tol) -> Tube<S> {
    let sense = if spec.turn >= 0.0 { -1.0 } else { 1.0 };
    let swept = tube_along_arc(
        axis_frame(spec.center, v3(0.0, sense, 0.0), spec.radial, tol),
        real(spec.ring),
        TubeWindow::Arc {
            t0: S::zero(),
            t1: deg(spec.turn.abs()),
        },
        real(tube),
        tol,
    )
    .expect("stem tube arc builds");
    let caps = revolved_caps(&swept).expect("a windowed tube has caps");
    Tube {
        body: finished("a stem tube", swept.body, tol),
        caps,
    }
}

/// The plant's three tubes, and where the walk leaves the flower and
/// the bud.
pub struct StemTubes<S: Scalar> {
    /// The long, nearly straight rise.
    pub lower: Tube<S>,
    /// The turn-over the flower hangs from.
    pub arch: Tube<S>,
    /// The side stalk the bud hangs from.
    pub pedicel: Tube<S>,
    /// The arch's end.
    at_flower: Turtle<S>,
    /// The pedicel's end.
    at_bud: Turtle<S>,
}

/// The stem's walk, tubed: the lower stem rises to the fork, where the
/// arch goes on along the same tangent, 170 degrees on a 1.1 m ring that
/// turns it right over, and the pedicel leaves up and out and curls 130
/// degrees over, so that its bud hangs nearly plumb.
pub fn stem_tubes<S: Scalar>(tol: Tol) -> StemTubes<S> {
    let (lower, at_fork) = lower_stem::<S>();
    let (arch, at_flower) = at_fork.arc(1.1, 170.0);
    let fork = Turtle {
        p: at_fork.p,
        t: Vec3::new(deg::<S>(150.0).cos(), S::zero(), deg::<S>(150.0).sin()),
    };
    let (pedicel, at_bud) = fork.arc(0.42, 130.0);
    StemTubes {
        lower: tube_arc(lower, STEM_R, tol),
        arch: tube_arc(arch, ARCH_R, tol),
        pedicel: tube_arc(pedicel, 0.032, tol),
        at_flower,
        at_bud,
    }
}

/// `a` and `b` made one body across the face they share. Their
/// interiors are disjoint, so the union's volume is the parts' sum.
fn glued<S: Scalar>(what: &str, a: &AtRestBody<S>, b: &AtRestBody<S>, tol: Tol) -> BooleanBody<S> {
    let parts = volume(a, tol) + volume(b, tol);
    expect_seamed(what, check(try_union(a, b, tol), parts, tol), parts)
}

/// `first`, and its copies a third and two thirds of a turn round the
/// line through `pivot` along `axis`.
///
/// An array of three, and so are [`bud`]'s and [`sepals`]' returns:
/// [`plant`] names the bodies through a `zip`, which would drop a fourth
/// one without a word.
fn three_round<S: Scalar>(
    what: &str,
    first: Body<S>,
    pivot: Point3<S>,
    axis: Vec3<S>,
    tol: Tol,
) -> [Body<S>; 3] {
    let first = finished(what, first, tol);
    let turned = |thirds: i128| {
        let turn = RigidMotion::rotation_about_normalized_axis(
            pivot,
            axis,
            S::tau() * S::integer(thirds) / S::integer(3),
        )
        .expect("the axis has a direction");
        first
            .moved_by(&Isometry::Proper(turn), tol)
            .unwrap_or_else(|e| panic!("{what} turns about its axis: {e}"))
            .into_body()
    };
    let (second, third) = (turned(1), turned(2));
    [first.into_body(), second, third]
}

/// How far a **neck** cone of half-angle `half_angle` rises above the
/// globe's truncation circle to reach the throat radius `neck_r`:
/// `(r_top − neck_r) / tan α`. The [`meridian`] draws the cone with it,
/// and the placement reads from it where the globe's centre ends up with
/// a neck in front of it.
pub fn neck_drop<S: Scalar>(globe: S, top: S, neck_r: S, half_angle: S) -> S {
    let r_top = (globe.powi(2) - top.powi(2)).sqrt();
    (r_top - neck_r) / half_angle.tan()
}

/// The lantern/bud **meridian**: the closed profile a flower or a
/// pre-tepal is revolved from, in sketch `(s, t)` with the axis along
/// `t`. Shared by [`lantern`] (revolved FULL) and [`bud`] (revolved
/// PARTIAL).
///
/// `stretch` — the belly is the globe of radius `globe` stretched by it
/// along the axis: 1 is the flower's ball, and more a bud's ovoid. `top`
/// and `mouth` are heights on the ball, before the stretch.
///
/// `neck` — the throat radius and the neck cone's half-angle — is
/// what a flower welded to a TUBE needs and a bud on a tripod cannot
/// use. With it the profile opens at a throat disk of that radius and
/// rises to the shoulder along a [`neck_drop`] cone, so the revolved
/// body's topmost curved wall is a cone whose rim circle is a circle
/// of the throat radius about the flower axis, in the plane through
/// the attachment point — which is exactly a tube's meridian circle
/// at the station whose tangent that axis is. Without it the profile
/// opens flat at `r_top`: the attachment disk a bud's tepal is
/// truncated by, whose three tilted axes have no such station to
/// share.
#[allow(clippy::too_many_arguments)] // the last is the run-tolerance witness
fn meridian<S: Scalar>(
    globe: f64,
    stretch: f64,
    top: f64,
    mouth: f64,
    lip_r: f64,
    lip_drop: f64,
    neck: Option<(f64, f64)>,
    tol: Tol,
) -> ConstructedLoop<S> {
    let r_top = (globe.powi(2) - top.powi(2)).sqrt();
    let r_mouth = (globe.powi(2) - mouth.powi(2)).sqrt();
    let shoulder = neck.map_or(0.0, |(nr, a)| neck_drop(globe, top, nr, a));
    let centre = shoulder + stretch * top;
    let t_mouth = centre + stretch * mouth;
    let t_end = t_mouth + lip_drop;
    let opening = match neck {
        Some((nr, _)) => start(p2(0.0, 0.0))
            .line_to(p2(nr, 0.0), tol)
            .expect("lantern throat disk")
            .line_to(p2(r_top, shoulder), tol)
            .expect("lantern neck cone"),
        None => start(p2(0.0, 0.0))
            .line_to(p2(r_top, 0.0), tol)
            .expect("lantern attachment disk"),
    };
    opening
        // The belly: the globe's arc about its centre, stretched along
        // the axis and swept the long way round the equator (Ccw in
        // sketch (s, t)).
        .ellipse_to(
            Stretched {
                c: p2(0.0, centre),
                along: v2(0.0, 1.0),
                factor: real(stretch),
                winding: ArcSweep::Ccw,
                p: p2(r_mouth, t_mouth),
            },
            tol,
        )
        .expect("lantern belly rides the globe")
        .line_to(p2(lip_r, t_end), tol)
        .expect("lantern pucker cone")
        .line_to(p2(0.0, t_end), tol)
        .expect("lantern lip disk")
        .line_to(Start, tol)
        .expect("lantern axis seam")
        .into()
}

/// A **lantern**: the closed globular flower. A full revolve whose
/// wall is a sphere ZONE of radius `globe`, truncated at `top` above
/// the centre and at `mouth` below it, then closed by a conical pucker
/// of drop `lip_drop` down to a disk of radius `lip_r` — the three
/// tepal tips meeting under the lantern. Above the zone it opens
/// through a NECK cone — `neck` is that cone's throat radius (the
/// stem tube's own) and its half-angle — to a throat disk sitting in
/// the attachment plane.
///
/// Faces: throat plane, neck cone, sphere zone, the torus band its
/// MOUTH is rolled into ([`roll_the_mouth`]), pucker cone, mouth plane.
#[allow(clippy::too_many_arguments)] // the last is the run-tolerance witness
fn lantern<S: Scalar>(
    attach: Point3<S>,
    dir: Vec3<S>,
    globe: f64,
    top: f64,
    mouth: f64,
    lip_r: f64,
    lip_drop: f64,
    neck: (f64, f64),
    mouth_roll: f64,
    tol: Tol,
) -> Body<S> {
    // Sketch frame: origin at the attachment point, v along the
    // flower axis (into the flower), u the in-plane radial — the
    // flower axis turned a quarter turn in the plant's own plane,
    // i.e. crossed with ŷ.
    let plane = sketch_frame::<S>(attach, dir.cross(Vec3::unit_y()), dir, tol);
    let sharp = revolve(
        &validated(
            plane,
            vec![meridian(
                globe,
                1.0,
                top,
                mouth,
                lip_r,
                lip_drop,
                Some(neck),
                tol,
            )],
            tol,
        )
        .expect("lily profile validates"),
        sketch_axis(),
        Revolution::Full,
        tol,
    )
    .expect("lantern revolves")
    .body;
    // The globe centre's depth along the flower axis: the neck, then
    // the globe's own truncation height.
    let centre = neck_drop(globe, top, neck.0, neck.1) + top;
    roll_the_mouth(sharp.into_body(), attach, dir, centre, mouth_roll, tol)
}

/// The lantern with its **mouth rolled**: `fillet_edges` along the
/// circle where the sphere zone meets the conical pucker, at radius
/// `roll`, softening the rim the tepal tips make.
///
/// The edge is selected BY DESCRIPTION, in two steps, and neither
/// reads a coordinate against a tolerance: the sphere × cone edges
/// (`query::edge_adjacent_matches`) are the lantern's two latitude
/// circles, the shoulder above the globe centre and the mouth below
/// it, and the mouth is the one deeper along the flower axis than the
/// globe centre (`centre`, measured from the attachment point), which
/// it is by `mouth` and the shoulder is short of by `top`.
fn roll_the_mouth<S: Scalar>(
    sharp: Body<S>,
    attach: Point3<S>,
    dir: Vec3<S>,
    centre: f64,
    roll: f64,
    tol: Tol,
) -> Body<S> {
    let depth = |e: EdgeKey| {
        let c = sharp
            .get_curve_geom(sharp.get_edge(e).expect("an edge of the lantern").curve)
            .and_then(|g| g.certified())
            .expect("a revolved rim carries a certified carrier");
        let (t0, t1) = c.params();
        (c.carrier().eval((t0 + t1) * S::from_f64(0.5)) - attach)
            .dot(dir)
            .f()
    };
    let mouth: Vec<EdgeKey> = query::all_edges(&sharp)
        .into_iter()
        .filter(|&e| {
            query::edge_adjacent_matches(
                &sharp,
                e,
                SurfaceKindSet::just(SurfaceKind::Sphere),
                SurfaceKindSet::just(SurfaceKind::Cone),
            )
        })
        .filter(|&e| depth(e) > centre)
        .collect();
    assert_eq!(
        mouth.len(),
        1,
        "the lantern's mouth is one circle, one closed edge"
    );
    fillet_edges(
        &finished("the sharp lantern", sharp.clone(), tol),
        &mouth,
        real(roll),
        tol,
    )
    .unwrap_or_else(|e| panic!("the lantern's mouth rolls at r = {roll}: {:?}", e.error))
    .body
    .into_body()
}

/// The **corm**: the swollen underground stem-base a *Calochortus*
/// rises from each spring.
///
/// It is the stem's OWN base, swollen, with the axis running through
/// it: a sphere-zone swelling with a coaxial BORE at the stem's
/// diameter, threaded on the stem's foot. Its two planar caps are
/// therefore annuli.
///
/// Sketch frame: origin on the corm's top plane, `v` pointing DOWN
/// into the corm, so `t` is depth.
fn corm<S: Scalar>(
    top_z: f64,
    globe: f64,
    shoulder: f64,
    base: f64,
    bore_r: f64,
    tol: Tol,
) -> Body<S> {
    let r_top = (globe.powi(2) - shoulder.powi(2)).sqrt();
    let r_base = (globe.powi(2) - base.powi(2)).sqrt();
    let t_base = shoulder + base;
    let lp: ConstructedLoop<S> = start(p2(bore_r, 0.0))
        .line_to(p2(r_top, 0.0), tol)
        .expect("corm shoulder annulus")
        // The flank rides the corm's own sphere, about its centre —
        // authored centre-first, as the lantern's belly is.
        .arc_to(
            Center {
                c: p2(0.0, shoulder),
                winding: ArcSweep::Ccw,
                p: p2(r_base, t_base),
            },
            tol,
        )
        .expect("corm flank rides the sphere")
        .line_to(p2(bore_r, t_base), tol)
        .expect("corm base annulus")
        .line_to(Start, tol)
        .expect("corm bore wall")
        .into();
    // Drawn down from the corm's top: the xy plane turned a quarter
    // turn BACK about x̂, so sketch `v` runs down −ẑ.
    let plane = SketchPlane::from_frame(RigidMotion::turned(
        p3(0.0, 0.0, top_z),
        UnitVec3::exact_x(),
        Turns::quarters(-1),
    ));
    revolve(
        &validated(plane, vec![lp], tol).expect("corm profile validates"),
        sketch_axis(),
        Revolution::Full,
        tol,
    )
    .expect("corm revolves")
    .body
    .into_body()
}

/// The stem's **foot**: the straight basal internode, a plain circular
/// cylinder standing in the corm's socket and rising to the world
/// origin, where the turtle's first arc begins.
///
/// Three 120° arcs of one carrier (`circle_split`), not a whole
/// circle: a boolean operand's curved wall must be maximal-faced, and
/// the split count is part of what the seam looks like.
fn foot<S: Scalar>(z0: f64, z1: f64, r: f64, tol: Tol) -> Body<S> {
    let rim = pncad::profile::circle_split(p2(0.0, 0.0), real(r), 3, S::zero(), tol)
        .expect("the foot's three-arc rim authors");
    let plane = SketchPlane::xy_at(p3(0.0, 0.0, z0));
    let profile = validated(plane, vec![rim.into()], tol).expect("foot profile validates");
    extrude(
        &profile,
        Extrusion::straight(real(z1 - z0), ExtrudeSide::Along),
        tol,
    )
    .expect("the foot extrudes")
    .body
    .into_body()
}

/// The corm's dimensions and the socket the stem stands in. The
/// socket's radius IS the stem tube's, because the two are the same
/// stem: one number, used twice.
const CORM_TOP_Z: f64 = -0.28;
/// See [`CORM_TOP_Z`].
pub const CORM_GLOBE: f64 = 0.30;
/// Depth of the corm's sphere centre below its top plane.
pub const CORM_SHOULDER: f64 = 0.22;
/// Depth of the base truncation below that centre.
pub const CORM_BASE: f64 = 0.22;
/// The stem's radius — the lower tube's, the bore's, and the foot's:
/// one number, because they are one stem.
pub const STEM_R: f64 = 0.060;
/// Where the foot's root end stops, below the corm.
pub const FOOT_BOTTOM_Z: f64 = -0.92;

/// A body's exact volume, read out at `f64`.
pub fn volume<S: Scalar>(b: &Body<S>, tol: Tol) -> f64 {
    pncad::topo::mass_properties(&crate::booleans::at_rest(b, tol), tol, crate::printed())
        .expect("the volume integrates")
        .enclosure
        .volume
        .f()
}

/// The rootstock's two parts as authored: the [`corm`] and the
/// [`foot`] threaded through its bore.
pub fn rootstock_parts<S: Scalar>(tol: Tol) -> (AtRestBody<S>, AtRestBody<S>) {
    let corm = corm(
        CORM_TOP_Z,
        CORM_GLOBE,
        CORM_SHOULDER,
        CORM_BASE,
        STEM_R,
        tol,
    );
    let foot = foot(FOOT_BOTTOM_Z, 0.0, STEM_R, tol);
    (
        finished("the corm", corm, tol),
        finished("the foot", foot, tol),
    )
}

/// The **rootstock**: the corm and the foot made ONE body, through the
/// contact they were authored to share — the corm's bore wall against
/// the foot's own cylinder.
fn rootstock<S: Scalar>(tol: Tol) -> BooleanBody<S> {
    let (corm, foot) = rootstock_parts::<S>(tol);
    glued(
        "the rootstock (corm unioned with the foot at their socket)",
        &corm,
        &foot,
        tol,
    )
}

/// A **bud**: a pre-tepal, a PARTIAL revolve of the [`meridian`], and
/// its copies a third and two thirds of a turn round the bud's axis
/// ([`three_round`]). Their own axes form a narrow TRIPOD about it, and
/// the wedges are rolled so that they nest like a pinwheel.
///
/// This is what an unopened *Calochortus* actually is — not a small
/// version of the open flower, but three tepals not yet fused, each
/// wrapping past its neighbour.
///
/// Each belly is an ovoid, `globe` across and `stretch` times that along
/// its own axis. The three knobs that place it, and what they do:
///
/// - `tilt` — how far a segment's axis leans off the bud's own. The
///   tripod is pivoted at the **attachment**, the point the pedicel
///   enters, so the tilt splays the TIPS apart. A few degrees is plenty,
///   because the splay is amplified by the whole length of the pucker:
///   what is a narrow tripod at the neck is a visible parting at the tip.
/// - `lean` — WHICH WAY it leans, as an angle relative to the segment's
///   own position round the bud. At 0 a segment leans outward along its
///   own radius, which is a symmetric tripod and reads as a
///   three-pointed star. At a quarter turn it leans SIDEWAYS, across its
///   neighbour, and the result is chiral: that is the pinwheel.
/// - `span` — the angular width of a segment. Above a third of a turn
///   the three overlap, which is what makes them nest rather than
///   merely abut.
///
/// `revolve` takes its axis in sketch coordinates ([`sketch_axis`]), so
/// a tilted axis is spelled by tilting the sketch plane. The segments
/// overlap each other on purpose, and stay three bodies.
#[allow(clippy::too_many_arguments)]
fn bud<S: Scalar>(
    attach: Point3<S>,
    dir: Vec3<S>,
    globe: f64,
    stretch: f64,
    top: f64,
    mouth: f64,
    lip_r: f64,
    lip_drop: f64,
    tilt: S,
    lean: S,
    span: S,
    tol: Tol,
) -> [Body<S>; 3] {
    // The radials across the bud's axis, by angle from the in-plane one
    // (the axis crossed with ŷ) toward ŷ. The first segment's place is
    // angle zero.
    let radial = |a: S| dir.cross(Vec3::unit_y()) * a.cos() + Vec3::unit_y() * a.sin();
    // The segment's own axis, the bud's leaned `tilt` toward `lean`, and
    // the radial its wedge starts at, half a span before its place.
    // `revolve` turns right-handed about the axis, which is the direction
    // of DECREASING angle here, so the wedge lands centred a full `span`
    // short of the place, measured and pinned in
    // `review_probes::the_buds_three_axes_form_the_authored_tripod`.
    // The lean read off the wedge's own centre is `lean + span`, which is
    // still a pinwheel.
    //
    // `axis_frame` keeps the axis and the radial yields its component
    // along it, since that radial is perpendicular to the BUD's axis and
    // not to the segment's.
    let spine = axis_frame::<S>(
        attach,
        dir * tilt.cos() + radial(lean) * tilt.sin(),
        radial(-real::<S>(0.5) * span),
        tol,
    );
    // The meridian plane is the spine frame's own (u, w): the frame
    // turned a quarter turn about its u.
    let plane = SketchPlane::from_frame(
        spine
            .compose(RigidMotion::turned(
                Point3::origin(),
                UnitVec3::exact_x(),
                Turns::quarters(1),
            ))
            .expect("a turn of a finite frame is finite"),
    );
    let tepal = revolve(
        &validated(
            plane,
            // No neck: the segment's axis LEANS off the pedicel's
            // tangent, so there is no station whose meridian circle a
            // neck could be cut to.
            vec![meridian(
                globe, stretch, top, mouth, lip_r, lip_drop, None, tol,
            )],
            tol,
        )
        .expect("bud profile validates"),
        sketch_axis(),
        Revolution::Partial(span),
        tol,
    )
    .expect("bud segment revolves")
    .body
    .into_body();
    three_round("a pre-tepal", tepal, attach, dir, tol)
}

/// A blade's cross-section: a LANCEOLATE lens — two circular arcs,
/// one per face, meeting at the two sharp margins at `±width/2` on a
/// chord. The upper arc rises `ridge` above the chord at the midrib
/// and the lower one drops `keel` below it. The two rises are
/// DIFFERENT, so the blade is asymmetric about its own chord.
///
/// Each arc is the one circle through its two margins and its apex. The
/// margins are the section's only corners.
///
/// The lofted blades take the same lens, one per station, its three
/// numbers eased along the spine ([`Plan`]): every section is two arcs
/// on the same two margins, so a loft matches them segment to segment.
#[derive(Clone, Copy, Debug)]
pub struct Lance {
    /// Chord length, margin to margin — the blade's width.
    pub width: f64,
    /// Rise of the upper arc above the chord.
    pub ridge: f64,
    /// Drop of the lower arc below the chord.
    pub keel: f64,
}

impl Lance {
    /// The lens, wound counterclockwise in the sketch `(s, t)` frame
    /// from the `+s` margin: over the ridge to the `−s` margin, then
    /// under the keel back.
    fn outline<S: Scalar>(self, tol: Tol) -> Vec<ConstructedLoop<S>> {
        let half = 0.5 * self.width;
        let closed = start(p2::<S>(half, 0.0))
            .arc_to(
                Via {
                    q: p2::<S>(0.0, self.ridge),
                    p: p2::<S>(-half, 0.0),
                },
                tol,
            )
            .expect("the blade's ridge arc")
            .arc_to(
                Via {
                    q: p2::<S>(0.0, -self.keel),
                    p: Start,
                },
                tol,
            )
            .expect("the blade's keel arc");
        vec![closed.into()]
    }

    /// Linear blend, field by field.
    fn lerp(self, other: Self, s: f64) -> Self {
        let f = |a: f64, b: f64| a + (b - a) * s;
        Self {
            width: f(self.width, other.width),
            ridge: f(self.ridge, other.ridge),
            keel: f(self.keel, other.keel),
        }
    }
}

/// A **keeled leaf blade**: one section swept along a gently arching
/// circular arc.
///
/// The arc leaves `base` along `dir` and runs for `len`, turning through
/// `curl` radians toward world `z`. It runs through the midrib, the
/// middle of the section's chord, and the section stands square to it,
/// one width from base to tip.
#[derive(Clone, Copy, Debug)]
pub struct SweptLeaf {
    pub base: Point3<f64>,
    dir: Vec3<f64>,
    pub len: f64,
    pub section: Lance,
    /// Negative: the blade arches over, as a basal leaf does.
    pub curl: f64,
}

impl SweptLeaf {
    fn build<S: Scalar>(self, tol: Tol) -> Body<S> {
        let (_, up, across) = blade_frame::<S>(self.dir.map(real), Vec3::unit_z(), tol);
        let section = validated(
            sketch_frame(self.base.map(real), across, up, tol),
            self.section.outline(tol),
            tol,
        )
        .expect("the leaf's section validates");
        // The arc's centre stands off the midrib along the section's `t`,
        // and the turn's axis runs through it, parallel to the chord.
        let arc = PathLeg::Turn {
            axis: RevolveAxis {
                origin: p2(0.0, self.len / self.curl),
                dir: v2(-1.0, 0.0),
            },
            angle: real(self.curl),
        };
        path_sweep(&section, &[arc], tol)
            .expect("the leaf sweeps along its arc")
            .body
            .into_body()
    }
}

/// `lily_leaf_b`, the short swept leaf; `lily_leaf_c` is its mirror
/// image [`across_the_stem`].
pub const LEAF_B: SweptLeaf = SweptLeaf {
    base: Point3::new(-0.03, -0.06, 0.06),
    dir: Vec3::new(-0.68, -0.55, 0.44),
    len: 1.25,
    section: Lance {
        width: 0.170,
        ridge: 0.015,
        keel: 0.007,
    },
    curl: -0.40,
};

/// **The plane the two short leaves are mirrored across**: upright,
/// through the foot's axis, square to the plant's plane (the one the
/// stem arches in), so `lily_leaf_c` stands opposite `lily_leaf_b`
/// across the stem.
///
/// # Panics
///
/// Never: the normal is a unit axis.
pub fn across_the_stem<S: Scalar>(tol: Tol) -> pncad::topo::Reflection<S> {
    pncad::topo::Reflection::across(p3(0.0, 0.0, 0.0), v3(1.0, 0.0, 0.0), tol)
        .expect("the plane across the stem has a normal")
}

/// The long basal leaf's blade direction at its base, and its spine,
/// named rather than inlined because
/// `review_probes::the_lofted_blade_tapers_and_rolls_in_the_stored_geometry`
/// builds a SECOND leaf from the very same numbers with the twist set
/// to zero, and measures the roll as the angle between the two. A
/// re-typed copy of these numbers would let the two drift and the
/// measurement would quietly stop meaning anything.
pub const LEAF_A_DIR: Vec3<f64> = Vec3::new(-0.72, 0.52, 0.16);
/// See [`LEAF_A_DIR`].
pub const LEAF_A_UP: Vec3<f64> = Vec3::new(0.0, 0.0, 1.0);
/// How high on the lower stem's axis the long leaf grows from
/// ([`leaf_a_root`]).
pub const LEAF_A_ROOT_Z: f64 = 0.11;
/// Wall 7's carving ball, the one that cuts a tepal seam into the
/// lantern's zone sphere off its chart's polar axis: its centre, and
/// [`WALL7_BALL_RADIUS`]. The wall carves with it at the walls' scalar
/// and again in `f64` to draw, and a review row measures it, so it is
/// spelled once.
pub const WALL7_BALL_CENTER: Point3<f64> = Point3::new(-2.80, 0.0, 0.90);
/// See [`WALL7_BALL_CENTER`].
pub const WALL7_BALL_RADIUS: f64 = 0.16;
/// See [`LEAF_A_DIR`].
pub const LEAF_A_LEN: f64 = 5.10;
/// See [`LEAF_A_DIR`]. Negative: the blade arches OVER, which is what
/// a basal leaf lying along the ground does.
pub const LEAF_A_CURL: f64 = -0.62;
/// The long basal leaf's sheath ([`leaf_a`]): its length from the root
/// to the blade's base, and its curl, positive because it turns the
/// other way from the blade.
pub const LEAF_A_SHEATH_LEN: f64 = 0.34;
/// See [`LEAF_A_SHEATH_LEN`].
pub const LEAF_A_SHEATH_CURL: f64 = 0.85;

/// The long basal leaf's section plan: a narrow lens where it meets
/// the stem, a wide flat one at the belly a fifth of the way out, and
/// a small one — never a point — at the tip. The roll is 160
/// degrees eased hard toward the tip (exponent 2.6), so the blade lies
/// flat for most of its length and does its turning near the end, the
/// way a real *Calochortus* leaf does.
pub fn leaf_a_plan() -> Plan {
    Plan {
        base: Lance {
            width: 0.170,
            ridge: 0.028,
            keel: 0.020,
        },
        belly: Lance {
            width: 0.420,
            ridge: 0.034,
            keel: 0.016,
        },
        belly_at: 0.22,
        tip: Lance {
            width: 0.060,
            ridge: 0.010,
            keel: 0.006,
        },
        roll0: 0.0,
        twist: 160.0,
        twist_ease: 2.6,
    }
}

/// The lofted blades' skin fit degree along the spine.
const BLADE_V_DEGREE: usize = 3;

/// Stations along the long leaf's blade. The skin interpolates the
/// sections it is given, so a roll of half a turn wants them dense
/// enough that it cuts no visible corner between two.
pub const LOFT_STATIONS: usize = 17;
/// Stations along the long leaf's sheath, its base section included.
const SHEATH_STATIONS: usize = 9;
/// Stations along a sepal — shorter blades, gentler roll.
const SEPAL_STATIONS: usize = 13;

// ---------------------------------------------------------------
// The LOFTED blade: a section that tapers and rolls
// ---------------------------------------------------------------

/// How a lofted blade's section changes from attachment to tip, and
/// how it rolls on the way.
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    /// The attachment section, where the blade meets the stem.
    pub base: Lance,
    /// The widest section — the blade's belly.
    pub belly: Lance,
    /// Where the belly sits, as a fraction of the spine.
    pub belly_at: f64,
    /// The tip section: a small lens, never a POINT, since a section
    /// of zero width has no chord for its arcs to stand on.
    pub tip: Lance,
    /// Roll about the spine AT THE BASE, degrees. The spine's bend
    /// and the blade's facing are independent choices, and this is
    /// what separates them: `curl` decides which way the spine arcs
    /// (toward the frame's `v`), `roll0` decides which way the blade
    /// faces once it gets there. A sepal wants to arc outward from
    /// the flower and still show its face to a viewer standing to one
    /// side, which is `curl` in the radial plane and `roll0` a quarter
    /// turn off it.
    pub roll0: f64,
    /// FURTHER roll from base to tip, degrees.
    pub twist: f64,
    /// Roll easing exponent: the roll at fraction `s` of the spine is
    /// `twist * s^ease`. A real *Calochortus* leaf lies flat for most
    /// of its length and does its twisting near the tip, which is
    /// `ease` above 1.
    pub twist_ease: f64,
}

impl Plan {
    /// The section at fraction `s` of the spine.
    fn at(self, s: f64) -> Lance {
        if s < self.belly_at {
            self.base.lerp(self.belly, s / self.belly_at)
        } else {
            self.belly
                .lerp(self.tip, (s - self.belly_at) / (1.0 - self.belly_at))
        }
    }
}

/// A **lofted blade**: a [`SweptLeaf`]'s arching circular spine, with a
/// section that CHANGES station to station and a frame that ROLLS about
/// the spine.
///
/// [`loft_body`] takes the sections and the placements as separate
/// lists, so both are ours to author: section `k` is `plan.at(s_k)`
/// and placement `k` is the spine frame at `s_k` rolled by
/// `plan.twist * s_k^twist_ease` about the spine's own tangent.
///
/// The spine is a circular arc of length `len` turning through `curl`
/// toward `up`, sampled at `stations` exact points. Two live walls bound
/// what this can be asked for: the tip may not close to a point (a
/// zero-width section is a degenerate segment), and each SLAB — each
/// adjacent pair of stations — may not turn past π, because the loft's
/// stacking statement is a fold over those pairs and a slab that turns
/// further stacks against its own base section's normal and refuses
/// `ReversedStacking` naming itself. So the bound on the stacking is on
/// `curl / (stations − 1)`, not on `curl`. A third wall is on `curl`
/// itself: the spine is an arc of one radius, so past a full turn it
/// returns through its own body, and the loft's at-rest finish refuses
/// that `SelfIntersecting`, on the wall a turn of the spine apart (the
/// sweep crate's
/// `bool6_per_slab_stacking::a_curl_past_a_full_turn_refuses_where_the_spine_revisits_itself`).
///
/// `review_probes::the_spine_curl_wall_re_measured` pins the two walls
/// on `curl`, the per-slab stacking and the full turn: 6.0 rad coils at
/// 17 stations, 9.0 and 13.0 refuse where the blade revisits itself,
/// and 10.0 rad refuses `ReversedStacking` at 4; it does not pin the
/// tip wall.
#[allow(clippy::too_many_arguments)] // the 8th is the run-tolerance witness
pub fn lofted_blade<S: Scalar>(
    base: Point3<S>,
    dir: Vec3<S>,
    up: Vec3<S>,
    len: f64,
    curl: f64,
    plan: Plan,
    stations: usize,
    tol: Tol,
) -> Body<S> {
    try_lofted_blade::<S>(base, dir, up, len, curl, plan, stations, tol)
        .expect("the lofted blade skins its own sections")
        .body
        .into_body()
}

/// [`lofted_blade`] with the refusal surfaced instead of expected, for
/// `review_probes::the_spine_curl_wall_re_measured`.
#[allow(clippy::too_many_arguments)] // the 8th is the run-tolerance witness
pub fn try_lofted_blade<S: Scalar>(
    base: Point3<S>,
    dir: Vec3<S>,
    up: Vec3<S>,
    len: f64,
    curl: f64,
    plan: Plan,
    stations: usize,
    tol: Tol,
) -> Result<pncad::sweep::Lofted<S>, pncad::sweep::LoftError> {
    let (sections, places): (Vec<_>, Vec<_>) = blade_stations(
        base,
        blade_frame(dir, up, tol),
        len,
        curl,
        plan,
        stations,
        tol,
    )
    .unzip();
    loft_body::<S>(
        &sections,
        &places,
        &pncad::sweep::LoftMatch::InOrder,
        BLADE_V_DEGREE,
        tol,
    )
}

/// A lofted blade's stations, base to tip: section `k` is `plan.at(s_k)`
/// at fraction `s_k` of the arc, rolled `roll0 + twist * s_k^twist_ease`.
fn blade_stations<S: Scalar>(
    base: Point3<S>,
    frame: BladeFrame<S>,
    len: f64,
    curl: f64,
    plan: Plan,
    stations: usize,
    tol: Tol,
) -> impl Iterator<Item = (Vec<ConstructedLoop<S>>, SketchPlane<S>)> {
    (0..stations).map(move |k| {
        #[allow(clippy::cast_precision_loss)]
        let s = (k as f64) / ((stations - 1) as f64);
        // from_f64: owed(an-eased-roll-has-no-power-at-the-scalar) — the share raised to the
        //   plan's exponent, which the scalar has no power function to form
        let eased = S::from_f64(s.powf(plan.twist_ease));
        let roll = deg::<S>(plan.roll0) + deg::<S>(plan.twist) * eased;
        let a = real::<S>(curl) * (S::integer(k) / S::integer(stations - 1));
        let r = real::<S>(len) / real(curl);
        blade_station(base, frame, r, a, roll, plan.at(s), tol)
    })
}

/// One station of a lofted blade whose spine is a circular arc of
/// signed radius `r` leaving `base` along the frame's `d` and turning
/// toward its `v`: the point `a` radians round that arc, the section
/// placed normal to the arc there and rolled `roll` about its tangent.
/// The arc turns in the `(d, v)` plane about `u`, so `u` itself is
/// fixed and the roll is the only other motion.
fn blade_station<S: Scalar>(
    base: Point3<S>,
    (d, v, u): BladeFrame<S>,
    r: S,
    a: S,
    roll: S,
    section: Lance,
    tol: Tol,
) -> (Vec<ConstructedLoop<S>>, SketchPlane<S>) {
    let (sa, ca) = (a.sin(), a.cos());
    let p = base + d * (r * sa) + v * (r * (S::one() - ca));
    let vk = v * ca - d * sa;
    let (st, ct) = (roll.sin(), roll.cos());
    let uu = u * ct + vk * st;
    let vv = vk * ct - u * st;
    (section.outline(tol), sketch_frame(p, uu, vv, tol))
}

/// Where the long leaf grows from: the point on the lower stem's axis
/// [`LEAF_A_ROOT_Z`] above the ground, so the leaf's lower end sits in
/// the middle of the stem's tube. The stem's walk starts at the origin
/// heading up, so the axis there is its ring at the angle whose rise is
/// that height.
fn leaf_a_root<S: Scalar>() -> Point3<S> {
    let (lower, _) = lower_stem::<S>();
    let ring: S = real(lower.ring);
    let th = (real::<S>(LEAF_A_ROOT_Z) / ring).asin();
    lower.center + (lower.radial * th.cos() + Vec3::unit_z() * th.sin()) * ring
}

/// The long leaf's spine as `(root, sheath frame, base, blade frame)`.
/// The sheath leaves [`leaf_a_root`] in the blade's frame turned back
/// through [`LEAF_A_SHEATH_CURL`], so after [`LEAF_A_SHEATH_LEN`] it
/// arrives at the blade's base along `LEAF_A_DIR`: two circular arcs in
/// one plane, meeting G1 there.
pub fn leaf_a_spine<S: Scalar>(tol: Tol) -> (Point3<S>, BladeFrame<S>, Point3<S>, BladeFrame<S>) {
    let (d, v, u) = blade_frame::<S>(LEAF_A_DIR.map(real), LEAF_A_UP.map(real), tol);
    let sheath_curl: S = real(LEAF_A_SHEATH_CURL);
    let (sc, cc) = sheath_curl.sin_cos();
    let (ds, vs) = (d * cc - v * sc, v * cc + d * sc);
    let root = leaf_a_root();
    let r = real::<S>(LEAF_A_SHEATH_LEN) / sheath_curl;
    let base = root + ds * (r * sc) + vs * (r * (S::one() - cc));
    (root, (ds, vs, u), base, (d, v, u))
}

/// The long basal leaf, sheath and blade in ONE loft, the blade's base
/// section an interior station. The sheath carries the base section
/// unchanged out of the stem, curling down and out of it; the blade
/// then arches over the other way, along the ground.
pub fn leaf_a<S: Scalar>(plan: Plan, tol: Tol) -> Body<S> {
    let (root, sheath_frame, base, frame) = leaf_a_spine(tol);
    let sheath_plan = Plan {
        belly: plan.base,
        tip: plan.base,
        twist: 0.0,
        ..plan
    };
    // The sheath's last station is the blade's first.
    let sheath = blade_stations(
        root,
        sheath_frame,
        LEAF_A_SHEATH_LEN,
        LEAF_A_SHEATH_CURL,
        sheath_plan,
        SHEATH_STATIONS,
        tol,
    )
    .take(SHEATH_STATIONS - 1);
    let blade = blade_stations(
        base,
        frame,
        LEAF_A_LEN,
        LEAF_A_CURL,
        plan,
        LOFT_STATIONS,
        tol,
    );
    let (sections, places): (Vec<_>, Vec<_>) = sheath.chain(blade).unzip();
    loft_body::<S>(
        &sections,
        &places,
        &pncad::sweep::LoftMatch::InOrder,
        BLADE_V_DEGREE,
        tol,
    )
    .expect("the long leaf skins its sheath and blade as one loft")
    .body
    .into_body()
}

/// The three **sepals**, the feature that reads as *pulchellus*: long
/// pointed blades that spread from high on the globe and project past
/// it. One lofted blade and its copies round the flower's axis
/// ([`three_round`]).
///
/// # They meet the globe TANGENTIALLY, and provably never re-enter it
///
/// Write `G` for the globe centre, `R` for its radius, and take the
/// sepal's own outward normal
///
/// ```text
/// n(θ, φ) = cos θ · (−axis) + sin θ · rad(φ)
/// ```
///
/// at polar angle `theta` from the flower's upper pole. Then:
///
/// - the base sits at `G + (R + keel) · n`, so the blade's KEEL — its
///   deepest point below its own chord, and the only part of the
///   section on the globe's side — grazes the sphere exactly. Not
///   near it: the offset IS the keel the section declares;
/// - the spine leaves along `τ = sin θ · axis + cos θ · rad`, which is
///   perpendicular to `n` and therefore TANGENT to the sphere;
/// - `up` is `n`, so a POSITIVE `curl` bends the spine along `+n`,
///   away from the globe. The spine point at arc angle `a` is then
///   `G + ((R + keel) + r(1 − cos a))·n + r sin a·τ` with `n ⊥ τ`, so
///   its distance from `G` is
///   `√[((R + keel) + r(1 − cos a))² + (r sin a)²] ≥ R + keel`
///   for every `a`, the two summands being non-negative. The sepal is
///   outside the globe at its base and gets monotonically no closer.
///
/// The blade starts APPRESSED — at `roll0 = 0` its broad face lies
/// against the sphere, which is how a sepal sits — and its `twist`
/// then rolls the face outward toward the tip.
#[allow(clippy::too_many_arguments)]
fn sepals<S: Scalar>(
    globe_center: Point3<S>,
    axis: Vec3<S>,
    globe: f64,
    theta: S,
    phi: S,
    len: f64,
    curl: f64,
    plan: Plan,
    tol: Tol,
) -> [Body<S>; 3] {
    // The radial at angle `phi` round the flower's axis, measured from
    // the in-plane one (the axis crossed with ŷ) toward ŷ.
    let rad = axis.cross(Vec3::unit_y()) * phi.cos() + Vec3::unit_y() * phi.sin();
    let (st, ct) = (theta.sin(), theta.cos());
    // `n`, the outward normal there: `-axis` is the flower's upper pole,
    // the axis pointing INTO the flower. `tau` is the tangent, running
    // outward and down.
    let n = -axis * ct + rad * st;
    let tau = axis * st + rad * ct;
    // The offset that makes the keel graze rather than pierce.
    let base = globe_center + n * (real::<S>(globe) + real(plan.base.keel));
    let sepal = lofted_blade::<S>(base, tau, n, len, curl, plan, SEPAL_STATIONS, tol);
    three_round("a sepal", sepal, globe_center, axis, tol)
}

/// A blade's local frame as three world vectors: the spine's start
/// tangent, the direction it curls toward, and the section's width
/// axis. See [`blade_frame`].
type BladeFrame<S> = (Vec3<S>, Vec3<S>, Vec3<S>);

/// The right-handed `(d, v, u)` blade frame: `d` the spine's start
/// tangent, `v` the direction the blade curls toward, and `u = v x d`,
/// so a sketch plane built on `(u, v)` has `d` for its normal. Shared
/// by [`SweptLeaf`] and [`lofted_blade`], so both sit in the SAME frame.
///
/// [`axis_frame`] keeps the tangent and yields `up` to it.
fn blade_frame<S: Scalar>(dir: Vec3<S>, up: Vec3<S>, tol: Tol) -> BladeFrame<S> {
    let f = axis_frame(Point3::origin(), dir, up, tol);
    let (d, v) = (f.linear().c2, f.linear().c0);
    (d, v, v.cross(d))
}

// ---------------------------------------------------------------
// The plant
// ---------------------------------------------------------------

/// `d` degrees in radians, at the scene's scalar.
pub fn deg<S: Scalar>(d: f64) -> S {
    real::<S>(d) * S::pi() / real(180.0)
}

/// One named piece of the plant: render colour + body.
pub struct Piece<S: Scalar> {
    /// Export/manifest stem (`lily_<part>`).
    pub name: &'static str,
    /// Base RGB.
    pub color: [f64; 3],
    /// The body.
    pub body: Body<S>,
    /// The chordal deviation the piece is meshed at, where that is finer
    /// than the scene's own ([`SceneBody::finer`]).
    pub delta: Option<f64>,
    /// For a piece that is a boolean RESULT (the rootstock and the
    /// stem), the contact records its op returned, which its tier-3′
    /// gate consumes.
    pub contacts: Option<ContactRecords>,
}

impl<S: Scalar> Piece<S> {
    /// A piece no boolean made.
    fn plain(name: &'static str, color: [f64; 3], body: Body<S>) -> Self {
        Self {
            name,
            color,
            body,
            delta: None,
            contacts: None,
        }
    }

    /// A boolean's result.
    fn joined(name: &'static str, color: [f64; 3], result: BooleanBody<S>) -> Self {
        Self {
            name,
            color,
            contacts: Some(result.contacts().clone()),
            body: result.body.into_body(),
            delta: None,
        }
    }

    /// The same piece, meshed at `delta`.
    fn finer(self, delta: f64) -> Self {
        Self {
            delta: Some(delta),
            ..self
        }
    }
}

/// The BUD's globe radius, and the height above its centre at which the
/// globe is truncated, before [`BUD_STRETCH`] — much smaller than the
/// open flower's, because a bud is mostly taper.
const BUD_GLOBE: f64 = 0.125;
/// See [`BUD_GLOBE`].
pub const BUD_TOP: f64 = 0.113;
/// How far the bud's globe is stretched along each segment's axis: an
/// unopened bud is an ovoid, half as long again as it is wide.
pub const BUD_STRETCH: f64 = 1.5;

/// The main lantern's globe radius and the height above the globe
/// centre at which its neck truncates it. Named because
/// the SEPALS stand on this sphere and must stand on the same one the
/// lantern is revolved from — see [`sepals`].
pub const FLOWER_GLOBE: f64 = 0.44;
/// See [`FLOWER_GLOBE`].
pub const FLOWER_TOP: f64 = 0.40;

/// The ARCH tube's radius — and the flower's throat radius, because
/// they are one circle. The arch's terminal meridian circle and the
/// lantern's neck-cone rim are the same locus, and that identity is
/// what makes the flower/arch weld a shared-circle contact; one
/// number is how the scene says so.
pub const ARCH_R: f64 = 0.052;

/// The flower's NECK cone, as its half-angle from the flower axis.
/// With the two radii the neck spans already fixed — the shoulder's
/// `sqrt(FLOWER_GLOBE² − FLOWER_TOP²)` and the throat's [`ARCH_R`] —
/// this one angle fixes the whole neck.
///
/// **Why an authored angle rather than the globe's own TANGENT cone**,
/// which is the derivation that suggests itself (α = atan(top/r_top)
/// = 65.38°, apex at the truncation plane's pole in the sphere, a G1
/// shoulder). Two reasons, and the first is a live refusal: the
/// authoring algebra will not take a leg that departs along its
/// predecessor's tangent when the departure is spelled in COORDINATES
/// — `PathError::JunctionTurnWithinTolerance`, one recourse named, the structural
/// `.tangent()` verb (pinned by
/// `review_probes::the_globes_tangent_cone_neck_is_refused_by_the_junction_gate`).
/// The second is the shape: 70° sits INSIDE the tangent cone, so the
/// shoulder is a real convex crease where the globe meets its neck,
/// which is what a nodding *Calochortus* has and a G1 blend would
/// erase.
pub const FLOWER_NECK_HALF_ANGLE: f64 = 70.0 * PI / 180.0;

/// The rolling ball's radius along the lantern's MOUTH, the circle
/// where the sphere zone meets the conical pucker (wall 6's request).
/// The crease there is shallow and CONCAVE: the pucker turns 9.37°
/// off the globe's tangent, outward, so a ball rolled along it adds
/// material, and its band spans only about `0.164·r` of meridian. At
/// r = 0.25 that is 3.3 cm, the tangency circles at carrier radii
/// 0.2647 (on the globe) and 0.2400 (on the pucker) either side of the
/// 0.2534 mouth, wide enough to read at the render's scale. Measured
/// on the scene's own lantern, the roll builds tier-3 valid from
/// r = 0.005 to r = 0.6 and refuses `SpineIrregular` at r = 1.0, where
/// the ball's spine would turn inside out. See [`roll_the_mouth`].
pub const FLOWER_MOUTH_ROLL: f64 = 0.25;

const GREEN_STEM: [f64; 3] = [0.36, 0.52, 0.30];
const GREEN_LEAF: [f64; 3] = [0.44, 0.62, 0.34];
/// *C. pulchellus* is the YELLOW fairy lantern — clear lemon, where
/// *albus* is white.
const YELLOW_TEPAL: [f64; 3] = [0.95, 0.84, 0.32];
/// The sepals are greener than the petals and stay so: on a live
/// pulchellus they read as the yellow-green sheath the globe hangs in.
const GREEN_SEPAL: [f64; 3] = [0.72, 0.76, 0.36];
/// The rootstock is underground and reads as such: a dull, papery
/// brown, foot and corm alike, because they are one body.
const BROWN_ROOTSTOCK: [f64; 3] = [0.55, 0.44, 0.30];

/// The chordal deviation of the round pieces, whose walls are analytic
/// and are sized to it exactly. The lofted blades take the scene's own:
/// a fitted skin's bound asks for a finer mesh than the deviation does.
const ROUND_DELTA: f64 = 2e-3;
/// The short leaves' deviation. A leaf is 22 mm thick between its two
/// faces, so the 2 mm that a stem's wall takes would cost it a twentieth
/// of its volume.
const THIN_DELTA: f64 = 5e-4;

/// Builds the whole plant: the rootstock, the stem and its branching
/// pedicel, the lantern, the bud's three pre-tepals, three basal leaves
/// and three sepals — thirteen bodies, every one closed.
///
/// The lantern's axis IS the walk's last tangent, so the flower hangs
/// along the stem's own direction rather than along a hand-chosen
/// vector.
pub fn plant<S: Scalar>(tol: Tol) -> Vec<Piece<S>> {
    let StemTubes {
        lower,
        arch,
        pedicel,
        at_flower,
        at_bud,
    } = stem_tubes::<S>(tol);
    // The two tubes meet on one disc, where the stem steps from the lower
    // tube's radius to the arch's.
    let stem = glued("the stem (its two arcs)", &lower.body, &arch.body, tol);

    // The sepal plan: a narrow strap at the neck easing to a lance,
    // then tapering hard to a near-point. The roll is gentle and only
    // lightly eased — a sepal curls, it does not corkscrew.
    let sepal_plan = Plan {
        base: Lance {
            width: 0.105,
            ridge: 0.014,
            keel: 0.008,
        },
        belly: Lance {
            width: 0.265,
            ridge: 0.017,
            keel: 0.008,
        },
        belly_at: 0.30,
        tip: Lance {
            width: 0.036,
            ridge: 0.006,
            keel: 0.004,
        },
        roll0: 0.0,
        twist: 75.0,
        twist_ease: 1.3,
    };
    // The globe's own centre, derived from the numbers the lantern is
    // built with rather than copied: the NECK's drop plus
    // `FLOWER_TOP`, along the flower axis from the attachment point.
    // The sepals then stand on the sphere the lantern actually has.
    let (globe, top): (S, S) = (real(FLOWER_GLOBE), real(FLOWER_TOP));
    let flower_globe_depth =
        neck_drop(globe, top, real(ARCH_R), real(FLOWER_NECK_HALF_ANGLE)) + top;
    // The BUD: a much smaller globe and a much skinnier, longer pucker
    // than the open lantern's, since an unopened Calochortus is mostly
    // taper.
    let bud_bodies = bud(
        at_bud.p - at_bud.t * real(0.06),
        at_bud.t,
        BUD_GLOBE,
        BUD_STRETCH,
        BUD_TOP,
        0.095,
        0.014,
        0.22,
        deg(5.0),
        deg(90.0),
        deg(156.0),
        tol,
    );

    // The sepals' polar angle must CLEAR `acos(FLOWER_TOP /
    // FLOWER_GLOBE)`, the angle at which the sphere is truncated by
    // the neck's shoulder circle: nearer the pole than that the sphere
    // is not part of the body, so a sepal standing there would be
    // tangent to a surface that is not there. The margin below is the
    // clearance, and it puts them on the shoulder of the globe.
    let sepal_bodies = sepals(
        at_flower.p + at_flower.t * flower_globe_depth,
        at_flower.t,
        FLOWER_GLOBE,
        (top / globe).acos() + deg(4.0),
        deg(180.0),
        1.05,
        0.40,
        sepal_plan,
        tol,
    );
    // The two short leaves: one authored, one its mirror image across
    // the stem.
    let leaf_b: Body<S> = LEAF_B.build(tol);
    let leaf_c = finished("lily_leaf_b", leaf_b.clone(), tol)
        .moved_by(&Isometry::Improper(across_the_stem(tol)), tol)
        .expect("the short leaf mirrors across the stem")
        .into_body();
    // The flower sits ON the arch's last station, throat circle to tube
    // rim, and the neck cone is cut at the arch's own radius — so the
    // cone and the tube meet along ONE shared circle rather than
    // crossing (see [`weld_circle`]).
    let lantern = lantern(
        at_flower.p,
        at_flower.t,
        FLOWER_GLOBE,
        FLOWER_TOP,
        0.36,
        0.09,
        0.16,
        (ARCH_R, FLOWER_NECK_HALF_ANGLE),
        FLOWER_MOUTH_ROLL,
        tol,
    );

    let mut pieces = vec![
        Piece::joined("lily_rootstock", BROWN_ROOTSTOCK, rootstock(tol)).finer(ROUND_DELTA),
        Piece::joined("lily_stem", GREEN_STEM, stem).finer(ROUND_DELTA),
        Piece::plain("lily_pedicel", GREEN_STEM, pedicel.body.into_body()).finer(ROUND_DELTA),
        Piece::plain("lily_lantern", YELLOW_TEPAL, lantern).finer(ROUND_DELTA),
        Piece::plain("lily_leaf_a", GREEN_LEAF, leaf_a(leaf_a_plan(), tol)),
        Piece::plain("lily_leaf_b", GREEN_LEAF, leaf_b).finer(THIN_DELTA),
        Piece::plain("lily_leaf_c", GREEN_LEAF, leaf_c).finer(THIN_DELTA),
    ];
    // Each three named in order round its own axis, so the manifest and
    // the export stems stay stable.
    let buds = ["lily_bud_a", "lily_bud_b", "lily_bud_c"];
    let sepals = ["lily_sepal_a", "lily_sepal_b", "lily_sepal_c"];
    for (name, body) in buds.into_iter().zip(bud_bodies) {
        pieces.push(Piece::plain(name, GREEN_SEPAL, body).finer(ROUND_DELTA));
    }
    for (name, body) in sepals.into_iter().zip(sepal_bodies) {
        pieces.push(Piece::plain(name, GREEN_SEPAL, body));
    }
    pieces
}

/// The lower stem's arc, the walk's first leg: from the origin heading
/// up, 22 degrees on a 5 m ring, which reads as "leaning".
fn lower_stem<S: Scalar>() -> (ArcSpec<S>, Turtle<S>) {
    Turtle {
        p: Point3::origin(),
        t: Vec3::unit_z(),
    }
    .arc(STEM_RING, 22.0)
}

/// The lower stem's ring.
const STEM_RING: f64 = 5.0;

/// The tour stop.
pub fn stops(tol: Tol) -> Vec<TourStop> {
    let pieces = plant::<f64>(tol);
    let note = format!(
        "{} closed solids. The ROOTSTOCK is a sphere-zone corm UNIONED with \
         the foot threaded through its bore, on their one cylindrical \
         contact. The STEM is two torus-segment tubes said in WORLD \
         coordinates (centre/axis/u_ref/radii stored exactly as given), \
         unioned on the disc they meet in; a third tube is the pedicel. \
         The lantern is a sphere zone with a conical mouth and a NECK cone \
         cut at the arch tube's own radius — its rim IS that tube's \
         terminal meridian circle, so flower and stem meet on one shared \
         circle. The bud is a PARTIAL revolve of that same meridian, its \
         belly stretched into an ovoid, and two copies turned round the \
         bud's axis. The two short leaves are one \
         lanceolate section — two arcs meeting at the margins — SWEPT along \
         a circular arc, and its mirror image. The long leaf and the three \
         sepals are LOFTED on the same section, because they taper AND \
         roll: the long leaf's sheath curls down out of the middle of the \
         stem, then the blade runs narrow to wide to small, turning 160 \
         degrees about its own spine on the way, eased toward the tip. The \
         sepals stand TANGENT to the globe: the stand-off is the section's \
         own keel, and no point of any sepal's section rims is inside the \
         sphere. The lofted blades are fitted skins; everything else is \
         torus, sphere, spheroid, cylinder, cone and plane exactly, \
         parameters included.",
        pieces.len()
    );
    vec![TourStop {
        name: "lily",
        caption: "fairy lantern (Calochortus pulchellus)".to_string(),
        montage: true,
        story: "a nodding yellow fairy lantern — a brown rootstock (the \
                corm unioned with the stem's foot through its socket), \
                arching stem, a closed globular lantern with three spreading sepals tangent to the \
                globe, an ovoid bud of three nested pre-tepals on a tripod of axes, \
                one long tapering twisted basal leaf and two shorter \
                untapered ones, a pair mirrored across the stem; torus/sphere/spheroid/cylinder/cone/plane exact to the stored \
                parameter, the tapering blades skinned",
        ops: "revolve(Full) bored corm + extrude three-arc foot -> union (the \
              rootstock); Turtle-walked G1 arc chain -> tube_along_arc(world centre/axis/ \
              u_ref/radii, windowed) tubes -> union (the stem); revolve(Full) sphere-zone \
              lantern; revolve(Partial) on a tilted axis -> moved_by thirds of a turn for \
              the bud; path_sweep(lanceolate arc section, one turn) \
              for one short leaf -> moved_by its reflection across the stem \
              for the other; loft_body(tapering lanceolate \
              sections on rolled placements) for the long leaf and for one sepal -> \
              moved_by thirds of a turn",
        delta: 5e-3,
        note: Some(note),
        view: View {
            elev: 12.0,
            azim: -78.0,
            up: 'z',
        },
        bodies: pieces
            .into_iter()
            .map(|p| {
                let sb = match p.contacts {
                    Some(contacts) => SceneBody::seamed(p.name, p.color, p.body, contacts),
                    None => SceneBody::plain(p.name, p.color, p.body),
                };
                match p.delta {
                    Some(delta) => sb.finer(delta),
                    None => sb,
                }
            })
            .collect(),
    }]
}

// ---------------------------------------------------------------
// The weld circle
// ---------------------------------------------------------------

/// One circle in space: centre, radius, unit normal — the only shape
/// the flower/arch junction is allowed to be.
#[derive(Clone, Copy, Debug)]
pub struct Circle {
    pub c: Point3<f64>,
    pub r: f64,
    pub n: Vec3<f64>,
}

/// Every station circle of radius `rho` that `body`'s conical faces
/// carry — two per cone, one on each nappe.
///
/// Closed form off the stored `(apex, axis, slope)`: the
/// generator reaches radius `rho` at slant `v = rho / sin α`, whose
/// axial offset is `v·cos α = rho / tan α`, `tan α` the slope. Nothing is
/// sampled and nothing is fitted; a cone's radius-`rho` locus IS a circle.
fn cone_station_circles<S: Scalar>(
    body: &Body<S>,
    rho: f64,
) -> Vec<(pncad::topo::FaceKey, Circle)> {
    let mut out = Vec::new();
    for (k, _) in body.faces() {
        let Ok(&pncad::geom::Surface::Cone(cone)) = body.face_surface(k) else {
            continue;
        };
        let (apex, axis) = (cone.apex(), cone.axis());
        // Read back at `f64` once, where the narration starts.
        let a = apex.map(S::f);
        let d = axis.map(S::f);
        let off = rho / cone.slope().get().f();
        for s in [1.0, -1.0] {
            out.push((
                k,
                Circle {
                    c: a + d * (s * off),
                    r: rho,
                    n: d,
                },
            ));
        }
    }
    out
}

/// A stored torus carrier, reduced to the four numbers a meridian
/// circle is built from.
#[derive(Clone, Copy, Debug)]
struct TorusCarrier {
    centre: Point3<f64>,
    axis: Vec3<f64>,
    big_r: f64,
    small_r: f64,
}

/// The single torus carrier a tube stores: the first torus face's,
/// which is every torus face's by `review_probes::torus`.
fn torus_carrier<S: Scalar>(tube: &Tube<S>) -> TorusCarrier {
    for (fk, _) in tube.body.faces() {
        if let Ok(&pncad::geom::Surface::Torus { frame, ring, .. }) = tube.body.face_surface(fk) {
            let (center, axis) = (frame.origin(), frame.axis());
            return TorusCarrier {
                centre: center.map(S::f),
                axis: axis.map(S::f),
                big_r: ring.major_radius().f(),
                small_r: ring.minor_radius().f(),
            };
        }
    }
    panic!("a tube stores a torus wall")
}

/// How far `circle` is from BEING a meridian circle of `torus`, as
/// the three residuals that say it is one: the centre's distance off
/// the spine circle, the radius mismatch, and the sine of the angle
/// between the circle's normal and the spine tangent under it.
///
/// A torus's meridian circle at azimuth `u` is
/// `(centre + radial(u)·R, r, tangential(u))`, so membership needs no
/// azimuth to be chosen: the azimuth is READ OFF the candidate centre
/// and the three residuals are what remains.
fn meridian_residuals(circle: Circle, torus: TorusCarrier) -> (f64, f64, f64) {
    let ta = torus.axis;
    let w = circle.c - torus.centre;
    let h = w.dot(ta);
    let radial = w.reject_from(ta);
    let rad_len = radial.norm();
    // Distance from the spine circle: the meridian plane's own polar
    // coordinates, (in-plane radius − R, out-of-plane height).
    let off_spine = ((rad_len - torus.big_r).powi(2) + h * h).sqrt();
    let tangential = ta.cross(radial).normalize();
    (
        off_spine,
        (circle.r - torus.small_r).abs(),
        circle.n.cross(tangential).norm(),
    )
}

/// **The weld circle, computed twice from stored carriers and
/// asserted equal.** This is the CONTENT of the flower/arch junction,
/// so it is a pin and not a sentence. `arch` is the arch's own tube
/// ([`stem_tubes`]), which the stem is unioned from.
///
/// A torus's meridian circle at a station lies in the plane
/// perpendicular to the spine tangent there, and the lantern's axis
/// IS that tangent (`review_probes::
/// lantern_axes_are_the_stored_stem_tangents`) — so a cone coaxial
/// with it, cut at the tube's minor radius, meets that meridian
/// circle exactly. The two carriers are then analytically identical
/// along one circle, and the pair's contact is that circle rather
/// than a transverse SSI curve nobody has a closed form for.
///
/// Stated as a MEASUREMENT, not a search. The lantern's cones offer
/// FOUR station circles at the tube's minor radius — two conical
/// WALLS, each one face offering both nappes; the best of them must
/// satisfy the torus's
/// meridian membership, the nearest DISTINCT one must miss by a
/// distance no tolerance could confuse with zero, and the winner must
/// sit on the tube's END — the frame `sweep::revolved_caps` reports —
/// rather than somewhere along it.
///
/// **Two of the three residuals are checks; the third is
/// bookkeeping.** The RADIUS residual cannot fail for any body:
/// [`cone_station_circles`] builds every candidate with `r` set to
/// the torus's own `minor_radius`, so its vanishing is definitional
/// and is carried only so the triple reads as one circle-equality.
/// The off-spine and normal residuals are the checks, and their
/// 1e-12 windows are what binds.
///
/// Returns the neck cone's face key, the circle, its residuals and
/// the nearest distinct station circle's score, for narration and for
/// the probes that need to talk about the PUCKER.
pub fn weld_circle<S: Scalar>(
    lantern: &Body<S>,
    arch: &Tube<S>,
) -> (pncad::topo::FaceKey, Circle, (f64, f64, f64), f64) {
    let torus = torus_carrier(arch);
    let candidates = cone_station_circles(lantern, torus.small_r);
    assert!(
        candidates.len() == 4,
        "the lantern carries two cones — a neck and a pucker — each one \
         face, so four station circles at the tube's minor radius; got {}",
        candidates.len()
    );
    let score = |c: &Circle| {
        let (a, b, d) = meridian_residuals(*c, torus);
        a + b + d
    };
    let mut ranked = candidates;
    ranked.sort_by(|a, b| score(&a.1).total_cmp(&score(&b.1)));
    let (neck_face, best) = ranked[0];
    let res = meridian_residuals(best, torus);
    // The tube's END, not a station part-way along it: one of the two
    // joint frames the revolve recorded passes through this centre
    // with this normal.
    let on_end = [arch.caps.start, arch.caps.end].into_iter().any(|pose| {
        let o = pose.origin.map(S::f);
        let n = pose.axis.map(S::f);
        (best.c - o).norm() < 1e-12 && best.n.cross(n).norm() < 1e-12
    });
    assert!(
        res.0 < 1e-12 && res.1 == 0.0 && res.2 < 1e-12,
        "the flower's neck circle is not the arch's meridian circle: off-spine \
         {:e}, radius {:e}, normal {:e}",
        res.0,
        res.1,
        res.2
    );
    assert!(
        on_end,
        "the weld circle is a meridian circle of the arch's torus but not the \
         one at its END station — the flower is threaded on the tube, not \
         welded to its rim"
    );
    // The miss that matters is the nearest DISTINCT station circle —
    // the neck's other nappe, or either of the pucker's.
    let runner_up = ranked
        .iter()
        .filter(|(_, c)| (c.c - best.c).norm() > 1e-9)
        .map(|(_, c)| score(c))
        .fold(f64::INFINITY, f64::min);
    assert!(
        runner_up > 1e-3,
        "a second, distinct station circle coincides to {runner_up:e} too — the \
         match above is not the neck cone's alone"
    );
    (neck_face, best, res, runner_up)
}

// ---------------------------------------------------------------
// The wall probes
// ---------------------------------------------------------------

/// A full sphere of radius `r` about `c` (in the world xz-plane at
/// y = 0), as a revolve of a half-disc whose diameter lies on the
/// axis — the shape a tepal seam would be carved with.
pub fn ball<S: Scalar>(c: Point3<f64>, r: f64, tol: Tol) -> Body<S> {
    // The xy plane turned a quarter turn about x̂: sketch `v` up ẑ.
    let plane = SketchPlane::from_frame(RigidMotion::turned(
        c.map(real::<S>),
        UnitVec3::exact_x(),
        Turns::quarters(1),
    ));
    let lp = start(p2(0.0, -r))
        .arc_to(
            Center {
                c: p2(0.0, 0.0),
                winding: ArcSweep::Ccw,
                p: p2(0.0, r),
            },
            tol,
        )
        .expect("ball meridian rides its centre")
        .line_to(Start, tol)
        .expect("ball axis seam")
        .into();
    revolve(
        &validated(plane, vec![lp], tol).expect("lily profile validates"),
        sketch_axis(),
        Revolution::Full,
        tol,
    )
    .expect("probe ball revolves")
    .body
    .into_body()
}

/// Prints one probe line, asserting that the wall is still standing —
/// and that it is still THE SAME wall.
///
/// `pinned` names the exact refusal this probe claims: the variant and,
/// where the payload carries the geometric content of the claim, its
/// fields. Three outcomes, three meanings (the `skinned::narration`
/// shape):
///
/// - the pinned refusal → narrate it;
/// - a DIFFERENT refusal → panic. Err-ness alone is not the claim: a
///   probe that only pinned "some error" would stay green while the
///   frontier moved underneath it;
/// - success → panic with instructions, the [`crate::walls::wall`]
///   retire-on-closure contract.
fn wall<T, E: core::fmt::Debug>(
    n: u32,
    what: &str,
    outcome: Result<T, E>,
    pinned: impl FnOnce(&E) -> bool,
    retire: &str,
) {
    crate::walls::wall("lily", n, what, outcome, pinned, retire);
}

/// The lantern carved with its three tepal seams: wall 7's ball, and
/// the same ball turned a third and two thirds of a turn about the
/// lantern's axis through its zone sphere's centre, subtracted in turn.
/// Each seam's section is a circle tilted against the zone's chart.
pub fn seamed_lantern(lantern: Body<f64>, tol: Tol) -> Result<AtRestBody<f64>, BooleanError> {
    let (zc, axis) = lantern
        .faces()
        .find_map(|(fk, _)| match lantern.face_surface(fk) {
            Ok(&pncad::topo::Surface::Sphere { frame, .. }) => {
                let (center, axis) = (frame.origin(), frame.axis());
                Some((center, axis))
            }
            _ => None,
        })
        .expect("the lantern's zone sphere");
    let mut body = finished("lily_lantern", lantern, tol);
    for k in 0..3 {
        let turn = Affine3::rotation_about_axis(zc, axis, f64::from(k) * 2.0 * PI / 3.0);
        let ball = ball::<f64>(
            turn.transform_point(WALL7_BALL_CENTER),
            WALL7_BALL_RADIUS,
            tol,
        );
        body = pncad::topo::subtract(&body, &finished("a tepal seam's ball", ball, tol), tol)?
            .body()
            .expect("the carve leaves the lantern")
            .body
            .clone();
    }
    Ok(body)
}

/// Wall 8's union volume as certified at ε 1e-9 (centre, pad), m³.
const WALL8_VOLUME: (f64, f64) = (0.085_649_0, 1.7e-6);

/// **Wall 8 where its union builds**, the tour's own scalar at every ε:
/// the stem and the long leaf unioned as authored, meshed
/// closed and wound, and the union's volume read against its mesh. The
/// mesh is the independent reading:
/// its enclosed volume comes from triangles each certified within δ of
/// the surface, with no quadrature in it, so it misses the body's by at
/// most `δ ·` area ([`pncad::mesh::validate::check_volume`]). The
/// operands alone hold 0.049438 (stem) and 0.036485 (leaf), so the two
/// overlap by about 2.7e-4.
///
/// At every ε the volume's enclosure is held to the certificate read at
/// 1e-9 ([`WALL8_VOLUME`]).
///
/// # Panics
///
/// Where the union refuses, comes back empty, does not mesh closed and
/// wound, or its volume misses its mesh's by more than the chordal
/// deficit allows, or misses the 1e-9 certificate.
fn wall8_measures(what: &str, tol: Tol) {
    const DELTA: f64 = 3e-4;
    let pieces = plant::<f64>(tol);
    let operand = |name: &str| {
        let body = pieces
            .iter()
            .find(|p| p.name == name)
            .expect("named lily piece")
            .body
            .clone();
        finished(name, body, tol)
    };
    let (stem, leaf) = (operand("lily_stem"), operand("lily_leaf_a"));
    let rederive = "re-derive this probe, and file its new stop with SPLICE";
    let joined = match try_union(&stem, &leaf, tol) {
        Ok(pncad::topo::BooleanResult::Body(b)) => b.body,
        Ok(pncad::topo::BooleanResult::Empty) => {
            panic!(
                "wall 8 ({what}) came back EMPTY at ε {:e} — {}",
                tol.eps(),
                rederive
            )
        }
        Err(e) => panic!(
            "wall 8 ({what}) built at ε {:e} when last measured, and refuses again \
             ({e:?}) — {}",
            tol.eps(),
            rederive
        ),
    };
    let mesh = pncad::mesh::tessellate(&joined, DELTA, tol).unwrap_or_else(|e| {
        panic!("wall 8 ({what}): the union does not mesh at δ {DELTA:e}: {e:?}")
    });
    pncad::mesh::validate::check_mesh(&mesh)
        .unwrap_or_else(|e| panic!("wall 8 ({what}): the union's mesh is not closed: {e:?}"));
    pncad::mesh::validate::check_winding(&mesh).unwrap_or_else(|e| {
        panic!("wall 8 ({what}): the union's mesh has an unresolved triangle: {e:?}")
    });
    let props = pncad::topo::mass_properties(&joined, tol, crate::printed())
        .unwrap_or_else(|e| panic!("wall 8 ({what}): the union's volume refuses {e:?}"));
    let (volume, area) = (props.enclosure.volume, props.enclosure.surface_area);
    pncad::mesh::validate::check_volume(&mesh, volume, area, DELTA)
        .unwrap_or_else(|e| panic!("wall 8 ({what}): the union's volume misses its mesh's: {e:?}"));
    let pad = props.enclosure.volume_pad;
    let (centre, held) = WALL8_VOLUME;
    // The agreement below eases as the bracket widens, so its width is held
    // to the certificate's own.
    assert!(
        pad <= 2.0 * held,
        "wall 8 ({what}): the volume is held to ± {pad:.1e} m³ at ε {:e}, past twice the \
         1e-9 certificate's {held:.1e}",
        tol.eps()
    );
    assert!(
        (volume - centre).abs() <= pad + held,
        "wall 8 ({what}): the volume {volume:.7} ± {pad:.1e} m³ at ε {:e} misses the \
         1e-9 certificate {centre} ± {held:.1e}",
        tol.eps()
    );
    println!(
        "   wall 8 — RETIRED at ε {:e}: {what}: the union builds, volume {volume:.7} ± \
         {pad:.1e} m³, its mesh at δ {DELTA:e} {:.7}",
        tol.eps(),
        pncad::mesh::validate::signed_volume(&mesh)
    );
}

/// The lily's frontier, run live: the shapes the plant wanted past what
/// it ships. Each is attempted for real, and either pinned by its own
/// typed refusal or, once it builds, held to what it built.
pub fn wall_probes<S: Scalar>(tol: Tol) {
    println!("\n-- the lily's walls: what a plant asks for that the kernel will not say --");
    let pieces = plant::<S>(tol);
    let by = |name: &str| -> &Body<S> {
        &pieces
            .iter()
            .find(|p| p.name == name)
            .expect("named lily piece")
            .body
    };
    // The pieces the walls below hand to the boolean doors, finished
    // once.
    let operand = |name: &str| finished(name, by(name).clone(), tol);
    let (stem, lant) = (&operand("lily_stem"), &operand("lily_lantern"));
    let leaf_a = &operand("lily_leaf_a");

    // The junction wall 2 asks about, measured before it is asked for:
    // the flower's neck circle and the arch's terminal meridian circle
    // are ONE circle, in closed form off both stored carriers.
    let (_, weld, res, runner_up) = weld_circle(lant, &stem_tubes(tol).arch);
    println!(
        "   the weld circle — centre ({:.6}, {:.6}, {:.6}), r = {:.3}, normal \
         ({:.6}, {:.6}, {:.6}): the arch's terminal meridian circle and the \
         lantern's neck-cone rim, off-spine {:.3e} / radius {:.3e} / normal \
         {:.3e}; nearest DISTINCT station circle — the neck cone's own \
         other nappe — misses by {:.3e}",
        weld.c.x,
        weld.c.y,
        weld.c.z,
        weld.r,
        weld.n.x,
        weld.n.y,
        weld.n.z,
        res.0,
        res.1,
        res.2,
        runner_up
    );

    // Wall 2 — RETIRED, kept live. The flower grows out of the stem: the
    //    neck cone's rim and the arch tube's terminal meridian circle are
    //    one circle, asserted above, and the throat disk lies on the
    //    arch's end cap. The scene ships the flower as its own piece,
    //    which has its own colour.
    let welded = pncad::topo::union(lant, stem, tol).expect("the lantern welds onto the stem");
    assert_eq!(
        welded.body().map(|b| b.body.shells().count()),
        Some(1),
        "the welded flower is one shell"
    );
    println!("   wall 2 — RETIRED: the lantern welds onto the stem");

    // Wall 3 — RETIRED, kept live. The lily's leaves leave their own
    //    plane by a sweep along an arching spine; the cheap way to ask is
    //    an extrusion that leans off the sketch normal, and it builds. A
    //    leaf is two arcs, whose leaning walls are elliptic cylinders, and
    //    its volume is its face by the distance between its end planes. The
    //    scene still ships the swept blade, which arches.
    let leafp = {
        let plane = SketchPlane::from_frame(RigidMotion::axes_xy(p3(0.0, 0.0, 0.0)));
        let lp = start(p2(0.0, 0.0))
            .arc_to(
                Via {
                    q: p2(0.5, 0.12),
                    p: p2(1.0, 0.0),
                },
                tol,
            )
            .expect("probe leaf outer arc")
            .arc_to(
                Via {
                    q: p2(0.5, 0.02),
                    p: Start,
                },
                tol,
            )
            .expect("probe leaf inner arc")
            .into();
        validated(plane, vec![lp], tol).expect("lily profile validates")
    };
    let tilted = extrude(&leafp, Extrusion::Vector(v3::<S>(0.0, 0.3, 0.04)), tol)
        .expect("a leaf tilts out of its own plane in one step");
    let tilted = finished("lily_tilted_leaf", tilted.body.into_body(), tol);
    let props = pncad::topo::mass_properties(&tilted, tol, crate::printed())
        .expect("the tilted leaf's props");
    // Each arc's cap over the unit chord, from its rise `h`: the leaf is
    // the outer one less the inner.
    let cap = |h: f64| {
        let (radius, half) = ((0.25 + h * h) / (2.0 * h), 2.0 * (2.0 * h).atan());
        radius * radius * (half - half.sin() * half.cos())
    };
    let (volume, want) = (props.enclosure.volume.f(), 0.04 * (cap(0.12) - cap(0.02)));
    assert!(
        (volume - want).abs() <= 1e-12 + props.enclosure.volume_pad,
        "the tilted leaf holds its face by its height: {volume} against {want}"
    );
    println!("   wall 3 — RETIRED: a leaf tilts out of its own plane, volume {volume:.7} m³");

    // Wall 5 — RETIRED, kept live. A leaf mirrored across the plant's
    //    plane is a body at rest. The scene mirrors its short swept leaf
    //    across the stem ([`across_the_stem`]); this keeps the lofted
    //    leaf's mirror live beside it.
    let across = pncad::topo::Reflection::across(p3(0.0, 0.0, 0.0), v3(0.0, 1.0, 0.0), tol)
        .expect("the plant's plane has a normal");
    let mirrored = pncad::topo::mirror_body(leaf_a, &across, tol)
        .expect("a leaf mirrors across the plant's plane");
    finished("lily_leaf_a mirrored", mirrored, tol);
    println!("   wall 5 — RETIRED: a leaf mirrored across the plant's plane builds at rest");

    // Wall 6 — RETIRED, kept live. The lantern the scene ships has its
    //    mouth rolled ([`roll_the_mouth`], r = [`FLOWER_MOUTH_ROLL`]):
    //    one torus face, coaxial with the flower.
    let bands = lant
        .faces()
        .filter(|(fk, _)| lant.face_surface(*fk).map(|g| g.kind()) == Ok(SurfaceKind::Torus))
        .count();
    assert_eq!(bands, 1, "the lantern's rolled mouth is one torus band");
    println!(
        "   wall 6 — RETIRED: the lantern's mouth is rolled at r = {FLOWER_MOUTH_ROLL} in \
         the scene, one torus band, at rest"
    );

    // Wall 7 — RETIRED, kept live. The lantern carved with its three
    //    tepal seams draws. Carving a seam is a sphere-on-sphere subtract,
    //    and the ball meets the spherical zone and clears the conical
    //    pucker's exact frustum (measured in this module's
    //    `verbs_gate_r1_probes`). The three seams are the same ball turned
    //    a third of a turn about the lantern's axis ([`seamed_lantern`]);
    //    the seam a third of a turn round misses the zone's seam meridian,
    //    so its section is a ring of the zone's one face, and the chart
    //    lane meshes that face's outer loop less the ring. The scene's
    //    lanterns do not carry the seams yet
    //    (`work/tesslane/the-lily-lanterns-can-take-their-three-tepal-seams.md`).
    //    One carve runs at the walls' own scalar, so its decisions record
    //    under the probe scalar like every other wall's; the mesher is an
    //    f64 door, so what it draws is the f64 carve, as a user's would be.
    pncad::topo::subtract(
        lant,
        &finished(
            "the wall-7 ball",
            ball::<S>(WALL7_BALL_CENTER, WALL7_BALL_RADIUS, tol),
            tol,
        ),
        tol,
    )
    .unwrap_or_else(|e| panic!("wall 7's carve builds, got {e:?}"));
    let lantern = plant::<f64>(tol)
        .into_iter()
        .find(|p| p.name == "lily_lantern")
        .expect("named lily piece")
        .body;
    let seamed = seamed_lantern(lantern, tol)
        .unwrap_or_else(|e| panic!("the lantern's three tepal seams carve, got {e:?}"));
    let drawn = pncad::mesh::tessellate(&seamed, 2e-3, tol).unwrap_or_else(|e| {
        panic!(
            "the lantern carved with its three tepal seams refuses {e:?} — wall 7 was \
             retired when the chart lane read a ringed sphere face; re-derive it \
             before trusting it"
        )
    });
    println!(
        "   wall 7 — RETIRED: the lantern carved with its three tepal seams draws: {} \
         triangles",
        pncad::mesh::validate::triangle_count(&drawn)
    );
    // Wall 8 — RETIRED at `f64`, kept live. The leaf GROWS OUT OF the
    //    stem. The scene roots the long leaf in the middle of the lower
    //    stem: its lower cap's chord midpoint lies on the tube's axis, and
    //    its margins stand outside the tube either side, a clasping base
    //    (both pinned off the stored bodies by
    //    `review_probes::the_long_leaf_grows_from_the_middle_of_the_stem`).
    //    So the join is the two pieces as authored, unioned, with no
    //    placement of its own. The tube's wall crosses the lens's ridge and
    //    keel walls in one loop about the sheath's lower end, and its cap
    //    in two chords; the margin seams pass outside it.
    //
    //    The tour's own scalar builds it and [`wall8_measures`] holds what
    //    it built. A scalar with no march lane refuses it at the section
    //    of the tube's torus wall with the leaf's ridge wall.
    let wall8 = "grow the long leaf out of the stem (its NURBS walls through the \
                 lower stem's torus wall)";
    if <S as pncad::geom_core::Real>::NAME == <f64 as pncad::geom_core::Real>::NAME {
        wall8_measures(wall8, tol);
    } else {
        wall(
            8,
            wall8,
            crate::booleans::try_union(stem, leaf_a, tol),
            |e| {
                // Which of the leaf's two NURBS walls a face is: `Some(true)`
                // for the ridge wall, whose control points about the root
                // stand on the ridge side of the root's chord (`+v` of the
                // sheath's frame), `Some(false)` for the other, `None` off
                // both.
                let (root, (_, sheath_up, _), _, _) = leaf_a_spine(tol);
                let ridge_side = |f| match leaf_a.face_surface(f) {
                    Ok(pncad::topo::Surface::Nurbs(n)) => {
                        let lean: f64 = n
                            .control()
                            .iter()
                            .map(|c| Point3::new(c.x.f(), c.y.f(), c.z.f()))
                            .filter(|c| (*c - root).norm() < 0.1)
                            .map(|c| (c - root).dot(sheath_up))
                            .sum();
                        Some(lean > 0.0)
                    }
                    _ => None,
                };
                let scalar = <S as pncad::geom_core::Real>::NAME;
                // The lower stem's tube: the torus on its ring.
                let (lower, _) = lower_stem();
                let lower_tube = |f| match stem.face_surface(f) {
                    Ok(pncad::topo::Surface::Torus {
                        frame,
                        ring: torus_ring,
                        ..
                    }) => {
                        let major_radius = torus_ring.major_radius();
                        let center = frame.origin();
                        let c = Point3::new(center.x.f(), center.y.f(), center.z.f());
                        (c - lower.center).norm() < 1e-9
                            && (major_radius.f() - lower.ring).abs() < 1e-9
                    }
                    _ => false,
                };
                match e {
                    // PINNED, not wanted: a scalar handed no march lane (the
                    // K sweep's) reads the ridge wall's section one refusal
                    // short of the tour, and the refusal names that scalar.
                    // It waits on
                    // `work/sectarms/the-torus-spline-germ-section-has-no-march-lane-at-the-recording-scalar.md`.
                    BooleanError::GermSectionUnbuilt {
                        a_face,
                        a_kind: SurfaceKind::Torus,
                        b_face,
                        b_kind: SurfaceKind::Nurbs,
                        why:
                            SectionUnbuilt::Refused(pncad::geom_brep::SectionError::NoMarch {
                                scalar: unmarched,
                            }),
                    } => {
                        *unmarched == scalar
                            && lower_tube(*a_face)
                            && ridge_side(*b_face) == Some(true)
                    }
                    _ => false,
                }
            },
            "join the long leaf to the stem it grows from",
        );
    }

    // Wall 13 — RETIRED, kept live. A full revolve sweeps a planar wall
    //    whole, so the lantern's two axis-touching caps arrive as ONE face
    //    each and the merge door finds nothing to merge.
    {
        let mut before = Body::clone(lant);
        let outcome = before
            .merge_coplanar_faces(tol)
            .expect("the merge door reads the lantern");
        println!(
            "   wall 13 — RETIRED: the lantern's two axis-touching caps arrive \
             as one face each ({} merge group(s))",
            outcome.groups.len(),
        );
        assert_eq!(outcome.groups.len(), 0, "no cap arrives split");
    }

    println!(
        "   (wall 9 — a TAPERING SWEEP — is an ABSENCE rather than a refusal, so \
         it cannot be probed at runtime: a sweep takes ONE section, so there is \
         no argument in which a taper or a roll could be asked for. The long \
         leaf and the sepals are lofts for that reason, each with every station \
         placed by hand.)"
    );
}
