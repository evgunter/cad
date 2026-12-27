//! **Whether a body releases along a pull direction** ([`releases_along`]):
//! whether every line along the pull meets the material in one stretch,
//! which is when a mould in two parts opens along it
//! (`docs/DRAFT-DESIGN.md` DR6).
//!
//! # The question
//!
//! A line along the pull `p` that meets no edge enters the material where
//! the outward normal leans against `p` and leaves it where the normal
//! leans with `p` ([`mod@crate::lean`]), and does each once for every stretch.
//! So a body releases exactly when no two points that lean against `p` are
//! on one line, and exactly when no two that lean with it are. Upright
//! faces cast no shadow along `p` and pass. The answer is the same along
//! `−p`.
//!
//! **What is decided is a length**: how far one part of the body overhangs
//! another, measured square to the pull. Call a line *doubled* that enters
//! twice. The body releases, at the band, where every doubled line is
//! within ε of one that is not. It is no question of the angle that a face
//! leans by, which is [`crate::least_draft()`]'s.
//!
//! The lean sorts the faces and position decides: a level slot in a box
//! has no normal that the box lacks. A body where neither argument below
//! answers is [`Release::NotDecided`].
//!
//! # What proves it
//!
//! A face's **shadow** is where the lines along `p` meet it, in the plane
//! square to `p`. A doubled line enters twice, so it is in the shadows of
//! two faces that lean against `p`, or twice in one's. The faces that lean
//! one way are taken as *parted* or as *near upright*, and each kind bounds
//! how much of a disc of radius `ρ` it can double.
//!
//! **A parted face is on a surface that a line crosses that way at most
//! once**: a plane, or one side of a cylinder, a sphere or a cone, both
//! nappes together. The equation of each along a line is a quadratic, which
//! falls from above zero to below it at most once and climbs back at most
//! once. One side of a torus that stands nearly along `p` is such a surface
//! too ("A torus about the pull", below). So a line enters by any number of
//! faces on one side of one surface at most once, and a line doubled by
//! parted faces is in two shadows from different surfaces, or from the two
//! sides of one. Those two are read against each other four ways, and the
//! best one counts:
//!
//! - **by a strip.** Along a direction square to `p` the two shadows'
//!   ranges overlap by `d`, or one of them is `d` wide. What is in both is
//!   in a strip `d` wide, which covers no more than `2ρ·d` of the disc.
//! - **by a ring.** The two shadows' distances from one point overlap by
//!   `d`. What is in both is between two circles `d` apart about it. An arc
//!   of a circle inside the disc is the edge of a convex set there, so it
//!   is no longer than `2πρ`, and the ring covers no more than `2πρ·d`.
//! - **by a rim.** Let `K` be the convex hull of one shadow, and `K_d` what
//!   of it is farther than `d` in from its edge, which is convex too. Where
//!   no edge of the other shadow comes into `K_d` and some point of `K_d`
//!   is not in that shadow, none is, so what is in both is within `d` of
//!   the edge of `K`. The points of `K` one distance in from its edge are
//!   the edge of a convex set, so as for a ring this covers no more than
//!   `2πρ·d` of the disc. An edge is out of `K_d` where along some
//!   direction it goes no farther than `d` into the range of `K`, and an
//!   arc of a circle also where `K` goes no farther than `d` past it along
//!   each of the arc's own ways out ([`Scene::arcs_depth`]). So a boss parts
//!   from the step round it where its outline is convex and all of straight
//!   sides and arcs of circles. The other shadow's edges are its face's
//!   edges' shadows where the face leans one way only. One that leans the
//!   other way within ε too turns over no farther than that past them
//!   ([`past_edges`]), and that much is added to `d`. No other is read so.
//! - **by its sides.** What is in both is in narrow boxes along the sides of
//!   one shadow's outline ("By its sides", below). It is asked last, and
//!   needs neither shadow to be convex.
//!
//! **A near upright face** has a shadow no wider than its run `w` that way,
//! from above, and it covers no more than `2πρ·w` of the disc:
//!
//! 1. The face is on one nappe of a cone at most, so what leans against `p`
//!    on it is the graph of a convex function over the plane square to `p`,
//!    or of a concave one where the material is outside. Its steepest lines,
//!    seen along `p`, are the paths square to the function's levels, and by
//!    the measure of a run each is no longer in the shadow than `w`.
//! 2. The levels bound convex sets that grow outward, so those paths
//!    spread outward. Inside the disc a path taken on outward leaves
//!    through the edge of a convex set within the disc, which is no longer
//!    than `2πρ`.
//!
//! **A near upright torus counts twice**, its axis along `p` within ε over
//! its size. It is no convex surface. What leans against `p` is in two
//! parts, on either side of where the tube is square to `p`, and its levels
//! on each are circles about the axis. A path out from the axis crosses
//! both, and each is a steepest line of its own, no longer than `w`, so the
//! two shadows cover no more than `4πρ·w`. One that stands farther off `p`
//! is only ever parted.
//!
//! **They add up as areas.** Every line of a disc of doubled lines is
//! doubled by two parted faces or enters by a near upright one, so the
//! bounds together cover it:
//! `πρ² ≤ Σ 2ρ·dₛ + Σ 2πρ·dᵣ + Σ 2πρ·w`, over the pairs parted by a strip,
//! those parted by a ring or a rim, and the faces near upright, a torus
//! twice. What a pair parted by its sides adds is below ("By its sides"). So
//! `ρ ≤ (2/π)·Σ dₛ + 2·Σ dᵣ + 2·Σ w`, and every doubled line is within that
//! of one that is not. The body releases where it is within ε. A line that
//! touches an edge or runs in a face is beside lines that do neither, and
//! those are what the areas count.
//!
//! Which kind a face is taken as is free, since each bound holds of it.
//! Every face within ε is taken as near upright, and where they are
//! together too much, only those that are a small share of ε each.
//!
//! Two shadows that none of the four parts are left undecided.
//! *Not yet* (`work/newverbs/a-body-releases-by-the-outline-of-its-shadows.md`):
//!
//! - neither is convex, and one of the two faces is no plane, or they are
//!   off one another by more than their sides bear ("By its sides", below);
//! - the edge between them is no side and no arc of a circle: an ellipse's or
//!   a spline's;
//! - one is of a round face that leans by more than ε beside the hollow side
//!   of an arc: the wall of a round hole pulled askew, and the face that the
//!   hole opens.
//!
//! Also undecided, whatever is beside it, is a face that leans by more than ε
//! on a torus that is not known to be entered once ("A torus about the pull",
//! below): one whose axis is about 17° off the pull or more, or less where
//! the hole is narrower than 0.63 of the tube's radius. The angle is then the
//! one whose tangent is `√((R/r − 1)/7)`, 6° for a hole of a twelfth of the
//! tube's radius and 3° for one of a fiftieth.
//!
//! # By its sides
//!
//! Let `A` and `B` be the shadows of two plane faces that lean one way. Each
//! is then the shadow of its face once over, and **its edge is the shadow
//! of the face's edges, every loop of them**. That is why it is asked of
//! planes alone: the edge of a round face's shadow may be where it turns
//! over, which is no edge of the face ([`Scene::sides`]).
//!
//! About each side `b` of `B` that is not out of `A` and well clear of its
//! edge stands a **box**: of a straight one the rectangle from `s` outside its
//! line to `D_b` inside it, run on past both ends, and of an arc the same piece
//! of a ring. `s` is a small length, one for all, and `D_b ≥ s`. Let `R` be all
//! the boxes together. Each of those sides is inside `R`, clear of its edge.
//!
//! 1. Every stretch of `A`'s edge is out of `B` or in a box, so none of it
//!    is in `B∖R`. Each connected part of `B∖R` is then in `A` or out of
//!    it, all of it.
//! 2. Every stretch of the four sides of every box is out of `B`, or in the
//!    inside of another box, or clear of `A`'s edge with a point of its own
//!    out of `A`.
//! 3. The edge of a part of `B∖R` is made of the boxes' sides and of the
//!    sides of `B` that have no box, for the others are inside `R`. A point of
//!    it on a side with no box is out of `A` and clear of `A`'s edge. One on a
//!    box's side is not outside `B`, and not in the inside of a box, or the
//!    part would reach into `R`. So by 2 it is out of `A` and clear of `A`'s
//!    edge too, and the part has points out of `A`. By 1 all of it is.
//!
//! **So what is in both `A` and `B` is in `R`.** Take a disc in both, of a
//! radius `ρ ≤ ε`. A straight box is in a strip, and covers no more of it than
//! `2ρ·(D_b + s)`: the strip is counted whole, so running a box on past its
//! ends costs nothing. An arc about the centre of a round box, of a radius
//! `r ≥ ρ`, meets the disc in one arc whose chord is no longer than `2ρ`, so
//! in no more than `2r·asin(ρ/r)`, which is `2ρ` and next to nothing more. An
//! arc of a smaller radius meets it in the edge of a convex set at most, so
//! in no more than `2πρ`. With `w_b` for the greatest of these over `πρ`, by
//! `ε` for `ρ`, the disc has no more in the box than `πρ·w_b·(D_b + s)`.
//!
//! **A disc meets few of them.** Any two boxes that it meets are within `2ρ`
//! of one another. So all those are among the boxes near any one of them, and
//!
//! `ρ ≤ max_k Σ w_b·(D_b + s)`, over the boxes `b` that are near the box `k`,
//! and an arc's pieces once.
//!
//! That is of a disc with `ρ ≤ ε`, and that is enough: a wider one that is
//! doubled has such a one in it, wider than any bound that is within `ε`.
//!
//! **Several pairs add up.** A doubled line is in both shadows of one of the
//! pairs, so it is in that pair's strip, ring, rim or boxes, and a disc of
//! them is covered by those of all the pairs together. Each covers no more
//! than its own term, whichever others are over the same place, so the sum
//! above over the pairs takes these terms as it takes a strip's and a
//! ring's.
//!
//! **Nothing asks whether two edges touch or cross.** Two outlines of a
//! step run along one line, and how far one is into the other reads as next
//! to nothing, on either side of nothing. That is a depth, and `D_b` is the
//! greatest depth read at `b`, and `s` more. A stretch is read as clear, and
//! as in the inside of a box, by an eighth of `s`, so two boxes whose sides
//! are on one line are not each in the inside of the other. `s` is a share
//! of what the pair may take, and where rounding or an enclosure is as wide
//! as that a larger one is tried. One too wide costs more and is never
//! wrong. A circle that leans is in the ring between its least and its
//! greatest distance from its middle, which is as much deeper.
//!
//! *Not yet:* a side is charged whole however little of it is come into, and
//! so are those within some ε of it. So a step that is off by more than about
//! half of ε at a corner is left undecided, and so is one round sides that
//! are themselves no longer than a few ε. No box is deeper than ε, though a
//! step off by up to twice that along one side holds no disc of ε.
//!
//! # A torus about the pull
//!
//! Let the tube's radius be `r`, its middle `R > r` from the axis, `τ` the
//! angle between the axis and `p`, and `t = tan τ`. **Where `t ≤ 0.3` and
//! `7·r·t² < R − r`, no line along `p` enters the torus twice**, and none
//! leaves it twice. So nothing is charged for the angle: a line that enters
//! twice needs one that is not small.
//!
//! Write `z` for the height of a point of the torus over the middle plane
//! and `w` for how far outside the tube's middle it is, so `w² + z² = r²`.
//!
//! 1. Between two points on one line the distance from the axis changes by
//!    no more than `t·|z₁ − z₂|`, and `z₁² − z₂² = w₂² − w₁²`. Hence
//!    `|z₁ + z₂| = |w₁ − w₂|·|w₁ + w₂| / |z₁ − z₂| ≤ 2·r·t`.
//! 2. A line that enters twice meets the torus at four points or more. Of
//!    any three the sums two by two are within `2rt`, so every one has
//!    `|z| ≤ 3rt`. They are then within `6rt` in height and `6rt²` in
//!    distance from the axis, and each has `|w| ≥ r·√(1 − 9t²)`.
//! 3. So they are all outside the tube's middle or all inside it, since
//!    `2√(1 − 9t²) > 6t²` for `t ≤ 0.3`.
//! 4. Along the line the distance `q(z)` from the axis is convex, with
//!    `q″ ≤ t²/q`. Outside, the points are zeros of
//!    `q − R − √(r² − z²)`, which is convex. Inside they are zeros of
//!    `q − R + √(r² − z²)`, whose second derivative is at most
//!    `t²/q − 1/r`. That is below zero, since
//!    `q ≥ R − r − 6rt² > r·t²` between them. Either has two zeros at most,
//!    and not four.
//!
//! **How far from a line along `p` a face of it is** is read by its span of
//! the tube. About the line through a point of the axis at the height `h`,
//! a point of the torus at the height `z`, `q` from the axis, is between
//! `q·cos τ − |z − h|·sin τ` and `q + |z − h|·sin τ` away. Each is a
//! harmonic of the angle round the tube, whose least and greatest over the
//! span are exact. So a fillet about a flat end is as far from the middle
//! of the circle they share as that circle is, for a small `τ`, though its
//! far side is moved by `τ` times its height. A middle that is off the axis
//! is allowed for by how far it is. Only the part that leans the way asked
//! is read, which is half a turn of the tube, and `τ` more at either end.
//!
//! # What refutes it
//!
//! **A line that leaves the material by one face and enters it again by
//! another** ([`Undercut`]). It is sought in three places, and is its own
//! proof wherever it was found:
//!
//! - **beside a fold**: an edge between a face that leans with `p` and one
//!   that leans against it, whose air is between them;
//! - **across a hollow**: from a point of a curved surface that leans with
//!   `p` to where the same surface leans against it;
//! - **where two shadows overlap**: of a face that leans with `p` and one
//!   that leans against it farther along. The lines tried are the ones
//!   through points inside either face ([`Below::sought`]) and, where the
//!   two shadows' edges cross, the ones a little to each side of both.
//!   Where the shadows of two plane faces with straight edges overlap, that
//!   place is bounded by a crossing or holds the whole of an edge of one,
//!   so what is missed is what the steps are too coarse for, shadows whose
//!   edges run together, and crossings past the number that a body is
//!   tried at.
//!
//! The two points are decided to be inside their faces, the normals there
//! have the two signs, and no face meets the line between them, so the
//! line is in the material below the first, in the air between them, and
//! in the material above the second. The gap and the **reach** are each past
//! K·ε, the reach being how far aside every line is doubled too:
//!
//! - **It crosses both faces, on either side of the gap's middle.** A line
//!   that moves aside by `s·dl` climbs along a face by no more than `dl`,
//!   so the reach is held to where neither point has gone farther along its
//!   face than half the gap, nor over an edge. The material before the first
//!   and after the second is theirs, whatever else is there.
//! - **It is in the air between them.** Of one solid it is just past the
//!   first face, since that is where the material ends. Of several, which
//!   may overlap, another can fill the place there and leave the line that
//!   was read in a slit. So the middle of the gap is shown out of them all,
//!   and the reach is held to no more than the distance from there to the
//!   nearest face: within that every line has air at the middle's height.
//!
//! # What it takes on trust
//!
//! That the body's boundary does not cross itself, which finishing a body
//! does not ask of all of it (`docs/DESIGN.md` `[topology.tiers]`).

use std::cell::{OnceCell, RefCell};
use std::collections::BTreeMap;

use bvh::{Aabb, Bvh};
use geom::cover::{BoxAxes, Cover, ParamWindow, Site, padded_box};
use geom::{Curve3, Line};
use geom_brep::EdgeCurve;
use geom_brep::curve_face::line_quadric::line_torus_roots;
use geom_brep::quartic::quadratic_roots;
use geom_brep::roots::Roots;
use geom_core::k_stats::{CandidateRead, SearchSite, decide, read_candidate};
use geom_core::{
    Band, CertifiedBounds, Margin, Point2, Point3, Real, Sign, Tol, UnitVec3, Vec2, Vec3,
    is_finite_length,
};

use crate::body::Body;
use crate::cover::{
    boundary_cover, boundary_nearest_by, edge_cover, edge_end_point, face_cover, placement_in_face,
    torus_face_span,
};
use crate::entity::{EdgeKey, FaceKey};
use crate::geometry::SurfaceKey;
use crate::lean::{
    Below, FaceLean, LeanRun, LeanUnread, Shape, Spot, Square, claimed, face_lean, greatest,
    off_axis, quotient,
};
use crate::props::CertifiedPolicy;
use crate::shadow::{self, Drawn, Side};
use geom::curves::boxes::ArcWindow;

geom_core::decisions! {
    /// What the reading of a release decides.
    pub enum ReleaseRead {
        /// How far, at most, a line that enters twice is from one that does
        /// not.
        Overhang,
        /// The lesser of an undercut's gap and its reach.
        Undercut,
    }
}

/// How many places along an edge a line beside its fold is sought from.
// work-bound: construction — where a line is sought: another number finds another line, or none, and each is its own proof
const PLACES: u32 = 8;

/// How many of a face's edges two shadows are parted along.
// work-bound: construction — which directions are proposed: with fewer, more is left undecided
const PARTINGS: usize = 64;

/// How many crossings lines are tried beside, shared out among the faces
/// that lines leave by.
// work-bound: construction — where a line is sought: with fewer, more is left undecided
const CROSSINGS: usize = 4096;

/// How many of them a face has however many share.
// work-bound: construction — where a line is sought: with fewer, more is left undecided
const CROSSINGS_EACH: usize = 8;

/// How many pieces a curved edge is cut into: chords, where a crossing is
/// sought, and arcs of a circle, each no more than a quarter of it.
// work-bound: construction — where a line is sought, and how finely an arc is read: each is its own proof
const PIECES: u32 = 4;

/// The middle of a circle: half way between two points half a turn apart.
fn middle_of<T: geom_core::SpanLocate>(circle: &Curve3<T>, t: T) -> Point3<T> {
    circle.eval(t).mid(circle.eval(t + T::pi()))
}

/// The search for the shadows that may overlap a face's.
const SHADOWS: SearchSite = SearchSite::new(
    "release_shadows",
    "the faces whose shadows along the pull may overlap another's",
);

/// The search for the faces that a line along the pull may meet.
const ON_A_LINE: SearchSite = SearchSite::new(
    "release_on_a_line",
    "the faces that a line along the pull may meet",
);

/// How many times a height at which a line meets a torus is put back into
/// what gives it.
// work-bound: unspendable — past it the door that reads any line is asked, and each step halves what is left
const CLOSINGS: usize = 48;

/// How many times a start is brought half way to the fold or the
/// silhouette that it is sought beside.
// work-bound: construction — where a line is sought: another number finds another line, or none, and each is its own proof
const HALVINGS: u32 = 6;

/// **Whether a body releases along a pull** (module docs).
#[derive(Clone, Debug)]
pub enum Release<T: Real> {
    /// Every line along the pull meets the material in one stretch, or is
    /// within ε of one that does.
    Proven,
    /// A line that does not, with room about it past K·ε.
    Refuted(Undercut<T>),
    /// Neither was shown. `against` and `with` are what kept the faces that
    /// lean each way from proving it.
    NotDecided {
        /// Of the faces that lean against the pull.
        against: Unproven,
        /// Of the faces that lean with it.
        with: Unproven,
    },
}

/// **A line along the pull that leaves the material and enters it again**,
/// in the pull's direction. It runs through [`Self::from`] and [`Self::to`].
#[derive(Clone, Copy, Debug)]
pub struct Undercut<T: Real> {
    /// The face it leaves by.
    pub leaves: FaceKey,
    /// Where it leaves.
    pub from: Point3<T>,
    /// The face it enters again by, the next that it meets.
    pub enters: FaceKey,
    /// Where it enters again: on a torus to within the band
    /// ([`line_torus_roots`]), and exactly on any other surface.
    pub to: Point3<T>,
    /// How far apart the two are: the air between.
    pub gap: T,
    /// A distance within which every other line along the pull leaves and
    /// enters again too.
    pub reach: T,
}

/// **Why the faces that lean one way did not prove a release.** It says
/// nothing of whether the body releases.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unproven {
    /// How this face leans was not read.
    Unread {
        /// The face.
        face: FaceKey,
        /// Why.
        why: LeanUnread,
    },
    /// Whether this face leans that way is not settled at the band.
    Unsettled {
        /// The face.
        face: FaceKey,
    },
    /// Two faces lean that way that one line may enter by both of: they are
    /// on different surfaces, or on the two sides of one.
    Several {
        /// The two.
        faces: [FaceKey; 2],
    },
    /// This face leans that way, on a surface that a line may cross that
    /// way more than once.
    NotConvex {
        /// The face.
        face: FaceKey,
    },
    /// This face may lean that way by no more than ε, on a surface where
    /// that bounds no shadow: a torus whose axis is far off the pull, or
    /// farther off it than its narrow hole allows.
    Uncounted {
        /// The face.
        face: FaceKey,
    },
    /// What leans that way within ε, and what overlaps by no more, are too
    /// much to pass together.
    Together,
}

impl core::fmt::Display for Unproven {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Unread { why, .. } => write!(f, "{why}"),
            Self::Unsettled { .. } => {
                f.write_str("whether a face leans that way by more than the tolerance is not settled")
            }
            Self::Several { .. } => {
                f.write_str("two faces lean that way that one line may cross both of")
            }
            Self::NotConvex { .. } => {
                f.write_str("a face leans that way that one line may cross more than once")
            }
            Self::Uncounted { .. } => f.write_str(
                "a face may lean that way within the tolerance, and how far that carries is not bounded",
            ),
            Self::Together => f.write_str(
                "what leans that way or overlaps within the tolerance adds up to more than it",
            ),
        }
    }
}

/// One face and how it leans.
struct Leaning<'b, T: Real> {
    face: FaceKey,
    surface: SurfaceKey,
    /// The outward normal, over the one a [`Shape`] reads.
    outward: T,
    /// `None` on a kind whose lean is not read.
    shape: Option<Shape<T>>,
    lean: Result<FaceLean<T>, LeanUnread>,
    /// How lines cross what leans one way on it.
    crossed: Crossed,
    /// How many times its run a near upright face counts; `None` where it is
    /// not taken as one.
    upright: Option<i32>,
    /// The spans of the tube that a face of a torus leans with the pull on,
    /// and against it. Empty where the face is on no torus, or on one that a
    /// line may enter twice, or where its span is not read. An empty one is
    /// read as the whole face ([`Scene::radii`]), which is as wide or wider,
    /// so it can lose a proof and never make one.
    tube: [Vec<ArcWindow<T>>; 2],
    /// How far past the shadows of its edges the shadow can go of what leans
    /// one way on it: `None` where it leans both ways, by more than ε or not
    /// known.
    past_edges: Option<T>,
    body: &'b Body<T>,
}

/// Which way a face leans, or a part of one.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
    /// Its outward normal is along the pull: a line leaves by it.
    With,
    /// A line enters by it.
    Against,
}

impl Way {
    fn run<T: Real>(self, lean: &FaceLean<T>) -> LeanRun<T> {
        match self {
            Self::With => lean.with,
            Self::Against => lean.against,
        }
    }
}

/// How often a line can cross, one way, the surface that a face is on.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Crossed {
    /// Once, over every face with this same value: the surface, and the
    /// side of it that the material is on where a line meets it twice.
    Once(SurfaceKey, Option<geom_brep::FaceSense>),
    /// More than once, or not known.
    More,
}

/// **Whether `body` releases along `pull`** (module docs), asked at `band`,
/// which is `Band::linear(tol)` or wider, as [`crate::point_in_solid`]'s.
///
/// The body is finished: which side of a face is solid means nothing before.
// bounds: at-rest — 2026-12-26, the certified at-rest validator: a question of a finished body at the
// certified lanes' bound; it reads brackets into the shadow index's boxes alone, which only prune
pub fn releases_along<F: crate::FinishedBody>(
    body: &F,
    pull: UnitVec3<F::Scalar>,
    band: Band,
    tol: Tol,
) -> Release<F::Scalar>
where
    F::Scalar: CertifiedPolicy + CertifiedBounds,
{
    let faces = leanings(body, pull, band);
    let scene = Scene::of(&faces, pull, (band, tol));
    // No order changes an answer, since a body that is refuted by more than
    // ε has no proof. What is cheap is asked first.
    if let Some(found) = undercut(body, &scene, Sought::Near) {
        return Release::Refuted(found);
    }
    let Err(against) = proven(&scene, Way::Against) else {
        return Release::Proven;
    };
    let Err(with) = proven(&scene, Way::With) else {
        return Release::Proven;
    };
    match undercut(body, &scene, Sought::UnderShadows) {
        Some(found) => Release::Refuted(found),
        None => Release::NotDecided { against, with },
    }
}

/// Review: of each plane face the pieces of its shadow's edge, by their ends,
/// and the frame's two axes.
#[doc(hidden)]
pub fn review_edges(
    body: &Body<f64>,
    pull: UnitVec3<f64>,
    band: Band,
    tol: Tol,
) -> ([[f64; 3]; 2], Vec<Vec<([[f64; 2]; 2], [f64; 2])>>) {
    let faces = leanings(body, pull, band);
    let scene = Scene::of(&faces, pull, (band, tol));
    let [_, across, over] = scene.axes.rows();
    let axes = [across, over].map(|v| [v.x, v.y, v.z]);
    let all = (0..faces.len()).filter_map(|i| scene.sides(i)).map(shadow::Region::review_edges);
    (axes, all.collect())
}

/// Review: whether each place is read as in the shadow of each plane face.
#[doc(hidden)]
pub fn review_holds(
    body: &Body<f64>,
    pull: UnitVec3<f64>,
    band: Band,
    tol: Tol,
    at: &[[f64; 2]],
) -> Vec<Vec<Option<bool>>> {
    let faces = leanings(body, pull, band);
    let scene = Scene::of(&faces, pull, (band, tol));
    let all = (0..faces.len()).filter_map(|i| scene.sides(i));
    all.map(|region| at.iter().map(|&x| region.review_holds(x)).collect()).collect()
}

/// How many times its run a near upright face counts, whose shadow is one
/// sheet over the plane square to the pull: `2πρ·w` of a disc of area `πρ²`
/// (module docs, "What proves it").
// work-bound: unspendable — no loop: what a run is multiplied by
const ONE_SHEET: i32 = 2;

/// The same for a torus, which leans one way in two sheets, on either side
/// of where its tube is square to the pull.
// work-bound: unspendable — no loop: what a run is multiplied by
const TWO_SHEETS: i32 = 2 * ONE_SHEET;

/// Every face with its lean.
fn leanings<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    pull: UnitVec3<T>,
    band: Band,
) -> Vec<Leaning<'_, T>> {
    body.face_views()
        .map(|view| {
            let face = view.key();
            let surface = view.record().surface;
            let shape = Shape::of(view.expect_described());
            let sense = view.sense();
            let (crossed, upright) = match &shape {
                Some(Shape::Flat { .. }) => (Crossed::Once(surface, None), Some(ONE_SHEET)),
                Some(Shape::Ruled(_) | Shape::Sphere { .. }) => {
                    (Crossed::Once(surface, Some(sense)), Some(ONE_SHEET))
                }
                Some(Shape::Ring {
                    frame,
                    major,
                    minor,
                }) => {
                    let askew = off_axis(frame.axis(), pull.get()).norm() * (*major + *minor);
                    let crossed = if entered_once((*major, *minor), frame.axis(), pull) {
                        Crossed::Once(surface, Some(sense))
                    } else {
                        Crossed::More
                    };
                    (crossed, within(askew, band).then_some(TWO_SHEETS))
                }
                None => (Crossed::More, None),
            };
            let outward = if sense.same_sense() {
                T::one()
            } else {
                -T::one()
            };
            let tube = match (&shape, crossed) {
                (Some(Shape::Ring { frame, .. }), Crossed::Once(..)) => {
                    // cover-reader: refuses — a wider span holds more of the
                    // tube that leans, and what leans is parted by less.
                    let span = torus_face_span(body, face);
                    let axis = frame.axis() * outward;
                    [pull, -pull].map(|pull| {
                        span.map_or_else(Vec::new, |span| leaning_spans(span, axis, pull))
                    })
                }
                _ => [Vec::new(), Vec::new()],
            };
            let lean = face_lean(body, face, pull, band);
            let past_edges = (shape.as_ref()).zip(lean.as_ref().ok()).and_then(|read| {
                let steepest = |e| greatest(body, view, read.0, e * outward, band);
                past_edges(read, pull.get(), steepest, band)
            });
            Leaning {
                face,
                surface,
                outward,
                shape,
                lean,
                crossed,
                upright,
                tube,
                past_edges,
                body,
            }
        })
        .collect()
}

/// **How far past the shadows of a face's edges the shadow goes of what
/// leans one way on it.** That ends at an edge, or where the face turns over
/// to lean the other way. From there a steepest line runs on over what leans
/// the other way, and goes no farther aside than the run that way before it
/// comes to an edge: it ends on the face only where the normal is along the
/// pull, and `steepest`, the greatest sine that way, keeps clear of one.
fn past_edges<T: geom_brep::ScalarLanes>(
    (shape, lean): (&Shape<T>, &FaceLean<T>),
    pull: Vec3<T>,
    steepest: impl Fn(Vec3<T>) -> T,
    band: Band,
) -> Option<T> {
    if matches!(shape, Shape::Flat { .. }) {
        return Some(T::zero());
    }
    [(lean.with, pull), (lean.against, -pull)]
        .into_iter()
        .filter(|(run, e)| {
            within(run.above, band) && (T::from_f64(0.5) - steepest(*e)).structure_positive()
        })
        .map(|(run, _)| run.above)
        .reduce(T::min)
}

/// **A reading that shows something of one line, or nothing**: its
/// decisions stand where it decides, and are superseded where it does not,
/// since another line may be read.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: one reading of one line sought: spliced where it reads, superseded where the line shows nothing"
)]
fn settled<X, E>(read: impl FnOnce() -> Result<X, E>) -> Option<X> {
    geom_core::k_stats::sealed(read)
        .splice_where(Result::is_ok)
        .ok()
}

/// The greatest `tan τ` at which a torus is known to be entered once (module
/// docs, "A torus about the pull"): step 3 there needs
/// `2√(1 − 9t²) > 6t²`, which holds to 0.31.
const MOST_LEAN: f64 = 0.3;

/// How many times `r·tan²τ` the hole's radius `R − r` has to be: step 4 there
/// needs `R − r − 6·r·t² > r·t²`.
const HOLE_OVER_LEAN: f64 = 7.0;

/// **Whether no line along `pull` enters a torus twice**: its axis is as
/// near the pull as the module docs ask ("A torus about the pull").
fn entered_once<T: geom_brep::ScalarLanes>(
    (major, minor): (T, T),
    axis: Vec3<T>,
    pull: UnitVec3<T>,
) -> bool {
    let (along, off) = (
        axis.dot(pull.get()).abs(),
        off_axis(axis, pull.get()).norm(),
    );
    let near = along * T::from_f64(MOST_LEAN) - off;
    let wide = (major - minor) * along.powi(2) - minor * off.powi(2) * T::from_f64(HOLE_OVER_LEAN);
    near.structure_positive() && wide.structure_positive()
}

/// **Where round the tube a torus can lean with `pull`**, of the span given:
/// `axis` is its own, turned over where the material is outside.
///
/// At `v` round the tube the outward normal goes along the pull by
/// `sin v·cos τ` and at most `|cos v|·sin τ` more. So it leans with the pull
/// only in the half of the tube on the axis's side of the middle plane, and
/// up to `τ` past either end of that half.
fn leaning_spans<T: geom_brep::ScalarLanes>(
    span: ParamWindow<T>,
    axis: Vec3<T>,
    pull: UnitVec3<T>,
) -> Vec<ArcWindow<T>> {
    let (up, off) = (axis.dot(pull.get()), off_axis(axis, pull.get()).norm());
    // atan2: turn — the angle between two directions, atan2(cross, dot)
    let past = off.atan2(up.abs());
    let from = if up.structure_positive() {
        T::zero()
    } else {
        -T::pi()
    };
    let ParamWindow { lo, hi } = span;
    let most = T::tau() + T::tau();
    if !((lo + most).structure_positive() && (most - hi).structure_positive()) {
        return Vec::new();
    }
    (-2..=2)
        .filter_map(|turn: i32| {
            let start = from + T::tau() * T::integer(turn);
            let a = lo.max(start - past);
            let b = hi.min(start + T::pi() + past);
            (!(a - b).structure_positive()).then(|| ArcWindow::new(a, b.max(a)))
        })
        .collect()
}

/// Whether `x` is certainly within ε.
fn within<T: geom_brep::ScalarLanes>(x: T, band: Band) -> bool {
    (band.zero_width().at::<T>() - x).structure_positive()
}

/// Whether `x` is certainly past K·ε.
fn past<T: geom_brep::ScalarLanes>(x: T, band: Band) -> bool {
    (x - band.escalate_width().at::<T>()).structure_positive()
}

/// **Whether the faces that lean one way prove a release** (module docs,
/// "What proves it"), or what kept them from it.
// bounds: at-rest — 2026-12-26, the certified at-rest validator: asks the shadow index, whose boxes
// only prune
fn proven<T: CertifiedPolicy + CertifiedBounds>(
    scene: &Scene<'_, T>,
    way: Way,
) -> Result<(), Unproven> {
    let mut runs = Vec::with_capacity(scene.faces.len());
    for at in scene.faces {
        match &at.lean {
            Ok(lean) => runs.push(way.run(lean)),
            Err(why) => {
                return Err(Unproven::Unread {
                    face: at.face,
                    why: why.clone(),
                });
            }
        }
    }
    let shares = T::integer(4 * scene.faces.len());
    match proven_with(scene, way, &runs, T::one()) {
        Err(Unproven::Together) => proven_with(scene, way, &runs, shares),
        read => read,
    }
}

/// [`proven`], with a face near upright where it is within ε over `shares`.
// bounds: at-rest — 2026-12-26, as `proven`
fn proven_with<T: CertifiedPolicy + CertifiedBounds>(
    scene: &Scene<'_, T>,
    way: Way,
    runs: &[LeanRun<T>],
    shares: T,
) -> Result<(), Unproven> {
    let (faces, band) = (scene.faces, scene.band);
    let mut parted = vec![false; faces.len()];
    let mut reach = T::zero();
    for (i, (at, run)) in faces.iter().zip(runs).enumerate() {
        // A bound of exactly zero is a face that leans nowhere that way.
        if run.above.point_value() == Some(0.0) {
            continue;
        }
        let near = at.upright.filter(|_| within(run.above * shares, band));
        if let Some(times) = near {
            reach = reach + run.above * T::integer(times);
        } else if matches!(at.crossed, Crossed::Once(..)) {
            parted[i] = true;
        } else {
            let face = at.face;
            return Err(if past(run.below, band) {
                Unproven::NotConvex { face }
            } else if within(run.above, band) {
                Unproven::Uncounted { face }
            } else {
                Unproven::Unsettled { face }
            });
        }
    }
    if !within(reach, band) {
        return Err(Unproven::Together);
    }
    // What one pair may take, for which no better direction is sought.
    let share = band.zero_width().at::<T>() / (T::integer(16 * faces.len()));
    for i in (0..faces.len()).filter(|&i| parted[i]) {
        for j in scene.beside(i) {
            if j >= i || !parted[j] || faces[i].crossed == faces[j].crossed {
                continue;
            }
            scene.make_ready([i, j]);
            let both = read_candidate(SHADOWS, [i, j], || {
                let both = scene.overlap([i, j], Parting::Every(share, way));
                let clear = both.is_some_and(|both| within(reach + both, band));
                let read = if clear {
                    CandidateRead::Clear
                } else {
                    CandidateRead::Unread
                };
                (read, both)
            });
            let small = |k: usize| within(runs[k].above, band);
            match both {
                Some(both) if within(reach + both, band) => reach = if crate::review_mutant() == 8 { reach.max(both) } else { reach + both },
                // It is not these two that take the most of it.
                Some(both) if within(both, band) => return Err(Unproven::Together),
                _ if small(i) || small(j) => return Err(Unproven::Together),
                _ => {
                    let loose = [i, j].into_iter().find(|&k| !past(runs[k].below, band));
                    return Err(match loose {
                        Some(k) => Unproven::Unsettled {
                            face: faces[k].face,
                        },
                        None => Unproven::Several {
                            faces: [faces[j].face, faces[i].face],
                        },
                    });
                }
            }
        }
    }
    match decide(ReleaseRead::Overhang, Margin::of(reach), band) {
        Ok(Sign::Zero) => Ok(()),
        _ => Err(Unproven::Together),
    }
}

/// Where an undercut is sought.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sought {
    /// Beside the folds and across the hollows.
    Near,
    /// Where two shadows overlap.
    UnderShadows,
}

/// **A line that leaves the body and enters it again**, sought in one of the
/// places that the module docs name ("What refutes it"), either way along the
/// pull, so that the answer does not turn on which is asked.
// bounds: at-rest — 2026-12-26, as `proven`
fn undercut<T: CertifiedPolicy + CertifiedBounds>(
    body: &Body<T>,
    scene: &Scene<'_, T>,
    sought: Sought,
) -> Option<Undercut<T>> {
    let (faces, band, pull) = (scene.faces, scene.band, scene.pull);
    let leans = |at: &Leaning<'_, T>, way: fn(&FaceLean<T>) -> LeanRun<T>| {
        at.lean
            .as_ref()
            .is_ok_and(|lean| past(way(lean).below, band))
    };
    let with: Vec<bool> = faces.iter().map(|at| leans(at, |l| l.with)).collect();
    let against: Vec<bool> = faces.iter().map(|at| leans(at, |l| l.against)).collect();
    let up = Search {
        scene,
        pull,
        up: true,
        leaves: &with,
        enters: &against,
    };
    let down = Search {
        scene,
        pull: -pull,
        up: false,
        leaves: &against,
        enters: &with,
    };
    let one_way = |way: &Search<'_, '_, T>| match sought {
        Sought::Near => way.beside_folds(body).or_else(|| way.across_hollows()),
        Sought::UnderShadows => way.under_shadows(),
    };
    // Read back along the pull, it leaves where it entered.
    let back = |found: Undercut<T>| Undercut {
        leaves: found.enters,
        from: found.to,
        enters: found.leaves,
        to: found.from,
        ..found
    };
    let found = one_way(&up).or_else(|| one_way(&down).map(back))?;
    let least = found.gap.min(found.reach);
    matches!(
        decide(ReleaseRead::Undercut, Margin::of(least), band),
        Ok(Sign::Positive)
    )
    .then_some(found)
}

/// How two shadows are parted, and the bound that no better is sought for.
#[derive(Clone, Copy)]
enum Parting<T> {
    /// By the strips along the scene's axes and square to the edges that the
    /// two share.
    Strips(T),
    /// By every strip, ring and rim, and by their sides, of what leans this
    /// way of the two.
    Every(T, Way),
}

/// A direction square to the pull, and how far something goes along it.
type Range<T> = (Vec3<T>, (T, T));

/// The middle of a face's cover, and how far the face goes from there along
/// the scene's two ways and then along each of its own.
type Ranges<T> = (Point3<T>, Vec<Range<T>>);

/// The faces, with what a line is read against, made where it is asked for.
struct Scene<'a, T: Real> {
    faces: &'a [Leaning<'a, T>],
    pull: UnitVec3<T>,
    covers: Vec<OnceCell<Option<Cover<T>>>>,
    inside: Vec<OnceCell<Option<Below<'a, T>>>>,
    outlines: Vec<OnceCell<Outline<T>>>,
    ranges: Vec<OnceCell<Option<Ranges<T>>>>,
    /// The edge of each plane face's shadow.
    sides: Vec<OnceCell<Option<shadow::Region<T>>>>,
    /// What the sides of two said ([`Self::reach_by_sides`]).
    by_sides: RefCell<BTreeMap<[usize; 2], Option<T>>>,
    /// Each plane face's boundary.
    boundaries: Vec<OnceCell<Option<Cover<T>>>>,
    /// The boxes of the chords of each face's edges, and their tree.
    chords: Vec<OnceCell<(Vec<Aabb>, Bvh)>>,
    /// The pull, and two directions square to it and to each other.
    axes: BoxAxes<T>,
    /// The faces' boxes in those axes, `x` along the pull.
    boxes: OnceCell<(Vec<Aabb>, Bvh)>,
    /// Whether the body has more solids than one.
    several: bool,
    band: Band,
    tol: Tol,
}

/// A quarter of a circle or less, whose shadow is one of an ellipse's.
struct Arc<T: Real> {
    centre: Point3<T>,
    /// The least that its shadow is from the centre's.
    least: T,
    /// The ways out to its two ends.
    ends: [Square<T>; 2],
}

/// Where an edge of a face is.
struct Bound<T: Real> {
    cover: Cover<T>,
    /// The cover's box in the scene's axes.
    boxed: Aabb,
    /// The way square to the line between its ends.
    aside: Option<Vec3<T>>,
    /// The pieces of an edge on a circle, with where each is.
    arcs: Vec<(Arc<T>, Cover<T>)>,
    /// Its two ends, where it is the straight line between them.
    straight: Option<[Point3<T>; 2]>,
}

/// A face's edges, for where its shadow's edges are.
struct Outline<T: Real> {
    /// Each edge where it is straight, or the chords of a curved one.
    chords: Vec<(EdgeKey, [Point3<T>; 2])>,
    /// Its edges, or `None` where one of them could be anywhere.
    bounds: Option<Vec<Bound<T>>>,
    /// Directions square to the pull that it may be parted along: each
    /// edge's, square to the edge, and its surface's axis and square to that.
    ways: Vec<(Option<EdgeKey>, Vec3<T>)>,
    /// The middles that something of it is round about.
    middles: Vec<Point3<T>>,
}

// bounds: at-rest — 2026-12-26, as `proven`
impl<'a, T: CertifiedPolicy + CertifiedBounds> Scene<'a, T> {
    fn of(faces: &'a [Leaning<'a, T>], pull: UnitVec3<T>, (band, tol): (Band, Tol)) -> Self {
        Self {
            faces,
            pull,
            covers: faces.iter().map(|_| OnceCell::new()).collect(),
            inside: faces.iter().map(|_| OnceCell::new()).collect(),
            outlines: faces.iter().map(|_| OnceCell::new()).collect(),
            ranges: faces.iter().map(|_| OnceCell::new()).collect(),
            sides: faces.iter().map(|_| OnceCell::new()).collect(),
            by_sides: RefCell::default(),
            boundaries: faces.iter().map(|_| OnceCell::new()).collect(),
            chords: faces.iter().map(|_| OnceCell::new()).collect(),
            axes: BoxAxes::aimed(pull),
            boxes: OnceCell::new(),
            several: faces.first().is_some_and(|at| at.body.solids().count() > 1),
            band,
            tol,
        }
    }

    /// Makes what is kept of two faces, before one candidate asks for it:
    /// what a candidate decides is no record of a later one's.
    fn make_ready(&self, pair: [usize; 2]) {
        for i in pair {
            self.outline(i);
            self.inside(i);
        }
    }

    /// Every face's box along the pull and square to it, and their tree. A
    /// face with no cover has the box that overlaps everything.
    fn boxes(&self) -> &(Vec<Aabb>, Bvh) {
        self.boxes.get_or_init(|| {
            let pad = self.band.escalate();
            let boxes: Vec<Aabb> = (0..self.faces.len())
                .map(|i| {
                    self.cover(i).map_or_else(Aabb::poison, |cover| {
                        padded_box(cover.box_in(&self.axes), pad)
                    })
                })
                .collect();
            let tree = Bvh::build(&boxes);
            (boxes, tree)
        })
    }

    /// The faces whose shadows may meet that of `i`, in order.
    fn beside(&self, i: usize) -> Vec<usize> {
        let (_, tree) = self.boxes();
        tree.searched(SHADOWS, &self.column(i))
    }

    /// The box of all that the lines through the shadow of `i` meet.
    fn column(&self, i: usize) -> Aabb {
        column(&self.boxes().0[i])
    }

    /// The boxes of the chords of the face's edges, and their tree.
    fn chords(&self, i: usize) -> &(Vec<Aabb>, Bvh) {
        self.chords[i].get_or_init(|| {
            let boxed = |&(_, [a, b]): &(EdgeKey, [Point3<T>; 2])| {
                Cover::segment(a, b).map_or_else(Aabb::poison, |cover| {
                    padded_box(cover.box_in(&self.axes), self.band.escalate())
                })
            };
            let boxes: Vec<Aabb> = self.outline(i).chords.iter().map(boxed).collect();
            let tree = Bvh::build(&boxes);
            (boxes, tree)
        })
    }

    /// The faces whose shadows may meet that of `i` and that go farther than
    /// it starts, along the pull where `up`, else against it.
    fn beyond(&self, i: usize, up: bool) -> Vec<usize> {
        let (boxes, tree) = self.boxes();
        let mut column = boxes[i];
        if up {
            column.max_x = f64::INFINITY;
        } else {
            column.min_x = f64::NEG_INFINITY;
        }
        tree.searched(SHADOWS, &column)
    }

    /// The faces that the line along the pull from `a` to `b` may meet.
    fn on_line(&self, a: Point3<T>, b: Point3<T>) -> Vec<usize> {
        self.boxes().1.searched(ON_A_LINE, &self.line_box(a, b))
    }

    /// The faces that the line from `a` along the pull may meet, or against
    /// it where not `up`.
    fn on_ray(&self, a: Point3<T>, up: bool) -> Vec<usize> {
        let mut ray = self.line_box(a, a);
        if up {
            ray.max_x = f64::INFINITY;
        } else {
            ray.min_x = f64::NEG_INFINITY;
        }
        self.boxes().1.searched(ON_A_LINE, &ray)
    }

    /// Whether the face's box holds `x`: outside it `x` is off the face.
    fn may_hold(&self, i: usize, x: Point3<T>) -> bool {
        self.boxes().0[i].overlaps(&self.line_box(x, x))
    }

    /// The box of the line from `a` to `b`, as the faces' boxes stand.
    fn line_box(&self, a: Point3<T>, b: Point3<T>) -> Aabb {
        let rows = self.axes.rows();
        let [a, b] = [a, b].map(|x| {
            let x = x - Point3::origin();
            Point3::new(x.dot(rows[0]), x.dot(rows[1]), x.dot(rows[2]))
        });
        let column = Aabb::from_points([a, b]).unwrap_or_else(Aabb::poison);
        column.padded(self.band.escalate())
    }

    /// The face's edges.
    fn outline(&self, i: usize) -> &Outline<T> {
        self.outlines[i].get_or_init(|| {
            let at = &self.faces[i];
            let mut outline = Outline {
                chords: Vec::new(),
                bounds: Some(Vec::new()),
                ways: Vec::new(),
                middles: Vec::new(),
            };
            let pull = self.pull.get();
            match &at.shape {
                Some(Shape::Ruled(ruled)) => {
                    let ways = Square::of(pull, ruled.axis).map(|way| [way.aside(), way.along()]);
                    outline
                        .ways
                        .extend(ways.into_iter().flatten().map(|way| (None, way)));
                    outline.middles.push(ruled.base);
                }
                Some(Shape::Sphere { centre, .. }) => outline.middles.push(*centre),
                Some(Shape::Ring { frame, .. }) => outline.middles.push(frame.origin()),
                Some(Shape::Flat { .. }) | None => {}
            }
            for edge in at.body.proven_face(at.face).edge_set() {
                let Some(curve) = at.body.proven_edge(edge).certified() else {
                    outline.bounds = None;
                    continue;
                };
                let (t0, t1) = curve.params();
                let carrier = curve.carrier();
                let pieces = match carrier {
                    Curve3::Line(_) => 1,
                    _ => PIECES,
                };
                let centre = matches!(carrier, Curve3::Circle(_)).then(|| middle_of(carrier, t0));
                outline.middles.extend(centre);
                let arc = |centre: Point3<T>, k: u32| {
                    let [a, b] = [k, k + 1].map(|k| T::station(t0, t1, k, pieces));
                    let out = |t| Square::of(pull, carrier.eval(t) - centre);
                    // Where a piece of an edge is bounds how far its shadow
                    // goes, and a looser cover parts less.
                    let cover = carrier.cover_over(ParamWindow::new(a, b)).ok()?;
                    let through = Site::Line(Line {
                        origin: centre,
                        dir: self.pull,
                    });
                    let arc = Arc {
                        centre,
                        least: cover.nearest_from(&through),
                        ends: [out(a)?, out(b)?],
                    };
                    Some((arc, cover))
                };
                let arcs = centre
                    .and_then(|centre| (0..pieces).map(|k| arc(centre, k)).collect())
                    .unwrap_or_default();
                let station = |k| carrier.eval(T::station(t0, t1, k, pieces));
                let ends = [station(0), station(pieces)];
                let aside = Square::of(pull, ends[1] - ends[0]).map(Square::aside);
                outline.ways.extend(aside.map(|way| (Some(edge), way)));
                // cover-reader: refuses — an edge's cover bounds how far its
                // shadow goes, and a looser one parts less.
                outline.bounds = (outline.bounds.take())
                    .zip(edge_cover(at.body, edge).ok())
                    .map(|(mut bounds, cover)| {
                        let boxed = padded_box(cover.box_in(&self.axes), self.band.escalate());
                        let record = at.body.proven_edge(edge).record();
                        let halves = [(record.he_plus, "he_plus"), (record.he_minus, "he_minus")];
                        let straight = matches!(carrier, Curve3::Line(_)).then(|| {
                            halves.map(|(he, name)| edge_end_point(at.body, edge, he, name))
                        });
                        bounds.push(Bound {
                            cover,
                            boxed,
                            aside,
                            arcs,
                            straight,
                        });
                        bounds
                    });
                outline
                    .chords
                    .extend((0..pieces).map(|k| (edge, [station(k), station(k + 1)])));
            }
            outline
        })
    }

    /// **The edge of the face's shadow**, in the scene's two axes square to
    /// the pull: every loop of its edges, the inside on the left (module
    /// docs, "By its sides"). `None` where the face is no plane, whose
    /// shadow's edge can be where it turns over, or an edge is no line and
    /// no circle.
    fn sides(&self, i: usize) -> Option<&shadow::Region<T>> {
        let read = || {
            let at = &self.faces[i];
            let m = crate::review_mutant();
            // The loops go against the clock as the outward normal sees them.
            let up = match &at.shape {
                Some(Shape::Flat { normal, .. }) => (*normal * at.outward).dot(self.pull.get()),
                _ if m == 7 => {
                    let lean = at.lean.as_ref().ok()?;
                    lean.with.above - lean.against.above
                }
                _ => return None,
            };
            let up = up.structure_positive() || (-up).structure_positive().then_some(false)?;
            let mut loops = Vec::new();
            for all in at.body.proven_face(at.face).cycle_loops() {
                let mut sides = (all.0.edges().into_iter())
                    .map(|member| {
                        let forward = member.edge.record().he_plus == member.he;
                        self.side(member.edge.certified()?, forward == up)
                    })
                    .collect::<Option<Vec<_>>>()?;
                if !up {
                    sides.reverse();
                }
                loops.push(sides);
            }
            Some(shadow::Region::new(loops))
        };
        self.sides[i].get_or_init(read).as_ref()
    }

    /// The shadow of an edge on `curve`, gone along from its start where
    /// `forward`.
    fn side(&self, curve: &EdgeCurve<T>, forward: bool) -> Option<Drawn<T>> {
        let [_, across, over] = self.axes.rows();
        let flat = |v: Vec3<T>| Vec2::new(v.dot(across), v.dot(over));
        let on = |x: Point3<T>| Point2::origin() + flat(x - Point3::origin());
        let ((t0, t1), carrier) = (curve.params(), curve.carrier());
        let centre = match carrier {
            Curve3::Line(_) => None,
            Curve3::Circle(_) => Some(middle_of(carrier, t0)),
            _ => return None,
        };
        let Some(centre) = centre else {
            let mut ends = [t0, t1].map(|t| on(carrier.eval(t)));
            if !forward {
                ends.reverse();
            }
            return Some(Drawn {
                pieces: vec![Side::Straight(ends)],
                hollow: false,
            });
        };
        // A looser cover makes the ring that the arc is in wider, and a wider
        // one covers more.
        let through = Site::Line(Line {
            origin: centre,
            dir: self.pull,
        });
        let span = carrier.cover_over(ParamWindow::new(t0, t1)).ok()?;
        let radii = span.distance_range(&through);
        let out = |k: u32| {
            let at = carrier.eval(T::station(t0, t1, k, PIECES));
            Square::of(self.pull.get(), at - centre).map(|way| flat(way.along()))
        };
        // Which way its parameter goes about the pull.
        let (a, b) = (out(0)?, out(1)?);
        let turn = a.x * b.y - a.y * b.x;
        let left = turn.structure_positive() || (-turn).structure_positive().then_some(false)?;
        let mut pieces = (0..PIECES)
            .map(|k| {
                let mut out = [out(k)?, out(k + 1)?];
                if !left {
                    out.reverse();
                }
                Some(Side::round(on(centre), radii, out))
            })
            .collect::<Option<Vec<_>>>()?;
        if !forward {
            pieces.reverse();
        }
        Some(Drawn {
            pieces,
            hollow: left != forward,
        })
    }

    /// [`shadow::Pair::reach`] of the two, read once: each way is asked
    /// again with fewer faces taken as near upright ([`proven`]), and
    /// `enough` is a pair's share both times.
    fn reach_by_sides(&self, i: usize, j: usize, enough: T) -> Option<T> {
        if crate::review_mutant() == 1000 {
            return None;
        }
        let read = || {
            let (a, b) = (self.sides(i)?, self.sides(j)?);
            let cap = self.band.zero_width().at::<T>();
            shadow::Pair::new(a, b, cap)?.reach(enough)
        };
        *(self.by_sides.borrow_mut().entry([i, j])).or_insert_with(read)
    }

    /// `None` where the face has no cover.
    fn ranges(&self, i: usize) -> Option<&Ranges<T>> {
        let read = || {
            let cover = self.cover(i)?;
            let from = cover.ball().0;
            let [_, across, over] = self.axes.rows();
            let own = self.outline(i).ways.iter().take(PARTINGS);
            let ways = [across, over]
                .into_iter()
                .chain(own.map(|(_, way)| *way))
                .map(|way| (way, cover.range_along(from, way)));
            Some((from, ways.collect()))
        };
        self.ranges[i].get_or_init(read).as_ref()
    }

    /// How near `site` the face comes, from below ([`face_nearest`]).
    ///
    /// [`face_nearest`]: crate::cover::face_nearest
    fn nearest(&self, i: usize, cover: &Cover<T>, site: &Site<T>) -> T {
        let at = &self.faces[i];
        let boundary = || {
            self.boundaries[i]
                // cover-reader: refuses — how near a face's edges come bounds
                // how near it does, and a looser one says less.
                .get_or_init(|| boundary_cover(at.body, at.body.proven_face(at.face)).ok())
                .as_ref()
        };
        let near = cover.nearest_from(site);
        // cover-reader: refuses — how near a face comes bounds how far it is
        // parted and how much air there is, and a looser one says less.
        boundary_nearest_by(at.body, at.face, site, self.band, boundary)
            .map_or(near, |bound| near.max(bound))
    }

    /// **How far from a line that is not in both a line in the shadows of
    /// `i` and `j` can be**, from above, by the best that `parting` finds to
    /// part them (module docs, "What proves it"). `None` where nothing bounds
    /// one of them.
    fn overlap(&self, [i, j]: [usize; 2], parting: Parting<T>) -> Option<T> {
        let [a, b] = [self.cover(i)?, self.cover(j)?];
        let two = T::from_f64(2.0);
        let [(from, own), (over, others)] = [self.ranges(i)?, self.ranges(j)?];
        let outlines = [self.outline(i), self.outline(j)];
        let (enough, every) = match parting {
            Parting::Strips(enough) => (enough, None),
            Parting::Every(enough, way) => (enough, Some(way)),
        };
        let strip = |way: Vec3<T>| {
            let [a, b] = [a, b].map(|cover| cover.range_along(*from, way));
            depth(a, b) * two / T::pi()
        };
        // Along the scene's ways each face has been read once for all.
        let scenes = own.iter().zip(others).take(2).map(|((way, a), (_, b))| {
            let (off, (lo, hi)) = ((*over - *from).dot(*way), *b);
            depth(*a, (lo + off, hi + off)) * two / T::pi()
        });
        // An edge the two share parts them first, where one does.
        let shared = outlines[0].ways.iter().filter(|(edge, _)| {
            edge.is_some() && outlines[1].ways.iter().any(|(other, _)| other == edge)
        });
        let first = scenes.chain(shared.map(|(_, way)| strip(*way)));
        let own = outlines
            .into_iter()
            .flat_map(|o| o.ways.iter().take(PARTINGS))
            .map(|(_, way)| strip(*way));
        // The middle that parts two is one of each, where any does, and a
        // face with few is through with them soonest.
        let mut fewest_first = outlines;
        fewest_first.sort_by_key(|o| o.middles.len());
        let middles = fewest_first
            .into_iter()
            .flat_map(|o| o.middles.iter().take(PARTINGS));
        let rings = |way: Way| {
            middles.map(move |&middle| {
                let [a, b] = [(i, a), (j, b)].map(|(k, cover)| self.radii((k, way), cover, middle));
                depth(a, b) * two
            })
        };
        let rims = [(i, j), (j, i)]
            .into_iter()
            .filter_map(|(i, j)| self.rim_depth(i, j, enough).map(|d| d * two));
        let mut best = None::<T>;
        let sides = core::iter::once_with(|| self.reach_by_sides(i, j, enough)).flatten();
        let others = every.map(|way| rims.chain(own).chain(rings(way)).chain(sides));
        for reach in first
            .chain(others.into_iter().flatten())
            .filter(|x| is_finite_length(*x))
        {
            best = Some(best.map_or(reach, |best| best.min(reach)));
            if (enough - reach).structure_positive() {
                break;
            }
        }
        best
    }

    /// **How near a line along the pull a face comes, and how far from it it
    /// goes**, from below and from above: of a torus, about its own axis too
    /// (module docs, "A torus about the pull").
    fn radii(&self, (k, way): (usize, Way), cover: &Cover<T>, middle: Point3<T>) -> (T, T) {
        let at = &self.faces[k];
        let line = &Site::Line(Line {
            origin: middle,
            dir: self.pull,
        });
        let near = self.nearest(k, cover, line);
        let whole = (near, cover.farthest_from(line));
        let Some(Shape::Ring {
            frame,
            major,
            minor,
        }) = &at.shape
        else {
            return whole;
        };
        let (axis, pull) = (frame.axis(), self.pull.get());
        let up = middle - frame.origin();
        let (aside, height) = (off_axis(axis, up).norm(), up.dot(axis));
        let (cos, sin) = (axis.dot(pull).abs(), off_axis(axis, pull).norm());
        // `q` times `along`, and `z − h` times `over`.
        let read = |tube: &ArcWindow<T>, along: T, over: T| {
            let from = *major * along - height * over;
            tube.extent(from, *minor * along, *minor * over)
        };
        let spans = &at.tube[way as usize];
        let ends = spans.iter().map(|tube| {
            let near = read(tube, cos, sin).0.min(read(tube, cos, -sin).0);
            let far = read(tube, T::one(), sin).1;
            (near, far.max(read(tube, T::one(), -sin).1))
        });
        let ends = ends.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)));
        ends.map_or(whole, |(near, far)| {
            (whole.0.max(near - aside), whole.1.min(far + aside))
        })
    }

    /// **How far in from the edge of the hull of `j`'s shadow the shadow of
    /// `i` comes**, from above (module docs, "by a rim"). `None` where it is
    /// not shown to stay out of the middle, or comes farther in than ε.
    fn rim_depth(&self, i: usize, j: usize, enough: T) -> Option<T> {
        let at = &self.faces[i];
        let past_edges = at.past_edges?;
        let hull = self.cover(j)?;
        let (from, ways) = self.ranges(j)?;
        let pull = self.pull.get();
        let mut most = T::zero();
        let column = self.column(j);
        for edge in self.outline(i).bounds.as_ref()? {
            // Apart along one of the axes, it comes in by nothing.
            if !edge.boxed.overlaps(&column) {
                continue;
            }
            let mut least = None::<T>;
            let own = || edge.aside.map(|way| (way, hull.range_along(*from, way)));
            let ways = ways.iter().copied().map(Some);
            let along =
                ways.chain(core::iter::once_with(own))
                    .flatten()
                    .map(|(way, (low, high))| {
                        // Not by how wide the edge is, which is not at all.
                        let (lo, hi) = edge.cover.range_along(*from, way);
                        (hi - low).min(high - lo).max(T::zero())
                    });
            let round = core::iter::once_with(|| self.arcs_depth(&edge.arcs, j, enough));
            for over in along.chain(round.flatten()) {
                if !is_finite_length(over) {
                    continue;
                }
                least = Some(least.map_or(over, |least| least.min(over)));
                if (enough - over).structure_positive() {
                    break;
                }
            }
            most = most.max(least?);
            if !within(most, self.band) {
                return None;
            }
        }
        let most = most + past_edges;
        if !within(most, self.band) {
            return None;
        }
        // A point farther in than that, which the shadow leaves out.
        let shape = at.shape.as_ref()?;
        let inside = self.inside(j)?;
        let outward = pull * self.faces[j].outward;
        let (start, _) = inside.sought(outward).find_map(|y| {
            let (spot, clear) = inside.site(y)?;
            let deep = aside(&spot, spot.normal.dot(pull).abs(), clear) - most;
            deep.structure_positive().then_some((spot, clear))
        })?;
        let out = roots(shape, start.at, self.pull, self.band)?
            .into_iter()
            .all(|root| {
                let x = start.at + pull * root;
                // cover-reader: refuses — a point is out of the shadow only
                // where it is decided out of the face.
                placement_in_face(at.body, at.face, x, self.band)
                    == Some(crate::contain::FaceContainment::Out)
            });
        out.then_some(most)
    }

    /// **How far into the hull of `j`'s shadow the arcs of a circle come,
    /// each point of them square to its own arc**, from above: how far past
    /// the arc the hull goes that way. `None` where that is more than ε, or
    /// there is no arc.
    ///
    /// With `c` the centre, a point of an arc is at least `r` from `c` along
    /// its own way out `n`, so it is in by no more than the most of
    /// `(y − c)·n − r` over the points `y` that span the hull. Of a `y` within
    /// `r + d` of `c` that is no more than `d`. Of one off to a side of the
    /// wedge of the arc's ways out it is greatest at an end of them, since
    /// `(y − c)·n` turns with `n` as a cosine that has its greatest outside
    /// the wedge; and one that is `s` into the wedge is no more than `s` from
    /// one off to its side. A straight side of the hull is read in two: what
    /// of it is in the wedge by how far that is from `c`, which is greatest
    /// at an end of it ([`in_wedge`]), and the rest as off to a side.
    fn arcs_depth(&self, arcs: &[(Arc<T>, Cover<T>)], j: usize, enough: T) -> Option<T> {
        let hull = self.cover(j)?;
        let edges = match &self.faces[j].shape {
            Some(Shape::Flat { .. }) => self.outline(j).bounds.as_deref(),
            _ => None,
        };
        // A plane's shadow is in the hull of its edges' shadows.
        let spans: Vec<_> = edges.map_or_else(
            || vec![(hull, None)],
            |edges| {
                let pieces = edges.iter().flat_map(|edge| {
                    let whole = edge.arcs.is_empty().then_some((&edge.cover, edge.straight));
                    whole
                        .into_iter()
                        .chain(edge.arcs.iter().map(|(_, cover)| (cover, None)))
                });
                pieces.collect()
            },
        );
        let mut most = None::<T>;
        for (arc, _) in arcs {
            let past_it = |y: &Cover<T>, way: Vec3<T>| y.range_along(arc.centre, way).1;
            let [a, b] = arc.ends;
            let ended = |y: &Cover<T>| past_it(y, a.along()).max(past_it(y, b.along())) - arc.least;
            if !within(ended(hull), self.band) {
                return None;
            }
            // From each end into the wedge.
            let turn = a.aside().dot(b.along());
            quotient(T::one(), turn.abs())?;
            let sign = turn.select_le_zero(-T::one(), T::one());
            let into = [a.aside() * sign, b.aside() * -sign];
            let line = Site::Line(Line {
                origin: arc.centre,
                dir: self.pull,
            });
            for &(y, straight) in &spans {
                let mut over = y.farthest_from(&line) - arc.least;
                if !(enough - over).structure_positive() {
                    let beside = ended(y);
                    let inside = past_it(y, into[0]).min(past_it(y, into[1]));
                    over = over.min(beside + inside.max(T::zero()));
                    if let Some(ends) = straight {
                        let far = |x| off_axis(self.pull.get(), x - arc.centre).norm() - arc.least;
                        let held = in_wedge(ends, arc.centre, into);
                        let reads = held.into_iter().flatten().map(far);
                        over = over.min(reads.fold(beside, T::max));
                    }
                }
                if !within(over, self.band) {
                    return None;
                }
                most = Some(most.map_or(over, |most| most.max(over)).max(T::zero()));
            }
        }
        most
    }

    /// The face's cover; `None` where it has none.
    fn cover(&self, i: usize) -> Option<&Cover<T>> {
        let at = &self.faces[i];
        self.covers[i]
            // cover-reader: refuses — a line is shown clear of a face by the
            // face's cover, and a looser one shows less.
            .get_or_init(|| face_cover(at.body, at.face, self.band).ok())
            .as_ref()
    }

    /// How far about `x`, a point in the air between two faces, no other
    /// solid comes, from below: the nearest face. `None` where one solid is
    /// all there is.
    fn air_about(&self, x: Point3<T>) -> Option<T> {
        let site = Site::Point(x);
        let nearer = |least: Option<T>, i: usize| {
            let at = &self.faces[i];
            let Some(cover) = self.cover(i) else {
                return Some(T::zero());
            };
            // How near a face comes bounds the air, and a looser cover leaves
            // less of it.
            let rough = claimed(cover.nearest_from(&site));
            if least.is_some_and(|least| (rough - least).structure_positive()) {
                return least;
            }
            // Nor nearer than its whole surface.
            let under = at.shape.as_ref().and_then(|shape| shape.under(x));
            let off = under.map_or(T::zero(), |spot| claimed((spot.at - x).norm()));
            let near = claimed(self.nearest(i, cover, &site)).max(off);
            Some(least.map_or(near, |least| least.min(near)))
        };
        self.several
            .then(|| (0..self.faces.len()).fold(None, nearer))
            .flatten()
    }

    /// The reader of points inside the face; `None` where nothing reads it.
    fn inside(&self, i: usize) -> Option<&Below<'a, T>> {
        let at = &self.faces[i];
        self.inside[i]
            .get_or_init(|| {
                let shape = at.shape.as_ref()?;
                let view = at.body.proven_face(at.face);
                Some(Below::new(at.body, view, shape, self.cover(i)?, self.band))
            })
            .as_ref()
    }
}

/// The box of all that lines along the pull through `boxed` meet, in the
/// scene's axes.
fn column(boxed: &Aabb) -> Aabb {
    Aabb {
        min_x: f64::NEG_INFINITY,
        max_x: f64::INFINITY,
        ..*boxed
    }
}

/// **The ends of what of the straight line from `a` to `b` is in a wedge**:
/// where it is on the side of `apex` that each of `into` goes to. `None`
/// where nothing of it is.
///
/// How far it is into the wedge past either side of it changes evenly along
/// the line, so what is in runs from where the last one that rises passes
/// zero to where the first one that falls does. One that does neither, or
/// may not, takes nothing off unless all of the line is out by it.
fn in_wedge<T: geom_brep::ScalarLanes>(
    [a, b]: [Point3<T>; 2],
    apex: Point3<T>,
    into: [Vec3<T>; 2],
) -> Option<[Point3<T>; 2]> {
    let (mut from, mut to) = (T::zero(), T::one());
    for way in into {
        let [first, last] = [a, b].map(|x| (x - apex).dot(way));
        if (-first.max(last)).structure_positive() {
            return None;
        }
        if let Some(at) = quotient(-first, last - first) {
            from = from.max(at);
        } else if let Some(at) = quotient(first, first - last) {
            to = to.min(at);
        }
    }
    let ends = [from, to].map(|t| a + (b - a) * t.max(T::zero()).min(T::one()));
    (!(from - to).structure_positive()).then_some(ends)
}

/// How far two ranges overlap: no more than either is wide.
fn depth<T: Real>((lo, hi): (T, T), (low, high): (T, T)) -> T {
    let over = (hi - low).min(high - lo);
    over.min(hi - lo).min(high - low).max(T::zero())
}

/// Which way lines are followed, and by which faces one may leave the
/// material and enter it again.
struct Search<'s, 'a, T: Real> {
    scene: &'s Scene<'a, T>,
    pull: UnitVec3<T>,
    /// Whether that is the way the scene's pull is.
    up: bool,
    leaves: &'s [bool],
    enters: &'s [bool],
}

// bounds: at-rest — 2026-12-26, as `proven`
impl<T: CertifiedPolicy + CertifiedBounds> Search<'_, '_, T> {
    /// Beside each edge between a face that lines leave by and one that
    /// they enter by.
    fn beside_folds(&self, body: &Body<T>) -> Option<Undercut<T>> {
        let places: BTreeMap<FaceKey, usize> = (self.scene.faces.iter().enumerate())
            .map(|(i, at)| (at.face, i))
            .collect();
        let place = |face: FaceKey| places.get(&face).copied();
        body.edges().find_map(|(edge, record)| {
            let sides = crate::readback::edge_sides_of(body, edge, record);
            let sides = [sides.plus.face, sides.minus.face];
            let [Some(plus), Some(minus)] = sides.map(place) else {
                return None;
            };
            let (from, to, forward) = if self.leaves[plus] && self.enters[minus] {
                (plus, minus, T::one())
            } else if self.leaves[minus] && self.enters[plus] {
                (minus, plus, -T::one())
            } else {
                return None;
            };
            if from == to {
                return None;
            }
            let curve = body.proven_edge(edge).certified()?;
            let (t0, t1) = curve.params();
            (0..PLACES).find_map(|k| {
                let t = T::station(t0, t1, 2 * k + 1, 2 * PLACES);
                let (x, along) = curve.carrier().ders1(t);
                self.beside(edge, x, along * forward, (from, to))
            })
        })
    }

    /// Beside the fold at `x` of `edge`, which `from` has on its left
    /// `along` it.
    fn beside(
        &self,
        edge: EdgeKey,
        x: Point3<T>,
        along: Vec3<T>,
        (from, to): (usize, usize),
    ) -> Option<Undercut<T>> {
        let half = T::from_f64(0.5);
        let shape = self.scene.faces[from].shape.as_ref()?;
        let foot = shape.under(x)?;
        let into = Square::of(self.outward(from, &foot), along)?.aside();
        // The air is between the two where the face lines leave by goes
        // off on the outer side of the other.
        let over = self.scene.faces[to].shape.as_ref()?.under(x)?;
        if !into.dot(self.outward(to, &over)).structure_positive() {
            return None;
        }
        let room = [from, to].map(|i| self.scene.inside(i).map(|face| face.room_off(edge, x)));
        let [Some(room), Some(beyond)] = room else {
            return None;
        };
        let mut off = room * half;
        for _ in 0..HALVINGS {
            let y = x + into * off;
            off = off * half;
            if let Some((_, to_point, found)) = self.line_near(from, y, &[to]) {
                if found.is_some() {
                    return found;
                }
                // Where the line comes to the other face past the middle of
                // it, start as much nearer the fold.
                let gone = (to_point - x).norm();
                if let Some(back) = quotient(beyond * half * off, gone) {
                    off = off.min(back + back);
                }
            }
        }
        None
    }

    /// Across each curved surface that lines both leave by and enter by.
    fn across_hollows(&self) -> Option<Undercut<T>> {
        let half = T::from_f64(0.5);
        let faces = self.scene.faces;
        (0..faces.len()).find_map(|from| {
            let shape = faces[from].shape.as_ref()?;
            if !self.leaves[from] || matches!(shape, Shape::Flat { .. }) {
                return None;
            }
            let mates: Vec<usize> = (0..faces.len())
                .filter(|&to| self.enters[to] && faces[to].surface == faces[from].surface)
                .collect();
            if mates.is_empty() {
                return None;
            }
            let e = self.pull.get() * faces[from].outward;
            self.scene.inside(from)?.sought(e).find_map(|start| {
                let mut y = start;
                for _ in 0..HALVINGS {
                    let (at, to, found) = self.line_near(from, y, &mates)?;
                    if found.is_some() {
                        return found;
                    }
                    // The silhouette is under the middle of the chord.
                    let turn = shape.under(at + (to - at) * half)?;
                    y = at + (turn.at - at) * half;
                }
                None
            })
        })
    }

    /// Where the shadow of a face that lines leave by overlaps that of one
    /// farther on that they enter by.
    fn under_shadows(&self) -> Option<Undercut<T>> {
        let (scene, faces) = (self.scene, self.scene.faces);
        let mut below: Vec<(usize, Vec<usize>)> = Vec::new();
        let inside = (0..faces.len()).find_map(|from| {
            let over = self.leaves[from].then(|| self.over(from))?;
            if over.is_empty() {
                return None;
            }
            let e = self.pull.get() * faces[from].outward;
            let mut sought = scene.inside(from)?.sought(e);
            let found = sought.find_map(|y| self.up_from(from, y, &over));
            below.push((from, over));
            found
        });
        // Either way along the pull a crossing is the same.
        if inside.is_some() || !self.up {
            return inside;
        }
        let each = (CROSSINGS / below.len().max(1)).max(CROSSINGS_EACH);
        below.iter().find_map(|(from, over)| {
            let mut left = each;
            (over.iter()).find_map(|&to| self.at_crossings((*from, to), &mut left))
        })
    }

    /// The faces that lines enter by whose shadows may overlap that of
    /// `from` farther on: all but those that the first strips part, since a
    /// line tried for nothing costs less than the other ways of parting two.
    fn over(&self, from: usize) -> Vec<usize> {
        let scene = self.scene;
        let enough = scene.band.zero_width().at::<T>();
        let mut over = scene.beyond(from, self.up);
        over.retain(|&to| {
            if !self.enters[to] || to == from {
                return false;
            }
            scene.make_ready([from, to]);
            read_candidate(SHADOWS, [from, to], || {
                let both = scene.overlap([from, to], Parting::Strips(enough));
                let clear = both.is_some_and(|both| within(both, scene.band));
                let read = if clear {
                    CandidateRead::Clear
                } else {
                    CandidateRead::Unread
                };
                (read, !clear)
            })
        });
        over
    }

    /// The undercut on the line through the point of `from` under `y`, by
    /// one of the faces `over` it.
    fn up_from(&self, from: usize, y: Point3<T>, over: &[usize]) -> Option<Undercut<T>> {
        let start = self.scene.faces[from].shape.as_ref()?.under(y)?.at;
        if ![start.x, start.y, start.z]
            .into_iter()
            .all(is_finite_length)
        {
            return None;
        }
        let mut on = self.scene.on_ray(start, self.up);
        on.retain(|to| over.contains(to));
        if on.is_empty() {
            return None;
        }
        self.line_near(from, start, &on)?.2
    }

    /// Beside where the edges of two faces' shadows cross, at no more
    /// crossings than are `left`.
    fn at_crossings(&self, (from, to): (usize, usize), left: &mut usize) -> Option<Undercut<T>> {
        if *left == 0 {
            return None;
        }
        let half = T::from_f64(0.5);
        let pull = self.pull.get();
        let shape = self.scene.faces[from].shape.as_ref()?;
        let [own, other] = [from, to].map(|i| &self.scene.outline(i).chords);
        let [(boxes, _), (_, tree)] = [from, to].map(|i| self.scene.chords(i));
        let mut pairs = own.iter().zip(boxes).flat_map(|(a, boxed)| {
            let near = tree.searched(SHADOWS, &column(boxed));
            near.into_iter().map(move |k| (a, &other[k]))
        });
        pairs.find_map(|(&(edge, [a, a1]), &(over, [b, b1]))| {
            // Beside an edge of both the two are one fold.
            if edge == over {
                return None;
            }
            let [u, v] = [a1 - a, b1 - b].map(|way| off_axis(pull, way));
            let turn = u.cross(v).dot(pull);
            // Two that run alike cross nowhere to say.
            quotient(T::one(), turn.abs())?;
            let gone = (b - a).cross(v).dot(pull) / turn;
            let other = (b - a).cross(u).dot(pull) / turn;
            let off = [gone, other, T::one() - gone, T::one() - other];
            if off.into_iter().any(|x| (-x).structure_positive()) {
                return None;
            }
            *left = left.checked_sub(1)?;
            let x = a + (a1 - a) * gone;
            let mut step = u.norm().min(v.norm()) * half;
            let [u, v] = [Square::of(pull, u)?.along(), Square::of(pull, v)?.along()];
            for _ in 0..HALVINGS {
                step = step * half;
                for way in [u + v, u - v, v - u, -(u + v)] {
                    let line = x + way * step;
                    // The face where that line meets it.
                    let on = roots(shape, line, self.pull, self.scene.band);
                    let found = on
                        .into_iter()
                        .flatten()
                        .find_map(|root| self.up_from(from, line + pull * root, &[to]));
                    if found.is_some() {
                        return found;
                    }
                }
            }
            None
        })
    }

    /// **The line from the point of `from` under `y` to the next of the
    /// faces `to`'s surfaces**: where it leaves, where it comes to that
    /// surface, and the undercut where the two are one. `None` where the
    /// line leaves nothing there, or comes to none of them.
    #[allow(clippy::type_complexity)]
    fn line_near(
        &self,
        from: usize,
        y: Point3<T>,
        to: &[usize],
    ) -> Option<(Point3<T>, Point3<T>, Option<Undercut<T>>)> {
        let faces = self.scene.faces;
        let start = faces[from].shape.as_ref()?.under(y)?;
        let sine = self.outward(from, &start).dot(self.pull.get());
        if !sine.structure_positive() {
            return None;
        }
        let mut next = None;
        for &i in to {
            let shape = faces[i].shape.as_ref()?;
            let Some(met) = roots(shape, start.at, self.pull, self.scene.band) else {
                continue;
            };
            for gap in met {
                if !past(gap, self.scene.band) {
                    continue;
                }
                let end = start.at + self.pull.get() * gap;
                next.get_or_insert(end);
                let found = self.undercut_at((from, &start), (i, end), gap);
                if found.is_some() {
                    return Some((start.at, end, found));
                }
            }
        }
        next.map(|end| (start.at, end, None))
    }

    /// **The undercut from `start` on one face to `end`, `gap` along the
    /// line, on another**, where all that makes it one is shown.
    fn undercut_at(
        &self,
        (from, start): (usize, &Spot<T>),
        (to, end): (usize, Point3<T>),
        gap: T,
    ) -> Option<Undercut<T>> {
        let (faces, band) = (self.scene.faces, self.scene.band);
        // A line across a hollow goes far past the face before it lands.
        if !self.scene.may_hold(from, start.at) || !self.scene.may_hold(to, end) {
            return None;
        }
        let landed = faces[to].shape.as_ref()?.under(end)?;
        // The root is the surface's, to well under ε.
        if !within((landed.at - end).norm(), band) {
            return None;
        }
        let leaving = self.outward(from, start).dot(self.pull.get());
        let entering = -self.outward(to, &landed).dot(self.pull.get());
        if !entering.structure_positive() {
            return None;
        }
        let half = gap * T::from_f64(0.5);
        let mut crossed = gap;
        // How near its edges the point is costs less to read than where in the
        // face it is.
        for (i, spot, sine) in [(from, start, leaving), (to, &landed, entering)] {
            let face = self.scene.inside(i)?;
            crossed = crossed.min(aside(spot, sine, face.clearance(spot.at).min(half)));
            if !past(crossed, band) || !face.holds(spot.at) {
                return None;
            }
        }
        if !self.clear(start.at, gap, [from, to]) {
            return None;
        }
        let air = self.scene.air_about(start.at + self.pull.get() * half);
        let reach = air.map_or(crossed, |air| crossed.min(air));
        if !past(reach, band) {
            return None;
        }
        Some(Undercut {
            leaves: faces[from].face,
            from: start.at,
            enters: faces[to].face,
            to: end,
            gap,
            reach,
        })
    }

    /// The outward normal of a face at a point of its surface.
    fn outward(&self, i: usize, spot: &Spot<T>) -> Vec3<T> {
        spot.normal * self.scene.faces[i].outward
    }

    /// **Whether the line from `start` to `gap` farther on meets nothing
    /// between**, and runs in the air: `ends` are the faces it starts and
    /// ends on.
    fn clear(&self, start: Point3<T>, gap: T, ends: [usize; 2]) -> bool {
        let (faces, band) = (self.scene.faces, self.scene.band);
        let line = Line {
            origin: start,
            dir: self.pull,
        };
        let shut = |i: usize| {
            let clear = self.scene.cover(i).is_some_and(|cover| {
                let (lo, hi) = cover.range_along(start, self.pull.get());
                let beside = cover.distance_range(&Site::Line(line)).0;
                [lo - gap, -hi, beside]
                    .into_iter()
                    .any(|apart| apart.structure_positive())
            });
            if clear {
                return false;
            }
            let Some(shape) = &faces[i].shape else {
                return true;
            };
            if misses(shape, start, self.pull, gap) {
                return false;
            }
            let Some(roots) = roots(shape, start, self.pull, band) else {
                return true;
            };
            // A face's crossing within K·ε of the start or the end that is on
            // it is that one: it leans there by more than it can turn back in
            // so little.
            let on = |end: usize| i == ends[end];
            let near = |x: T| (band.escalate_width().at::<T>() - x.abs()).structure_positive();
            let off = |root: T| {
                let x = start + self.pull.get() * root;
                // cover-reader: refuses — a crossing of the surface is off
                // the face only where it is decided out of it.
                placement_in_face(faces[i].body, faces[i].face, x, band)
                    == Some(crate::contain::FaceContainment::Out)
            };
            !roots.into_iter().all(|root| {
                (-root).structure_positive()
                    || (root - gap).structure_positive()
                    || (on(0) && near(root))
                    || (on(1) && near(root - gap))
                    || off(root)
            })
        };
        let met = self.scene.on_line(start, start + self.pull.get() * gap);
        if met.into_iter().any(shut) {
            return false;
        }
        // Nothing between, so the middle stands for all of it.
        let body = faces[ends[0]].body;
        !self.scene.several || {
            let middle = start + self.pull.get() * (gap * T::from_f64(0.5));
            let read = settled(|| crate::point_in_solid(body, middle, band, self.scene.tol));
            read == Some(crate::SolidContainment::Out)
        }
    }
}

/// **How far aside a line can move, any way, and still cross the face where
/// it leans by `sine` or nearly**, going no more than `room` along the face
/// from `spot`: `room` is no more than the face goes on.
fn aside<T: geom_brep::ScalarLanes>(spot: &Spot<T>, sine: T, room: T) -> T {
    // Half way to a cone's axis the surface bends up to twice as much.
    let (room, bends) = match spot.ruling {
        Some((_, off)) => (room.min(off * T::from_f64(0.5)), spot.bends + spot.bends),
        None => (room, spot.bends),
    };
    let Some(long) = quotient(room * sine, sine + bends * room) else {
        return T::zero();
    };
    claimed(sine * long - T::from_f64(0.5) * bends * long.powi(2))
}

/// **The surface's equation along the line from `x`**: `c + b·t + a·t²` is
/// zero where they meet. `None` for a torus, whose is a quartic.
fn along<T: geom_brep::ScalarLanes>(shape: &Shape<T>, x: Point3<T>, d: Vec3<T>) -> Option<[T; 3]> {
    let two = T::from_f64(2.0);
    Some(match shape {
        Shape::Flat { origin, normal } => [(x - *origin).dot(*normal), d.dot(*normal), T::zero()],
        Shape::Ruled(ruled) => {
            let w = x - ruled.base;
            let (out, over) = (off_axis(ruled.axis, w), off_axis(ruled.axis, d));
            let (up, rise) = (w.dot(ruled.axis), d.dot(ruled.axis));
            let (cos, sin) = (ruled.cos.powi(2), ruled.sin.powi(2));
            [
                (out.norm_squared() - ruled.radius.powi(2)) * cos - up.powi(2) * sin,
                two * (out.dot(over) * cos - up * rise * sin),
                over.norm_squared() * cos - rise.powi(2) * sin,
            ]
        }
        Shape::Sphere { centre, radius } => {
            let w = x - *centre;
            [
                w.norm_squared() - radius.powi(2),
                two * w.dot(d),
                d.norm_squared(),
            ]
        }
        Shape::Ring { .. } => return None,
    })
}

/// Whether the line from `x` certainly comes to no point of the surface
/// for `long`: the equation does not move as far as it is from zero.
fn misses<T: geom_brep::ScalarLanes>(
    shape: &Shape<T>,
    x: Point3<T>,
    pull: UnitVec3<T>,
    long: T,
) -> bool {
    along(shape, x, pull.get()).is_some_and(|[c, b, a]| {
        (c.abs() - b.abs() * long - a.abs() * long.powi(2)).structure_positive()
    })
}

/// **Where the line from `x` along `pull` meets a torus about the pull**,
/// to well under ε, by its height over the middle plane; `None` where this
/// does not tell, or the pull is farther off the axis than a line is known
/// to enter once from.
///
/// The door that reads any line of a torus tells nothing of one that is off
/// the axis by about ε over the torus's size: its quartic is there neither
/// even nor clear of it.
fn roots_about<T: geom_brep::ScalarLanes>(
    frame: &geom::Frame<T>,
    (major, minor): (T, T),
    x: Point3<T>,
    pull: UnitVec3<T>,
    band: Band,
) -> Option<Vec<T>> {
    let axis = frame.axis();
    if !entered_once((major, minor), axis, pull) {
        return None;
    }
    // The torus is the same with its axis turned over.
    let axis = if axis.dot(pull.get()).structure_positive() {
        axis
    } else {
        -axis
    };
    let steep = quotient(T::one(), axis.dot(pull.get()))?;
    let from = x - frame.origin();
    let level = -from.dot(axis) * steep;
    // From the axis, `z` over the middle plane.
    let out = |z: T| off_axis(axis, from + pull.get() * (level + z * steep)).norm();
    let middle = out(T::zero()) - major;
    let tilt = off_axis(axis, pull.get()).norm() * steep;
    if (middle.abs() - tilt * minor - minor).structure_positive() {
        return Some(Vec::new());
    }
    // Inside the tube in the middle plane, it entered below and leaves above.
    if !(minor - middle.abs()).structure_positive() {
        return None;
    }
    let small = band.zero_width().at::<T>() / T::from_f64(256.0);
    let meets = |way: T| {
        let mut z = T::zero();
        for _ in 0..CLOSINGS {
            let w = out(z) - major;
            let high = minor.powi(2) - w.powi(2);
            if !high.structure_positive() {
                return None;
            }
            let next = way * high.sqrt();
            // It moves by less than half of what `z` does from here on.
            let closing = next.abs() - w.abs() * tilt * T::from_f64(4.0);
            if closing.structure_positive() && (small - (next - z).abs()).structure_positive() {
                return Some(level + next * steep);
            }
            z = next;
        }
        None
    };
    Some(vec![meets(-T::one())?, meets(T::one())?])
}

/// **Where the line from `x` along `pull` meets a whole surface**, each as
/// how far along; `None` where that is not certain.
fn roots<T: geom_brep::ScalarLanes>(
    shape: &Shape<T>,
    x: Point3<T>,
    pull: UnitVec3<T>,
    band: Band,
) -> Option<Vec<T>> {
    let half = T::from_f64(0.5);
    match shape {
        Shape::Ring {
            frame,
            major,
            minor,
        } => {
            if let Some(found) = roots_about(frame, (*major, *minor), x, pull, band) {
                return Some(found);
            }
            let line = Line {
                origin: x,
                dir: pull,
            };
            let axis = Line {
                origin: frame.origin(),
                dir: frame.axis_unit(),
            };
            let read = settled(|| line_torus_roots(line, axis, *major, *minor, band))?;
            Some(match read {
                Roots::Certified(found) => found.roots().to_vec(),
                Roots::Miss => Vec::new(),
            })
        }
        Shape::Flat { .. } => {
            let [c, b, _] = along(shape, x, pull.get())?;
            Some(vec![-c * b * quotient(T::one(), b.powi(2))?])
        }
        Shape::Ruled(_) | Shape::Sphere { .. } => {
            let [c, b, a] = along(shape, x, pull.get())?;
            if !a.abs().structure_positive() {
                return None;
            }
            let b = b * half;
            let inside = b.powi(2) - a * c;
            if (-inside).structure_positive() {
                return Some(Vec::new());
            }
            // Its sign is enough here, as near a tangent as it can be read:
            // `geom_brep`'s doors for a line and a quadric refuse one that is
            // within the band of touching.
            let crossed = inside.structure_positive();
            crossed.then(|| quadratic_roots(a, b, c, inside).to_vec())
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::lean::direction;

    /// The prism under the outline, a tenth deep.
    fn slab(outline: &[(f64, f64)]) -> crate::AtRestBody<f64> {
        use crate::test_support::{FaceGeometry, describe_as_intersections, finished, prism_ops};
        let tol = Tol::witness();
        let mut body = Body::<f64>::new();
        let at = Point3::new;
        let deep = (-0.1, 0.0);
        prism_ops(&mut body, outline, deep, at, FaceGeometry::Certified, tol);
        describe_as_intersections(&mut body, tol);
        finished("a slab", body, tol)
    }

    /// **A point in from the hull's edge by less than an edge comes in is no
    /// proof that a face stands beside the hull**: the one face covers all of
    /// the other but a bow along its side that is `0.4ε` deep, seen along the
    /// pull, and hundreds of ε wide on the face.
    #[test]
    fn a_bow_left_out_does_not_part_two_faces() {
        let (tol, sine) = (Tol::witness(), 0.001);
        let band = Band::linear(tol).unwrap();
        let bow = 0.4 * band.zero() / sine;
        let sides = 13;
        let mut bowed: Vec<(f64, f64)> = (0..=sides)
            .map(|k| 2.0 * f64::from(k) / f64::from(sides) - 1.0)
            .map(|x| (x, -bow * (1.0 - x * x)))
            .collect();
        bowed.extend([(1.0, 1.0), (-1.0, 1.0)]);
        let square = slab(&[(-1.0, 0.0), (1.0, 0.0), (1.0, 1.0), (-1.0, 1.0)]);
        let pull = UnitVec3::along(Vec3::new(0.0, 1.0, sine));
        let up = |at: &Leaning<'_, f64>| {
            let spot = at.shape.as_ref()?.under(Point3::new(0.0, 0.5, 0.0))?;
            Some(spot.normal.z * at.outward)
        };
        let is_top = |at: &Leaning<'_, f64>| up(at).is_some_and(|up| up > 0.5);
        // Whichever corner a face's points are sought from first.
        for _ in 0..bowed.len() {
            bowed.rotate_left(1);
            let bowed = slab(&bowed);
            let faces = [&square, &bowed].map(|body| {
                let mut faces = leanings(body, pull, band).into_iter();
                faces.find(is_top).unwrap()
            });
            let scene = Scene::of(&faces, pull, (band, tol));
            let depth = scene.rim_depth(0, 1, 0.0);
            assert!(depth.is_none(), "{depth:?} of {bow}");
        }
    }

    /// **The edges of a face say what its shadow is only of a plane**: a round
    /// one can turn over between them.
    #[test]
    fn only_a_planes_shadow_is_read_by_its_edges() {
        use crate::test_support_fixtures::{cone_cap, seamless_drum};
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let up = UnitVec3::along(Vec3::new(0.0, 0.0, 1.0));
        let drum = seamless_drum::<f64>(0.7, 1.0, tol);
        let (cone, _) = cone_cap(0.5, 1.0, tol);
        for body in [&drum, &cone] {
            let faces = leanings(body, up, band);
            let scene = Scene::of(&faces, up, (band, tol));
            for (i, at) in faces.iter().enumerate() {
                let flat = matches!(at.shape, Some(Shape::Flat { .. }));
                assert_eq!(scene.sides(i).is_some(), flat, "face {i}");
            }
        }
    }

    /// **How far a face turns over past its edges is added to how far they
    /// come into the hull**, and the two are read together at ε.
    #[test]
    fn what_goes_past_the_edges_is_added_to_what_they_come_in() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let eps = band.zero();
        let pull = UnitVec3::along(Vec3::new(0.0, 0.0, 1.0));
        let left = slab(&[(-1.0, 0.0), (0.4 * eps, 0.0), (0.4 * eps, 1.0), (-1.0, 1.0)]);
        let right = slab(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
        let read = |past: f64| {
            let mut faces = [&left, &right].map(|body| {
                let mut faces = leanings(body, pull, band).into_iter();
                let is_top = |at: &Leaning<'_, f64>| {
                    matches!(&at.shape, Some(Shape::Flat { normal, .. })
                        if normal.z * at.outward > 0.5)
                };
                faces.find(is_top).unwrap()
            });
            faces[0].past_edges = Some(past * eps);
            let scene = Scene::of(&faces, pull, (band, tol));
            scene.rim_depth(0, 1, 0.0).map(|depth| depth / eps)
        };
        for past in [0.0, 0.3, 0.5] {
            let depth = read(past).unwrap();
            assert!((depth - 0.4 - past).abs() < 0.01, "{depth} with {past}");
        }
        assert_eq!(read(0.7), None);
    }

    /// **No point of a circle is nearer its middle, seen along the pull, than
    /// an arc of it is said to be**, however the circle leans, and one of a
    /// whole circle is as near.
    #[test]
    fn an_arc_seen_askew_is_as_near_its_middle_as_it_says() {
        use crate::test_support::seamless_drum;
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let body = seamless_drum::<f64>(0.7, 1.0, tol);
        for lean in [0.0, 0.1, 0.7, 1.4] {
            let pull = UnitVec3::along(Vec3::new(f64::sin(lean), 0.0, f64::cos(lean)));
            let faces = leanings(&body, pull, band);
            let scene = Scene::of(&faces, pull, (band, tol));
            let mut read = 0;
            for (i, at) in faces.iter().enumerate() {
                let bounds = scene.outline(i).bounds.as_ref().unwrap();
                let edges = body.proven_face(at.face).edge_set();
                for (bound, edge) in bounds.iter().zip(edges) {
                    let curve = body.proven_edge(edge).certified().unwrap();
                    let (t0, t1) = curve.params();
                    for (arc, _) in &bound.arcs {
                        let nearest = (0..=1000)
                            .map(|k| curve.carrier().eval(t0 + (t1 - t0) * f64::from(k) / 1e3))
                            .map(|x| crate::lean::off_axis(pull.get(), x - arc.centre).norm())
                            .fold(f64::INFINITY, f64::min);
                        let apart = nearest - arc.least;
                        assert!((-1e-12..1e-4).contains(&apart), "{apart} at {lean}");
                        read += 1;
                    }
                }
            }
            assert!(read >= 8, "{read} at {lean}");
        }
    }

    /// **No line along a pull that is near enough a torus's axis enters it
    /// twice**, and one along a pull farther off does: counted by the change
    /// of sign along each line, most of them close by where the tube is
    /// upright.
    #[test]
    fn a_line_near_a_toruss_axis_enters_it_once() {
        let entries = |major: f64, minor: f64, t: f64, (x, y): (f64, f64)| {
            let inside = |z: f64| {
                let q = (x + z * t).hypot(y);
                (q - major).powi(2) + z * z < minor * minor
            };
            let at = |k: i32| inside(minor * 1.01 * f64::from(k) / 400.0);
            (-400..400).filter(|&k| !at(k) && at(k + 1)).count()
        };
        let axis = Vec3::new(0.0, 0.0, 1.0);
        for major in [1.02_f64, 1.2, 2.0, 5.0] {
            // The farthest that is let through, and well past any that is.
            let t = MOST_LEAN.min(((major - 1.0) / HOLE_OVER_LEAN).sqrt());
            let once =
                |t: f64| entered_once((major, 1.0), axis, UnitVec3::along(Vec3::new(t, 0.0, 1.0)));
            assert!(once(t * 0.999) && !once(t * 1.001), "{major}");
            let most = |t: f64| {
                let ring = [major - 1.0, major + 1.0].into_iter().flat_map(|edge| {
                    (-20..=20).map(move |k| edge + f64::from(k) * 0.01 * t.min(1.0))
                });
                let across = (0..40).map(|k| f64::from(k) * (major + 1.0) / 40.0);
                ring.chain(across)
                    .flat_map(|q| {
                        (0..16).map(move |k| {
                            let turn = core::f64::consts::TAU * f64::from(k) / 16.0;
                            (q * turn.cos(), q * turn.sin())
                        })
                    })
                    .map(|at| entries(major, 1.0, t, at))
                    .max()
            };
            assert_eq!(most(t * 0.999), Some(1), "{major}");
            assert_eq!(most(6.0 * major), Some(2), "{major}");
        }
    }

    /// A torus about `z`, its tube's radius 1, and a pull `tan` off its axis
    /// toward `turn`.
    fn leant(tan: f64, turn: f64) -> UnitVec3<f64> {
        UnitVec3::along(Vec3::new(tan * turn.cos(), tan * turn.sin(), 1.0))
    }

    /// **A line near a torus's axis is met where the tube is**, along the
    /// axis and against it, at every tilt from far below ε to the farthest.
    #[test]
    fn a_line_near_a_toruss_axis_meets_it_where_the_tube_is() {
        let origin = Point3::new(0.2, -0.1, 0.3);
        let [x, z] = [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0)];
        let frame = geom::Frame::new(origin, z, x);
        let band = Band::linear(Tol::witness()).unwrap();
        let mut read = 0;
        for tan in [0.0, 1e-13, 1e-10, 1e-8, 1e-6, 1e-3, 0.1, 0.29] {
            for k in 0..24 {
                let turn = f64::from(k);
                let q = 2.15 + 0.13 * f64::from(k % 13);
                let x = origin + Vec3::new(q * turn.cos(), q * turn.sin(), 0.4 * turn.sin());
                for pull in [leant(tan, 0.4), -leant(tan, 0.4)] {
                    let Some(met) = roots_about(&frame, (3.0, 1.0), x, pull, band) else {
                        continue;
                    };
                    assert_eq!(met.len(), 2, "{tan} {k}");
                    for root in met {
                        let on = x + pull.get() * root - origin;
                        let off = (on.x.hypot(on.y) - 3.0).hypot(on.z) - 1.0;
                        // As far along the line as the surface is off it.
                        assert!(
                            off.abs() < 1e-2 * band.zero_width().at::<f64>(),
                            "{tan} {k}: {off}"
                        );
                    }
                    read += 1;
                }
            }
        }
        assert!(read > 300, "{read} lines were read");
    }

    /// **A torus leans with a pull only inside the spans said**, and they are
    /// half a turn and the tilt at either end: every point round the tube,
    /// over its whole length.
    #[test]
    fn a_torus_leans_only_in_the_spans_said() {
        use core::f64::consts::{PI, TAU};
        for tan in [0.0, 1e-3, 0.1, 0.29] {
            for (lo, hi) in [(-PI, PI), (-0.3, 0.9), (2.0, 4.0), (5.0, 7.5), (-7.0, -5.0)] {
                for axis in [1.0, -1.0].map(|z| Vec3::new(0.0, 0.0, z)) {
                    let pull = leant(tan, 0.4);
                    let spans = leaning_spans(ParamWindow::new(lo, hi), axis, pull);
                    let ends: Vec<_> = spans.iter().map(ArcWindow::span).collect();
                    let long: f64 = ends.iter().map(|(a, b)| b - a).sum();
                    assert!(long < PI + 2.0 * tan + 1e-12, "{long}");
                    for k in 0..=400 {
                        let v = lo + (hi - lo) * f64::from(k) / 400.0;
                        let leans = (0..48).any(|j| {
                            let round = TAU * f64::from(j) / 48.0 + 0.4;
                            let out = Vec3::new(round.cos(), round.sin(), 0.0);
                            let normal = (out * v.cos() + Vec3::new(0.0, 0.0, v.sin())) * axis.z;
                            normal.dot(pull.get()) > 1e-12
                        });
                        let held = ends.iter().any(|&(a, b)| a - 1e-9 <= v && v <= b + 1e-9);
                        assert!(held || !leans, "{tan} {axis:?} {v}: {ends:?}");
                    }
                }
            }
        }
    }

    /// **Every line within [`aside`] of one crosses the surface within the
    /// room it was given, and leans the same way there**: read on a plane, a
    /// ball, a rod and cones, at every slant, by the crossing itself.
    #[test]
    fn a_line_moved_aside_still_crosses_nearby() {
        let origin = Point3::new(0.0, 0.0, 0.0);
        let axis = Vec3::new(0.0, 0.0, 1.0);
        let ruled = |radius: f64, gamma: f64| {
            Shape::Ruled(crate::lean::Ruled {
                base: origin,
                axis,
                radius,
                sin: gamma.sin(),
                cos: gamma.cos(),
                cone: gamma > 0.0,
            })
        };
        let shapes = [
            Shape::Flat {
                origin,
                normal: axis,
            },
            Shape::Sphere {
                centre: origin,
                radius: 1.0,
            },
            ruled(1.0, 0.0),
            ruled(0.0, 0.05),
            ruled(0.0, 0.7),
            ruled(0.0, 1.4),
        ];
        let band = Band::linear(Tol::witness()).unwrap();
        let turns = |n: u32| {
            (0..n).map(move |k| core::f64::consts::TAU * (f64::from(k) + 0.3) / f64::from(n))
        };
        let mut read = 0;
        for shape in &shapes {
            let spot = shape.under(Point3::new(0.8, 0.1, 0.6)).unwrap();
            let [u, v] = {
                let u = direction(off_axis(spot.normal, axis + Vec3::new(1.0, 0.0, 0.0))).unwrap();
                [u, spot.normal.cross(u)]
            };
            for sine in [0.01_f64, 0.1, 0.5, 0.9, 1.0] {
                for way in turns(12) {
                    let level = (1.0 - sine * sine).max(0.0).sqrt();
                    let pull = spot.normal * sine + (u * way.cos() + v * way.sin()) * level;
                    let pull = UnitVec3::along(pull);
                    let [a, b] = {
                        let a = direction(off_axis(pull.get(), u + v * 0.3 + spot.normal * 0.1));
                        let a = a.unwrap();
                        [a, pull.get().cross(a)]
                    };
                    for room in [1e-3, 0.1, 1.0, 10.0] {
                        let by = aside(&spot, sine, room) * 0.999;
                        assert!(by > 0.0);
                        for turn in turns(12) {
                            let x = spot.at + (a * turn.cos() + b * turn.sin()) * by;
                            let met = roots(shape, x, pull, band).unwrap();
                            let crossed = met.into_iter().any(|t| {
                                let end = x + pull.get() * t;
                                let there = shape.under(end).unwrap();
                                (end - spot.at).norm() <= room && there.normal.dot(pull.get()) > 0.0
                            });
                            assert!(crossed, "{sine} {way} {room} {turn}: {by}");
                            read += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(read, 6 * 5 * 12 * 4 * 12);
    }

    /// **What of a line [`in_wedge`] gives is all that the line's own points
    /// show to be in it**, and no more of it where it reads numbers: counted
    /// at points along it, for wedges and lines every way round.
    #[test]
    fn the_part_of_a_line_in_a_wedge_is_where_its_points_are() {
        let point = |x: f64, y: f64| Point3::new(x, y, 0.3);
        let apex = point(0.2, -0.1);
        let about = |k: i32, r: f64| {
            let t = core::f64::consts::TAU * (f64::from(k) + 0.21) / 11.0;
            apex + Vec3::new(t.cos(), t.sin(), 0.0) * r
        };
        let (mut some, mut none) = (0, 0);
        for (k, wide) in (0..11).flat_map(|k| [0.2_f64, 1.0, 2.5].map(|wide| (k, wide))) {
            let from = 0.37 + f64::from(k);
            let into = [
                Vec3::new(-from.sin(), from.cos(), 0.0),
                Vec3::new((from + wide).sin(), -(from + wide).cos(), 0.0),
            ];
            for (i, j) in (0..11).flat_map(|i| (0..11).map(move |j| (i, j))) {
                let line = [about(i, 0.7), about(j, 1.3)];
                let read = in_wedge(line, apex, into);
                let lift = |x: Point3<f64>| x.map(geom_core::Interval::from_f64);
                let lifted = into.map(|way| way.map(geom_core::Interval::from_f64));
                let ranged = in_wedge(line.map(lift), lift(apex), lifted);
                let along = line[1] - line[0];
                let place = |x: Point3<f64>| (x - line[0]).dot(along) / along.dot(along);
                let (lo, hi) = read.map_or((1.0, 0.0), |[a, b]| (place(a), place(b)));
                let mut held = false;
                for step in 0..=200 {
                    let t = f64::from(step) / 200.0;
                    let x = line[0] + along * t;
                    let deep = into.map(|way| (x - apex).dot(way));
                    let deep = deep[0].min(deep[1]);
                    if deep.abs() < 1e-9 {
                        continue;
                    }
                    held |= deep > 0.0;
                    assert_eq!(deep > 0.0, lo <= t && t <= hi, "{k} {wide} {i} {j} at {t}");
                }
                assert!(!held || ranged.is_some(), "{k} {wide} {i} {j}");
                *(if held { &mut some } else { &mut none }) += 1;
            }
        }
        assert!(some > 500 && none > 500, "{some} and {none}");
    }
}
