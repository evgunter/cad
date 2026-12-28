//! **The E7 clearance engine's body-level half**: the inner subdivision
//! of two sets of faces' GEOMETRY domains, which answers a separation
//! bounded below, above or both as a trichotomy ([`Sweep`]), the two
//! bounds classified together in one subdivision. "What IS the minimum
//! separation" is a certified bracket ([`min_separation`]) no
//! evaluation asks: a clearance is a requirement, decided at its bounds.
//!
//! It reads a body, the proximity tree and the carriers, and nothing
//! else. Which document, node or parameter box a body came from is the
//! caller's: a [`Side`] carries a body and the faces in scope, no node
//! address, and a caller says itself whether the two sides are one body
//! ([`Sweep::run`]'s `same_body`). A side's body is read as it stands:
//! where the two sides are in two frames, each window's carrier is
//! mapped into the question's frame at the reading ([`Side::windows_at`],
//! `[placement.frame]`), and which part of a face a cell holds is read
//! off the face in its own coordinates, as each face's depths are
//! (`parted_in_depth`).
//!
//! The door is generic over the lane scalar and the arithmetic is not.
//! Every surface, curve and point the door reads is lifted through
//! [`Interval::from_certified`], and cells, enclosures, the funnelled
//! `d − c` and the bracket are interval arithmetic; at `T = Interval`
//! the lift keeps every bound, and a face any of whose lifted values
//! does not certify is refused (`window_of`). On a window that is a superset of its
//! face, the cells' and stations' point-in-face decisions run at `T`
//! ([`crate::cell_region`]); a window that IS its face (an iso-bounded
//! NURBS patch) asks neither door, since every cell and station of it
//! is on the face. Two faces' depths are read at `T` too, off their
//! covers (`parted_in_depth`).
//!
//! # Two questions, one subdivision
//!
//! One walk, and the difference is what it does with a cell pair (the
//! cut differs too: the injective arm halves by metric axes, cuts a
//! cell holding one of its face's reflex chart corners at that corner's line
//! (`cut_at`), a touching cell a few bands across holding one shared line
//! off that line's side of its middle (`shared_cut`), and splits a cell
//! against itself in three): the bound question DECIDES each
//! pair at a funnel site; the minimum question takes minima of
//! enclosure endpoints. Both drop the cells decided outside their faces.
//! Each entry point takes its readings in [`k_stats::unlogged`]'s scope
//! itself (audit row F41): a cell reading answers the question, never a
//! caller's log, so a caller keeps no scope of its own.
//!
//! **The sweep stops once every bound it asks is ANSWERED**: at the
//! first VERIFIED violation of a lower bound, or, for an upper bound
//! alone, at its first VERIFIED proof (a band runs on until its lower
//! bound is cleared or broken too). A cell pair the interval pass
//! classifies as answering is handed to the caller's verifier
//! ([`Candidate`]), and a verified pair is the deliverable: continuing
//! past one buys a bigger receipt and no more truth. What was on the
//! frontier when it stopped is counted [`CellReceipt::abandoned`] —
//! never folded into `refused`, which would be a claim that it was
//! tried. A candidate the verifier does not confirm is
//! [`EngineRefusal::WitnessUnverified`] (or, for an upper bound the box
//! decides in part only, [`EngineRefusal::BoxDependent`]).
//!
//! **What a refusal does to the walk is the question's.** The
//! injectivity question ends at its first FINDING, a verified crossing
//! or a refusal, and reports that one: the refusal names the two faces
//! of the cell pair it was made on, and the rest of the frontier is
//! abandoned as it is at a crossing. A metric bound keeps the first
//! refusal of each bound and reads on, so a definite violation still
//! outranks a pair met earlier that the band or a budget stopped.
//! Which finding is first is fixed by the walk's order
//! ([`Sweep::run`]).
//!
//! # Where a verdict is loose, stated at the door
//!
//! A verdict is loose in two places: the window, read one way, and a
//! face's part of a cell (a plane face's, a sphere cell's slivers at its
//! poles, or two faces on one sphere record read as one chart), read the
//! other.
//!
//! The inner subdivision runs over each face's **carrier window** — the
//! rectangle of surface parameters derived in `window_of`. A window
//! is a conservative SUPERSET of the face's trimmed region, and every
//! CELL of it [`crate::cell_region`] decides [`CellRegion::Outside`] is
//! discharged vacuously rather than classified. The door reads the
//! face's edges on their own carriers in model space and its point
//! door, on every carrier kind this engine admits, so the same rule
//! holds on a plane, a cylinder, a cone, a sphere and a torus. A cell
//! straddling the boundary, within `K · ε` of it, or one whose station
//! the point door does not place, is kept: the set the sweep covers
//! still contains the face. A NURBS face's window, and an approximated
//! face's (its fit being its geometry), is its knot domain, read the
//! same way, except where the face is the whole patch
//! (`iso_bounded_domain`): there the window is exact, its cells read
//! `Inside` and its stations are admitted with neither door asked
//! (`Region::Whole`).
//!
//! So the window's looseness runs one way, and it is the safe way for a
//! defect gate. `Holds` covers strictly more than the faces and is therefore
//! sound about them. A violation's candidate offers the verifier only
//! stations the faces' point doors place on the faces
//! ([`Candidate::on_face_stations`]), so a witness is a pair of face
//! points. What a `Holds` still covers beyond the faces is the cells the
//! door cannot decide: a band around each boundary that shrinks with the
//! cells, and the cells of a face whose point door does not read its
//! region. [`BoundReport::decided`] counts the cells and witness
//! stations the doors decided.
//!
//! **The second looseness runs the other way.** Under the injectivity
//! question, a pair the cells' own supports leave open is read once
//! more with each plane face's cell narrowed to the face's part of it
//! ([`parted_on_faces`], and in depth about a curved carrier's locus,
//! `parted_about_loci`): a cell holding a corner of its face holds the
//! carrier past the corner too, which may reach a face the face itself
//! stands clear of. That part is the injectivity arms' presentation of
//! the cell, cut to the face's side of a curve read alone across it
//! and clipped to the cell ([`crate::injective::plane_part_corners`]),
//! and a presentation
//! drops points of the face ([`crate::injective`]'s *The ε
//! concessions*): each within a few ulps,
//! in the chart, of a line the boundary is placed on, within the band
//! of a corner's other edge or of a vertex, or within `4ε` of a joint.
//! A sphere cell holding its face at most at its poles is read the same
//! way as its slivers there ([`crate::injective::sphere_pole_slivers`]):
//! its band is shown clear of the boundary's chart boxes with no slack,
//! and its station placed off the face by the point door, at the band.
//! So a pair this reading parts may hold face points that close to the
//! boundary which the hull it read leaves out, and the verdict leans
//! toward `Embedded` by that much: two faces whose dropped points come
//! within a few ε of each other may read parted. The pair is parted only
//! where the hulls' gap is decided `Positive` at the band
//! (`ClearanceRead::SupportGap`, `ClearanceRead::RadialGap`), so the faces'
//! true separation is that gap less those few ε. Nothing in this reading checks the
//! concessions: they are the presentation's, granted there, and a
//! touching pair's certificate leans on them the same way.
//!
//! Two faces that wear one sphere record are read last as one chart
//! ([`one_sphere`], [`crate::injective::one_sphere_meets_on_shared`]),
//! and that arm decides no gap: it shows the faces meet in the pair's
//! cells only beside an edge or at a pole both hold, and sets the reading
//! `Reading::Clear` on that alone. What it concedes there, all of it
//! within the band in metres, is that function's to say ("What it
//! concedes"). A touching pair of those faces that the departure splits is
//! certified on the same reading. Two faces that wear one torus record have a
//! reading of their own there: a pair the departure splits is certified where
//! the two cells' tube angles alone put them past the band apart
//! ([`one_torus`]), at `ClearanceRead::SelfGap`.
//!
//! # No ε here, and the funnelled compares
//!
//! Every decision goes through the one `k_stats` funnel at a named
//! predicate with a [`Margin`] door. The distance test decides at
//! five: `ClearanceRead::Margin` (how far `d` stands on the allowed side
//! of the bound, `d − c` for `≥` and `c − d` for `≤`, read one-sided:
//! [`Ask::reading_at`]) and
//! `ClearanceRead::SelfGap` (`d`, the separation a cell pair that does
//! not touch in M must classify strictly positive) on the cells' boxes,
//! and, where the box margin is indeterminate, three on lower bounds of
//! the separation, which only discharge: `ClearanceRead::SupportGap` on
//! the gap between the cells' supports along one direction, at a face
//! pair's root `ClearanceRead::DepthGap` on the gap between the two faces'
//! depths about an axis, a centre or a core circle or off a cone's line
//! (`parted_in_depth`), and `ClearanceRead::RadialGap` on the gap between two cells' depths
//! about a curved carrier's axis, centre or core circle
//! (`parted_about_loci`). Under the injectivity question a TOUCHING pair is
//! decided instead by a local certificate ([`crate::injective`]), at
//! that module's own sites, and so is any pair of two faces that share
//! an edge which distance does not clear. The
//! cell and station verdicts the sweep asks for decide on
//! [`crate::cell_region`]'s rows, inside those doors. All carry a row
//! in `docs/predicate-dimension-audit.md`. No DECISION here compares a
//! float raw, mints a tolerance, or reads a width as evidence.
//!
//! Three raw compares survive, and none is a decision. The first is
//! the proximity tree's admission test, which decides which pairs are EXAMINED
//! rather than what any of them means. It is padded by the funnel's
//! own escalate threshold (`c + band.escalate()`), so a pair it drops
//! is one the funnel would have discharged definitely — the two agree
//! in the only direction that matters, and everything inside the band
//! reaches the funnel. The second is the window door's [`refines`],
//! whose bound compares decide which charts are ADMITTED to the sweep,
//! never what a pair means: a chart admitted wrongly costs depth or
//! budget, which the sweep refuses typed. The third is
//! [`support_separation`]'s choice of direction and
//! [`searched_separation`]'s search for a better one, which pick which
//! true lower bound is decided and decide nothing themselves. Stated
//! because a reviewer should meet them here rather than find them.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::ControlFlow;
use std::rc::Rc;

use bvh::{Aabb, Bvh};
use geom::cover::Cover;
use geom::{NurbsSurface, Surface};
use geom_brep::{Channel, ChartAxis, Pcurve};
use geom_core::decision::Escalation;
use geom_core::descent::{Descent, Stop};
use geom_core::interval::{Interval, certified_hi, certified_lo, max_bound, min_bound};
use geom_core::k_stats::{self, Kept, decide, decide_bound};
use geom_core::{
    Band, Bounds, CertifiedBounds, Decide, Ends, Margin, Point2, Point3, Real, RigidMotion, Sign,
    Vec3,
};

use crate::Body;
use crate::FaceContainment;
use crate::cell_region::{
    Ball, BoundaryStop, CellRegion, cell_region_lifted, centre, lift_boundary, path_on_face,
    station_region,
};
use crate::census::depth_gap;
use crate::cover::TurnWindow;
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, VertexKey};
use crate::injective::{
    self, Axis, Boundary, Iso, Local, Near, Outcome, Piece, Refine, Rim, Shared, Use, full_turn,
};
use crate::live::{BoundaryMember, FaceView, proven};
use crate::rest_facts::TiePoint;
use geom_brep::LiftedImage;
use lift::{Lift, certified_lift};

mod part_distance;

/// **A stand-in for the asks that refuses** (test support): while a row
/// runs under [`ask_stand_in::refusing`], every pair of faces that meet
/// reads its asks as spent at their budget, whatever they found, so a
/// row can read what the walk does with a held refusal on a body no
/// natural fixture refuses so.
#[cfg(test)]
pub(crate) mod ask_stand_in {
    use std::cell::Cell;

    use super::{EngineRefusal, FaceKey, NearPart, SharedCell, StrangerPart, Which};

    thread_local! {
        static ON: Cell<bool> = const { Cell::new(false) };
        static ASKED: Cell<u32> = const { Cell::new(0) };
    }

    /// What `f` returns, and the pairs of faces asked under it on this
    /// thread.
    pub(crate) fn counting<R>(f: impl FnOnce() -> R) -> (R, u32) {
        let before = ASKED.with(Cell::get);
        let out = f();
        (out, ASKED.with(Cell::get) - before)
    }

    /// Runs `f` with every ask refusing as spent.
    pub(crate) fn refusing<R>(f: impl FnOnce() -> R) -> R {
        let was = ON.with(|on| on.replace(true));
        let out = f();
        ON.with(|on| on.set(was));
        out
    }

    /// The asks' answer for the pair `a`, `b`: `asked`, or the stand-in's
    /// refusal while one runs.
    pub(super) fn read(
        asked: Option<EngineRefusal>,
        a: FaceKey,
        b: FaceKey,
    ) -> Option<EngineRefusal> {
        ASKED.with(|n| n.set(n.get() + 1));
        if ON.with(Cell::get) {
            let separation = (0.0, f64::INFINITY);
            Some(EngineRefusal::BracketBudget {
                predicate: super::ClearanceRead::SelfGap.erased(),
                a,
                b,
                stop: super::BracketBudget::Pairs {
                    max_bracket_pairs: crate::injective::near_run::RUN_CUTS as usize,
                },
                separation,
                near: Some(Box::new(NearPart {
                    shared: SharedCell::Face(a),
                    of: Which::First,
                    stranger: StrangerPart::Face(a),
                    length: separation,
                })),
            })
        } else {
            asked
        }
    }
}
#[cfg(test)]
pub(crate) use part_distance::{ask_times, witness_stats};

geom_core::decisions! {
    /// What bounds the clearance between two domain cells.
    pub enum ClearanceRead {
        /// Two cells' separation clears the requested distance.
        ///
        /// The clearance comparison — how far the separation
        /// enclosure between two domain cells stands on the allowed
        /// side of the requested clearance (`d − c` for `≥`, `c − d`
        /// for `≤`), in metres against the linear band, read one-sided
        /// ([`Ask::reading_at`]).
        Margin,
        /// Two cells of one boundary are apart.
        ///
        /// The self-intersection comparison — the separation
        /// enclosure itself, which a cell pair that does not touch
        /// in M must classify strictly positive.
        ///
        /// This is E7's "certified strictly positive distance"
        /// spelled as a funnelled compare rather than as an ε: the
        /// band's own coincidence threshold is what "strictly"
        /// means, so `Sign::Zero` — two cells that do not touch,
        /// coincident at the run's tolerance — is a violation here,
        /// where under `ClearanceRead::Margin`'s non-strict `≥ c`
        /// it is a discharge. Same margin shape, same band, two
        /// readings of zero, one per site.
        ///
        /// The part reading beside two faces' shared cell
        /// ([`part_distance`]'s `past_the_band`) decides at this
        /// site too, each a length read against the band: a part's
        /// distance to the other face or to its trim, from below or
        /// above, a cell's width (whether it is halved), and a station's
        /// distance from above plus its cell's width (whether the
        /// cell can hold a point past the band).
        SelfGap,
        /// Two cells' supports along one direction clear it.
        ///
        /// The support comparison — a lower bound on the separation
        /// between two domain cells, read off their supports along
        /// one direction, minus the requested clearance (`0` for
        /// the strict question), in metres against the linear band.
        /// Read by the one sign table ([`Ask::reading_at`]), and only
        /// its [`Reading::Clear`], which discharges the pair of that
        /// bound: the comparand bounds the separation from below only,
        /// so a gap short of the bound is no coincidence and no
        /// violation.
        SupportGap,
        /// Two faces' depths about one site clear it.
        ///
        /// The depth comparison — a lower bound on the separation
        /// between two faces, read off their depths about one site
        /// (the gap of [`crate::census::depth_gap`], less its
        /// pads), minus the requested clearance (`0` for the strict
        /// question), in metres against the linear band. Read as
        /// `ClearanceRead::SupportGap` is, at the pair's root. Its
        /// own name, so the faces' depth
        /// margins and the cells' support margins are two
        /// populations.
        DepthGap,
        /// Two cells' depths about one locus clear it.
        ///
        /// The radial comparison — a lower bound on the separation
        /// between two domain cells, read off their depths about a
        /// cylinder's axis, a sphere's centre or a torus's core
        /// circle that one of the two carriers lies at a level
        /// about (`apart_about_loci`), minus the requested
        /// clearance (`0` for the strict question), in metres
        /// against the linear band. Read as
        /// `ClearanceRead::SupportGap` is.
        RadialGap,
    }
}

/// **A face as the part reading reads it** ([`part_distance`]): its key,
/// its window's carrier and lifted boundary, its root cell, whether it is
/// read through a motion, and where its window sits in the pair (which
/// side and which index), with no body scalar; and the window's own cell
/// maker ([`Cell::on`], which reads the window's cap).
struct FaceRead<'a> {
    face: FaceKey,
    surface: &'a Surface<Interval>,
    boundary: &'a Boundary,
    /// The carrier's singular set ([`Window::singular`]).
    singular: &'a [SingularLine],
    root: Cell,
    posed: bool,
    side_b: bool,
    cell_on: CellMaker<'a>,
}

/// A window's cell maker: the cell over a `u` × `v` rectangle of it.
type CellMaker<'a> = Box<dyn Fn((f64, f64), (f64, f64)) -> Cell + 'a>;

/// **What the part reading asks of a face's region**: where its region
/// places a cell, where its point door places a station, or how far a
/// piece stands from the face's part of a cell ([`part_gap`]) at a band.
#[derive(Clone)]
enum RegionAsk {
    Cell(Cell),
    Station((f64, f64)),
    Part(Cell, Extent, Band),
    /// Whether a path of the face's chart lies in the face
    /// ([`crate::cell_region::path_on_face`]).
    Path(Box<crate::cell_region::FacePath>),
    /// Whether a set of the carrier read about a piece
    /// ([`crate::cell_region::Near`]) lies on one side of the trim
    /// ([`crate::cell_region::near_is_free`]).
    Free(Box<crate::cell_region::Near>),
    /// Which side of the trim a station of the face's chart lies on, held
    /// in such a set ([`crate::cell_region::witness`]).
    Side((f64, f64)),
}

/// The answer to a [`RegionAsk`], of the same arm.
enum RegionAnswer {
    Cell(CellRegion),
    Station(Option<FaceContainment>),
    Part(PartGap),
    Path(bool),
    Free(Option<crate::cell_region::ClearedBy>),
}

/// **A [`RegionAsk`] of window `w`, `index` of its side, answered**
/// through a sweep's memos: what a caller's [`Regions`] reads.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs); no bracket of T is branched on
fn answer<T: geom_brep::ScalarLanes + CertifiedBounds>(
    (memo, locals): (&mut RegionMemo, &mut LocalMemo),
    (side_b, index): (bool, usize),
    w: &Window<'_, T>,
    ask: RegionAsk,
) -> RegionAnswer {
    match ask {
        RegionAsk::Cell(cell) => RegionAnswer::Cell(memo.ask(side_b, index, w, cell)),
        RegionAsk::Station(uv) => RegionAnswer::Station(memo.station(side_b, index, w, uv)),
        RegionAsk::Path(path) => RegionAnswer::Path(memo.path(side_b, index, w, &path)),
        RegionAsk::Free(near) => RegionAnswer::Free(memo.free(side_b, index, w, &near)),
        RegionAsk::Side(uv) => RegionAnswer::Cell(memo.side(side_b, index, w, uv)),
        RegionAsk::Part(cell, piece, band) => {
            RegionAnswer::Part(part_gap(locals, (side_b, index), w, cell, piece, band))
        }
    }
}

/// **What holds every point of a piece of a part**, as [`part_gap`] reads
/// the piece (`part_distance`'s `Stretch::extent`).
#[derive(Clone, Copy, Debug)]
enum Extent {
    /// A straight piece, by its two ends' enclosures: their convex hull. In
    /// a turned pose it is far thinner than the piece's box, which is as
    /// thick as the piece is long.
    Straight([Point3<Interval>; 2]),
    /// Any other piece, by its enclosure; a point by its own.
    Boxed(Point3<Interval>),
}

impl Extent {
    /// What its support is read off.
    fn hull(self) -> Hull {
        match self {
            Self::Straight(ends) => Hull::Segment(Box::new(ends)),
            Self::Boxed(enc) => Hull::Box(enc),
        }
    }

    /// A point about its middle, which only chooses a direction.
    fn middle(self) -> Point3<f64> {
        match self {
            Self::Straight([a, b]) => a.map(mid_of).mid(b.map(mid_of)),
            Self::Boxed(enc) => enc.map(mid_of),
        }
    }
}

/// **How far a piece stands from a plane face's part of a cell**
/// ([`part_gap`]).
#[derive(Clone, Copy, Debug)]
enum PartGap {
    /// The face has no point in the cell.
    Vacant,
    /// A distance from every point of the piece to every point of the face
    /// in the cell, from below.
    Low(f64),
    /// No part is read: off a plane, a window read through a motion, or
    /// no presentation of the cell.
    Unread,
}

/// **Where a face's region places a cell or a station**, for the part
/// reading: the walk's own [`RegionMemo`] over the pair's two windows,
/// handed in as one reader by the walk (which holds the windows and the
/// memo), so the reading names no body scalar.
struct Regions<'a> {
    read: &'a mut dyn FnMut(&FaceRead<'_>, RegionAsk) -> RegionAnswer,
}

impl Regions<'_> {
    /// The region of `cell` of the face `of` ([`RegionMemo::ask`]).
    fn ask(&mut self, of: &FaceRead<'_>, cell: Cell) -> CellRegion {
        match (self.read)(of, RegionAsk::Cell(cell)) {
            RegionAnswer::Cell(r) => r,
            _ => CellRegion::Undecided,
        }
    }

    /// How far `piece` stands from the face `of`'s part of `cell`
    /// ([`part_gap`]), searched until it passes `band`.
    fn part(&mut self, of: &FaceRead<'_>, cell: Cell, piece: Extent, band: Band) -> PartGap {
        match (self.read)(of, RegionAsk::Part(cell, piece, band)) {
            RegionAnswer::Part(g) => g,
            _ => PartGap::Unread,
        }
    }

    /// Whether `path` lies in the face `of` ([`RegionMemo::path`]).
    fn path(&mut self, of: &FaceRead<'_>, path: crate::cell_region::FacePath) -> bool {
        matches!(
            (self.read)(of, RegionAsk::Path(Box::new(path))),
            RegionAnswer::Path(true)
        )
    }

    /// Whether the set `near` of the face `of`'s carrier lies on one side of
    /// the trim ([`RegionMemo::free`]).
    fn free(
        &mut self,
        of: &FaceRead<'_>,
        near: crate::cell_region::Near,
    ) -> Option<crate::cell_region::ClearedBy> {
        match (self.read)(of, RegionAsk::Free(Box::new(near))) {
            RegionAnswer::Free(by) => by,
            _ => None,
        }
    }

    /// Which side of the trim the face `of`'s station `uv` lies on, in a
    /// set [`Self::free`] holds it in ([`RegionMemo::side`]).
    fn side(&mut self, of: &FaceRead<'_>, uv: (f64, f64)) -> CellRegion {
        match (self.read)(of, RegionAsk::Side(uv)) {
            RegionAnswer::Cell(r) => r,
            _ => CellRegion::Undecided,
        }
    }

    /// Where the face `of`'s point door places its station `uv`
    /// ([`RegionMemo::station`]).
    fn station(&mut self, of: &FaceRead<'_>, uv: (f64, f64)) -> Option<FaceContainment> {
        match (self.read)(of, RegionAsk::Station(uv)) {
            RegionAnswer::Station(p) => p,
            _ => None,
        }
    }
}

/// **The asks of a pair of faces, alone** (test support): the pair's
/// windows, what they share, and [`part_distance::ask`] over a fresh
/// region memo at the band, with no walk; `Err` where a window is not
/// built. One door per scalar, so no bound is spelled for it.
#[cfg(test)]
pub(crate) trait AsksOf {
    /// The asks of `faces` of this body at `band`.
    fn asks_of(
        &self,
        faces: [FaceKey; 2],
        band: Band,
    ) -> Result<Option<EngineRefusal>, EngineRefusal>;
}

#[cfg(test)]
macro_rules! asks_of_at {
    ($t:ty) => {
        impl AsksOf for Body<$t> {
            fn asks_of(
                &self,
                faces: [FaceKey; 2],
                band: Band,
            ) -> Result<Option<EngineRefusal>, EngineRefusal> {
                let ties = PointTies::of(self);
                let x = window_of(self, faces[0], Which::First, None, &ties)?;
                let y = window_of(self, faces[1], Which::Second, None, &ties)?;
                let sh = Shared::of(&x.boundary, &y.boundary, false);
                let mut memo = RegionMemo::at(band);
                let mut locals = LocalMemo::default();
                let mut read = |of: &FaceRead<'_>, ask: RegionAsk| {
                    let w = if of.side_b { &y } else { &x };
                    answer((&mut memo, &mut locals), (of.side_b, 0), w, ask)
                };
                Ok(part_distance::ask(
                    (&x.face_read(false), &y.face_read(true)),
                    &sh,
                    part_distance::RestAsk::at::<$t>(),
                    &mut Regions { read: &mut read },
                    band,
                ))
            }
        }
    };
}

/// **One rest of a pair, read** (test support, `docs/DESIGN.md`
/// `[topology.tiers]`): the face the edge bounds and the face it is read
/// against, the edge and its carrier over its span, its heads per end
/// ([`Within`], `None` for an end off what they share), the split they
/// make ([`part_distance::Split`], which carries how each head ended),
/// the rest's reading where it has one, and the seconds of the heads and
/// of the rest.
#[cfg(test)]
#[derive(Clone, Debug)]
pub(crate) struct RestLine {
    pub(crate) faces: (FaceKey, FaceKey),
    pub(crate) edge: EdgeKey,
    pub(crate) carrier: geom::Curve3<Interval>,
    pub(crate) span: (f64, f64),
    pub(crate) heads: [Option<Within>; 2],
    pub(crate) split: part_distance::Split,
    pub(crate) rest: Option<part_distance::Read>,
    pub(crate) secs: (f64, f64),
}

#[cfg(test)]
pub(crate) use part_distance::piece_farthest_from_carrier;
#[cfg(test)]
pub(crate) use part_distance::{
    HeadStop, Read, STALL_CUTS, Split, Within, head_least, head_level, probe::head_pieces_of,
};
pub(crate) use part_distance::{longest_between, piece_off_plane};

/// The door of [`rest_reads`], one per scalar.
#[cfg(test)]
pub(crate) trait RestsOf {
    /// The rests of `faces[0]` against `faces[1]`, then of `faces[1]`
    /// against `faces[0]`, at `band`.
    fn rests_of(
        &self,
        faces: [FaceKey; 2],
        band: Band,
    ) -> Result<[Vec<RestLine>; 2], EngineRefusal>;
}

#[cfg(test)]
macro_rules! rests_of_at {
    ($t:ty) => {
        impl RestsOf for Body<$t> {
            fn rests_of(
                &self,
                faces: [FaceKey; 2],
                band: Band,
            ) -> Result<[Vec<RestLine>; 2], EngineRefusal> {
                let ties = PointTies::of(self);
                let x = window_of(self, faces[0], Which::First, None, &ties)?;
                let y = window_of(self, faces[1], Which::Second, None, &ties)?;
                Ok(rest_reads(&x, &y, band, part_distance::STALL_CUTS))
            }
        }
    };
}

/// Each face's rests against the other, over two windows: the heads by
/// [`part_distance::split`], and the rest asked as a part is, stopped at
/// the band after `stall` idle cuts in a row. It reads every rest and is not
/// [`part_distance::ask`], which ends at the first that refuses: a row on it
/// tests the readings, and a row on [`AsksOf`] the asking.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: test support that reads no
// bracket; the bound carries the windows to the region memo, which reads them
#[cfg(test)]
fn rest_reads<T: geom_brep::ScalarLanes + CertifiedBounds>(
    x: &Window<'_, T>,
    y: &Window<'_, T>,
    band: Band,
    stall: u32,
) -> [Vec<RestLine>; 2] {
    use crate::injective::near_run::{Keyed, PartAt};
    use geom_core::test_support::RawEnds as _;
    let mut memo = RegionMemo::at(band);
    let mut locals = LocalMemo::default();
    let mut read = |of: &FaceRead<'_>, ask: RegionAsk| {
        let w = if of.side_b { y } else { x };
        answer((&mut memo, &mut locals), (of.side_b, 0), w, ask)
    };
    let mut regions = Regions { read: &mut read };
    let (kx, ky) = (Keyed::of(&x.boundary), Keyed::of(&y.boundary));
    let (fx, fy) = (x.face_read(false), y.face_read(true));
    let mut out: [Vec<RestLine>; 2] = [Vec::new(), Vec::new()];
    for (k, mine, theirs, face, of) in [
        (0, &kx, &ky, &fy, (x.face, y.face)),
        (1, &ky, &kx, &fx, (y.face, x.face)),
    ] {
        for rest in mine.rests_beside(theirs) {
            let (carrier, span) = rest.edge.parts();
            let span = (span.0.lo(), span.1.hi());
            let start = std::time::Instant::now();
            let (split, heads) =
                part_distance::split(carrier, span, rest.on, face, theirs, &mut regions, band);
            let head_secs = start.elapsed().as_secs_f64();
            let start = std::time::Instant::now();
            let read = match split {
                Split::Rest { span: (a, b), .. } => Some(part_distance::read_to_face(
                    &PartAt::Edge(&geom_brep::RunEdge::new(
                        carrier.clone(),
                        (Interval::from_f64(a), Interval::from_f64(b)),
                    )),
                    face,
                    theirs,
                    &mut regions,
                    band,
                    stall,
                )),
                Split::NoRest => None,
            };
            out[k].push(RestLine {
                faces: of,
                edge: rest.key,
                carrier: carrier.clone(),
                span,
                heads,
                split,
                rest: read,
                secs: (head_secs, start.elapsed().as_secs_f64()),
            });
        }
    }
    out
}

/// **One head, asked alone** (test support): how far along `carrier`
/// from the start of `span` every point is within the head's level of
/// `face` ([`part_distance::within_band_from`]), through the engine's own
/// region door; `Err` where the face's window is not built.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: test support that reads no
// bracket; the bound carries the body to window_of and the region memo, which read it
#[cfg(test)]
pub(crate) fn head_on<T: geom_core::Certifies + CertifiedBounds + geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    carrier: &geom::Curve3<Interval>,
    span: (f64, f64),
    band: Band,
) -> Result<Within, EngineRefusal> {
    let w = window_of(body, face, Which::First, None, &PointTies::of(body))?;
    let mut memo = RegionMemo::at(band);
    let mut locals = LocalMemo::default();
    let mut read = |of: &FaceRead<'_>, ask: RegionAsk| {
        answer((&mut memo, &mut locals), (of.side_b, 0), &w, ask)
    };
    Ok(part_distance::within_band_from(
        carrier,
        span,
        false,
        &w.face_read(false),
        &crate::injective::near_run::Keyed::of(&w.boundary),
        &mut Regions { read: &mut read },
        band,
    ))
}

/// **Every rest of every pair of `body`'s faces that share an edge or a
/// vertex, read** (test support): each pair's windows built as the walk
/// builds them, at `band`, each rest stopped at the band after `stall`
/// idle cuts in a row (the ask's: [`STALL_CUTS`]). A pair whose window is
/// not built is skipped.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: test support that reads no
// bracket; the bound carries the body to window_of and the region memo, which read it
#[cfg(test)]
pub(crate) fn rest_census<T: geom_core::Certifies + CertifiedBounds + geom_brep::ScalarLanes>(
    body: &Body<T>,
    band: Band,
    stall: u32,
) -> Vec<RestLine> {
    let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
    let ties = PointTies::of(body);
    let mut out = Vec::new();
    for (i, &a) in faces.iter().enumerate() {
        for &b in &faces[i + 1..] {
            let (Ok(x), Ok(y)) = (
                window_of(body, a, Which::First, None, &ties),
                window_of(body, b, Which::Second, None, &ties),
            ) else {
                continue;
            };
            if Shared::of(&x.boundary, &y.boundary, false).is_empty() {
                continue;
            }
            out.extend(rest_reads(&x, &y, band, stall).into_iter().flatten());
        }
    }
    out
}

#[cfg(test)]
rests_of_at!(f64);
#[cfg(test)]
rests_of_at!(Interval);

#[cfg(test)]
asks_of_at!(f64);
#[cfg(test)]
asks_of_at!(Interval);

impl<'w, T: Real> Window<'w, T> {
    /// This window as the part reading reads it, on side `side_b`.
    fn face_read(&self, side_b: bool) -> FaceRead<'_> {
        FaceRead {
            face: self.face,
            surface: &self.surface,
            boundary: &self.boundary,
            singular: &self.singular,
            root: Cell::of(self),
            posed: self.placed.is_some(),
            side_b,
            cell_on: Box::new(move |u, v| Cell::on(self, u, v)),
        }
    }
}

/// **The walk's depth budget**: a cell forty cuts made from its window is
/// not split again ([`Budgets::max_cell_depth`], `at_depth_budget`), and the
/// pair that would have split it refuses the rest of its subtree. The
/// injectivity question alone goes past it, a bounded number of times
/// ([`FINE_SPLITS`]).
///
/// A recorded run dial (E6's "run config like K"), not a constant of
/// nature. It is read per cell, not per pair: each cell may be cut
/// forty times, on either axis, whatever its partner has taken, and a cut
/// costs one wherever it lands: a count and not a width, so the sliver a
/// chart line's cut leaves ([`injective::line_cut`]) may still be cut
/// along its length. Halved evenly, such a cell is `2^-20` of its window
/// on each axis, about six decimal digits of each parameter; halved on
/// one axis alone, `2^-40` of that axis, twelve digits, near where a
/// carrier's own evaluation stops carrying information at `f64`. What
/// forty buys is measured (EMBEDCONE's
/// `a-cells-depth-floor-is-read-off-its-own-area-not-one-count-per-pair`,
/// where one count per pair starved a cell of its partner's cuts), not
/// derived.
// work-bound: construction — a walk that finds a violation reports the first that it meets, and which that is turns on how far the cells are cut; one that finds none refuses as `EngineRefusal::Budget`, at `CellBudget::Depth`
pub const DEFAULT_MAX_CELL_DEPTH: u32 = 40;

/// **The at-rest gate's pair budget**: how many cell pairs the
/// body-level injectivity question examines before it refuses
/// [`CellBudget::Pairs`]. One fixed budget for every finished body, so a
/// verdict does not depend on who asked (PR 6102's rule).
pub const GATE_MAX_CELL_PAIRS: usize = 65_536;

/// **A question's work bound, in the funnel's decisions**: how many
/// classifications one walk takes before a split it would still make
/// refuses [`CellBudget::Decisions`]. One fixed bound per question, in
/// one unit, whatever the body and however its faces are cut (PR 6102's
/// rule, read for work as for measure): a walk whose cells are each
/// ordinary but whose count grows without levelling off ends here, typed,
/// rather than at a cell or pair count it reaches only slowly.
///
/// The count is the walk's frame's ([`geom_core::k_stats::decisions`]):
/// every decision under it, whatever the frame keeps, so there is one
/// meter and the walk reads it.
///
/// `2^26` is the current means, provisional: the census' 15 slowest valid
/// bodies take at most 3.98 M decisions in one question (2026-12-17,
/// after the point walk levers each piece at its own speed), so the bound
/// stands about 17× over them
/// (`work/embedgate/the-at-rest-gate-grows-without-bound-on-a-near-tangent-sliver.md`).
pub const DEFAULT_MAX_DECISIONS: u64 = 1 << 26;

/// The at-rest gate's dials: [`DEFAULT_MAX_CELL_DEPTH`] and
/// [`GATE_MAX_CELL_PAIRS`].
pub const GATE_BUDGETS: Budgets = Budgets {
    max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
    max_cell_pairs: GATE_MAX_CELL_PAIRS,
    max_decisions: DEFAULT_MAX_DECISIONS,
};

/// **How fine the injectivity question reads past the depth budget**, in
/// ε: a cell at the budget ([`at_depth_budget`]) and still wider than this many ε,
/// as its enclosure's diameter in metres, may be cut on, within
/// [`FINE_SPLITS`].
///
/// The budget is a count of cuts, so on a large face it stops at cells
/// far wider than what is to be told apart. What a cell holds is decided
/// once the cell is about as wide as the band, `Kε` with `K = 10`, and
/// sixteen is the next power of two. A wider bound loses certificates
/// (`near_run_bodies`' corner of 40ε at 64). Nothing here pins it from
/// below: at 4 the same bodies were certified.
pub(crate) const FINE_CELL: f64 = 16.0;

/// **How many splits past the depth budget one injectivity question
/// takes**: a bound on how fine it reads, beside the caps on its work, the
/// pair budget ([`Budgets::max_cell_pairs`]) and the decision budget
/// ([`Budgets::max_decisions`]), which both count a split past the budget as
/// any other. It does not bound the work: what a split past the budget
/// leaves above it is split uncounted here.
///
/// A question that runs out refuses as it does at the budget itself: the
/// first pair at the budget that is not proved, by the same name
/// ([`Bound::keep_below`]). One that the decision budget stops names that
/// budget, past the budget as above it: more work may answer it.
/// Which cells are cut on is the walk's order, so near the bound the order
/// of the faces may decide whether there is an answer, and never which.
///
/// Nearly three times the most a certificate was measured to need, 720
/// (`work/embedgate/the-injectivity-question-reads-a-short-corner-edge-past-the-depth-floor`).
// work-bound: cap — the refusal at the depth budget stands
const FINE_SPLITS: usize = 2048;

/// **How deep a touching pair whose faces' outward normals read opposed
/// splits before it refuses**, naming the second-order arm: a pair with
/// no tier-3 class on its shared edge (`injective::cusp`). A pair whose
/// edge tier 3 classed a wedge-0/2π end is read by the arm itself, and
/// splits as far as the walk goes. Above this depth the pair splits like
/// any uncertified one, so the cells it holds away from the edge are
/// still decided — the walk is breadth-first, and a violation there is
/// reported first; past it the cells at the edge stop multiplying along
/// it.
///
/// **Why ten, a trade and not a derivation.** The split alternates the
/// two cells, so ten halvings narrow each to `2^-5` of its window: a
/// violation off the edge that wide, a thirty-second of the face, is
/// reached before the refusal. The pairs AT the edge multiply along it
/// as the cells narrow — some `2^5` of them per cusp edge by then —
/// which is small against [`DEFAULT_MAX_CELL_DEPTH`]'s budget and the
/// default pair budget, so the refusal arrives in a few hundred pairs
/// (the kiss row's 213) rather than by budget exhaustion. A deeper dial
/// reaches smaller violations beside a cusp at an exponential cost in
/// pairs. A recorded run dial.
// work-bound: cap — refuses as `EngineRefusal::Uncertified`, at the second-order arm
pub const CUSP_DEPTH: u32 = 10;

/// The whole-query cell-pair budget of ONE [`min_separation`] query.
///
/// A recorded run dial. The bracket a budget buys is honest at any
/// width ([`MinSeparation`]), so the dial trades tightness for time and
/// never truth.
// work-bound: cap — the bracket reached is the answer, and it is wider than more pairs would leave it
pub const DEFAULT_MAX_MIN_SEP_PAIRS: usize = 512;

/// **Which question the engine is answering**: a clearance bounded
/// below, above or both, or E7's self-intersection question.
///
/// A clearance bound is an ENCLOSURE: the bound a document writes is a
/// length formula, evaluated at the certifying scalar over the run's
/// box, and every margin is taken against all of it. `= c` is
/// [`Self::Within`] with `lo = hi = c`.
#[derive(Debug, Clone, Copy)]
pub enum ClearanceBound {
    /// `separation ≥ lo`, non-strict: a separation equal to the bound
    /// at the run's tolerance HOLDS, as does any above it, however near
    /// ([`Ask::reading_at`]).
    AtLeast(Interval),
    /// `separation ≤ hi`, non-strict: it holds when one verified pair
    /// of face points lies within `hi`, and is violated when every cell
    /// pair is certified clear of it.
    AtMost(Interval),
    /// `lo ≤ separation ≤ hi`: both questions, classified in ONE
    /// subdivision.
    Within {
        /// The lower bound.
        lo: Interval,
        /// The upper bound.
        hi: Interval,
    },
    /// Strictly positive separation — E7's self-intersection question.
    /// A coincidence at the run's tolerance is a VIOLATION, not a
    /// discharge.
    StrictlyPositive,
}

impl ClearanceBound {
    /// `separation ≥ c` at an exact `c`.
    #[must_use]
    pub fn at_least(c: f64) -> Self {
        // from_f64: concrete — the exact c the bound states
        Self::AtLeast(Interval::from_f64(c))
    }

    /// The lower bound a cell pair's separation is decided against:
    /// `0` for the strict question, `None` where only an upper bound is
    /// asked.
    #[must_use]
    pub fn lower(self) -> Option<Interval> {
        match self {
            Self::AtLeast(lo) | Self::Within { lo, .. } => Some(lo),
            Self::StrictlyPositive => Some(Interval::from_f64(0.0)),
            Self::AtMost(_) => None,
        }
    }

    /// The upper bound, where one is asked.
    #[must_use]
    pub fn upper(self) -> Option<Interval> {
        match self {
            Self::AtMost(hi) | Self::Within { hi, .. } => Some(hi),
            Self::AtLeast(_) | Self::StrictlyPositive => None,
        }
    }

    /// The farthest a bound reaches: the upper end of the larger bound.
    /// A pair separated by more than this, plus the band, decides every
    /// question the bound asks without being examined. A bound that does
    /// not certify reaches everywhere: no separation clears it.
    fn reach(self) -> f64 {
        [self.lower(), self.upper()]
            .into_iter()
            .flatten()
            .map(|bound| bound.ends().map_or(f64::INFINITY, Ends::hi))
            .fold(0.0, f64::max)
    }

    /// The funnel site this bound decides at.
    pub fn predicate(self) -> ClearanceRead {
        match self {
            Self::AtLeast(_) | Self::AtMost(_) | Self::Within { .. } => ClearanceRead::Margin,
            Self::StrictlyPositive => ClearanceRead::SelfGap,
        }
    }

    /// Whether this is a claim on a bound, read with the band past the
    /// bound alone (DESIGN `[verdicts.bound]`): the separation is on the
    /// allowed side of it, or within the band's zero past it. The strict
    /// question is the one that is not, and there a separation within the
    /// band's zero answers it (see the two site docs).
    pub fn reads_one_sided(self) -> bool {
        !matches!(self, Self::StrictlyPositive)
    }
}

/// **What a [`Candidate`] is offered for**: the question its verifier
/// confirms or declines.
#[derive(Debug, Clone, Copy)]
pub enum Ask {
    /// A pair of face points closer than the lower bound — a violation.
    /// `strict` is the self-intersection question, whose violation is a
    /// coincidence: a definite `Zero` violates it.
    Below {
        /// The lower bound.
        bound: Interval,
        /// Whether a definite `Zero` violates.
        strict: bool,
    },
    /// A pair of face points within the upper bound — its proof.
    Within {
        /// The upper bound.
        bound: Interval,
    },
}

impl Ask {
    /// The bound this question is decided against.
    #[must_use]
    pub fn bound(self) -> Interval {
        match self {
            Self::Below { bound, .. } | Self::Within { bound } => bound,
        }
    }

    /// The bound this question asks as the sweep names it, whose funnel
    /// site ([`ClearanceBound::predicate`]) it is decided at.
    fn as_bound(self) -> ClearanceBound {
        match self {
            Self::Below { strict: true, .. } => ClearanceBound::StrictlyPositive,
            Self::Below { bound, .. } => ClearanceBound::AtLeast(bound),
            Self::Within { bound } => ClearanceBound::AtMost(bound),
        }
    }

    /// **The one sign table**: a separation `d` read against this
    /// question at its bound's funnel site with the run's band
    /// ([`Self::reading_at`]).
    fn reading(self, d: Interval, band: Band) -> Reading {
        self.reading_at(self.as_bound().predicate(), d, band)
    }

    /// [`Self::reading`]'s table at the funnel site `site`: the bound's
    /// own, or that of a lower bound on the separation, whose
    /// [`Reading::Clear`] alone says anything of the pair
    /// ([`Self::cleared_from_below`]). With `p` how far `d` is past the
    /// bound on the side that breaks it, `ε` the band's zero and `Kε` its
    /// escalation, at every member of the enclosures:
    ///
    /// | the claim | `Clear` | `Answers` |
    /// | --- | --- | --- |
    /// | `d ≥ c` (`Below`), `p = c − d` | it holds: `p ≤ ε` | it is broken: `p ≥ Kε` |
    /// | `d ≤ c` (`Within`), `p = d − c` | it is broken: `p ≥ Kε` | it holds: `p ≤ ε` |
    /// | `d > c` (`Below`, `strict`) | `d − c ≥ Kε` | `d − c ≤ ε` |
    ///
    /// and [`Reading::Undecided`] otherwise. A claim on a bound is read
    /// one-sided ([`decide_bound`], DESIGN `[verdicts.bound]`): short of
    /// the bound it holds, however near. The strict question is not one,
    /// since a separation of zero and a definite one answer it
    /// differently, so it keeps the band on both sides ([`decide`]).
    ///
    /// Both the sweep's reading of a cell pair's enclosure
    /// ([`Bound::read`]) and a verifier's reading of the pair it found
    /// ([`Self::confirms`]) are this table.
    fn reading_at(self, site: ClearanceRead, d: Interval, band: Band) -> Reading {
        let read = match self {
            Self::Below {
                bound,
                strict: true,
            } => decide(site, Margin::of(d - bound), band).map(|sign| match sign {
                Sign::Positive => Reading::Clear,
                Sign::Zero | Sign::Negative => Reading::Answers,
            }),
            Self::Below { bound, .. } => {
                decide_bound(site, Margin::of(d - bound), band).map(|kept| match kept {
                    Kept::Holds => Reading::Clear,
                    Kept::Fails => Reading::Answers,
                })
            }
            Self::Within { bound } => {
                decide_bound(site, Margin::of(bound - d), band).map(|kept| match kept {
                    Kept::Holds => Reading::Answers,
                    Kept::Fails => Reading::Clear,
                })
            }
        };
        read.unwrap_or_else(|source| Reading::Undecided(source.erased()))
    }

    /// **Whether a lower bound `gap` on a pair's separation puts the pair
    /// clear of this question**: [`Self::reading`]'s `Clear`, read at the
    /// funnel site of the lower bound's own margin. Each arm that is
    /// `Clear` stays so at a larger separation, so the gap's answer is
    /// the pair's. No other reading of a gap says anything: it bounds the
    /// separation from nowhere above.
    fn cleared_from_below(self, site: ClearanceRead, gap: Interval, band: Band) -> bool {
        matches!(self.reading_at(site, gap, band), Reading::Clear)
    }

    /// **Whether a measured separation `d` answers this question**:
    /// [`Self::reading`]'s table, `Ok` where it answers.
    ///
    /// # Errors
    ///
    /// The funnel's indeterminacy, or the definite sign that does not
    /// answer, in words.
    pub fn confirms(self, d: Interval, band: Band) -> Result<(), String> {
        match self.reading(d, band) {
            Reading::Answers => Ok(()),
            Reading::Clear => Err(format!(
                "the separation {d:?} does not answer {self:?} at this run's tolerance"
            )),
            Reading::Undecided(source) => Err(format!(
                "the separation {d:?} against {:?}: {source}",
                self.bound()
            )),
        }
    }
}

#[cfg(test)]
impl Ask {
    /// The strict question at the exact bound `c`: whether a pair is past
    /// it definitely, the band on both sides.
    fn past(c: f64) -> Self {
        Self::Below {
            bound: Interval::from_f64(c),
            strict: true,
        }
    }
}

/// **One side of a clearance question**: a body, and the faces of it in
/// scope.
///
/// No node address and no frame. Where the body came from is the
/// caller's to keep; a side in another frame than the question's is
/// read through its motion ([`Self::windows_at`]), its body as it
/// stands.
#[derive(Debug, Clone)]
pub struct Side<'b, T: Real> {
    /// The body, at the lane's scalar.
    pub body: &'b Body<T>,
    /// The faces in scope, in the order the walk pairs them. A caller
    /// that resolved them from names sorts and de-duplicates them, so
    /// the candidate order — and so which of several equally true
    /// violations is reported — is a function of the body.
    pub faces: Vec<FaceKey>,
}

// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs); no bracket of T is branched on
impl<'b, T: geom_core::Certifies + CertifiedBounds> Side<'b, T> {
    /// The side's faces read into carrier windows for [`Sweep::run`],
    /// in the order of [`Self::faces`]. `which` is the side this one is
    /// of its question, which a refusal names the face by.
    ///
    /// # Errors
    ///
    /// [`EngineRefusal::Unsupported`] for the first face whose carrier
    /// has no admitted window.
    pub fn windows(&self, which: Which) -> Result<Windows<'b, T>, EngineRefusal> {
        self.windows_at(which, None)
    }

    /// [`Self::windows`] of a side read from another frame: each window's
    /// carrier mapped through `at`, the rigid motion from the body's
    /// coordinates into the question's ([`crate::transform::surface_at`]),
    /// and which part of its face a cell holds, and its depths, read off
    /// the face in its own coordinates. Two sides of one body are in one
    /// frame, `at` `None`.
    ///
    /// # Errors
    ///
    /// As [`Self::windows`]; a face whose carrier, read through `at`,
    /// does not certify.
    pub fn windows_at(
        &self,
        which: Which,
        at: Option<&RigidMotion<T>>,
    ) -> Result<Windows<'b, T>, EngineRefusal> {
        self.windows_tied(which, at, &PointTies::of(self.body))
    }

    /// [`Self::windows_at`] with each face's cells named by `ties`'
    /// classes ([`PointTies`]).
    fn windows_tied(
        &self,
        which: Which,
        at: Option<&RigidMotion<T>>,
        ties: &PointTies<T>,
    ) -> Result<Windows<'b, T>, EngineRefusal> {
        let of = self
            .faces
            .iter()
            .map(|&k| window_of(self.body, k, which, at, ties))
            .collect::<Result<_, _>>()?;
        Ok(Windows { of, asked: None })
    }

    /// **`faces` of a body read into windows that carry tier 3's facts
    /// on it**: what the strict question over one body subdivides
    /// ([`embedded`] builds its own this way). Windows read off a bare
    /// side carry none, and a touching pair of them refuses typed.
    ///
    /// # Errors
    ///
    /// As [`Self::windows`].
    pub fn windows_of(
        of: &crate::Geometric<'b, T>,
        faces: Vec<FaceKey>,
        which: Which,
    ) -> Result<Windows<'b, T>, EngineRefusal> {
        let side = Self {
            body: of.body(),
            faces,
        };
        Ok(side.windows(which)?.reading(of.facts()))
    }
}

/// **Which side of a clearance question** a face of a refusal is on:
/// the first [`Side`] the question names, or the second.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    /// The first side.
    First,
    /// The second side.
    Second,
}

impl Which {
    /// The side's word in a payload.
    pub fn name(self) -> &'static str {
        match self {
            Self::First => "first",
            Self::Second => "second",
        }
    }

    /// Of `sides`, the one this names.
    pub fn of<S>(self, [first, second]: [S; 2]) -> S {
        match self {
            Self::First => first,
            Self::Second => second,
        }
    }

    /// The side this does not name.
    #[must_use]
    pub fn other(self) -> Self {
        match self {
            Self::First => Self::Second,
            Self::Second => Self::First,
        }
    }
}

/// One side's faces read into carrier windows: what [`Sweep::run`]
/// subdivides.
#[derive(Debug, Clone)]
pub struct Windows<'b, T: Real> {
    of: Vec<Window<'b, T>>,
    /// The face pairs a question over one body asks of these windows,
    /// each as `(lesser, greater)`: every pair where `None`
    /// ([`Self::asking`]).
    asked: Option<BTreeSet<(FaceKey, FaceKey)>>,
}

impl<T: Real> Windows<'_, T> {
    /// **These windows, a question over one body asking only `pairs` of
    /// them**, each pair in either order and a face against itself as
    /// `(f, f)`. The walk is the whole question's with every other
    /// candidate dropped before its first level: a pair is classified as
    /// it is in the whole ask, and the budget counts only these.
    #[must_use]
    pub fn asking(mut self, pairs: impl IntoIterator<Item = (FaceKey, FaceKey)>) -> Self {
        self.asked = Some(
            pairs
                .into_iter()
                .map(|(a, b)| (a.min(b), a.max(b)))
                .collect(),
        );
        self
    }

    /// How many face pairs a question over one body asks of these
    /// windows, a face against itself one: what the walk is handed.
    #[cfg(debug_assertions)]
    fn pairs_asked(&self) -> usize {
        let mut n = 0;
        for (i, x) in self.of.iter().enumerate() {
            n += self.of[i..]
                .iter()
                .filter(|y| self.asks(x.face, y.face))
                .count();
        }
        n
    }

    /// Whether a question over one body asks the pair of `a` and `b`.
    fn asks(&self, a: FaceKey, b: FaceKey) -> bool {
        self.asked
            .as_ref()
            .is_none_or(|asked| asked.contains(&(a.min(b), a.max(b))))
    }
}

impl<T: CertifiedBounds> Windows<'_, T> {
    /// These windows with tier 3's facts on each face's boundary
    /// ([`injective::Facts::of`]), each kept length crossed once, here
    /// ([`geom_core::Lever::certified`]).
    ///
    /// `kept` must be the facts of the body these windows were read off.
    /// Nothing in the types ties the two; what holds it is that this is
    /// private and has two callers: [`Side::windows_of`] builds its side
    /// from the [`crate::Geometric`]'s own body, and the lane's
    /// [`ClearanceLaneOf::reading`] takes the windows and the verdict
    /// from a caller that read both off one body. A face the facts do
    /// not hold reads no run and no class, and a pair on it is not
    /// certified.
    fn reading(mut self, kept: &crate::Tier3Facts<T>) -> Self {
        for w in &mut self.of {
            // The cells behind the names the lifted boundary holds.
            let edges = w.boundary.edges.iter().map(|r| r.key);
            let edges = edges.flat_map(|e| Named::behind(&w.named.edges, e));
            let vertices = w.boundary.vertices.keys();
            let vertices = vertices.flat_map(|&v| Named::behind(&w.named.vertices, v));
            let facts = injective::Facts::of(
                &crate::rest_facts::FaceFacts::of(kept, w.face, edges, vertices),
                &w.boundary.edges,
                &w.boundary.vertices,
                &w.named,
            );
            w.boundary.facts = Some(facts.recording(&w.named.ties));
        }
        self
    }
}

/// A face's window rectangle, `(face, u, v)` ([`Windows::rects`]).
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub type WindowRect = (FaceKey, (f64, f64), (f64, f64));

/// A capped window's cap, `(face, north, outset)` ([`Windows::caps`]).
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub type WindowCap = (FaceKey, bool, f64);

/// A face's hull of every loop on each axis with no period, `(face,
/// [u, v])` ([`Windows::loops`]); `None` on a periodic axis.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub type WindowLoops = (FaceKey, [Option<(f64, f64)>; 2]);

#[cfg(any(test, feature = "test-support"))]
impl<T: Real> Windows<'_, T> {
    /// **How many posed boundaries each face built in this ask**
    /// ([`injective::FacePoses`]), by face: a sphere face builds one per
    /// pose, once, however many cells are read in it.
    #[doc(hidden)]
    pub fn posed_builds(&self) -> Vec<(FaceKey, usize)> {
        self.of.iter().map(|w| (w.face, w.poses.builds())).collect()
    }

    /// **How many readings each spline chart's and spline edge's memo
    /// holds** ([`geom::NurbsSurface::memo_entries`],
    /// [`geom::NurbsCurve3::memo_entries`]): the charts', then the
    /// edges', `None` for one that keeps no memo.
    #[doc(hidden)]
    pub fn spline_memos(&self) -> (Vec<Option<usize>>, Vec<Option<usize>>) {
        let charts = self
            .of
            .iter()
            .filter_map(|w| match &w.surface {
                Surface::Nurbs(net) => Some(net.memo_entries()),
                _ => None,
            })
            .collect();
        let edges = self
            .of
            .iter()
            .flat_map(|w| &w.boundary.edges)
            .filter_map(|rim| match rim.over()? {
                (geom::Curve3::Nurbs(n), _) => Some(n.memo_entries()),
                _ => None,
            })
            .collect();
        (charts, edges)
    }

    /// **Each window's parameter rectangle**, by face: `(face, u, v)`.
    #[doc(hidden)]
    pub fn rects(&self) -> Vec<WindowRect> {
        self.of.iter().map(|w| (w.face, w.u, w.v)).collect()
    }

    /// **Each window's carrier and boundary**, by face, with the facts
    /// [`Side::windows_of`] read onto it: what a cell of the window is
    /// presented from.
    #[cfg(test)]
    pub(crate) fn boundaries(&self) -> Vec<(FaceKey, &Surface<Interval>, &Boundary)> {
        self.of
            .iter()
            .map(|w| (w.face, &w.surface, &w.boundary))
            .collect()
    }

    /// **Each capped window's cap**, by face: `(face, north, outset)`,
    /// whether the pole is the window's north one and the outset in
    /// metres ([`Cap`]).
    #[doc(hidden)]
    pub fn caps(&self) -> Vec<WindowCap> {
        self.of
            .iter()
            .filter_map(|w| w.cap.map(|c| (w.face, c.north, c.outset)))
            .collect()
    }

    /// **The cell `(u, v)` of `face`'s window as the walk reads it, and
    /// its image alone**: `(enclosure, image)`, the two one value but in
    /// a cell whose `v` reaches its window's capped pole. `None` for a
    /// face with no window here.
    #[doc(hidden)]
    pub fn cell_enclosures(
        &self,
        face: FaceKey,
        u: (f64, f64),
        v: (f64, f64),
    ) -> Option<(Point3<Interval>, Point3<Interval>)> {
        let w = self.of.iter().find(|w| w.face == face)?;
        Some((Cell::on(w, u, v).enc, enclosure(&w.surface, u, v)))
    }

    /// **Each window's hull of every loop of its face** on each axis
    /// with no period, `[u, v]` ([`injective::Boundary::loops`]), by
    /// face.
    #[doc(hidden)]
    pub fn loops(&self) -> Vec<WindowLoops> {
        self.of.iter().map(|w| (w.face, w.boundary.loops)).collect()
    }
}

/// **Which reading beside a tangent contact failed** at its point
/// ([`EngineRefusal::TangentContact`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TangentReading {
    /// The relative curvature across the contact has no certified
    /// enclosure there: no sign was read.
    Unread,
    /// Its enclosure holds zero: it is not one sign there.
    NotOneSign,
    /// It is one sign, decided against the way the faces part (a tie's
    /// bend against the parting tier 3 read).
    AgainstTheParting,
    /// It is one sign the faces part by, and the depth they could cross
    /// beside the contact is not within ε.
    Deep,
}

impl TangentReading {
    /// The reading's stable name, for the refusal's payload.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Unread => "unread",
            Self::NotOneSign => "not_one_sign",
            Self::AgainstTheParting => "against_the_parting",
            Self::Deep => "deep",
        }
    }

    /// What failed at the contact's point, in words, `radius` the
    /// refusal's recourse in metres.
    #[must_use]
    pub fn clause(self, radius: f64) -> String {
        match self {
            Self::Unread => "their relative curvature across it has no certified enclosure, so \
                             no sign was read there"
                .to_owned(),
            Self::NotOneSign => "their relative curvature across it is not one sign, so its \
                                 radius there is unbounded"
                .to_owned(),
            Self::AgainstTheParting => format!(
                "their relative curvature across it bends against the way they part, its \
                 radius there {radius:e} m"
            ),
            Self::Deep => format!(
                "they could cross beside it deeper than ε, their relative curvature's radius \
                 there {radius:e} m"
            ),
        }
    }
}

/// Why the engine has no answer. Typed and named, never a silent
/// partial.
///
/// These are the arms the engine itself raises. A caller that resolves
/// selections, folds leaves or checks the bound before it asks wraps
/// them beside its own.
///
/// **A face is named by side.** In every arm that carries two faces,
/// `a` is a face of the question's first [`Side`] and `b` of its
/// second, and an arm that carries one face or one scope carries its
/// [`Which`]. A `FaceKey` keys one body's arena, so two sides over two
/// bodies routinely carry equal keys for different faces; the
/// rendering ([`Self::say`]) names each face with its side, and a
/// caller that knows what each side is names it there.
#[derive(Debug, Clone, PartialEq)]
pub enum EngineRefusal {
    /// A genuine semantic sliver: the deciding enclosure sits WHOLLY
    /// inside the ambiguity band and no smaller cell could decide it
    /// ([`sliver`]).
    Sliver {
        /// The funnel site that could not decide.
        predicate: geom_core::Predicate,
        /// The pair's face on the first side.
        a: FaceKey,
        /// Its face on the second side.
        b: FaceKey,
        /// Where the injectivity question found it beside a cell the two
        /// faces share: a part of one face within the band of the other,
        /// and which part ([`NearPart`]). `None` where the separation is of
        /// two cells that do not meet. Boxed, so the refusal stays the size
        /// the walk's own sliver is.
        near: Option<Box<NearPart>>,
    },
    /// **A least distance read at the band**: a bracket of it, refined
    /// against the band, that sits wholly in the band, or whose lower end
    /// is in the band when its refinement stalls, so a bracket whose upper
    /// end is past the band may hold a pair a deeper bracket would part.
    /// The band decided nothing at the bracket shown. Two readings raise
    /// it:
    /// - **two faces that share nothing** (`near` is `None`), their least
    ///   distance ([`least_distance`]). Its stall is two levels running
    ///   that did not narrow the bracket, each halving one cell of one
    ///   pair on one axis: weak evidence that it would not narrow further.
    ///   Or a pair of it lies on the `f64` grid, which no budget cuts.
    /// - **two faces that share an edge or a vertex** (`near` names the
    ///   part), a part of one face's boundary off what they share, or the
    ///   rest of an edge that meets it, against the other face
    ///   ([`NearPart`]), whose reading stalled with its low end in the band
    ///   (`part_distance::STALL_CUTS` idle cuts in a row). The two faces'
    ///   own least distance is zero there; the bracket is the part's.
    BandGap {
        /// The funnel site the bracket was read at.
        predicate: geom_core::Predicate,
        /// The pair's face on the first side.
        a: FaceKey,
        /// Its face on the second side.
        b: FaceKey,
        /// The bracket of the distance read, `(lo, hi)` in metres, as it
        /// stood when it was wholly in the band or stalled: its lower end
        /// in the band, its upper end the least witnessed, which may be
        /// far past it. The two faces' least distance where `near` is
        /// `None`; else the named part's least distance to the other face.
        separation: (f64, f64),
        /// The part read, where the two faces share an edge or a vertex
        /// ([`StrangerPart::Edge`], [`StrangerPart::Vertex`] or
        /// [`StrangerPart::Rest`]): its [`NearPart::length`] is `separation`. `None` for two faces
        /// that share nothing. Boxed, as [`Self::Sliver`]'s is.
        near: Option<Box<NearPart>>,
    },
    /// **A least distance undecided at its bracket's own budget**
    /// (`[tolerance.measure]`: a deciding predicate still undecided at the
    /// budget is a refusal, and it carries the enclosure): nothing showed,
    /// when it ran out, that more would be in vain. [`Self::BandGap`]'s two
    /// readings raise it, told apart by `near` as there:
    /// - **two faces that share nothing** (`near` is `None`): the bracket
    ///   ([`least_distance`]) still straddles the band's edge, its lower
    ///   end above the band's zero, when its levels reach
    ///   [`DEFAULT_MAX_BRACKET_PAIRS`], or when the pair that holds its
    ///   lower end has a cell at the walk's depth budget.
    /// - **two faces that share an edge or a vertex** (`near` names the
    ///   part): the part's bracket is neither past the band nor within it
    ///   after `near_run::RUN_CUTS` cuts of a pair. Its lower end may be
    ///   zero, as where the part lies on the other face.
    ///
    /// A sibling of [`Self::Budget`] rather than one of its
    /// [`CellBudget`]s, which name the walk's own bounds and carry no
    /// enclosure.
    BracketBudget {
        /// The funnel site the bracket was read at.
        predicate: geom_core::Predicate,
        /// The pair's face on the first side.
        a: FaceKey,
        /// Its face on the second side.
        b: FaceKey,
        /// Which budget ran out.
        stop: BracketBudget,
        /// The bracket when the budget ran out, `(lo, hi)` in metres: of
        /// the two faces' least distance where `near` is `None`, else of
        /// the named part's least distance to the other face, its upper
        /// end infinite where no point of that face was placed.
        separation: (f64, f64),
        /// The part read, as [`Self::BandGap`]'s.
        near: Option<Box<NearPart>>,
    },
    /// A budget was exhausted, typed and named, on a cell pair of two
    /// faces: the pair whose split it refused, or the first pair of a
    /// level it could not start.
    Budget {
        /// Which budget stopped the subdivision.
        stop: CellBudget,
        /// The pair's face on the first side.
        a: FaceKey,
        /// Its face on the second side.
        b: FaceKey,
    },
    /// A search on a cell pair of two faces could cut no finer, and no
    /// budget moves that.
    Floor {
        /// Which search met it.
        at: CellFloor,
        /// The pair's face on the first side.
        a: FaceKey,
        /// Its face on the second side.
        b: FaceKey,
    },
    /// A face whose carrier the engine does not read (E7: refuse
    /// typed, never downgrade to sampling): no admitted window, or, for
    /// the injectivity question, no kind that makes it injective.
    Unsupported {
        /// The carrier class, named.
        carrier: &'static str,
        /// The face that carries it.
        face: FaceKey,
        /// The side it is on.
        side: Which,
    },
    /// A carrier enclosure that did not evaluate: the margin came back
    /// [`geom_core::MarginKind::Invalid`] (NaI, or an empty enclosure),
    /// which is neither an indeterminacy refinement could settle nor a
    /// budget. Its own class so a reader is not sent looking for a
    /// bigger dial.
    PoisonEnclosure {
        /// The pair's face on the first side.
        a: FaceKey,
        /// Its face on the second side.
        b: FaceKey,
    },
    /// A scope naming no face. `Holds` over an empty selection is
    /// vacuously true and useless; a caller that asked about nothing is
    /// told so.
    EmptyScope {
        /// The side whose scope it is (the first, when both are empty).
        side: Which,
    },
    /// A touching cell pair of the injectivity question that no local
    /// certificate discharged: the two faces, the cell they share, the arm
    /// that failed, and whether a budget stopped it.
    Uncertified {
        /// The pair's face on the first side.
        a: FaceKey,
        /// Its face on the second side.
        b: FaceKey,
        /// The cell of M the two cells touch through.
        shared: SharedCell,
        /// The arm that failed.
        arm: CertificateArm,
        /// The walk's depth budget ([`Budgets::max_cell_depth`]) where that
        /// stopped the pair: smaller cells might be certified. `None` where
        /// the arm refused with no budget spent. A cusp's refusal is `None`
        /// too, though it waits for [`CUSP_DEPTH`]: normals opposed at the
        /// edge read so at every depth, so no deeper cell certifies the pair,
        /// and a deeper dial could only find a violation beside the edge
        /// first.
        spent: Option<u32>,
    },
    /// **A reading beside a tangent contact failed at a point of it**
    /// (`crates/topo/README.md`, "The embedding question", a side read at
    /// second order): where two faces leave what
    /// they share along one tangent ray (an edge's end, a tied vertex),
    /// the relative curvature across the contact has no certified
    /// enclosure there, is not one sign, is decided against the way the
    /// faces part, or the depth the two could cross beside it is not
    /// within ε ([`TangentReading`] says which). A reading that fails at a
    /// point of the contact fails on every cell that holds the point, so
    /// the pair is refused at once, never split to the depth budget.
    TangentContact {
        /// The pair's face on the first side.
        a: FaceKey,
        /// Its face on the second side.
        b: FaceKey,
        /// The contact: the shared edge or the tied vertex.
        shared: SharedCell,
        /// The recourse: the relative curvature's reciprocal at that
        /// point, metres, from the least magnitude of its enclosure, so
        /// the largest radius the enclosure allows; infinite where the
        /// enclosure holds zero (the contact may be flat there).
        radius: f64,
        /// Which reading failed there.
        failed: TangentReading,
    },
    /// **A tangency of the body that tier 3 has not read** (DESIGN
    /// `[topology.tiers]`): the two faces share `vertex` alone, and
    /// `edge` of one leaves it along a ray in the other, a plane face,
    /// inside its corner there. No separator parts the two at order one,
    /// and at order two the question is held to tier 3's own reading of
    /// how the two part, of which there is none here: no tie of the edge
    /// with one of the face's, and no side of it off the face. A refusal,
    /// not a finding that they meet.
    TangencyUnread {
        /// The pair's face on the first side.
        a: FaceKey,
        /// Its face on the second side.
        b: FaceKey,
        /// The vertex the two share.
        vertex: VertexKey,
        /// The edge that leaves it tangent to the other face.
        edge: EdgeKey,
        /// Which of the two faces `edge` bounds.
        of: Which,
    },
    /// A face whose chart collapses a side to a point (a null edge's
    /// vertex, or one tier 3 placed on the chart's singular set) near a
    /// touching pair that no reading at the side decides. The blow-up
    /// reads a spline net's collapsed side, of two cells apart along it
    /// that share no edge, and of two cells that meet, a null edge's
    /// vertex included. It refuses here where the chart leaves the side
    /// at no first order at a cell's middle, for two cells apart that
    /// share an edge, and at the side of any chart but a spline net's.
    CollapsedChart {
        /// The face.
        face: FaceKey,
        /// The side it is on.
        side: Which,
        /// The vertex of the face's body the chart collapses to.
        vertex: VertexKey,
    },
    /// **A sign the question proved across a creased edge is the other
    /// turn than tier 3's verdict holds there.** The question reads the
    /// turn from the verdict and decides none, so the two disagreeing is
    /// a defect in one of the readings, never a property of the body a
    /// tolerance moves.
    TurnContradicted {
        /// The face the pair's first cell is of.
        a: FaceKey,
        /// The second's.
        b: FaceKey,
        /// The shared edge.
        edge: EdgeKey,
    },
    /// A cell pair the interval pass classified as a definite violation
    /// of a lower bound, or as within an upper one, whose witness the
    /// caller's verifier did not confirm. The engine
    /// reports what the verifier returned, verbatim; whether the arm can
    /// fire is the verifier's property, stated at the verifier.
    ///
    /// Its own arm, and never a violation: a witness is a claim about a
    /// concrete configuration, and one the independent recomputation
    /// contradicts is evidence about the analysis, not about the
    /// geometry.
    WitnessUnverified {
        /// What the verifier could not confirm.
        what: String,
        /// The pair's face on the first side.
        a: FaceKey,
        /// Its face on the second side.
        b: FaceKey,
    },
    /// **An upper bound the box decides only in part.** The closest
    /// pair of the cells' stations, its separation enclosed over every
    /// realization the lane covers ([`Enclosure::separation`]),
    /// reaches down to the bound and more than the band's zero past it: as
    /// far as the enclosure can tell, within it at some realizations and
    /// past it at others. That it is past it anywhere is not shown, since
    /// the enclosure may be loose and the bound may vary over the box with
    /// the separation. Over a parameter box
    /// `≤ c` is a claim about EVERY point of the box, and a pair within
    /// it at one point proves it there and nowhere else, so this is no
    /// verdict over the box: a caller that can narrow the box bisects
    /// on it, and one that cannot refuses. Splitting a CELL does not
    /// help, because it narrows the stations and never the box.
    BoxDependent {
        /// The proving pair's face on the first side.
        a: FaceKey,
        /// Its face on the second side.
        b: FaceKey,
        /// The pair's separation over the lane's realizations, `(lo, hi)`.
        separation: (f64, f64),
    },
    /// **Whether a piece of one side lies in the other side's material
    /// was not read** ([`buried`]), after the sweep certified the faces
    /// apart: the containment door refused its vertex or read it on the
    /// other's boundary, or the piece had no vertex, or its shell is not
    /// one component. Not a verdict either way: a piece left unread may
    /// be buried.
    MaterialUnread {
        /// The side the piece is of; the material is the other's.
        side: Which,
        /// The face of the piece the reading stopped at, where it
        /// reached one.
        face: Option<FaceKey>,
        /// What stopped it.
        what: String,
    },
}

impl EngineRefusal {
    /// The refusal's own payload, rendered for the goldening form — the
    /// half `name` drops, so two runs that refuse for the same CLASS on
    /// different evidence do not serialize alike.
    pub fn payload(&self) -> String {
        match self {
            Self::Sliver {
                predicate,
                a,
                b,
                near,
            } => {
                let near = near.as_ref().map_or_else(String::new, |n| {
                    format!(
                        " {} {} {:?} [{}, {}]",
                        n.shared.payload(),
                        n.of.name(),
                        n.stranger,
                        n.length.0,
                        n.length.1
                    )
                });
                format!("{predicate} first={a:?} second={b:?}{near}")
            }
            Self::BandGap {
                predicate,
                a,
                b,
                separation,
                near,
            } => {
                let near = near.as_ref().map_or_else(String::new, |n| {
                    format!(" {} {} {:?}", n.shared.payload(), n.of.name(), n.stranger)
                });
                format!(
                    "{predicate} first={a:?} second={b:?} [{}, {}]{near}",
                    separation.0, separation.1
                )
            }
            Self::BracketBudget {
                predicate,
                a,
                b,
                stop,
                separation,
                near,
            } => {
                let near = near.as_ref().map_or_else(String::new, |n| {
                    format!(" {} {} {:?}", n.shared.payload(), n.of.name(), n.stranger)
                });
                let stop = match stop {
                    BracketBudget::Pairs { max_bracket_pairs } => {
                        format!("max_bracket_pairs={max_bracket_pairs}")
                    }
                    BracketBudget::Decisions { max_decisions } => {
                        format!("max_decisions={max_decisions}")
                    }
                    BracketBudget::Depth { max_cell_depth } => {
                        format!("max_cell_depth={max_cell_depth}")
                    }
                };
                format!(
                    "{predicate} {stop} first={a:?} second={b:?} [{}, {}]{near}",
                    separation.0, separation.1
                )
            }
            Self::Budget { stop, a, b } => format!("{stop:?} first={a:?} second={b:?}"),
            Self::Floor { at, a, b } => format!("{at:?} first={a:?} second={b:?}"),
            Self::Unsupported {
                carrier,
                face,
                side,
            } => format!("{carrier} {}={face:?}", side.name()),
            Self::WitnessUnverified { what, a, b } => {
                format!("first={a:?} second={b:?} {what}")
            }
            Self::BoxDependent { a, b, separation } => {
                format!(
                    "first={a:?} second={b:?} [{}, {}]",
                    separation.0, separation.1
                )
            }
            Self::PoisonEnclosure { a, b } => format!("first={a:?} second={b:?}"),
            Self::Uncertified {
                a,
                b,
                shared,
                arm,
                spent,
            } => {
                let spent =
                    spent.map_or_else(String::new, |depth| format!(" max_cell_depth={depth}"));
                format!(
                    "first={a:?} second={b:?} {} {}{spent}",
                    shared.payload(),
                    arm.name()
                )
            }
            Self::TangencyUnread {
                a,
                b,
                vertex,
                edge,
                of,
            } => {
                let of = of.name();
                format!("first={a:?} second={b:?} {vertex:?} {of} {edge:?}")
            }
            Self::TangentContact {
                a,
                b,
                shared,
                radius,
                failed,
            } => format!(
                "first={a:?} second={b:?} {} {} {radius:e}",
                shared.payload(),
                failed.name()
            ),
            Self::CollapsedChart { face, side, vertex } => {
                format!("{}={face:?} {vertex:?}", side.name())
            }
            Self::TurnContradicted { a, b, edge } => format!("first={a:?} second={b:?} {edge:?}"),
            Self::EmptyScope { side } => side.name().to_owned(),
            Self::MaterialUnread { side, face, what } => {
                format!("{}={face:?} {what}", side.name())
            }
        }
    }

    /// The refusal's stable class name, for reports and the goldening
    /// form.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Sliver { .. } => "sliver",
            Self::BandGap { .. } => "band_gap",
            Self::BracketBudget { .. } => "bracket_budget",
            Self::Budget { .. } => "budget",
            Self::Floor { .. } => "floor",
            Self::Unsupported { .. } => "unsupported",
            Self::WitnessUnverified { .. } => "witness_unverified",
            Self::BoxDependent { .. } => "box_dependent",
            Self::PoisonEnclosure { .. } => "poison_enclosure",
            Self::EmptyScope { .. } => "empty_scope",
            Self::Uncertified { .. } => "uncertified",
            Self::TangencyUnread { .. } => "tangency_unread",
            Self::TangentContact { .. } => "tangent_contact",
            Self::CollapsedChart { .. } => "collapsed_chart",
            Self::TurnContradicted { .. } => "turn_contradicted",
            Self::MaterialUnread { .. } => "material_unread",
        }
    }

    /// **The refusal in words, into `f`**, each face and scope named with
    /// its side as `sides` writes it: the first side's, then the
    /// second's. A side is written by its caller, so a caller writing a
    /// sentence of its own says each side in its own terms.
    ///
    /// # Errors
    ///
    /// The writer's.
    pub fn say<W: core::fmt::Write + ?Sized>(
        &self,
        f: &mut W,
        sides: [&dyn Fn(&mut W) -> core::fmt::Result; 2],
    ) -> core::fmt::Result {
        let [first, second] = sides;
        match self {
            Self::Sliver {
                predicate,
                a,
                b,
                near: None,
            } => {
                write!(f, "the separation of face {a:?} of ")?;
                first(f)?;
                write!(f, " and face {b:?} of ")?;
                second(f)?;
                // A bound is undecided past it alone ([`Ask::reading_at`]).
                let at = if *predicate == ClearanceRead::Margin.erased() {
                    "is past its bound by a length wholly"
                } else {
                    "sits wholly"
                };
                write!(
                    f,
                    " {at} inside {predicate}'s ambiguity band, so no refinement can decide it"
                )
            }
            Self::Sliver {
                predicate,
                a,
                b,
                near: Some(n),
            } => {
                write!(f, "beside {} of face {a:?} of ", n.shared.payload())?;
                first(f)?;
                write!(f, " and face {b:?} of ")?;
                second(f)?;
                if let StrangerPart::Face(face) = n.stranger {
                    write!(
                        f,
                        ", the {} face {face:?}, with no part off the shared cell, was decided \
                         within the band of the other face at every point of it, its farthest \
                         point standing {:e} to {:e} from it, which {predicate} does not decide \
                         past its band",
                        n.of.name(),
                        n.length.0,
                        n.length.1
                    )
                } else if let StrangerPart::WholeEdge(edge) = n.stranger {
                    write!(
                        f,
                        ", the edge {edge:?} of the {} face, which meets the shared cell, was \
                         decided within {:e} of the other face at every point of it, which \
                         {predicate} does not decide past its band",
                        n.of.name(),
                        n.length.1
                    )
                } else {
                    write!(
                        f,
                        ", a point of {} was found {:e} to {:e} from a point of the other \
                         face, a distance {predicate} does not decide past its band",
                        n.stranger.on(n.of),
                        n.length.0,
                        n.length.1
                    )
                }
            }
            Self::BandGap {
                predicate,
                a,
                b,
                near: Some(n),
                ..
            } => {
                write!(f, "beside {} of face {a:?} of ", n.shared.payload())?;
                first(f)?;
                write!(f, " and face {b:?} of ")?;
                second(f)?;
                write!(
                    f,
                    ", the least distance of {} to the other face lies in [{:e}, {:e}] m, its \
                     lower end inside {predicate}'s ambiguity band when its refinement stalled, \
                     so the band decided nothing of it",
                    n.stranger.on(n.of),
                    n.length.0,
                    n.length.1
                )
            }
            Self::BandGap {
                predicate,
                a,
                b,
                separation: (lo, hi),
                near: None,
            } => {
                write!(f, "the least distance between face {a:?} of ")?;
                first(f)?;
                write!(f, " and face {b:?} of ")?;
                second(f)?;
                write!(
                    f,
                    ", which share nothing, lies in [{lo:e}, {hi:e}] m, its lower end inside \
                     {predicate}'s ambiguity band when the bracket was wholly in it or its \
                     refinement stalled, so the band decided nothing of them"
                )
            }
            Self::BracketBudget {
                predicate,
                a,
                b,
                stop,
                near: Some(n),
                ..
            } => {
                write!(f, "beside {} of face {a:?} of ", n.shared.payload())?;
                first(f)?;
                write!(f, " and face {b:?} of ")?;
                second(f)?;
                write!(
                    f,
                    ", the least distance of {} to the other face lies in [{:e}, {:e}] m, which \
                     {predicate}'s ambiguity band does not decide, ",
                    n.stranger.on(n.of),
                    n.length.0,
                    n.length.1
                )?;
                match stop {
                    BracketBudget::Pairs { max_bracket_pairs } => {
                        write!(f, "after {max_bracket_pairs} cuts, its budget")
                    }
                    BracketBudget::Decisions { max_decisions } => write!(
                        f,
                        "when the query took {max_decisions} decisions, its work bound"
                    ),
                    BracketBudget::Depth { max_cell_depth } => at_the_depth(f, *max_cell_depth),
                }
            }
            Self::BracketBudget {
                predicate,
                a,
                b,
                stop,
                separation: (lo, hi),
                near: None,
            } => {
                write!(f, "the least distance between face {a:?} of ")?;
                first(f)?;
                write!(f, " and face {b:?} of ")?;
                second(f)?;
                write!(
                    f,
                    ", which share nothing, lies in [{lo:e}, {hi:e}] m, across the edge of \
                     {predicate}'s ambiguity band, still undecided "
                )?;
                match stop {
                    BracketBudget::Pairs { max_bracket_pairs } => {
                        write!(f, "when its bracket reached {max_bracket_pairs} cell pairs")
                    }
                    BracketBudget::Decisions { max_decisions } => write!(
                        f,
                        "when the query took {max_decisions} decisions, its work bound"
                    ),
                    BracketBudget::Depth { max_cell_depth } => at_the_depth(f, *max_cell_depth),
                }
            }
            Self::Budget { stop, a, b } => {
                let pair = |f: &mut W| -> core::fmt::Result {
                    write!(f, "face {a:?} of ")?;
                    first(f)?;
                    write!(f, " and face {b:?} of ")?;
                    second(f)
                };
                match stop {
                    CellBudget::Depth { max_cell_depth } => {
                        f.write_str("a cell pair of ")?;
                        pair(f)?;
                        f.write_str(" is still undecided ")?;
                        at_the_depth(f, *max_cell_depth)
                    }
                    CellBudget::Pairs { max_cell_pairs } => {
                        write!(
                            f,
                            "the query examined {max_cell_pairs} cell pairs, its budget, with \
                             pairs still undecided, the first of them of "
                        )?;
                        pair(f)
                    }
                    CellBudget::Decisions { max_decisions } => {
                        write!(
                            f,
                            "the query took {max_decisions} decisions, its work bound, with \
                             pairs still undecided, the first of them of "
                        )?;
                        pair(f)
                    }
                    CellBudget::HeadCuts {
                        edge,
                        reached,
                        max_run_cuts,
                    } => {
                        f.write_str("beside a cell shared by ")?;
                        pair(f)?;
                        write!(
                            f,
                            ", the edge {edge:?}, which meets it, was followed {reached:e} m \
                             from it, where it is still within the band of the other face, in \
                             {max_run_cuts} cuts, its budget, and where it leaves the band is \
                             not decided"
                        )
                    }
                    CellBudget::WitnessCells { max_witness_cells } => {
                        f.write_str("beside a cell shared by ")?;
                        pair(f)?;
                        write!(
                            f,
                            ", a face with no part off the shared cell was searched for a \
                             point more than the band from the other face over \
                             {max_witness_cells} of its cells, its budget, with cells still \
                             live that may hold one"
                        )
                    }
                }
            }
            Self::Floor { at, a, b } => {
                let pair = |f: &mut W| -> core::fmt::Result {
                    write!(f, "face {a:?} of ")?;
                    first(f)?;
                    write!(f, " and face {b:?} of ")?;
                    second(f)
                };
                match at {
                    CellFloor::Cell => {
                        f.write_str("a cell pair of ")?;
                        pair(f)?;
                        f.write_str(
                            " could not be bisected: its midpoint lands on an endpoint, so the \
                             f64 grid itself is the bound",
                        )
                    }
                    CellFloor::Run { of, stranger } => {
                        f.write_str("beside a cell shared by ")?;
                        pair(f)?;
                        write!(
                            f,
                            ", the distance of {} to the other face reached a piece and a cell \
                             neither of which halves, so the f64 grid itself is the bound, and \
                             is still neither past the band nor within it",
                            stranger.on(*of)
                        )
                    }
                    CellFloor::Head { edge, reached } => {
                        f.write_str("beside a cell shared by ")?;
                        pair(f)?;
                        write!(
                            f,
                            ", the edge {edge:?}, which meets it, was followed {reached:e} m \
                             from it, where it is still within the band of the other face, \
                             until it no longer went on, its next piece undecided at the least \
                             length the reading cuts to, and where it leaves the band is not \
                             decided"
                        )
                    }
                    CellFloor::Witness => {
                        f.write_str("beside a cell shared by ")?;
                        pair(f)?;
                        f.write_str(
                            ", a face with no part off the shared cell was searched for a \
                             point more than the band from the other face, and reached a cell \
                             that may hold one and does not halve, so the f64 grid itself is \
                             the bound",
                        )
                    }
                }
            }
            Self::Unsupported {
                carrier,
                face,
                side,
            } => {
                write!(
                    f,
                    "the clearance engine cannot answer for face {face:?} of "
                )?;
                side.of(sides)(f)?;
                write!(f, ": it is {carrier}")
            }
            Self::WitnessUnverified { what, a, b } => {
                write!(f, "a pair of face {a:?} of ")?;
                first(f)?;
                write!(f, " and face {b:?} of ")?;
                second(f)?;
                write!(
                    f,
                    " the interval pass found below the lower bound or within the upper one was \
                     not confirmed by the verifier: {what}"
                )
            }
            Self::PoisonEnclosure { a, b } => {
                write!(f, "the enclosure between face {a:?} of ")?;
                first(f)?;
                write!(f, " and face {b:?} of ")?;
                second(f)?;
                f.write_str(" did not evaluate, which is geometry, not a budget")
            }
            Self::BoxDependent { a, b, separation } => {
                write!(f, "the closest pair of face {a:?} of ")?;
                first(f)?;
                write!(f, " and face {b:?} of ")?;
                second(f)?;
                write!(
                    f,
                    " reaches [{}, {}] over the parameter box: it may be within the upper bound \
                     at some of its points and past it at others, so the box does not decide it; \
                     a narrower box may",
                    separation.0, separation.1
                )
            }
            Self::TurnContradicted { a, b, edge } => {
                write!(f, "face {a:?} of ")?;
                first(f)?;
                write!(f, " and face {b:?} of ")?;
                second(f)?;
                write!(
                    f,
                    " leave their shared edge {edge:?} the other way than the body's own \
                     validity check read there, which is a defect in one of the two readings"
                )
            }
            Self::EmptyScope { side } => {
                f.write_str("the scope of ")?;
                side.of(sides)(f)?;
                f.write_str(" names no face, so there is nothing to measure")
            }
            Self::Uncertified {
                a,
                b,
                shared,
                arm,
                spent,
            } => {
                write!(f, "face {a:?} of ")?;
                first(f)?;
                write!(f, " and face {b:?} of ")?;
                second(f)?;
                write!(
                    f,
                    " touch through {}, and the {} certificate did not discharge them",
                    shared.payload(),
                    arm.name()
                )?;
                if let Some(max_cell_depth) = spent {
                    f.write_str(" ")?;
                    at_the_depth(f, *max_cell_depth)?;
                }
                Ok(())
            }
            Self::TangentContact {
                a,
                b,
                shared,
                radius,
                failed,
            } => {
                write!(f, "face {a:?} of ")?;
                first(f)?;
                write!(f, " and face {b:?} of ")?;
                second(f)?;
                write!(
                    f,
                    " leave {} along one tangent ray, and at a point of it {}",
                    shared.payload(),
                    failed.clause(*radius)
                )
            }
            Self::TangencyUnread {
                a,
                b,
                vertex,
                edge,
                of,
            } => {
                let (on, along) = match of {
                    Which::First => (a, b),
                    Which::Second => (b, a),
                };
                write!(f, "face {a:?} of ")?;
                first(f)?;
                write!(f, " and face {b:?} of ")?;
                second(f)?;
                write!(
                    f,
                    " share {vertex:?} alone, where edge {edge:?} of face {on:?} leaves along \
                     face {along:?}, tangent to it inside its corner, and the validity check did \
                     not decide which side of that face the edge bends to"
                )
            }
            Self::CollapsedChart { face, side, vertex } => {
                write!(f, "the chart of face {face:?} of ")?;
                side.of(sides)(f)?;
                write!(
                    f,
                    " collapses a chart side to its vertex {vertex:?} near a touching pair, and no \
                     certificate reads the chart there"
                )
            }
            Self::MaterialUnread { side, face, what } => {
                f.write_str("whether a part of ")?;
                side.of(sides)(f)?;
                if let Some(face) = face {
                    write!(f, ", the part face {face:?} bounds,")?;
                }
                f.write_str(" lies in the material of ")?;
                side.other().of(sides)(f)?;
                write!(f, " was not read: {what}")
            }
        }
    }
}

/// The refusal where no caller names the sides: the first side and
/// the second.
impl core::fmt::Display for EngineRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.say(
            f,
            [
                &|f: &mut core::fmt::Formatter<'_>| f.write_str("the first side"),
                &|f: &mut core::fmt::Formatter<'_>| f.write_str("the second side"),
            ],
        )
    }
}

impl core::error::Error for EngineRefusal {}

/// **A cell of the boundary complex two scopes share**: where a
/// touching pair touches, and where two scopes that meet meet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SharedCell {
    /// A vertex both faces bound on.
    Vertex(VertexKey),
    /// An edge both faces bound on, or one face's own seam.
    Edge(EdgeKey),
    /// One face, in both scopes or against itself.
    Face(FaceKey),
}

impl SharedCell {
    /// The cell, for a payload.
    pub fn payload(&self) -> String {
        match self {
            Self::Vertex(v) => format!("vertex {v:?}"),
            Self::Edge(e) => format!("edge {e:?}"),
            Self::Face(f) => format!("face {f:?}"),
        }
    }
}

/// **The local certificate a touching pair needs**: the arms of
/// ERROR-DESIGN's *Self-intersection scope* clause, and the injectivity a
/// face has by its carrier's kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CertificateArm {
    /// A face on an analytic carrier, one-to-one by kind.
    ByKind,
    /// Within one face: a strongly monotone projection.
    Monotone,
    /// Across a shared edge or vertex: departure to opposite sides.
    Departure,
    /// Two faces that leave a shared edge or vertex in one tangent
    /// plane, parted at second order: across a wedge-0/2π edge (tier 3's
    /// `EdgeClass::End`), and at a vertex two faces share alone with an
    /// edge of each tied there. A pair it does not decide splits, or
    /// refuses naming it where no smaller cell would decide it: no run, a
    /// face stuck at the edge, two faces with no analytic carrier that the
    /// quadric between them does not part or read, or the vertex of a lens
    /// its pencil does not read.
    SecondOrder,
    /// Within one spline face, at a side its chart collapses to a
    /// vertex: the blow-up `S − x = t·D`, a plane through the side's point
    /// parting two cells apart along it.
    CollapsedSide,
}

impl CertificateArm {
    /// The arm's stable name.
    pub fn name(self) -> &'static str {
        match self {
            Self::ByKind => "by_kind",
            Self::Monotone => "monotone",
            Self::Departure => "departure",
            Self::SecondOrder => "second_order",
            Self::CollapsedSide => "collapsed_side",
        }
    }
}

/// **Why [`min_separation`] has no bracket**: the four arms of
/// [`EngineRefusal`] its walk can raise. It decides no cell and holds
/// no budget it could exhaust, so a sliver, a budget and an unverified
/// witness are the bound sweep's and never this door's.
#[derive(Debug, Clone, PartialEq)]
pub enum MinSeparationRefusal {
    /// [`EngineRefusal::Unsupported`].
    Unsupported {
        /// The carrier class, named.
        carrier: &'static str,
        /// The face that carries it.
        face: FaceKey,
        /// The side it is on.
        side: Which,
    },
    /// [`EngineRefusal::PoisonEnclosure`].
    PoisonEnclosure {
        /// The pair's face on the first side.
        a: FaceKey,
        /// Its face on the second side.
        b: FaceKey,
    },
    /// [`EngineRefusal::EmptyScope`].
    EmptyScope {
        /// The side whose scope it is (the first, when both are empty).
        side: Which,
    },
}

impl MinSeparationRefusal {
    /// The refusal as the engine's whole vocabulary spells it.
    pub fn engine(&self) -> EngineRefusal {
        match *self {
            Self::Unsupported {
                carrier,
                face,
                side,
            } => EngineRefusal::Unsupported {
                carrier,
                face,
                side,
            },
            Self::PoisonEnclosure { a, b } => EngineRefusal::PoisonEnclosure { a, b },
            Self::EmptyScope { side } => EngineRefusal::EmptyScope { side },
        }
    }

    /// [`EngineRefusal::payload`], for this arm.
    pub fn payload(&self) -> String {
        self.engine().payload()
    }

    /// [`EngineRefusal::name`], for this arm.
    pub fn name(&self) -> &'static str {
        self.engine().name()
    }
}

/// [`EngineRefusal`]'s `Display`, for this arm.
impl core::fmt::Display for MinSeparationRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(&self.engine(), f)
    }
}

impl core::error::Error for MinSeparationRefusal {}

/// **A part of a face not decided past the band of another face it shares
/// a cell with** ([`EngineRefusal::Sliver`], [`EngineRefusal::BandGap`],
/// [`EngineRefusal::BracketBudget`]). [`StrangerPart`] says what the part
/// is, and so whether it meets the shared cell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NearPart {
    /// The cell the two faces share.
    pub shared: SharedCell,
    /// The side whose face the part is of.
    pub of: Which,
    /// The part.
    pub stranger: StrangerPart,
    /// A distance between the part and the other face, `(lo, hi)` in
    /// metres. Which one:
    /// - in a [`EngineRefusal::Sliver`], for an edge, a vertex or a rest:
    ///   between the two points found, one on the part and one on the other
    ///   face, a distance from above of the part's least and not the least
    ///   itself;
    /// - in a [`EngineRefusal::BandGap`] or a
    ///   [`EngineRefusal::BracketBudget`]: the bracket of the part's least.
    ///   A rest's is of the rest alone, its edge's own least being zero;
    /// - for a [`StrangerPart::WholeEdge`]: zero, and the level every point
    ///   of the edge was decided within;
    /// - for a [`StrangerPart::Face`]: how far that face's farthest point
    ///   stands from the other face, from below by a station on it, and
    ///   from above by the greatest bound a cell of it was decided within.
    pub length: (f64, f64),
}

/// A part of a face beside what it shares with another, by key
/// ([`NearPart`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrangerPart {
    /// An edge that does not meet what the two faces share.
    Edge(EdgeKey),
    /// A vertex that does not lie on it.
    Vertex(VertexKey),
    /// **The rest of an edge that meets what the two faces share**: what is
    /// left of it past the stretch at each such end that stays within the
    /// band and ε of the other face (its head). It does not meet what they
    /// share, though its edge does.
    Rest(EdgeKey),
    /// A whole edge that meets what the two faces share, every point of it
    /// decided within the band and ε of the other face, so none of it is
    /// past the band (DESIGN `[topology.tiers]`: "an edge with no rest
    /// refuses").
    WholeEdge(EdgeKey),
    /// A whole face with no part off what it shares with the other,
    /// every point of it decided within the band of the other face
    /// (DESIGN `[topology.tiers]`: "a face refuses as within the band
    /// only where every point of it is decided so"). The clause mandates
    /// the refusal; naming the face here is this type's shape, not the
    /// clause's words. Its [`NearPart::length`] brackets how far the face's farthest point
    /// stands from the other face.
    Face(FaceKey),
}

impl StrangerPart {
    /// The part in words, of the face on the side `of`.
    fn on(self, of: Which) -> impl core::fmt::Display {
        core::fmt::from_fn(move |f| {
            let of = of.name();
            match self {
                Self::Edge(e) => write!(
                    f,
                    "the edge {e:?} of the {of} face, which does not meet the shared cell,"
                ),
                Self::Vertex(v) => write!(
                    f,
                    "the vertex {v:?} of the {of} face, which is not on the shared cell,"
                ),
                Self::Rest(e) => write!(
                    f,
                    "the rest of the edge {e:?} of the {of} face, which meets the shared cell, \
                     past where it is within the band beside that cell,"
                ),
                Self::WholeEdge(e) => write!(
                    f,
                    "the whole edge {e:?} of the {of} face, which meets the shared cell,"
                ),
                Self::Face(k) => write!(f, "the whole {of} face {k:?}"),
            }
        })
    }
}

/// A cell pair stopped at the depth budget, as every refusal of it says so.
fn at_the_depth<W: core::fmt::Write + ?Sized>(f: &mut W, max_cell_depth: u32) -> core::fmt::Result {
    write!(
        f,
        "with a cell cut {max_cell_depth} times, the depth budget"
    )
}

/// **Which budget stopped a bracket of a least distance**
/// ([`EngineRefusal::BracketBudget`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BracketBudget {
    /// The bracket's own: the cell pairs it read, or, of a part beside what
    /// two faces share, those it cut.
    Pairs {
        /// The bound.
        max_bracket_pairs: usize,
    },
    /// The question's work bound ([`Budgets::max_decisions`]), which its
    /// brackets spend with its walk. Of two faces that share nothing alone:
    /// a part's reading asks its own cuts.
    Decisions {
        /// The bound.
        max_decisions: u64,
    },
    /// The walk's depth ([`Budgets::max_cell_depth`]): the pair that holds
    /// the bracket's lower end has a cell that is not cut further. Of two
    /// faces that share nothing alone: a part's reading has no depth.
    Depth {
        /// The bound.
        max_cell_depth: u32,
    },
}

/// Which budget stopped the subdivision.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CellBudget {
    /// One cell pair's split would have halved a cell at the depth budget
    /// ([`Budgets::max_cell_depth`]), and past it where the question may
    /// go on ([`FINE_SPLITS`]).
    Depth {
        /// The bound.
        max_cell_depth: u32,
    },
    /// The query had reached [`Budgets::max_cell_pairs`]; this pair was
    /// still on the frontier and is refused rather than forgotten.
    Pairs {
        /// The bound.
        max_cell_pairs: usize,
    },
    /// The query had counted more than [`Budgets::max_decisions`]
    /// decisions; this pair would still have split, and is refused.
    Decisions {
        /// The bound.
        max_decisions: u64,
    },
    /// **An edge's reading from an end on what two faces share stopped on
    /// its cuts**, at a point of the edge still within the band of the
    /// other face (`docs/DESIGN.md` `[topology.tiers]`, an edge's head),
    /// and what is left of the edge reads inside the band: whether the
    /// edge comes back into the band, or never left it, is not decided.
    HeadCuts {
        /// The edge.
        edge: EdgeKey,
        /// How far from its end the reading reached, in metres.
        reached: f64,
        /// The bound.
        max_run_cuts: u32,
    },
    /// The injectivity question's wholeness search, for a face with no
    /// part off what it shares with the other, read this many of its
    /// cells, its budget, with cells still live that may hold a point of
    /// the face more than the band from the other face.
    WitnessCells {
        /// The bound.
        max_witness_cells: u32,
    },
}

/// **Which search could cut no finer**: nothing it still had to cut has a
/// midpoint strictly between its ends on the `f64` grid, or, of a head,
/// is long enough to matter to the band. No budget moves it.
///
/// A search that cuts one thing at a time asks this of it before its
/// budget, so one stopped by both there is stopped here. Two are not:
/// the wholeness search has many cells live, and is
/// [`CellBudget::WitnessCells`]'s while any is ([`Self::Witness`]); and an
/// injectivity pair cut on past the walk's depth budget keeps the depth's
/// refusal, the first it met, whatever stops it further down.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CellFloor {
    /// The walk's cell pair: its midpoint on the split axis lands on an
    /// endpoint.
    Cell,
    /// The injectivity question's part reading beside a shared cell, a
    /// bracket of the distance from `stranger` to the other face: neither
    /// the piece of the part nor the cell of the face it was read against
    /// halves, and the bracket is still neither past the band nor within
    /// it.
    Run {
        /// The side whose face the part is of.
        of: Which,
        /// The part read: an edge, a vertex or an edge's rest.
        stranger: StrangerPart,
    },
    /// The reading of an edge from an end on what two faces share
    /// ([`CellBudget::HeadCuts`]), at a point still within the band of the
    /// other face with no room left to cut its next piece: the piece no
    /// longer halves, or is undecided at a length so far under the band
    /// that it is not cut further.
    Head {
        /// The edge.
        edge: EdgeKey,
        /// How far from its end the reading reached, in metres.
        reached: f64,
    },
    /// The injectivity question's wholeness search, for a face with no
    /// part off what it shares with the other: every cell is read, and one
    /// that may hold a point of the face more than the band from the other
    /// face does not halve. A search with cells still live at its budget
    /// is [`CellBudget::WitnessCells`]'s, whatever it met before: a cell
    /// still live may yet hold the point.
    Witness,
}

/// The predicate name of an escalation that no smaller box could decide,
/// its enclosure WHOLLY inside the ambiguity band `(ε, Kε)` — the
/// ratified terminal-sliver test, the classifier's own verdict
/// ([`geom_core::Indeterminate::terminal_sliver`]) — or `None` when
/// refinement could still decide it.
///
/// One home for both subdivisions: the sweep here refuses by it, and
/// so does the parameter-box driver that hands the engine its leaves,
/// so the two cannot drift apart on what a sliver is.
pub fn sliver(source: &geom_core::Indeterminate) -> Option<geom_core::Predicate> {
    source.terminal_sliver.then_some(source.predicate)
}

/// The counting receipt of one clearance query.
///
/// Each candidate pair is the root of its own subdivision: a cell pair
/// is discharged, violated, refused, ABANDONED unexamined, or split —
/// into two, or into three where the injective walk splits a cell
/// against itself — and `splits` counts each split's children less
/// one. A forest of `candidates` trees counted so has exactly
/// `splits + candidates` leaves, and every leaf is in one of the five
/// buckets. It rides the shipped report, so a consumer re-checks it
/// without trusting this module ([`CellReceipt::holds`]).
///
/// **`abandoned` is what the walk did not examine, spelled rather than
/// hidden.** Calling it `refused` would claim it was tried. The bound
/// sweep abandons the frontier it held when it stops, at a verified
/// violation or, for the injectivity question, at its first refusal;
/// a level that does not fit its pair budget, which it never starts;
/// and a pair that only an upper bound still wanted once
/// that bound is proved, so a bound query that runs to completion with
/// no upper bound has `abandoned == 0`. [`min_separation`] abandons a level that does not
/// fit its pair budget and prices it into the bracket, so a completed
/// bracket can carry `abandoned > 0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CellReceipt {
    /// Candidate face pairs: what the interval BVH did not exclude,
    /// minus the second copy of any pair two scopes of one body named
    /// twice. A face against itself is a candidate. It is the number of
    /// subdivision roots.
    pub candidates: usize,
    /// Cell pairs discharged (separation definitely satisfies the
    /// bound).
    pub discharged: usize,
    /// Cell pairs whose separation definitely violates it.
    pub violated: usize,
    /// Cell pairs whose separation lies definitely within an upper
    /// bound: offered to the verifier as its proof.
    pub within: usize,
    /// Cell pairs refused, typed.
    pub refused: usize,
    /// Cell pairs that were split.
    pub splits: usize,
    /// **A sub-count of `discharged`, not a bucket of its own**: cell
    /// PAIRS discharged VACUOUSLY, because one side's cell was decided
    /// outside its face ([`crate::cell_region`]). Nothing
    /// was measured and nothing decided at the clearance site, so the
    /// pair contributes no discharge width; `outside <= discharged`
    /// ([`CellReceipt::check_outside_is_a_sub_count`], enforced) and
    /// the receipt identity is untouched.
    ///
    /// **Pairs, not cells.** The question the door answers is
    /// per (window, cell) and the sweep asks it per pair, so one cell
    /// proven empty is counted once for every partner it was paired
    /// with. The sweep memoizes the ANSWER so it is computed once, but
    /// the count is a receipt count and receipts count cell pairs.
    pub outside: usize,
    /// **A sub-count of `discharged`**: touching cell pairs discharged by
    /// a local certificate ([`CertificateArm::Monotone`],
    /// [`CertificateArm::Departure`]) rather than by distance.
    pub certified: usize,
    /// **A sub-count of `discharged`**: faces against themselves
    /// discharged whole as injective by their carrier's kind
    /// ([`CertificateArm::ByKind`]), one per face, never subdivided.
    pub by_kind: usize,
    /// Cell pairs the walk never classified: what it still held when the
    /// sweep stopped at its finding, a level that did not fit the pair
    /// budget, and under
    /// [`min_separation`] a level that did not fit the pair budget, each
    /// pair priced into the bracket's `lo` unexamined.
    pub abandoned: usize,
    /// The most splits any cell pair of two faces that share a vertex
    /// alone, routed to the certificate, had taken when the walk came to
    /// split it: how deep the walk reads such pairs, which no budget of
    /// their own caps (the depth budget and the pair budget end the walk).
    /// Not a count of the forest.
    pub vertex_alone_deepest: u32,
}

impl CellReceipt {
    /// The receipt identity (see the type docs).
    pub fn holds(&self) -> bool {
        self.discharged + self.violated + self.within + self.refused + self.abandoned
            == self.splits + self.candidates
    }

    /// **`outside <= discharged`, checked rather than described.**
    ///
    /// A vacuous discharge that was not also counted a discharge is a
    /// bug in the sweep, not a verdict about geometry: it breaks the
    /// forest identity's meaning silently, because
    /// [`CellReceipt::holds`] does not read `outside` and cannot. So
    /// the relation is asserted at every site that mints or folds a
    /// receipt, and a receipt that violates it fails loud instead of
    /// riding a report.
    ///
    /// # Panics
    ///
    /// When `outside > discharged`.
    fn check_outside_is_a_sub_count(&self) {
        assert!(
            self.outside + self.certified + self.by_kind <= self.discharged,
            "a receipt's `outside`, `certified` and `by_kind` are disjoint SUB-COUNTs of \
             `discharged` and this one has outside = {}, certified = {}, by_kind = {} \
             against discharged = {}: a pair discharged without being counted a discharge \
             is a bug in the sweep, not a verdict",
            self.outside,
            self.certified,
            self.by_kind,
            self.discharged
        );
    }

    /// This receipt with another query's folded in. The identity is
    /// additive: a sum of forests is a forest.
    ///
    /// # Panics
    ///
    /// When either receipt has `outside > discharged`.
    #[must_use]
    pub fn plus(self, other: Self) -> Self {
        self.check_outside_is_a_sub_count();
        other.check_outside_is_a_sub_count();
        Self {
            candidates: self.candidates + other.candidates,
            discharged: self.discharged + other.discharged,
            violated: self.violated + other.violated,
            within: self.within + other.within,
            refused: self.refused + other.refused,
            splits: self.splits + other.splits,
            outside: self.outside + other.outside,
            certified: self.certified + other.certified,
            by_kind: self.by_kind + other.by_kind,
            abandoned: self.abandoned + other.abandoned,
            vertex_alone_deepest: self.vertex_alone_deepest.max(other.vertex_alone_deepest),
        }
    }
}

/// **The honest limit, measured rather than asserted** — at what cell
/// width the engine could actually discharge.
///
/// A `Holds` certificate says nothing about cost. These three numbers
/// do: the widest and narrowest 3-D cell diameters at which a pair
/// discharged, and the deepest subdivision any pair needed. A query
/// whose narrowest discharge is orders below its widest is a query
/// where one region did all the work.
///
/// The widening class those numbers belong to — enclosures whose width
/// is driven by the parameter box rather than by the domain cell — is
/// issue 1191's, observed here on a different family.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DischargeWidths {
    /// The largest cell diameter at which a pair discharged, in metres.
    /// `None` when nothing discharged.
    pub widest: Option<f64>,
    /// The smallest, in metres.
    pub narrowest: Option<f64>,
    /// The deepest subdivision any candidate pair reached.
    pub deepest: u32,
}

impl DischargeWidths {
    /// Nothing discharged, nothing subdivided.
    pub fn empty() -> Self {
        Self {
            widest: None,
            narrowest: None,
            deepest: 0,
        }
    }

    fn discharged_at(&mut self, diameter: f64) {
        self.widest = Some(self.widest.map_or(diameter, |w: f64| w.max(diameter)));
        self.narrowest = Some(self.narrowest.map_or(diameter, |w: f64| w.min(diameter)));
    }

    /// These widths with another query's folded in.
    #[must_use]
    pub fn plus(self, other: Self) -> Self {
        let mut out = self;
        if let Some(w) = other.widest {
            out.widest = Some(out.widest.map_or(w, |x: f64| x.max(w)));
        }
        if let Some(w) = other.narrowest {
            out.narrowest = Some(out.narrowest.map_or(w, |x: f64| x.min(w)));
        }
        out.deepest = out.deepest.max(other.deepest);
        out
    }
}

// --------------------------------------------------- the bound walk

/// **The two budgets of one subdivision**, whichever question it
/// answers: [`Sweep`]'s, [`min_separation`]'s, and every caller's that
/// dials either.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Budgets {
    /// The depth budget, per cell ([`DEFAULT_MAX_CELL_DEPTH`]): a cell
    /// `max_cell_depth` cuts made from its window (`at_depth_budget`) is not
    /// split. At the shipped depth or a deeper one the injectivity question
    /// may cut a cell still wide in ε on past it, a counted number of times
    /// ([`FINE_CELL`], [`FINE_SPLITS`]), and the lengths below are of a
    /// chain down to the budget. `0` refuses every split, so a pair is
    /// decided at its root or refused; `d` lets each cell of a pair be cut
    /// `d` times, so a chain of splits from a root is at most `2d` long (a
    /// cell paired with itself halves its one cell, so its splits count
    /// against both sides at once). A cut costs one wherever `cut_at` puts
    /// it: at the midpoint, a chart line or beside a shared one.
    ///
    /// The pair's own split count (`CellPair::depth`) is a second
    /// currency read against this dial and [`CUSP_DEPTH`]: where the
    /// walk probes (the distance question's `probe_here`) and where a cusp
    /// refuses. Each says so where it reads it.
    pub max_cell_depth: u32,
    /// Whole-query cell-pair budget, ENFORCED AT ADMISSION: a split that
    /// would commit the query past this number is refused instead of
    /// taken.
    pub max_cell_pairs: usize,
    /// Whole-query work bound in the funnel's decisions
    /// ([`DEFAULT_MAX_DECISIONS`]), ENFORCED AT ADMISSION as the pair
    /// budget is: a split taken once the walk has counted more decisions
    /// than this is refused instead.
    pub max_decisions: u64,
}

impl Budgets {
    /// [`min_separation`]'s shipped dials: [`DEFAULT_MAX_CELL_DEPTH`] and
    /// [`DEFAULT_MAX_MIN_SEP_PAIRS`].
    pub const MIN_SEPARATION: Self = Self {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: DEFAULT_MAX_MIN_SEP_PAIRS,
        max_decisions: DEFAULT_MAX_DECISIONS,
    };
}

/// **The bound question's walk**: the question, the band it is decided
/// at, and the two budgets.
#[derive(Debug, Clone, Copy)]
pub struct Sweep {
    /// Which question ([`ClearanceBound`]).
    pub bound: ClearanceBound,
    /// The linear band every compare classifies against: the clearance
    /// site's and the cells' and stations' ([`crate::cell_region`]).
    pub band: Band,
    /// How far the walk may subdivide.
    pub budgets: Budgets,
}

/// **What a share-nothing pair's bracket that stalls in the band does**
/// in the injectivity question. The bracket of two faces that share
/// nothing is refined against the band (`least_distance`). Wholly in the
/// band, it refuses [`EngineRefusal::BandGap`] under either policy. With
/// only its lower end in the band when its refinement stalls, its upper
/// end past it, the question's policy decides.
///
/// Two rules for one bracket, each kept from the side of the gate's merge
/// of main it came from: main's callers refuse at the stall, and the
/// at-rest gate and the shell's cavity question walk on, as they did
/// before the merge. Whether they should be one rule is
/// `work/embedgate/main-s-share-nothing-bracket-refuses-band-gap-inside-the-gates-at-rest-question-on-two-valid-bodies.md`'s.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtStall {
    /// The stall refuses [`EngineRefusal::BandGap`], carrying the
    /// bracket: main's callers (`share_nothing_rows`).
    Refuses,
    /// The stall hands the pair back to the walk, whose own proof and
    /// budgets decide it: the at-rest gate's ([`embedded_at_rest`]) and
    /// the shell's cavity question's.
    Walks,
}

/// What [`Sweep::run`] answers: the verdict, its receipt, and the
/// measured limit.
#[derive(Debug, Clone, PartialEq)]
pub struct BoundReport<W> {
    /// The trichotomy.
    pub verdict: BoundVerdict<W>,
    /// The counting receipt.
    pub receipt: CellReceipt,
    /// The measured discharge widths.
    pub widths: DischargeWidths,
    /// **The certified cell pairs whose two cells are on DIFFERENT
    /// faces, per face pair** — departure across an edge or vertex the
    /// two faces share, or, for a pair the departure splits on two faces
    /// on one sphere record, the one-chart reading (`one_sphere`) — keyed by the
    /// pair's faces in key order. A
    /// sub-count of [`CellReceipt::certified`]. A row that pins a count
    /// for every face pair that shares a vertex goes red when the sweep
    /// stops examining any one such pair, which neither the monotone
    /// self-pairs nor another pair's certificates can hide.
    pub across: BTreeMap<(FaceKey, FaceKey), usize>,
    /// **The certified cell pairs across faces whose certificate read a
    /// face at a corner** of its boundary, through the vertex where a
    /// curved edge meets another ([`injective`]'s corner presentation).
    /// A sub-count of the [`BoundReport::across`] counts' sum.
    pub cornered: usize,
    /// **How many readings of the faces' regions the answer rests on**:
    /// distinct (window, cell) pairs [`crate::cell_region`] read as
    /// `Inside` or `Outside`, whichever partner they were paired with,
    /// and distinct witness stations a face's point door placed
    /// ([`crate::cell_region::station_region`]). Zero says the faces'
    /// regions were never read into the answer.
    pub decided: usize,
}

/// **The E7 trichotomy**, with the verifier's witness where a pair
/// answers: the holding arms, the violated arms, and the typed refusal.
///
/// A lower bound's violation outranks everything: a pair closer than
/// the lower bound is closer than any upper one too. A refusal outranks
/// a holding answer, which is never presented over an unknown. For a
/// metric bound that ranking is over the whole walk; the injectivity
/// question ends at its first finding, so its violation is one met
/// before any refusal ([`Sweep::run`]).
#[derive(Debug, Clone, PartialEq)]
pub enum BoundVerdict<W> {
    /// A bound with no upper end holds over both carrier windows minus
    /// the cells decided outside their faces.
    Holds,
    /// A bound with an upper end holds: any lower end holds as
    /// [`Self::Holds`] says, and the verifier's pair lies within the
    /// upper end, which proves it.
    Within(W),
    /// A definite violation of the lower bound, confirmed by the
    /// verifier.
    Violated(W),
    /// The injectivity question's own conviction: two cells shown to
    /// cross ([`SideChange`]), which no verifier reads.
    Crossed(SideChange),
    /// The upper bound is violated: every cell pair is certified clear
    /// of it, so no pair of the two scopes lies within it.
    Exceeded,
    /// Typed, never silence.
    Refused(EngineRefusal),
}

/// **A cell pair the interval pass found violating, or could not
/// decide**, as the sweep hands it to the verifier.
///
/// The verifier's duty: answer `Ok` only for a concrete pair of points,
/// one in each of the two cells, whose separation it has itself decided
/// violates the bound, by a computation independent of the interval
/// pass; otherwise `Err` with what it found. The sweep stops at the
/// first `Ok` and takes it as the witness without re-checking it. For
/// the witness to be a pair of FACE points rather than carrier-window
/// points, the verifier draws its points from
/// [`Candidate::on_face_stations`]; the sweep cannot tell whether it
/// did.
pub struct Candidate<'s, 'b, T: Real> {
    x: &'s Window<'b, T>,
    ca: Cell,
    ia: usize,
    y: &'s Window<'b, T>,
    cb: Cell,
    ib: usize,
    region: &'s mut RegionMemo,
    /// Two scopes that meet: the cell they meet on, and its station on
    /// each face.
    meeting: Option<(SharedCell, Stations, Stations)>,
    /// What the verifier is asked to confirm.
    ask: Ask,
    /// Where the verifier says an upper bound's pair held at its own
    /// point only ([`Enclosure::box_dependent`]).
    box_dependent: &'s core::cell::Cell<Option<(f64, f64)>>,
}

impl<'s, T: Real> Candidate<'s, '_, T> {
    /// The two faces, the first side's then the second's.
    pub fn faces(&self) -> (FaceKey, FaceKey) {
        (self.x.face, self.y.face)
    }

    /// **The cell two scopes meet on**, where this candidate is their
    /// meeting rather than a cell pair: their separation is 0 there, and
    /// [`Self::on_face_stations`] offers that cell's own stations.
    pub fn meeting(&self) -> Option<SharedCell> {
        self.meeting.as_ref().map(|(cell, _, _)| *cell)
    }

    /// What this candidate is offered for: a violation of the lower
    /// bound, or the upper bound's proof.
    pub fn ask(&self) -> Ask {
        self.ask
    }

    /// **The pair's reading over every realization the lane covers**:
    /// the two windows' carriers at the lane's enclosure, from which a
    /// fixed pair of stations' separation is enclosed over the whole
    /// parameter box ([`Enclosure::separation`]).
    pub fn enclosure(&self) -> Enclosure<'s> {
        let coincident = self
            .meeting
            .as_ref()
            .and_then(|(_, a, b)| match (&a[..], &b[..]) {
                ([a], [b]) => Some((*a, *b)),
                _ => None,
            });
        let whole = |w: &Window<'_, T>| w.region == Region::Whole && w.placed.is_none();
        Enclosure {
            a: self.x.surface.clone(),
            b: self.y.surface.clone(),
            coincident,
            one_patch: self.x.face == self.y.face
                && core::ptr::eq(self.x.body, self.y.body)
                && whole(self.x)
                && whole(self.y),
            box_dependent: self.box_dependent,
        }
    }
}

/// **A candidate's carriers at the lane's enclosure** ([`Candidate::enclosure`]).
///
/// An upper bound over a parameter box is universal: at EVERY point of
/// the box some pair is within it. A pair the verifier confirms on one
/// realization (an `f64` rebuild at one point) proves it at that point;
/// the same two stations read on these carriers prove it at every
/// point, because a station the point door placed on its face is placed
/// for every realization the lane covers
/// ([`Candidate::on_face_stations`]) and the enclosure of its point
/// covers each realization's point.
#[derive(Debug, Clone)]
pub struct Enclosure<'s> {
    a: Surface<Interval>,
    b: Surface<Interval>,
    /// A meeting's two stations ([`Candidate::meeting`]): one point of
    /// M — the shared vertex, or one vertex of one face — read on each
    /// side.
    coincident: Option<((f64, f64), (f64, f64))>,
    /// Whether the two sides are one face read against itself over its
    /// whole patch ([`Region::Whole`]), so that every chart rectangle
    /// between two of its stations lies in the face ([`Self::joins`]).
    one_patch: bool,
    box_dependent: &'s core::cell::Cell<Option<(f64, f64)>>,
}

impl Enclosure<'_> {
    /// The separation of station `a` of the first face and station `b`
    /// of the second, enclosed over every realization the lane covers.
    ///
    /// A meeting's own two stations read one point of M on each face —
    /// the vertex they share, on both faces at every realization — so
    /// the faces' separation there is 0, read off topology. Enclosed as
    /// the difference of two independent evaluations it would widen with
    /// the box (the dependency problem) where nothing varies.
    pub fn separation(&self, a: (f64, f64), b: (f64, f64)) -> Interval {
        let bits = |(u, v): (f64, f64)| (u.to_bits(), v.to_bits());
        if self
            .coincident
            .is_some_and(|(p, q)| (bits(p), bits(q)) == (bits(a), bits(b)))
        {
            return Interval::from_f64(0.0);
        }
        let at = |x: f64| Interval::from_bounds(x, x);
        (self.a.eval(at(a.0), at(a.1)) - self.b.eval(at(b.0), at(b.1))).norm()
    }

    /// **Whether the face joins station `a` to station `b` within the
    /// band**, so that the two are one point of the boundary there and
    /// no crossing. Only for one face read against its own whole patch,
    /// where every chart rectangle between two of its points lies in the
    /// face. The chart path is the polyline through `k + 1` stops from
    /// `a` to `b`, each leg in the rectangle its two stops span, and the
    /// patch over that rectangle in the hull of its restricted control
    /// points ([`NurbsSurface::rect_net`]). Where every such point is
    /// decided within the band of the path's middle point, a coincidence
    /// at `ClearanceRead::SelfGap`, the ball about that point holds the
    /// path's image. `k` runs `1, 4, 16, 64`: one rectangle's corners
    /// stand off a path oblique to the chart's axes by its sides, and
    /// narrower legs shrink them. Any other reading, an undecided one
    /// included, joins nothing.
    ///
    /// At most 85 rectangles are read, each afresh
    /// ([`NurbsSurface::without_rect_memo`]): a leg's rectangle is one
    /// pair's own, so keeping it in the walk's memo would only grow it.
    fn joins(&self, a: (f64, f64), b: (f64, f64), band: Band) -> bool {
        let Some(patch) = self.a.spline_chart().filter(|_| self.one_patch) else {
            return false;
        };
        let patch = patch.without_rect_memo();
        let stop = |i: u32, k: u32| {
            if i == k {
                return b;
            }
            let t = f64::from(i) / f64::from(k);
            (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
        };
        let span = |s: f64, t: f64| (s.min(t), s.max(t));
        let at = |x: f64| Interval::from_bounds(x, x);
        let (mu, mv) = stop(1, 2);
        let centre = self.a.eval(at(mu), at(mv));
        let near = |p: Point3<Interval>| {
            matches!(
                decide(
                    ClearanceRead::SelfGap,
                    Margin::of((p - centre).norm()),
                    band
                ),
                Ok(Sign::Zero)
            )
        };
        [1, 4, 16, 64].into_iter().any(|k| {
            (0..k).all(|i| {
                let (p, q) = (stop(i, k), stop(i + 1, k));
                patch
                    .rect_net(span(p.0, q.0), span(p.1, q.1))
                    .is_some_and(|net| net.into_iter().all(near))
            })
        })
    }

    /// **The verifier's word that the box decides an upper bound's pair
    /// only in part**, the pair's separation over the lane's
    /// realizations being `separation`, which straddles the bound. The
    /// sweep reads it when the verifier declines, and refuses the pair
    /// [`EngineRefusal::BoxDependent`] instead of splitting it: splitting
    /// a cell narrows the stations, never the box.
    pub fn box_dependent(&self, separation: Interval) {
        self.box_dependent.set(separation.ends().map(Ends::pair));
    }
}

// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs); no bracket of T is branched on
impl<T: Decide + CertifiedBounds> Candidate<'_, '_, T> {
    /// **The stations of each cell its face's point door places on the
    /// face**, the first side's then the second's, each a `(u, v)` of
    /// its face's stored chart.
    ///
    /// The lattice is each cell's three `u` and three `v` stations — the
    /// two ends and the midpoint the split rule cuts at — `u`-major, so
    /// at most nine a side. A station is kept when the door places it
    /// `In`, `OnEdge` or `OnVertex` ([`station_region`]). The door reads
    /// at the lane's scalar, so a definite verdict there holds for every
    /// realization it covers, an `f64` rebuild's own chart included.
    ///
    /// Each side's nine stations are placed ONCE, before any pairing:
    /// the question is per (window, station), and asking it inside a
    /// loop over pairs would ask the second side's nine questions once
    /// per admitted station of the first.
    ///
    /// For a meeting ([`Self::meeting`]) the stations are the shared
    /// cell's own: its vertex's chart point on each face, or, for one
    /// face in both scopes, the same stations on both sides.
    ///
    /// **Under the strict question each side gains stations**, where it
    /// can, one for each start the search has: a violation there is a
    /// coincidence, which a lattice almost never holds, so the lattice's
    /// closest pair is carried by Gauss–Newton toward a common point of the two
    /// cells ([`coincidence`]) and offered when both its ends are placed on
    /// their faces. It is a candidate like any station: the verifier decides
    /// it.
    pub fn on_face_stations(self) -> (Stations, Stations)
    where
        T: geom_brep::ScalarLanes,
    {
        if let Some((_, a, b)) = self.meeting {
            return (a, b);
        }
        let mut a = admitted(&mut *self.region, false, self.ia, self.x, self.ca);
        let mut b = admitted(&mut *self.region, true, self.ib, self.y, self.cb);
        if matches!(self.ask, Ask::Below { strict: true, .. }) {
            for (p, q) in coincidence(self.x, self.ca, &a, self.y, self.cb, &b) {
                if Self::placed(&mut *self.region, false, self.ia, self.x, p)
                    && Self::placed(&mut *self.region, true, self.ib, self.y, q)
                {
                    a.push(p);
                    b.push(q);
                }
            }
        }
        (a, b)
    }

    /// **The walk's point door as a [`Door`]**: where the face's point
    /// door places a station of the window of side b (`side_b`) or side a
    /// ([`RegionMemo::station`]), for the task `task` of the windows `x`
    /// and `y`. Borrows only the region, beside the walk's other fields.
    fn station_door<'r>(
        region: &'r mut RegionMemo,
        task: &'r Task,
        (x, y): (&'r Window<'_, T>, &'r Window<'_, T>),
    ) -> impl FnMut(bool, (f64, f64)) -> Option<FaceContainment> + 'r
    where
        T: geom_brep::ScalarLanes,
    {
        move |side_b, p| {
            let (index, w) = if side_b { (task.j, y) } else { (task.i, x) };
            region.station(side_b, index, w, p)
        }
    }

    /// Whether the point door places `(u, v)` of window `index` on its
    /// face — in the window, for a window that is its face.
    fn placed(
        region: &mut RegionMemo,
        side_b: bool,
        index: usize,
        w: &Window<'_, T>,
        (u, v): (f64, f64),
    ) -> bool
    where
        T: geom_brep::ScalarLanes,
    {
        match w.region {
            Region::Whole => w.u.0 <= u && u <= w.u.1 && w.v.0 <= v && v <= w.v.1,
            Region::Trimmed => matches!(
                region.station(side_b, index, w, (u, v)),
                Some(
                    FaceContainment::In | FaceContainment::OnEdge(_) | FaceContainment::OnVertex(_)
                )
            ),
        }
    }
}

/// The `(u, v)` stations of one cell, each in its face's stored chart.
pub type Stations = Vec<(f64, f64)>;

// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs); no bracket of T is branched on
fn admitted<T: geom_brep::ScalarLanes + CertifiedBounds>(
    region: &mut RegionMemo,
    side_b: bool,
    index: usize,
    w: &Window<'_, T>,
    c: Cell,
) -> Stations {
    let stations = |(lo, hi): (f64, f64)| [lo, geom::mid_param(lo, hi), hi];
    let mut out = Vec::with_capacity(9);
    for u in stations(c.u) {
        for v in stations(c.v) {
            if w.region == Region::Whole
                || matches!(
                    region.station(side_b, index, w, (u, v)),
                    Some(
                        FaceContainment::In
                            | FaceContainment::OnEdge(_)
                            | FaceContainment::OnVertex(_)
                    )
                )
            {
                out.push((u, v));
            }
        }
    }
    out
}

/// The clearance walk's query.
const CLEARANCE_PAIRS: geom_core::k_stats::QuerySite = geom_core::k_stats::QuerySite::new(
    "clearance_face_pairs",
    "the face pairs of two scopes whose boxes come within reach",
);

impl Sweep {
    /// The whole inner subdivision: candidate pairs from the interval
    /// BVH, then ONE level-synchronous frontier over all of them.
    ///
    /// `same_body` says the two sides are faces of one body, read into
    /// one frame, and a pair two scopes name in both orders is taken
    /// once. A face against itself is a pair. What the walk does with a
    /// pair whose faces share a cell of M depends on the question:
    ///
    /// - **Strictly positive, one body: injectivity** (ERROR-DESIGN's
    ///   *Self-intersection scope*). A face on an analytic carrier is
    ///   discharged against itself by kind. A cell pair is decided by
    ///   distance only where it does not touch and its faces share no
    ///   cell of M: where neither cell's ball is clear of a cell of M the
    ///   two faces share, or the two cells of one face meet, or the faces
    ///   share an edge or a vertex and distance does not clear the pair, a local
    ///   certificate ([`crate::injective`]) discharges it or it splits,
    ///   and where it may split no finer it refuses
    ///   [`EngineRefusal::Uncertified`].
    /// - **Every other question is metric.** Two faces that share a cell
    ///   of M, or one face in both scopes, are at distance 0, read off
    ///   topology: `0 ≥ c` decides the whole pair, a violation offered
    ///   to `verify` with the shared cell's stations
    ///   ([`Candidate::meeting`]), and `0 ≤ c` is an upper bound's
    ///   proof at every realization, those stations' separation read as
    ///   that 0 ([`Enclosure::separation`]).
    ///
    /// **Breadth, not depth, and the reason is the answer's stability.**
    /// A depth-first walk reaches a violation only after exhausting
    /// whatever it descended into first, so which of two equally true
    /// violations a query reports — and whether it reports one at all
    /// before its budget runs out — depends on the candidate order. A
    /// level-synchronous frontier classifies every cell pair at depth
    /// `d` before any at `d + 1`, so the violation a query reports is
    /// the SHALLOWEST one, and the driver's own frontier idiom (D9) is
    /// the shape it borrows. Order dependence is reduced, not removed:
    /// two violations at the same depth are still separated by the
    /// candidate order, which is the order of the sides' faces.
    ///
    /// **It stops at the first VERIFIED violation, and the injectivity
    /// question at its first refusal too.** `verify` is asked,
    /// in that shallowest-first order, about every cell pair the funnel
    /// classifies violating, and about an indeterminate pair that does
    /// not touch at three places: a subtree's root, a pair with a cell at
    /// the depth budget or past it, and a pair split `max_cell_depth` times in all
    /// (the walk's `probe_here`); its first `Ok` is
    /// the verdict. An `Err` on a pair classified violating is
    /// [`EngineRefusal::WitnessUnverified`] carrying its prose. A
    /// touching pair is never offered: its two cells share a point of M,
    /// and a pair of coincident stations there is no violation. Under
    /// the injectivity question neither is a pair of two faces that
    /// share an edge or a vertex, whose cells distance only clears.
    ///
    /// **The order that makes a finding the first** is the same for a
    /// refusal as for a violation: the faces injective by kind, each
    /// against itself, in the order of the side's faces; then the
    /// frontier, a level at a time, the candidates in ascending order of
    /// their two faces' places in the sides, a split's children in its
    /// cut's order. It reads no address and no hash, so one body asked
    /// twice in one order of its faces reports one finding.
    ///
    /// **Whether a body passes is the shape's; which finding a body that
    /// does not pass is told is the walk's.** A cell's enclosure is a box
    /// on the frame's axes, so the level at which a pair is decided or
    /// refused moves with the pose, and the candidates' order is the
    /// caller's order of faces, which is the body's order of
    /// construction. A body that crosses itself and also holds a place
    /// the engine cannot read is therefore told the crossing in one pose
    /// or order and the refusal in another, and never that it holds.
    /// A metric bound keeps its first refusal and reads on to the end
    /// of the frontier, where only a verified violation outranks it.
    ///
    /// **Its readings are its report's, not the caller's log** (audit
    /// row F41): every decision the walk and `verify` take runs in
    /// [`k_stats::unlogged`]'s scope, so no caller has to keep one.
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
    // (its own ledger paragraph in real.rs); no bracket of T is branched on
    pub fn run<T, W, F>(
        &self,
        wa: &Windows<'_, T>,
        wb: &Windows<'_, T>,
        same_body: bool,
        verify: F,
    ) -> BoundReport<W>
    where
        T: geom_brep::ScalarLanes + CertifiedBounds,
        F: FnMut(Candidate<'_, '_, T>) -> Result<W, String>,
    {
        self.run_at(AtStall::Refuses, wa, wb, same_body, verify)
    }

    /// [`Self::run`] under the stall policy `at_stall` ([`AtStall`]).
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
    // (its own ledger paragraph in real.rs); no bracket of T is branched on
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, dropped (ledger row F41): the engine's undecided reading becomes the pair's sliver refusal"
    )]
    pub(crate) fn run_at<T, W, F>(
        &self,
        at_stall: AtStall,
        wa: &Windows<'_, T>,
        wb: &Windows<'_, T>,
        same_body: bool,
        verify: F,
    ) -> BoundReport<W>
    where
        T: geom_brep::ScalarLanes + CertifiedBounds,
        F: FnMut(Candidate<'_, '_, T>) -> Result<W, String>,
    {
        // Two sides of one body are in one frame: the same-body arms read
        // each window's boundary beside its carrier, both in that frame.
        debug_assert!(
            !same_body || wa.of.iter().chain(&wb.of).all(|w| w.placed.is_none()),
            "two sides of one body are read through no motion"
        );
        k_stats::unlogged("F41", move || {
            let asks = |x: FaceKey, y: FaceKey| wa.asks(x, y) && wb.asks(x, y);
            let (wa, wb) = (&wa.of[..], &wb.of[..]);
            let injective = same_body && matches!(self.bound, ClearanceBound::StrictlyPositive);
            // **The prune threshold carries the BAND.** The tree excludes a
            // pair on a raw `separation_lo > pad`, and the engine decides
            // through the funnel, which calls anything within `escalate` of
            // a bound indeterminate. Padding the farthest bound by the band
            // is what makes the two agree in the only direction that
            // matters: a pair this drops is separated by more than every
            // bound PLUS the funnel's own escalation threshold, so it is one
            // the funnel would have decided clear of each, and a pair inside
            // the band survives to be classified or refused rather than
            // silently held.
            let reach = self.bound.reach() + self.band.escalate();
            let root_a: Vec<Cell> = wa.iter().map(Cell::of).collect();
            let root_b: Vec<Cell> = wb.iter().map(Cell::of).collect();
            let cloud = |c: &Cell| [c.enc];
            // A zero pad still steps every box out an ulp
            // (`Aabb::padded`); here that can only keep a candidate pair,
            // never drop one, and nothing is split at these bounds.
            let tree_a = Bvh::build_bounded(root_a.iter().map(cloud), 0.0);
            let tree_b = Bvh::build_bounded(root_b.iter().map(cloud), 0.0);
            // The unordered de-duplication is the same-body case's own: two
            // scopes of one body can carry a pair in both orders.
            let mut seen: BTreeSet<(FaceKey, FaceKey)> = BTreeSet::new();
            let candidates: Vec<(usize, usize)> = tree_a
                .pairs_within(CLEARANCE_PAIRS, &tree_b, reach)
                .into_iter()
                .filter(|&(i, j)| {
                    let (Some(x), Some(y)) = (wa.get(i), wb.get(j)) else {
                        return false;
                    };
                    !same_body
                        || (asks(x.face, y.face)
                            && seen.insert((x.face.min(y.face), x.face.max(y.face))))
                })
                .collect();
            // What each candidate's two faces share, in M.
            let shared: Vec<Shared> = candidates
                .iter()
                .map(|&(i, j)| match (wa.get(i), wb.get(j)) {
                    (Some(x), Some(y)) if same_body => {
                        Shared::of(&x.boundary, &y.boundary, x.face == y.face)
                    }
                    _ => Shared::default(),
                })
                .collect();

            let mut receipt = CellReceipt {
                candidates: candidates.len(),
                ..CellReceipt::default()
            };
            let mut q = Bound {
                sweep: self,
                at_stall,
                injective,
                shared: &shared,
                at_refusal: if injective {
                    AtRefusal::End
                } else {
                    AtRefusal::ReadOn
                },
                faces: WindowFaces::of(wa, wb),
                region: RegionMemo::at(self.band),
                locals: LocalMemo::default(),
                one_list: core::ptr::eq(wa, wb),
                across: BTreeMap::new(),
                cornered: 0,
                widths: DischargeWidths::empty(),
                lower_refusal: None,
                at_depth: AtDepth::default(),
                upper_refusal: None,
                violation: None,
                side_change: None,
                within: None,
                box_dependent: core::cell::Cell::new(None),
                verify,
            };
            let open = Open {
                below: self.bound.lower().is_some(),
                above: self.bound.upper().is_some(),
            };

            let mut frontier: Vec<Task> = Vec::with_capacity(candidates.len());
            // The candidate the sweep ended on, before any walk.
            let mut ended_at = None;
            // The first refusal an ask gave, held for the walk to outrank
            // with a crossing.
            let mut held: Option<EngineRefusal> = None;
            for (k, &(i, j)) in candidates.iter().enumerate() {
                let (Some(x), Some(y), Some(&a), Some(&b), Some(sh)) = (
                    wa.get(i),
                    wb.get(j),
                    root_a.get(i),
                    root_b.get(j),
                    shared.get(k),
                ) else {
                    // A candidate whose windows are not addressable would
                    // leave the receipt short by one; counted, not lost.
                    receipt.abandoned += 1;
                    continue;
                };
                let meets = same_body && (x.face == y.face || !sh.is_empty());
                if meets && !injective {
                    // **Two scopes that meet are at distance 0**, read off
                    // topology rather than approached by subdivision: the
                    // whole pair is one leaf, `0` decided against each bound
                    // at its own site.
                    let cell = if x.face == y.face {
                        SharedCell::Face(x.face)
                    } else {
                        sh.cell(&x.boundary).unwrap_or(SharedCell::Face(x.face))
                    };
                    let zero = Interval::from_f64(0.0);
                    let stations = meeting_stations(x, y, sh, cell, self.band);
                    let at = Offer {
                        x,
                        ca: a,
                        ia: i,
                        y,
                        cb: b,
                        ib: j,
                        meeting: Some((cell, stations.0, stations.1)),
                    };
                    let readings = q.read(open, zero);
                    // An exact margin in the band: no refinement moves a
                    // distance topology fixed at 0.
                    let sliver = |r: &Reading| match r {
                        Reading::Undecided(source) => Some(EngineRefusal::Sliver {
                            predicate: source.predicate,
                            a: x.face,
                            b: y.face,
                            near: None,
                        }),
                        _ => None,
                    };
                    if let Some(r) = readings.below.as_ref().and_then(sliver) {
                        q.keep_below(r, |_| false);
                    }
                    if let Some(r) = readings.above.as_ref().and_then(sliver) {
                        q.upper_refusal.get_or_insert(r);
                    }
                    match q.settle(&readings, &at, None) {
                        ControlFlow::Break(bucket) => {
                            bucket.count(&mut receipt);
                            ended_at = Some(k);
                            break;
                        }
                        ControlFlow::Continue(Bucket::Discharged)
                            if [&readings.below, &readings.above]
                                .into_iter()
                                .any(|r| matches!(r, Some(Reading::Undecided(_)))) =>
                        {
                            receipt.refused += 1;
                        }
                        ControlFlow::Continue(bucket) => bucket.count(&mut receipt),
                    }
                    if q.answered() {
                        ended_at = Some(k);
                        break;
                    }
                    continue;
                }
                // **Beside what two faces share, their asks**, before any
                // cell of the pair is read ([`part_distance`]), and none once
                // a refusal is held: the first is the one kept, and only the
                // walk's crossing outranks it.
                if injective && held.is_none() && x.face != y.face && !sh.is_empty() {
                    let (memo, locals) = (&mut q.region, &mut q.locals);
                    let mut read = |of: &FaceRead<'_>, ask: RegionAsk| {
                        let (w, index) = if of.side_b { (y, j) } else { (x, i) };
                        answer((&mut *memo, &mut *locals), (of.side_b, index), w, ask)
                    };
                    let asked = part_distance::ask(
                        (&x.face_read(false), &y.face_read(true)),
                        sh,
                        part_distance::RestAsk::at::<T>(),
                        &mut Regions { read: &mut read },
                        self.band,
                    );
                    #[cfg(test)]
                    let asked = ask_stand_in::read(asked, x.face, y.face);
                    #[cfg(test)]
                    let asked = asked.filter(|_| OFF_POSED_FACE.with_borrow(Option::is_none));
                    // **A proved crossing outranks what an ask refuses**: a
                    // part named in the band, or a reading spent at its
                    // budget, is held and the pair is walked; the verdict is
                    // the walk's crossing where it proves one, else the held
                    // refusal, which no certification of the walk's lifts.
                    held = asked;
                }
                if injective && x.face == y.face && !matches!(x.surface, Surface::Nurbs(_)) {
                    // **Injective by its carrier's kind**: one leaf, never
                    // subdivided. A free-form face, whole or trimmed, is
                    // walked: the monotone arm reads a chart rectangle,
                    // which holds the face's part of it either way.
                    match injective::by_kind(x.face, &x.surface) {
                        Ok(()) => {
                            receipt.discharged += 1;
                            receipt.by_kind += 1;
                        }
                        Err(r) => {
                            receipt.refused += 1;
                            if q.refuse_below(r, None).is_break() {
                                ended_at = Some(k);
                                break;
                            }
                        }
                    }
                    continue;
                }
                frontier.push(Task {
                    k,
                    i,
                    j,
                    pair: CellPair {
                        a,
                        b,
                        depth: 0,
                        fresh: true,
                    },
                    open,
                });
            }

            if let Some(k) = ended_at {
                receipt.abandoned += (candidates.len() - k - 1) + frontier.len();
                frontier.clear();
            }
            let (receipt, deepest) = walk(self.budgets, receipt, frontier, wa, wb, &mut q);
            let Bound {
                region,
                across,
                cornered,
                mut widths,
                lower_refusal,
                upper_refusal,
                violation,
                side_change,
                within,
                ..
            } = q;
            widths.deepest = deepest;
            let lower_refusal = held.or(lower_refusal);
            // One count per window the sweep ran over, both sides: a query
            // against itself was handed two copies of one list and counts
            // each face twice, which is what "per window" means here.
            let decided = region.decided();

            let verdict = match (
                side_change,
                violation,
                lower_refusal,
                self.bound.upper(),
                within,
            ) {
                (Some(p), ..) => BoundVerdict::Crossed(p),
                (None, Some(w), ..) => BoundVerdict::Violated(w),
                (None, None, Some(refusal), ..) => BoundVerdict::Refused(refusal),
                (None, None, None, None, _) => BoundVerdict::Holds,
                (None, None, None, Some(_), Some(w)) => BoundVerdict::Within(w),
                (None, None, None, Some(_), None) => {
                    upper_refusal.map_or(BoundVerdict::Exceeded, BoundVerdict::Refused)
                }
            };
            receipt.check_outside_is_a_sub_count();
            BoundReport {
                verdict,
                receipt,
                widths,
                across,
                cornered,
                decided,
            }
        })
    }
}

// ------------------------------------------------ the frontier walk

/// **What a walk asks of the question it answers**: what one cell pair
/// is, and what a level that does not fit the pair budget counts as.
/// The frontier, the budgets and the split are [`walk`]'s, the same for
/// both questions.
trait Question<T: Real> {
    /// Classify one cell pair of windows `x` and `y`: count it a leaf on
    /// `walk.receipt`, or hand it to [`Walk::split`]. `Break` when the
    /// query has its answer.
    fn pair(
        &mut self,
        walk: &mut Walk,
        task: Task,
        x: &Window<'_, T>,
        y: &Window<'_, T>,
    ) -> ControlFlow<()>;

    /// A level whose every task, at one leaf each, would not fit the pair
    /// budget: none of it is started, and each question counts it by what
    /// it means for that question's answer.
    ///
    /// `stop` is the bound that stopped the walk: the pair budget, where
    /// the level does not fit it, or the work bound, where the walk has
    /// spent its decisions before these tasks were started.
    fn overflow(&mut self, receipt: &mut CellReceipt, frontier: Vec<Task>, stop: CellBudget);

    /// What the walk may split past the depth budget: nothing but for the
    /// injectivity question.
    fn fine(&self) -> Option<Fine> {
        None
    }

    /// A level is done and `next` is the one after it, empty where none
    /// is left: `Break` when the question has its answer between levels.
    /// Only a bracket refined against the band has one there
    /// ([`Against::after_level`]).
    fn level(&mut self, next: &[Task]) -> ControlFlow<()> {
        let _ = next;
        ControlFlow::Continue(())
    }
}

/// **What one question may still split past the depth budget**
/// ([`FINE_SPLITS`]).
#[derive(Debug, Clone, Copy)]
struct Fine {
    /// Splits left.
    left: usize,
    /// The width, in metres, a cell at the budget must be wider than to be
    /// cut on ([`FINE_CELL`]).
    wider_than: f64,
}

impl Fine {
    /// What `sweep`'s question may: the injectivity question's, at the
    /// shipped depth budget or a deeper one. A caller that dials a shallower
    /// budget is answered at it.
    fn of(sweep: &Sweep, injective: bool) -> Option<Self> {
        (injective && sweep.budgets.max_cell_depth >= DEFAULT_MAX_CELL_DEPTH).then(|| Self {
            left: FINE_SPLITS,
            wider_than: FINE_CELL * sweep.band.zero(),
        })
    }
}

/// **Where a cell is no longer cut**: the depth budget
/// ([`Budgets::max_cell_depth`]), and past it, where `wider_than` is
/// given, a cell no wider than that many metres.
#[derive(Debug, Clone, Copy)]
struct DepthLimit {
    /// `None` where no depth stops a cut, and the `f64` grid alone does.
    depth: Option<u32>,
    wider_than: Option<f64>,
}

impl DepthLimit {
    /// No depth budget.
    const NONE: Self = Self {
        depth: None,
        wider_than: None,
    };

    /// The depth budget alone.
    const fn at(depth: u32) -> Self {
        Self {
            depth: Some(depth),
            wider_than: None,
        }
    }

    /// The depth `cell` is stopped at, `None` for a cell wide enough to be
    /// cut on at any. A cell's width is its enclosure's diameter, so a
    /// sliver's is its length. One that does not evaluate is not cut on.
    fn of(self, cell: &Cell) -> Option<u32> {
        let wide = |w: f64| diameter(&cell_box(&cell.enc)) > w;
        self.depth.filter(|_| !self.wider_than.is_some_and(wide))
    }
}

/// **What the pairs of faces cut on past the depth budget refuse as, if the
/// walk does not end in a proof**: each by its candidate ([`Task::k`]), in
/// the order in which they were first cut there. A candidate that the walk
/// has proved since refuses nothing, so its entry is dropped
/// ([`Self::level`], [`Self::first`]).
#[derive(Debug, Default)]
struct AtDepth(Vec<(usize, EngineRefusal)>);

impl AtDepth {
    /// Candidate `k` is cut on past the budget, which would have refused it
    /// as `refusal`: kept where it is the candidate's first.
    fn cut_on(&mut self, k: usize, refusal: impl FnOnce() -> EngineRefusal) {
        if !self.0.iter().any(|&(at, _)| at == k) {
            self.0.push((k, refusal()));
        }
    }

    /// A level is done: a candidate with no pair in `next` is proved, since
    /// a refusal would have ended the question.
    fn level(&mut self, next: &[Task]) {
        self.0.retain(|&(k, _)| next.iter().any(|t| t.k == k));
    }

    /// The first refusal of a candidate still `open`.
    fn first(&self, open: impl Fn(usize) -> bool) -> Option<EngineRefusal> {
        let (_, refusal) = self.0.iter().find(|&&(k, _)| open(k))?;
        Some(refusal.clone())
    }
}

/// Whether a split was of a cell at the depth budget.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Taken {
    Above,
    /// Past the budget, one of the question's [`Fine`] splits: without it
    /// the pair is stopped here, by this bound.
    Past(CellBudget),
}

/// **Why the walk did not split a cell pair.**
#[derive(Debug, Clone, Copy, PartialEq)]
enum Unsplit {
    /// The `f64` grid: no budget cuts the pair.
    Grid,
    /// The budget that stopped it.
    Budget(CellBudget),
}

impl Unsplit {
    /// The refusal of the pair of faces `a` and `b` it stopped.
    fn refusal(self, a: FaceKey, b: FaceKey) -> EngineRefusal {
        match self {
            Self::Grid => EngineRefusal::Floor {
                at: CellFloor::Cell,
                a,
                b,
            },
            Self::Budget(stop) => EngineRefusal::Budget { stop, a, b },
        }
    }
}

/// One walk's running state, as a [`Question`] reads and extends it.
struct Walk {
    budgets: Budgets,
    receipt: CellReceipt,
    /// Tasks of the current level not yet classified, after the one
    /// being classified.
    left: usize,
    /// The next level.
    next: Vec<Task>,
    /// The question's frame's decision count the bound is read from
    /// ([`geom_core::k_stats::decisions`]). The frame is the question's
    /// own, opened where the question starts ([`Sweep::run`] and
    /// [`min_separation`] each open one around their whole body), so its
    /// count from zero is the question's: the roots' seeding and the
    /// candidates' pruning included, the walk's tasks after them.
    decisions_at_start: u64,
    /// What it may still split past the depth budget.
    fine: Option<Fine>,
    /// Whether a pair above the depth budget was refused a split the pair
    /// budget has no room for, the grid's among them.
    over_pairs: bool,
}

impl Walk {
    /// Whether the question has counted more decisions than its work
    /// bound ([`Budgets::max_decisions`]), read on its frame.
    fn spent_past_bound(&self) -> bool {
        k_stats::decisions().saturating_sub(self.decisions_at_start) > self.budgets.max_decisions
    }

    /// **Split one cell pair into the `N` children `cut` yields, or
    /// refuse it** naming what stopped it: the `f64` grid, where `cut`
    /// cannot bisect at any depth; then the depth budget,
    /// where `cut`'s cell is at it ([`at_depth_budget`], at this walk's
    /// [`Budgets::max_cell_depth`]) and the walk has no [`Fine`] split
    /// left for it; then the pair budget —
    /// enforced AT ADMISSION, exactly as the driver's leaf budget is,
    /// so a split is refused unless the leaf count it commits to still
    /// fits; then the question's work bound. A refusal
    /// is counted here; what it reports is the question's. `N` is
    /// `cut`'s array length, so the count admission prices is the count
    /// the split commits. A pair of two faces that share a vertex alone,
    /// routed to the certificate (`vertex_alone`), is recorded in
    /// [`CellReceipt::vertex_alone_deepest`] whether or not it splits.
    fn split<const N: usize>(
        &mut self,
        task: Task,
        vertex_alone: bool,
        cut: impl Fn(DepthLimit) -> Result<[CellPair; N], Uncut>,
    ) -> Result<Taken, Unsplit> {
        if vertex_alone {
            self.receipt.vertex_alone_deepest =
                self.receipt.vertex_alone_deepest.max(task.pair.depth);
        }
        let r = &self.receipt;
        // What is already final, what this level has left to fold, and
        // what is queued for the next level.
        let committed = r.discharged + r.violated + r.refused + self.left + self.next.len();
        let budget = DepthLimit::at(self.budgets.max_cell_depth);
        let at_the_budget = CellBudget::Depth {
            max_cell_depth: self.budgets.max_cell_depth,
        };
        let (made, taken) = match (cut(budget), self.fine) {
            (Err(Uncut::Depth), Some(fine)) if fine.left > 0 => {
                let budget = DepthLimit {
                    wider_than: Some(fine.wider_than),
                    ..budget
                };
                (cut(budget), Taken::Past(at_the_budget))
            }
            (made, _) => (made, Taken::Above),
        };
        let over = committed + N > self.budgets.max_cell_pairs;
        let spent = self.spent_past_bound();
        self.over_pairs |= over && taken == Taken::Above && !matches!(made, Err(Uncut::Depth));
        let bound = match made {
            Ok(children) if !over && !spent => {
                self.next.extend(children.map(|pair| Task { pair, ..task }));
                self.receipt.splits += N - 1;
                if let (Taken::Past(_), Some(fine)) = (taken, &mut self.fine) {
                    fine.left -= 1;
                }
                return Ok(taken);
            }
            Err(Uncut::Grid) => Unsplit::Grid,
            // At the depth budget `cut` does not read the grid.
            Err(Uncut::Depth) if matches!(cut(DepthLimit::NONE), Err(Uncut::Grid)) => Unsplit::Grid,
            Err(Uncut::Depth) => Unsplit::Budget(at_the_budget),
            // Both bounds past at one split names the pair budget, whichever
            // was crossed first: either refusal is the walk's budget. Past the
            // depth budget, a spent pair budget leaves the pair the budget's,
            // and the work bound is named: the question may be answered with
            // more of it, and the budget's name would say that it is not.
            Ok(_) if !over => Unsplit::Budget(CellBudget::Decisions {
                max_decisions: self.budgets.max_decisions,
            }),
            Ok(_) => Unsplit::Budget(match taken {
                Taken::Past(budget) => budget,
                Taken::Above => CellBudget::Pairs {
                    max_cell_pairs: self.budgets.max_cell_pairs,
                },
            }),
        };
        self.receipt.refused += 1;
        Err(bound)
    }
}

/// **The one subdivision both questions run**: a level-synchronous
/// frontier from `frontier`, each level checked whole against the pair
/// budget before it starts, each cell pair classified by `q`. Answers
/// the receipt and the deepest pair reached.
///
/// A `Break` from `q` ends the walk, and what the walk still held — the
/// rest of the level and the next one — is counted
/// [`CellReceipt::abandoned`].
fn walk<T: Real, Q: Question<T>>(
    budgets: Budgets,
    receipt: CellReceipt,
    mut frontier: Vec<Task>,
    wa: &[Window<'_, T>],
    wb: &[Window<'_, T>],
    q: &mut Q,
) -> (CellReceipt, u32) {
    let mut w = Walk {
        budgets,
        receipt,
        left: 0,
        next: Vec::new(),
        // The question's frame opened with the question: its count is
        // read from zero, so what was decided before the walk began is
        // charged to it too.
        decisions_at_start: 0,
        fine: q.fine(),
        over_pairs: false,
    };
    let mut deepest = 0;
    while !frontier.is_empty() {
        // The whole-frontier budget check, the driver's own: every task
        // on it becomes at least one leaf, so when they cannot fit none
        // is started.
        let r = &w.receipt;
        if r.discharged + r.violated + r.refused + frontier.len() > budgets.max_cell_pairs {
            let stop = CellBudget::Pairs {
                max_cell_pairs: budgets.max_cell_pairs,
            };
            q.overflow(&mut w.receipt, frontier, stop);
            break;
        }
        let mut tasks = frontier.into_iter();
        while let Some(task) = tasks.next() {
            // The work bound at each task's admission: past it, this task
            // and every task still held (the rest of this level and the
            // next) are refused naming it, none started.
            if w.spent_past_bound() {
                let held: Vec<Task> = core::iter::once(task)
                    .chain(tasks)
                    .chain(core::mem::take(&mut w.next))
                    .collect();
                let stop = CellBudget::Decisions {
                    max_decisions: budgets.max_decisions,
                };
                q.overflow(&mut w.receipt, held, stop);
                return (w.receipt, deepest);
            }
            w.left = tasks.len();
            let (Some(x), Some(y)) = (wa.get(task.i), wb.get(task.j)) else {
                // Unreachable: the frontier was built from these very
                // indices. Counted rather than skipped, so no path out
                // of this loop can break the receipt.
                w.receipt.abandoned += 1;
                continue;
            };
            deepest = deepest.max(task.pair.depth);
            if q.pair(&mut w, task, x, y).is_break() {
                w.receipt.abandoned += w.left + w.next.len();
                return (w.receipt, deepest);
            }
        }
        frontier = core::mem::take(&mut w.next);
        if q.level(&frontier).is_break() {
            w.receipt.abandoned += frontier.len();
            break;
        }
    }
    (w.receipt, deepest)
}

/// **What a refusal of the lower bound does to the walk.**
///
/// A refusal is a finding. Whether the walk ends at one is the
/// question's policy, apart from what kind of question it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AtRefusal {
    /// The walk ends at its first finding, a refusal as a verified
    /// violation, and that is the verdict: the injectivity question's.
    /// What it would read on is the rest of a proof the refusal has
    /// already denied.
    End,
    /// The first refusal is kept and the walk reads on: a metric bound's.
    /// Its report is a requirement's, and a definite violation elsewhere
    /// outranks a pair the band or a budget stopped.
    ReadOn,
}

/// **Each side's window faces, by window index**: what a cell pair the
/// walk never examined is named by.
struct WindowFaces(Vec<FaceKey>, Vec<FaceKey>);

impl WindowFaces {
    fn of<T: Real>(wa: &[Window<'_, T>], wb: &[Window<'_, T>]) -> Self {
        Self(
            wa.iter().map(|w| w.face).collect(),
            wb.iter().map(|w| w.face).collect(),
        )
    }

    /// The two faces of `task`'s windows.
    fn of_task(&self, task: &Task) -> (FaceKey, FaceKey) {
        match (self.0.get(task.i), self.1.get(task.j)) {
            (Some(&a), Some(&b)) => (a, b),
            _ => unreachable!("a task's windows are the walk's"),
        }
    }
}

/// **The bound question, per cell pair**: what [`Sweep::run`] carries
/// across its walk.
struct Bound<'q, W, F> {
    sweep: &'q Sweep,
    /// What a share-nothing pair's stalled bracket does ([`AtStall`]).
    at_stall: AtStall,
    /// Whether the question is injectivity: the strict bound over one
    /// body. Every other question is metric.
    injective: bool,
    /// What each candidate's two faces share, in M, by candidate.
    shared: &'q [Shared],
    /// What a refusal of the lower bound does to the walk.
    at_refusal: AtRefusal,
    /// What a level that does not fit is named by.
    faces: WindowFaces,
    region: RegionMemo,
    locals: LocalMemo,
    /// Whether the two sides are one list of windows, and no copy of it, so
    /// a window's cells are kept once ([`LocalMemo::presented`]).
    one_list: bool,
    across: BTreeMap<(FaceKey, FaceKey), usize>,
    cornered: usize,
    widths: DischargeWidths,
    /// The lower bound's first refusal ([`Self::keep_below`]).
    lower_refusal: Option<EngineRefusal>,
    /// What each pair of faces cut on past the depth budget refuses as if the
    /// walk does not end in a proof ([`Self::keep_below`]).
    at_depth: AtDepth,
    /// The upper bound's first refusal.
    upper_refusal: Option<EngineRefusal>,
    /// The lower bound's verified violation, which ends the sweep.
    violation: Option<W>,
    /// Two cells shown to cross, which ends the sweep.
    side_change: Option<SideChange>,
    /// The upper bound's verified proof, which closes its question.
    within: Option<W>,
    /// The verifier's word on the last offer ([`Enclosure::box_dependent`]).
    box_dependent: core::cell::Cell<Option<(f64, f64)>>,
    verify: F,
}

/// **Which bounds a cell pair is still examined for.** A pair settled
/// against one bound and undecided against the other splits, and its
/// children carry only the open one: one subdivision, both questions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Open {
    below: bool,
    above: bool,
}

/// One cell pair's separation read against one bound.
enum Reading {
    /// Clear of the bound: a lower bound kept (definitely above zero for
    /// the strict question), an upper one definitely passed.
    Clear,
    /// On the bound's answering side: a lower bound definitely broken (at
    /// zero too for the strict question), an upper one kept. The
    /// verifier is offered the pair.
    Answers,
    /// The band holds it, past the bound (on either side of zero for the
    /// strict question), or the enclosure reaches there.
    Undecided(geom_core::Indeterminate),
}

/// One cell pair's readings, `None` for a bound it is not examined for.
struct Readings {
    below: Option<Reading>,
    above: Option<Reading>,
}

/// What a [`Candidate`] is built from, before its question is chosen.
struct Offer<'s, 'b, T: Real> {
    x: &'s Window<'b, T>,
    ca: Cell,
    ia: usize,
    y: &'s Window<'b, T>,
    cb: Cell,
    ib: usize,
    meeting: Option<(SharedCell, Stations, Stations)>,
}

impl<W, F> Bound<'_, W, F> {
    /// The pair's separation `d` read against each bound it is still
    /// examined for, each at its own funnel site.
    fn read(&self, open: Open, d: Interval) -> Readings {
        let (bound, band) = (self.sweep.bound, self.sweep.band);
        let below = (bound.lower().is_some() && open.below && self.violation.is_none())
            .then(|| self.below().reading(d, band));
        let above = (bound.upper().is_some() && open.above && self.within.is_none())
            .then(|| self.above().reading(d, band));
        Readings { below, above }
    }

    /// The lower bound's question, as a candidate is offered for it.
    fn below(&self) -> Ask {
        Ask::Below {
            bound: self
                .sweep
                .bound
                .lower()
                .unwrap_or_else(|| unreachable!("read only where a lower bound is examined")),
            strict: !self.sweep.bound.reads_one_sided(),
        }
    }

    /// The upper bound's question.
    fn above(&self) -> Ask {
        Ask::Within {
            bound: self
                .sweep
                .bound
                .upper()
                .unwrap_or_else(|| unreachable!("read only where an upper bound is examined")),
        }
    }

    /// Whether every question the bound asks has its answer: a lower
    /// violation, or an upper bound's proof where there is no lower one.
    fn answered(&self) -> bool {
        self.violation.is_some()
            || self.side_change.is_some()
            || (self.sweep.bound.lower().is_none() && self.within.is_some())
    }

    /// The refusal an undecided reading is, where refinement cannot
    /// decide it: a poison enclosure, or a terminal sliver. `None` where
    /// a split may.
    fn terminal(
        source: &geom_core::Indeterminate,
        a: FaceKey,
        b: FaceKey,
    ) -> Option<EngineRefusal> {
        if source.margin.is_invalid() {
            // A poison enclosure is not an indeterminacy refinement
            // could settle, and it is not a budget: it is geometry that
            // did not evaluate. Its own class.
            Some(EngineRefusal::PoisonEnclosure { a, b })
        } else {
            sliver(source).map(|predicate| EngineRefusal::Sliver {
                predicate,
                a,
                b,
                near: None,
            })
        }
    }

    /// The lower bound's refusal, kept where it is the first: a pair of
    /// faces cut on past the depth budget before it, and still `open`,
    /// refuses first, by the budget ([`AtDepth`]). The work bound alone
    /// ([`CellBudget::Decisions`]) is named over it: more work may answer
    /// the question.
    fn keep_below(&mut self, refusal: EngineRefusal, open: impl Fn(usize) -> bool) {
        let refusal = match &refusal {
            EngineRefusal::Budget {
                stop: CellBudget::Decisions { .. },
                ..
            } => refusal,
            _ => self.at_depth.first(open).unwrap_or(refusal),
        };
        self.lower_refusal.get_or_insert(refusal);
    }

    /// **What a split of the walk's refuses**, spelled by `refusal`: a pair
    /// the walk stopped, and none for one it cut. One cut on past the depth
    /// budget keeps what the budget would have refused it as, where it is the
    /// first of its candidate `k` ([`Self::keep_below`]).
    fn stopped(
        &mut self,
        k: usize,
        split: Result<Taken, Unsplit>,
        refusal: impl FnOnce(Unsplit) -> EngineRefusal,
    ) -> Option<EngineRefusal> {
        match split {
            Ok(Taken::Above) => None,
            Ok(Taken::Past(budget)) => {
                self.at_depth.cut_on(k, || refusal(Unsplit::Budget(budget)));
                None
            }
            Err(stop) => Some(refusal(stop)),
        }
    }

    /// **A refusal of the lower bound on a cell pair the walk examined**:
    /// kept, and `Break` where the question ends at it ([`AtRefusal`]).
    /// The policy is read here and nowhere else. The pair's count is its
    /// site's: a split the walk refused has counted it, and every other
    /// site lands it in its [`Bucket`]. `at` is the walk and the candidate
    /// it is at, `None` before the walk: every candidate from it on is open,
    /// a level holding them in order, and any with a pair in the next level.
    fn refuse_below(
        &mut self,
        refusal: EngineRefusal,
        at: Option<(&Walk, usize)>,
    ) -> ControlFlow<()> {
        self.keep_below(refusal, |k| {
            at.is_some_and(|(walk, here)| k >= here || walk.next.iter().any(|t| t.k == k))
        });
        match self.at_refusal {
            AtRefusal::End => ControlFlow::Break(()),
            AtRefusal::ReadOn => ControlFlow::Continue(()),
        }
    }

    /// **Offer a candidate to the verifier**, for `ask`.
    fn offer<T>(&mut self, at: &Offer<'_, '_, T>, ask: Ask) -> Result<W, String>
    where
        T: Real,
        F: FnMut(Candidate<'_, '_, T>) -> Result<W, String>,
    {
        self.box_dependent.set(None);
        (self.verify)(Candidate {
            x: at.x,
            ca: at.ca,
            ia: at.ia,
            y: at.y,
            cb: at.cb,
            ib: at.ib,
            region: &mut self.region,
            meeting: at.meeting.clone(),
            ask,
            box_dependent: &self.box_dependent,
        })
    }

    /// **Why the verifier declined an upper bound's pair**: the box
    /// decides it in part only ([`EngineRefusal::BoxDependent`]), or the
    /// verifier found no pair within it.
    fn upper_declined<T: Real>(&self, what: String, at: &Offer<'_, '_, T>) -> EngineRefusal {
        match self.box_dependent.take() {
            Some(separation) => EngineRefusal::BoxDependent {
                a: at.x.face,
                b: at.y.face,
                separation,
            },
            None => EngineRefusal::WitnessUnverified {
                what,
                a: at.x.face,
                b: at.y.face,
            },
        }
    }

    /// **The definite readings, settled**: a pair below the lower bound
    /// is offered as a violation, one within the upper bound as its
    /// proof. A candidate the verifier declines is
    /// [`EngineRefusal::WitnessUnverified`] for its question. `Break`
    /// where the sweep ends on the pair, with the bucket it lands in:
    /// violated where the violation is verified, refused where the
    /// verifier declined it and the question ends at a refusal
    /// ([`Self::refuse_below`]). Otherwise which of the two the interval
    /// pass classified.
    ///
    /// `walk` is the walk and the candidate it is at, as
    /// [`Self::refuse_below`] takes them.
    fn settle<T>(
        &mut self,
        r: &Readings,
        at: &Offer<'_, '_, T>,
        walk: Option<(&Walk, usize)>,
    ) -> ControlFlow<Bucket, Bucket>
    where
        T: Real,
        F: FnMut(Candidate<'_, '_, T>) -> Result<W, String>,
    {
        let mut bucket = Bucket::Discharged;
        if matches!(r.below, Some(Reading::Answers)) {
            match self.offer(at, self.below()) {
                Ok(w) => {
                    self.violation = Some(w);
                    return ControlFlow::Break(Bucket::Violated);
                }
                Err(what) => {
                    let refusal = EngineRefusal::WitnessUnverified {
                        what,
                        a: at.x.face,
                        b: at.y.face,
                    };
                    if self.refuse_below(refusal, walk).is_break() {
                        return ControlFlow::Break(Bucket::Refused);
                    }
                }
            }
            bucket = Bucket::Violated;
        }
        if matches!(r.above, Some(Reading::Answers)) {
            match self.offer(at, self.above()) {
                Ok(w) => self.within = Some(w),
                Err(what) => {
                    let refusal = self.upper_declined(what, at);
                    self.upper_refusal.get_or_insert(refusal);
                }
            }
            bucket.unless_settled(Bucket::Within);
        }
        ControlFlow::Continue(bucket)
    }
}

/// Which receipt bucket a leaf the interval pass settled lands in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Bucket {
    Discharged,
    Violated,
    Within,
    Refused,
}

impl Bucket {
    /// Lands the leaf in `to` unless a reading already settled it in
    /// another bucket: a pair the lower bound violated stays violated,
    /// and one only the band holds goes where the upper bound put it.
    fn unless_settled(&mut self, to: Self) {
        if *self == Self::Discharged {
            *self = to;
        }
    }

    fn count(self, receipt: &mut CellReceipt) {
        match self {
            Self::Discharged => receipt.discharged += 1,
            Self::Violated => receipt.violated += 1,
            Self::Within => receipt.within += 1,
            Self::Refused => receipt.refused += 1,
        }
    }
}

// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs); no bracket of T is branched on
impl<T, W, F> Question<T> for Bound<'_, W, F>
where
    T: geom_brep::ScalarLanes + CertifiedBounds,
    F: FnMut(Candidate<'_, '_, T>) -> Result<W, String>,
{
    fn pair(
        &mut self,
        walk: &mut Walk,
        task: Task,
        x: &Window<'_, T>,
        y: &Window<'_, T>,
    ) -> ControlFlow<()> {
        let Some(sh) = self.shared.get(task.k) else {
            // Unreachable: the frontier was built from these very
            // indices. Counted rather than skipped.
            walk.receipt.abandoned += 1;
            return ControlFlow::Continue(());
        };
        let (bound, band) = (self.sweep.bound, self.sweep.band);
        let pair = task.pair;
        // A pair at the depth budget is refused if it is not decided, or
        // costs one of the splits past it, so only from there on is a
        // better direction searched ([`apart_by_support`]).
        // The budget is the walk's, the one its split refuses at.
        let budget = pair.depth >= walk.budgets.max_cell_depth;
        // **Off the face, before anything is enclosed.** A cell
        // decided outside its face is a leaf, and the discharge
        // is VACUOUS: no separation is measured, nothing is
        // decided at the clearance site, and no discharge width
        // is recorded, because none was paid. The two roots
        // minus cells decided outside still contain the faces.
        if self.region.ask(false, task.i, x, pair.a) == CellRegion::Outside
            || self.region.ask(true, task.j, y, pair.b) == CellRegion::Outside
        {
            walk.receipt.discharged += 1;
            walk.receipt.outside += 1;
            return ControlFlow::Continue(());
        }
        let discharge = |receipt: &mut CellReceipt, widths: &mut DischargeWidths| {
            receipt.discharged += 1;
            let da = diameter(&cell_box(&pair.a.enc));
            let db = diameter(&cell_box(&pair.b.enc));
            widths.discharged_at(da.max(db));
        };

        // Whether the support test separates the pair, once it is read.
        let mut along: Option<bool> = None;

        // **Touching, in M.** The injectivity question decides a
        // touching pair by a local certificate, never by
        // distance.
        if self.injective {
            let same = x.face == y.face;
            let meet = same && injective::rects_meet((pair.a.u, pair.a.v), (pair.b.u, pair.b.v));
            // Two cells the distance test discharges hold no
            // common point, of M or of space: this selects that
            // test and decides nothing it would not. Disjoint
            // enclosures are not enough — two carriers that hold
            // a shared edge only to rounding enclose it an ulp
            // apart, and the distance test reads that within the
            // band, where only a certificate decides it.
            let ask = self.below();
            let apart = matches!(
                ask.reading(separation(&pair.a.enc, &pair.b.enc), band),
                Reading::Clear
            );
            let apart = apart || {
                if meet || sh.is_empty() {
                    false
                } else {
                    let s = separated_by_support(pair, x, y, ask, band, budget);
                    along = Some(s);
                    s
                }
            };
            // **Distance only clears between faces that share a cell.** Two
            // faces that share an edge or a vertex are within the band of
            // each other well past the cells that hold it (out to K·ε over
            // the sine of their angle, farther where they are tangent), so
            // every pair of their cells that distance has not cleared,
            // wherever it lies on the two faces, is the certificate's, read
            // near what they share ([`Shared::as_near`]) and asked first on
            // the strip to a shared edge ([`injective::strip`]): distance
            // could neither clear it nor tell a parting in the band from a
            // coincidence. A touch of the two faces away from what they
            // share is then split, shown to cross, or refused, never told a
            // coincidence by distance.
            // The pair the certificate reads, with its two locals and
            // whether it is routed: its cells touch through a shared
            // cell, or it is routed as above. A pair is routed only where
            // none of the distance path's clears (`parted_in_depth` at the
            // root, `parted_on_faces`, `one_sphere`, `parted_about_loci`)
            // clears it: what distance clears is no crossing.
            let near = if meet || sh.is_empty() || apart {
                None
            } else {
                let la = self.locals.get(false, task.i, x, pair.a, band);
                let lb = self.locals.get(true, task.j, y, pair.b, band);
                let near = Near::of(sh, &la, &lb);
                if !near.is_empty() {
                    Some((near, la, lb, false, false))
                } else if !same
                    && !{
                        let mut door = Candidate::station_door(&mut self.region, &task, (x, y));
                        distance_clears(
                            &mut self.locals,
                            &task,
                            (x, y),
                            (ask, band),
                            budget,
                            Interval::from_certified,
                            &mut door,
                        )
                    }
                {
                    Some((sh.as_near(), la, lb, true, !sh.shares_edge()))
                } else {
                    None
                }
            };
            if meet || near.is_some() {
                let outcome = if meet {
                    let hull = injective::hull_of((pair.a.u, pair.a.v), (pair.b.u, pair.b.v));
                    if injective::monotone(&x.surface, hull.0, hull.1) {
                        Outcome::Certified { corner: false }
                    } else {
                        injective::monotone_at_collapse(&x.surface, &x.boundary, x.face, hull, band)
                            .unwrap_or(Outcome::Split {
                                arm: CertificateArm::Monotone,
                                shared: SharedCell::Face(x.face),
                                refine: None,
                            })
                    }
                } else if let Some((near, la, lb, routed, _)) = &near {
                    let (px, py) = (piece_of(x, pair.a, la), piece_of(y, pair.b, lb));
                    let faces = (&x.poses, &y.poses);
                    let kept = [
                        self.locals.presented(false, task.i),
                        self.locals.presented(!self.one_list, task.j),
                    ];
                    let kept = [&*kept[0], &*kept[1]];
                    let read = if same {
                        injective::certify_self(&px, &py, near, band, &x.poses)
                    } else if *routed {
                        // A routed pair is asked on the strip first, the
                        // two pieces grown to a shared edge, which holds
                        // the edge their faces part along; where that does
                        // not certify, on its own cells. Its `near` is the
                        // faces' shared edges, or where they share none
                        // their shared vertices: no strip is grown to those,
                        // but two rims that touch at one are asked against
                        // the cylinder one sweeps
                        // ([`injective::beyond_a_rim`]). Where its own cells
                        // split, it is asked grown to one of them below, as
                        // any pair that splits is.
                        injective::strip(&px, &py, sh, band, faces)
                            .or_else(|| injective::beyond_a_rim(&px, &py, sh, band, faces))
                            .unwrap_or_else(|| {
                                injective::certify_cells(&px, &py, near, band, faces, kept)
                            })
                    } else {
                        // Two faces on one sphere record the departure does
                        // not part may still be read as one chart: where they
                        // meet only on what they share ([`one_sphere`]),
                        // the pair is certified. A refusal stands.
                        match injective::certify_cells(&px, &py, near, band, faces, kept) {
                            Outcome::Split { .. }
                                if one_sphere(
                                    &mut self.locals,
                                    &task,
                                    (x, y),
                                    band,
                                    &mut Candidate::station_door(&mut self.region, &task, (x, y)),
                                ) =>
                            {
                                Outcome::Certified { corner: false }
                            }
                            other => other,
                        }
                    };
                    // Two faces on one torus record none of that parts may
                    // still stand apart round its tube.
                    let read = match read {
                        Outcome::Split { .. } if !same && one_torus(&task, (x, y), band) => {
                            Outcome::Certified { corner: false }
                        }
                        other => other,
                    };
                    // A pair its own cells do not part may be parted on
                    // cells grown to a vertex its faces share alone.
                    let read = match read {
                        Outcome::Split { .. } if !same => {
                            let corners = self.locals.corners(task.i, task.j);
                            injective::to_vertex(&px, &py, sh, band, faces, corners).unwrap_or(read)
                        }
                        read => read,
                    };
                    // A pair of two faces the certificate splits may be
                    // shown to cross instead; no pair the certificate
                    // certifies or refuses is asked.
                    if !same && matches!(read, Outcome::Split { .. }) {
                        let region = &mut self.region;
                        let mut inside = |side_b: bool, u: (f64, f64), v: (f64, f64)| {
                            let (index, w) = if side_b { (task.j, y) } else { (task.i, x) };
                            region.ask(side_b, index, w, Cell::on(w, u, v)) == CellRegion::Inside
                        };
                        injective::shown_to_cross(&px, &py, band, &mut inside)
                            .map_or(read, Outcome::Crosses)
                    } else {
                        read
                    }
                } else {
                    unreachable!("a pair the certificate reads meets, is near or is routed")
                };
                // `CUSP_DEPTH` is read against the pair's split count, not
                // a cell's: the dial counts the pair's halvings
                // whichever cell took them.
                let outcome = match outcome {
                    Outcome::Cusp { shared } if pair.depth >= CUSP_DEPTH => {
                        Outcome::Refuse(EngineRefusal::Uncertified {
                            a: x.face,
                            b: y.face,
                            shared,
                            arm: CertificateArm::SecondOrder,
                            // Normals opposed at the edge read so in every
                            // cell that holds a point of it.
                            spent: None,
                        })
                    }
                    Outcome::Cusp { shared } => Outcome::Split {
                        arm: CertificateArm::SecondOrder,
                        shared,
                        refine: None,
                    },
                    other => other,
                };
                match outcome {
                    Outcome::Certified { corner } => {
                        discharge(&mut walk.receipt, &mut self.widths);
                        walk.receipt.certified += 1;
                        if x.face != y.face {
                            self.cornered += usize::from(corner);
                            *self
                                .across
                                .entry((x.face.min(y.face), x.face.max(y.face)))
                                .or_default() += 1;
                        }
                    }
                    Outcome::Refuse(r) => {
                        walk.receipt.refused += 1;
                        return self.refuse_below(r, Some((walk, task.k)));
                    }
                    Outcome::Crosses(p) => {
                        walk.receipt.violated += 1;
                        self.side_change = Some(p);
                        return ControlFlow::Break(());
                    }
                    Outcome::Cusp { .. } => {
                        unreachable!("read as a split or a refusal above")
                    }
                    Outcome::Split {
                        arm,
                        shared,
                        refine,
                    } => {
                        // A cell paired with itself splits into its two
                        // halves each against itself and against each
                        // other: three pairs, two splits' worth of
                        // leaves. Each child roots a subtree the distance
                        // test may decide.
                        let itself = same && pair.a.same_cell(&pair.b);
                        let fresh = |pair: CellPair| CellPair {
                            fresh: true,
                            ..pair
                        };
                        let vertex_alone = near.as_ref().is_some_and(|(_, _, _, _, alone)| *alone);
                        let split = if itself {
                            walk.split(task, vertex_alone, |budget| {
                                split_self(pair, x, budget).map(|c| c.map(fresh))
                            })
                        } else {
                            walk.split(task, vertex_alone, |budget| {
                                // A routed pair's near set is what its faces
                                // share (`Shared::as_near`), read to route it;
                                // it is cut as any other pair, never off a
                                // shared line's side.
                                let near = near
                                    .as_ref()
                                    .filter(|(_, _, _, routed, _)| !routed)
                                    .map(|(near, _, _, _, _)| near);
                                split_by(
                                    pair,
                                    x,
                                    y,
                                    Axes::Metric,
                                    refine,
                                    near.map(|n| (n, band.escalate())),
                                    budget,
                                )
                                .map(|(p, q)| [fresh(p), fresh(q)])
                            })
                        };
                        let (a, b) = (x.face, y.face);
                        let refusal = |stop| match stop {
                            Unsplit::Budget(CellBudget::Depth { max_cell_depth }) => {
                                EngineRefusal::Uncertified {
                                    a,
                                    b,
                                    shared,
                                    arm,
                                    spent: Some(max_cell_depth),
                                }
                            }
                            stop => stop.refusal(a, b),
                        };
                        if let Some(refusal) = self.stopped(task.k, split, refusal) {
                            return self.refuse_below(refusal, Some((walk, task.k)));
                        }
                    }
                }
                return ControlFlow::Continue(());
            }
        }

        let pending = Open {
            below: task.open.below && self.violation.is_none(),
            above: task.open.above && self.within.is_none(),
        };
        if !pending.below && !pending.above {
            // Kept only for a question that has since been answered.
            walk.receipt.abandoned += 1;
            return ControlFlow::Continue(());
        }
        let mut r = self.read(pending, separation(&pair.a.enc, &pair.b.enc));
        // **Parted in depth, or apart along a direction.** Where the
        // boxes leave a reading indeterminate, the cells' supports may
        // still put the pair clear of that bound, and so may the two
        // faces' depths. Those are a fact of the faces, the same at
        // every cell, so they are read once: at the pair's root, the
        // two windows whole, which is the one pair of a candidate no
        // split has made (`depth` counts the splits above a pair). The
        // injectivity question then reads a plane face's part of its cell,
        // and a sphere cell holding its face at most at its poles as its
        // slivers there ([`parted_on_faces`]). Then two faces on one
        // sphere record as one chart ([`one_sphere`]), which decides no gap: it
        // shows the faces meet in the two cells only on what they share,
        // and sets the reading `Reading::Clear` on that alone. Last, the
        // two cells' depths about a curved carrier's locus
        // ([`parted_about_loci`]), which part a pair whose cells sag past
        // their gap along every direction.
        let root = pair.depth == 0;
        let support = |ask: Ask| {
            (root && parted_in_depth(x, y, ask, band, Interval::from_certified))
                || separated_by_support(pair, x, y, ask, band, budget)
        };
        let asks = (
            bound.lower().map(|_| self.below()),
            bound.upper().map(|_| self.above()),
        );
        {
            // The door's borrow of the region ends with this block.
            let mut door = Candidate::station_door(&mut self.region, &task, (x, y));
            if let (Some(Reading::Undecided(source)), Some(ask)) = (&r.below, asks.0)
                && !source.margin.is_invalid()
                && (along.unwrap_or_else(|| support(ask))
                    || (self.injective
                        && parted_on_faces(
                            &mut self.locals,
                            &task,
                            (x, y),
                            ask,
                            band,
                            budget,
                            &mut door,
                        ))
                    || (self.injective
                        && one_sphere(&mut self.locals, &task, (x, y), band, &mut door))
                    || parted_about_loci(
                        &mut self.locals,
                        &task,
                        (x, y),
                        ask,
                        band,
                        self.injective,
                        &mut door,
                    ))
            {
                r.below = Some(Reading::Clear);
            }
            if let (Some(Reading::Undecided(source)), Some(ask)) = (&r.above, asks.1)
                && !source.margin.is_invalid()
                // `self.injective` is always false here: the injectivity
                // question is the strict bound, which asks no upper one
                // (`ClearanceBound::upper`), so no part is read above.
                && (support(ask)
                    || parted_about_loci(
                        &mut self.locals,
                        &task,
                        (x, y),
                        ask,
                        band,
                        self.injective,
                        &mut door,
                    ))
            {
                r.above = Some(Reading::Clear);
            }
        }
        let at = Offer {
            x,
            ca: pair.a,
            ia: task.i,
            y,
            cb: pair.b,
            ib: task.j,
            meeting: None,
        };
        // Verified HERE, not after the sweep: a verified violation ends
        // the query, and an unverified one ends only the question that
        // ends at a refusal.
        let mut bucket = match self.settle(&r, &at, Some((walk, task.k))) {
            ControlFlow::Break(bucket) => {
                bucket.count(&mut walk.receipt);
                return ControlFlow::Break(());
            }
            ControlFlow::Continue(bucket) => bucket,
        };
        if self.answered() {
            bucket.count(&mut walk.receipt);
            return ControlFlow::Break(());
        }
        // **The exhibit arm.** An indeterminate margin is not a
        // verdict, and for the STRICT question it is very often not
        // reachable by refinement either: `d - 0` is the norm of a
        // difference, so it can never classify Negative, and the only
        // definite violation is a `Zero` — which needs both cells
        // narrower than ε, thirty halvings down from a metre window. A
        // witness, though, does not need the enclosure to be narrow: it
        // needs ONE pair of points, and so does an upper bound's proof.
        // So an indeterminate cell pair is offered to the verifier
        // before it is split, at the places a probe is worth its cost:
        // the root of the subtree the distance test decides (a
        // candidate's root, or the first pair below a touching one),
        // where a contact, an overlap or a near pair shows up
        // immediately; the depth budget — a pair either of whose cells is
        // at or past it ([`at_depth_budget`], the predicate the split reads) — where
        // the alternative is a refusal or one of the splits past it; and the pair split `max_cell_depth`
        // times in all, as deep as one cell may go, so a near pair the
        // walk reaches there is shown then rather than after both cells
        // have gone as deep again, past the pair budget. That last place
        // reads the dial in the pair's split count, a second currency
        // beside the cells' own ([`Budgets::max_cell_depth`]).
        //
        // A probe that finds nothing below changes no answer, so no
        // `Holds` and no `Exceeded` can rest on it. Above, a probe the
        // verifier declines as `BoxDependent` is not nothing: the upper
        // side stops splitting there and the refusal is kept (below), so
        // a probe place can end an upper bound's walk that would have
        // split on. A violation and a `Within` DO
        // rest on it, and they mean different things over a parameter
        // box: a violation is existential (one point of the box breaks
        // the lower bound, and the verifier's point is one), while
        // `Within` is universal (at EVERY point some pair is within the
        // upper bound). So an upper bound's pair is confirmed by the
        // verifier over every realization the lane covers
        // (`Enclosure::separation`), not at one point; a pair the box
        // decides in part only is refused `BoxDependent` here rather than
        // split, because a split narrows the cells and never the box.
        // That is what keeps it an exhibit rather than a sample.
        let budget = walk.budgets.max_cell_depth;
        let probe_here = pair.fresh
            || pair.depth == budget
            || at_depth_budget(pair.a.cuts, budget)
            || at_depth_budget(pair.b.cuts, budget);
        let mut split = Open {
            below: false,
            above: false,
        };
        if let Some(Reading::Undecided(source)) = &r.below {
            if probe_here && let Ok(w) = self.offer(&at, self.below()) {
                walk.receipt.violated += 1;
                self.violation = Some(w);
                return ControlFlow::Break(());
            }
            // **Two faces that share nothing are one bracket**: their
            // least distance, refined against the band in a walk of its
            // own ([`least_distance`]) rather than by the cells of this one.
            let shares_nothing = self.injective && root && x.face != y.face && sh.is_empty();
            let refusal = match (Self::terminal(source, x.face, y.face), bound.lower()) {
                (Some(refusal), _) => Some(refusal),
                (None, Some(_)) if shares_nothing => match least_distance(
                    (task.i, x),
                    (task.j, y),
                    &mut self.region,
                    (bound, band),
                    Budgets {
                        max_cell_pairs: DEFAULT_MAX_BRACKET_PAIRS,
                        ..walk.budgets
                    },
                ) {
                    Least::Parted => None,
                    Least::AtBand { separation, wholly }
                        if wholly || self.at_stall == AtStall::Refuses =>
                    {
                        Some(EngineRefusal::BandGap {
                            predicate: bound.predicate().erased(),
                            a: x.face,
                            b: y.face,
                            separation,
                            near: None,
                        })
                    }
                    // Under a policy that walks on, a stall whose upper end is
                    // past the band, and a bracket held by a pair at the depth
                    // budget, are the walk's: it reads the pair past that
                    // depth ([`Fine`]), and no more pairs of a bracket would.
                    Least::AtBand { .. } => {
                        split.below = true;
                        None
                    }
                    Least::Undecided(BracketBudget::Depth { .. }, _)
                        if self.at_stall == AtStall::Walks =>
                    {
                        split.below = true;
                        None
                    }
                    Least::Undecided(stop, separation) => Some(EngineRefusal::BracketBudget {
                        predicate: bound.predicate().erased(),
                        a: x.face,
                        b: y.face,
                        stop,
                        separation,
                        near: None,
                    }),
                    Least::Open => {
                        split.below = true;
                        None
                    }
                },
                (None, _) => {
                    split.below = true;
                    None
                }
            };
            if let Some(refusal) = refusal {
                bucket = Bucket::Refused;
                if self.refuse_below(refusal, Some((walk, task.k))).is_break() {
                    bucket.count(&mut walk.receipt);
                    return ControlFlow::Break(());
                }
            }
        }
        if let Some(Reading::Undecided(source)) = &r.above
            && self.within.is_none()
        {
            let offered = if probe_here {
                Some(self.offer(&at, self.above()))
            } else {
                None
            };
            if let Some(Ok(w)) = offered {
                self.within = Some(w);
                if self.answered() {
                    walk.receipt.within += 1;
                    return ControlFlow::Break(());
                }
                bucket.unless_settled(Bucket::Within);
            } else if let Some(Err(what)) = offered
                && let refusal @ EngineRefusal::BoxDependent { .. } = self.upper_declined(what, &at)
            {
                self.upper_refusal.get_or_insert(refusal);
                bucket.unless_settled(Bucket::Refused);
            } else {
                match Self::terminal(source, x.face, y.face) {
                    Some(refusal) => {
                        self.upper_refusal.get_or_insert(refusal);
                        bucket.unless_settled(Bucket::Refused);
                    }
                    None => split.above = true,
                }
            }
        }
        if !split.below && !split.above {
            if bucket == Bucket::Discharged {
                discharge(&mut walk.receipt, &mut self.widths);
            } else {
                bucket.count(&mut walk.receipt);
            }
            return ControlFlow::Continue(());
        }
        // The injectivity question halves a cell by the touching rule
        // ([`Axes::Metric`]); every other question keeps the relative rule
        // its receipts were taken under.
        let axes = if self.injective {
            Axes::Metric
        } else {
            Axes::Relative
        };
        let task = Task {
            open: split,
            ..task
        };
        let split_here = walk.split(task, false, |budget| {
            split_by(pair, x, y, axes, None, None, budget).map(|(lo, hi)| [lo, hi])
        });
        let (a, b) = (x.face, y.face);
        let refusal = |stop: Unsplit| stop.refusal(a, b);
        if let Some(refusal) = self.stopped(task.k, split_here, refusal) {
            if split.above {
                self.upper_refusal.get_or_insert(refusal.clone());
            }
            if split.below {
                return self.refuse_below(refusal, Some((walk, task.k)));
            }
        }
        ControlFlow::Continue(())
    }

    fn fine(&self) -> Option<Fine> {
        Fine::of(self.sweep, self.injective)
    }

    /// **A level that does not fit refuses the verdict and is counted
    /// abandoned**: the answer is a verdict over every cell pair, and
    /// these are pairs nobody examined, so each bound they were still
    /// open for refuses ([`CellBudget::Pairs`]), naming the first of
    /// them, and none is counted refused, which would say it was tried.
    /// The walk ends here whatever the question's policy.
    fn overflow(&mut self, receipt: &mut CellReceipt, frontier: Vec<Task>, stop: CellBudget) {
        let refusal = |task: &Task| {
            let (a, b) = self.faces.of_task(task);
            EngineRefusal::Budget { stop, a, b }
        };
        let below = frontier.iter().find(|t| t.open.below).map(refusal);
        let above = frontier.iter().find(|t| t.open.above).map(refusal);
        if let Some(refusal) = below {
            self.keep_below(refusal, |k| frontier.iter().any(|t| t.k == k));
        }
        if let Some(refusal) = above
            && self.within.is_none()
        {
            self.upper_refusal.get_or_insert(refusal);
        }
        receipt.abandoned += frontier.len();
    }

    /// The presentations this level did not read are dropped
    /// ([`injective::kept::KeptCells`]), and the budget's refusals of the
    /// candidates it proved ([`AtDepth::level`]).
    fn level(&mut self, next: &[Task]) -> ControlFlow<()> {
        self.locals.age();
        self.at_depth.level(next);
        ControlFlow::Continue(())
    }
}

/// The Gauss–Newton steps [`coincidence`] takes at most.
///
/// The last iterate is offered as a point the two cells share, and one that
/// is confirmed is where a coincidence is reported.
// work-bound: construction — the last iterate is offered as the point the two cells share, and a coincidence is reported there
const COINCIDENCE_STEPS: usize = 32;

/// How much farther than the closest pair of stations another stands,
/// as a share of its distance, and is still one [`coincidence`] starts
/// from. Two pairs that mirror each other are apart by their rounding
/// alone. A heuristic's reach: it chooses starts and decides nothing.
const TIED_STARTS: f64 = 1e-9;

/// **The common points of two cells, sought**: Gauss–Newton on
/// `S_a(p) − S_b(q)` from the closest pair of the two station lattices,
/// and from every pair tied with it ([`TIED_STARTS`]), since rounding
/// alone would choose among them and one may end on a face where its
/// mirror ends off it. Each step is the least-norm one (`J` is 3×4) with
/// a vanishing damping term, every iterate clamped into its cell. Empty
/// where there is no lattice; a search that ends no closer than it began
/// gives nothing. It chooses candidates and decides nothing: the `f64`
/// reading of the carriers' enclosures it walks on is a heuristic's.
fn coincidence<T: Real>(
    x: &Window<'_, T>,
    ca: Cell,
    sa: &[(f64, f64)],
    y: &Window<'_, T>,
    cb: Cell,
    sb: &[(f64, f64)],
) -> Vec<((f64, f64), (f64, f64))> {
    let point = |s: &Surface<Interval>, uv| station_jet(s, uv).0;
    // Every pair of stations with its distance.
    let pa: Vec<_> = sa.iter().map(|&p| (p, point(&x.surface, p))).collect();
    let qb: Vec<_> = sb.iter().map(|&q| (q, point(&y.surface, q))).collect();
    let pairs: Vec<_> = pa
        .iter()
        .flat_map(|&(p, at)| qb.iter().map(move |&(q, to)| ((at - to).norm(), p, q)))
        .collect();
    let least = pairs.iter().fold(f64::INFINITY, |d, pair| d.min(pair.0));
    pairs
        .into_iter()
        .filter(|&(d, _, _)| d <= least * (1.0 + TIED_STARTS))
        .filter_map(|start| coincidence_from((x, ca), (y, cb), start))
        .collect()
}

/// A carrier's point and its two chart derivatives at a station, read at
/// their enclosures' middles.
fn station_jet(s: &Surface<Interval>, (u, v): (f64, f64)) -> (Point3<f64>, Vec3<f64>, Vec3<f64>) {
    let j = s.point_jet(u, v);
    (j.point.map(mid_of), j.du.map(mid_of), j.dv.map(mid_of))
}

/// [`coincidence`]'s search from one pair of stations, `start` apart.
fn coincidence_from<T: Real>(
    (x, ca): (&Window<'_, T>, Cell),
    (y, cb): (&Window<'_, T>, Cell),
    (start, mut p, mut q): (f64, (f64, f64), (f64, f64)),
) -> Option<((f64, f64), (f64, f64))> {
    let clamp = |(u, v): (f64, f64), c: Cell| (u.clamp(c.u.0, c.u.1), v.clamp(c.v.0, c.v.1));
    let mut gap = start;
    for _ in 0..COINCIDENCE_STEPS {
        let (pa, au, av) = station_jet(&x.surface, p);
        let (pb, bu, bv) = station_jet(&y.surface, q);
        let f = pa - pb;
        gap = f.norm();
        if !gap.is_finite() || gap == 0.0 {
            break;
        }
        // M = J·Jᵀ, damped; y = M⁻¹f; δ = −Jᵀy.
        let cols = [au, av, -bu, -bv];
        let mut m = [[0.0f64; 3]; 3];
        for c in cols {
            let c = [c.x, c.y, c.z];
            for (r, row) in m.iter_mut().enumerate() {
                for (k, slot) in row.iter_mut().enumerate() {
                    *slot += c[r] * c[k];
                }
            }
        }
        let trace = m[0][0] + m[1][1] + m[2][2];
        for (r, row) in m.iter_mut().enumerate() {
            row[r] += 1e-12 * trace;
        }
        let Some(yv) = solve3(m, [f.x, f.y, f.z]) else {
            break;
        };
        let yv = Vec3::new(yv[0], yv[1], yv[2]);
        let step = |c: Vec3<f64>| -c.dot(yv);
        p = clamp((p.0 + step(au), p.1 + step(av)), ca);
        q = clamp((q.0 - step(bu), q.1 - step(bv)), cb);
    }
    let (pa, _, _) = station_jet(&x.surface, p);
    let (pb, _, _) = station_jet(&y.surface, q);
    gap = gap.min((pa - pb).norm());
    ((pa - pb).norm() < start && gap.is_finite()).then_some((p, q))
}

/// `m·y = r` for a 3×3 `m`, by Cramer's rule; `None` where `m` is
/// singular in `f64`.
fn solve3(m: [[f64; 3]; 3], r: [f64; 3]) -> Option<[f64; 3]> {
    let det = |m: [[f64; 3]; 3]| {
        m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
            - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
    };
    let d = det(m);
    if !(d.is_finite() && d != 0.0) {
        return None;
    }
    let column = |k: usize| {
        let mut n = m;
        for (row, &x) in n.iter_mut().zip(&r) {
            row[k] = x;
        }
        det(n) / d
    };
    Some([column(0), column(1), column(2)])
}

/// **The stations of the cell two scopes meet on**: a shared vertex's
/// chart point on each face, read off each face's own boundary images,
/// or, where no image carries it, its carrier's closed chart inverse
/// ([`Surface::chart_point`]); for one face, one of its vertices on both
/// sides. Empty where neither reads it, which leaves the verifier
/// nothing to confirm.
fn meeting_stations<T: Real>(
    x: &Window<'_, T>,
    y: &Window<'_, T>,
    shared: &Shared,
    cell: SharedCell,
    band: Band,
) -> (Stations, Stations) {
    let vertex = match cell {
        SharedCell::Face(_) => x.boundary.vertices.keys().next().copied(),
        _ => shared.vertex(&x.boundary),
    };
    let Some(v) = vertex else {
        return (Vec::new(), Vec::new());
    };
    let at = |w: &Window<'_, T>| -> Stations {
        w.boundary
            .edges
            .iter()
            .find_map(|e| {
                let end = e.ends.iter().position(|&k| k == v)?;
                let image = e.uses.first()?.image?;
                let p = image.get(end)?;
                Some(vec![(mid_of(p.x), mid_of(p.y))])
            })
            .or_else(|| {
                let p = *w.boundary.vertices.get(&v)?;
                let uv = w.surface.chart_point(p, band).ok()?.uv;
                Some(vec![(mid_of(uv.x), mid_of(uv.y))])
            })
            .unwrap_or_default()
    };
    (at(x), at(y))
}

/// **Each cell's local boundary**, memoized per (window, cell): the
/// question depends only on the face and the cell.
#[derive(Default)]
struct LocalMemo {
    seen: BTreeMap<CellKey, Local>,
    /// Each plane face's part of a cell ([`parted_on_faces`]), read once.
    parts: BTreeMap<CellKey, Option<Rc<injective::PlanePart>>>,
    /// Each sphere face's pole slivers of a cell ([`LocalMemo::poles`]),
    /// read once.
    poles: BTreeMap<CellKey, Option<Rc<Vec<Rect>>>>,
    /// Each sphere window's frontier ([`LocalMemo::frontier`]), read once.
    frontiers: BTreeMap<(bool, usize), Option<Rc<Vec<injective::Mark>>>>,
    /// Each sphere window's outer loop as a chain ([`LocalMemo::chain`]),
    /// read once.
    chains: BTreeMap<(bool, usize), Option<Rc<injective::SphereChain>>>,
    /// Each window's cells as the certificate presented them
    /// ([`injective::kept::KeptCells`]).
    presented: BTreeMap<(bool, usize), Rc<injective::kept::KeptCells>>,
    /// Whether each pair of windows may be parted at a vertex their faces
    /// share ([`injective::Corners`]).
    corners: BTreeMap<(usize, usize), injective::Corners>,
}

/// A cell of one side's window: the side, the window's index on it, and
/// the cell's own bits ([`Cell::bits`]).
type CellKey = (bool, usize, [u64; 4]);

fn cell_key(side_b: bool, index: usize, c: Cell) -> CellKey {
    (side_b, index, c.bits())
}

impl LocalMemo {
    /// The store the certificate keeps a window's presentations in.
    fn presented(&mut self, side_b: bool, index: usize) -> Rc<injective::kept::KeptCells> {
        self.presented.entry((side_b, index)).or_default().clone()
    }

    /// What the windows `i` and `j`, one a side, were found to be at the
    /// vertices their faces share.
    fn corners(&mut self, i: usize, j: usize) -> &mut injective::Corners {
        self.corners.entry((i, j)).or_default()
    }

    /// The walk goes on to its next level.
    fn age(&self) {
        self.presented.values().for_each(|kept| kept.age());
    }

    fn get<T: Real>(
        &mut self,
        side_b: bool,
        index: usize,
        w: &Window<'_, T>,
        c: Cell,
        band: Band,
    ) -> Local {
        self.seen
            .entry(cell_key(side_b, index, c))
            .or_insert_with(|| Local::of(&w.boundary, ball_of(&w.surface, c), band))
            .clone()
    }

    /// A plane face's part of the cell, piece by piece
    /// ([`injective::plane_part_corners`]), read once per cell; `None`
    /// off a plane, and wherever that reader reads none.
    fn part<T: Real>(
        &mut self,
        side_b: bool,
        index: usize,
        w: &Window<'_, T>,
        c: Cell,
        band: Band,
    ) -> Option<Rc<injective::PlanePart>> {
        // Off a plane nothing is read, so nothing is kept.
        if !matches!(w.surface, Surface::Plane { .. }) {
            return None;
        }
        let key = cell_key(side_b, index, c);
        if let Some(part) = self.parts.get(&key) {
            return part.clone();
        }
        let local = self.get(side_b, index, w, c, band);
        let part = injective::plane_part_corners(&piece_of(w, c, &local), band).map(Rc::new);
        self.parts.insert(key, part.clone());
        part
    }

    /// A sphere face's part of the cell where the face holds it at most
    /// at its poles: the chart rectangles there whose images hold every
    /// point of the face the cell's image holds
    /// ([`injective::sphere_pole_slivers`], `off` whether the face's
    /// point door places its station off the face), read once per cell;
    /// `None`
    /// where that reader reads none, and on a capped cell, whose
    /// enclosure holds a cap that is none of its image's points.
    fn poles<T: Real>(
        &mut self,
        side_b: bool,
        index: usize,
        w: &Window<'_, T>,
        c: Cell,
        off: impl FnOnce((f64, f64)) -> bool,
    ) -> Option<Rc<Vec<Rect>>> {
        if c.capped || !globe(&w.surface) {
            return None;
        }
        // The boundary is read on the carrier it is lifted on, the body's
        // own; a motion keeps every chart parameter, so the rectangles
        // are the window's carrier's too. The key names the side and the
        // window as well as the cell: two faces' cells may share a
        // rectangle.
        let own = w.placed.as_ref().map_or(&w.surface, |p| &p.own);
        self.poles
            .entry(cell_key(side_b, index, c))
            .or_insert_with(|| {
                injective::sphere_pole_slivers(own, &w.boundary, (c.u, c.v), off).map(Rc::new)
            })
            .clone()
    }

    /// A sphere face's frontier in its chart
    /// ([`injective::sphere_frontier`]), read once per window; `None` off
    /// a sphere, the one chart that reader's marks are stated in, as
    /// [`LocalMemo::part`] and [`LocalMemo::poles`] read none off their
    /// kinds, and where that reader reads none.
    fn frontier<T: Real>(
        &mut self,
        side_b: bool,
        index: usize,
        w: &Window<'_, T>,
    ) -> Option<Rc<Vec<injective::Mark>>> {
        if !globe(&w.surface) {
            return None;
        }
        self.frontiers
            .entry((side_b, index))
            .or_insert_with(|| injective::sphere_frontier(&w.boundary).map(Rc::new))
            .clone()
    }

    /// A sphere face's outer loop as a chain of chart boxes
    /// ([`injective::sphere_chain`]), read once per window; `None` off a
    /// sphere and where that reader reads none.
    fn chain<T: Real>(
        &mut self,
        side_b: bool,
        index: usize,
        w: &Window<'_, T>,
    ) -> Option<Rc<injective::SphereChain>> {
        if !globe(&w.surface) {
            return None;
        }
        self.chains
            .entry((side_b, index))
            .or_insert_with(|| injective::sphere_chain(&w.boundary).map(Rc::new))
            .clone()
    }
}

/// Whether `surface`'s chart is a sphere's: a sphere's own, or a spheroid's,
/// the same azimuth and latitude under a stretch, one to one off its two
/// poles.
fn globe(surface: &Surface<Interval>) -> bool {
    matches!(surface, Surface::Sphere { .. } | Surface::Spheroid { .. })
}

/// **How far from its pole a [`globe`]'s cap reaches**, its reach read as
/// `outset` by [`crate::cover::ChartChannels::of`]: on a spheroid that is the reach
/// on the sphere of its lesser radius, which it is a stretch of by at most
/// the quotient of the two.
fn cap_outset<T: Real>(surface: &Surface<T>, outset: T) -> T {
    match surface {
        Surface::Spheroid { radii, .. } => outset * (radii.greatest() / radii.least()),
        _ => outset,
    }
}

/// **Whether two faces on one sphere record meet in the pair's cells
/// only on what they share** ([`injective::one_sphere_meets_on_shared`], whose
/// docs carry the argument): the injectivity question's reading of two
/// faces of one body that wear one sphere record, as one chart. One
/// record is one stored carrier, so `S` is one map of `(u, v)` for both;
/// faces on two records are two surfaces (DESIGN `[coincidence.door]`),
/// whatever their values, and are not read. A window read through a
/// motion holds its record's carrier moved, so two of them on one record
/// may be on two carriers, and neither is read. A column's station is
/// placed off a face by its point door, and where the door places it
/// neither on the face nor off it, by the face's chart
/// ([`injective::SphereChain::places_off`], whose docs state its
/// premise). So a station the door places on an edge or a vertex, within
/// the band of it, is decided by the face's rows; one it places in the
/// face is not read by the chart. `false` for one face, a capped cell (its
/// enclosure holds a cap the chart does not), a window read through a
/// motion, two records, and a record that is no sphere.
///
/// **Over a parameter box** (a body at `Interval`) the carrier is not one
/// sphere but one per realization, and its brackets may be wide. The
/// reading reads none of them. At each realization the record is one
/// sphere, and the argument holds for it: every mark encloses that
/// realization's row and joints, and a station placed off a face, by its
/// point door or by enclosures of its rows, is off it at every
/// realization. A cluster wider than [`injective`]'s `chart_slack`, or
/// than the band at the record's radius, declines the pair, so width costs
/// verdicts and never grants one.
fn one_sphere<T: Real>(
    locals: &mut LocalMemo,
    task: &Task,
    (x, y): (&Window<'_, T>, &Window<'_, T>),
    band: Band,
    door: Door<'_>,
) -> bool {
    let pair = task.pair;
    if x.face == y.face || pair.a.capped || pair.b.capped {
        return false;
    }
    if x.placed.is_some()
        || y.placed.is_some()
        || !Body::one_surface_record((x.body, x.record), (y.body, y.record))
    {
        return false;
    }
    // The argument's own premise: off the poles a sphere's chart is one to
    // one up to whole turns, which no other kind is asked for here.
    // `LocalMemo::frontier` checks the kind too, for its reader's domain,
    // so either check alone declines; this one is what the argument rests
    // on.
    if !globe(&x.surface) {
        return false;
    }
    // The most that a radian of the chart moves a point.
    let Some(radius) = geom::cover::own_size(&x.surface) else {
        return false;
    };
    let (Some(fa), Some(fb)) = (
        locals.frontier(false, task.i, x),
        locals.frontier(true, task.j, y),
    ) else {
        return false;
    };
    let mut off = |side_b: bool, p: (f64, f64)| match door(side_b, p) {
        Some(FaceContainment::Out) => true,
        Some(FaceContainment::In) => false,
        Some(FaceContainment::OnEdge(_) | FaceContainment::OnVertex(_)) | None => {
            let (index, w) = if side_b { (task.j, y) } else { (task.i, x) };
            locals
                .chain(side_b, index, w)
                .is_some_and(|c| c.places_off(p))
        }
    };
    injective::one_sphere_meets_on_shared(
        (&fa, &fb),
        ((pair.a.u, pair.a.v), (pair.b.u, pair.b.v)),
        (radius, band),
        &mut off,
    )
}

/// **Whether two faces on one torus record stand apart round its tube in the
/// pair's cells**: the least distance [`tube_chord`] gives the two cells' tube
/// angles is past the band, decided at `ClearanceRead::SelfGap` as every
/// separation of the strict question is.
///
/// Its case is a thin tube's two halves, which share both seams. A cell off the
/// seams and the partner's cell on one stand a good part of the tube's width
/// apart, but on a tube a band or so wide no plane shows it: the plane through the
/// seams has the cell off them at `r·sin(3π/8)` ([`shared_cut`]), and a cell along
/// the tube bends off any plane leaned between the two by more than the gap. The
/// chord reads the whole gap, and nothing along the tube loosens it.
///
/// It is asked last, of a pair the departure and the strip leave to be split, and
/// it concedes nothing: the two cells are apart, whatever they hold. `false` for
/// one face, two records (two surfaces, whatever their values, as
/// [`one_sphere`] has it), a window read through a motion, a capped cell, whose
/// enclosure holds a cap the chart does not, and a record that is no ring torus.
///
/// **Over a parameter box** the record is one torus at each realization, and the
/// radius is read from below over them all, so the gap holds for each.
fn one_torus<T: Real>(task: &Task, (x, y): (&Window<'_, T>, &Window<'_, T>), band: Band) -> bool {
    let (a, b) = (task.pair.a, task.pair.b);
    if x.face == y.face || a.capped || b.capped || x.placed.is_some() || y.placed.is_some() {
        return false;
    }
    if !Body::one_surface_record((x.body, x.record), (y.body, y.record)) {
        return false;
    }
    let Some(gap) = tube_chord(&x.surface, a.v, b.v) else {
        return false;
    };
    let apart = Ask::Below {
        bound: Interval::from_f64(0.0),
        strict: true,
    };
    apart.cleared_from_below(ClearanceRead::SelfGap, gap, band)
}

/// **How far apart two points of the ring torus `surface` stand at least, their
/// tube angles in `a` and in `b`**, from below: `2r·|sin(Δ/2)|` at the least it
/// takes over the angles' differences `Δ`. `None` where `surface` is no ring
/// torus.
///
/// **Why.** Let `ρ = R + r·cos v` be a point's distance from the axis and
/// `z = r·sin v` its height. Two points whose azimuths differ by `Δu` stand apart
/// by the root of `(ρ₁ − ρ₂)² + (z₁ − z₂)² + 2ρ₁ρ₂·(1 − cos Δu)`. On a ring torus
/// `ρ > 0`, so the last term is never negative and drops out; the first two are
/// the chord of the tube's circle between the two angles, `(2r·sin(Δ/2))²`. A
/// spindle's sheet has `ρ ≤ 0` where its two sheets meet, and is another
/// [`Surface`].
///
/// Angles that meet by whole turns give zero: `Δ`'s range then holds a multiple
/// of `τ`, where the sine vanishes.
fn tube_chord(surface: &Surface<Interval>, a: (f64, f64), b: (f64, f64)) -> Option<Interval> {
    let Surface::Torus { ring, .. } = surface else {
        return None;
    };
    let angles = |(lo, hi): (f64, f64)| Interval::from_bounds(lo, hi);
    let half = (angles(a) - angles(b)) * Interval::from_f64(0.5);
    Some(ring.minor_radius() * Interval::from_f64(2.0) * half.sin().abs())
}

/// One window's cell, as the injectivity arms read it.
fn piece_of<'a, T: Real>(w: &'a Window<'_, T>, c: Cell, local: &'a Local) -> Piece<'a> {
    Piece {
        face: w.face,
        surface: &w.surface,
        whole: w.region == Region::Whole,
        boundary: &w.boundary,
        u: c.u,
        v: c.v,
        local,
        ball: ball_of(&w.surface, c),
        toward: None,
    }
}

/// A cell's ball: its centre station on the carrier and the reach that
/// holds the cell's enclosure.
fn ball_of(surface: &Surface<Interval>, c: Cell) -> Ball {
    let (u, v) = centre(c.u, c.v);
    Ball::holding(surface.point_eval(u, v), c.enc)
}

// ------------------------------------- the minimum-separation door

/// **A bracket on the minimum separation between two sides' FACES**,
/// over whatever parameter box the two bodies were evaluated over.
///
/// # What the two numbers mean, exactly
///
/// Write `M(p)` for the minimum distance between the two sides' trimmed
/// faces at parameter point `p`, and let the bodies have been evaluated
/// over a box `B`.
///
/// - `lo` is a certified LOWER bound on `inf{ M(p) : p ∈ B }`: the least
///   `separation_lo` over every cell pair the walk did not discharge,
///   together with the pairs it excluded at admission (by their own
///   `separation_lo`, which is what admission compared). A pair with a
///   cell decided [`CellRegion::Outside`] its face holds no point of it
///   and is discharged; every other pair, a cell the door cannot decide
///   included, stays in, so the cells still standing cover the faces.
/// - `hi`, when present, is an upper bound on `sup{ M(p) : p ∈ B }` up
///   to the band: the least, over every pair examined, of its two centre
///   stations' separation where each station is placed on its face
///   ([`Bracket::witness`]). A station placed `In` is a point of the
///   face; one placed `OnEdge` or `OnVertex` is a decision within the
///   band, and may lie up to the band outside the face. Absent when no
///   examined pair witnessed one.
///
/// So `[lo, hi]` encloses the faces' separation, its upper end up to the
/// band. The window a trimmed face is subdivided over is a superset of
/// the face, and no point of it farther than the band outside the face
/// reaches either end. One consequence, which is the kernel's ε model
/// and not a defect: an `AtLeast c` over faces whose separation is
/// within the band above `c` can read `Violated`.
///
/// # Budget-honest, and no width rule anywhere
///
/// Refinement narrows the bracket and can never falsify it: `lo` only
/// rises as cells shrink, `hi` only falls, and every intermediate state
/// is a true bracket. So a query that runs out of budget REPORTS — there
/// is no width threshold below which this door starts answering and
/// above which it refuses.
///
/// # How WIDE the bracket actually is
///
/// "Budget-honest" says the bracket never lies. It does not say the
/// bracket is tight, and on curved carriers it is not. Measured, two
/// cylinders whose axes are 1 m apart (editor-core's
/// `r2_m10_6_probes_interval::min_separation_brackets_a_curved_pair_at_every_budget`):
///
/// ```text
///   max_cell_pairs =   1   [1, 2.062]   width 1.062
///   max_cell_pairs =   4   [1, 2.062]   width 1.062
///   max_cell_pairs =  32   [1, 2.062]   width 1.062
///   max_cell_pairs = 512   [1, 1.500]   width 0.500   <- the default
/// ```
///
/// So at the shipped budget the upper end of a curved pair's bracket
/// is still ~50% above the truth. A planar neck does far better (~7%),
/// because a plane's window IS its cell. A consumer who needs a tight
/// upper bound on a curved pair must raise [`Budgets::max_cell_pairs`]
/// and pay for it; a consumer who needs a sound LOWER bound has one at
/// every budget, including the first.
///
/// # `hi` is an enclosure, not an attained point pair
///
/// Each term of the fold is an interval-enclosed distance between two
/// cells or two stations of the faces, which bounds the minimum from
/// above at every parameter point, so the fold is sound — but none of
/// them is a pair of points anyone evaluated, and the number should not
/// be reported as one.
///
/// # Cost, and where it is paid
///
/// One subdivision search of up to [`Budgets::max_cell_pairs`]
/// cell pairs per call. A caller that asks once per leaf of a drive pays
/// it once per leaf, and nothing here caps that.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MinSeparation {
    lo: f64,
    hi: Option<f64>,
    receipt: CellReceipt,
    excluded: usize,
    decided: usize,
    meets: Option<Meets>,
}

/// **Two scopes that meet**: a face of each, and the cell of M they
/// share — one face in both scopes, or an edge or a vertex two faces of
/// one body bound on. Their separation is 0, read off topology.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Meets {
    /// The first scope's face.
    pub a: FaceKey,
    /// The second scope's.
    pub b: FaceKey,
    /// The cell they share.
    pub shared: SharedCell,
}

impl MinSeparation {
    /// The lower bound on the faces' separation.
    pub fn lo(&self) -> f64 {
        self.lo
    }

    /// The upper bound on the faces' separation, when some examined pair
    /// witnessed one ([`Bracket::witness`]).
    pub fn hi(&self) -> Option<f64> {
        self.hi
    }

    /// The bracket as the interval it is, a containment-true enclosure
    /// of the faces' separation, when it has an upper end.
    pub fn enclosure(&self) -> Option<Interval> {
        self.hi.map(|hi| Interval::from_bounds(self.lo, hi))
    }

    /// The counting receipt of the sweep that produced it.
    pub fn receipt(&self) -> CellReceipt {
        self.receipt
    }

    /// How many candidate face pairs were excluded at admission — the
    /// ones priced into `lo` by their own root `separation_lo` rather
    /// than subdivided.
    pub fn excluded(&self) -> usize {
        self.excluded
    }

    /// How many region readings the bracket rests on: cells decided
    /// `Inside` or `Outside`, and centre stations a point door placed.
    /// They chose which pairs fed the bracket, and are a receipt line
    /// rather than a census row ([`k_stats::unlogged`]).
    pub fn decided(&self) -> usize {
        self.decided
    }

    /// **Where the two scopes meet**, when they do: the bracket is then
    /// `[0, 0]`, and this is its witness.
    pub fn meets(&self) -> Option<Meets> {
        self.meets
    }

    /// **The human form**: the bracket as numbers and what it cost.
    pub fn render(&self) -> String {
        use core::fmt::Write as _;
        let mut s = String::new();
        let _ = match self.hi {
            Some(hi) => writeln!(
                s,
                "minimum separation of the faces ∈ [{}, {hi}] (width {:e}), certified over the \
                 whole parameter box",
                self.lo,
                hi - self.lo
            ),
            None => writeln!(
                s,
                "minimum separation of the faces ≥ {}, certified over the whole parameter box; \
                 no examined pair witnessed an upper end",
                self.lo
            ),
        };
        let r = self.receipt;
        let _ = writeln!(
            s,
            "  {} candidate pair(s) subdivided, {} excluded at admission; {} discharged \
             ({} of them vacuously, off the face), {} refused, {} split, {} abandoned; \
             {} region reading(s) decided",
            r.candidates,
            self.excluded,
            r.discharged,
            r.outside,
            r.refused,
            r.splits,
            r.abandoned,
            self.decided
        );
        let _ = writeln!(
            s,
            "  the bracket is honest at any budget: refinement narrows it and cannot \
             falsify it."
        );
        if let Some(m) = self.meets {
            let _ = writeln!(
                s,
                "  the scopes meet: faces {:?} and {:?} share {}, so the separation is 0",
                m.a,
                m.b,
                m.shared.payload()
            );
        }
        s
    }

    /// The goldening form: float-exact bits, every float as its exact
    /// bits so the text is a faithful image of the bracket.
    pub fn serialize(&self) -> String {
        let r = self.receipt;
        format!(
            "min_separation lo={:016x} hi={} excluded={} decided={}\nreceipt candidates={} \
             discharged={} violated={} refused={} splits={} abandoned={} outside={} \
             holds={}\n",
            self.lo.to_bits(),
            self.hi
                .map_or_else(|| "none".to_owned(), |hi| format!("{:016x}", hi.to_bits())),
            self.excluded,
            self.decided,
            r.candidates,
            r.discharged,
            r.violated,
            r.refused,
            r.splits,
            r.abandoned,
            r.outside,
            r.holds()
        ) + &self.meets.map_or_else(String::new, |m| {
            format!("meets {:?}/{:?} {}\n", m.a, m.b, m.shared.payload())
        })
    }
}

/// **The minimum-separation door**: what IS the smallest separation
/// between these two sides, as a certified bracket.
///
/// The [`Sweep`] beside it answers `separation ≥ c` — a trichotomy at
/// one bound. This is the same subdivision run as a branch-and-bound
/// instead: a cell pair whose `separation_lo` has risen above the best
/// upper bound found so far cannot hold the minimum, so it is dropped
/// rather than refined, and what is left converges on the pairs that
/// can.
///
/// `same_body` is [`Sweep::run`]'s: the two sides are faces of one body.
/// Two scopes of one body that meet — a face in both, or two faces that
/// share an edge or a vertex — are at separation 0, and the bracket is
/// `[0, 0]` with the shared cell named ([`MinSeparation::meets`]),
/// before anything is enclosed.
///
/// `band` is the one the faces' regions are read at; `budgets` is all
/// the walk is dialled by ([`Budgets::MIN_SEPARATION`] ships): no
/// accelerator switch, since the door is handed bodies already evaluated
/// over whatever parameter box their caller had.
///
/// # What decides, and what it is allowed to decide
///
/// The bracket itself classifies no margin: it takes minima of enclosure
/// endpoints, and the pruning comparison (`separation_lo ≥ hi`) is not a
/// decision either — the same distinction the module header draws about
/// the proximity tree's admission test: it decides which pairs are
/// EXAMINED, never what any of them means, and [`MinSeparation`]'s `lo`
/// is floored at `hi` so a pair dropped at the moment it tied cannot
/// narrow the bracket past the truth.
///
/// The region readings ([`crate::cell_region`] for a cell, the face's
/// point door for a station) do decide, at `band`, and every outcome of
/// each leaves a bracket true to the band: a cell read `Outside` holds
/// no point of its face, so it drops out of the lower end; a station
/// placed `In` is a point of its face, and one placed `OnEdge` or
/// `OnVertex` is within the band of it, so either may bound the upper
/// end; a cell the door cannot decide stays in the lower end, and a
/// station the door does not place stays out of the upper. They choose
/// which pairs feed the bracket and decide nothing a census must see,
/// and [`MinSeparation::decided`] counts them. Like [`Sweep::run`]'s,
/// every reading runs in [`k_stats::unlogged`]'s scope (audit row F41).
///
/// # Cost
///
/// The readings are taken only where they can change the answer: a
/// station pair that would lower the incumbent, and an `Outside` test on
/// a pair that would otherwise be split or floor the bracket. Even so
/// they are most of a call's work, and the `Outside` test, asked of
/// every pair the walk would split, is most of that. Measured on
/// M10-6's measured-minimum rows (debug build, one test at a time; the
/// measure is retired, the number is the walk's), a
/// drive over the neck takes about 2.4× the wall time the walk took
/// with no readings (0.9 s against 2.2 s), and the corpus row that
/// drives every registered assertion about 1.25×.
///
/// # Errors
///
/// [`MinSeparationRefusal`]: a carrier with no admitted window, a side
/// naming no face, and an enclosure that did not evaluate. Never a
/// width, and never a budget: a budget is what the bracket's width is
/// FOR.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs); no bracket of T is branched on
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F41): the engine's undecided reading becomes the pair's sliver refusal"
)]
pub fn min_separation<T: geom_brep::ScalarLanes + CertifiedBounds>(
    a: &Side<'_, T>,
    b: &Side<'_, T>,
    same_body: bool,
    band: Band,
    budgets: Budgets,
) -> Result<MinSeparation, MinSeparationRefusal> {
    k_stats::unlogged("F41", || {
        for (side, which) in [(a, Which::First), (b, Which::Second)] {
            if side.faces.is_empty() {
                return Err(MinSeparationRefusal::EmptyScope { side: which });
            }
        }
        let narrow = |refusal| match refusal {
            EngineRefusal::Unsupported {
                carrier,
                face,
                side,
            } => MinSeparationRefusal::Unsupported {
                carrier,
                face,
                side,
            },
            other => unreachable!("`Side::windows` refuses only `Unsupported`, not {other:?}"),
        };
        let wa = a.windows(Which::First).map_err(narrow)?.of;
        let wb = b.windows(Which::Second).map_err(narrow)?.of;
        if same_body {
            for x in &wa {
                for y in &wb {
                    let shared = Shared::of(&x.boundary, &y.boundary, x.face == y.face);
                    let cell = if x.face == y.face {
                        Some(SharedCell::Face(x.face))
                    } else {
                        shared.cell(&x.boundary)
                    };
                    if let Some(shared) = cell {
                        return Ok(MinSeparation {
                            lo: 0.0,
                            hi: Some(0.0),
                            receipt: CellReceipt::default(),
                            excluded: 0,
                            decided: 0,
                            meets: Some(Meets {
                                a: x.face,
                                b: y.face,
                                shared,
                            }),
                        });
                    }
                }
            }
        }
        let root_a: Vec<Cell> = wa.iter().map(Cell::of).collect();
        let root_b: Vec<Cell> = wb.iter().map(Cell::of).collect();
        // **The root pass is quadratic in the admitted faces, and the tree
        // is not used here.** The bound sweep excludes pairs by
        // `pairs_within(reach)`, where `reach` is the bound the question
        // names; this question names none, and the only honest reach is an
        // upper bound on the answer — which is computed FROM these very
        // root separations. So the pass that would parameterize the tree is
        // the pass the tree would save, and running both would be work for
        // its own sake. What the tree would have excluded is excluded here
        // by the same inequality, and priced into `lo` by each dropped
        // pair's own `separation_lo` rather than by a single reach.
        let roots = root_separations((&wa, &root_a), (&wb, &root_b), same_body)?;
        // The incumbent: the least upper bound on the FACES' separation the
        // root pairs witness ([`Bracket::witness`]), which is what makes the
        // very first bracket true.
        let mut q = Bracket {
            hi: None,
            floor: f64::INFINITY,
            poison: None,
            region: RegionMemo::at(band),
            faces: WindowFaces::of(&wa, &wb),
            against: None,
        };
        for (i, j, _) in &roots {
            if let (Some(x), Some(y), Some(&ca), Some(&cb)) =
                (wa.get(*i), wb.get(*j), root_a.get(*i), root_b.get(*j))
            {
                q.witness((*i, x, ca), (*j, y, cb));
            }
        }
        // Admission: a pair whose separation is entirely above the
        // incumbent cannot hold the minimum. It is priced into the floor by
        // its own `separation_lo` and never subdivided.
        let mut frontier: Vec<Task> = Vec::new();
        let mut excluded = 0usize;
        for (i, j, sep) in &roots {
            let least = certified_lo(*sep);
            if q.above(least) {
                q.floor = q.floor.min(least);
                excluded += 1;
                continue;
            }
            let (Some(&a), Some(&b)) = (root_a.get(*i), root_b.get(*j)) else {
                continue;
            };
            frontier.push(Task {
                k: 0,
                i: *i,
                j: *j,
                pair: CellPair {
                    a,
                    b,
                    depth: 0,
                    fresh: false,
                },
                open: Open {
                    below: true,
                    above: false,
                },
            });
        }
        let receipt = CellReceipt {
            candidates: frontier.len(),
            ..CellReceipt::default()
        };
        let (receipt, _) = walk(budgets, receipt, frontier, &wa, &wb, &mut q);
        if let Some(poison) = q.poison {
            return Err(poison);
        }
        let Bracket {
            hi, floor, region, ..
        } = q;

        // **The floor is capped at the incumbent**, and that cap is what
        // makes the branch-and-bound sound rather than merely plausible. A
        // pair dropped at `separation_lo ≥ hi` has a true minimum at least
        // `hi`, so it can only hold the answer when the answer IS `hi` —
        // and then `lo = hi` is the exact bracket rather than one that
        // walked past the truth. When every pair discharges, that is
        // precisely what comes out.
        let lo = hi.map_or(floor, |hi| floor.min(hi));
        // A face holds a point, and a cell holding a point of its face is
        // never decided `Outside`. Every root cell holds its whole face, and
        // the halves of a split cell hold its points between them, so some
        // pair holding points of both faces is refused, abandoned or pruned
        // by a witnessed `hi`, and each of those leaves `lo` finite.
        assert!(
            lo.is_finite(),
            "kernel defect: `min_separation` priced no pair into its lower end and witnessed no \
             upper end, so a region door decided `Outside` a cell holding a point of its face \
             (receipt {receipt:?})"
        );
        Ok(MinSeparation {
            lo,
            hi,
            receipt,
            excluded,
            decided: region.decided(),
            meets: None,
        })
    })
}

/// [`min_separation`]'s root pass: every pair of a window of `a` and one
/// of `b` with its root cells' separation, each unordered face pair once
/// where the scopes are `same_body`. A separation [`poisoned`] refuses.
fn root_separations<T: Real>(
    (wa, root_a): (&[Window<'_, T>], &[Cell]),
    (wb, root_b): (&[Window<'_, T>], &[Cell]),
    same_body: bool,
) -> Result<Vec<(usize, usize, Interval)>, MinSeparationRefusal> {
    // Two scopes of one body can carry a pair in both orders.
    let mut seen: BTreeSet<(FaceKey, FaceKey)> = BTreeSet::new();
    let mut roots: Vec<(usize, usize, Interval)> = Vec::new();
    for (i, x) in wa.iter().enumerate() {
        for (j, y) in wb.iter().enumerate() {
            if same_body && !seen.insert((x.face.min(y.face), x.face.max(y.face))) {
                continue;
            }
            let (Some(pa), Some(pb)) = (root_a.get(i), root_b.get(j)) else {
                continue;
            };
            let sep = separation(&pa.enc, &pb.enc);
            if poisoned(sep) {
                // Geometry that did not evaluate. Not an indeterminacy
                // refinement could settle and not a budget — the
                // bound sweep's own class, for the same reason.
                return Err(MinSeparationRefusal::PoisonEnclosure {
                    a: x.face,
                    b: y.face,
                });
            }
            roots.push((i, j, sep));
        }
    }
    Ok(roots)
}

/// **The minimum question, per cell pair**: the incumbent upper bound,
/// once some pair has witnessed one, the floor every pair not
/// discharged is priced into, the enclosure that did not evaluate, if
/// one did not, and the region readings the walk took.
///
/// One walk answers two questions with it: [`min_separation`]'s, which
/// refines the bracket to its budget, and [`least_distance`]'s, which
/// refines it against the band ([`Against`]) and stops when the band
/// decides it. The floor is the same in both: a pair the walk cannot
/// split, or will not start, is priced into it and stays priced in for
/// the rest of the walk, so no level's bracket forgets a pair that was
/// never separated.
struct Bracket {
    hi: Option<f64>,
    floor: f64,
    poison: Option<MinSeparationRefusal>,
    region: RegionMemo,
    /// What a poisoned abandoned pair is named by.
    faces: WindowFaces,
    /// Where the bracket is refined against the band: `None` is
    /// [`min_separation`]'s, refined to its budget.
    against: Option<Against>,
}

impl Bracket {
    /// Whether a pair whose cells are `lo` apart at the least cannot
    /// hold a smaller separation than the incumbent.
    fn above(&self, lo: f64) -> bool {
        self.hi.is_some_and(|hi| lo >= hi)
    }

    /// The indices `task`'s windows are read by in the region memo: the
    /// walk's own, but for a bracket against the band, whose walk holds
    /// one window a side and whose memo is the bound question's.
    fn keys(&self, task: &Task) -> (usize, usize) {
        self.against.as_ref().map_or((task.i, task.j), |a| a.keys)
    }

    /// Whether either cell of a pair is decided outside its face.
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
    // (its own ledger paragraph in real.rs); no bracket of T is branched on
    fn outside<T: geom_brep::ScalarLanes + CertifiedBounds>(
        &mut self,
        (i, x, a): (usize, &Window<'_, T>, Cell),
        (j, y, b): (usize, &Window<'_, T>, Cell),
    ) -> bool {
        self.region.ask(false, i, x, a) == CellRegion::Outside
            || self.region.ask(true, j, y, b) == CellRegion::Outside
    }

    /// **What a pair witnesses about the FACES' separation from above**,
    /// folded into the incumbent: the separation of its two centre
    /// stations, when each lies on its face. A station lies on its face
    /// when its cell is decided [`CellRegion::Inside`], whose verdict
    /// placed that very station `In`; not when the cell is decided
    /// `Outside`, whose verdict placed it `Out`; and otherwise when the
    /// face's point door places it `In`, `OnEdge` or `OnVertex`.
    ///
    /// `OnEdge` and `OnVertex` are decisions within the band: such a
    /// station lies on the face's boundary or up to the band outside it.
    /// So the station pair is the distance between two points within
    /// the band of the faces, enclosed over the whole parameter box, and
    /// it bounds the faces' minimum from above up to the band at every
    /// parameter point.
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
    // (its own ledger paragraph in real.rs); no bracket of T is branched on
    fn witness<T: geom_brep::ScalarLanes + CertifiedBounds>(
        &mut self,
        (i, x, a): (usize, &Window<'_, T>, Cell),
        (j, y, b): (usize, &Window<'_, T>, Cell),
    ) {
        let (sa, sb) = (centre(a.u, a.v), centre(b.u, b.v));
        let at = |w: &Window<'_, T>, (u, v): (f64, f64)| enclosure(&w.surface, (u, u), (v, v));
        let stations = separation(&at(x, sa), &at(y, sb));
        // A region is read only where its answer could lower the
        // incumbent.
        if poisoned(stations) || self.hi.is_some_and(|hi| certified_hi(stations) >= hi) {
            return;
        }
        let stations = certified_hi(stations);
        let region = &mut self.region;
        let mut on = |side_b, index, w: &Window<'_, T>, c: Cell, station| match region
            .ask(side_b, index, w, c)
        {
            CellRegion::Inside => true,
            CellRegion::Outside => false,
            CellRegion::Undecided => Candidate::placed(region, side_b, index, w, station),
        };
        if on(false, i, x, a, sa) && on(true, j, y, b, sb) {
            self.hi = Some(stations);
        }
    }
}

// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs); no bracket of T is branched on
impl<T: geom_brep::ScalarLanes + CertifiedBounds> Question<T> for Bracket {
    fn pair(
        &mut self,
        walk: &mut Walk,
        task: Task,
        x: &Window<'_, T>,
        y: &Window<'_, T>,
    ) -> ControlFlow<()> {
        let pair = task.pair;
        let (i, j) = self.keys(&task);
        let sep = separation(&pair.a.enc, &pair.b.enc);
        if poisoned(sep) {
            match &mut self.against {
                // A lower bound that does not certify parts nothing and
                // types nothing: the bound question's walk reads the pair.
                Some(against) => against.verdict = Some(Least::Open),
                None => {
                    self.poison = Some(MinSeparationRefusal::PoisonEnclosure {
                        a: x.face,
                        b: y.face,
                    });
                }
            }
            return ControlFlow::Break(());
        }
        // Against the band the pair's lower bound is the better of its
        // boxes' separation and its supports' gap ([`lower_end`]).
        let lo = match self.against {
            Some(_) => lower_end((&x.surface, pair.a), (&y.surface, pair.b), sep),
            None => certified_lo(sep),
        };
        // Every examined pair may tighten the upper bound, INCLUDING the
        // ones dropped below: a pair that cannot hold the minimum still
        // witnesses a separation of the faces.
        self.witness((i, x, pair.a), (j, y, pair.b));
        if self.above(lo) {
            walk.receipt.discharged += 1;
            return ControlFlow::Continue(());
        }
        // **Off the face.** A cell decided outside its face holds no
        // point of it, so the pair is a leaf that neither floors the
        // bracket nor is refined.
        if self.outside((i, x, pair.a), (j, y, pair.b)) {
            walk.receipt.discharged += 1;
            walk.receipt.outside += 1;
            return ControlFlow::Continue(());
        }
        // **Past the band**, against it: a leaf, priced into the floor and
        // not refined. Refining against the band, and not to a
        // resolution, is this.
        if self.against.as_ref().is_some_and(|a| a.parts(lo)) {
            self.floor = self.floor.min(lo);
            walk.receipt.discharged += 1;
            return ControlFlow::Continue(());
        }
        // A pair the walk cannot split — on the `f64` grid, at the depth
        // budget, or past the pair budget — is REFUSED: it was
        // examined, and its own lower bound floors the bracket.
        match walk.split(task, false, |budget| {
            split(pair, x, y, budget).map(|(lo, hi)| [lo, hi])
        }) {
            Ok(_) => {
                if let Some(against) = &mut self.against {
                    against.halved = against.halved.min(lo);
                }
            }
            Err(stop) => {
                self.floor = self.floor.min(lo);
                let spent = match stop {
                    _ if walk.over_pairs => Some(BracketBudget::Pairs {
                        max_bracket_pairs: walk.budgets.max_cell_pairs,
                    }),
                    Unsplit::Budget(CellBudget::Decisions { max_decisions }) => {
                        Some(BracketBudget::Decisions { max_decisions })
                    }
                    _ => None,
                };
                if let Some(against) = &mut self.against {
                    against.spent = against.spent.or(spent);
                    match stop {
                        Unsplit::Grid => against.gridded = true,
                        Unsplit::Budget(CellBudget::Depth { max_cell_depth }) => {
                            let least = against.deep.map_or(lo, |(held, _)| held.min(lo));
                            against.deep = Some((least, max_cell_depth));
                        }
                        Unsplit::Budget(_) => {}
                    }
                }
            }
        }
        ControlFlow::Continue(())
    }

    /// Against the band, the bracket is read at the end of every level
    /// ([`Against::after_level`]); refined to its budget, it never is.
    fn level(&mut self, next: &[Task]) -> ControlFlow<()> {
        let (floor, hi) = (self.floor, self.hi);
        let Some(against) = &mut self.against else {
            return ControlFlow::Continue(());
        };
        match against.after_level(floor, hi, next.is_empty()) {
            Some(verdict) => {
                against.verdict = Some(verdict);
                ControlFlow::Break(())
            }
            None => ControlFlow::Continue(()),
        }
    }

    /// **The bracket ABANDONS a level that does not fit**: none of it
    /// was examined, so none of it is in the incumbent, and each pair's
    /// own `separation_lo` still floors the bracket — which is the whole
    /// of "honest at any budget". Not refused for the budget: this door
    /// refuses nothing for one. A pair whose separation is [`poisoned`]
    /// is refused as [`Self::pair`] refuses it.
    ///
    /// Against the band the level is the children of pairs the last
    /// level halved, and their parents' lower bounds are already in the
    /// bracket's lower end ([`Against::after_level`]), so it is read as
    /// it stands: undecided at the budget ([`Against::stopped`]).
    fn overflow(&mut self, receipt: &mut CellReceipt, frontier: Vec<Task>, stop: CellBudget) {
        // The minimum's bracket is honest at any width, so a walk the work
        // bound stops reads its floor off the cells it holds, as one the
        // pair budget stops does; against the band, it reads as it stands,
        // undecided at the bound that stopped it.
        if let Some(against) = &mut self.against {
            receipt.abandoned += frontier.len();
            let stop = match stop {
                CellBudget::Pairs { max_cell_pairs } => Some(BracketBudget::Pairs {
                    max_bracket_pairs: max_cell_pairs,
                }),
                CellBudget::Decisions { max_decisions } => {
                    Some(BracketBudget::Decisions { max_decisions })
                }
                // No level overflows for these.
                CellBudget::Depth { .. }
                | CellBudget::HeadCuts { .. }
                | CellBudget::WitnessCells { .. } => None,
            };
            against.spent = against.spent.or(stop);
            against.verdict = Some(against.stopped(self.hi, against.spent));
            return;
        }
        for task in frontier {
            let sep = separation(&task.pair.a.enc, &task.pair.b.enc);
            if poisoned(sep) {
                let (a, b) = self.faces.of_task(&task);
                self.poison
                    .get_or_insert(MinSeparationRefusal::PoisonEnclosure { a, b });
            }
            self.floor = min_bound(self.floor, certified_lo(sep));
            receipt.abandoned += 1;
        }
    }
}

/// Whether a cell pair's separation is no bracket the minimum may read:
/// one that does not certify, or one with an end that is not finite.
/// Behind [`window_of`]'s refusal a cell's enclosure is its certified
/// carrier's, so no admitted face is known to reach the first arm.
fn poisoned(sep: Interval) -> bool {
    sep.ends()
        .is_none_or(|sep| !(sep.lo().is_finite() && sep.hi().is_finite()))
}

// ------------------------------------- two faces that share nothing

/// **How many cell pairs one bracket of two faces that share nothing
/// reads at most** ([`least_distance`]): its own budget, apart from the
/// walk's [`Budgets::max_cell_pairs`], and counted in no receipt of the
/// walk's. A recorded run dial, not a derivation: a bracket that holds
/// the band's edge stalls in a few levels, and one still straddling the
/// band's edge here refuses as undecided at the budget
/// ([`EngineRefusal::BracketBudget`]).
///
/// A constant and not a field of [`Budgets`]: those are the walk's two
/// dials, which callers set by struct literal at about a hundred sites
/// across the crates, and the bracket's budget is not the walk's.
// work-bound: cap — refuses as `EngineRefusal::BracketBudget`
pub const DEFAULT_MAX_BRACKET_PAIRS: usize = 4_096;

/// What the least distance of two faces that share nothing, refined
/// against the band, says ([`least_distance`]).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Least {
    /// Its lower end is decided past the band: the faces are apart.
    Parted,
    /// **The floor.** The bracket `(lo, hi)` sits wholly in the band, or
    /// its lower end is in the band when its refinement stalls: two levels
    /// running that did not narrow it, each halving one cell of one pair on
    /// one axis. A stall is weak evidence that the bracket would not narrow
    /// further ([`geom_core::descent`]). Or a pair on the `f64` grid
    /// keeps its lower end from passing the band ([`Against::gridded`]).
    AtBand {
        /// The bracket `(lo, hi)`.
        separation: (f64, f64),
        /// Whether it sits wholly in the band; `false` for one that stopped
        /// with its upper end past it ([`AtStall`] decides that one).
        wholly: bool,
    },
    /// **The cap.** The bracket `(lo, hi)` still straddles the band's edge,
    /// its lower end in the band, when a budget runs out: undecided at the
    /// budget, its own or the question's work bound.
    Undecided(BracketBudget, (f64, f64)),
    /// None of these, and the bound question's walk reads the pair. The
    /// commonest is a stall with the lower end still at zero: two
    /// curved faces' cells over a whole turn (two coaxial walls, say)
    /// keep a lower end of zero for the few levels the stall waits, so
    /// such a pair is not decided here at any distance and spends the
    /// walk's budget. The rest: a bracket within ε of a coincidence, a
    /// lower bound that does not certify, and a bracket with no upper
    /// end that does not part.
    Open,
}

/// **The least distance of two faces that share nothing, as one bracket
/// refined against the band** (`[topology.tiers]`, `[tolerance.measure]`).
///
/// The bracket is the two faces' own, read in a walk of its own rather
/// than off the cells the bound question's walk holds, and it is
/// [`min_separation`]'s bracket ([`Bracket`]) in [`walk`], refined
/// against the band ([`Against`]). Its lower end is the least, over the
/// cell pairs that may hold the faces' least distance, of each pair's
/// lower bound ([`lower_end`]); a cell decided outside its face holds
/// none of it, and a pair the walk refused or decided past the band
/// stays in it for the rest of the walk. Its upper end is the least
/// separation of two centre stations each placed on its face
/// ([`Bracket::witness`]). A pair whose lower bound is decided past the
/// band is a leaf, and so is one whose lower bound reaches the upper end
/// already witnessed: neither is refined, which is what refining against
/// the band, and not to a resolution, is. Every other pair is halved, a
/// level at a time.
///
/// After each level the bracket is decided at `bound`'s site, against
/// its lower end and the band. `[tolerance.measure]`'s deciding
/// predicate refines while its enclosure straddles the threshold, stops
/// when it lies wholly in the band, and is a refusal carrying the
/// enclosure when it is still undecided at the budget. So the bracket
/// reads:
/// - **wholly past the band** ([`Sign::Positive`]): [`Least::Parted`];
/// - **wholly in it** (a terminal sliver), or with its lower end in the
///   band when its refinement stalls ([`geom_core::descent`]'s stall):
///   [`Least::AtBand`];
/// - **straddling the edge, its lower end in the band, when a level
///   would take it past `budgets.max_cell_pairs`** (the question's is
///   [`DEFAULT_MAX_BRACKET_PAIRS`]), **once the question's work bound
///   (`budgets.max_decisions`, the walk's) is spent, or when it stops with its
///   lower end held by a pair at `budgets.max_cell_depth`**: undecided at the
///   budget, which it names, [`Least::Undecided`];
/// - **anything else** ([`Least::Open`]): the walk reads the pair.
///
/// The faces are parted on the lower end alone: each pair's lower bound
/// is a certified bound on the separation of its cells, whose union
/// holds both faces' points but for cells decided outside them.
///
/// **Not on any receipt.** The bracket's cell pairs are counted in no
/// [`CellReceipt`] of the bound question's: a share-nothing pair the
/// bracket decides is one leaf of that walk, at its root cells. What
/// bounds the bracket's own work is its pair budget, per pair of faces.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs); no bracket of T is branched on
fn least_distance<T: geom_brep::ScalarLanes + CertifiedBounds>(
    (i, x): (usize, &Window<'_, T>),
    (j, y): (usize, &Window<'_, T>),
    region: &mut RegionMemo,
    (bound, band): (ClearanceBound, Band),
    budgets: Budgets,
) -> Least {
    let Some(c) = bound.lower() else {
        return Least::Open;
    };
    let mut q = Bracket {
        hi: None,
        floor: f64::INFINITY,
        poison: None,
        region: core::mem::replace(region, RegionMemo::at(band)),
        faces: WindowFaces(vec![x.face], vec![y.face]),
        against: Some(Against {
            keys: (i, j),
            predicate: bound.predicate(),
            c,
            band,
            lower: f64::NEG_INFINITY,
            halved: f64::INFINITY,
            descent: None,
            spent: None,
            gridded: false,
            deep: None,
            verdict: None,
        }),
    };
    let root = Task {
        k: 0,
        i: 0,
        j: 0,
        pair: CellPair {
            a: Cell::of(x),
            b: Cell::of(y),
            depth: 0,
            fresh: false,
        },
        open: Open {
            below: true,
            above: false,
        },
    };
    let receipt = CellReceipt {
        candidates: 1,
        ..CellReceipt::default()
    };
    let (xs, ys) = (core::slice::from_ref(x), core::slice::from_ref(y));
    walk(budgets, receipt, vec![root], xs, ys, &mut q);
    *region = q.region;
    // Every way out of the walk reads the bracket: a level read at its
    // end (the last with nothing left to halve), a level that does not
    // fit, and a pair that does not certify.
    let Some(verdict) = q.against.and_then(|a| a.verdict) else {
        unreachable!("kernel defect: the bracket against the band left its walk unread")
    };
    verdict
}

/// **A bracket refined against the band**: what [`Bracket`] carries in
/// [`least_distance`]'s walk beyond the minimum's, and how it reads
/// itself at the end of each level.
struct Against {
    /// The region memo's indices of the two faces' windows.
    keys: (usize, usize),
    /// The funnel site the bracket is decided at.
    predicate: ClearanceRead,
    /// The lower bound it is decided against.
    c: Interval,
    band: Band,
    /// The bracket's lower end, as of the last level read: never lowered,
    /// each level's being a true bound as well.
    lower: f64,
    /// The least lower bound of the pairs this level halved.
    halved: f64,
    /// Whether the bracket is still narrowing ([`geom_core::descent`]).
    descent: Option<Descent<()>>,
    /// The budget a split was refused for, the first: the bracket's own in
    /// cell pairs ([`Walk::over_pairs`]), or the question's work bound.
    spent: Option<BracketBudget>,
    /// Whether a pair not past the band lies on the `f64` grid
    /// ([`Unsplit::Grid`]). It stays in the bracket, so whatever the other
    /// pairs come to, the bracket's lower end never passes the band.
    gridded: bool,
    /// The least lower bound of the pairs the depth budget stopped, and that
    /// budget.
    deep: Option<(f64, u32)>,
    /// What the bracket says, once a level or the budget decides it.
    verdict: Option<Least>,
}

impl Against {
    /// The bracket `(lo, hi)` decided against the bound and the band.
    fn read(&self, lo: f64, hi: f64) -> Result<Sign, geom_core::Indeterminate> {
        decide(
            self.predicate,
            Margin::of(Interval::from_bounds(lo, hi) - self.c),
            self.band,
        )
        .map_err(Escalation::erased)
    }

    /// Whether a lower bound `lo` is decided past the band.
    fn parts(&self, lo: f64) -> bool {
        matches!(self.read(lo, lo), Ok(Sign::Positive))
    }

    /// Whether a lower bound `lo` is decided in the band.
    fn in_band(&self, lo: f64) -> bool {
        matches!(self.read(lo, lo), Err(e) if e.terminal_sliver)
    }

    /// **The bracket read where it stops undecided**, `spent` the budget that
    /// stopped it: open unless its lower end is in the band and an upper end
    /// is witnessed. Then at the band where a pair on the grid holds it
    /// there ([`Self::gridded`]) or no budget stopped it, else undecided at
    /// the budget.
    fn stopped(&self, hi: Option<f64>, spent: Option<BracketBudget>) -> Least {
        match (hi, spent) {
            (Some(hi), spent) if self.in_band(self.lower) => {
                let separation = (self.lower, hi);
                match spent {
                    Some(spent) if !self.gridded => Least::Undecided(spent, separation),
                    _ => Least::AtBand {
                        separation,
                        wholly: false,
                    },
                }
            }
            _ => Least::Open,
        }
    }

    /// **A level is done**: `floor` priced the pairs it refused or
    /// decided past the band, as every level before it did, `halved`
    /// the pairs it split, and `hi` is the upper end witnessed so far.
    /// The bracket is read and kept where it narrows; `exhausted` says
    /// no pair is left to halve. `Some` when the reading decides it.
    fn after_level(&mut self, floor: f64, hi: Option<f64>, exhausted: bool) -> Option<Least> {
        let cells = floor.min(core::mem::replace(&mut self.halved, f64::INFINITY));
        let cells = hi.map_or(cells, |hi| cells.min(hi));
        if !cells.is_finite() {
            return Some(Least::Open);
        }
        self.lower = self.lower.max(cells);
        let lower = self.lower;
        let Some(hi) = hi else {
            return if self.parts(lower) {
                Some(Least::Parted)
            } else if self.spent.is_some() || exhausted {
                Some(Least::Open)
            } else {
                None
            };
        };
        let decided = match self.read(lower, hi) {
            Ok(Sign::Positive) => Some(Least::Parted),
            Ok(_) => Some(Least::Open),
            Err(e) if e.terminal_sliver => Some(Least::AtBand {
                separation: (lower, hi),
                wholly: true,
            }),
            Err(e) if e.margin.is_invalid() => Some(Least::Open),
            // Straddling the band's edge: read on, unless refinement has
            // stopped paying or the budget is spent.
            Err(_) => None,
        };
        if decided.is_some() {
            return decided;
        }
        // No pair left to halve is exhaustion only where none was refused
        // for a budget: a level a budget emptied (the bracket's pairs or
        // the question's decisions) is that budget's, and names it.
        let rounds = Descent::after(self.descent.take(), hi - lower, ());
        match rounds.stop(exhausted && self.spent.is_none(), self.spent) {
            // A bracket that goes idle as its pairs run out may have done so
            // for want of the pairs refused, so the budget speaks. The pairs
            // are said before the depth: a pair refused can lower the upper
            // end where the lower one is held.
            Some(Stop::Stall) if self.spent.is_some() => Some(self.stopped(Some(hi), self.spent)),
            // And one whose lower end a pair at the depth budget holds, for
            // want of that pair's halves.
            Some(Stop::Stall) => {
                let deep = self.deep.filter(|&(held, _)| held <= lower);
                let spent = deep.map(|(_, max_cell_depth)| BracketBudget::Depth { max_cell_depth });
                Some(self.stopped(Some(hi), spent))
            }
            Some(Stop::Wall(stop)) => Some(self.stopped(Some(hi), Some(stop))),
            None => {
                self.descent = Some(rounds);
                None
            }
        }
    }
}

/// **A lower bound on the separation of two cells**: the better of the
/// boxes' separation `boxed`, certified and finite, and the supports' gap
/// along the best of [`support_separation`]'s directions, each a bound
/// on the cells' least distance.
///
/// Each is taken at its low end: the gap's high end is no bound on the
/// least distance. The gap's two ends are two endpoints formed over a
/// thin norm ([`support_gap`]), so they differ by rounding on every pair,
/// and a lower end read off the high end is above the true one by those
/// few ulps.
fn lower_end(
    (x, a): (&Surface<Interval>, Cell),
    (y, b): (&Surface<Interval>, Cell),
    boxed: Interval,
) -> f64 {
    let (ha, hb) = (Hull::of(x, a), Hull::of(y, b));
    let boxed = certified_lo(boxed);
    support_separation((x, a, &ha), (y, b, &hb))
        .and_then(|(_, gap)| gap.ends())
        .map(Ends::lo)
        .filter(|gap| gap.is_finite())
        .map_or(boxed, |gap| gap.max(boxed))
}

/// **An enclosure's midpoint**, read off its two ends: the walk's one
/// spelling of a selection. Every reader of it chooses (a seed's
/// stations, a chart line's heading, a direction to read a support or
/// an offset along) and certifies nothing by it: what is decided is
/// read along the choice, true along any.
fn mid_of(i: Interval) -> f64 {
    geom_core::SpanLocate::middle(i).unwrap_or(f64::NAN)
}

// ------------------------------------------------- carrier windows

/// A face's domain window: the carrier it sits on, lifted to the
/// interval scalar, the rectangle of carrier parameters the engine
/// subdivides, and the vertices that decide adjacency.
#[derive(Debug, Clone)]
struct Window<'b, T: Real> {
    face: FaceKey,
    /// The surface record the face wears. Two windows of one body on one
    /// record are on one stored carrier, and hold it as `surface` where
    /// neither is read through a motion (`placed`), whose `surface` is
    /// the record's carrier moved ([`one_sphere`]).
    record: crate::SurfaceKey,
    /// The cap outset a sphere face's window reaching one pole asks of
    /// its cells ([`Cap`]); `None` on every other window.
    cap: Option<Cap>,
    /// What the window is of its face, which says who reads a cell's
    /// region.
    region: Region,
    /// The carrier, lifted, in the frame the question is read in.
    surface: Surface<Interval>,
    /// Where the side is read through a motion, the motion and the face's
    /// own carrier; `None` where the body's coordinates are the
    /// question's.
    placed: Option<ReadThrough<T>>,
    u: (f64, f64),
    v: (f64, f64),
    /// **The carrier's singular set** ([`singular_lines`]): what the
    /// touching split reads a collapse off ([`Axes::Metric`]). It is the
    /// carrier's, not clipped to the window: a line outside the window
    /// meets none of its cells.
    singular: Vec<SingularLine>,
    /// **The body the face is read from**, which [`cell_region`](crate::cell_region::cell_region) reads
    /// the face's region off: a cell the door decides
    /// [`CellRegion::Outside`] holds no point of the FACE, so
    /// classifying it would classify a place the body does not occupy.
    body: &'b Body<T>,
    /// The face's boundary, lifted: what the injectivity question reads
    /// two faces' shared cells and a cell's local boundary off. Its
    /// vertices are named by their point-key class ([`PointTies`]).
    boundary: Boundary,
    /// **The face's own vertices behind each class name** its boundary
    /// holds, where the class has more than one vertex in the solid: what
    /// tier 3's facts, kept by the body's own keys, are looked up by.
    named: Named,
    /// How far the boundary's stored rows sit off their carriers
    /// ([`measured_allowance`]): what every reading of the face's chart
    /// window in this engine widens by, the window's own and its
    /// cover's in depth ([`parted_in_depth`]).
    allowance: crate::cover::RowAllowance<T>,
    /// The face's poses, built once in the ask, when a cell is first read
    /// in one ([`injective::FacePoses`]).
    poses: injective::FacePoses,
}

/// **A sphere window's cap outset**: the window holds every point of its
/// face once each cell whose `v` reaches the window's end at the pole is
/// read widened by `outset` metres ([`crate::cover::PeriodicChartWindow`],
/// "a sphere"). That cell's image holds the pole, since the window ends
/// past it ([`full_latitude`]); the outset holds the face's cap about it.
#[derive(Debug, Clone, Copy)]
struct Cap {
    /// Whether the pole is the north one, at the window's `v` high end.
    north: bool,
    /// The cap's reach from the pole, in metres.
    outset: f64,
}

/// **A window of a side read through a motion.**
#[derive(Debug, Clone)]
struct ReadThrough<T: Real> {
    /// The rigid motion from the body's coordinates into the question's.
    motion: RigidMotion<T>,
    /// The carrier lifted in the body's own coordinates: what a cell's
    /// region is read against, beside the face's own boundary.
    own: Surface<Interval>,
}

impl<'b, T: Real> Window<'b, T> {
    /// The window's body as the question reads it: through the side's
    /// motion, where it has one.
    fn seat(&self) -> crate::Seat<'b, T> {
        crate::Seat::from_motion(self.body, self.placed.as_ref().map(|p| p.motion))
    }
}

/// **What a window is of its face.**
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Region {
    /// The window IS the face: an iso-bounded NURBS face's knot domain
    /// ([`iso_bounded_domain`]). Every cell of it lies in the closed
    /// face and every station of it is a point of the face, so a cell
    /// reads [`CellRegion::Inside`] and a station is admitted with no
    /// point-in-face door asked. A cell on the domain's edge holds
    /// boundary points of the face too, and every one of its points is
    /// still a point of the closed face, which is what the minimum walk
    /// reads off `Inside`: its centre station is a point of the face.
    Whole,
    /// The window is a superset of the face (every analytic carrier,
    /// and a NURBS face that is not its whole patch):
    /// [`cell_region`](crate::cell_region::cell_region) reads each cell, and [`station_region`] each
    /// station.
    Trimmed,
}

/// **The cell verdict is per (WINDOW, CELL); the sweep asks it per
/// PAIR.** This memo makes the difference cost nothing: a cell of
/// window `i` is paired with every admitted cell of the other side,
/// and the answer depends only on the window and the cell.
///
/// The KEY is the cell's `f64` bits, not its value: cell corners are
/// the split rule's own arithmetic, so two cells are the same cell
/// exactly when their four bounds are bit-identical, and a bitwise key
/// is total where a float comparison would have to decide something.
/// [`CellReceipt::outside`] still counts pairs.
struct RegionMemo {
    /// The band every cell and station is decided at: the sweep's.
    band: Band,
    seen: BTreeMap<CellKey, CellRegion>,
    /// The witness stations the point doors were asked to place, by the
    /// same bitwise key, and where they placed them.
    stations: BTreeMap<(bool, usize, u64, u64), Option<FaceContainment>>,
    /// The sides stations were asked for ([`Self::side`]), by the same key: a
    /// head asks one again where its course and its own end stand at one
    /// place. Not [`Self::stations`]: that door places a witness at the
    /// sweep's band and says which cell holds it, and this one says the side
    /// at the trim's own error.
    sides: BTreeMap<(bool, usize, u64, u64), CellRegion>,
    /// Each window's boundary lifted, once: every cell of the window
    /// reads it.
    lifted: BTreeMap<(bool, usize), Vec<BoundaryStop>>,
}

impl RegionMemo {
    fn at(band: Band) -> Self {
        Self {
            band,
            seen: BTreeMap::new(),
            stations: BTreeMap::new(),
            sides: BTreeMap::new(),
            lifted: BTreeMap::new(),
        }
    }

    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
    // (its own ledger paragraph in real.rs); no bracket of T is branched on
    fn ask<T: geom_brep::ScalarLanes + CertifiedBounds>(
        &mut self,
        side_b: bool,
        index: usize,
        w: &Window<'_, T>,
        c: Cell,
    ) -> CellRegion {
        let key = cell_key(side_b, index, c);
        if let Some(&known) = self.seen.get(&key) {
            return known;
        }
        // A capped cell stands for the cap about its pole as well as its
        // image, and the cap is none of the image's points, so the
        // image's region does not answer for it. No row pins this arm: a
        // capped cell's image holds the pole, a vertex of the face, and
        // the region reader then reads it `Undecided` on its own. The row
        // `cap_rows::a_capped_cell_short_of_its_faces_meridian_is_not_read_outside`
        // pins the outcome, and stays green with this arm gone. The arm
        // keeps the cap's soundness from resting on that.
        if c.capped {
            return CellRegion::Undecided;
        }
        #[cfg(test)]
        if let Some(off) =
            OFF_POSED_FACE.with_borrow(|off| off.as_ref().map(|f| f(w.face, (c.u, c.v))))
        {
            return if off {
                CellRegion::Outside
            } else {
                CellRegion::Undecided
            };
        }
        let region = match w.region {
            Region::Whole => CellRegion::Inside,
            Region::Trimmed => match w.body.face(w.face).map(|f| f.surface()) {
                None | Some(Err(_)) => CellRegion::Undecided,
                Some(Ok(stored)) => {
                    // The carrier is the window's own lift, which
                    // [`window_of`] admitted only where it certifies.
                    let boundary = self
                        .lifted
                        .entry((side_b, index))
                        .or_insert_with(|| lift_boundary(w.body, w.face, self.band));
                    cell_region_lifted(
                        w.body,
                        w.face,
                        (
                            stored,
                            w.placed.as_ref().map_or(&w.surface, |p| &p.own),
                            boundary,
                        ),
                        c.u,
                        c.v,
                        self.band,
                    )
                }
            },
        };
        self.seen.insert(key, region);
        region
    }

    /// **Whether the set `near` of window `index`'s carrier lies on one side
    /// of the face's trim** ([`crate::cell_region::near_is_free`]): the
    /// whole carrier's window has no trim; a window read through a motion
    /// is not read here: its pieces stand in the posed frame, its carrier in its own.
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
    // (its own ledger paragraph in real.rs); no bracket of T is branched on
    fn free<T: geom_brep::ScalarLanes + CertifiedBounds>(
        &mut self,
        side_b: bool,
        index: usize,
        w: &Window<'_, T>,
        near: &crate::cell_region::Near,
    ) -> Option<crate::cell_region::ClearedBy> {
        if w.placed.is_some() {
            return None;
        }
        match w.region {
            Region::Whole => Some(crate::cell_region::ClearedBy::Held),
            Region::Trimmed => {
                let boundary = self
                    .lifted
                    .entry((side_b, index))
                    .or_insert_with(|| lift_boundary(w.body, w.face, self.band));
                crate::cell_region::near_is_free((&w.surface, boundary), near, self.band)
            }
        }
    }

    /// **Which side of the trim a station `uv` of window `index` lies on**,
    /// in a set [`Self::free`] holds it in
    /// ([`crate::cell_region::witness`]).
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
    // (its own ledger paragraph in real.rs); no bracket of T is branched on
    fn side<T: geom_brep::ScalarLanes + CertifiedBounds>(
        &mut self,
        side_b: bool,
        index: usize,
        w: &Window<'_, T>,
        uv: (f64, f64),
    ) -> CellRegion {
        if w.placed.is_some() {
            return CellRegion::Undecided;
        }
        let key = (side_b, index, uv.0.to_bits(), uv.1.to_bits());
        if let Some(&known) = self.sides.get(&key) {
            return known;
        }
        let side = match w.region {
            Region::Whole => CellRegion::Inside,
            Region::Trimmed => match w.body.face(w.face).map(|f| f.surface()) {
                None | Some(Err(_)) => CellRegion::Undecided,
                Some(Ok(stored)) => {
                    let boundary = self
                        .lifted
                        .entry((side_b, index))
                        .or_insert_with(|| lift_boundary(w.body, w.face, self.band));
                    crate::cell_region::witness(w.body, w.face, (stored, boundary), uv, self.band)
                }
            },
        };
        self.sides.insert(key, side);
        side
    }

    /// **Whether `path` of window `index`'s chart lies in the face**
    /// ([`path_on_face`]): a path of a whole carrier's window does; a
    /// window read through a motion is not read here, as [`Self::free`]'s
    /// is not.
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
    // (its own ledger paragraph in real.rs); no bracket of T is branched on
    fn path<T: geom_brep::ScalarLanes + CertifiedBounds>(
        &mut self,
        side_b: bool,
        index: usize,
        w: &Window<'_, T>,
        path: &crate::cell_region::FacePath,
    ) -> bool {
        if w.placed.is_some() {
            return false;
        }
        match (w.region, w.body.face(w.face).map(|f| f.surface())) {
            (Region::Whole, _) => true,
            (Region::Trimmed, Some(Ok(stored))) => {
                let boundary = self
                    .lifted
                    .entry((side_b, index))
                    .or_insert_with(|| lift_boundary(w.body, w.face, self.band));
                path_on_face(
                    w.body,
                    w.face,
                    (stored, &w.surface, boundary),
                    path,
                    self.band,
                )
            }
            (Region::Trimmed, _) => false,
        }
    }

    /// Where the face's point door places the station `(u, v)` of
    /// window `index` ([`station_region`]).
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
    // (its own ledger paragraph in real.rs); no bracket of T is branched on
    fn station<T: geom_brep::ScalarLanes + CertifiedBounds>(
        &mut self,
        side_b: bool,
        index: usize,
        w: &Window<'_, T>,
        (u, v): (f64, f64),
    ) -> Option<FaceContainment> {
        *self
            .stations
            .entry((side_b, index, u.to_bits(), v.to_bits()))
            .or_insert_with(|| station_region(w.body, w.face, (u, v), self.band))
    }

    /// How many readings of a face's region the answer rests on: cells
    /// decided `Inside` or `Outside`, and stations a point door placed
    /// (a witness's, and a sphere cell's band's that
    /// [`LocalMemo::poles`] asks).
    fn decided(&self) -> usize {
        let cells = self
            .seen
            .values()
            .filter(|&&r| r != CellRegion::Undecided)
            .count();
        cells + self.stations.values().filter(|p| p.is_some()).count()
    }
}

/// The canonical latitude range, widened the same way. Evaluating a
/// hair past a pole lands on the sphere's far side, which is still on
/// the sphere: the widening can only ADD points to an enclosure.
fn full_latitude() -> (f64, f64) {
    (
        (-core::f64::consts::FRAC_PI_2).next_down(),
        core::f64::consts::FRAC_PI_2.next_up(),
    )
}

/// A pair of window ends, as the `f64` range their certified brackets
/// span; `None` where either end does not certify, which leaves the
/// channel its canonical range.
fn lifted_ends<T: CertifiedBounds>((lo, hi): (T, T)) -> Option<(f64, f64)> {
    Some((lo.certified_bracket()?.lo(), hi.certified_bracket()?.hi()))
}

/// A periodic channel's window at `f64`: the certified range of its ends
/// where it is part of a turn; the turn from its low end where it is the
/// whole one; the canonical turn where an end does not certify. Every
/// whole-turn chart window comes here, as the turn from the widest gap
/// ([`crate::cover::PeriodicChartWindow`], "a whole turn"), a turn's
/// enclosure wide: this keeps its start, where the canonical turn would
/// move it back onto a line at `0`. A sphere's whole turn is the one
/// exception: [`window_of`] puts it on the canonical turn, which
/// [`turn_start`] then starts off the face's lines as any other.
fn within_turn<T: CertifiedBounds>(turn: TurnWindow<T>) -> (f64, f64) {
    let ends = turn.window();
    let Some((lo, hi)) = lifted_ends((ends.lo, ends.hi)) else {
        return full_turn();
    };
    match turn {
        TurnWindow::Part(_) => (lo, hi),
        TurnWindow::Whole(_) => injective::turn_from(lo),
    }
}

/// **A spindle sheet's canonical tube-angle range** `[−v*, v*]`, its
/// apexes' angle ([`geom::sheet_apex`]) taken at its widest over the
/// lifted datums, widened as [`full_latitude`] is. Evaluating a hair
/// past an apex lands a hair from it, on the torus's other sheet: the
/// widening can only ADD points to an enclosure.
fn sheet_latitude(major_radius: Interval, minor_radius: Interval) -> (f64, f64) {
    let apex = certified_hi(geom::sheet_apex(major_radius, minor_radius).v).next_up();
    (-apex, apex)
}

/// **The allowance this engine widens a face's chart window by**: the
/// largest envelope the stored rows of its boundary measured
/// ([`geom_brep::PcurveCertificate::envelope`]), each row's carrier
/// sitting no farther than that off the row's chart image. A
/// certificate's measure, read here because the engine certifies; the
/// band of a clearance question is the question's own and need not be
/// the band the rows were certified on, so it is no bound on them.
///
/// **A fit read beside its deck element adds no rounding here**: its
/// translated rows are summed at the interval scalar ([`row_at_interval`]),
/// which encloses each sum, so the envelope is the whole charge.
fn measured_allowance<T: geom_core::Certifies>(
    body: &Body<T>,
    f: FaceView<'_, T>,
    envelope: impl Fn(&geom_brep::PcurveCache<T>) -> f64,
) -> crate::cover::RowAllowance<T> {
    let envelope = f
        .boundary_by_loop()
        .flat_map(|(_, members, _)| members)
        .filter_map(|member| match member {
            BoundaryMember::Edge { he, .. } => body.pcurve(he),
            BoundaryMember::Isolated { .. } => None,
        })
        .fold(0.0_f64, |widest, row| widest.max(envelope(row)));
    crate::cover::RowAllowance::measured(envelope)
}

/// **A face's window on a periodic axis, started off the face's lines
/// where the face leaves room for it**: a seam, or a gap round the turn. No
/// line of the face then lies in the strip by which a whole turn's end
/// overlaps its start. A face that spans the turn with no seam keeps `w`,
/// and a line in that strip is read at both ends
/// (`work/embedchart/a-line-in-a-full-turn-windows-strip-is-read-at-both-ends.md`).
/// Any whole turn holds the face, so the start concedes nothing.
///
/// The current means, where the window `w` on `axis` is the canonical turn
/// ([`full_turn`]):
///
/// - on a face with a seam on the axis (an edge it uses twice, a line of
///   the axis whose first use certifies), the turn from the seam's far
///   bound, the farthest of its edges' where several store it;
/// - on a face whose outer loop's stored hull ([`Boundary::extent`])
///   leaves a gap round the turn and is not already inside the window, off
///   that strip at both its ends, the turn from inside the gap
///   ([`injective::start_in_gap`]), which holds the hull as stored.
///
/// Both end outward ([`injective::turn_from`]), a whole turn wherever in
/// its enclosure the seam lies and whatever the turn rounds to.
pub(crate) fn turn_start(
    surface: &Surface<Interval>,
    boundary: &Boundary,
    axis: Axis,
    w: (f64, f64),
) -> (f64, f64) {
    if !injective::periodic(surface, axis) || w != full_turn() {
        return w;
    }
    let mut seams = boundary.edges.iter().filter_map(|e| {
        let ats: Vec<Interval> = e
            .uses
            .iter()
            .filter_map(|u| u.iso)
            .filter(|i| i.held == axis && !i.full)
            .map(|i| i.at)
            .collect();
        (ats.len() == 2 && ats[0].is_certified()).then(|| ats[0])
    });
    let seam = seams.next().map(|first| {
        // A seam split into edges is one line that each edge stores: past
        // every one of them that reaches over the bound.
        let mut others: Vec<Interval> = seams
            .map(|at| injective::wrap(at, certified_hi(first)))
            .collect();
        others.sort_by(|a, b| certified_lo(*a).total_cmp(&certified_lo(*b)));
        others.into_iter().fold(certified_hi(first), |start, at| {
            if certified_lo(at) <= start {
                start.max(certified_hi(at))
            } else {
                start
            }
        })
    });
    let gap = || {
        let (lo, hi) = boundary.extent?[axis.index()];
        // The strip the window's two ends share, at its start (up to its
        // end moved a turn back) and at its end (from `TURN` on).
        let strip = certified_hi(injective::wrap_by(Interval::from_bounds(w.1, w.1), -1.0));
        let clear = strip < lo && hi < injective::TURN;
        let gap = injective::TURN - (hi - lo);
        (!clear && gap > 0.0).then_some(injective::start_in_gap(gap, lo))
    };
    seam.or_else(gap).map_or(w, injective::turn_from)
}

/// **Which carriers are admitted, and the argument for each window.**
///
/// A window must be a SUPERSET of the face's region in carrier
/// parameters, and the argument is the same in every arm: a coordinate
/// that is an affine function of position attains its extremes over a
/// compact region on that region's BOUNDARY, so the boundary's own
/// enclosure bounds it; a coordinate with an interior extremum, or a
/// periodic one no boundary bounds, takes its whole canonical range.
///
/// - **Plane**: `u` and `v` are arc-length coordinates along the stored
///   frame, both affine — the rectangle hull of the boundary's `(u, v)`
///   enclosure is the window.
/// - **Cylinder**: `v` is the axial coordinate, affine, and takes the
///   boundary's range. `u` is the azimuth: where the face is the side
///   of its outer loop that the loop bounds in the chart, it takes the
///   range its boundary's chart images span, widened by the slack of
///   the envelopes their rows measured ([`measured_allowance`],
///   [`crate::cover::bounded_chart_window`]). The
///   face then lies inside its boundary's lifted span, and each boundary
///   point pulls back to within the chord slack of its image, both
///   points on circles of the one radius about the axis; any other face,
///   and one whose range spans a period, takes the whole turn.
/// - **Cone**: `v` is the signed slant arc length from the apex, and
///   `(p − apex)·axis = v·cos α`, so `v` is an affine function of
///   position with no critical point on the carrier but the apex: it
///   takes the boundary's range of that projection over `cos α`, widened
///   to the apex's `0` unless the boundary winds nowhere
///   ([`winds_nowhere`]): a face may hold the apex inside. A window
///   symmetric about the apex would hold the mirror
///   nappe, and on it halving `u` never narrows the enclosure (each
///   azimuth's generator meets its opposite's), so no subdivision could
///   decide anything. `u` takes the whole turn; a cone whose `cos α`
///   straddles zero has no finite window. (The sphere's cap outset would
///   serve a face reaching the apex the same way.)
/// - **Sphere**: latitude is `asin` of an affine function of position,
///   so over a face it peaks on the boundary or at a pole. Where the face
///   is the side of its outer loop that the loop bounds in the chart, `v`
///   takes the latitude its boundary's chart images span, widened by the
///   meridian's slack and clamped to the canonical sheet, ended past each
///   pole it reaches ([`full_latitude`]). `u` takes their azimuth, widened
///   by the slack on a floor radius; where the window reaches one pole it
///   carries a cap outset in metres ([`Cap`]), and **the window, with
///   each cell whose `v` reaches that pole widened by the outset, holds
///   the face** ([`crate::cover::PeriodicChartWindow`], "a sphere"). A
///   face reaching both poles takes the whole turn in `u`, since a cell
///   here carries one cap. A face whose loops wind the axis (a cap or a
///   zone on seamless rims) takes the whole turn in `u` and the latitudes
///   its loops span, out to the pole it holds; any other face takes the
///   canonical ranges. Every other carrier's outset is zero.
/// - **Torus**: both coordinates are periodic, so no box bounds either.
///   The boundary's stored chart images do, where the face is the side
///   of its outer loop that the loop bounds in the chart: the window is
///   their rectangle, widened by the same slack
///   ([`crate::cover::bounded_chart_window`]), each channel the whole
///   turn where that spans a period or an end does not certify
///   ([`lifted_ends`]). Any other face takes the whole tube.
/// - **Spindle sheet**: `u` takes the whole turn. `v` takes the latitude
///   its boundary's chart images span, on the same terms
///   ([`crate::cover::bounded_chart_window`]), certified and strictly
///   inside `(−π, π)`, met with the canonical range between the apexes
///   ([`sheet_latitude`]); any other face takes that canonical range, as
///   the sphere does.
/// - **NURBS**: the knot domain ([`knot_domain`]), the chart's whole
///   parameter set. A face whose boundary is its chart's own isos, run
///   once around that domain — every loft and sweep wall — is the whole
///   patch, and the window is exact ([`iso_bounded_domain`],
///   [`Region::Whole`]); any other face is a region of it, read as an
///   analytic face's window is ([`Region::Trimmed`]).
/// - **An approximated face** is its fit, a NURBS face, and takes the
///   NURBS window.
///
/// The carrier is read in its STORED chart, for every carrier kind, and
/// lifted to the interval scalar ([`Interval::from_certified`]): a
/// plane's `u_ref` is the in-plane direction its construction handed
/// `newell_plane` (a swept segment, the sketch's `x` axis), read as
/// stored. `refines` is the door that refuses a chart subdivision
/// cannot narrow, whatever made it wide.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs); no bracket of T is branched on
fn window_of<'b, T: geom_core::Certifies + CertifiedBounds>(
    body: &'b Body<T>,
    face: FaceKey,
    side: Which,
    at: Option<&RigidMotion<T>>,
    ties: &PointTies<T>,
) -> Result<Window<'b, T>, EngineRefusal> {
    let unsupported = |carrier| {
        Err(EngineRefusal::Unsupported {
            carrier,
            face,
            side,
        })
    };
    let Some(f) = body.face(face) else {
        return unsupported("an unreadable face");
    };
    let Ok(stored) = f.surface() else {
        return unsupported("the pending face");
    };
    let Some((cover, boundary, named)) = boundary_of(body, face, ties) else {
        return unsupported(if ties.cuts_face(body, face) {
            "a face whose rim a tie cuts where the cut does not read"
        } else if ties.punctures.contains_key(&face) {
            "a face a vertex tie punctures where the puncture does not read"
        } else {
            "a face whose boundary carries no sound enclosure"
        });
    };
    // The boundary's range of `(x − origin)·dir`: the hull of each
    // piece's support along `dir`, which holds the boundary and is tight
    // in any frame.
    let offset = |origin: Point3<Interval>, dir: Vec3<Interval>| -> Interval {
        let (lo, hi) = cover.range_along(origin, dir);
        Interval::from_bounds(certified_lo(lo), certified_hi(hi))
    };
    // The boundary's range of a chart parameter that the carrier
    // evaluates as `origin + dir·v`: `Line::param`, correct for any `dir`.
    let along = |origin: Point3<Interval>, dir: Vec3<Interval>| -> (f64, f64) {
        // `Line::param`'s coefficient, spelled out: `dir` is the chart's
        // own, not a unit direction.
        let d = offset(origin, dir) / dir.norm_squared();
        (certified_lo(d), certified_hi(d))
    };
    let Some(charted) = carrier_lifted(stored) else {
        return unsupported("a face whose carrier does not certify");
    };
    let superset = |u, v| (u, v, Region::Trimmed);
    let allowance = measured_allowance(body, f, |row| row.certificate().envelope);
    // The chart window a torus, sheet, cylinder or sphere face's
    // boundary reads, in the channels its carrier reads; `None` off
    // those.
    // cover-reader: refuses — a torus, sheet or cylinder face's chart window, the span its boundary's chart images cover in each channel its carrier reads, widened by its chord slack and read only on the loop's bounded side, each channel the whole turn (the sheet's v the apex-to-apex range) where it spans a period or does not certify: a wider window is still a superset of the face, so it never grants a pair, and only adds cells off the face, which near the axis of a near-horn tube, near an apex, or past a cylinder's ruling at the turn's end no reading parts; a narrower one would leave part of the face outside its window
    let chart = || crate::cover::bounded_chart_window(body, face, allowance);
    let mut cap = None;
    let (u, v, region) = match &charted {
        Surface::Plane { frame } => {
            let (origin, normal, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
            superset(along(origin, u_ref), along(origin, normal.cross(u_ref)))
        }
        Surface::Cylinder { frame, .. } => {
            let (origin, axis) = (frame.origin(), frame.axis());
            let u = chart()
                .and_then(|w| w.u)
                .map_or(full_turn(), |u| within_turn(u.turn));
            superset(u, along(origin, axis))
        }
        Surface::Cone(cone) => {
            let (apex, axis) = (cone.apex(), cone.axis());
            // `slant` encloses `v` over the boundary. The face's `v`
            // peaks on its boundary or at the apex, so `slant` widened
            // to `0` holds it, and `slant` alone does wherever it holds
            // `0` already. It does when the apex is on the boundary,
            // and when the boundary meets both nappes. Otherwise the
            // boundary lies on one nappe, off the apex; were the apex
            // inside the face, a small circle about it would be
            // homologous, on the punctured nappe, to the whole boundary,
            // which would wind once. So a boundary winding nowhere
            // leaves the apex off the face, or `0` inside `slant`.
            let slant = offset(apex, axis) / cone.slope().cos();
            let (lo, hi) = (certified_lo(slant), certified_hi(slant));
            let v = if winds_nowhere(body, f) {
                (lo, hi)
            } else {
                (min_bound(lo, 0.0), max_bound(hi, 0.0))
            };
            superset(full_turn(), v)
        }
        Surface::Sphere { .. } | Surface::Spheroid { .. } => {
            let whole = (full_turn(), full_latitude());
            let (u, v) = chart().map_or(whole, |w| {
                let [south, north] = w.poles;
                let latitudes = w.v.map(TurnWindow::window);
                let (Some(u), Some(v)) = (w.u, latitudes.and_then(|v| lifted_ends((v.lo, v.hi))))
                else {
                    return whole;
                };
                let (lo, hi) = full_latitude();
                let v = (
                    if south { lo } else { v.0.max(lo) },
                    if north { hi } else { v.1.min(hi) },
                );
                // A face the door gives a whole turn takes the canonical
                // one, as a whole-sphere face does: either turn holds every
                // angle, and `turn_start` places both alike.
                if matches!(u.turn, TurnWindow::Whole(_)) {
                    return (full_turn(), v);
                }
                let outset = u.outset().map(|outset| cap_outset(stored, outset));
                let u = within_turn(u.turn);
                match outset.map(|o| o.certified_bracket().map(geom_core::Ends::hi)) {
                    None => (u, v),
                    Some(Some(outset)) if south != north => {
                        cap = Some(Cap { north, outset });
                        (u, v)
                    }
                    Some(_) => (full_turn(), v),
                }
            });
            superset(u, v)
        }
        Surface::EllipticCylinder { .. } => {
            return unsupported("an elliptic cylinder face, which no clearance reading takes yet");
        }
        Surface::Torus { .. } => {
            let rect = chart().and_then(|w| w.u.zip(w.v));
            let (u, v) = rect.map_or((full_turn(), full_turn()), |(u, v)| {
                (within_turn(u.turn), within_turn(v))
            });
            superset(u, v)
        }
        Surface::Spindle { sheet, .. } => {
            let sheet = sheet_latitude(sheet.major_radius(), sheet.minor_radius());
            let v = chart()
                .and_then(|w| w.v)
                .map(TurnWindow::window)
                .and_then(|v| lifted_ends((v.lo, v.hi)))
                .filter(|&(lo, hi)| -core::f64::consts::PI < lo && hi < core::f64::consts::PI)
                .map_or(sheet, |(lo, hi)| (lo.max(sheet.0), hi.min(sheet.1)));
            superset(full_turn(), v)
        }
        Surface::Nurbs(net) => match knot_domain(net) {
            Err(carrier) => return unsupported(carrier),
            Ok(domain)
                if f.record().rings.is_empty()
                    && crate::pcurves::Lift::read(body, f.record().outer)
                        .is_ok_and(|rows| iso_bounded_domain(&rows, domain)) =>
            {
                (domain.0, domain.1, Region::Whole)
            }
            Ok(domain) => superset(domain.0, domain.1),
        },
        Surface::Approx(_) => unreachable!("an approximated face is read as its fit"),
    };
    if !(u.0.is_finite() && u.1.is_finite() && v.0.is_finite() && v.1.is_finite()) {
        return unsupported("a face whose carrier window is not a finite rectangle");
    }
    let (u, v) = if matches!(region, Region::Trimmed) {
        (
            turn_start(&charted, &boundary, Axis::U, u),
            turn_start(&charted, &boundary, Axis::V, v),
        )
    } else {
        (u, v)
    };
    // Read through a motion, the window's carrier is the stored one
    // mapped into the question's frame, then lifted; its rectangle is the
    // stored one's, a rigid motion keeping every chart parameter.
    let (surface, placed) = match at {
        None => (charted, None),
        Some(&motion) => {
            let moved = crate::transform::surface_at(&motion, stored)
                .ok()
                .and_then(|moved| carrier_lifted(&moved));
            let Some(moved) = moved else {
                return unsupported(
                    "a face whose carrier, read through its motion, does not certify",
                );
            };
            (
                moved,
                Some(ReadThrough {
                    motion,
                    own: charted,
                }),
            )
        }
    };
    // The gate reads the carrier the window admits, the placed one where
    // the side is read through a motion.
    if !refines(&surface, u, v) {
        return unsupported(
            "a face whose interval chart does not refine — on one axis of its window, \
             neither half narrows the enclosure at one halving",
        );
    }
    let singular = singular_lines(stored, &surface, (u, v));
    // A boundary read through a motion is still the stored one, beside a
    // moved carrier: its chart readings at the pair are the stored
    // plane's, so they do not carry (as a pose's do not).
    let mut boundary = boundary;
    if placed.is_some() {
        for rim in &mut boundary.edges {
            rim.pair_chart = Default::default();
        }
    }
    Ok(Window {
        face,
        record: f.record().surface,
        cap,
        region,
        surface: surface.with_rect_memo(),
        placed,
        u,
        v,
        singular,
        body,
        boundary,
        named,
        allowance,
        poses: injective::FacePoses::default(),
    })
}

/// A chart line that a carrier sends to one point ([`singular_lines`]): the
/// axis square to it, and its enclosed coordinate there.
type SingularLine = (Axis, (f64, f64));

/// **A carrier's singular set as chart lines**, each enclosed: every
/// point [`geom_brep::chart_singularity::singular_points`] places on the
/// carrier, as the iso of the window `(u, v)` it is the whole of. A
/// sphere's pole and a cone's or spindle sheet's apex are a `v` iso; a
/// spline net's collapsed side is its side of the knot domain, which is
/// the window's. `chart` is the carrier as the window reads it, which a
/// sheet apex's latitude is read off.
///
/// The analytic points' latitudes are also spelled by
/// [`crate::chart::Chart::poles`], at `f64` and with no spline side; this
/// reading needs them enclosed, and the sides, so it does not read them
/// from there
/// (`work/embedwalk/a-charts-singular-latitudes-are-spelled-twice-in-topo.md`).
/// A pole's enclosure is the widened latitude's end ([`full_latitude`]).
fn singular_lines<T: Real>(
    stored: &Surface<T>,
    chart: &Surface<Interval>,
    (u, v): ParamRect,
) -> Vec<SingularLine> {
    use core::f64::consts::FRAC_PI_2;
    use geom_brep::chart_singularity::Singularity;
    use geom_brep::ssi::ChartEnd;
    let (south, north) = full_latitude();
    let sheet_apex = || match chart {
        Surface::Spindle { sheet, .. } => {
            let at = geom::sheet_apex(sheet.major_radius(), sheet.minor_radius()).v;
            (certified_lo(at), certified_hi(at))
        }
        _ => unreachable!("singular_lines: only a spindle sheet has sheet apexes"),
    };
    geom_brep::chart_singularity::singular_points(stored)
        .into_iter()
        .map(|(which, _)| match which {
            Singularity::North => (Axis::V, (FRAC_PI_2, north)),
            Singularity::South => (Axis::V, (south, -FRAC_PI_2)),
            Singularity::Apex => (Axis::V, (0.0, 0.0)),
            Singularity::SheetApexUp => (Axis::V, sheet_apex()),
            Singularity::SheetApexDown => {
                let (lo, hi) = sheet_apex();
                (Axis::V, (-hi, -lo))
            }
            Singularity::Side(side) => {
                let (axis, (lo, hi)) = match side.fixed {
                    ChartAxis::U => (Axis::U, u),
                    ChartAxis::V => (Axis::V, v),
                };
                let at = if side.end == ChartEnd::Low { lo } else { hi };
                (axis, (at, at))
            }
        })
        .collect()
}

/// **Whether a face's boundary winds nowhere**: the elements of all its
/// joints, over every loop together, compose to the identity. A
/// missing joint, or an outer loop with no edges, reads as
/// winding; every hop of the walk is a link
/// ([`crate::live::FaceView::boundary_by_loop`]).
///
/// On a cone a joint on the apex stores the face's turn there
/// ([`crate::joint`]), so the composed `u` of the whole boundary is its
/// winding about the axis, a loop through the apex included. What a total of zero tells
/// [`window_of`] is argued there.
fn winds_nowhere<T: Decide>(body: &Body<T>, f: FaceView<'_, T>) -> bool {
    let mut elements = Vec::new();
    for (_, members, role) in f.boundary_by_loop() {
        for member in members {
            let Some(he) = member.half_edge() else {
                if role.is_outer() {
                    return false;
                }
                continue;
            };
            let Some(e) = body.joint(he) else {
                return false;
            };
            elements.push(e);
        }
    }
    crate::joint::Winding::of(elements).is_zero()
}

/// The bracket read every value of a face is read through, and the one
/// door that makes it ([`certified_lift`]): its field is private here, so
/// a reader taking a [`Lift`] cannot be handed one that asks nothing.
mod lift {
    use geom_core::CertifiedBounds;
    use geom_core::interval::Interval;
    use geom_core::scalar_map::Reads;

    /// The lanes' bracket read ([`geom_core::CertifiedEnclosure::bracket_read`])
    /// whose uncertified reads [`certified_lift`] records.
    pub(super) struct Lift<'a, T>(&'a core::cell::Cell<bool>, core::marker::PhantomData<fn(T)>);

    impl<T> Clone for Lift<'_, T> {
        fn clone(&self) -> Self {
            *self
        }
    }

    impl<T> Copy for Lift<'_, T> {}

    impl<T: CertifiedBounds> Lift<'_, T> {
        /// `x`'s bracket ([`Reads::read_brackets_noting`] of a scalar).
        pub(super) fn of(self, x: T) -> Interval {
            x.read_brackets_noting(self.0)
        }

        /// Every bracket `x` holds, in one walk
        /// ([`Reads::read_brackets_noting`]).
        pub(super) fn brackets<X: Reads<T>>(self, x: &X) -> X::At<Interval> {
            x.read_brackets_noting(self.0)
        }
    }

    /// **`lift` with every scalar it reads read as its bracket**, `None`
    /// when any bracket does not certify: at `T = Interval` a refused
    /// value is read with its ordinary endpoints, and the engine reads
    /// endpoints.
    pub(super) fn certified_lift<T: CertifiedBounds, X>(
        lift: impl FnOnce(Lift<'_, T>) -> X,
    ) -> Option<X> {
        let refused = core::cell::Cell::new(false);
        let lifted = lift(Lift(&refused, core::marker::PhantomData));
        (!refused.get()).then_some(lifted)
    }
}

/// **A face's carrier as the engine reads it, lifted**: a spline chart
/// as the NURBS surface it is, every other carrier as stored. An
/// approximated face's chart is its fit ([`Surface::spline_chart`]),
/// which is its geometry (OFFSET-DESIGN O2); the certified distance
/// bounds the fit from the surface it stands in for, a claim tier 3
/// re-derives, and says nothing about where the boundary is. That the
/// boundary lies on the fit is the face's own: tier 3 certifies each
/// edge against its chart image on the fit, and the window is the fit's
/// knot domain ([`knot_domain`]), which holds every point of a face on
/// it. `None` where a crossing does not certify ([`certified_lift`]).
fn carrier_lifted<T: CertifiedBounds>(stored: &Surface<T>) -> Option<Surface<Interval>> {
    geom::surfaces::screw::screw_took_general_route(
        stored,
        "a face as the distance and crossing searches read it",
    );
    certified_lift(|lift| match stored.spline_chart() {
        Some(net) => Surface::Nurbs(std::sync::Arc::new(lift.brackets(net))),
        None => lift.brackets(stored),
    })
}

/// A rectangle of carrier parameters, `(u, v)` ranges.
type ParamRect = ((f64, f64), (f64, f64));

/// The value of an enclosure that is one finite point, certified:
/// exact structure, such as a knot or a held iso coordinate.
fn exact(x: Interval) -> Option<f64> {
    x.ends()?.point().filter(|x| x.is_finite())
}

/// **A NURBS chart's knot domain** `[u0, u1] × [v0, v1]`: every point
/// of a face on the chart is the image of a point of it, so it is a
/// superset of the face's region whatever the face's boundary. Its
/// bounds must be exact structure, as the window's rectangle is read in
/// `f64`.
fn knot_domain(net: &NurbsSurface<Interval>) -> Result<ParamRect, &'static str> {
    let domain = |(lo, hi): (Interval, Interval)| Some((exact(lo)?, exact(hi)?));
    match (
        domain(net.knot_values_u().domain()),
        domain(net.knot_values_v().domain()),
    ) {
        (Some(u), Some(v)) => Ok((u, v)),
        _ => Err("a free-form face whose knot domain is not exact structure"),
    }
}

/// **Whether a NURBS face is its whole patch**: its boundary IS the
/// knot domain's ([`knot_domain`]) boundary, traversed once. Such a
/// face's window is [`Region::Whole`]; any other face on the chart is a
/// region of the domain, read as [`Region::Trimmed`].
///
/// The test reads the face's outer loop through its lift
/// ([`crate::pcurves::Lift::read`], by the caller, which asks too that the
/// face has no ring): each half-edge's stored chart image, moved by the
/// joint elements summed along the loop, so the two halves of a seam sit
/// on the two columns they bound. It holds when
///
/// - every image is an iso by VARIANT
///   ([`Pcurve::IsoLine`], [`Pcurve::IsoArc`]): a straight segment of
///   the chart, a shape no scalar test has to decide;
/// - each image holds one chart coordinate at a bound of the domain at
///   both of its ends, so the whole segment lies on that side. The held
///   coordinate is exact structure by the variant (its velocity is an
///   exact zero); the moving one is the lift's joint there
///   ([`crate::pcurves::Lift::joint_point`]): the meet, the neighbouring
///   line's held value, at a corner, and the leaving image's entry at a
///   cut;
/// - the loop closes in the chart, and each image runs from its joint to
///   the next one's, every joint read once, so the images chain into one
///   closed curve on the domain's boundary. That an image's own end
///   reaches its joint is not read here, and a row whose map stops short
///   of its column still reads as the whole patch. That rests on the
///   joint concession (`injective`'s module docs): the body's
///   certificates bind the image's end and the vertex within `4ε`;
/// - that curve winds once. Its shoelace is the winding times the
///   domain's area, so the interval quotient of the two encloses an
///   integer, and it holds only where that enclosure isolates `±1`. The
///   compare identifies an integer under interval bounds; it decides
///   nothing against a band.
///
/// A closed curve on a rectangle's boundary that winds once passes
/// every point of that boundary, so the loop is the whole boundary and
/// the face is the whole patch.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs); no bracket of T is branched on
fn iso_bounded_domain<T: Decide + CertifiedBounds>(
    rows: &crate::pcurves::Lift<T>,
    (u, v): ParamRect,
) -> bool {
    if !rows.closes_in_chart() {
        return false;
    }
    let n = rows.rows().len();
    let on_side = |(x, y): (Interval, Interval)| {
        let (x, y) = (exact(x), exact(y));
        [
            x == Some(u.0),
            x == Some(u.1),
            y == Some(v.0),
            y == Some(v.1),
        ]
    };
    let mut path: Vec<[(Interval, Interval); 2]> = Vec::with_capacity(rows.rows().len());
    let point = |p: Point2<T>| (Interval::from_certified(p.x), Interval::from_certified(p.y));
    for (i, row) in rows.iter().enumerate() {
        if !matches!(
            row.image.placed(),
            Some(Pcurve::IsoLine { .. } | Pcurve::IsoArc { .. })
        ) {
            return false;
        }
        // The lift's joints, in chain order, each read once: a row/column
        // corner is the meet of the two held values, which are the
        // domain's bounds exactly where the face is the whole patch, and a
        // cut between two images on one line is the leaving image's
        // entry. A row runs from its joint to the next row's.
        let (a, b) = (
            point(rows.joint_point(i)),
            point(rows.joint_point((i + 1) % n)),
        );
        let (sa, sb) = (on_side(a), on_side(b));
        if !(0..4).any(|side| sa[side] && sb[side]) {
            return false;
        }
        path.push([a, b]);
    }
    if path.is_empty() {
        return false;
    }
    let at = |x: f64| Interval::from_bounds(x, x);
    let shoelace = path
        .iter()
        .map(|&[(xa, ya), (xb, yb)]| xa * yb - xb * ya)
        .fold(at(0.0), |acc, term| acc + term);
    let area = (at(u.1) - at(u.0)) * (at(v.1) - at(v.0));
    let winding = shoelace * at(0.5) / area;
    let isolates = |k: f64| {
        winding
            .ends()
            .is_some_and(|w| w.lo() > k - 0.5 && w.hi() < k + 0.5)
    };
    isolates(1.0) || isolates(-1.0)
}

/// Whether halving the window on either axis actually narrows the
/// carrier's enclosure — the door that turns a chart the subdivision
/// could not refine into a typed refusal rather than a budget burn.
///
/// BOTH axes must refine: a chart that refines on `u` alone gives a
/// subdivision that can only ever narrow one direction, which for a
/// two-dimensional window is not convergence. An axis refines when
/// EITHER of its halves [`narrows`] the whole window's box. One half
/// alone says nothing: every extreme of a wall can be attained in its
/// lower half, which then spans the whole box while the upper half
/// narrows. Inclusion isotony (an analytic carrier's interval
/// evaluation shrinks under sub-boxes; a spline chart's
/// [`Surface::rect_enclosure`] hulls a restricted net lying in its
/// parent's hull, up to the restriction's rounding) holds each half
/// inside the whole, so an axis neither of whose halves narrows is one
/// the subdivision gives no evidence of narrowing.
///
/// This is an admission rule, not a certificate: a chart admitted that
/// the subdivision then cannot decide costs depth or budget, which the
/// sweep refuses typed.
fn refines(surface: &Surface<Interval>, u: (f64, f64), v: (f64, f64)) -> bool {
    let boxed = |u, v| cell_box(&enclosure(surface, u, v));
    let whole = boxed(u, v);
    let (mu, mv) = (geom::mid_param(u.0, u.1), geom::mid_param(v.0, v.1));
    let axis = |lower: Aabb, upper: Aabb| narrows(&whole, &lower) || narrows(&whole, &upper);
    axis(boxed((u.0, mu), v), boxed((mu, u.1), v)) && axis(boxed(u, (v.0, mv)), boxed(u, (mv, v.1)))
}

/// Whether `half` moves a bound of `whole` inward. A box with a bound
/// that is not finite (poison, where the enclosure did not evaluate)
/// certifies nothing, so it gives no evidence of narrowing, on either
/// side of the comparison.
fn narrows(whole: &Aabb, half: &Aabb) -> bool {
    let finite = |b: &Aabb| {
        [b.min_x, b.min_y, b.min_z, b.max_x, b.max_y, b.max_z]
            .iter()
            .all(|x| x.is_finite())
    };
    finite(whole)
        && finite(half)
        && (half.max_x < whole.max_x
            || half.max_y < whole.max_y
            || half.max_z < whole.max_z
            || half.min_x > whole.min_x
            || half.min_y > whole.min_y
            || half.min_z > whole.min_z)
}

/// **A face's chart extent as stored and as the question reads it** at
/// `band` ([`injective::Boundary::chart_extent`]), `[u, v]` each: apart where
/// a row that ends past its neighbour's line is read up to it. `None` where
/// the face has no extent, or it or its carrier does not lift.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn chart_extents(
    body: &Body<f64>,
    face: FaceKey,
    band: Band,
) -> Option<[[(f64, f64); 2]; 2]> {
    let stored = body.face(face)?.surface().ok()?;
    let (_, boundary, _) = boundary_of(body, face, &PointTies::of(body))?;
    let surface = certified_lift(|lift: Lift<'_, f64>| lift.brackets(stored))?;
    Some([boundary.extent?, boundary.chart_extent(&surface, band)?])
}

/// **Whether each pose of a sphere face holds `point` in its extent**
/// ([`injective::posed_extents_holding`]), the face read as the
/// certificate reads it. `None` where the face or its carrier does not
/// lift.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn posed_extents_holding(
    body: &Body<f64>,
    face: FaceKey,
    point: [f64; 3],
    band: Band,
) -> Option<Vec<Option<bool>>> {
    let stored = body.face(face)?.surface().ok()?;
    // A pose's extent reads no shared cell: a vertex's name enters it only
    // through an edge's closure (`ends[0] == ends[1]`), which a class
    // changes only for an edge whose two ends are distinct vertices on one
    // point key, a closed edge no door builds that way. So the face is
    // lifted with each vertex its own class, and no body-wide pass is paid
    // per point.
    let (_, boundary, _) = boundary_of(body, face, &PointTies::default())?;
    let surface = certified_lift(|lift: Lift<'_, f64>| lift.brackets(stored))?;
    let p = point.map(|x| Interval::from_bounds(x, x));
    Some(injective::posed_extents_holding(
        &surface,
        &boundary,
        Point3::new(p[0], p[1], p[2]),
        band,
    ))
}

/// Each class name a face's boundary holds, and the face's own vertices
/// and edges behind it ([`Window::named`]).
#[derive(Clone, Debug, Default)]
pub(crate) struct Named {
    pub(crate) vertices: BTreeMap<VertexKey, BTreeSet<VertexKey>>,
    pub(crate) edges: BTreeMap<EdgeKey, BTreeSet<EdgeKey>>,
    /// The face's slits by name ([`PointTies::slits`]): rims of no loop.
    pub(crate) slits: BTreeSet<EdgeKey>,
    /// The face's own edge behind each side of a name: the one whose loop
    /// runs it that way.
    pub(crate) sides: injective::Sides,
    /// The names of the face's vertices some tie reads as one with another
    /// point ([`PointTies::is_shared`]).
    pub(crate) tied: BTreeSet<VertexKey>,
    /// The name of each edge's end at a vertex of the face that the question
    /// reads under another key than the body's: an edge tied along its whole
    /// length under its class, and one a tie cuts under its end piece. Tier 3
    /// keeps its facts of the ends by the body's edges.
    pub(crate) ends: injective::EndNames,
    /// The ties the face's tangent meetings bring
    /// ([`PointTies::tangencies`]), and its vertices tied inside an edge
    /// ([`PointTies::feet`]).
    pub(crate) ties: injective::RecordedTies,
}

impl Named {
    /// The face's own cells behind the name `k`: `k` itself where the name
    /// is the cell's own.
    fn behind<K: Ord + Copy>(names: &BTreeMap<K, BTreeSet<K>>, k: K) -> BTreeSet<K> {
        names.get(&k).cloned().unwrap_or_else(|| [k].into())
    }

    /// How many ties the face's record ties bring it, for the rows.
    #[cfg(test)]
    pub(crate) fn brought(&self) -> usize {
        self.ties.values().map(Vec::len).sum()
    }

    /// The face's own edge behind a side of a name, for the rows.
    #[cfg(test)]
    pub(crate) fn behind_side(&self, side: (EdgeKey, bool)) -> Option<EdgeKey> {
        self.sides.get(&side).copied()
    }
}

/// **A solid's ties, each named as one cell** (`[topology.tiers]`, the
/// finished body): each vertex that shares its point key with another
/// vertex of its solid, or that a confirmed record ties to one, mapped to
/// the least of its class; and each edge a confirmed record ties end to
/// end to another, mapped to the lesser with whether it runs the other
/// way. The injectivity question reads a tie as it reads a shared vertex
/// or edge, so a face's lifted boundary names each cell by its class
/// ([`boundary_of`]). The classes are the body's own and its records':
/// no tie is inferred from where two cells lie.
///
/// **A vertex a record ties inside a face** is one shared vertex with the
/// point it rests on, a puncture of the face: the face's lifted boundary
/// holds the point as a vertex under the vertex's class name, with no rim
/// ([`Self::punctures`], [`boundary_of`]).
///
/// **A vertex a record ties inside a line edge** is one shared vertex
/// with the point it rests on: each face of the edge reads its rim cut
/// there into pieces ([`Self::cuts`], [`boundary_of`]), the cut named by
/// the vertex's class. The body is not divided: the cut is the
/// question's reading alone.
///
/// **Two edges a record ties at one point inside both**, the door's
/// decision cited, are one shared vertex there though no vertex is: each
/// face of either edge reads its rim cut at the edge's own parameter of
/// the point, both cuts under the meeting's name
/// ([`TiePoint::key`]). Where the two are tangent there,
/// each face also takes how they part each way along the tangent, a tie
/// between the two pieces that leave the point that way
/// ([`Self::tangencies`]).
#[derive(Clone, Debug)]
pub(crate) struct PointTies<T: Real> {
    vertices: BTreeMap<VertexKey, VertexKey>,
    edges: BTreeMap<EdgeKey, (EdgeKey, bool)>,
    /// Each line edge a record ties a vertex inside, with those vertices.
    resting: BTreeMap<EdgeKey, Vec<VertexKey>>,
    /// Each face a record ties a vertex inside, with those vertices.
    punctures: BTreeMap<FaceKey, Vec<VertexKey>>,
    /// Each pair of line edges a record ties along part of one line, with
    /// the two vertices that end their shared span.
    spans: Vec<crate::rest_facts::SpanTie>,
    /// Each line edge a record ties along part of a planar face's
    /// interior, with the face and the two points that end the overlap.
    slits: Vec<crate::rest_facts::SlitTie>,
    /// Each line edge a record ties at a point inside it to another, with
    /// each such meeting: its place among the record ties' meetings and
    /// the edge's parameter there.
    meetings: BTreeMap<EdgeKey, Vec<(usize, T)>>,
    /// Each meeting whose edges are tangent there, by its place among the
    /// record ties' meetings, with its two ties
    /// ([`crate::rest_facts::MeetingPart::Tangent`]).
    tangencies: Vec<(usize, [crate::TiedVertex<T>; 2])>,
    /// The ties at the vertices of `resting`, between a way along the edge
    /// from the vertex's foot and another side there
    /// ([`crate::tied_vertex::ties_at_feet`]).
    feet: Vec<crate::tied_vertex::FootTie<T>>,
}

/// **The classes of vertices the question reads as one**, each of two or
/// more: those of one solid on one point key, joined by the vertex pairs
/// `recorded`, and so by every chain of them. The one home of that rule: the
/// question's names ([`PointTies::of_tied`]) and the ties tier 3′ keeps
/// across vertices (`tied_vertex::ties_across`) both ask it.
pub(crate) fn vertex_classes<T: Real>(
    body: &Body<T>,
    recorded: &[[VertexKey; 2]],
) -> Vec<BTreeSet<VertexKey>> {
    let mut on: BTreeMap<(crate::SolidKey, crate::PointKey), Vec<VertexKey>> = BTreeMap::new();
    for (v, vertex) in body.vertices() {
        if let Some(s) = crate::census::census_entity_solid(body, EntityId::Vertex(v)) {
            on.entry((s, vertex.point)).or_default().push(v);
        }
    }
    let mut classes: Vec<BTreeSet<VertexKey>> = on
        .into_values()
        .filter(|vs| vs.len() > 1)
        .map(|vs| vs.into_iter().collect())
        .collect();
    for pair in recorded {
        let (meets, mut rest): (Vec<_>, Vec<_>) = classes
            .into_iter()
            .partition(|c| pair.iter().any(|v| c.contains(v)));
        let mut joined: BTreeSet<VertexKey> = pair.iter().copied().collect();
        joined.extend(meets.into_iter().flatten());
        rest.push(joined);
        classes = rest;
    }
    classes
}

impl<T: Real> Default for PointTies<T> {
    fn default() -> Self {
        Self {
            vertices: BTreeMap::new(),
            edges: BTreeMap::new(),
            resting: BTreeMap::new(),
            punctures: BTreeMap::new(),
            spans: Vec::new(),
            slits: Vec::new(),
            meetings: BTreeMap::new(),
            tangencies: Vec::new(),
            feet: Vec::new(),
        }
    }
}

impl<T: Real> PointTies<T> {
    /// The point-key classes alone: what a body with no verdict ties.
    pub(crate) fn of(body: &Body<T>) -> Self {
        Self::of_tied(body, &crate::rest_facts::RecordTies::default())
    }

    /// The point-key classes joined by the vertex ties `records` keeps,
    /// and its edge ties ([`crate::Tier3Facts`]'s record ties).
    pub(crate) fn of_tied(body: &Body<T>, records: &crate::rest_facts::RecordTies<T>) -> Self {
        let vertices = vertex_classes(body, &records.vertices)
            .into_iter()
            .filter_map(|c| Some((c.first().copied()?, c)))
            .flat_map(|(least, c)| c.into_iter().map(move |v| (v, least)))
            .collect();
        let edges = records
            .edges
            .iter()
            .filter_map(|class| Some((class.first()?.0, class)))
            .flat_map(|(least, class)| class.iter().map(move |&(e, o)| (e, (least, o))))
            .collect();
        let mut resting: BTreeMap<EdgeKey, Vec<VertexKey>> = BTreeMap::new();
        for &(v, e) in &records.on_edges {
            resting.entry(e).or_default().push(v);
        }
        let mut punctures: BTreeMap<FaceKey, Vec<VertexKey>> = BTreeMap::new();
        for &(v, f) in &records.on_faces {
            punctures.entry(f).or_default().push(v);
        }
        let mut meetings: BTreeMap<EdgeKey, Vec<_>> = BTreeMap::new();
        let mut tangencies = Vec::new();
        for (i, m) in records.meetings.iter().enumerate() {
            if let crate::rest_facts::MeetingPart::Tangent(ties) = m.part {
                tangencies.push((i, ties));
            }
            for (&e, &t) in m.edges.iter().zip(&m.params) {
                meetings.entry(e).or_default().push((i, t));
            }
        }
        Self {
            vertices,
            edges,
            resting,
            punctures,
            spans: records.spans.clone(),
            slits: records.slits.clone(),
            meetings,
            tangencies,
            feet: records.feet.clone(),
        }
    }

    /// The name `v`'s class is read by: `v` itself where it is alone on
    /// its point key and no record ties it.
    pub(crate) fn class(&self, v: VertexKey) -> VertexKey {
        self.vertices.get(&v).copied().unwrap_or(v)
    }

    /// Whether `v` is one of a class of more than one vertex.
    pub(crate) fn is_tied(&self, v: VertexKey) -> bool {
        self.vertices.contains_key(&v)
    }

    /// Whether any tie reads `v` as one with another point: one of a class
    /// ([`Self::is_tied`]), or tied inside an edge or a face, whose own
    /// faces hold the point it rests on under `v`'s name.
    pub(crate) fn is_shared(&self, v: VertexKey) -> bool {
        self.is_tied(v)
            || self.resting.values().any(|vs| vs.contains(&v))
            || self.punctures.values().any(|vs| vs.contains(&v))
    }

    /// The name `e`'s class is read by, and whether `e` runs the other
    /// way from the edge that name is: `e` itself where no record ties it.
    fn edge_class(&self, e: EdgeKey) -> (EdgeKey, bool) {
        self.edges.get(&e).copied().unwrap_or((e, false))
    }

    /// **Every edge a tie has the question read as pieces**, some twice: one a
    /// vertex rests inside, a meeting is inside, or a span or a slit holds. The
    /// one list of them.
    fn pieced(&self) -> impl Iterator<Item = EdgeKey> {
        (self.resting.keys())
            .chain(self.meetings.keys())
            .chain(self.spans.iter().flat_map(|s| s.edges.iter()))
            .chain(self.slits.iter().map(|s| &s.edge))
            .copied()
    }

    /// Whether `e` is one of [`Self::pieced`].
    fn is_pieced(&self, e: EdgeKey) -> bool {
        self.pieced().any(|p| p == e)
    }

    /// Whether the question reads `a` and `b` as one point: two vertices of one
    /// class, or one meeting.
    pub(crate) fn one_point(&self, a: TiePoint, b: TiePoint) -> bool {
        match (a, b) {
            (TiePoint::Vertex(v), TiePoint::Vertex(w)) => self.class(v) == self.class(w),
            _ => a == b,
        }
    }

    /// **Which ties cut `e`**: a vertex for each class a record ties inside it,
    /// the first of the class in the records' order, and each meeting inside
    /// it, with the edge's parameter there. The one home of the choice, for the
    /// question's cuts ([`Self::cuts`]) and for the sides tier 3′ reads between
    /// them ([`crate::tied_vertex::ties_at_feet`]).
    pub(crate) fn cut_points(&self, e: EdgeKey) -> Vec<(TiePoint, Option<T>)> {
        let mut cuts: Vec<(TiePoint, Option<T>)> = Vec::new();
        for &v in self.resting.get(&e).into_iter().flatten() {
            let v = TiePoint::Vertex(v);
            if !cuts.iter().any(|&(c, _)| self.one_point(c, v)) {
                cuts.push((v, None));
            }
        }
        let meetings = self.meetings.get(&e).into_iter().flatten();
        cuts.extend(meetings.map(|&(i, t)| (TiePoint::Meeting(i), Some(t))));
        cuts
    }

    /// Whether a vertex tie rests inside an edge of `face`, a meeting is
    /// inside one, or a span tie holds one: a rim the question reads as
    /// pieces.
    fn cuts_face(&self, body: &Body<T>, face: FaceKey) -> bool {
        self.pieced()
            .any(|e| crate::census::bounds_face(body, e, face))
    }

    /// **Where `e`'s rim is cut** ([`Cut`]), in the order of its
    /// parameter: one cut per class of the vertices a record ties inside
    /// it, each read on `carrier`, the edge's lifted line or circle, at
    /// the foot of its vertex's point (a line's projection, a circle's
    /// angle near the span's middle); and one per meeting inside it, at
    /// the edge's parameter tier 3′ read there, lifted by `scalar`, the
    /// cut at the carrier's point there. Empty where no record ties a
    /// vertex or a meeting inside `e`. `None` where a cut does not read:
    /// the carrier is neither a line nor a circle, a parameter is not
    /// certified strictly inside `span`, a meeting has no name, or two
    /// cuts of two classes are not certified apart.
    fn cuts(
        &self,
        body: &Body<T>,
        e: EdgeKey,
        carrier: &geom::Curve3<Interval>,
        span: (Interval, Interval),
        (point, scalar): (
            impl Fn(&Point3<T>) -> Point3<Interval>,
            impl Fn(T) -> Interval,
        ),
    ) -> Option<Vec<Cut>> {
        let cuts = self.cut_points(e);
        if cuts.is_empty() {
            return Some(Vec::new());
        }
        if !crate::census::cut_carrier(carrier) {
            return None;
        }
        // A refused end is `NaN`, which stands inside nothing.
        let inside = |t: Interval| {
            certified_hi(span.0) < certified_lo(t) && certified_hi(t) < certified_lo(span.1)
        };
        let middle = geom::mid_param(span.0, span.1);
        let read = |(tie, t): (TiePoint, Option<T>)| {
            let (t, name, at) = match (tie, t) {
                (TiePoint::Vertex(own), _) => {
                    let at = point(body.points.get(body.vertices.get(own)?.point)?);
                    (carrier.param_near(at, middle)?, self.class(own), at)
                }
                // A meeting's cut is where the edge's own carrier is at its
                // parameter: the parameter is the reading's, and an isometry of
                // the body leaves it alone.
                (TiePoint::Meeting(_), t) => {
                    let t = scalar(t?);
                    (t, tie.key(body)?, carrier.eval(t))
                }
            };
            inside(t).then_some(Cut {
                t,
                name,
                point: tie,
                at,
            })
        };
        let mut cuts = cuts.into_iter().map(read).collect::<Option<Vec<_>>>()?;
        cuts.sort_by(|a, b| certified_lo(a.t).total_cmp(&certified_lo(b.t)));
        cuts.windows(2)
            .all(|w| certified_hi(w[0].t) < certified_lo(w[1].t))
            .then_some(cuts)
    }
}

/// **A point inside an edge where the question cuts its rim**
/// ([`PointTies::cuts`]): its parameter on the edge's carrier (a tied
/// vertex's foot, or the edge's parameter of a meeting), the name it is
/// read by (the vertex's class, or the meeting's key), the tied point,
/// and where it is. The pieces' shared end, named `name`, stands for
/// `at`, as every vertex of a lifted boundary does: the parameter only
/// orders the cuts and spans the pieces.
#[derive(Clone, Copy, Debug)]
struct Cut {
    t: Interval,
    name: VertexKey,
    point: TiePoint,
    at: Point3<Interval>,
}

impl Cut {
    /// The vertex a record ties at the cut, where one is: a meeting has
    /// none, and tier 3 keeps its facts under the meeting's name.
    fn own(&self) -> Option<VertexKey> {
        match self.point {
            TiePoint::Vertex(v) => Some(v),
            TiePoint::Meeting(_) => None,
        }
    }
}

/// **The name of piece `k` of edge `e`'s cut rim**: a key on a slot past
/// `2³¹`, `e`'s slot times 64 plus `k` above it, so the two faces of `e`
/// name each piece alike and no other edge's piece shares it. `None`
/// where that slot could be one `body` holds, or `e`'s slot or `k` is too
/// large to name so.
fn piece_key<T: Real>(body: &Body<T>, e: EdgeKey, k: usize) -> Option<EdgeKey> {
    let slot = slotmap::Key::data(&e).as_ffi() & u64::from(u32::MAX);
    let k = u64::try_from(k).ok().filter(|&k| k < 64)?;
    crate::rest_facts::minted_past_the_arena(
        body.edges.capacity(),
        slot.checked_mul(64)?.checked_add(k)?,
    )
    .map(Into::into)
}

/// Piece `k` of an edge.
type PieceOf = (EdgeKey, usize);

/// Each piece's parent in its class, and whether it runs the other way
/// from it ([`Pieces::of`]).
type Parents = BTreeMap<PieceOf, (PieceOf, bool)>;

/// **An edge read as pieces** ([`boundary_of`]): a line, or a circle a
/// tie cuts (`census::ties::cuttable`), with its lifted carrier,
/// the parameters of its ends and cuts in order, their class names, and
/// the cuts.
#[derive(Clone, Debug)]
struct Lined {
    carrier: geom::Curve3<Interval>,
    bounds: Vec<Interval>,
    names: Vec<VertexKey>,
    cuts: Vec<Cut>,
}

/// **The pieces of the edges a face's pieced rims reach, and each piece's
/// class** ([`PointTies::spans`]): two edges a record ties along part of
/// one line share a span between two named ends, and each one's pieces
/// over it, from one end to the other, are one shared edge with the
/// other's, piece by piece. A class is named by its least piece, each
/// piece with whether it runs the other way from it.
struct Pieces {
    lined: BTreeMap<EdgeKey, Lined>,
    class: BTreeMap<(EdgeKey, usize), (EdgeKey, usize, bool)>,
}

impl Pieces {
    /// The pieces of `start`'s edges and of every edge a span reaches from
    /// them, read by `line_of`.
    ///
    /// `None` where an edge does not read, a span's ends are not both
    /// names of each edge, the two edges do not name the points between
    /// them alike, or a class holds pieces of two edges no span of their
    /// own ties: a tie is never inferred from two others. Two pieces
    /// paired run between the same two names, so a class's pieces are one
    /// segment, each piece's turn read off its own edge's order along it.
    fn of<T: Real>(
        ties: &PointTies<T>,
        start: &BTreeSet<EdgeKey>,
        line_of: impl Fn(EdgeKey) -> Option<Lined>,
    ) -> Option<Self> {
        let mut lined: BTreeMap<EdgeKey, Lined> = BTreeMap::new();
        let mut todo: Vec<EdgeKey> = start.iter().copied().collect();
        while let Some(e) = todo.pop() {
            if lined.contains_key(&e) {
                continue;
            }
            lined.insert(e, line_of(e)?);
            todo.extend(
                ties.spans
                    .iter()
                    .filter(|s| s.edges.contains(&e))
                    .flat_map(|s| s.edges),
            );
        }
        // Union by least node, with each node's turn against its root.
        let mut parent: Parents = BTreeMap::new();
        fn root(parent: &Parents, mut n: PieceOf) -> (PieceOf, bool) {
            let mut turned = false;
            while let Some(&(up, t)) = parent.get(&n) {
                turned ^= t;
                n = up;
            }
            (n, turned)
        }
        for span in &ties.spans {
            let [a, b] = span.edges;
            let (Some(la), Some(lb)) = (lined.get(&a), lined.get(&b)) else {
                continue;
            };
            // Each edge's pieces from the span's first end to its second,
            // with the names along them in that order, and whether that is
            // against the edge's own order.
            let over = |l: &Lined| -> Option<(Vec<usize>, Vec<VertexKey>, bool)> {
                let at = |v: VertexKey| l.names.iter().position(|&n| n == ties.class(v));
                let (x, y) = (at(span.ends[0])?, at(span.ends[1])?);
                Some(if x < y {
                    ((x..y).collect(), l.names[x..=y].to_vec(), false)
                } else {
                    (
                        (y..x).rev().collect(),
                        l.names[y..=x].iter().rev().copied().collect(),
                        true,
                    )
                })
            };
            let ((pa, na, ta), (pb, nb, tb)) = (over(la)?, over(lb)?);
            // Pieces are paired only where both edges name every point
            // between the span's ends alike: a cut one edge holds and the
            // other does not is a point no record names on the other.
            if na != nb || pa.is_empty() {
                return None;
            }
            for (&ka, &kb) in pa.iter().zip(&pb) {
                let (ra, ua) = root(&parent, (a, ka));
                let (rb, ub) = root(&parent, (b, kb));
                if ra != rb {
                    let (low, high) = if ra < rb { (ra, rb) } else { (rb, ra) };
                    parent.insert(high, (low, ua ^ ub ^ ta ^ tb));
                }
            }
        }
        let mut class = BTreeMap::new();
        let mut members: BTreeMap<(EdgeKey, usize), BTreeSet<EdgeKey>> = BTreeMap::new();
        for (&e, l) in &lined {
            for k in 0..l.names.len() - 1 {
                let ((least, at), turned) = root(&parent, (e, k));
                class.insert((e, k), (least, at, turned));
                members.entry((least, at)).or_default().insert(e);
            }
        }
        let recorded = |a: EdgeKey, b: EdgeKey| {
            ties.spans
                .iter()
                .any(|s| s.edges == [a, b] || s.edges == [b, a])
        };
        for edges in members.values() {
            let edges: Vec<_> = edges.iter().copied().collect();
            for (i, &a) in edges.iter().enumerate() {
                if edges[i + 1..].iter().any(|&b| !recorded(a, b)) {
                    return None;
                }
            }
        }
        Some(Self { lined, class })
    }

    /// **The piece of `e` that leaves the cut named `at`** along `e`'s
    /// parameter, or against it, by its class's name, with whether it leaves
    /// the cut at that name's start. `None` where `e` is not cut there.
    fn leaving<T: Real>(
        &self,
        body: &Body<T>,
        e: EdgeKey,
        at: VertexKey,
        along: bool,
    ) -> Option<(EdgeKey, bool)> {
        let names = &self.lined.get(&e)?.names;
        let k = names.iter().position(|&n| n == at)?;
        if k == 0 || k + 1 == names.len() {
            return None;
        }
        let (least, piece, turned) = self.class(e, if along { k } else { k - 1 });
        Some((piece_key(body, least, piece)?, along != turned))
    }

    /// **The piece of `e` at its start, or at its end**, as [`Self::leaving`]
    /// names one: the piece a side at that end's vertex is.
    fn leaving_end<T: Real>(
        &self,
        body: &Body<T>,
        e: EdgeKey,
        start: bool,
    ) -> Option<(EdgeKey, bool)> {
        let last = self.lined.get(&e)?.names.len().checked_sub(2)?;
        let (least, piece, turned) = self.class(e, if start { 0 } else { last });
        Some((piece_key(body, least, piece)?, start != turned))
    }

    /// The class of piece `k` of `e`: its least piece, and whether `e`'s
    /// piece runs the other way from it. A piece no span reaches is its
    /// own class.
    fn class(&self, e: EdgeKey, k: usize) -> (EdgeKey, usize, bool) {
        self.class.get(&(e, k)).copied().unwrap_or((e, k, false))
    }
}

/// **Whether two edges run over one parameter**: one carrier, every value
/// that states it the same, over one span. A point of either then has one
/// parameter on both, so a row over the one's is a row over the other's.
/// Two carriers of one curve stated otherwise (another seam, run back) are
/// not read here: `false`.
///
/// Asked of any two edges a record ties end to end, lines too: two lines
/// stored on one carrier over one span carry each other's row for the same
/// reason, and two stated otherwise carry none, as before arcs could be tied.
fn one_parameter<T: Decide>(body: &Body<T>, a: EdgeKey, b: EdgeKey) -> bool {
    let curve = |e: EdgeKey| body.edge(e)?.certified();
    let (Some(a), Some(b)) = (curve(a), curve(b)) else {
        return false;
    };
    let ((a0, a1), (b0, b1)) = (a.params(), b.params());
    a0.same_value(b0)
        && a1.same_value(b1)
        && a.carrier().same_content_by(b.carrier(), T::same_value)
}

/// The face's boundary region, and the boundary itself lifted.
///
/// The region is the hull of every boundary edge's region — its
/// lifted carrier's cover over its own span ([`crate::cover::arc_cover`],
/// so a curved edge's bulge is enclosed rather than chorded away, and a
/// spline edge's by its pieces' control nets) — together with the
/// boundary's vertex points, each lifted through
/// [`Interval::from_certified`]. `None` for a face that does not
/// resolve, one of whose edges carries no certified curve or no cover,
/// or one any of whose lifted values does not certify: an unclaimable
/// extent, never a silently smaller one. The walk past the face is
/// [`crate::live::FaceView::boundary_by_loop`]'s, every hop a link.
///
/// The lifted boundary carries each edge's carrier and span, its two
/// end vertices, and each of the face's half-edges on it with that
/// half-edge's chart image off the loop's lift
/// ([`crate::pcurves::Lift::read`]): its two ends, each the enclosure
/// of its joint ([`image_ends`]), and, where the image is a coordinate
/// line ([`iso_of`]), which coordinate it holds. A loop with no lift
/// carries no images, which leaves the face unpresented rather than
/// misread.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs); no bracket of T is branched on
pub(crate) fn boundary_of<T: Decide + CertifiedBounds>(
    body: &Body<T>,
    face: FaceKey,
    ties: &PointTies<T>,
) -> Option<(Cover<Interval>, Boundary, Named)> {
    certified_lift(|lift: Lift<'_, T>| {
        let f = body.face(face)?;
        let point = |p: &Point3<T>| p.map(|x| lift.of(x));
        let mut pts: Vec<Point3<Interval>> = Vec::new();
        let mut arcs: Vec<Cover<Interval>> = Vec::new();
        let mut out = Boundary {
            sense: f.sense(),
            ..Boundary::default()
        };
        let mut named = Named::default();
        let plane_frame = match f.surface() {
            Ok(Surface::Plane { frame }) => Some(*frame),
            _ => None,
        };
        let mut halves: BTreeMap<EdgeKey, Vec<HalfEdgeKey>> = BTreeMap::new();
        // Each half-edge's own edge, where `halves` keys it by its class.
        let mut own_edge: BTreeMap<HalfEdgeKey, EdgeKey> = BTreeMap::new();
        let mut images: BTreeMap<HalfEdgeKey, Image> = BTreeMap::new();
        // Each half-edge's chart image on its own edge's parameter, lifted:
        // what a cut rim's pieces read their chart ends off on a face that
        // is not a plane.
        let mut row_images: BTreeMap<HalfEdgeKey, Pcurve<Interval>> = BTreeMap::new();
        // Each half-edge's start vertex: the joint the chain enters it at.
        let mut starts: BTreeMap<HalfEdgeKey, Point3<Interval>> = BTreeMap::new();
        // Whether a half-edge of the edge `own` runs along its name.
        let runs_along = |he: HalfEdgeKey, own: EdgeKey| {
            let along = proven(&body.edges, own, EntityId::Edge).he_plus == he;
            along != ties.edge_class(own).1
        };
        // Each loop's half-edges in the walk's order, the outer loop's and
        // then each ring's that has edges.
        let mut outer: Vec<HalfEdgeKey> = Vec::new();
        let mut rings: Vec<Vec<HalfEdgeKey>> = Vec::new();
        // The face's chart: its periodic axes and how its corners are met.
        let chart = f.surface().ok().map(|surface| {
            let meet = if surface.spline_chart().is_some() {
                Meet::Not
            } else if T::WITNESS != geom_core::Witness::Inexact
                && injective::chart_has_no_singular_set(surface)
            {
                Meet::Enclosed
            } else {
                Meet::Recorded
            };
            let periodic = [Axis::U, Axis::V].map(|axis| injective::periodic(surface, axis));
            (periodic, meet)
        });
        let mut loops = chart.map(|_| [(f64::INFINITY, f64::NEG_INFINITY); 2]);
        // A span and a slit are read on a plane alone; a puncture, on a
        // plane or a cylinder (`census::puncturable`, tier 3′'s own); a cut,
        // on a plane or on a cylinder where the cut rim is one of its
        // coordinate lines (`census::cut_on_its_face`, tier 3′'s own).
        let plane = crate::census::planar(body, face);
        // Each edge of the face a tie cuts ([`PointTies::cuts`]) or ties
        // along a span ([`PointTies::spans`]), read as pieces, each piece
        // named by its class ([`Pieces`]). On a plane each piece is read
        // off its carrier and span alone, as a plane reads a whole rim; on
        // a cylinder, by the rim's row over the piece's span (below).
        let on_face = |ek: EdgeKey| crate::census::bounds_face(body, ek, face);
        let pieced: BTreeSet<EdgeKey> = ties.pieced().filter(|&ek| on_face(ek)).collect();
        let spanned_or_slit = |ek: EdgeKey| {
            ties.spans.iter().any(|s| s.edges.contains(&ek))
                || ties.slits.iter().any(|s| s.edge == ek)
        };
        let cut_here = |ek: EdgeKey| {
            body.edges.get(ek).is_some_and(|e| {
                [e.he_plus, e.he_minus]
                    .into_iter()
                    .filter(|&he| body.face_of_half_edge(he) == Some(face))
                    .all(|he| crate::census::cut_on_its_face(body, he))
            })
        };
        if !plane
            && pieced
                .iter()
                .any(|&ek| spanned_or_slit(ek) || !cut_here(ek))
        {
            return None;
        }
        let line_of = |ek: EdgeKey| -> Option<Lined> {
            let curve = body.proven_edge(ek).certified()?;
            let (t0, t1) = curve.params();
            let carrier = lift.brackets(curve.carrier());
            let span = (lift.of(t0), lift.of(t1));
            let cuts = ties.cuts(body, ek, &carrier, span, (point, |x| lift.of(x)))?;
            let ends = <[_; 2]>::from(crate::query::edge_ends(body, ek)).map(|v| ties.class(v));
            Some(Lined {
                bounds: std::iter::once(span.0)
                    .chain(cuts.iter().map(|c| c.t))
                    .chain(std::iter::once(span.1))
                    .collect(),
                names: std::iter::once(ends[0])
                    .chain(cuts.iter().map(|c| c.name))
                    .chain(std::iter::once(ends[1]))
                    .collect(),
                carrier: carrier.with_span_memo(),
                cuts,
            })
        };
        let slits: Vec<_> = ties.slits.iter().filter(|s| s.face == face).collect();
        if !slits.is_empty() && !plane {
            return None;
        }
        let mut start = pieced.clone();
        start.extend(slits.iter().map(|s| s.edge));
        // A tangent meeting inside an edge of the face names a piece of the
        // other edge, which may bound no face here.
        let tangencies: Vec<_> = ties
            .tangencies
            .iter()
            .filter(|(_, [tie, _])| tie.edges().iter().any(|e| pieced.contains(e)))
            .collect();
        start.extend(tangencies.iter().flat_map(|(_, [tie, _])| tie.edges()));
        // So does a tie at a vertex's foot inside an edge. One between two
        // edges of this face is left out, as one across two vertices is
        // ([`crate::rest_facts::FaceFacts::ties`]): it parts the face from
        // nothing. The body's edges are compared and not their classes, so a
        // tie with another face's edge on this one's line stays. A slit's edge
        // bounds this face on no loop, so its ties with other faces' edges at
        // its ends are dropped: a tie missed only refuses.
        let feet: Vec<_> = ties
            .feet
            .iter()
            .filter(|foot| {
                let [a, b] = foot.tie.edges().map(&on_face);
                a != b
            })
            .collect();
        start.extend(
            feet.iter()
                .flat_map(|foot| foot.tie.edges())
                .filter(|&e| ties.is_pieced(e)),
        );
        // And a tie tier 3 keeps at a vertex of the face names the end of an
        // edge read under another name, its class's or an end piece's.
        let at_face: BTreeSet<VertexKey> = f
            .boundary_by_loop()
            .flat_map(|(_, members, _)| members.into_iter().map(|m| m.vertex()))
            .chain(
                (pieced.iter())
                    .filter_map(|e| ties.resting.get(e))
                    .chain(ties.punctures.get(&face))
                    .flatten()
                    .copied(),
            )
            .map(|v| ties.class(v))
            .collect();
        let renamed: BTreeSet<(EdgeKey, bool)> = ties
            .pieced()
            .chain(ties.edges.keys().copied())
            .flat_map(|e| {
                let [first, last] = <[_; 2]>::from(crate::query::edge_ends(body, e));
                [(e, true, first), (e, false, last)]
            })
            .filter(|&(_, _, v)| at_face.contains(&ties.class(v)))
            .map(|(e, start, _)| (e, start))
            .collect();
        start.extend(
            renamed
                .iter()
                .map(|&(e, _)| e)
                .filter(|&e| ties.is_pieced(e)),
        );
        let pieces = Pieces::of(ties, &start, line_of)?;
        for &&(i, ref each) in &tangencies {
            let name = TiePoint::Meeting(i).key(body)?;
            let read = each
                .iter()
                .map(|tie| {
                    let ([a, b], [x, y]) = (tie.edges(), tie.from_start());
                    let sides = [
                        pieces.leaving(body, a, name, x)?,
                        pieces.leaving(body, b, name, y)?,
                    ];
                    Some(injective::Tie::crossed(tie, sides))
                })
                .collect::<Option<Vec<_>>>()?;
            named.ties.insert(name, read);
        }
        // The end of `e` that leaves its start or not, by the name the question
        // reads it under.
        let end_name = |e: EdgeKey, along: bool| {
            if ties.is_pieced(e) {
                pieces.leaving_end(body, e, along)
            } else {
                let (class, turned) = ties.edge_class(e);
                Some((class, along != turned))
            }
        };
        for (e, along) in renamed {
            named.ends.insert((e, along), end_name(e, along)?);
        }
        for foot in feet {
            let name = ties.class(foot.at);
            let ([a, b], [x, y]) = (foot.tie.edges(), foot.tie.from_start());
            let side = |e: EdgeKey, along: bool, inside: bool| {
                if inside {
                    pieces.leaving(body, e, name, along)
                } else {
                    end_name(e, along)
                }
            };
            let sides = [side(a, x, foot.inside[0])?, side(b, y, foot.inside[1])?];
            let read = injective::Tie::crossed(&foot.tie, sides);
            named.ties.entry(name).or_default().push(read);
        }
        if ties.punctures.contains_key(&face) && !crate::census::puncturable(body, face) {
            return None;
        }
        for (lk, members, role) in f.boundary_by_loop() {
            let mut cycle = false;
            let mut walk = Vec::new();
            for member in &members {
                let p = point(&body.member_point(member));
                let own = member.vertex();
                let class = ties.class(own);
                if ties.is_tied(own) {
                    named.vertices.entry(class).or_default().insert(own);
                }
                if ties.is_shared(own) {
                    named.tied.insert(class);
                }
                out.vertices.insert(class, p);
                pts.push(p);
                if let BoundaryMember::Edge { edge, he, .. } = *member {
                    starts.insert(he, p);
                    let ek = edge.key();
                    let (class, _) = ties.edge_class(ek);
                    if class != ek || ties.edges.contains_key(&ek) {
                        named.edges.entry(class).or_default().insert(ek);
                    }
                    own_edge.insert(he, ek);
                    halves.entry(class).or_default().push(he);
                    cycle = true;
                    walk.push(he);
                }
            }
            if role.is_outer() {
                outer = walk;
            } else if cycle {
                rings.push(walk);
            }
            let rows = if cycle {
                crate::pcurves::Lift::read(body, lk).ok()
            } else {
                None
            };
            if cycle && rows.is_none() {
                loops = None;
            }
            if let Some(rows) = rows {
                let lifted = lifted_rows(
                    &rows,
                    lift,
                    |he| starts.get(&he).copied(),
                    |p: &LiftedImage<T>, t| {
                        let q = p.eval(t);
                        [lift.of(q.x), lift.of(q.y)]
                    },
                );
                let hull = chart.and_then(|(_, meet)| extent_of(meet, lifted.iter().copied()));
                // Read on an axis with no period, on a chart with no
                // singular set, only (`face_extent`), where a met corner
                // is one chart point: so the met hull is read.
                loops = loops.zip(hull.as_ref()).map(|(all, h)| {
                    [0, 1].map(|k| (all[k].0.min(h.met[k].0), all[k].1.max(h.met[k].1)))
                });
                let ends = image_ends(&rows, |x| lift.of(x));
                if role.is_outer() {
                    let (_, meet) = chart?;
                    let hull = hulls_of(
                        meet,
                        lifted.iter().copied(),
                        |(i, end), (axis, line), vertex| {
                            let row = rows.iter().nth(i)?;
                            // The row runs on its own edge's parameter, which the
                            // edge that names its class need not share
                            // ([`one_parameter`]): so its own edge's carrier.
                            let own = *own_edge.get(&row.half_edge)?;
                            let curve = body.proven_edge(own).certified()?;
                            let (t0, t1) = row.params();
                            let (image, span) =
                                row_at_interval(&row.image, (lift.of(t0), lift.of(t1)), lift)?;
                            let (entry, exit) = row.entry_exit();
                            let t = lift.of(if end == 0 { entry } else { exit }).ends()?;
                            past_line(
                                &image,
                                &lift.brackets(curve.carrier()),
                                (span, t.hi() >= span.1),
                                (axis, line),
                                vertex,
                            )
                        },
                    );
                    out.extent = hull.as_ref().map(|h| h.met);
                    out.unmet = hull.as_ref().map(|h| injective::Hulls {
                        own: h.unmet,
                        trimmed: h.trimmed.clone(),
                    });
                    out.corners = hull.map(|h| h.corners).unwrap_or_default();
                    out.closes = rows.closes_in_chart();
                }
                for (row, image) in rows.iter().zip(ends) {
                    let (t0, t1) = row.params();
                    // Read where a rim is cut, on a cylinder alone. A fit
                    // read beside its deck element is a spline chart's, so
                    // no cut asks for it, and one that did would refuse.
                    if let Some(p) = row.image.placed().and_then(|p| bracketed(p, lift)) {
                        row_images.insert(row.half_edge, p);
                    }
                    images.insert(
                        row.half_edge,
                        (
                            image,
                            row.image.placed().and_then(|p| iso_of(p, lift)),
                            row_at_interval(&row.image, (lift.of(t0), lift.of(t1)), lift),
                        ),
                    );
                }
            }
        }
        if let (Some(hull), Some((periodic, _))) = (loops, chart) {
            out.loops = [0, 1].map(|k| Some(hull[k]).filter(|(lo, hi)| !periodic[k] && lo <= hi));
        }
        let edge_of: BTreeMap<HalfEdgeKey, EdgeKey> = halves
            .iter()
            .flat_map(|(&ek, hes)| hes.iter().map(move |&he| (he, ek)))
            .collect();
        // Each pieced edge's pieces in the order of its carrier, by name, and
        // whether the name's piece runs against it.
        let mut piece_names: BTreeMap<EdgeKey, Vec<(EdgeKey, bool)>> = BTreeMap::new();
        // The pieces of the face's pieced rims, by name: a face holding two
        // edges tied along a span holds one piece with the uses of both.
        let mut out_pieces: BTreeMap<EdgeKey, Rim> = BTreeMap::new();
        for (ek, hes) in halves {
            let e = body.proven_edge(ek);
            let curve = e.certified()?;
            let (t0, t1) = curve.params();
            let span = (lift.of(t0), lift.of(t1));
            let arc =
                geom_brep::RunEdge::new(lift.brackets(curve.carrier()).with_span_memo(), span);
            // cover-reader: refuses — each edge's cover over its span is a piece of the face's boundary region, whose supports along the chart's directions its carrier window is read off: a bigger cover widens the window, still a superset of the face, so it never grants a pair; but a window even an ulp wider moves every halving off the points it lands on and can turn a holding body into a refusal (a cell a rounding off a curved edge, measured on the tour's budfillet), and an unbounded one refuses as not a finite rectangle; a smaller one leaves part of the face outside its window
            arcs.push(crate::cover::run_edge_cover(&arc)?.clone());
            let ends = <[_; 2]>::from(crate::query::edge_ends(body, ek)).map(|v| ties.class(v));
            // Asked of `ek`, whose carrier and span the rim reads, and of
            // every edge of this face it stands for: closed only where each
            // is.
            let open = |e: EdgeKey| {
                let (a, b) = crate::query::edge_ends(body, e);
                a != b
            };
            let tied_ends = ends[0] == ends[1]
                && (open(ek)
                    || hes
                        .iter()
                        .filter_map(|he| own_edge.get(he))
                        .any(|&e| open(e)));
            // A half of an edge tied to `ek` is read on `ek`'s carrier: its
            // sense against `ek`'s, its image's ends in `ek`'s order. Its
            // row is on its own edge's parameter, so it is carried only
            // where that is `ek`'s ([`one_parameter`]).
            let uses = hes
                .iter()
                .map(|he| {
                    let own = own_edge.get(he).copied().unwrap_or(ek);
                    let reversed = ties.edge_class(own).1;
                    let found = images.get(he);
                    Use {
                        plus: runs_along(*he, own),
                        image: found.map(|(image, ..)| {
                            if reversed {
                                [image[1], image[0]]
                            } else {
                                *image
                            }
                        }),
                        curve: found
                            .filter(|_| own == ek || one_parameter(body, own, ek))
                            .and_then(|(.., c)| c.clone())
                            .and_then(|(row, span)| {
                                injective::ChartCurve::of(row, span, ends[0] == ends[1])
                            }),
                        iso: found
                            .and_then(|(_, iso, ..)| *iso)
                            .map(|(held, at, angle)| Iso {
                                held,
                                at,
                                full: angle && ends[0] == ends[1] && !tied_ends,
                            }),
                    }
                })
                .collect();
            let stated = (T::WITNESS == geom_core::Witness::Inexact)
                .then(|| curve.carrier().stated_lower_ends())
                .flatten();
            let Some(line) = pieces.lined.get(&ek).filter(|_| pieced.contains(&ek)) else {
                out.edges.push(Rim {
                    pair_chart: pair_chart(plane_frame.as_ref(), curve.carrier(), (t0, t1)),
                    plane_image: injective::PlaneImage::default(),
                    key: ek,
                    stated,
                    arc: Some(arc),
                    ends,
                    tied_ends,
                    uses,
                });
                continue;
            };
            // A pieced rim: one piece between each two of its ends and cuts,
            // each named by its class's least piece (`piece_key`) and owned
            // by `ek`, so tier 3's facts on `ek` serve each. A piece tied
            // along a span to another edge's is read on that piece's carrier
            // and span, its uses turned where the two run apart. Each cut is
            // a vertex of the face, under its class's name.
            if hes.iter().any(|he| own_edge.get(he) != Some(&ek)) {
                return None;
            }
            for c in &line.cuts {
                out.vertices.insert(c.name, c.at);
                if let Some(own) = c.own() {
                    named.vertices.entry(c.name).or_default().insert(own);
                }
                pts.push(c.at);
            }
            for k in 0..line.names.len() - 1 {
                let (least, at, turned) = pieces.class(ek, k);
                let read = pieces.lined.get(&least)?;
                let key = piece_key(body, least, at)?;
                piece_names.entry(ek).or_default().push((key, turned));
                named.edges.entry(key).or_default().insert(ek);
                // A plane reads no chart image or row of a rim, whole or
                // piece: it stores no rows, and its readers take a rim's
                // kind and chart curve from its carrier over its span
                // (`injective::is_curved`, `injective::plane_curve`), an
                // arc piece's as a whole arc's. A
                // cylinder reads each piece by the rim's own row over the
                // piece's span: its chart ends the row's values at the cuts
                // (the whole image's at an end of the edge), its coordinate
                // line the whole one's, never once round, and its curve the
                // row over the piece's span.
                let (b0, b1) = (line.bounds[k], line.bounds[k + 1]);
                let last = k + 2 == line.names.len();
                let piece_uses: Vec<Use> = if plane {
                    uses.iter()
                        .map(|whole: &Use| Use {
                            plus: whole.plus != turned,
                            image: None,
                            iso: None,
                            curve: None,
                        })
                        .collect()
                } else {
                    // No piece off a plane is turned: `turned` marks a
                    // piece tied along a span to another edge's, and spans
                    // are read on planes alone (`pieced` above).
                    hes.iter()
                        .zip(&uses)
                        .map(|(he, whole)| {
                            let row = row_images.get(he)?;
                            let image = whole.image?;
                            Some(Use {
                                plus: whole.plus,
                                image: Some([
                                    if k == 0 { image[0] } else { row.eval(b0) },
                                    if last { image[1] } else { row.eval(b1) },
                                ]),
                                iso: whole.iso.map(|iso| Iso { full: false, ..iso }),
                                curve: (!matches!(
                                    row,
                                    Pcurve::IsoLine { .. } | Pcurve::IsoArc { .. }
                                ))
                                .then(|| {
                                    injective::ChartCurve::of(
                                        row.clone(),
                                        (certified_lo(b0), certified_hi(b1)),
                                        false,
                                    )
                                })
                                .flatten(),
                            })
                        })
                        .collect::<Option<Vec<_>>>()?
                };
                let piece_uses = piece_uses.into_iter();
                match out_pieces.get_mut(&key) {
                    Some(rim) => rim.uses.extend(piece_uses),
                    None => {
                        out_pieces.insert(
                            key,
                            Rim {
                                // A piece's ends are read on its class's
                                // lifted carrier, no stored-scalar row of
                                // it: its chart ends are not read here.
                                pair_chart: Default::default(),
                                plane_image: injective::PlaneImage::default(),
                                key,
                                stated: stated.clone(),
                                arc: Some(geom_brep::RunEdge::new(
                                    read.carrier.clone(),
                                    (read.bounds[at], read.bounds[at + 1]),
                                )),
                                ends: [read.names[at], read.names[at + 1]],
                                // A piece is less than its edge: never a closed one.
                                tied_ends: false,
                                uses: piece_uses.collect(),
                            },
                        );
                    }
                }
            }
        }
        out.edges.extend(out_pieces.into_values());
        // Each vertex a tie rests inside the face: a vertex of its lifted
        // boundary under its class's name, on no rim. A name the face's
        // loops or cuts already hold is a vertex both on its boundary and
        // inside it, which no reading states: the face does not lift.
        let mut punctured = BTreeSet::new();
        for &own in ties.punctures.get(&face).into_iter().flatten() {
            let at = point(body.points.get(body.vertices.get(own)?.point)?);
            let name = ties.class(own);
            if out.vertices.insert(name, at).is_some() && !punctured.contains(&name) {
                return None;
            }
            punctured.insert(name);
            named.vertices.entry(name).or_default().insert(own);
            pts.push(at);
        }
        // Each slit of the face: the part of a line edge a record ties along
        // its interior, read as rims of no loop, one piece of the edge each,
        // with a use each way, one for each side of the face along it
        // ([`PointTies::slits`]). Each end is a vertex the face already
        // names, a puncture, a vertex of its rim or a cut of it, and any cut between them
        // is one too. A slit from rim to rim divides nothing: the body keeps
        // the face whole, and the question reads the face on both sides of
        // the slit as one face, sharing the slit's pieces with the edge's
        // own faces as it shares a rim.
        for slit in &slits {
            let line = pieces.lined.get(&slit.edge)?;
            let at = |end: crate::rest_facts::TiePoint| {
                let name = match end {
                    TiePoint::Vertex(v) => ties.class(v),
                    TiePoint::Meeting(_) => end.key(body)?,
                };
                line.names.iter().position(|&n| n == name)
            };
            let (x, y) = (at(slit.ends[0])?, at(slit.ends[1])?);
            let (x, y) = (x.min(y), x.max(y));
            // Each end a vertex the lift already holds: a rim never ends
            // at a point the boundary does not name. An end named by no
            // tie would otherwise lift as a rim to nowhere, and the
            // question would find the untied end as a crossing
            // (`record_ties::a_slit_reads_as_its_records_say`, "its far
            // end named by no tie").
            if x == y
                || !out.vertices.contains_key(&line.names[x])
                || !out.vertices.contains_key(&line.names[y])
            {
                return None;
            }
            for c in &line.cuts {
                if line.names[x + 1..y].contains(&c.name) {
                    out.vertices.entry(c.name).or_insert(c.at);
                    if let Some(own) = c.own() {
                        named.vertices.entry(c.name).or_default().insert(own);
                    }
                    pts.push(c.at);
                }
            }
            for k in x..y {
                let (least, piece, _) = pieces.class(slit.edge, k);
                let read = pieces.lined.get(&least)?;
                let key = piece_key(body, least, piece)?;
                // A piece the face already holds, as a rim of its loops or
                // of another slit, is held twice, which no reading states:
                // the face does not lift (`a_slit_reads_as_its_records_say`,
                // "the same slit twice", which reads embedded without it).
                if out.edges.iter().any(|r| r.key == key) {
                    return None;
                }
                named.edges.entry(key).or_default().insert(slit.edge);
                named.slits.insert(key);
                // A use each way: the face lies on both sides of the slit,
                // and the two uses are what keep the slit from being read as
                // a wall. A plane's line reading takes a rim of one use as a
                // wall with the face on its one side, and reads one of two on
                // both sides, or leaves it out where the pair does not share
                // it (`injective::present_plane`). A rim of two
                // uses is a seam (`injective::seam`), which the readers of
                // what bounds a face in reach skip as no boundary
                // (`analytic_seam`: `strip_empty`, `walls_beside`;
                // `chart_walls`, `unplaced_line`); a slit is none. Those
                // readers serve a cell holding a curved wall or a chart,
                // which no fixture's slit face has in reach, and no row
                // reads differently with one use
                // (`record_ties::a_slit_reads_as_its_records_say`): a cell
                // reading the slit as a one-sided wall reads the face's far
                // side vacuous, but every point off the slit is read again
                // in smaller cells clear of it.
                let side = |plus| Use {
                    plus,
                    image: None,
                    iso: None,
                    curve: None,
                };
                out.edges.push(Rim {
                    // A slit's piece is read on its class's lifted carrier:
                    // its chart ends are not read here.
                    pair_chart: Default::default(),
                    plane_image: injective::PlaneImage::default(),
                    key,
                    stated: None,
                    arc: Some(geom_brep::RunEdge::new(
                        read.carrier.clone(),
                        (read.bounds[piece], read.bounds[piece + 1]),
                    )),
                    ends: [read.names[piece], read.names[piece + 1]],
                    // A piece is less than its edge: never a closed one.
                    tied_ends: false,
                    uses: vec![side(true), side(false)],
                });
            }
        }
        // Each half-edge's rows of `out.edges`, in the way its loop runs it:
        // its rim, or, where a tie cuts the rim, the rim's pieces in order.
        let rows_of = |he: HalfEdgeKey| -> Option<Vec<injective::Step>> {
            let ek = *edge_of.get(&he)?;
            let own = *own_edge.get(&he)?;
            let plus = runs_along(he, own);
            let at = |key: EdgeKey| out.edges.iter().position(|r| r.key == key);
            let Some(names) = piece_names.get(&ek) else {
                return Some(vec![(at(ek)?, plus)]);
            };
            let mut rows = names
                .iter()
                .map(|&(key, turned)| Some((at(key)?, plus != turned)))
                .collect::<Option<Vec<_>>>()?;
            if !plus {
                rows.reverse();
            }
            Some(rows)
        };
        let rows = |walk: &Vec<HalfEdgeKey>| -> Option<Vec<injective::Step>> {
            let each = walk.iter().map(|&he| rows_of(he));
            Some(each.collect::<Option<Vec<_>>>()?.concat())
        };
        // Which of the face's own edges each side of a rim is: the use its
        // loop makes of it.
        for he in outer.iter().chain(rings.iter().flatten()) {
            let Some(&own) = own_edge.get(he) else {
                continue;
            };
            for (i, plus) in rows_of(*he).unwrap_or_default() {
                let side = (out.edges[i].key, plus);
                // Two edges of the face on one side of a line would hold it
                // there twice, which no reading states.
                if named.sides.insert(side, own).is_some_and(|o| o != own) {
                    return None;
                }
            }
        }
        out.walk = (|| {
            Some(injective::Walk {
                outer: rows(&outer)?,
                rings: rings.iter().map(rows).collect::<Option<_>>()?,
                visit: None,
            })
        })()
        .filter(|w| !(w.outer.is_empty() && w.rings.is_empty()));
        let region = arcs.into_iter().fold(Cover::points(pts)?, Cover::hull);
        Some((region, out, named))
    })
    .flatten()
}

/// [`boundary_of`]'s lifted boundary of `face`, for the rows.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door;
// reads no bracket of T and carries the bound to call boundary_of, which does
#[cfg(test)]
pub(crate) fn boundary_for_rows<T: Decide + CertifiedBounds>(
    body: &Body<T>,
    face: FaceKey,
) -> Option<Boundary> {
    boundary_of(body, face, &PointTies::of(body)).map(|(_, b, _)| b)
}

/// Each face of `of`'s body with the boundary the at-rest gate's ask
/// reads it by, its cells named by the body's ties and its facts on it
/// (`ClearanceLane::windows_tied`), for the rows.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door;
// reads no bracket of T and carries the bound to call windows_tied and reading, which do
#[cfg(test)]
pub(crate) fn gate_boundaries<T>(
    of: &crate::Geometric<'_, T>,
) -> Result<Vec<(FaceKey, Boundary)>, EngineRefusal>
where
    T: geom_core::Certifies + CertifiedBounds + crate::props::AtRestPolicy + geom_brep::ScalarLanes,
{
    let side = Side {
        body: of.body(),
        faces: of.body().faces().map(|(f, _)| f).collect(),
    };
    let lane = ClearanceLane::<T>::certified();
    let read = lane.reading(lane.windows_tied(&side, of)?, of);
    let faces = read.of.into_iter().map(|w| (w.face, w.boundary));
    Ok(faces.collect())
}

/// Each window's rims as the sweep reads them, `side`'s faces read
/// through `at`, for the rows.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door;
// reads no bracket of T and carries the bound to call windows_at, which does
#[cfg(test)]
pub(crate) fn window_rims_for_rows<T: geom_core::Certifies + CertifiedBounds>(
    body: &Body<T>,
    faces: Vec<FaceKey>,
    at: Option<&RigidMotion<T>>,
) -> Option<Vec<Vec<Rim>>> {
    let windows = Side { body, faces }.windows_at(Which::First, at).ok()?;
    Some(windows.of.into_iter().map(|w| w.boundary.edges).collect())
}

/// **A plane line edge's chart image at the pair** ([`Rim::pair_chart`]):
/// its carrier's ends at `t0` and `t1`, each chart coordinate
/// `(p − origin)·u_ref`, `·v_ref` computed in the body's scalar, so a
/// parameter the point and the plane's origin both carry enters the
/// coordinate once, and read at its certified ends
/// ([`geom_core::Bounds::ends`]): over a box, its expression's. `None`
/// where those do not certify, and for every coordinate at a scalar that
/// rounds ([`geom_core::Witness`]), whose computed number does not
/// enclose the coordinate; the lifted carrier's chart image is the read
/// there.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door,
// reading a chart coordinate over a box through E12's read door (Ev, PR 8421: a lift at the pair
// reads the door's bracket); the bracket is an enclosure the lift meets, and decides nothing here
fn pair_chart<T: Decide + CertifiedBounds>(
    plane: Option<&geom::Frame<T>>,
    carrier: &geom::Curve3<T>,
    (t0, t1): (T, T),
) -> [[Option<Interval>; 2]; 2] {
    let encloses = matches!(T::WITNESS, geom_core::Witness::Exact);
    let Some(frame) = plane.filter(|_| encloses && !carrier.is_curved()) else {
        return Default::default();
    };
    let (origin, u_ref, v_ref) = (frame.origin(), frame.u_ref(), frame.v_ref());
    let read = |x: T| x.ends().map(Interval::from);
    let chart = |t: T| {
        let d = carrier.eval(t) - origin;
        [read(d.dot(u_ref)), read(d.dot(v_ref))]
    };
    [chart(t0), chart(t1)]
}

/// **Each row's two chart ends, in its edge's forward order**: at each
/// joint one enclosure of the joint's point and of both images' values
/// there ([`crate::pcurves::Lift::joint_reading`]), so the use that
/// leaves a joint and the use that arrives at it hold one reading of it
/// (save at the closure joint of a loop that winds a period, which each
/// reads as its own image's end).
/// At a corner, where the row's coordinate line meets one on the other
/// axis, that holds the meet, the other line's own held value, which its
/// [`iso_of`] reads, and each image's own end there.
fn image_ends<T: Decide>(
    rows: &crate::pcurves::Lift<T>,
    of: impl Fn(T) -> Interval,
) -> Vec<[Point2<Interval>; 2]> {
    let hull = geom_core::spline::SpanLocate::enclosure_hull;
    (0..rows.rows().len())
        .map(|i| {
            let joint = |exit: bool| {
                let [a, b, c] = rows
                    .joint_reading(i, exit)
                    .map(|q| Point2::new(of(q.x), of(q.y)));
                Point2::new(hull(hull(a.x, b.x), c.x), hull(hull(a.y, b.y), c.y))
            };
            let (entry, exit) = (joint(false), joint(true));
            if rows.rows()[i].plus {
                [entry, exit]
            } else {
                [exit, entry]
            }
        })
        .collect()
}

/// **One use of an edge, read off a chart image held at the interval
/// scalar**: [`boundary_of`]'s reading of a row save its ends, for an
/// image no body stores (a pose of a sphere's chart,
/// `injective::present_posed`). Its two ends are the image's map at the
/// edge's span `(t0, t1)`, not its joints' enclosures ([`image_ends`]):
/// it holds no lift of the loop to read them from
/// (`work/embedsmooth/a-poses-uses-read-their-ends-off-the-map-not-the-joints-enclosure.md`).
/// With them, the coordinate line,
/// harmonic and wall images it is, by variant; `full` where its edge is
/// `closed`, its two ends one vertex of the body, and the line holds an
/// angle. `None` where a value it reads does
/// not certify.
pub(crate) fn chart_use(
    pcurve: &Pcurve<Interval>,
    (t0, t1): (Interval, Interval),
    plus: bool,
    closed: bool,
) -> Option<Use> {
    certified_lift(|lift: Lift<'_, Interval>| {
        let end = |t: Interval| {
            let q = pcurve.eval(t);
            Point2::new(lift.of(q.x), lift.of(q.y))
        };
        Use {
            plus,
            image: Some([end(t0), end(t1)]),
            curve: row_at_interval(&LiftedImage::Placed(pcurve.clone()), (t0, t1), lift)
                .and_then(|(row, span)| injective::ChartCurve::of(row, span, closed)),
            iso: iso_of(pcurve, lift).map(|(held, at, angle)| Iso {
                held,
                at,
                full: angle && closed,
            }),
        }
    })
}

/// How [`extent_of`] reads a row on one chart axis.
#[derive(Debug, Clone, Copy)]
enum AxisRead {
    /// At its two ends: the row moves monotonically on the axis
    /// ([`monotone_axes`]), so its extremes there are its ends.
    Ends,
    /// By an enclosure of it over its whole span on the axis ([`box_of`]).
    Box(Interval),
}

/// **One row of a loop's lift as [`extent_of`] reads it.** `ends` are its
/// chart points `[u, v]` where the chain enters and leaves it, `axes` how
/// each axis is read, `held` the axis it holds as a coordinate line
/// ([`iso_of`]), `joint` the vertex the chain enters it at, and `meets`
/// whether that joint is one chart point of the two rows on the lift's
/// chain (not the closing joint of a loop that winds).
#[derive(Debug, Clone, Copy)]
struct Row {
    ends: [[Interval; 2]; 2],
    axes: [AxisRead; 2],
    held: Option<Axis>,
    joint: Option<Point3<Interval>>,
    meets: bool,
}

/// Where [`box_of`] cuts a row's span, as shares of it.
const CUTS: [f64; 4] = [0.0, 0.25, 0.75, 1.0];

/// **A row's enclosure `[u, v]` over its span, read by its rate where the row
/// does not turn.** The span is cut at [`CUTS`]. Over a stretch where the
/// row's rate on an axis has one decided sign, the row lies on that axis
/// between its values at the stretch's two ends, so those two hold it; a
/// stretch whose rate is not decided there, or has no enclosure, is read by its
/// box.
///
/// **Nothing is conceded**: it is a second enclosure of the row over the same
/// span, and what is read is where it and [`geom_brep::Pcurve::chart_box`]
/// agree. It is the row that is held, and not its edge's carrier, which lies off
/// it by the row's own envelope. It is wanted at the ends, where a row meets the
/// line of its next edge. A projected row's box is loose by its curve's bend
/// over a piece, so it runs past that line though the row does not, and a cell
/// just past it is then read as meeting the face. More cuts toward an end would
/// read closer a row that turns within its last quarter; no body is known to
/// want one.
///
/// It stands here and not beside `chart_box`, as one reader's: it takes the box
/// and the rate of any image. A projected image's own finer box (`sweep_box` in
/// `geom_brep`) is of parts of its pieces, each loose by its own bend.
///
/// `None` where the row's box over the whole span does not certify.
fn box_of(row: &Pcurve<Interval>, (t0, t1): (Interval, Interval)) -> Option<[Interval; 2]> {
    let own = window_axes(row.chart_box(t0, t1))?;
    Some(read_by_rate(row, (t0, t1)).map_or(own, |read| {
        [0, 1].map(|k| overlap(own[k], read[k]).unwrap_or(own[k]))
    }))
}

/// A chart window's two axes, each from its low end to its high; `None` where
/// either does not certify.
fn window_axes(w: geom_brep::ChartWindow<Interval>) -> Option<[Interval; 2]> {
    Some([
        injective::bounds(w.u_min, w.u_max)?,
        injective::bounds(w.v_min, w.v_max)?,
    ])
}

/// [`box_of`]'s second enclosure of the row; `None` where a box of a part of
/// it does not certify.
fn read_by_rate(row: &Pcurve<Interval>, (t0, t1): (Interval, Interval)) -> Option<[Interval; 2]> {
    let (a, b) = (t0.ends()?.lo(), t1.ends()?.hi());
    let cuts = CUTS.map(|s| if s < 1.0 { a + (b - a) * s } else { b });
    if !cuts.is_sorted_by(|x, y| x < y) {
        return None;
    }
    let point = |t: f64| Interval::from_bounds(t, t);
    let hull = |x: [Interval; 2], y: [Interval; 2]| {
        [0, 1].map(|k| geom_core::SpanLocate::enclosure_hull(x[k], y[k]))
    };
    let mut ends = Vec::with_capacity(cuts.len());
    for t in cuts {
        ends.push(window_axes(row.chart_box(point(t), point(t)))?);
    }
    let mut all = ends[0];
    for (t, end) in cuts.windows(2).zip(ends.windows(2)) {
        let (from, to) = (point(t[0]), point(t[1]));
        let rate = row.rate_box(from, to).ok().and_then(window_axes);
        let turnless = |k: usize| {
            rate.and_then(|r| r[k].ends())
                .is_some_and(|r| r.lo() > 0.0 || r.hi() < 0.0)
        };
        let mut read = hull(end[0], end[1]);
        if !(turnless(0) && turnless(1)) {
            let boxed = window_axes(row.chart_box(from, to))?;
            for k in 0..2 {
                if !turnless(k) {
                    read[k] = boxed[k];
                }
            }
        }
        all = hull(all, read);
    }
    Some(all)
}

/// **A row read for [`extent_of`]**, its `ends` in chain order. On an
/// axis the row is not monotone on, its extreme can lie between its ends
/// (a harmonic channel's anywhere, a focal image's slant at the section's
/// far or near vertex, a projected or spline image's wherever it turns),
/// so that axis is read by [`box_of`], the row crossed by `lift` and read at
/// the interval scalar, so what is read holds the row for every member of its
/// numbers and of `t0`, `t1`. `None` where that does not certify.
fn row_of<T: CertifiedBounds>(
    image: &LiftedImage<T>,
    (t0, t1): (Interval, Interval),
    ends: [[Interval; 2]; 2],
    lift: Lift<'_, T>,
    (joint, meets): (Option<Point3<Interval>>, bool),
) -> Option<Row> {
    let monotone = monotone_axes(image.stored_form());
    let axes = if monotone == [true, true] {
        [AxisRead::Ends; 2]
    } else {
        let boxed = match image {
            LiftedImage::Placed(pcurve) => box_of(&bracketed(pcurve, lift)?, (t0, t1))?,
            LiftedImage::Beside { stored, by } => {
                let [u, v] = box_of(&bracketed(stored, lift)?, (t0, t1))?;
                let (du, dv) = (lift.of(by.x), lift.of(by.y));
                #[cfg(test)]
                let (du, dv) = if crate::fit_mutants::clearance_beside_unmoved() {
                    (Interval::from_f64(0.0), Interval::from_f64(0.0))
                } else {
                    (du, dv)
                };
                [u + du, v + dv]
            }
        };
        [0, 1].map(|k| {
            if monotone[k] {
                AxisRead::Ends
            } else {
                AxisRead::Box(boxed[k])
            }
        })
    };
    Some(Row {
        ends,
        axes,
        held: image
            .placed()
            .and_then(|p| iso_of(p, lift))
            .map(|(held, ..)| held),
        joint,
        meets,
    })
}

/// **The outer loop's lifted rows as [`extent_of`] reads them**, in chain
/// order: each row's ends at its entry and exit (`point`, its image's
/// chart point at a parameter, crossed by `lift`), and the vertex it is
/// entered at (`start`, by half-edge). The closing joint of a loop that
/// winds is no meeting of two ends on one sheet, so it is not met.
fn lifted_rows<T: CertifiedBounds>(
    rows: &crate::pcurves::Lift<T>,
    lift: Lift<'_, T>,
    start: impl Fn(HalfEdgeKey) -> Option<Point3<Interval>>,
    point: impl Fn(&LiftedImage<T>, T) -> [Interval; 2],
) -> Vec<Option<Row>> {
    rows.iter()
        .enumerate()
        .map(|(i, row)| {
            let (t0, t1) = row.params();
            let (entry, exit) = row.entry_exit();
            let end = |t: T| point(&row.image, t);
            row_of(
                &row.image,
                (lift.of(t0), lift.of(t1)),
                [end(entry), end(exit)],
                lift,
                (start(row.half_edge), i > 0 || rows.closes_in_chart()),
            )
        })
        .collect()
}

/// **How [`extent_of`] meets a corner**, by what the two rows' ends at
/// a joint are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Meet {
    /// Enclosures, at the interval scalar, on a chart with no singular
    /// set: met where they overlap, nothing recorded. They need not
    /// overlap: at a corner of a held line and a moving row the lift's
    /// joint is the meet of the held values and reads neither end
    /// (`Lift::joint_point`), and the moving row's end is its image at
    /// its edge's stored parameter, which lies within the body's
    /// tolerance of the vertex, not on it. A disjoint pair is not met,
    /// so the moving row keeps its own end.
    Enclosed,
    /// Ends that may be two chart points of one vertex (a chart with a
    /// singular set) or are not enclosures (a body at `f64`, whose ends
    /// are rounded values): met as [`Meet::Enclosed`], each corner that
    /// narrows recorded by its vertex ([`ChartHull::corners`]).
    Recorded,
    /// A spline net's chart, whose joints state a chart-space gap: two
    /// rows' ends there need hold no common point, so none is met.
    Not,
}

/// [`extent_of`]'s reading of a face's chart extent.
#[derive(Debug, Clone)]
struct ChartHull {
    /// The hull with every corner met.
    met: [(f64, f64); 2],
    /// The hull of the rows' own ends and boxes, no corner met.
    unmet: [(f64, f64); 2],
    /// `met`'s rows, and what each that ends past its neighbour's line
    /// leaves out, where one does ([`past_line`]).
    trimmed: Option<injective::Trimmed>,
    /// The vertex of each corner `met` narrowed on a chart with a
    /// singular set (`None` where the vertex is not known): `met` holds
    /// only where each is off that set ([`Boundary::corners`]).
    corners: Vec<Option<Point3<Interval>>>,
}

/// **The face's own extent in its chart** ([`Boundary::extent`]): the
/// hull, on each axis, of the outer loop's lifted chain, its rows in
/// chain order. A row contributes its two ends on an axis it is read at
/// its ends on, its box on any other, so the extent is then a superset.
///
/// **A corner is read once.** Where the chain passes from a row holding
/// an axis to one moving monotonically on it, the moving row's end on
/// that axis is the overlap of the two rows' enclosures of the joint
/// where they overlap; where they do not it keeps its own end.
/// The overlap lies inside the held line's enclosure, which the holding
/// row puts in the hull at both its ends, so the met hull still reaches
/// the line: what a meet drops is the moving row's reach past the line
/// at the corner, which the lift reads as the line itself
/// (`Lift::joint_point`). Not met: the closing joint of a loop that
/// winds ([`Row::meets`]), and a spline net's joints, which state a gap.
/// On a chart's singular set the two ends are two chart points of one
/// vertex, so a corner met there is recorded ([`Meet`]) and kept by the
/// reader only where its vertex is off that set ([`Boundary::corners`]).
///
/// A joint where both rows hold the axis is a line continuing or two
/// meridians at a pole, and is not met.
///
/// The hull holds the loop's lift whatever its rows do: a box holds its
/// row's continuous lift, and an end-read row moves monotonically between
/// its ends. So a row that winds an axis by itself, as an oval round a
/// torus's tube does, widens the hull on that axis to a turn and leaves
/// the other as it is. What the hull says of the FACE is the reader's:
/// `injective::face_extent` leaves free an axis it spans a turn of, and,
/// where the loop does not close ([`Boundary::closes`]), both periodic
/// axes. `None` only where a row's box or end does not certify (`None` as
/// an item), and then no reader may take the face's extent as known.
fn extent_of(meet: Meet, rows: impl Iterator<Item = Option<Row>>) -> Option<ChartHull> {
    hulls_of(meet, rows, |_, _, _| None)
}

/// [`extent_of`], and the hull trimmed at the corners `past` answers for.
///
/// **A row read by its box that ends apart from the line at a corner is
/// asked of `past`**, with its place in the chain, its end there and the line
/// ([`past_line`]). What it leaves out is kept in [`ChartHull::trimmed`]
/// alone; the line itself is in the hull by the row on it. Not asked: a
/// row read at its ends, which keeps its own; ends that overlap; a corner
/// that is not met at all (a spline net's, a winding loop's closing one).
///
/// Ends are apart where their enclosures are, by any amount: at `f64`, where
/// an end is a point, a rounding is enough, on either axis, periodic or not.
fn hulls_of(
    meet: Meet,
    rows: impl Iterator<Item = Option<Row>>,
    past: impl Fn((usize, usize), (Axis, Interval), Point3<Interval>) -> Option<Past>,
) -> Option<ChartHull> {
    let unmet = rows.collect::<Option<Vec<Row>>>()?;
    let mut rows = unmet.clone();
    let mut corners = Vec::new();
    let mut pieces = Vec::new();
    let n = rows.len();
    for i in 0..n {
        let j = (i + 1) % n;
        if i == j || !rows[j].meets || meet == Meet::Not {
            continue;
        }
        let (a, b) = (unmet[i], unmet[j]);
        for axis in [Axis::U, Axis::V] {
            let k = axis.index();
            let (mover, end, line) = if a.held == Some(axis) && b.held != Some(axis) {
                (j, 0, a.ends[1][k])
            } else if b.held == Some(axis) && a.held != Some(axis) {
                (i, 1, b.ends[0][k])
            } else {
                continue;
            };
            let m = match (rows[mover].axes[k], overlap(a.ends[1][k], b.ends[0][k])) {
                (AxisRead::Ends, Some(m)) => m,
                (AxisRead::Box(_), None) => {
                    if let Some(v) = b.joint
                        && let Some(p) = past((mover, end), (axis, line), v)
                    {
                        let rest = p.rest.ends()?;
                        pieces.push(injective::Overrun {
                            row: mover,
                            axis,
                            rest: (rest.lo(), rest.hi()),
                            far: p.far,
                            vertex: v,
                        });
                    }
                    continue;
                }
                _ => continue,
            };
            let was = rows[mover].ends[end][k];
            if m.ends() != was.ends() {
                rows[mover].ends[end][k] = m;
                if meet == Meet::Recorded {
                    corners.push(b.joint);
                }
            }
        }
    }
    let hull = |rows: &[Row]| -> Option<[(f64, f64); 2]> {
        let mut hull = [(f64::INFINITY, f64::NEG_INFINITY); 2];
        for row in rows {
            for (k, h) in hull.iter_mut().enumerate() {
                let read = match row.axes[k] {
                    AxisRead::Ends => [row.ends[0][k], row.ends[1][k]],
                    AxisRead::Box(b) => [b, b],
                };
                for c in read {
                    let c = c.ends()?;
                    *h = (h.0.min(c.lo()), h.1.max(c.hi()));
                }
            }
        }
        hull.iter().all(|h| h.0 <= h.1).then_some(hull)
    };
    let (met, unmet) = (hull(&rows)?, hull(&unmet)?);
    let trimmed = if pieces.is_empty() {
        None
    } else {
        let own = rows.iter().map(|r| hull(core::slice::from_ref(r)));
        own.collect::<Option<Vec<_>>>()
            .map(|rows| injective::Trimmed { rows, pieces })
    };
    Some(ChartHull {
        met,
        unmet,
        trimmed,
        corners,
    })
}

/// **What a row past a line leaves of itself** ([`past_line`]).
struct Past {
    /// The row's box on the axis, the piece past the line left out.
    rest: Interval,
    /// How far the farthest point of the edge's curve over the piece left
    /// out lies from the vertex's stored point, in metres.
    far: Interval,
}

/// How many times [`past_line`] may halve a row's span: to a rounding of a
/// parameter of the span's size.
// work-bound: cap — the row's extent is wider than more would leave it, which can only withhold a certificate
const HALVINGS: i32 = 52;

/// **A row that ends past the line `line` on `axis`, read up to it**: `row`
/// over `span`, its end the high one where `high`, on the edge's `carrier`,
/// `v` the vertex it ends at. The piece left out is the shortest, of the
/// span's halvings, whose removal leaves the rest of the row, by its box,
/// wholly on the line's other side from the end.
///
/// `None` where the end is not off the line, or no half of the row is clear
/// of it: a row that lies past the line anywhere but at its end. The end is
/// off the line wherever the two enclosures are apart, by one rounding as by
/// more, and on an axis with no period (a plane's, a cylinder's height) as on
/// one with. An `f64` body's stored ends are points, so there a joint that
/// does not agree to the bit is asked.
///
/// Whether the piece is at the vertex is not decided here: [`Past::far`] is,
/// by [`injective::Boundary::chart_extent`], at the question's band. So a row
/// that comes back past the line near its end is read so only where all of
/// that is at the vertex.
fn past_line(
    row: &Pcurve<Interval>,
    carrier: &geom::Curve3<Interval>,
    ((t0, t1), high): ((f64, f64), bool),
    (axis, line): (Axis, Interval),
    v: Point3<Interval>,
) -> Option<Past> {
    let over = |a: f64, b: f64| {
        let w = row.chart_box(Interval::from_bounds(a, a), Interval::from_bounds(b, b));
        match axis {
            Axis::U => injective::bounds(w.u_min, w.u_max),
            Axis::V => injective::bounds(w.v_min, w.v_max),
        }
    };
    let end = if high { t1 } else { t0 };
    let (stored, l) = (over(end, end)?.ends()?, line.ends()?);
    let above = if stored.hi() < l.lo() {
        true
    } else if l.hi() < stored.lo() {
        false
    } else {
        return None;
    };
    // The row less its last `d` of parameter, where that is clear.
    let rest = |d: f64| {
        let rest = if high {
            over(t0, t1 - d)
        } else {
            over(t0 + d, t1)
        }?;
        let r = rest.ends()?;
        (if above {
            l.hi() < r.lo()
        } else {
            r.hi() < l.lo()
        })
        .then_some(rest)
    };
    // From the shortest up: a row's box is loose by where it is cut, so one
    // clear of the line at a length need not be at every longer one.
    let (d, kept) = (1..=HALVINGS)
        .rev()
        .map(|n| (t1 - t0) * 0.5_f64.powi(n))
        .find_map(|d| Some((d, rest(d)?)))?;
    let (a, b) = if high { (end - d, end) } else { (end, end + d) };
    // cover-reader: refuses — the piece's cover holds it, so its far distance is at least the piece's: a bigger cover keeps the row's own end and the wider extent
    let piece = crate::cover::arc_cover(
        carrier,
        (Interval::from_bounds(a, a), Interval::from_bounds(b, b)),
    )
    .ok()?;
    let far = piece.farthest_from(&geom::cover::Site::Point(v));
    far.ends()?;
    Some(Past { rest: kept, far })
}

/// The overlap of two enclosures; `None` where they do not overlap, or
/// one does not certify.
fn overlap(a: Interval, b: Interval) -> Option<Interval> {
    let (a, b) = (a.ends()?, b.ends()?);
    let (lo, hi) = (a.lo().max(b.lo()), a.hi().min(b.hi()));
    (lo <= hi).then(|| Interval::from_bounds(lo, hi))
}

/// The axes `[u, v]` a chart image moves monotonically on: both for a
/// line or an iso arc; for a harmonic, each channel that is an angle or
/// a free channel with no harmonic term (`c + l·t`). A free channel with
/// one (`c + a·cos t + b·sin t + l·t`) can turn back, and so can every
/// other image.
fn monotone_axes<T: CertifiedBounds>(p: &Pcurve<T>) -> [bool; 2] {
    let zero = |x: T| injective::exactly(Interval::from_certified(x), 0.0);
    let moves_monotone = |ch: &Channel<T>| match *ch {
        Channel::Angle { .. } => true,
        Channel::Free { a, b, .. } => zero(a) && zero(b),
        Channel::Along(_) => false,
    };
    match p {
        Pcurve::IsoLine { .. } | Pcurve::IsoArc { .. } => [true; 2],
        Pcurve::Harmonic { u, v } => [moves_monotone(u), moves_monotone(v)],
        _ => [false; 2],
    }
}

/// A coordinate line's held axis, its value, and whether its moving
/// coordinate is an angle ([`iso_of`]).
type IsoImage = (Axis, Interval, bool);

/// A half-edge's chart image as the boundary lifts it: its two end
/// points, the coordinate line it is, and the row itself at the interval
/// scalar with its span where it is no iso image ([`row_at_interval`]).
type Image = (
    [Point2<Interval>; 2],
    Option<IsoImage>,
    Option<(Pcurve<Interval>, (f64, f64))>,
);

/// **A row read by its brackets at the interval scalar**
/// ([`Lift::brackets`]): the row itself for every arm but a fit. A fit
/// walks to `None` (nothing maps it, DL5.3), so its held net is read by
/// its brackets as a net image: a reading held in no `Admits`, kept in a
/// box or in the certificate's chart curve alone and never stored, and
/// no reader takes its `General` for a stated description
/// ([`row_at_interval`]).
fn bracketed<T: CertifiedBounds>(p: &Pcurve<T>, lift: Lift<'_, T>) -> Option<Pcurve<Interval>> {
    lift.brackets(p).or_else(|| {
        Some(Pcurve::General(std::sync::Arc::new(
            lift.brackets(&**p.net()?),
        )))
    })
}

/// **A row crossed by `lift` to the interval scalar, with its span**
/// `(t0, t1)` read as `(t0.lo, t1.hi)`: what the certificate reads a
/// curved edge's chart curve off ([`injective::ChartCurve`]). `None` for
/// an iso image (a spline chart's row), which the certificate reads as
/// the line it is ([`iso_of`]). A harmonic image keeps its row even where
/// it lies on a coordinate line: what reads it as a line takes
/// [`iso_of`], and what reads its closed form (a closed edge's curve read
/// through its vertex, `injective::present_curved`'s join) takes this.
///
/// A fit is read, not crossed (DL5.3): its held net crossed as a bare net,
/// moved by the translation of the deck element it is read beside, and
/// held as a net image in the certificate's chart curve alone, never in a
/// body. The certificate reads every net row by its enclosures, and the
/// sweep charges the face's widest row envelope beside it
/// ([`measured_allowance`]).
///
/// The `Pcurve::General` built here is that reading, not a stated net:
/// it lives in the certificate's chart curve, which no door admits from
/// and no body stores, so the guarantee that a stated net is one a caller
/// stated holds outside it. Its translation is summed at the interval
/// scalar, which encloses the sum, so it adds no rounding to the
/// allowance; the crossing embeds each stored number exactly.
fn row_at_interval<T: CertifiedBounds>(
    image: &LiftedImage<T>,
    (t0, t1): (Interval, Interval),
    lift: Lift<'_, T>,
) -> Option<(Pcurve<Interval>, (f64, f64))> {
    let span = (certified_lo(t0), certified_hi(t1));
    match image {
        LiftedImage::Placed(Pcurve::IsoLine { .. } | Pcurve::IsoArc { .. }) => None,
        LiftedImage::Placed(p) => Some((bracketed(p, lift)?, span)),
        LiftedImage::Beside { stored, by } => {
            let (du, dv) = (lift.of(by.x), lift.of(by.y));
            #[cfg(test)]
            let (du, dv) = if crate::fit_mutants::clearance_beside_unmoved() {
                (Interval::from_f64(0.0), Interval::from_f64(0.0))
            } else {
                (du, dv)
            };
            let net = lift.brackets(&**stored.net()?);
            let moved = net.map_points(|p| Point2::new(p.x + du, p.y + dv));
            Some((Pcurve::General(std::sync::Arc::new(moved)), span))
        }
    }
}

/// **A chart image that is a coordinate line**
/// ([`Pcurve::coordinate_line`], the one definition, which the lift's
/// corners read too): which coordinate it holds, the value crossed by
/// `lift`, and whether its moving coordinate is an angle (a harmonic's
/// angle channel; an iso image's moves along a spline chart's knot
/// domain).
fn iso_of<T: CertifiedBounds>(p: &Pcurve<T>, lift: Lift<'_, T>) -> Option<IsoImage> {
    if !matches!(
        p,
        Pcurve::IsoLine { .. } | Pcurve::IsoArc { .. } | Pcurve::Harmonic { .. }
    ) {
        return None;
    }
    let p = lift.brackets(p)?;
    let held = p.coordinate_line()?.line;
    let angle = match p {
        Pcurve::Harmonic { u, v } => matches!(
            if held.axis == ChartAxis::U { v } else { u },
            Channel::Angle { .. }
        ),
        _ => false,
    };
    Some((held.axis.into(), held.value, angle))
}

// --------------------------------------------------- the subdivision

/// One cell of a window: a sub-rectangle of its carrier parameters,
/// and its enclosure on the carrier, taken once when the cell is made
/// and read by every step that measures the cell.
///
/// **`enc` holds every point of the face the cell stands for**: its
/// image, and, in a cell whose `v` reaches its window's capped pole
/// ([`Cap`]), the cap about that pole, the image's box widened by the
/// outset. A cell is made only of its window ([`Cell::on`]), so no
/// reader of a cell reads its image without the cap: the distance
/// test, the boxes and diameters, the support test's hulls
/// ([`Hull::of`] reads a capped cell as its box) and the balls the
/// local readings are taken in all read `enc`.
///
/// **The readers of the bare `(u, v)` rectangle.** Each of these reads
/// the cell's chart rectangle and not `enc`, so none of them sees the cap:
///
/// - The touching branch's certificates: [`piece_of`] hands the
///   rectangle to `injective::certify_self` and
///   `injective::certify_pair_in`, and `injective::monotone` reads the
///   hull of a self-pair's two rectangles. They read the face as the
///   lift of its chart rows, which holds no cap, exactly as they read it
///   under a whole-sphere window. The cap is a reading of the face's
///   3-D edges, and the two readings are a filed question of their own.
///   (The certificate's ball, [`ball_of`], holds `enc`.)
/// - [`split_axis`] and [`cut_at`] choose where a cell is cut. A choice
///   decides no clearance, and every child a cut makes is made by
///   [`Cell::on`], so a child at the pole is capped again.
/// - The witness search ([`coincidence`]'s Gauss–Newton steps over the
///   cells' station lattices) proposes a candidate and decides nothing.
/// - The one-chart reading of two faces on one sphere record
///   ([`one_sphere`]) reads both rectangles as chart regions, and refuses a capped cell.
#[derive(Debug, Clone, Copy)]
struct Cell {
    u: (f64, f64),
    v: (f64, f64),
    enc: Point3<Interval>,
    /// Whether `enc` holds a cap: such a cell is never read
    /// [`CellRegion::Outside`] ([`RegionMemo::ask`]), since the cap's
    /// points are none of its image's.
    capped: bool,
    /// How many cuts made the cell from its window, whatever each left:
    /// the count the depth budget is read on ([`at_depth_budget`]).
    cuts: u32,
}

impl Cell {
    /// The cell's range on `axis`.
    fn along(&self, axis: Axis) -> (f64, f64) {
        match axis {
            Axis::U => self.u,
            Axis::V => self.v,
        }
    }

    fn of<T: Real>(w: &Window<'_, T>) -> Self {
        Self::on(w, w.u, w.v)
    }

    fn on<T: Real>(w: &Window<'_, T>, u: (f64, f64), v: (f64, f64)) -> Self {
        let image = enclosure(&w.surface, u, v);
        let cap = w.cap.filter(|cap| {
            if cap.north {
                v.1 == w.v.1
            } else {
                v.0 == w.v.0
            }
        });
        let Some(cap) = cap else {
            return Self {
                u,
                v,
                enc: image,
                capped: false,
                cuts: 0,
            };
        };
        let pad = Interval::from_bounds(-cap.outset, cap.outset);
        Self {
            u,
            v,
            enc: Point3::new(image.x + pad, image.y + pad, image.z + pad),
            capped: true,
            cuts: 0,
        }
    }

    /// A cell of `surface` alone, read by no window: the rows that
    /// measure a carrier's enclosures.
    #[cfg(test)]
    fn bare(surface: &Surface<Interval>, u: (f64, f64), v: (f64, f64)) -> Self {
        Self {
            u,
            v,
            enc: enclosure(surface, u, v),
            capped: false,
            cuts: 0,
        }
    }

    /// Whether two cells are one: the split rule's own bits.
    fn same_cell(&self, other: &Self) -> bool {
        self.bits() == other.bits()
    }

    /// The cell's bounds' bits, which name it: every cell is a split of
    /// its root window by the one rule, so two cells of a window with
    /// one set of bits are one cell.
    fn bits(&self) -> [u64; 4] {
        [
            self.u.0.to_bits(),
            self.u.1.to_bits(),
            self.v.0.to_bits(),
            self.v.1.to_bits(),
        ]
    }

    /// The relative width of each axis against the root window — the
    /// driver's split currency, so the two subdivisions choose axes by
    /// the same rule.
    ///
    /// An axis the window spans no width of reads `0` here, so it is
    /// never the axis halved ([`share`]).
    fn relative<T: Real>(&self, root: &Window<'_, T>) -> (f64, f64) {
        (
            share(self.u, root.u).unwrap_or(0.0),
            share(self.v, root.v).unwrap_or(0.0),
        )
    }
}

/// One cell pair on the frontier, and how many times it has been split.
#[derive(Debug, Clone, Copy)]
struct CellPair {
    a: Cell,
    b: Cell,
    depth: u32,
    /// The root of a subtree the distance test decides: a candidate's
    /// root, or the child of a touching pair. The exhibit arm probes it.
    fresh: bool,
}

/// One entry of a walk's frontier: which candidate pair it belongs to,
/// and the cell pair itself.
#[derive(Debug, Clone, Copy)]
struct Task {
    /// The candidate it descends from.
    k: usize,
    i: usize,
    j: usize,
    pair: CellPair,
    /// Which bounds it is examined for (the bound question's; the
    /// minimum question reads every pair alike).
    open: Open,
}

/// One cell's interval enclosure on its carrier.
fn enclosure(surface: &Surface<Interval>, u: (f64, f64), v: (f64, f64)) -> Point3<Interval> {
    surface.rect_enclosure(u, v)
}

/// A cell's enclosure as a box: the enclosure is already a box, folded
/// through the crate's one bracket reader. Poison where it did not
/// evaluate.
fn cell_box(enc: &Point3<Interval>) -> Aabb {
    Aabb::from_points([*enc]).unwrap_or_else(Aabb::poison)
}

/// A box's diameter — the measured currency of [`DischargeWidths`].
/// Poison answers NaN, which the widths fold reports rather than hides.
fn diameter(b: &Aabb) -> f64 {
    Vec3::new(b.max_x - b.min_x, b.max_y - b.min_y, b.max_z - b.min_z).norm()
}

/// The separation enclosure between two cells, in metres: the interval
/// norm of the difference of the two enclosures.
///
/// Its `lo` is a lower bound on the CLOSEST approach between the two
/// cells and its `hi` an upper bound on the FURTHEST, so a definitely
/// negative `d − c` means every realized pair of points is inside the
/// bound — which is what makes the violation arm a claim about the
/// whole cell pair rather than about one point of it.
fn separation(a: &Point3<Interval>, b: &Point3<Interval>) -> Interval {
    let d = *a - *b;
    (d.x.powi(2) + d.y.powi(2) + d.z.powi(2)).sqrt()
}

/// **Whether two cells are clear of `ask` along a direction**:
/// [`support_separation`]'s gap, read at `ClearanceRead::SupportGap`
/// (audit row F17; [`Ask::cleared_from_below`]), and where that does not
/// decide and `search` is set, [`searched_separation`]'s gap, read alike
/// ([`apart_by_support`]). Only `Clear` is read: the support gap bounds
/// the separation from below and from nowhere above, so nothing else it
/// says is about the pair.
fn separated_by_support<T: Real>(
    pair: CellPair,
    x: &Window<'_, T>,
    y: &Window<'_, T>,
    ask: Ask,
    band: Band,
    search: bool,
) -> bool {
    let (ha, hb) = (Hull::of(&x.surface, pair.a), Hull::of(&y.surface, pair.b));
    apart_by_support(
        (&x.surface, pair.a, &ha),
        (&y.surface, pair.b, &hb),
        ask,
        band,
        search,
    )
}

/// [`separated_by_support`] over the hulls `ha` and `hb` of what is
/// read of each cell. With `search`, which the walk sets at the depth
/// budget, where a pair not decided is refused, a gap the five do not
/// decide is searched for along a better direction
/// ([`searched_separation`]); above the budget the pair is split instead,
/// which is the cheaper of the two there.
fn apart_by_support(
    (x, a, ha): (&Surface<Interval>, Cell, &Hull),
    (y, b, hb): (&Surface<Interval>, Cell, &Hull),
    ask: Ask,
    band: Band,
    search: bool,
) -> bool {
    let apart = |gap: Interval| ask.cleared_from_below(ClearanceRead::SupportGap, gap, band);
    support_separation((x, a, ha), (y, b, hb)).is_some_and(|five| {
        apart(five.1) || (search && apart(searched_separation(ha, hb, five, apart)))
    })
}

/// Whether one of the distance path's clears past the box and the
/// support clears the pair of `task` of `ask`: the two faces' depths at
/// the root ([`parted_in_depth`]), the injectivity question's part of each
/// cell ([`parted_on_faces`]), two faces on one sphere record read as one
/// chart ([`one_sphere`]), and the cells' depths about a curved carrier's locus
/// ([`parted_about_loci`]): the distance path's own, so a pair it clears
/// is not routed to the certificate. `search` is the walk's budget, `lift` the scalar's
/// enclosure and `off` the station test, as there.
fn distance_clears<T: geom_brep::ScalarLanes>(
    locals: &mut LocalMemo,
    task: &Task,
    (x, y): (&Window<'_, T>, &Window<'_, T>),
    (ask, band): (Ask, Band),
    search: bool,
    lift: impl Fn(T) -> Interval,
    door: Door<'_>,
) -> bool {
    (task.pair.depth == 0 && parted_in_depth(x, y, ask, band, lift))
        || parted_on_faces(locals, task, (x, y), ask, band, search, door)
        || one_sphere(locals, task, (x, y), band, door)
        || parted_about_loci(locals, task, (x, y), ask, band, true, door)
}

/// **Whether two cells are clear of `ask` along a direction, each side's
/// cell read as the face's part of it**:
/// [`apart_by_support`] over each side's part as [`cell_hulls`] reads
/// it, a plane face's piece by piece and a sphere face's cell whose band
/// off the poles is shown to hold none of the face as its sliver at the
/// one pole it reaches. A side whose part is not read (a
/// curved face's cell elsewhere, a cell whose ball is clear of its
/// face's boundary, an unpresented cell) is read as its whole cell, as
/// [`separated_by_support`] reads it, so a plane face's part may be read
/// against a curved face's cell. Where neither side's part is read it
/// is [`separated_by_support`]'s reading, which the caller has taken,
/// and this answers `false`. A side whose face has no point in its cell
/// parts the pair, and the other side is not read.
///
/// A face's part is read in its body's frame, the frame its boundary is
/// lifted in, so only the injectivity question reads it: its two sides
/// are one body. What the part leaves out is the presentation's ε
/// concessions (the module docs' *Where a verdict is loose*).
fn parted_on_faces<T: Real>(
    locals: &mut LocalMemo,
    task: &Task,
    (x, y): (&Window<'_, T>, &Window<'_, T>),
    ask: Ask,
    band: Band,
    search: bool,
    door: Door<'_>,
) -> bool {
    match cell_hulls(locals, task, (x, y), band, true, door) {
        Hulls::Vacant => true,
        Hulls::Read { parts: false, .. } => false,
        Hulls::Read { a, b, parts: true } => {
            let pair = task.pair;
            apart_by_support(
                (&x.surface, pair.a, &a),
                (&y.surface, pair.b, &b),
                ask,
                band,
                search,
            )
        }
    }
}

/// **Where the face's point door places a station `(u, v)` of a side's
/// window** (`true` for side b): the walk's [`RegionMemo::station`]
/// ([`Candidate::station_door`]), which [`LocalMemo::poles`] and
/// [`one_sphere`] read.
type Door<'a> = &'a mut dyn FnMut(bool, (f64, f64)) -> Option<FaceContainment>;

/// **What the walk reads of a pair's two cells past the box margin**
/// ([`cell_hulls`]).
enum Hulls {
    /// A side's face has no point in its cell, so the pair holds no
    /// point of either face against the other and is parted at any bound.
    Vacant,
    /// Each side's hull, and whether either is a part ([`Part::Read`]).
    Read { a: Hull, b: Hull, parts: bool },
}

/// **The two cells' hulls**: where `parts` asks, each plane face's cell
/// read as the face's part of it ([`injective::plane_part_corners`]),
/// and each sphere face's cell whose band off the poles holds none of
/// the face as the cover over its sliver at the pole it reaches
/// ([`LocalMemo::poles`]: the face's part of the cell is then within that
/// sliver, the pole and the strip beside it as far out as the boundary's
/// own boxes at the pole, no wider than the chart's slack), every other side whole ([`Hull::of`]). A cell that has no
/// band and reaches no pole is vacant; one reaching both poles names a
/// sliver at each and is read whole, as one hull over two slivers would
/// be the cell's own again. A part is read in its body's
/// frame, the frame its boundary is lifted in, so only the injectivity
/// question asks for it, whose two sides are one body. The one home of
/// that rule for [`parted_on_faces`] and [`parted_about_loci`], so the
/// two read a vacant part alike.
fn cell_hulls<T: Real>(
    locals: &mut LocalMemo,
    task: &Task,
    (x, y): (&Window<'_, T>, &Window<'_, T>),
    band: Band,
    parts: bool,
    door: Door<'_>,
) -> Hulls {
    let pair = task.pair;
    let mut side = |side_b: bool, index: usize, w: &Window<'_, T>, cell: Cell| {
        if !parts {
            return Part::Whole;
        }
        if let Some(p) = locals.part(side_b, index, w, cell, band) {
            return Hull::part(p).map_or(Part::Vacant, Part::Read);
        }
        match locals
            .poles(side_b, index, w, cell, |p| {
                matches!(door(side_b, p), Some(FaceContainment::Out))
            })
            .as_deref()
            .map(Vec::as_slice)
        {
            Some([]) => Part::Vacant,
            Some(&[one]) => Hull::over(&w.surface, one).map_or(Part::Whole, Part::Read),
            _ => Part::Whole,
        }
    };
    let a = side(false, task.i, x, pair.a);
    if matches!(a, Part::Vacant) {
        return Hulls::Vacant;
    }
    let b = side(true, task.j, y, pair.b);
    if matches!(b, Part::Vacant) {
        return Hulls::Vacant;
    }
    let read = matches!(a, Part::Read(_)) || matches!(b, Part::Read(_));
    let hull = |p: Part, w: &Window<'_, T>, cell: Cell| match p {
        Part::Read(h) => h,
        _ => Hull::of(&w.surface, cell),
    };
    Hulls::Read {
        a: hull(a, x, pair.a),
        b: hull(b, y, pair.b),
        parts: read,
    }
}

/// What [`cell_hulls`] reads of one side's cell.
enum Part {
    /// The face has no point in the cell.
    Vacant,
    /// A hull of the face's points in the cell smaller than the cell's.
    Read(Hull),
    /// No part read: the cell is read whole.
    Whole,
}

/// **A plane face's part's support along a direction**, `at` its
/// value at a point: each piece's the meet of its quadrilaterals' hulls
/// of values, read only where each certifies and they overlap; the
/// part's the hull over its pieces; and where any piece's meet is not
/// read, the hull of every corner ([`Hull::support`]).
fn part_support(
    pieces: &injective::PlanePart,
    at: impl Fn(Point3<Interval>) -> Interval,
) -> Interval {
    let hull = |q: &[Point3<Interval>; 4]| {
        q.iter()
            .map(|&p| at(p))
            .reduce(geom_core::SpanLocate::enclosure_hull)
            .unwrap_or_else(|| unreachable!("a quadrilateral has four corners"))
    };
    let whole = || {
        pieces
            .iter()
            .flatten()
            .map(hull)
            .reduce(geom_core::SpanLocate::enclosure_hull)
            .unwrap_or_else(|| unreachable!("a part is never empty: Hull::part builds it"))
    };
    let met: Option<Vec<Interval>> = pieces
        .iter()
        .map(|quads| {
            let hulls: Vec<Interval> = quads.iter().map(hull).collect();
            if !hulls.iter().all(|h| h.is_certified()) {
                return None;
            }
            hulls.into_iter().map(Some).reduce(|a, b| overlap(a?, b?))?
        })
        .collect();
    met.and_then(|m| m.into_iter().reduce(geom_core::SpanLocate::enclosure_hull))
        .unwrap_or_else(whole)
}

/// **Whether two faces' depths put them clear of `ask`**: a gap
/// between the two faces' depths about an axis, a centre or a core
/// circle, or off a cone's line, one of them proposes
/// ([`depth_gap::gaps_in_depth`]: nested walls, a tube inside a tube, a
/// pair no direction separates), `Clear`
/// of it at `ClearanceRead::DepthGap` (audit row F17;
/// [`Ask::cleared_from_below`]). Such a gap bounds the separation of the
/// two faces from below, so it clears a lower bound and an upper one
/// alike; it bounds nothing from above, and no other reading of it is
/// used.
///
/// The depths are read off the faces' covers at the lane scalar, as
/// the cells' regions are, each face in its body's own coordinates: a
/// site one face proposes is carried into the other's through the two
/// sides' relative motion, composed through the question's frame
/// ([`depth_gap::gaps_in_depth`]). At `Interval` the carried site encloses each enclosed
/// motion's image; at `f64` it and the motion are read as real
/// numbers, and no rounding is charged (`[simple.conditioned]`). Each
/// gap is less the census's pads ([`depth_gap::swept`]), a tolerance that
/// holds each face's boundary vertices within ε of it and is not derived for
/// this reader.
/// `lift` crosses a gap to the bracket it is compared in; a gap that
/// does not certify clears nothing, since the funnel refuses its
/// margin. It is the caller's, which holds the certification bound
/// this function does not name, and the unit row passes one that
/// refuses.
fn parted_in_depth<T: geom_brep::ScalarLanes>(
    x: &Window<'_, T>,
    y: &Window<'_, T>,
    ask: Ask,
    band: Band,
    lift: impl Fn(T) -> Interval,
) -> bool {
    let read = |w: &Window<'_, T>| depth_read(w, band);
    let (Some(rx), Some(ry)) = (read(x), read(y)) else {
        return false;
    };
    let allowed = depth_gap::swept(band);
    depth_gap::gaps_in_depth(
        (x.seat(), x.face, &rx),
        (y.seat(), y.face, &ry),
        allowed,
        band,
    )
    .any(|gap| ask.cleared_from_below(ClearanceRead::DepthGap, lift(gap), band))
}

/// **A window's face as the depth gap reads it** ([`parted_in_depth`]).
/// Its cover widens the face's chart window by the window's own
/// allowance ([`measured_allowance`]) and not by `band`'s zero width:
/// the question's band is no bound on the rows, and the engine's two
/// readings of one window rest on one allowance.
fn depth_read<T: geom_brep::ScalarLanes>(
    w: &Window<'_, T>,
    band: Band,
) -> Option<depth_gap::Read<T>> {
    depth_gap::face_read_within(w.body, w.face, band, w.allowance)
}

/// **Whether two cells are clear of `ask` in depth about a curved
/// carrier's locus**: [`apart_about_loci`] over the two cells'
/// hulls ([`cell_hulls`]), each plane face's cell read as the face's
/// part of it, and a sphere cell holding its face at most at a pole as
/// its sliver there, where `parts` asks (the injectivity question, as
/// [`parted_on_faces`] reads it), and parted where a side's face has no
/// point in its cell. `false` at once where neither carrier lies at a
/// level about a locus ([`Surface::lies_at_a_level`]), so a pair of
/// planes, cones or splines reads nothing here.
fn parted_about_loci<T: Real>(
    locals: &mut LocalMemo,
    task: &Task,
    (x, y): (&Window<'_, T>, &Window<'_, T>),
    ask: Ask,
    band: Band,
    parts: bool,
    door: Door<'_>,
) -> bool {
    if !x.surface.lies_at_a_level() && !y.surface.lies_at_a_level() {
        return false;
    }
    match cell_hulls(locals, task, (x, y), band, parts, door) {
        Hulls::Vacant => true,
        Hulls::Read { a, b, .. } => apart_about_loci((&x.surface, &a), (&y.surface, &b), ask, band),
    }
}

/// **What a cell's hull holds, as the locus reading takes it**: the
/// points whose convex hull holds it, or a chart's cover.
enum Held<'h> {
    /// A net's points, a part's corners (each point of a part lies in the
    /// hull of some piece's quadrilateral's corners, so in the hull of
    /// all of them), a segment's two ends or a box's one enclosed point.
    Points(Vec<Point3<Interval>>),
    /// An analytic carrier's cover over the cell.
    Cover(&'h Cover<Interval>),
}

impl Held<'_> {
    fn of(hull: &Hull) -> Held<'_> {
        match *hull {
            Hull::Net(ref points) => Held::Points(points.clone()),
            Hull::Part(ref pieces) => {
                Held::Points(pieces.iter().flatten().flatten().copied().collect())
            }
            Hull::Segment(ref ends) => Held::Points(ends.to_vec()),
            Hull::Box(enc) => Held::Points(vec![enc]),
            Hull::Chart(ref cover) => Held::Cover(cover),
        }
    }
}

/// **A cell's hull as a cover, read about a locus**: a point set's
/// convex hull ([`Cover::net`]) or a chart's cover ([`Held`]), met with
/// the cell's carrier at its level where it has one
/// ([`Surface::level_over`]): each point of a face in the cell is a
/// point of its carrier, a capped cell's cap among them. `None` where
/// the points are none or a point holds a coordinate that is not a
/// finite number.
fn locus_cover(surface: &Surface<Interval>, hull: &Hull) -> Option<Cover<Interval>> {
    let base = match Held::of(hull) {
        Held::Points(points) => Cover::net(points)?,
        Held::Cover(cover) => cover.clone(),
    };
    Some(match surface.level_over(&base) {
        Some(level) => base.meet(level),
        None => base,
    })
}

/// **A lower bound on the distance between two cells, read in depth
/// about a locus**: for a site either cell's cover is measured about
/// ([`Cover::about`]: a cylinder's or a cone's axis line, a cone's own two
/// lines, a sphere's centre, a torus's core circle), one cell's least
/// depth less the other's greatest, `Clear` of `ask` at
/// `ClearanceRead::RadialGap`. Distance from a line, a point or a circle,
/// or off a cone's line, is 1-Lipschitz, so every point of one cell and every point of the other stand at least that far apart.
/// A cell on its carrier lies at the carrier's level about its locus
/// (its radius, or its minor radius about the core), wherever round it
/// runs, so the reading carries none of the sag a support along a
/// direction does. Each range is an enclosure at `Interval`
/// ([`Cover::range_about`]), and the gap is its interval difference: a range
/// that does not certify decides nothing. Only `Clear` is read: the
/// gap bounds the separation from below and from nowhere above.
fn apart_about_loci(
    (sa, ha): (&Surface<Interval>, &Hull),
    (sb, hb): (&Surface<Interval>, &Hull),
    ask: Ask,
    band: Band,
) -> bool {
    let (Some(ca), Some(cb)) = (locus_cover(sa, ha), locus_cover(sb, hb)) else {
        return false;
    };
    ca.about().into_iter().chain(cb.about()).any(|site| {
        let (near_a, far_a) = ca.range_about(&site);
        let (near_b, far_b) = cb.range_about(&site);
        [near_b - far_a, near_a - far_b]
            .into_iter()
            .any(|gap| ask.cleared_from_below(ClearanceRead::RadialGap, gap, band))
    })
}

/// **What a cell's support along a direction is read off**: the
/// control points of its carrier restricted to it, an analytic
/// carrier's cover over the cell ([`Surface::cover_over`]), or, for any
/// net [`NurbsSurface::rect_net`] refuses or rectangle the cover
/// refuses, the cell's box; or a plane face's part of it, piece by
/// piece ([`parted_on_faces`]). What a part's piece is read against a cell
/// by is one too ([`Extent::hull`]).
#[derive(Debug)]
enum Hull {
    /// Points whose convex hull holds what is read of the cell; never
    /// empty, since only [`Hull::net`] builds one.
    Net(Vec<Point3<Interval>>),
    /// A plane face's part of the cell, piece by piece, shared with the
    /// walk's memo; never empty, since only [`Hull::part`] builds one.
    Part(Rc<injective::PlanePart>),
    /// The carrier's cover over the cell, read in its frame.
    Chart(Box<Cover<Interval>>),
    /// The convex hull of two points' enclosures: a straight piece's ends.
    Segment(Box<[Point3<Interval>; 2]>),
    Box(Point3<Interval>),
}

impl Hull {
    /// A net of `points`; `None` where there are none, which hold no
    /// cell.
    fn net(points: Vec<Point3<Interval>>) -> Option<Self> {
        (!points.is_empty()).then_some(Self::Net(points))
    }

    /// A face's part of a cell read off its pieces; `None` where there
    /// are none, a cell holding no point of its face.
    fn part(pieces: Rc<injective::PlanePart>) -> Option<Self> {
        (!pieces.is_empty()).then_some(Self::Part(pieces))
    }

    fn of(surface: &Surface<Interval>, c: Cell) -> Self {
        if c.capped {
            return Self::Box(c.enc);
        }
        let hull = match surface.spline_chart() {
            None => Self::over(surface, (c.u, c.v)),
            Some(net) => net.rect_net(c.u, c.v).and_then(Self::net),
        };
        hull.unwrap_or(Self::Box(c.enc))
    }

    /// An analytic carrier's cover over the chart rectangle `(u, v)`;
    /// `None` where the cover refuses.
    fn over(surface: &Surface<Interval>, (u, v): Rect) -> Option<Self> {
        let window = |(lo, hi): (f64, f64)| {
            geom::cover::ParamWindow::new(
                Interval::from_bounds(lo, lo),
                Interval::from_bounds(hi, hi),
            )
        };
        surface
            .cover_over(window(u), window(v))
            .ok()
            .map(|cover| Self::Chart(Box::new(cover)))
    }

    /// An enclosure of `⟨P, n⟩` over every point `P` of the cell.
    ///
    /// With every restricted weight certified positive (which
    /// [`NurbsSurface::rect_net`] requires), each point of the cell is a
    /// convex combination of one knot cell's restricted points, so the
    /// linear `⟨P, n⟩` lies in the hull of its values at them. Each point
    /// of a plane face's part of the cell lies in some piece, and so in
    /// the hull of each of that piece's quadrilaterals' corners: its
    /// value lies in the meet of their hulls of values. Where a hull does
    /// not certify, or two are disjoint, no meet is read, and the part is
    /// the hull of every corner it holds. An analytic cell lies in its
    /// carrier's cover over it, read in the carrier's frame
    /// ([`Surface::cover_over`]), so its range along `n` holds the cell's
    /// and is the same, to rounding, in every pose of the body. A box
    /// holds the cell, so its own support does.
    fn support(&self, n: Vec3<Interval>) -> Interval {
        let at = |p: Point3<Interval>| p.x * n.x + p.y * n.y + p.z * n.z;
        match *self {
            Self::Net(ref points) => points
                .iter()
                .map(|&p| at(p))
                .reduce(geom_core::SpanLocate::enclosure_hull)
                .unwrap_or_else(|| unreachable!("a net is never empty: Hull::net builds it")),
            Self::Part(ref pieces) => part_support(pieces, at),
            Self::Chart(ref cover) => {
                // From the world's origin, as the other arms read the
                // points of the hull this one is compared with.
                let (lo, hi) = cover.range_along(Point3::origin(), n);
                Interval::from_bounds(certified_lo(lo), certified_hi(hi))
            }
            Self::Segment(ref ends) => {
                geom_core::SpanLocate::enclosure_hull(at(ends[0]), at(ends[1]))
            }
            Self::Box(enc) => at(enc),
        }
    }
}

/// **What a piece of an edge is read by beside a spline face's cell**
/// ([`piece_off_cell`]).
#[derive(Debug)]
struct PieceHull {
    /// Holds every point of the piece.
    hull: Hull,
    /// Points along the piece, in order. They only choose: a direction to
    /// read, and a cut.
    along: Vec<Point3<f64>>,
}

/// **Two hulls' gap along a direction** ([`piece_off_cell`]).
#[derive(Clone, Copy, Debug)]
struct Parting {
    /// Above zero, a distance between them from below. Below, how far they
    /// overlap along the direction, which bounds no distance.
    gap: f64,
    /// The direction, of any length but zero.
    along: Vec3<f64>,
}

/// **How far a piece of an edge stands from a spline face's cell, from
/// below** (the part reading beside a spline): the gap between the piece's
/// hull and the cell's restricted net along a direction ([`support_gap`]).
/// Each holds every point of its own, so the gap along any direction is a
/// distance from every point of the piece to every point of the cell. It
/// asks nothing of the carrier's shape: a second sheet in the cell is in
/// its net, and so are both sides of a crease.
///
/// The direction is the one between the two's nearest points
/// ([`nearest_apart`]) where they stand apart along it, else the cell's
/// normal at its centre: two that meet have no nearest direction, and a
/// piece that runs over a cell is to be parted from it along the normal.
/// Which is read decides only how near the gap comes to the distance.
///
/// `None` where the cell has no net (capped, or refused by
/// [`NurbsSurface::rect_net`]), and where the two are not parted and the
/// normal reads no gap. A gap that does not certify is none, as at every
/// reader of [`support_gap`]: that of a direction so short that its length's
/// enclosure reaches zero.
fn piece_off_cell(surface: &Surface<Interval>, cell: Cell, piece: &PieceHull) -> Option<Parting> {
    let hull = Hull::of(surface, cell);
    let Hull::Net(ref net) = hull else {
        return None;
    };
    let read = |along: Vec3<f64>| {
        let gap = support_gap(&piece.hull, &hull, along)?.ends()?.lo();
        Some(Parting { gap, along })
    };
    let net: Vec<_> = net.iter().map(|p| p.map(mid_of)).collect();
    nearest_apart(&piece.along, &net)
        .and_then(read)
        .filter(|parting| parting.gap > 0.0)
        .or_else(|| {
            let (u, v) = centre(cell.u, cell.v);
            read(surface.point_normal(u, v).map(mid_of))
        })
}

/// The most steps [`nearest_apart`] takes, each of which adds one point to a
/// simplex of at most four, so that no cycle of rounding runs on.
///
/// The direction it stops at is the one a gap is read along, and a piece or
/// a cell is cut next by it (`part_distance::bend_in_the_way`).
// work-bound: construction — the direction reached is the one a gap is read along, and a piece or a cell is cut next by it
const NEAREST_STEPS: usize = 32;

/// [`nearest_apart`] stops where no difference lies nearer the origin than
/// the simplex's own nearest point by more than this share of its distance.
const NEAREST_SHARE: f64 = 1e-12;

/// **The vector between the nearest points of two point sets' hulls**, from
/// `b`'s to `a`'s, in plain `f64`: the point nearest the origin of the hull
/// of all differences, walked to by the simplex of differences nearest it
/// (Gilbert, Johnson and Keerthi). Where the hulls meet it is `None` or any
/// direction. A choice, and nothing is certified of it.
///
/// **Two other choosers stand beside it, and neither does here**, where two
/// sets a metre long stand a band apart:
/// - [`min_norm_point`](geom_core::linalg::min_norm::min_norm_point) finds
///   the same point of one set, and stops at `1e-15` of the square of the
///   set's size. That is a gap of about `3e-8` of it, past which its
///   direction is loose: at ε `1e-12` a part's reading takes a third more
///   cuts by it. It also asks for every difference of the two;
/// - [`searched_separation`] turns a direction by steps that end at `6e-5`
///   rad, which reads a metre short by more than any band. The walk asks it of
///   hulls that hold no list of points (a cover, a face's part).
fn nearest_apart(a: &[Point3<f64>], b: &[Point3<f64>]) -> Option<Vec3<f64>> {
    let least_along = |points: &[Point3<f64>], n: Vec3<f64>| {
        let at = |p: &Point3<f64>| p.x * n.x + p.y * n.y + p.z * n.z;
        points
            .iter()
            .copied()
            .min_by(|p, q| at(p).total_cmp(&at(q)))
    };
    let mut nearest = *a.first()? - *b.first()?;
    let mut simplex = vec![nearest];
    for _ in 0..NEAREST_STEPS {
        let next = least_along(a, nearest)? - least_along(b, -nearest)?;
        if (nearest - next).dot(nearest) <= NEAREST_SHARE * nearest.dot(nearest) {
            break;
        }
        simplex.push(next);
        let (to, face) = nearest_of_simplex(&simplex)?;
        if to.dot(to) >= nearest.dot(nearest) {
            break;
        }
        (nearest, simplex) = (to, face);
    }
    (nearest.dot(nearest) > 0.0).then_some(nearest)
}

/// The point nearest the origin of the corners, edges and triangles of a
/// simplex of at most four corners, and the corners of the one it lies in:
/// of those whose line's or plane's nearest point has every weight
/// positive, the one whose point is nearest.
fn nearest_of_simplex(corners: &[Vec3<f64>]) -> Option<(Vec3<f64>, Vec<Vec3<f64>>)> {
    let mut best: Option<(Vec3<f64>, Vec<Vec3<f64>>)> = None;
    for faces in 1_u32..1 << corners.len() {
        let face: Vec<Vec3<f64>> = (0..corners.len())
            .filter(|k| faces & (1 << k) != 0)
            .map(|k| corners[k])
            .collect();
        let point = match *face.as_slice() {
            [p] => Some(p),
            [p, q] => {
                let d = q - p;
                let t = -p.dot(d) / d.dot(d);
                (t > 0.0 && t < 1.0).then(|| p + d * t)
            }
            [p, q, r] => {
                let (d, e) = (q - p, r - p);
                let n = d.cross(e);
                let nn = n.dot(n);
                let (s, t) = (-p.cross(e).dot(n) / nn, -d.cross(p).dot(n) / nn);
                (s > 0.0 && t > 0.0 && s + t < 1.0).then(|| n * (p.dot(n) / nn))
            }
            _ => None,
        };
        if let Some(point) = point
            && best
                .as_ref()
                .is_none_or(|(b, _)| point.dot(point) < b.dot(*b))
        {
            best = Some((point, face));
        }
    }
    best
}

/// **How far `piece` stands from a plane face's part of `cell`, from
/// below** (the part reading's ask, [`RegionAsk::Part`]): the
/// face's part of the cell as the walk reads it
/// ([`LocalMemo::part`], [`injective::plane_part_corners`]), every point
/// of the face in the cell lying in the convex hull of each of its
/// piece's quadrilaterals' corners, so in [`Hull::Part`]'s support along
/// any direction. The piece lies in its [`Extent`]. The gap between the
/// extent's support and the part's along a direction is then a distance
/// from every point of the piece to every point of the face in the cell,
/// from below ([`support_gap`]), read along the plane's normal and the
/// line between the two middles and searched from the better ([`searched_separation`]) until it is
/// past `band`. [`PartGap::Vacant`] where the part has no piece, a cell
/// holding no point of the face; [`PartGap::Unread`] off a plane, where
/// that reader reads no part, or where the window is read through a
/// motion (a part is read in its body's frame, [`cell_hulls`]), or
/// where the gap's bracket does not certify.
fn part_gap<T: Real>(
    locals: &mut LocalMemo,
    (side_b, index): (bool, usize),
    w: &Window<'_, T>,
    cell: Cell,
    piece: Extent,
    band: Band,
) -> PartGap {
    if w.placed.is_some() {
        return PartGap::Unread;
    }
    let Some(part) = locals.part(side_b, index, w, cell, band) else {
        return PartGap::Unread;
    };
    let Some(hull) = Hull::part(part) else {
        return PartGap::Vacant;
    };
    let (u, v) = centre(cell.u, cell.v);
    let n = w.surface.point_normal(u, v);
    let normal = Vec3::new(mid_of(n.x), mid_of(n.y), mid_of(n.z));
    let middles = cell.enc.map(mid_of) - piece.middle();
    let piece = piece.hull();
    let Some(from) = [normal, middles]
        .into_iter()
        .filter_map(|n| support_gap(&piece, &hull, n).map(|gap| (n, gap)))
        .reduce(further)
    else {
        return PartGap::Unread;
    };
    let apart = |gap: Interval| {
        matches!(
            crate::validate::decide(ClearanceRead::SelfGap, Margin::of(gap), band),
            Ok(Sign::Positive)
        )
    };
    let gap = if apart(from.1) {
        from.1
    } else {
        searched_separation(&piece, &hull, from, apart)
    };
    // A gap whose bracket refuses certifies nothing: unread, the
    // pair keeps its own low end.
    gap.ends()
        .map_or(PartGap::Unread, |gap| PartGap::Low(gap.lo().max(0.0)))
}

/// **A lower bound on the distance between two cells, read along a
/// direction**: with `n ≠ 0`, every point `p` of one cell and `q` of the
/// other satisfy `|p − q| ≥ ⟨p − q, n⟩ / |n|`, so the gap between the
/// two cells' supports along `n` over `|n|` bounds their separation
/// from below, whichever way `n` points. `n` is the best of up to five
/// directions by that bound — each cell's normal at its centre, the line
/// between the two boxes' centres, and each carrier's axis where it is a
/// surface of revolution ([`Surface::axis_line`]) — and only chooses: the
/// bound is true along any `n`, so `n` itself is not certified. Along a
/// carrier's axis a cell reaches as far as its profile does, however far
/// round it runs, so two cells of a thin tube's two halves part there by
/// the tube's width while they still run far round, where a box off the
/// axis does not part them, nor a normal, along which the cells sag by
/// how far round they run. The raw compares
/// here are that choice and each direction's choice of orientation;
/// neither decides anything. It answers the direction with its gap
/// ([`support_gap`]), from which [`searched_separation`] searches where
/// the gap does not decide, and `None` where no direction is finite.
/// Each support is read off the cell's hull as the caller hands it.
fn support_separation(
    (x, a, ha): (&Surface<Interval>, Cell, &Hull),
    (y, b, hb): (&Surface<Interval>, Cell, &Hull),
) -> Option<(Vec3<f64>, Interval)> {
    let normal = |s: &Surface<Interval>, c: Cell| {
        let (u, v) = centre(c.u, c.v);
        let n = s.point_normal(u, v);
        Vec3::new(mid_of(n.x), mid_of(n.y), mid_of(n.z))
    };
    let centres = Vec3::new(
        mid_of(b.enc.x) - mid_of(a.enc.x),
        mid_of(b.enc.y) - mid_of(a.enc.y),
        mid_of(b.enc.z) - mid_of(a.enc.z),
    );
    let axis = |s: &Surface<Interval>| {
        s.axis_line().map(|l| {
            let d = l.dir.get();
            Vec3::new(mid_of(d.x), mid_of(d.y), mid_of(d.z))
        })
    };
    [normal(x, a), normal(y, b), centres]
        .into_iter()
        .chain(axis(x))
        .chain(axis(y))
        .filter_map(|n| support_gap(ha, hb, n).map(|gap| (n, gap)))
        .reduce(further)
}

/// The gap between two hulls' supports along `n` over `|n|`, the better
/// of `n`'s two orientations: a lower bound on the two cells'
/// separation ([`support_separation`]). `None` where `n` is zero or not
/// finite, or either support is poisoned.
fn support_gap(ha: &Hull, hb: &Hull, n: Vec3<f64>) -> Option<Interval> {
    n.checked_nonzero_length().ok()?;
    // from_f64: concrete — the support direction's f64 components, exactly
    let n = n.map(Interval::from_f64);
    let (sa, sb) = (ha.support(n), hb.support(n));
    if poisoned(sa) || poisoned(sb) {
        return None;
    }
    let gap = |lo: Interval, hi: Interval| {
        // from_f64: concrete — a support's outer ends, exact f64 endpoints
        (Interval::from_f64(certified_lo(lo)) - Interval::from_f64(certified_hi(hi))) / n.norm()
    };
    let (ab, ba) = (gap(sb, sa), gap(sa, sb));
    Some(if certified_lo(ab) >= certified_lo(ba) {
        ab
    } else {
        ba
    })
}

/// Of two directions with their gaps, the one whose gap reads further
/// at its low end, ties to the first: a choice, not a decision.
fn further(p: (Vec3<f64>, Interval), q: (Vec3<f64>, Interval)) -> (Vec3<f64>, Interval) {
    if certified_lo(q.1) > certified_lo(p.1) {
        q
    } else {
        p
    }
}

/// **How many rounds [`searched_separation`] takes at most.** A round
/// reads four directions a step off its best along two tangent axes,
/// and where none reads further, the four diagonals; a round that finds
/// none halves the step, so twelve take [`SEARCH_STEP`] down to `2⁻¹¹`
/// of it, about `1.2e-4` rad. The misses measured at the depth budget lie
/// `6e-3` to `0.17` rad off the best of the five. Cost: at most 96
/// directions (192 support reads) per ask the five leave undecided, and
/// a pair at the budget asks up to three times in [`Bound::pair`] (the
/// lower bound read whole and on its plane parts, and the upper bound),
/// so at most 288 directions per pair.
// work-bound: cap — the best lower bound found by then stands, and it can only be lower
const SEARCH_ROUNDS: usize = 12;

/// **[`searched_separation`]'s first step**, in radians: past the
/// widest miss measured, `0.17` rad.
const SEARCH_STEP: f64 = 0.25;

/// **A better direction than the five, searched from the hulls'
/// supports**: a bounded pattern search on the unit sphere from the best
/// of [`support_separation`]'s five, `from`, toward a larger
/// [`support_gap`]. Each round reads the directions a step off the best
/// so far along two tangent axes, then, where none of those reads
/// further, along their diagonals, and moves to the best that does, or
/// else halves the step ([`SEARCH_STEP`]). It stops after
/// [`SEARCH_ROUNDS`], or once `apart`, the caller's decision, reads the
/// best gap decided.
///
/// It is a heuristic: a hull's support here is not always a convex
/// support function (a plane face's part, [`Hull::Part`], and the better
/// of a direction's two orientations are not), so a better direction may
/// lie where the search does not look, and a pair it misses is refused
/// as it was before. Every gap read is [`support_gap`]'s, a lower bound
/// on the separation; the search, in plain `f64` with raw compares, only
/// chooses which of those bounds is returned, and decides nothing.
fn searched_separation(
    ha: &Hull,
    hb: &Hull,
    from: (Vec3<f64>, Interval),
    apart: impl Fn(Interval) -> bool,
) -> Interval {
    let (mut n, mut best) = (from.0.normalize(), from.1);
    // The coordinate axis least along `n`, crossed with it: a tangent.
    let least = [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()]
        .into_iter()
        .min_by(|a, b| a.dot(n).abs().total_cmp(&b.dot(n).abs()))
        .unwrap_or_else(|| unreachable!("three axes"));
    let mut t1 = n.cross(least).normalize();
    let mut step = SEARCH_STEP;
    for _ in 0..SEARCH_ROUNDS {
        let t2 = n.cross(t1);
        let r = core::f64::consts::FRAC_1_SQRT_2;
        let axes = [t1, -t1, t2, -t2];
        let diagonals = [(t1 + t2) * r, (t1 - t2) * r, (t2 - t1) * r, -(t1 + t2) * r];
        let probe = |ts: [Vec3<f64>; 4]| {
            ts.into_iter()
                .filter_map(|t| {
                    let m = (n + t * step).normalize();
                    support_gap(ha, hb, m).map(|gap| (m, gap))
                })
                .reduce(further)
                .filter(|&(_, gap)| certified_lo(gap) > certified_lo(best))
        };
        match probe(axes).or_else(|| probe(diagonals)) {
            Some((m, gap)) => {
                (n, best) = (m, gap);
                if apart(best) {
                    break;
                }
                t1 = (t1 - n * t1.dot(n)).normalize();
            }
            None => step *= 0.5,
        }
    }
    best
}

/// **The distance lane's split rule**, one of three, each fixed and
/// total (D9): this one splits the cell whose enclosure box is larger
/// in diameter — ties to the first — on its axis of greatest RELATIVE
/// width against its own root window, ties to `u`, bisected at the
/// midpoint. The touching lane leans toward the side a smaller cell
/// would help ([`split_by`], within [`LEAN`]), and a cell paired with
/// itself halves into three pairs ([`split_self`]).
///
/// Relative width rather than absolute is what makes the rule
/// scale-free across two axes in different units (metres against
/// radians on a quadric), and it is the driver's own split currency
/// applied one level down.
///
/// [`Uncut::Depth`] when the cell it would halve is at the depth budget
/// `budget` ([`at_depth_budget`]), and [`Uncut::Grid`] when the chosen axis
/// cannot be bisected — its midpoint lands on an endpoint, so the `f64`
/// grid itself is the bound.
fn split<T: Real>(
    pair: CellPair,
    x: &Window<'_, T>,
    y: &Window<'_, T>,
    budget: DepthLimit,
) -> Result<(CellPair, CellPair), Uncut> {
    split_by(pair, x, y, Axes::Relative, None, None, budget)
}

/// How a split chooses the axis it halves.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Axes {
    /// The axis of greatest relative width against the root window: the
    /// distance test's rule ([`split`]).
    Relative,
    /// A touching pair's rule. Where the cell's chart line turns a
    /// [`TURN_FLOOR`] or more along one axis only, that axis, whatever its
    /// metres: this outranks the collapse rule below. Else, where the
    /// cell meets its chart's singular set ([`meets_singular_set`]: a
    /// sphere's pole, a cone's or a spindle sheet's apex, a spline net's
    /// collapsed side), the
    /// relative rule: there the length across shrinks to nothing with
    /// the length along, so metres alone would only ever halve toward the
    /// collapse and never narrow the turn the certificates need. Else the
    /// axis of greatest extent in metres at the cell's centre, since the
    /// certificates mostly fail on what the surface does along its
    /// length, not across a narrow strip. Where an axis's speed is small
    /// but has a floor in the cell, as along a loft wall's short rulings,
    /// metres halve the other axis, keeping each ruling whole in a cell,
    /// until the cell is about as long as a ruling; only then do they
    /// halve the rulings.
    Metric,
}

/// **The turn along one axis alone that a touching cell is halved on
/// first**, in radians ([`Axes::Metric`], [`turned_axis`]): a tenth
/// short of a quarter turn.
///
/// A touching pair is read across its shared side by the sign of a
/// separator's derivative over the whole cell, and the face leaves the
/// separator along its heading at that side. Where the chart line across
/// turns a quarter turn it runs square to that heading, so the
/// derivative can vanish in the cell, and halving the other axis never
/// narrows that turn. A half tube thin against its length is the case
/// that needs it: its cell holds both of the face's seams as opposite
/// sides, which no presentation reads (`injective`'s `zero_of`), and
/// metres would halve it along its length until it is about as long as
/// the tube is round. Cut between its seams, it is read along its length
/// under the plane through them.
///
/// Why short of a quarter turn: halving a whole-turn chart lands a cell
/// on exactly a quarter turn, where a floor at a quarter turn would be
/// decided by the rounding of [`turn_of`]'s reading. The floor is set
/// between the eighth and the quarter turns that whole-turn halvings
/// land on, so none of their cells sits near it. A chart short of a
/// whole turn lands cells elsewhere: the nearest above the floor read
/// about 0.955 of a quarter turn, some 6% over it (an arc spine short of
/// a full turn, the S-duct, a windowed tube's caps), and the nearest
/// below it 0.81. Either side is sound, since an axis choice decides
/// nothing; only the cost moves.
///
/// It does not reach every cell holding two shared sides opposite each
/// other: where they are less than the floor apart across, as on a narrow
/// sector of a tube, the reading names the axis between them instead
/// ([`injective::Refine`]), which [`split_by`] halves before any rule
/// here, where that face alone of the pair is unread.
///
/// A touching cell halved across one line the pair shares, on an axis
/// it turns the floor or more along, is cut off its middle
/// ([`shared_cut`]).
const TURN_FLOOR: f64 = 0.9 * core::f64::consts::FRAC_PI_2;

/// A chart line's unit direction from its derivative's enclosure, read
/// at its midpoints; `None` where it does not normalise (a collapsed
/// side).
fn direction(d: Vec3<Interval>) -> Option<[f64; 3]> {
    let [x, y, z] = [d.x, d.y, d.z].map(mid_of);
    let n = (x.powi(2) + y.powi(2) + z.powi(2)).sqrt();
    let unit = [x / n, y / n, z / n];
    unit.iter().all(|c| c.is_finite()).then_some(unit)
}

/// **How far a chart line turns** over three directions along it, at its
/// two ends and its midpoint: the two angles between them, summed. It
/// chooses an axis and no verdict (an axis that cannot be bisected ends
/// in a refusal, never an acceptance), so it reads at `f64`; a line
/// with a direction that does not normalise turns `0`, and the metric
/// rule's next reading takes it: the relative rule where the cell meets
/// the singular set ([`meets_singular_set`]), metres elsewhere.
fn turn_of(ds: [Option<[f64; 3]>; 3]) -> f64 {
    let angle = |a: [f64; 3], b: [f64; 3]| {
        Real::acos((a[0] * b[0] + a[1] * b[1] + a[2] * b[2]).clamp(-1.0, 1.0))
    };
    match ds {
        [Some(a), Some(b), Some(c)] => angle(a, b) + angle(b, c),
        _ => 0.0,
    }
}

/// The axis a cell is halved on by its turn alone (`true` for `v`): the
/// one that turns [`TURN_FLOOR`] or more where the other does not;
/// `None` where both do or neither does.
fn turned_axis(tu: f64, tv: f64) -> Option<bool> {
    let (u, v) = (tu >= TURN_FLOOR, tv >= TURN_FLOOR);
    (u != v).then_some(v)
}

/// `axis`, or the other one where no float lies strictly between the
/// cell's sides on it: such an axis is at its own floor, and a cut there
/// would leave a copy of the cell.
fn splittable(cell: Rect, axis: Axis) -> Axis {
    let (lo, hi) = match axis {
        Axis::U => cell.0,
        Axis::V => cell.1,
    };
    if lo.next_up() < hi {
        axis
    } else {
        axis.other()
    }
}

/// The axis `cell` of `root` is halved on.
fn split_axis<T: Real>(cell: Cell, root: &Window<'_, T>, axes: Axes) -> Axis {
    let (ru, rv) = match axes {
        Axes::Relative => cell.relative(root),
        Axes::Metric => {
            // The `u` line at the middle `v` station, and the `v` line at
            // the middle `u` one.
            let tu = turn_along(cell, root, Axis::U);
            let tv = turn_along(cell, root, Axis::V);
            if let Some(axis_v) = turned_axis(tu, tv) {
                return if axis_v { Axis::V } else { Axis::U };
            }
            if meets_singular_set(cell, root) {
                cell.relative(root)
            } else {
                let j = root.surface.point_jet(
                    geom::mid_param(cell.u.0, cell.u.1),
                    geom::mid_param(cell.v.0, cell.v.1),
                );
                (
                    certified_hi(j.du.norm()) * (cell.u.1 - cell.u.0),
                    certified_hi(j.dv.norm()) * (cell.v.1 - cell.v.0),
                )
            }
        }
    };
    if rv.total_cmp(&ru) == core::cmp::Ordering::Greater {
        Axis::V
    } else {
        Axis::U
    }
}

/// Whether `cell` of `root` meets its chart's singular set
/// ([`Window::singular`], [`meets`]).
///
/// It reads only what [`geom_brep::chart_singularity::singular_points`]
/// reports. A collapse the reader does not report is cut by metres: a
/// face whose apex vertex is in band of the cone's apex but not on it,
/// or a spline side collapsed only to its rounding, not to one stored
/// point
/// (`work/embedwalk/a-collapse-the-chart-reader-does-not-report-is-cut-by-metres.md`).
fn meets_singular_set<T: Real>(cell: Cell, root: &Window<'_, T>) -> bool {
    meets(&root.singular, cell)
}

/// Whether `cell` meets any of `lines`: a closed cell and an enclosed
/// line meet where their ranges on the line's axis overlap.
fn meets(lines: &[SingularLine], cell: Cell) -> bool {
    lines.iter().any(|&(axis, (lo, hi))| {
        let (a, b) = cell.along(axis);
        a <= hi && lo <= b
    })
}

/// How far `cell`'s chart line along `axis` turns, at the middle of the
/// other axis ([`turn_of`]).
fn turn_along<T: Real>(cell: Cell, root: &Window<'_, T>, axis: Axis) -> f64 {
    let (lo, hi) = cell.along(axis);
    let across = cell.along(axis.other());
    let at = geom::mid_param(across.0, across.1);
    turn_of([lo, geom::mid_param(lo, hi), hi].map(|t| {
        let j = match axis {
            Axis::U => root.surface.point_jet(t, at),
            Axis::V => root.surface.point_jet(at, t),
        };
        direction(match axis {
            Axis::U => j.du,
            Axis::V => j.dv,
        })
    }))
}

/// How far a touching pair's split follows the side a smaller cell would
/// help ([`split_by`]): it halves that side while its cell's box is at
/// least `1/LEAN` of the other's across, and the larger cell past that,
/// so a failure no smaller cell of its own side clears never starves
/// the other side of its halvings. Not where that side's face is
/// bounded by one closed edge and the cell is one to be presented
/// ([`Refine::disc`]). The rule is measured,
/// not derived: no halving of the other side changes a `Local` failure
/// on any face, a disc's or not, but leaning past the bound on every
/// face turns the notched rod below red (turned, at the default ε and
/// `1e-6`), and leaning past it on a disc alone does not. A cone cut off
/// near its apex needs it: its small cut disc's cells are many times
/// smaller than the cone's, and the bound starved them.
///
/// Why 2: it was chosen as the smallest value that held the holed
/// plate's `f64` legs at `1e-6`, 1.5 then reaching the depth budget
/// there. That no longer holds: at `1e-6` the holed plate, the notched
/// rod and the cone cut out all pass at 1.5 under the per-pair budget
/// (hosted probe 48660951003) and at 1, 1.5 and 2 under the per-cell one
/// (48671303146, 48668984609, 48669027520), so the lower guard below no
/// longer bounds it
/// (`work/embedwalk/lean-is-re-derived-under-the-per-cell-depth-floor.md`).
/// Following the side without bound starves the other cell of halvings it needs: the
/// notched rod, the cone cut out through its base at its line corner,
/// and the holed plate turned then run out of depth. The rows guarding
/// each side: `self_intersection_proves_injectivity`'s
/// `a_hole_a_millimetre_from_a_fillet_strip_is_embedded_in_every_pose`
/// (too little lean), and
/// `a_notched_rod_holds_across_its_reflex_corners_in_every_pose` and
/// `a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim`
/// (too much).
const LEAN: f64 = 2.0;

/// **Where a touching split of two cells cuts `cell` of `root` on the axis it
/// halves**: at the line on that axis of one of the face's reflex
/// chart corners the cell holds, inside it or on a side that line
/// crosses ([`injective::corner_cut`]); else at the near bound of a line
/// whose enclosure the cell ends in ([`injective::line_cut`]); and at the
/// midpoint where there is neither, or it does not strictly split the
/// cell.
///
/// No presentation reads a cell with a reflex corner strictly inside:
/// the face's part of it is the cell less a quadrant
/// ([`injective`]'s `sides_are_the_faces`), and halving almost never
/// puts the corner on a side. Cut at the corner's line, the cell's two
/// halves each hold it on their common side, where the open-side
/// reading presents them. One axis only: cut on both, the corner is at
/// the four quarters' common corner, and each quarter holds the face
/// opposite it across a vertex alone. A corner on a side is cut across
/// it the same way, at its line on the axis halving takes; a later split
/// of a half may cut it again on the other axis, as a cell is halved.
/// The axis is the one halving would take ([`Axes::Metric`]).
///
/// Where it holds no such corner, at [`shared_cut`]'s place where there
/// is one, `shared` the cell's face's edges the pair is near; else, where
/// the cell ends inside a chart line's enclosure off the face, at that
/// line's near bound ([`injective::line_cut`]).
fn cut_at<T: Real>(
    cell: Cell,
    root: &Window<'_, T>,
    axis: Axis,
    shared: Option<(&[usize], f64)>,
) -> f64 {
    let (lo, hi) = cell.along(axis);
    injective::corner_cut(&root.boundary, &root.surface, axis, (cell.u, cell.v))
        .filter(|&at| lo < at && at < hi)
        .or_else(|| {
            let (shared, band) = shared?;
            shared_cut(cell, root, axis, shared, band)
        })
        .or_else(|| {
            injective::line_cut(&root.boundary, &root.surface, axis, (cell.u, cell.v))
                .filter(|&at| lo < at && at < hi)
        })
        .unwrap_or_else(|| geom::mid_param(lo, hi))
}

/// **Where a touching cell halved across one line of `shared`, the
/// cell's face's edges the pair is near, is cut**: [`SHARED_TURN`] from
/// that line ([`injective::shared_line`]), toward the cell's far end, the
/// cell's turn along the axis ([`turn_along`]) read as even along it;
/// `None` where the cell holds no such line or two, turns under
/// [`TURN_FLOOR`], runs [`SHARED_SPAN`] `band`s or more across the axis,
/// or the cut does not land strictly inside it. Each part keeps at most
/// `5/6` of the cell: `3π/8` of a turn between the floor and a whole
/// turn.
///
/// Its case is a thin tube's two halves sharing both seams. Across its
/// two seams a half's quarter cell holds one, and halved at its middle
/// it leaves an eighth beside that seam and one off it. The departure
/// reads a pair under the plane through the seams, and the seamless
/// eighth stands off it by `r·sin(π/4)` on a tube of minor radius `r`,
/// within the band below `√2` bands, where no length along the tube
/// changes it. Cut here, the part off the seam stands `r·sin(3π/8)`,
/// about `0.92 r`, off the plane, and the seam's part turns under the
/// floor, so it is not cut across again.
fn shared_cut<T: Real>(
    cell: Cell,
    root: &Window<'_, T>,
    axis: Axis,
    shared: &[usize],
    band: f64,
) -> Option<f64> {
    let (lo, hi) = cell.along(axis);
    let line = injective::shared_line(
        &root.boundary,
        &root.surface,
        axis,
        (cell.u, cell.v),
        shared,
    )?;
    let turn = turn_along(cell, root, axis);
    if !(TURN_FLOOR..).contains(&turn)
        || !(0.0..SHARED_SPAN * band).contains(&span_along(cell, root, axis))
    {
        return None;
    }
    let reach = SHARED_TURN / turn * (hi - lo);
    let at = if line - lo < hi - line {
        line + reach
    } else {
        line - reach
    };
    (lo < at && at < hi).then_some(at)
}

/// **How far a cell runs across its axis**, in model units: the distance
/// between its points at the axis's two ends, at the middle of the other
/// axis ([`shared_cut`]).
fn span_along<T: Real>(cell: Cell, root: &Window<'_, T>, axis: Axis) -> f64 {
    let (lo, hi) = cell.along(axis);
    let across = cell.along(axis.other());
    let at = geom::mid_param(across.0, across.1);
    let [p, q] = [lo, hi].map(|t| match axis {
        Axis::U => root.surface.point_jet(t, at).point,
        Axis::V => root.surface.point_jet(at, t).point,
    });
    let d = [p.x - q.x, p.y - q.y, p.z - q.z].map(mid_of);
    (d[0].powi(2) + d[1].powi(2) + d[2].powi(2)).sqrt()
}

/// **How many bands a cell may run across its axis** for [`shared_cut`]
/// to cut it off its middle ([`span_along`]). A cell turning `θ` over an
/// arc of radius `r` runs `2r·sin(θ/2)` across, and halved at its middle
/// it leaves its far half about `r·sin(θ/2)` off the plane through the
/// shared line. Past four bands across, that far half stands two bands
/// off the plane, which the departure reads, so the middle cut serves.
/// On the bore ladder the quarter cells run `√2` times the radius, under
/// `2.2` bands. Cells many bands across keep their middle cuts, as the
/// narrow sector of a thin rod and the bracket's fillet bands need
/// (`sweep`'s `a_narrow_sector_of_a_thin_rod_holds_cheaply_as_built_and_holds_turned`,
/// `the_bracket_a_hair_short_of_its_bands_crossing_is_embedded_as_built_and_placed`).
const SHARED_SPAN: f64 = 4.0;

/// **How far a cell's part beside a shared line turns** ([`shared_cut`]),
/// in radians: three eighths of a half turn. Its seam part's departure
/// reads the sines it leaves the seams' plane at, least at its far end,
/// so a part turning near the floor reads its pair with its partner's
/// seam part too weakly to part them, and the part off the seam stands
/// `r` times the sine of this off the plane. On the bore ladder of minor
/// radius `1.15` and `1.38` bands, a part turning `55°` or `60°` leaves the
/// first refused for the part off the seam, one turning `79°`, just
/// short of the floor, refuses the second for the seam pair, and `63.4°`
/// and `67°` read both.
const SHARED_TURN: f64 = 3.0 * core::f64::consts::FRAC_PI_8;

/// [`split`], with the cell chosen by `refine`: the side a smaller cell
/// would help, or one that names an axis where it would help both
/// ([`injective::Outcome::Split`]), halved within
/// [`LEAN`] and while its cell bisects, on the axis its reading names
/// where it names one; else the cell with the larger enclosure, on the
/// axis `axes` chooses. A named axis that does not bisect its cell goes
/// to that fallback, the larger cell, which may be the leaned cell
/// itself, then on its own default axis. A cell at the depth budget
/// `budget` is refused, not moved to the other cell ([`halves`]). A side
/// whose face is bounded by one closed edge, and whose cell is one to be
/// presented ([`Refine::disc`]), is halved past [`LEAN`]. `near`, a touching
/// pair's shared features and its band,
/// places a cut ([`shared_cut`]).
fn split_by<T: Real>(
    pair: CellPair,
    x: &Window<'_, T>,
    y: &Window<'_, T>,
    axes: Axes,
    refine: Option<Refine>,
    near: Option<(&Near, f64)>,
    budget: DepthLimit,
) -> Result<(CellPair, CellPair), Uncut> {
    let da = diameter(&cell_box(&pair.a.enc));
    let db = diameter(&cell_box(&pair.b.enc));
    // `total_cmp` so the choice stays total on a poison diameter;
    // strictly-greater keeps the tie on the first cell.
    let larger_b = db.total_cmp(&da) == core::cmp::Ordering::Greater;
    let leaned = refine.filter(|r| {
        let (failed, other) = match r.side {
            Which::First => (da, db),
            Which::Second => (db, da),
        };
        r.disc || failed * LEAN >= other
    });
    // A named axis decides nothing but cost.
    let halve = |split_b: bool, named: Option<Axis>| -> Result<(CellPair, CellPair), Uncut> {
        let (cell, root) = if split_b { (pair.b, y) } else { (pair.a, x) };
        let axis = splittable(
            (cell.u, cell.v),
            named.unwrap_or_else(|| split_axis(cell, root, axes)),
        );
        let at = match axes {
            Axes::Metric => {
                let shared = near.map(|(n, band)| (n.side(split_b), band));
                cut_at(
                    cell,
                    root,
                    axis,
                    shared.as_ref().map(|(s, band)| (s.as_slice(), *band)),
                )
            }
            Axes::Relative => {
                let (lo, hi) = cell.along(axis);
                geom::mid_param(lo, hi)
            }
        };
        let [first, second] = halves(cell, root, axis, at, budget)?;
        let depth = pair.depth + 1;
        let of = |c: Cell| CellPair {
            a: if split_b { pair.a } else { c },
            b: if split_b { c } else { pair.b },
            depth,
            fresh: false,
        };
        Ok((of(first), of(second)))
    };
    match leaned {
        Some(r) => match halve(r.side == Which::Second, r.axis) {
            Err(Uncut::Grid) => halve(larger_b, None),
            made => made,
        },
        None => halve(larger_b, None),
    }
}

/// **A cell paired with itself, split**: the cell halved on the axis the
/// touching rule takes ([`Axes::Metric`]), and the three pairs of its
/// halves — each against itself and the two against each other. Refused
/// as [`halves`] refuses.
fn split_self<T: Real>(
    pair: CellPair,
    w: &Window<'_, T>,
    budget: DepthLimit,
) -> Result<[CellPair; 3], Uncut> {
    let cell = pair.a;
    let axis = splittable((cell.u, cell.v), split_axis(cell, w, Axes::Metric));
    let (lo, hi) = cell.along(axis);
    let [p, q] = halves(cell, w, axis, geom::mid_param(lo, hi), budget)?;
    let depth = pair.depth + 1;
    let of = |a, b| CellPair {
        a,
        b,
        depth,
        fresh: false,
    };
    Ok([of(p, p), of(p, q), of(q, q)])
}

/// Why a split made no children.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Uncut {
    /// The cell is at the depth budget ([`at_depth_budget`]).
    Depth,
    /// The cut does not land strictly inside the cell: the `f64` grid
    /// is the bound.
    Grid,
}

/// **`cell` of `root` cut on `axis` at `at`**: its two parts, or why
/// there are none ([`cut`]). Every split of the walk cuts its cell here.
fn halves<T: Real>(
    cell: Cell,
    root: &Window<'_, T>,
    axis: Axis,
    at: f64,
    budget: DepthLimit,
) -> Result<[Cell; 2], Uncut> {
    cut((cell.u, cell.v), cell.cuts, axis, at, budget.of(&cell)).map(|parts| {
        parts.map(|(u, v)| Cell {
            cuts: cell.cuts + 1,
            ..Cell::on(root, u, v)
        })
    })
}

/// A cell's `u` and `v` ranges, or a window's.
type Rect = ((f64, f64), (f64, f64));

/// **The cell `u × v`, made by `cuts` cuts, cut on `axis` at `at`**: its
/// two parts, or why there are none. The budget, where it has one, is read
/// first ([`at_depth_budget`]): a cell at the depth budget is [`Uncut::Depth`]
/// wherever the cut would land. Then the grid: `at` not strictly inside the
/// cell is [`Uncut::Grid`], so no cut makes an empty part and a copy of the
/// cell. Each part costs one cut, wherever the cut fell: a sliver a
/// line's cut leaves may be cut along its length as often as its sibling.
fn cut(
    (u, v): Rect,
    cuts: u32,
    axis: Axis,
    at: f64,
    budget: Option<u32>,
) -> Result<[Rect; 2], Uncut> {
    if budget.is_some_and(|budget| at_depth_budget(cuts, budget)) {
        return Err(Uncut::Depth);
    }
    let (lo, hi) = match axis {
        Axis::U => u,
        Axis::V => v,
    };
    if !(lo < at && at < hi) {
        return Err(Uncut::Grid);
    }
    Ok(match axis {
        Axis::V => [(u, (lo, at)), (u, (at, hi))],
        Axis::U => [((lo, at), v), ((at, hi), v)],
    })
}

/// The share of a window's span `(rlo, rhi)` that `(lo, hi)` takes on
/// one axis; `None` where the window spans no width there. Read by
/// [`Cell::relative`] as `0`, never the axis halved.
fn share((lo, hi): (f64, f64), (rlo, rhi): (f64, f64)) -> Option<f64> {
    (rhi > rlo).then(|| (hi - lo) / (rhi - rlo))
}

/// **Whether a cell made by `cuts` cuts is at the depth budget `budget`**
/// ([`Budgets::max_cell_depth`]): the count of the cuts on both axes that
/// made it from its window, the cell's own, so one cell's cuts do not
/// spend its partner's. The one predicate both the split ([`cut`]) and
/// the walk's probe read.
const fn at_depth_budget(cuts: u32, budget: u32) -> bool {
    cuts >= budget
}

// ------------------------------------------------------ the lane door

/// **The engine's door, as a value the document layer takes rather
/// than a trait a scalar implements**: [`crate::QuadLane`]'s shape, for
/// its reason. The layers above it stay generic over every evaluation
/// scalar and read the measure door off
/// [`crate::AtRestPolicy::clearance_lane`], the per-scalar policy home,
/// refusing typed where it answers `None`; the verdict door
/// ([`embedded`]) holds one at every scalar with certification rights.
///
/// Holding one is the statement that the scalar may certify: the one
/// constructor ([`ClearanceLane::certified`]) is bounded on
/// [`CertifiedBounds`], since the lane holds the one crossing every
/// stored value enters the engine through, [`Interval::from_certified`]
/// (this module's header). The doors it holds take that crossing
/// themselves, and a verifier reads a candidate's carriers already
/// crossed ([`Candidate::enclosure`]), so no caller spells a lift. A
/// scalar that does not certify has no such type ([`crate::QuadLane`]'s
/// paragraph):
///
/// ```compile_fail,E0277
/// use geom_core::Dual64;
/// use topo::ClearanceLane;
/// let _ = ClearanceLane::<Dual64>::certified();
/// ```
#[derive(Clone, Copy)]
#[allow(clippy::type_complexity)]
pub struct ClearanceLane<T: geom_core::Certifies> {
    /// [`Side::windows`], its cells named by the ties given
    /// (`wiring_rows` pins the pointer).
    windows: for<'b> fn(
        &Side<'b, T>,
        Which,
        Option<&RigidMotion<T>>,
        &PointTies<T>,
    ) -> Result<Windows<'b, T>, EngineRefusal>,
    /// [`Sweep::run`], with the verifier's witness kept by the caller
    /// ([`ClearanceLane::sweep`]).
    bound_sweep: fn(
        &Sweep,
        AtStall,
        &Windows<'_, T>,
        &Windows<'_, T>,
        bool,
        &mut dyn FnMut(Candidate<'_, '_, T>) -> Result<(), String>,
    ) -> BoundReport<()>,
    /// [`Candidate::on_face_stations`].
    face_stations: fn(Candidate<'_, '_, T>) -> (Stations, Stations),
    /// Windows with tier 3's facts crossed onto each face's boundary
    /// ([`Windows::reading`]).
    verdict_facts: for<'b> fn(Windows<'b, T>, &crate::Tier3Facts<T>) -> Windows<'b, T>,
    /// Tier 3's local battery, run over a bare body now
    /// ([`crate::geometric`]).
    battery: for<'b> fn(
        &'b Body<T>,
        geom_core::Tol,
    ) -> Result<crate::Geometric<'b, T>, crate::NotFinished>,
}

// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs); no bracket of T is branched on
impl<
    T: geom_core::Certifies + CertifiedBounds + crate::props::AtRestPolicy + geom_brep::ScalarLanes,
> ClearanceLane<T>
{
    /// The certified engine: the whole inventory of this door, and the
    /// only constructor there is.
    #[must_use]
    pub const fn certified() -> Self {
        Self {
            windows: Self::windows_of,
            bound_sweep: Self::sweep_of,
            face_stations: Self::stations_of,
            verdict_facts: Self::facts_of,
            battery: Self::battery_of,
        }
    }

    fn battery_of(
        body: &Body<T>,
        tol: geom_core::Tol,
    ) -> Result<crate::Geometric<'_, T>, crate::NotFinished> {
        crate::geometric(body, tol).map_err(crate::NotFinished::new)
    }

    fn facts_of<'b>(windows: Windows<'b, T>, kept: &crate::Tier3Facts<T>) -> Windows<'b, T> {
        windows.reading(kept)
    }

    fn windows_of<'b>(
        side: &Side<'b, T>,
        which: Which,
        at: Option<&RigidMotion<T>>,
        ties: &PointTies<T>,
    ) -> Result<Windows<'b, T>, EngineRefusal> {
        side.windows_tied(which, at, ties)
    }

    /// [`ClearanceLaneOf::windows`] with the cells named by `of`'s ties,
    /// point keys and records both: the at-rest gate's ask.
    fn windows_tied<'b>(
        self,
        side: &Side<'b, T>,
        of: &crate::Geometric<'b, T>,
    ) -> Result<Windows<'b, T>, EngineRefusal> {
        let ties = PointTies::of_tied(side.body, of.facts().record_ties());
        (self.windows)(side, Which::First, None, &ties)
    }

    fn sweep_of(
        sweep: &Sweep,
        at_stall: AtStall,
        wa: &Windows<'_, T>,
        wb: &Windows<'_, T>,
        same_body: bool,
        verify: &mut dyn FnMut(Candidate<'_, '_, T>) -> Result<(), String>,
    ) -> BoundReport<()>
    where
        T: geom_brep::ScalarLanes,
    {
        sweep.run_at(at_stall, wa, wb, same_body, verify)
    }

    fn stations_of(candidate: Candidate<'_, '_, T>) -> (Stations, Stations)
    where
        T: geom_brep::ScalarLanes,
    {
        candidate.on_face_stations()
    }
}

/// **A [`ClearanceLane`] as a pass that runs at every scalar holds it**:
/// the lane at a scalar that certifies, [`geom_core::NoLane`] (no
/// values) at one that does not (`geom-core` README, DL5.3). Sealed ([`crate::RegionLaneOf`]'s
/// seal); every method is written out below, so the seal is what
/// refuses it:
///
/// ```compile_fail,E0277
/// use geom_core::RigidMotion;
/// use topo::clearance::{
///     AtStall, BoundReport, Candidate, EngineRefusal, Side, Stations, Sweep, Which, Windows,
/// };
/// #[derive(Clone, Copy)]
/// struct Mine;
/// impl topo::ClearanceLaneOf<f64> for Mine {
///     fn windows<'b>(self, _s: &Side<'b, f64>, _w: Which) -> Result<Windows<'b, f64>, EngineRefusal> {
///         unimplemented!()
///     }
///     fn windows_at<'b>(
///         self,
///         _s: &Side<'b, f64>,
///         _w: Which,
///         _at: Option<&RigidMotion<f64>>,
///     ) -> Result<Windows<'b, f64>, EngineRefusal> {
///         unimplemented!()
///     }
///     fn sweep_at<W>(
///         self,
///         _sweep: &Sweep,
///         _at_stall: AtStall,
///         _wa: &Windows<'_, f64>,
///         _wb: &Windows<'_, f64>,
///         _same_body: bool,
///         _verify: impl FnMut(Candidate<'_, '_, f64>) -> Result<W, String>,
///     ) -> BoundReport<W> {
///         unimplemented!()
///     }
///     fn on_face_stations(self, _c: Candidate<'_, '_, f64>) -> (Stations, Stations) {
///         unimplemented!()
///     }
///     fn reading<'b>(
///         self,
///         _windows: Windows<'b, f64>,
///         _of: &topo::Geometric<'b, f64>,
///     ) -> Result<Windows<'b, f64>, topo::NotFinished> {
///         unimplemented!()
///     }
///     fn battery<'b>(
///         self,
///         _body: &'b topo::Body<f64>,
///         _tol: geom_core::Tol,
///     ) -> Result<topo::Geometric<'b, f64>, topo::NotFinished> {
///         unimplemented!()
///     }
/// }
/// ```
pub trait ClearanceLaneOf<T: Decide>: crate::lane_seal::Sealed + Copy + Send + Sync {
    /// A side's windows in its own frame.
    ///
    /// # Errors
    /// The lane's own.
    fn windows<'b>(self, side: &Side<'b, T>, which: Which)
    -> Result<Windows<'b, T>, EngineRefusal>;

    /// A side's windows moved by `at`.
    ///
    /// # Errors
    /// The lane's own.
    fn windows_at<'b>(
        self,
        side: &Side<'b, T>,
        which: Which,
        at: Option<&RigidMotion<T>>,
    ) -> Result<Windows<'b, T>, EngineRefusal>;

    /// The bound sweep of two sides' windows, `verify` asked of each
    /// candidate; the first `Ok` per question is kept. A share-nothing
    /// pair's stalled bracket refuses ([`AtStall::Refuses`]).
    fn sweep<W>(
        self,
        sweep: &Sweep,
        wa: &Windows<'_, T>,
        wb: &Windows<'_, T>,
        same_body: bool,
        verify: impl FnMut(Candidate<'_, '_, T>) -> Result<W, String>,
    ) -> BoundReport<W> {
        self.sweep_at(sweep, AtStall::Refuses, wa, wb, same_body, verify)
    }

    /// [`Self::sweep`] under the stall policy `at_stall`.
    fn sweep_at<W>(
        self,
        sweep: &Sweep,
        at_stall: AtStall,
        wa: &Windows<'_, T>,
        wb: &Windows<'_, T>,
        same_body: bool,
        verify: impl FnMut(Candidate<'_, '_, T>) -> Result<W, String>,
    ) -> BoundReport<W>;

    /// A candidate's stations on its two faces.
    fn on_face_stations(self, candidate: Candidate<'_, '_, T>) -> (Stations, Stations);

    /// **`bare`, windows read off `of`'s body, carrying tier 3's facts
    /// on it**: what the strict question over one body subdivides. A
    /// touching pair of windows that carry none refuses typed.
    fn reading<'b>(self, bare: Windows<'b, T>, of: &crate::Geometric<'b, T>) -> Windows<'b, T>;

    /// **The verdict [`Self::reading`] takes, for a caller that holds
    /// `body` bare**: tier 3's local battery, run over it now
    /// ([`crate::geometric`]). Each call runs the battery whole; a
    /// caller with several sets of windows on one body runs it once and
    /// hands each the one verdict.
    ///
    /// # Errors
    ///
    /// The battery's findings, where it refuses `body`.
    fn battery<'b>(
        self,
        body: &'b Body<T>,
        tol: geom_core::Tol,
    ) -> Result<crate::Geometric<'b, T>, crate::NotFinished>;
}

impl<T: geom_core::Certifies> ClearanceLaneOf<T> for ClearanceLane<T> {
    fn windows<'b>(
        self,
        side: &Side<'b, T>,
        which: Which,
    ) -> Result<Windows<'b, T>, EngineRefusal> {
        (self.windows)(side, which, None, &PointTies::of(side.body))
    }

    fn windows_at<'b>(
        self,
        side: &Side<'b, T>,
        which: Which,
        at: Option<&RigidMotion<T>>,
    ) -> Result<Windows<'b, T>, EngineRefusal> {
        (self.windows)(side, which, at, &PointTies::of(side.body))
    }

    fn sweep_at<W>(
        self,
        sweep: &Sweep,
        at_stall: AtStall,
        wa: &Windows<'_, T>,
        wb: &Windows<'_, T>,
        same_body: bool,
        mut verify: impl FnMut(Candidate<'_, '_, T>) -> Result<W, String>,
    ) -> BoundReport<W> {
        // The sweep keeps the first `Ok` per question, so the two
        // questions' witnesses are kept apart here.
        let (mut violation, mut within) = (None, None);
        let report = (self.bound_sweep)(sweep, at_stall, wa, wb, same_body, &mut |candidate| {
            let ask = candidate.ask();
            verify(candidate).map(|w| match ask {
                Ask::Below { .. } => violation = Some(w),
                Ask::Within { .. } => {
                    within.get_or_insert(w);
                }
            })
        });
        let verdict = match report.verdict {
            BoundVerdict::Holds => BoundVerdict::Holds,
            BoundVerdict::Exceeded => BoundVerdict::Exceeded,
            BoundVerdict::Refused(r) => BoundVerdict::Refused(r),
            BoundVerdict::Crossed(p) => BoundVerdict::Crossed(p),
            BoundVerdict::Violated(()) => BoundVerdict::Violated(
                violation.unwrap_or_else(|| unreachable!("the sweep stops at the verifier's `Ok`")),
            ),
            BoundVerdict::Within(()) => {
                BoundVerdict::Within(within.unwrap_or_else(|| {
                    unreachable!("an upper bound's proof is the verifier's `Ok`")
                }))
            }
        };
        BoundReport {
            verdict,
            receipt: report.receipt,
            widths: report.widths,
            across: report.across,
            cornered: report.cornered,
            decided: report.decided,
        }
    }

    fn on_face_stations(self, candidate: Candidate<'_, '_, T>) -> (Stations, Stations) {
        (self.face_stations)(candidate)
    }

    fn reading<'b>(self, bare: Windows<'b, T>, of: &crate::Geometric<'b, T>) -> Windows<'b, T> {
        (self.verdict_facts)(bare, of.facts())
    }

    fn battery<'b>(
        self,
        body: &'b Body<T>,
        tol: geom_core::Tol,
    ) -> Result<crate::Geometric<'b, T>, crate::NotFinished> {
        (self.battery)(body, tol)
    }
}

impl<T: Decide> ClearanceLaneOf<T> for geom_core::NoLane {
    fn windows<'b>(
        self,
        _side: &Side<'b, T>,
        _which: Which,
    ) -> Result<Windows<'b, T>, EngineRefusal> {
        match self {}
    }

    fn windows_at<'b>(
        self,
        _side: &Side<'b, T>,
        _which: Which,
        _at: Option<&RigidMotion<T>>,
    ) -> Result<Windows<'b, T>, EngineRefusal> {
        match self {}
    }

    fn sweep_at<W>(
        self,
        _sweep: &Sweep,
        _at_stall: AtStall,
        _wa: &Windows<'_, T>,
        _wb: &Windows<'_, T>,
        _same_body: bool,
        _verify: impl FnMut(Candidate<'_, '_, T>) -> Result<W, String>,
    ) -> BoundReport<W> {
        match self {}
    }

    fn on_face_stations(self, _candidate: Candidate<'_, '_, T>) -> (Stations, Stations) {
        match self {}
    }

    fn reading<'b>(
        self,
        _windows: Windows<'b, T>,
        _of: &crate::Geometric<'b, T>,
    ) -> Windows<'b, T> {
        match self {}
    }

    fn battery<'b>(
        self,
        _body: &'b Body<T>,
        _tol: geom_core::Tol,
    ) -> Result<crate::Geometric<'b, T>, crate::NotFinished> {
        match self {}
    }
}

/// **The width that blocked a refusal of the injectivity question**
/// ([`blocking_width`]): what would answer it.
///
/// **Not carried to the façade's curated list, by decision**
/// (`scripts/payload-rung-sweep.py` names this rung, and its
/// disposition table cites this paragraph). A Rust caller names and
/// matches it through `pncad::topo`; what the prelude would add is the
/// CUR3 matchability row over a new payload and a Python word for which
/// width blocked, both the façade crate's to write. The falsifier is a
/// Python caller that must choose between narrowing the parameter box
/// and reporting a kernel limit without reading the sentence's
/// recourse; when the façade carries it, delete this paragraph and the
/// disposition row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockingWidth {
    /// The family's: a stored point of the body is held wider than the
    /// band at its scalar, so a narrower parameter box answers it.
    Family,
    /// The cell's: every stored point of the body reads within the band,
    /// so a finer cell or a larger budget answers it.
    Cell,
}

/// **Which width blocked a refusal of `body`'s injectivity question**:
/// the family's where a vertex's coordinate, crossed into the engine
/// ([`Interval::from_certified`]), is wider than the band's escalation
/// threshold, and the cell's otherwise. At a point scalar every vertex is
/// a point, so the cell's.
pub fn blocking_width<T: CertifiedBounds>(body: &Body<T>, band: Band) -> BlockingWidth {
    let wide = |x: T| {
        // One that does not certify has no width within the band.
        !Interval::from_certified(x)
            .ends()
            .is_some_and(|i| i.hi() - i.lo() <= band.escalate())
    };
    if body
        .points()
        .any(|(_, p)| wide(p.x) || wide(p.y) || wide(p.z))
    {
        BlockingWidth::Family
    } else {
        BlockingWidth::Cell
    }
}

/// **What the verdict door answers** ([`embedded`]): the yes and the no
/// of E7's self-intersection question, and the typed refusal that is
/// neither.
#[derive(Debug, Clone, PartialEq)]
pub enum Embedding {
    /// Every pair of the scope's faces, each face against itself
    /// included, is certified apart off the cells of M it shares.
    Embedded,
    /// The boundary is not injective, with a witness ([`Crossing`]): two
    /// points of pieces that do not meet, decided within ε of each other
    /// (a coincidence; a separation in the band is declined, and two faces
    /// that share an edge or a vertex are never told one, since distance
    /// only clears their pairs), or a pair of cells shown to cross by a change of side
    /// ([`SideChange`]).
    Crosses(Crossing),
    /// The engine could not certify the scope embedded: never read as
    /// [`Self::Embedded`].
    Refused(EngineRefusal),
}

/// **A verified self-intersection**: the verdict door's witness.
#[derive(Debug, Clone, PartialEq)]
pub enum Crossing {
    /// Two points of pieces that do not meet, decided within ε of each
    /// other: the verifier's.
    Coincidence {
        /// The face holding the first point, then the face holding the
        /// second: the same face when one face folds through itself.
        faces: (FaceKey, FaceKey),
        /// The two points, each as a `(u, v)` of its face's stored chart.
        stations: [(f64, f64); 2],
        /// How far apart the two points are at most, in metres: the
        /// upper end of the separation decided not strictly positive at
        /// `ClearanceRead::SelfGap`.
        distance: f64,
    },
    /// A path of one face through another, shown by a change of side:
    /// the walk's ([`SideChange`]).
    SideChange(Box<SideChange>),
}

impl Crossing {
    /// The two faces the witness names: the coincidence's, or the face
    /// whose path crosses and the face it crosses.
    #[must_use]
    pub fn faces(&self) -> (FaceKey, FaceKey) {
        match self {
            Self::Coincidence { faces, .. } => *faces,
            Self::SideChange(p) => p.faces,
        }
    }
}

/// **Two cells shown to cross** (`[topology.tiers]`): a path in one
/// face's cell from one side of the other face's carrier to the other,
/// each side decided past the band, the path's cell inside its face, and
/// every point where the path can meet that carrier inside the other
/// face.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SideChange {
    /// The face whose path crosses, then the face it crosses.
    pub faces: (FaceKey, FaceKey),
    /// The path's two ends, each a `(u, v)` of the first face's chart.
    pub path: [(f64, f64); 2],
    /// The other face's carrier's signed distance at each end, metres:
    /// its end nearest zero, past the band, the first positive and the
    /// second negative.
    pub distances: [f64; 2],
    /// Where it crosses: a rectangle of the second face's chart holding
    /// every point where the path can meet its carrier, decided inside
    /// the face.
    pub at: ((f64, f64), (f64, f64)),
    /// The same points in space: a box, its low corner then its high
    /// one, holding every point of the path that can meet the carrier.
    pub place: [[f64; 3]; 2],
}

/// [`embedded`]'s answer and the cells it rests on.
#[derive(Debug, Clone, PartialEq)]
pub struct EmbeddingReport {
    /// The verdict.
    pub verdict: Embedding,
    /// The sweep's counting receipt.
    pub receipt: CellReceipt,
}

/// **The verdict door**: whether `side`'s faces, one body's, are
/// embedded off what they share — E7's self-intersection question, every
/// face against every face and itself, at the strict bound.
///
/// A function bounded on certification rights, not a per-scalar
/// `Option`: it answers at every scalar that may certify (`f64`,
/// `Probe`, `Interval`, and `Sym` over each), each through the lane's
/// one crossing ([`ClearanceLane`]), so `Sym<f64>` answers as `f64`
/// does, through the crossing `Sym<Interval>` takes. A dual cannot name
/// it:
///
/// ```compile_fail,E0277
/// use geom_core::Dual64;
/// let _ = topo::clearance::embedded::<Dual64>;
/// ```
///
/// The minimum-clearance measure is the other door
/// ([`crate::AtRestPolicy::clearance_lane`]): a point build finds a near
/// pair there, not a verdict, so it answers `None` at a point scalar.
/// A yes or no needs no box: a crossing at one point of the family is a
/// crossing.
///
/// **The witness is the verifier's own**: of the stations the engine
/// places on the two faces, the pair whose separation, read on the
/// candidate's carriers ([`Candidate::enclosure`]), is least at its
/// upper end, decided `Zero` at the strict site: at most ε apart. A
/// separation in the band is neither a coincidence nor a gap, and the
/// pair is declined. A pair of one face that the face itself joins
/// within the band (`Enclosure::joins`) is one point of the boundary
/// there, so it is passed over for the next. Between two faces that
/// share an edge or a vertex, distance only clears a pair of cells: what
/// it does not clear is the certificate's: on the two cells, and on the two
/// grown to what the faces share, an edge first (`injective::strip`) or,
/// where the cells split and the faces share vertices alone, a vertex
/// after (`injective::to_vertex`). It certifies the pair, refuses it, or
/// splits it unless the pair is shown to cross by a change of side
/// (`injective::shown_to_cross`), the other witness, a [`SideChange`].
///
/// **`band` beside a verdict decided at a tolerance.** Nothing ties the
/// two: `of`'s facts carry no tolerance. Its runs are lengths, but an
/// edge's class is check 4's reading against the verdict's band (a seam
/// at one tolerance can read a crease at a tighter one the body also
/// passes at), and a singular vertex is check 6's incidence at it. So a
/// caller that asks at a band other than the verdict's tolerance's has
/// its separators barred or admitted as that tolerance classed the
/// edges; `band` is the question's own, the one every departure is held
/// against.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance verdict door,
// asking Side::windows and Sweep::run through ClearanceLane::certified; reads no bracket of T
pub fn embedded<
    T: geom_core::Certifies + CertifiedBounds + crate::props::AtRestPolicy + geom_brep::ScalarLanes,
>(
    of: &crate::Geometric<'_, T>,
    faces: Vec<FaceKey>,
    band: Band,
    budgets: Budgets,
) -> EmbeddingReport {
    embedded_asking(of, faces, Asked::Every, band, budgets)
}

/// **Which face pairs of one body's faces the embedding question asks**
/// ([`embedded_asking`]): what a finish did not carry (`[topology.tiers]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asked {
    /// Every pair, each face against itself too: no fact is carried.
    Every,
    /// None: every pair's fact is carried, and the question is not asked.
    Nothing,
    /// These pairs, each as `(lesser, greater)` and a face against itself
    /// as `(f, f)`; never empty.
    These(BTreeSet<(FaceKey, FaceKey)>),
}

/// **[`embedded`] asking only the `asked` pairs of `faces`**: the at-rest
/// gate's ask of the pairs a finish did not carry (`[topology.tiers]`). A
/// face in no asked pair is not read. Each pair is walked as it is in the
/// whole question, in the order of `faces`, and `budgets` counts only
/// these. [`Asked::Nothing`] holds, examining nothing.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the verdict door asking a named
// set of its face pairs (embedded is it over every pair), the same Side::windows and Sweep::run; reads
// no bracket of T
pub fn embedded_asking<
    T: geom_core::Certifies + CertifiedBounds + crate::props::AtRestPolicy + geom_brep::ScalarLanes,
>(
    of: &crate::Geometric<'_, T>,
    faces: Vec<FaceKey>,
    asked: Asked,
    band: Band,
    budgets: Budgets,
) -> EmbeddingReport {
    asked_at_stall(of, faces, asked, band, budgets, AtStall::Refuses)
}

/// **[`embedded_asking`] as the at-rest gate and the shell's cavity ask
/// it**: a share-nothing pair whose bracket stalls with its upper end past
/// the band is handed back to the walk ([`AtStall::Walks`]) rather than
/// refused; a bracket wholly in the band refuses as it does everywhere.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the verdict door at rest, the same
// Side::windows and Sweep::run as embedded_asking; reads no bracket of T
pub fn embedded_at_rest<
    T: geom_core::Certifies + CertifiedBounds + crate::props::AtRestPolicy + geom_brep::ScalarLanes,
>(
    of: &crate::Geometric<'_, T>,
    faces: Vec<FaceKey>,
    asked: Asked,
    band: Band,
    budgets: Budgets,
) -> EmbeddingReport {
    asked_at_stall(of, faces, asked, band, budgets, AtStall::Walks)
}

/// [`embedded_asking`] under the stall policy `at_stall`.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the verdict door's one body,
// asking Side::windows and Sweep::run through ClearanceLane::certified; reads no bracket of T
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F41): the windows' readings are the question's, whose refusal reports them"
)]
fn asked_at_stall<
    T: geom_core::Certifies + CertifiedBounds + crate::props::AtRestPolicy + geom_brep::ScalarLanes,
>(
    of: &crate::Geometric<'_, T>,
    mut faces: Vec<FaceKey>,
    asked: Asked,
    band: Band,
    budgets: Budgets,
    at_stall: AtStall,
) -> EmbeddingReport {
    let lane = ClearanceLane::<T>::certified();
    let only = match asked {
        Asked::Nothing => {
            return EmbeddingReport {
                verdict: Embedding::Embedded,
                receipt: CellReceipt::default(),
            };
        }
        Asked::Every => None,
        Asked::These(pairs) => {
            faces.retain(|f| pairs.iter().any(|&(a, b)| a == *f || b == *f));
            Some(pairs)
        }
    };
    let side = Side {
        body: of.body(),
        faces,
    };
    let windows = match k_stats::unlogged("F41", || lane.windows_tied(&side, of)) {
        Ok(windows) => {
            let windows = match only {
                Some(pairs) => windows.asking(pairs),
                None => windows,
            };
            #[cfg(debug_assertions)]
            crate::finish::count_pairs_asked(windows.pairs_asked());
            lane.reading(windows, of)
        }
        Err(refusal) => {
            return EmbeddingReport {
                verdict: Embedding::Refused(refusal),
                receipt: CellReceipt::default(),
            };
        }
    };
    swept_at_stall(&windows, band, budgets, at_stall)
}

/// [`asked_at_stall`] over windows already read: the strict sweep of them
/// against themselves and its verdict.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the verdict door's walk, asking
// Sweep::run through ClearanceLane::certified; reads no bracket of T
fn swept_at_stall<
    T: geom_core::Certifies + CertifiedBounds + crate::props::AtRestPolicy + geom_brep::ScalarLanes,
>(
    asked: &Windows<'_, T>,
    band: Band,
    budgets: Budgets,
    at_stall: AtStall,
) -> EmbeddingReport {
    let lane = ClearanceLane::<T>::certified();
    let sweep = Sweep {
        bound: ClearanceBound::StrictlyPositive,
        band,
        budgets,
    };
    let report = lane.sweep_at(&sweep, at_stall, asked, asked, true, |candidate| {
        let (faces, ask, over) = (candidate.faces(), candidate.ask(), candidate.enclosure());
        let (la, lb) = lane.on_face_stations(candidate);
        let mut pairs: Vec<([(f64, f64); 2], Interval)> = la
            .iter()
            .flat_map(|&a| lb.iter().map(move |&b| [a, b]))
            .map(|[a, b]| ([a, b], over.separation(a, b)))
            .collect();
        pairs.sort_by(|p, q| certified_hi(p.1).total_cmp(&certified_hi(q.1)));
        if pairs.is_empty() {
            return Err("no station of either cell is on its face".into());
        }
        for (stations, distance) in pairs {
            // question-mark: not-a-search — the station pairs are read in order of their
            // separation's upper end, and the strict site answers only an upper end within the
            // band's zero, so a pair it does not answer is followed by none it answers; the `?`
            // returns the closest unjoined pair's reading, the verifier's answer.
            ask.confirms(distance, band)?;
            if !over.joins(stations[0], stations[1], band) {
                return Ok(Crossing::Coincidence {
                    faces,
                    stations,
                    distance: certified_hi(distance),
                });
            }
        }
        Err(
            "every pair of stations whose separation answers, the face joins within the band"
                .into(),
        )
    });
    let verdict = match report.verdict {
        BoundVerdict::Holds => Embedding::Embedded,
        BoundVerdict::Violated(crossing) => Embedding::Crosses(crossing),
        BoundVerdict::Crossed(c) => Embedding::Crosses(Crossing::SideChange(Box::new(c))),
        BoundVerdict::Refused(refusal) => Embedding::Refused(refusal),
        BoundVerdict::Within(_) | BoundVerdict::Exceeded => {
            unreachable!("the strict question has no upper bound")
        }
    };
    EmbeddingReport {
        verdict,
        receipt: report.receipt,
    }
}

/// **[`embedded`] of `faces` with `face` read off the body moved by
/// `motion`** ([`crate::transform::transform_rigid`]), so its carrier and
/// its edges move together, and the other faces read off the body as it
/// is. The keys are the body's in both, and tier 3's facts are the unmoved
/// body's, so an edge `face` shares is still shared and keeps its class.
/// No body holds such a pair; it is a row's way to put a crossing beside
/// an edge both faces hold and tier 3 read tangent, which no body tier 3
/// passes can. `None` where the move or the windows refuse, or `faces`
/// does not hold `face`.
///
/// # Panics
///
/// Where another of `faces` shares an edge with `face` that tier 3 does not
/// class an end. A body has one curve at an edge, and a separator through
/// a shared edge holds both faces to it by the edge's key, reading no value
/// there. A face moved off such an edge can therefore read apart from a
/// face it crosses, which no body would show. Beside an end the pair is
/// read by the second-order arm alone, which reads the edge's place on the
/// separating carrier by value.
///
/// **A crossing beside a crease is not asked here.** A caller that wants one
/// asks the reading under test directly, of the pieces it signs
/// (`injective`'s `beside_apex_rows`), or builds a body whose faces share no
/// edge.
#[cfg(any(test, feature = "test-support"))]
#[allow(clippy::panic)]
pub(crate) fn embedded_with_a_face_moved(
    of: &crate::Geometric<'_, f64>,
    faces: Vec<FaceKey>,
    (face, motion): (FaceKey, RigidMotion<f64>),
    band: Band,
    budgets: Budgets,
) -> Option<EmbeddingReport> {
    let ties = PointTies::of_tied(of.body(), of.facts().record_ties());
    let moved_body = crate::transform::transform_rigid(of.body(), &motion).ok()?;
    let read = |body, faces| {
        Side { body, faces }
            .windows_tied(Which::First, None, &ties)
            .ok()
    };
    let mut windows = read(of.body(), faces)?;
    let moved = read(&moved_body, vec![face])?;
    let at = windows.of.iter().position(|w| w.face == face)?;
    windows.of[at] = moved.of.into_iter().next()?;
    let windows = windows.reading(of.facts());
    let edges = |w: &Window<'_, f64>| -> BTreeSet<EdgeKey> {
        w.boundary.edges.iter().map(|e| e.key).collect()
    };
    let own = edges(&windows.of[at]);
    for w in windows.of.iter().filter(|w| w.face != face) {
        for &edge in edges(w).intersection(&own) {
            let class = w
                .boundary
                .facts
                .as_ref()
                .and_then(|f| f.class_for_tests(edge));
            if !matches!(class, Some(crate::EdgeClass::End(_))) {
                panic!(
                    "{face:?} is moved off its edge {edge:?} with {:?}, classed {class:?}: a \
                     separator through that edge holds both faces to it unread",
                    w.face
                );
            }
        }
    }
    Some(swept_at_stall(&windows, band, budgets, AtStall::Refuses))
}

/// **Which point set a side of a clearance selects** (ERROR-DESIGN E3):
/// a body reference its material, a face reference its face alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Selects {
    /// The body's material: what its shells bound, with the shells.
    Material,
    /// The faces in scope, and nothing they bound.
    Faces,
}

/// **A piece of one side lying in the other side's material**
/// ([`buried`]): the two point sets share this point, so the clearance
/// between them is 0.
#[derive(Debug, Clone, Copy)]
pub struct Buried {
    /// The side the piece is of; the material it lies in is the other's.
    pub side: Which,
    /// The face of the piece the point is on.
    pub face: FaceKey,
    /// The point, a vertex of that face, in the question's frame.
    pub point: Point3<f64>,
}

/// **Whether a piece of one side lies in the material the other side
/// selects** (ERROR-DESIGN E3), asked of two sides whose faces the sweep
/// has certified apart: every face pair of the two scopes clear of each
/// other by more than 0, at every realization of `lane`. A piece is a
/// shell of a side that selects [`Selects::Material`], or one face in
/// scope of a side that selects [`Selects::Faces`]; the first piece
/// found inside is the answer.
///
/// **Why the pieces decide it.** Two point sets that share a point share
/// one on a boundary: their intersection is compact, and its boundary
/// lies on the two sets' boundaries (a face set is its own boundary).
/// That point is on a piece of one side and in the other's point set;
/// the boundaries being apart, it is in the other's material, which only
/// a side selecting its material has. So the sets meet exactly where a
/// piece of one side meets the other side's material.
///
/// **Why one point decides a piece.** A piece is connected, and it
/// misses the other side's boundary, so it lies wholly inside or wholly
/// outside that material. A piece a vertex of which lies past the
/// other's face reaches ([`FaceReach`](crate::solid_contain::FaceReach)) is
/// outside it; this gate reads `lane`, so it holds at every realization
/// and asks for no rebuild. A shell that is not one component is
/// outside only where every face of it has a vertex and every vertex is
/// past: then each component has one.
///
/// **The door.** A piece the gate leaves nested has one vertex read by
/// the containment door ([`point_in_solid_faces`](crate::point_in_solid_faces))
/// on `rebuild`, the `f64` body at one realization of `lane`; the faces
/// being apart at every realization, a piece's side of the other's
/// boundary is the same at each, so that one reading holds for all.
/// `rebuild` is asked only once a piece is nested, and the pieces are
/// matched across the two by their faces' keys.
///
/// The two sides are seated in one frame. Two seats of one body are
/// the self-clearance, whose material is not asked; a caller does not
/// ask this of them.
///
/// # Errors
///
/// [`EngineRefusal::MaterialUnread`], naming the side and face of a
/// nested piece, and only where no piece is buried: `rebuild`'s own
/// refusal, a piece the rebuild does not hold, a piece with no vertex,
/// a shell that is not one component, a point the motion between the
/// seats does not map, a vertex the door reads on the other's boundary
/// (which the certificate excludes), and the door's own refusal. A face
/// of a scope that is not in its body refuses wherever it stands.
pub fn buried<'r, T: geom_brep::ScalarLanes>(
    lane: [(crate::Seat<'_, T>, &[FaceKey], Selects); 2],
    rebuild: impl FnOnce() -> Result<[crate::Seat<'r, f64>; 2], String>,
    band: Band,
    tol: geom_core::Tol,
) -> Result<Option<Buried>, EngineRefusal> {
    let nested = nested_pieces(lane, band)?;
    let Some(&(side, first)) = nested.first() else {
        return Ok(None);
    };
    let [rx, ry] = rebuild().map_err(|what| EngineRefusal::MaterialUnread {
        side,
        face: Some(first),
        what,
    })?;
    let read = [(rx, lane[0].1, lane[0].2), (ry, lane[1].1, lane[1].2)];
    let mut unread = None;
    let mut material = [None, None];
    for (x, first) in nested {
        let y = x.other();
        let refused = |face, what: String| EngineRefusal::MaterialUnread {
            side: x,
            face,
            what,
        };
        let ((from, scope, selects), (into, ..)) = (x.of(read), y.of(read));
        let held = into.body();
        let piece = pieces(from.body(), scope, selects)
            .into_iter()
            .find(|p| p.as_ref().is_ok_and(|p| p.faces.contains(&first)));
        let answer = (|| {
            let Some(Ok(piece)) = piece else {
                return Err(refused(
                    Some(first),
                    "the f64 rebuild holds no such piece".to_owned(),
                ));
            };
            if !piece.connected {
                return Err(refused(
                    Some(first),
                    "a shell of it is not one component across its edges".to_owned(),
                ));
            }
            let Some(&(face, p)) = piece.vertices.first() else {
                return Err(refused(
                    Some(first),
                    "the piece has no vertex to read".to_owned(),
                ));
            };
            let q = into
                .into_own(from.point(p))
                .map_err(|e| refused(Some(face), format!("{e:?}")))?;
            let at = &mut material[usize::from(y == Which::Second)];
            if at.is_none() {
                *at = Some(
                    crate::BodyMaterial::of(held)
                        .map_err(|e| refused(Some(face), e.to_string()))?,
                );
            }
            let material = at.as_ref().unwrap_or_else(|| unreachable!("read above"));
            match material.place(q, band, tol) {
                Ok(crate::SolidContainment::In) => Ok(Some(Buried {
                    side: x,
                    face,
                    point: from.point(p),
                })),
                Ok(crate::SolidContainment::Out) => Ok(None),
                Ok(crate::SolidContainment::OnBoundary) => Err(refused(
                    Some(face),
                    "its vertex reads on the boundary the sweep certified it clear of".to_owned(),
                )),
                Err(e) => Err(refused(Some(face), e.to_string())),
            }
        })();
        match answer {
            Ok(Some(buried)) => return Ok(Some(buried)),
            Ok(None) => {}
            Err(refusal) => {
                unread.get_or_insert(refusal);
            }
        }
    }
    unread.map_or(Ok(None), Err)
}

/// **The pieces [`buried`]'s gate leaves nested**, read on the lane:
/// each as its side and its first face, in the order [`pieces`] gives
/// them, for each side the other of which selects its material.
///
/// # Errors
///
/// [`EngineRefusal::MaterialUnread`] for a face of a scope that is not
/// in its body.
fn nested_pieces<T: geom_brep::ScalarLanes>(
    sides: [(crate::Seat<'_, T>, &[FaceKey], Selects); 2],
    band: Band,
) -> Result<Vec<(Which, FaceKey)>, EngineRefusal> {
    let mut nested = Vec::new();
    for x in [Which::First, Which::Second] {
        let (into, _, selects) = x.other().of(sides);
        if selects != Selects::Material {
            continue;
        }
        let (from, scope, pieces_of) = x.of(sides);
        let held: Vec<FaceKey> = into.body().faces().map(|(k, _)| k).collect();
        let reach = crate::solid_contain::FaceReach::of(into.body(), &held, band);
        let past = |(_, p): &(FaceKey, Point3<T>)| {
            into.into_own(from.point(*p)).is_ok_and(|q| reach.past(q))
        };
        for piece in pieces(from.body(), scope, pieces_of) {
            let piece = piece.map_err(|what| EngineRefusal::MaterialUnread {
                side: x,
                face: None,
                what: what.to_owned(),
            })?;
            let outside = if piece.connected {
                piece.vertices.iter().any(past)
            } else {
                piece
                    .faces
                    .iter()
                    .all(|f| piece.vertices.iter().any(|(g, _)| g == f))
                    && piece.vertices.iter().all(past)
            };
            if !outside && let Some(&first) = piece.faces.first() {
                nested.push((x, first));
            }
        }
    }
    Ok(nested)
}

/// **The sweep's verdict with the two sides' material read**
/// (ERROR-DESIGN E3): `verdict`, unless a piece of one side lies in the
/// other's material, which puts the two point sets at separation 0.
///
/// `read` ([`buried`]) is asked only where the verdict certified every
/// face pair apart and a separation of 0 would change it: an upper
/// bound exceeded (every pair past `hi ≥ 0`), or a lower bound held
/// where 0 is not clear of it. A buried piece then answers the bound at
/// 0 by the one sign table: a lower bound it breaks is violated, and an
/// upper bound is proved; `witness` makes the piece the verdict's
/// witness. Every other verdict stands as the sweep gave it.
pub fn with_material<W>(
    verdict: BoundVerdict<W>,
    (bound, band): (ClearanceBound, Band),
    read: impl FnOnce() -> Result<Option<Buried>, EngineRefusal>,
    witness: impl FnOnce(Buried) -> W,
) -> BoundVerdict<W> {
    let zero = Interval::from_f64(0.0);
    let lower = bound.lower().map(|lo| {
        Ask::Below {
            bound: lo,
            strict: !bound.reads_one_sided(),
        }
        .reading(zero, band)
    });
    let apart = match verdict {
        BoundVerdict::Exceeded => true,
        BoundVerdict::Holds | BoundVerdict::Within(_) => {
            !matches!(lower, None | Some(Reading::Clear))
        }
        BoundVerdict::Violated(_) | BoundVerdict::Crossed(_) | BoundVerdict::Refused(_) => false,
    };
    if !apart {
        return verdict;
    }
    let buried = match read() {
        Ok(Some(buried)) => buried,
        Ok(None) => return verdict,
        Err(refusal) => return BoundVerdict::Refused(refusal),
    };
    let undecided = |end: Interval, source: geom_core::Indeterminate| {
        BoundVerdict::Refused(EngineRefusal::MaterialUnread {
            side: buried.side,
            face: Some(buried.face),
            what: format!(
                "it lies in that material, and a separation of 0 against the bound {end:?} is \
                 undecided: {source}"
            ),
        })
    };
    match (lower, bound.lower()) {
        (Some(Reading::Answers), _) => return BoundVerdict::Violated(witness(buried)),
        (Some(Reading::Undecided(source)), Some(lo)) => return undecided(lo, source),
        _ => {}
    }
    match bound.upper() {
        Some(hi) => match (Ask::Within { bound: hi }).reading(zero, band) {
            Reading::Answers => BoundVerdict::Within(witness(buried)),
            Reading::Undecided(source) => undecided(hi, source),
            // An upper bound below 0, which no separation meets: every
            // pair exceeded it, and the shared material does too.
            Reading::Clear => verdict,
        },
        None => verdict,
    }
}

/// A piece [`buried`] reads: its faces, its vertices (each with the face
/// it is a vertex of), and whether it is one component across its edges.
struct MaterialPiece<T: geom_core::Real> {
    faces: Vec<FaceKey>,
    vertices: Vec<(FaceKey, Point3<T>)>,
    connected: bool,
}

/// **The pieces [`buried`] reads of one side**, in face order: every
/// shell of the body for [`Selects::Material`], each face of `scope`
/// alone for [`Selects::Faces`]. A face of the scope the body does not
/// hold is refused.
fn pieces<T: geom_core::Real>(
    body: &Body<T>,
    scope: &[FaceKey],
    selects: Selects,
) -> Vec<Result<MaterialPiece<T>, &'static str>> {
    let vertices = |faces: &[FaceKey]| {
        faces
            .iter()
            .flat_map(|&f| {
                body.proven_face(f)
                    .boundary()
                    .map(move |member| match member {
                        BoundaryMember::Isolated { point, .. } => (f, point),
                        BoundaryMember::Edge { he, half, .. } => (
                            f,
                            body.linked_vertex_point(half.start, EntityId::HalfEdge(he), "start"),
                        ),
                    })
            })
            .collect()
    };
    match selects {
        Selects::Material => body
            .shells()
            .map(|(key, shell)| {
                Ok(MaterialPiece {
                    faces: shell.faces.clone(),
                    vertices: vertices(&shell.faces),
                    connected: crate::validate::shell_connected(body, key),
                })
            })
            .collect(),
        Selects::Faces => scope
            .iter()
            .map(|&f| match body.face(f) {
                Some(_) => Ok(MaterialPiece {
                    faces: vec![f],
                    vertices: vertices(&[f]),
                    connected: true,
                }),
                None => Err("a face of its scope is not in the body read"),
            })
            .collect(),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod material_rows {
    use super::{
        Band, BoundVerdict, Buried, ClearanceBound, EngineRefusal, FaceKey, Interval, Which,
        with_material,
    };
    use geom_core::{Point3, Real as _, Tol};

    fn band() -> Band {
        Band::linear(Tol::witness()).expect("the witness tolerance has a band")
    }

    fn piece() -> Buried {
        Buried {
            side: Which::Second,
            face: FaceKey::default(),
            point: Point3::new(1.0, 2.0, 3.0),
        }
    }

    /// `verdict` at `bound` with the material read as `read`, a buried
    /// piece's witness its side; and whether `read` was asked.
    fn answer(
        verdict: BoundVerdict<Which>,
        bound: ClearanceBound,
        read: Result<Option<Buried>, EngineRefusal>,
    ) -> (BoundVerdict<Which>, bool) {
        let asked = std::cell::Cell::new(false);
        let out = with_material(
            verdict,
            (bound, band()),
            || {
                asked.set(true);
                read
            },
            |b| b.side,
        );
        (out, asked.get())
    }

    /// **A buried piece answers each bound at separation 0**
    /// ([`with_material`]): a lower bound above 0 that held is violated,
    /// an upper bound every pair exceeded is proved, a band above 0 is
    /// broken either way, a band from 0 is met, and the strict bound
    /// between two bodies is violated, each with the piece as witness.
    /// Red if the material read is skipped (the sweep's verdict stands)
    /// or its sign table is turned (an upper bound violated).
    #[test]
    fn a_buried_piece_answers_each_bound_at_zero() {
        let (lo, hi) = (Interval::from_f64(0.001), Interval::from_f64(2.0));
        for (what, verdict, bound, expected) in [
            (
                "≥ c held",
                BoundVerdict::Holds,
                ClearanceBound::AtLeast(lo),
                BoundVerdict::Violated(Which::Second),
            ),
            (
                "≤ c exceeded",
                BoundVerdict::Exceeded,
                ClearanceBound::AtMost(lo),
                BoundVerdict::Within(Which::Second),
            ),
            (
                "a band exceeded",
                BoundVerdict::Exceeded,
                ClearanceBound::Within { lo, hi },
                BoundVerdict::Violated(Which::Second),
            ),
            (
                "a band within",
                BoundVerdict::Within(Which::First),
                ClearanceBound::Within { lo, hi },
                BoundVerdict::Violated(Which::Second),
            ),
            (
                "a band from 0 exceeded",
                BoundVerdict::Exceeded,
                ClearanceBound::Within {
                    lo: Interval::from_f64(0.0),
                    hi: lo,
                },
                BoundVerdict::Within(Which::Second),
            ),
            (
                "> 0 held",
                BoundVerdict::Holds,
                ClearanceBound::StrictlyPositive,
                BoundVerdict::Violated(Which::Second),
            ),
        ] {
            let (out, asked) = answer(verdict, bound, Ok(Some(piece())));
            assert!(asked, "{what}: the material is read");
            assert_eq!(out, expected, "{what}");
        }
    }

    /// **Where 0 cannot change the verdict, the material is not read**:
    /// `≥ 0` is met at 0, an upper bound a pair already proved stays
    /// proved, and a violation, a crossing or a refusal stands. Red if
    /// the read runs there, which costs a containment reading and can
    /// refuse a verdict the sweep had settled.
    #[test]
    fn the_material_is_read_only_where_zero_changes_the_verdict() {
        let (zero, hi) = (Interval::from_f64(0.0), Interval::from_f64(2.0));
        for (what, verdict, bound) in [
            (
                "≥ 0 held",
                BoundVerdict::Holds,
                ClearanceBound::AtLeast(zero),
            ),
            (
                "≤ c proved",
                BoundVerdict::Within(Which::First),
                ClearanceBound::AtMost(hi),
            ),
            (
                "≥ c violated",
                BoundVerdict::Violated(Which::First),
                ClearanceBound::AtLeast(hi),
            ),
            (
                "refused",
                BoundVerdict::Refused(EngineRefusal::EmptyScope { side: Which::First }),
                ClearanceBound::AtLeast(hi),
            ),
        ] {
            let (out, asked) = answer(verdict.clone(), bound, Ok(Some(piece())));
            assert!(!asked, "{what}: the material is not read");
            assert_eq!(out, verdict, "{what}: the sweep's verdict stands");
        }
    }

    /// **A piece left unread refuses, and none buried leaves the
    /// verdict**: a held lower bound whose material read refused is
    /// refused with that refusal, never held, since an unread piece may
    /// be buried. Red if a refusal of the read is dropped.
    #[test]
    fn an_unread_piece_refuses_and_none_buried_holds() {
        let lo = Interval::from_f64(0.001);
        let unread = EngineRefusal::MaterialUnread {
            side: Which::First,
            face: None,
            what: "the door refused".to_owned(),
        };
        let (out, _) = answer(
            BoundVerdict::Holds,
            ClearanceBound::AtLeast(lo),
            Err(unread.clone()),
        );
        assert_eq!(out, BoundVerdict::Refused(unread));
        let (out, asked) = answer(BoundVerdict::Holds, ClearanceBound::AtLeast(lo), Ok(None));
        assert!(asked);
        assert_eq!(
            out,
            BoundVerdict::Holds,
            "no piece buried: the verdict stands"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod buried_rows {
    //! [`buried`] itself: its gate, the door it reads a nested piece
    //! by, and the piece each refusal names.
    use super::{Band, Buried, EngineRefusal, FaceKey, Selects, Which, buried, pieces};
    use crate::{Body, Seat};
    use geom_core::{Point3, Tol, Vec3};
    use std::cell::Cell;

    fn tol() -> Tol {
        Tol::witness()
    }

    fn band() -> Band {
        Band::linear(tol()).expect("the witness tolerance has a band")
    }

    fn brick(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Body<f64> {
        crate::test_support_fixtures::brick::<f64>(x, y, z, tol())
    }

    fn cube(lo: f64, hi: f64) -> Body<f64> {
        brick((lo, hi), (lo, hi), (lo, hi))
    }

    fn faces(body: &Body<f64>) -> Vec<FaceKey> {
        body.faces().map(|(k, _)| k).collect()
    }

    /// The 2 m cube at the origin, one face of which carries a spindle
    /// sheet: the containment door has no arm for that kind, so it
    /// refuses every point that is not past the cube's reach.
    fn spindled() -> Body<f64> {
        let mut body = cube(0.0, 2.0);
        let face = faces(&body)[0];
        let key = body.get_face(face).unwrap().surface;
        *body.surfaces.get_mut(key).unwrap() = crate::SurfaceSlot::plain(geom::Surface::Spindle {
            frame: geom::Frame::new(
                Point3::new(1.0, 1.0, 1.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            sheet: geom::SpindleSheet::fixture(-0.3, 0.5, tol()),
        })
        .unwrap();
        body
    }

    /// **A face on an elliptic cylinder is refused by the clearance window
    /// as a kind it does not take yet**, and not as clear. Red if the
    /// window answers a round cylinder's chart for it.
    #[test]
    fn an_elliptic_cylinder_face_refuses_by_its_kind() {
        let mut body = cube(0.0, 2.0);
        let face = faces(&body)[0];
        let key = body.get_face(face).unwrap().surface;
        *body.surfaces.get_mut(key).unwrap() =
            crate::SurfaceSlot::plain(geom::Surface::EllipticCylinder {
                frame: geom::Frame::new(
                    Point3::new(1.0, 1.0, 1.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                section: geom::SectionAxes::fixture(1.0, 0.5, tol()),
            })
            .unwrap();
        let window = super::window_of(
            &body,
            face,
            Which::First,
            None,
            &super::PointTies::default(),
        );
        assert!(
            matches!(
                window,
                Err(EngineRefusal::Unsupported { face: named, carrier, .. })
                    if named == face
                        && carrier.contains("elliptic cylinder")
                        && carrier.ends_with("yet")
            ),
            "the window: {:?}",
            window.err()
        );
    }

    /// **A face on a spheroid has a clearance window**, the whole chart where
    /// its boundary bounds none of it, and the containment door crosses it.
    #[test]
    fn a_spheroid_face_has_a_window_and_a_containment() {
        let mut body = cube(0.0, 2.0);
        let face = faces(&body)[0];
        let key = body.get_face(face).unwrap().surface;
        *body.surfaces.get_mut(key).unwrap() = crate::SurfaceSlot::plain(geom::Surface::Spheroid {
            frame: geom::Frame::new(
                Point3::new(1.0, 1.0, 1.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radii: geom::SpheroidRadii::fixture(1.0, 0.5, tol()),
        })
        .unwrap();
        let window = super::window_of(
            &body,
            face,
            Which::First,
            None,
            &super::PointTies::default(),
        )
        .unwrap();
        let (u, v) = (window.u, window.v);
        assert!(u.1 - u.0 >= core::f64::consts::TAU, "the turn: {u:?}");
        assert!(
            v.0 <= -core::f64::consts::FRAC_PI_2 && core::f64::consts::FRAC_PI_2 <= v.1,
            "the latitude: {v:?}"
        );
        assert_eq!(crate::solid_contain::uncrossable(&body, face), None);
    }

    /// **A spheroid's chart levers hold its lengths**: a step of the chart
    /// moves a point by no more than its [`geom::cover::own_size`], and each
    /// point as far from the pole as a cap's rim, on the sphere of its lesser
    /// radius, is within [`super::cap_outset`] of the pole, long and flat.
    ///
    /// Mutants: the lever the lesser radius; the outset as it was read.
    #[test]
    fn a_spheroids_chart_levers_hold_its_lengths() {
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        for (a, c) in [(1.0, 1.5), (1.5, 1.0), (1.0, 100.0), (100.0, 1.0)] {
            let surface = geom::Surface::Spheroid {
                frame,
                radii: geom::SpheroidRadii::fixture(a, c, tol()),
            };
            let lever = geom::cover::own_size(&surface).unwrap();
            let least = a.min(c);
            for i in -8..=8 {
                let v = f64::from(i) * core::f64::consts::FRAC_PI_2 / 8.0;
                let p = surface.eval(0.4, v);
                for (du, dv) in [(1e-3, 0.0), (0.0, 1e-3), (1e-3, -1e-3), (0.5, 0.2)] {
                    let moved = surface.eval(0.4 + du, v + dv).distance(p);
                    let by = f64::hypot(du, dv) * lever;
                    assert!(
                        moved <= by * (1.0 + 1e-9),
                        "({a}, {c}) at {v}: {moved} by {by}"
                    );
                }
                // The cap's own axis distance, on the lesser sphere.
                let pole = surface.eval(0.0, core::f64::consts::FRAC_PI_2);
                if v > 0.0 {
                    let outset = 2.0 * least * (0.5 * (core::f64::consts::FRAC_PI_2 - v)).sin();
                    let held = super::cap_outset(&surface, outset);
                    let off = p.distance(pole);
                    assert!(
                        off <= held * (1.0 + 1e-9) + 1e-9,
                        "({a}, {c}) at {v}: {off} past {held}"
                    );
                }
            }
        }
    }

    /// [`buried`] of `a`'s pieces against `b`'s material and back, both
    /// body seats in one frame, with `rebuild` as the rebuild; and
    /// whether the rebuild was asked for.
    fn read<'b>(
        a: &'b Body<f64>,
        b: &'b Body<f64>,
        rebuild: Result<[Seat<'b, f64>; 2], String>,
    ) -> (Result<Option<Buried>, EngineRefusal>, bool) {
        let (fa, fb) = (faces(a), faces(b));
        let asked = Cell::new(false);
        let out = buried(
            [
                (Seat::own(a), &fa, Selects::Material),
                (Seat::own(b), &fb, Selects::Material),
            ],
            || {
                asked.set(true);
                rebuild
            },
            band(),
            tol(),
        );
        (out, asked.get())
    }

    /// The side a refusal names, and its `what`.
    fn unread(out: Result<Option<Buried>, EngineRefusal>) -> (Which, Option<FaceKey>, String) {
        match out {
            Err(EngineRefusal::MaterialUnread { side, face, what }) => (side, face, what),
            other => panic!("a material_unread refusal, got {other:?}"),
        }
    }

    /// **The gate runs before the door, on the lane**: a cube 3 m past
    /// a holder whose spindle face the door refuses is outside it with
    /// no rebuild asked for, so a missing rebuild does not refuse it.
    /// Red if the rebuild or the door is reached first: the row then
    /// refuses `material_unread`.
    #[test]
    fn a_piece_past_the_reach_is_outside_with_no_rebuild() {
        let (holder, far) = (spindled(), cube(5.0, 6.0));
        let (out, asked) = read(&far, &holder, Err("no rebuild".to_owned()));
        assert!(matches!(out, Ok(None)), "outside: {out:?}");
        assert!(!asked, "the rebuild is not asked for");
    }

    /// **A nested piece reaches the door, and a refusal names it**: a
    /// cube in a plain holder is buried, with the point of its own
    /// side; in the spindled holder the door refuses, and the refusal
    /// names the cube's side and a face of it, whichever seat it is.
    /// With no rebuild it refuses on the cube's side too. Red if a
    /// refusal names a fixed seat (the first), or a refused door reads
    /// as outside.
    #[test]
    fn a_nested_piece_reaches_the_door_and_its_refusal_names_it() {
        let (plain, holder, core) = (cube(0.0, 2.0), spindled(), cube(0.5, 1.5));
        let (out, _) = read(&plain, &core, Ok([Seat::own(&plain), Seat::own(&core)]));
        let found = out.expect("read").expect("buried");
        assert_eq!(found.side, Which::Second, "the cube's own point");
        for (a, b, side) in [
            (&core, &holder, Which::First),
            (&holder, &core, Which::Second),
        ] {
            let (out, asked) = read(a, b, Ok([Seat::own(a), Seat::own(b)]));
            assert!(asked, "a nested piece asks for the rebuild");
            let (named, face, what) = unread(out);
            assert_eq!(named, side, "the refusal names the cube's side: {what}");
            assert!(face.is_some(), "and a face of it: {what}");
        }
        let (out, _) = read(&holder, &core, Err("no rebuild".to_owned()));
        let (named, face, what) = unread(out);
        assert_eq!(
            (named, face.is_some(), what.as_str()),
            (Which::Second, true, "no rebuild"),
            "a missing rebuild names the nested piece"
        );
    }

    /// **A vertex the door reads on the boundary refuses**: a face seat
    /// whose face lies in a face of the holder's, which the sweep's
    /// certificate excludes, is not read as either side. Red if it is
    /// read as inside or outside.
    #[test]
    fn a_vertex_on_the_boundary_refuses() {
        let holder = cube(0.0, 2.0);
        let slab = brick((0.5, 1.5), (0.5, 1.5), (0.0, 1.0));
        let all = faces(&slab);
        let floor: Vec<FaceKey> = pieces(&slab, &all, Selects::Faces)
            .into_iter()
            .map(|p| p.expect("a face of the slab"))
            .find(|p| p.vertices.iter().all(|(_, v)| v.z == 0.0))
            .map(|p| p.faces)
            .expect("the slab's floor");
        let hf = faces(&holder);
        let out = buried(
            [
                (Seat::own(&slab), &floor, Selects::Faces),
                (Seat::own(&holder), &hf, Selects::Material),
            ],
            || Ok([Seat::own(&slab), Seat::own(&holder)]),
            band(),
            tol(),
        );
        let (side, _, what) = unread(out);
        assert_eq!(side, Which::First, "the floor's side");
        assert!(what.contains("boundary"), "read on the boundary: {what}");
    }
}

#[cfg(test)]
#[allow(clippy::panic, clippy::expect_used)]
mod cylinder_window_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod bound_tie_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod one_torus_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod image_end_rows {
    use geom_brep::{Channel, Pcurve};
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Point2, Real};

    use crate::pcurves::{Lift as Chain, LiftedRow};

    /// A turned collar's rows at `Interval`, as an open run: the seam's
    /// ruling, a column whose phase the pose rounded three ulps wide,
    /// running down to the floor, and the floor's arc (a harmonic rim, `u`
    /// winding once from `π/2`, `v = 0`) over `span`, entered at its far
    /// end.
    fn collar(span_end: Interval) -> (Chain<Interval>, Pcurve<Interval>, (Interval, Interval)) {
        let f = Interval::from_f64;
        let seam = Interval::from_bounds(6.283185307179585, 6.283185307179588);
        let ruling = LiftedRow::stated_for_tests(
            Pcurve::Harmonic {
                u: Channel::fixed_angle(seam),
                v: Channel::Free {
                    c: f(0.5),
                    a: f(0.0),
                    b: f(0.0),
                    l: f(-1.0),
                },
            },
            (f(0.0), f(0.5)),
            true,
        );
        let floor = Pcurve::Harmonic {
            u: Channel::Angle {
                phase: f(0.0),
                winding: 1,
            },
            v: Channel::constant(f(0.0)),
        };
        let span = (Interval::tau() / f(4.0), span_end);
        let chain = Chain::stated_for_tests(
            vec![
                ruling,
                LiftedRow::stated_for_tests(floor.clone(), span, false),
            ],
            None,
        );
        (chain, floor, span)
    }

    fn ends(chain: &Chain<Interval>) -> Vec<[Point2<Interval>; 2]> {
        super::certified_lift(|lift| super::image_ends(chain, |x| lift.of(x))).unwrap()
    }

    fn holds(outer: Interval, inner: Interval) -> bool {
        outer.lo() <= inner.lo() && inner.hi() <= outer.hi()
    }

    /// The bits of the hull of `xs`, stated apart from the hull
    /// `image_ends` takes.
    fn hull_bits(xs: [Interval; 3]) -> (u64, u64) {
        let lo = xs.iter().map(|x| x.lo()).fold(f64::INFINITY, f64::min);
        let hi = xs.iter().map(|x| x.hi()).fold(f64::NEG_INFINITY, f64::max);
        (lo.to_bits(), hi.to_bits())
    }

    /// The three values at the joint into the floor, per axis: the meet,
    /// the ruling's map at its exit and the floor's at its entry, the
    /// far end of its span.
    fn joint_values(chain: &Chain<Interval>, span_end: Interval) -> [Point2<Interval>; 3] {
        let ruling = &chain.rows()[0];
        [
            chain.joint_point(1),
            ruling.image.eval(ruling.params().1),
            chain.rows()[1].image.eval(span_end),
        ]
    }

    /// Whether `end` is, bit for bit, the hull of `values` on each axis.
    fn is_hull(end: Point2<Interval>, values: [Point2<Interval>; 3]) -> bool {
        let bits = |x: Interval| (x.lo().to_bits(), x.hi().to_bits());
        bits(end.x) == hull_bits(values.map(|p| p.x))
            && bits(end.y) == hull_bits(values.map(|p| p.y))
    }

    /// **An image's end at a corner is the joint's one enclosure**
    /// ([`super::image_ends`]): it holds the other line's held value, the
    /// one that line's [`super::iso_of`] reads, and the image's own map
    /// there, and the use arriving at the joint holds it bit for bit. The
    /// floor's map at the corner is an enclosure of the seam's `τ` other
    /// than the seam's own. Its other end has no neighbour on this open
    /// run and is its map's.
    ///
    /// Red if the two uses at a corner read it as two values, or if an
    /// end drops the held value or the map's end.
    #[test]
    fn an_images_end_at_a_corner_is_the_joints_one_enclosure() {
        let (chain, floor, span) = collar(Interval::tau());
        let ends = ends(&chain);
        let line = super::certified_lift(|lift| {
            super::iso_of(chain.rows()[0].image.placed().unwrap(), lift)
        })
        .unwrap()
        .expect("the ruling is a column");
        let bits = |x: Interval| (x.lo().to_bits(), x.hi().to_bits());
        let [start, corner] = ends[1];
        let mapped = floor.eval(span.1);
        assert_ne!(
            bits(mapped.x),
            bits(line.1),
            "the floor's map at its end is another enclosure, so the row reads something"
        );
        assert!(
            holds(corner.x, line.1),
            "the floor's end at the corner holds the seam's held u"
        );
        assert!(holds(corner.x, mapped.x), "and its own map's u there");
        assert!(holds(corner.y, Interval::from_f64(0.0)), "and its held v");
        assert!(
            is_hull(corner, joint_values(&chain, span.1)),
            "and is the hull of the joint's three values, no wider"
        );
        let [_, arriving] = ends[0];
        assert_eq!(
            (bits(arriving.x), bits(arriving.y)),
            (bits(corner.x), bits(corner.y)),
            "the ruling's end at the joint is the same enclosure"
        );
        assert_eq!(
            bits(start.x),
            bits(floor.eval(span.0).x),
            "an end at no neighbour is its map's"
        );
    }

    /// **An image that runs past its corner keeps its own end**: the same
    /// chain with the floor's stored span running a tenth of a radian
    /// past the seam's column, a chain whose consecutive images do not
    /// meet at their vertex. The lift still meets the two lines there,
    /// and the floor's end is the enclosure of both.
    ///
    /// Red if the corner stands for the end however far the map ends
    /// from it: the certificate would then read an edge as stopping at a
    /// line it runs past.
    #[test]
    fn an_image_that_runs_past_its_corner_keeps_its_own_end() {
        let (chain, floor, span) = collar(Interval::tau() + Interval::from_f64(0.1));
        let [_, end] = ends(&chain)[1];
        let mapped = floor.eval(span.1);
        let meet = chain.joint_point(1);
        assert!(
            meet.x.hi() < mapped.x.lo(),
            "the lift meets the two lines, short of the map's end"
        );
        assert!(
            holds(end.x, mapped.x) && holds(end.y, mapped.y),
            "an image that runs past the corner keeps its own end"
        );
        assert!(holds(end.x, meet.x), "and the corner with it");
        assert!(
            is_hull(end, joint_values(&chain, span.1)),
            "and is the hull of the joint's three values, no wider"
        );
    }

    /// **An image that stops short of its corner is extended to the
    /// meet**: the same chain with the floor's stored span ending a tenth
    /// of a radian short of the seam's column. Its end at the corner is
    /// the hull of its map's end and the meet, so the stretch between
    /// reads as the floor's to a cover reader that takes the end as
    /// reached (`injective::Use::image`). That rests on the joint
    /// concession (`injective`'s module docs): a body's certificates bind
    /// an image's end and its vertex within `4ε`, which this stated
    /// chain, read without them, does not.
    ///
    /// Red if the end drops the meet (the map's end alone) or the map's
    /// end (the meet alone), or is wider than the three values.
    #[test]
    fn an_image_that_stops_short_of_its_corner_is_extended_to_the_meet() {
        let (chain, floor, span) = collar(Interval::tau() - Interval::from_f64(0.1));
        let [_, end] = ends(&chain)[1];
        let mapped = floor.eval(span.1);
        let meet = chain.joint_point(1);
        assert!(
            mapped.x.hi() < meet.x.lo(),
            "the map ends short of the lift's meet"
        );
        assert!(
            holds(end.x, meet.x) && holds(end.x, mapped.x),
            "the end runs from the map's end out to the meet"
        );
        assert!(
            is_hull(end, joint_values(&chain, span.1)),
            "and is the hull of the joint's three values, no wider"
        );
    }
}

/// Whether a chart rectangle holds no point of a posed face ([`walked`]).
#[cfg(test)]
type OffFace = Box<dyn Fn(FaceKey, ParamRect) -> bool>;

#[cfg(test)]
thread_local! {
    /// What [`walked`] reads its posed faces' regions off, in place of the
    /// body they have none of.
    static OFF_POSED_FACE: core::cell::RefCell<Option<OffFace>> =
        const { core::cell::RefCell::new(None) };
}

/// Clears [`OFF_POSED_FACE`] as [`walked`] ends, by a panic too.
#[cfg(test)]
struct PosedFacesOff;

#[cfg(test)]
impl Drop for PosedFacesOff {
    fn drop(&mut self) {
        OFF_POSED_FACE.set(None);
    }
}

/// **The gate's walk over one pair of posed faces of one body**, each its
/// carrier, its boundary and its window: the injectivity question under
/// `budgets` and the gate's stall policy. No body stands behind them, so `off`
/// says which rectangles hold no point of a face, as the region reader would
/// of a body. That reader is what the asks beside a shared cell place an edge's
/// rest by ([`part_distance`]), so what they answer here is dropped: the walk's
/// answer alone is read.
#[cfg(test)]
pub(crate) fn walked(
    faces: [(FaceKey, Surface<Interval>, Boundary, ParamRect); 2],
    off: OffFace,
    budgets: Budgets,
    band: Band,
) -> BoundReport<()> {
    OFF_POSED_FACE.set(Some(off));
    let _cleared = PosedFacesOff;
    let body = Body::<f64>::default();
    let pair = (faces[0].0, faces[1].0);
    let of = faces
        .into_iter()
        .map(|(face, surface, boundary, (u, v))| Window {
            face,
            record: crate::SurfaceKey::default(),
            cap: None,
            region: Region::Trimmed,
            surface: surface.with_rect_memo(),
            placed: None,
            u,
            v,
            singular: Vec::new(),
            body: &body,
            boundary,
            named: Named::default(),
            allowance: crate::cover::RowAllowance::none(),
            poses: injective::FacePoses::default(),
        })
        .collect();
    let windows = Windows { of, asked: None }.asking([pair]);
    let sweep = Sweep {
        bound: ClearanceBound::StrictlyPositive,
        band,
        budgets,
    };
    sweep.run_at(AtStall::Walks, &windows, &windows, true, |_| {
        Err("no witness is sought".into())
    })
}

#[cfg(test)]
mod wiring_rows {
    use super::ClearanceLane;

    /// **A list of windows and a copy of it each keep their own cells**
    /// ([`super::Bound::one_list`]), as a door asks a body against itself
    /// (`editor-core`'s copies the list): a tongue over a plate asked both ways
    /// answers alike, cell for cell, and the copy's windows are given back
    /// what they presented. Red where the two sides are taken for one list
    /// because they are one body: a store is then asked of the other list's
    /// windows, which it says ([`crate::injective::kept::KeptCells`]).
    #[test]
    #[allow(clippy::expect_used)]
    fn a_list_and_its_copy_each_keep_their_own_presentations() {
        use super::ClearanceLaneOf as _;
        use crate::injective::kept::rows::taken_by;
        let tol = geom_core::Tol::witness();
        let built = crate::tongue_rows::at_f64::rows::the_tongue(0.01, 0.1, 0.0, 1.0);
        let of = crate::geometric(&built.body, tol).expect("tier 3 passes");
        let lane = ClearanceLane::<f64>::certified();
        let side = super::Side {
            body: of.body(),
            faces: built.body.faces().map(|(k, _)| k).collect(),
        };
        let windows = lane.windows(&side, super::Which::First);
        let windows = lane.reading(windows.expect("each face has its window"), &of);
        let sweep = super::Sweep {
            bound: super::ClearanceBound::StrictlyPositive,
            band: geom_core::Band::linear(tol).expect("the witness band"),
            budgets: super::Budgets {
                max_cell_depth: super::DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 65_536,
                max_decisions: super::DEFAULT_MAX_DECISIONS,
            },
        };
        let ask = |other: &super::Windows<'_, f64>| {
            taken_by(|| {
                lane.sweep(&sweep, &windows, other, true, |_| {
                    Err::<(), String>("no witness is sought".into())
                })
            })
        };
        let (one, kept) = ask(&windows);
        let (two, copied) = ask(&windows.clone());
        assert!(matches!(one.verdict, super::BoundVerdict::Holds));
        assert!(matches!(two.verdict, super::BoundVerdict::Holds));
        assert_eq!(one.receipt, two.receipt, "the same cells");
        let read = |t: crate::injective::kept::rows::Tally| t.fresh + t.kept;
        assert_eq!(read(kept), read(copied), "the same readings");
        assert!(3 * copied.kept > read(copied), "{copied:?}, not {kept:?}");
    }

    /// **Each window's cells are kept apart** ([`super::LocalMemo::presented`]):
    /// two windows of one side, and one place on each side, hold two
    /// stores, and a window asked again its own. Red where a store is found
    /// by less than its side and place: a cell's key names neither
    /// ([`crate::injective::kept::KeptCells`]).
    #[test]
    fn each_window_keeps_its_own_presentations() {
        let mut locals = super::LocalMemo::default();
        let [a, b, other_side, again] =
            [(false, 0), (false, 1), (true, 0), (false, 0)].map(|(s, i)| locals.presented(s, i));
        assert!(std::rc::Rc::ptr_eq(&a, &again), "one window, one store");
        assert!(!std::rc::Rc::ptr_eq(&a, &b), "two windows of a side");
        assert!(!std::rc::Rc::ptr_eq(&a, &other_side), "the two sides");
    }

    /// `Ok(())` when every field holds its door; otherwise the name of
    /// the first field that does not.
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
    // (its own ledger paragraph in real.rs); no bracket of T is branched on
    fn holds_the_certified_clearance_lane<
        T: geom_core::Certifies
            + geom_core::CertifiedBounds
            + crate::props::AtRestPolicy
            + geom_brep::ScalarLanes,
    >() -> Result<(), &'static str> {
        let lane = ClearanceLane::<T>::certified();
        if !std::ptr::fn_addr_eq(
            lane.windows,
            ClearanceLane::<T>::windows_of as fn(_, _, _, _) -> _,
        ) {
            return Err("windows is not `Side::windows_at`");
        }
        if !std::ptr::fn_addr_eq(
            lane.bound_sweep,
            ClearanceLane::<T>::sweep_of as fn(_, _, _, _, _, _) -> _,
        ) {
            return Err("bound_sweep is not `Sweep::run`");
        }
        if !std::ptr::fn_addr_eq(
            lane.face_stations,
            ClearanceLane::<T>::stations_of as fn(_) -> _,
        ) {
            return Err("face_stations is not `Candidate::on_face_stations`");
        }
        if !std::ptr::fn_addr_eq(
            lane.verdict_facts,
            ClearanceLane::<T>::facts_of
                as for<'b> fn(
                    super::Windows<'b, T>,
                    &crate::Tier3Facts<T>,
                ) -> super::Windows<'b, T>,
        ) {
            return Err("facts is not `Windows::reading`");
        }
        if !std::ptr::fn_addr_eq(
            lane.battery,
            ClearanceLane::<T>::battery_of
                as for<'b> fn(
                    &'b crate::Body<T>,
                    geom_core::Tol,
                )
                    -> Result<crate::Geometric<'b, T>, crate::NotFinished>,
        ) {
            return Err("battery is not `geometric`");
        }
        Ok(())
    }

    #[test]
    fn f64_is_wired_to_the_certified_clearance_lane() {
        assert_eq!(
            holds_the_certified_clearance_lane::<f64>(),
            Ok(()),
            "`ClearanceLane::<f64>::certified()` holds something other than the engine"
        );
    }

    /// The symbolic tier holds the base scalar's doors: the same
    /// pointers, instantiated at `Sym<f64>`.
    #[test]
    fn sym_over_f64_is_wired_to_the_certified_clearance_lane() {
        assert_eq!(
            holds_the_certified_clearance_lane::<geom_core::Sym<f64>>(),
            Ok(()),
            "`ClearanceLane::<Sym<f64>>::certified()` holds something other than the engine"
        );
    }

    #[cfg(feature = "probe")]
    #[test]
    fn probe_is_wired_to_the_certified_clearance_lane() {
        assert_eq!(
            holds_the_certified_clearance_lane::<geom_core::Probe>(),
            Ok(()),
            "`ClearanceLane::<Probe>::certified()` holds something other than the engine"
        );
    }

    /// Which scalars hold the measure door, one row for all of them: an
    /// answer that flips at any scalar reds here by name.
    #[test]
    fn the_measure_door_answers_at_the_enclosure_scalars_and_nowhere_else() {
        use crate::AtRestPolicy;
        use geom_core::interval::Interval;
        let answers = |name, held: bool| (name, held);
        #[cfg_attr(not(feature = "probe"), allow(unused_mut))]
        let mut table = vec![
            answers("f64", f64::clearance_lane().is_some()),
            answers("Dual64", geom_core::Dual64::clearance_lane().is_some()),
            answers("Interval", Interval::clearance_lane().is_some()),
            answers(
                "Sym<f64>",
                geom_core::Sym::<f64>::clearance_lane().is_some(),
            ),
            answers(
                "Sym<Interval>",
                geom_core::Sym::<Interval>::clearance_lane().is_some(),
            ),
        ];
        #[cfg_attr(not(feature = "probe"), allow(unused_mut))]
        let mut expected = vec![
            ("f64", false),
            ("Dual64", false),
            ("Interval", true),
            ("Sym<f64>", false),
            ("Sym<Interval>", true),
        ];
        #[cfg(feature = "probe")]
        {
            table.push(answers(
                "Probe",
                geom_core::Probe::clearance_lane().is_some(),
            ));
            expected.push(("Probe", false));
        }
        assert_eq!(table, expected, "(scalar, holds the clearance door)");
    }

    /// The verdict door asked of a unit cube at `T`: whether it answers
    /// embedded, and whether that answer rests on cell pairs it read.
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
    // (its own ledger paragraph in real.rs); no bracket of T is branched on
    #[allow(clippy::expect_used)]
    fn the_verdict_door_on_a_cube<T>() -> (bool, bool)
    where
        T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds,
    {
        let tol = geom_core::Tol::witness();
        let cube: crate::Body<T> =
            crate::test_support_fixtures::brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let geometric = crate::geometric(&cube, tol).expect("a brick passes tier 3");
        let report = super::embedded(
            &geometric,
            cube.faces().map(|(k, _)| k).collect(),
            geom_core::Band::linear(tol).expect("the witness tolerance has a band"),
            super::Budgets {
                max_cell_depth: super::DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 65_536,
                max_decisions: crate::clearance::DEFAULT_MAX_DECISIONS,
            },
        );
        (
            report.verdict == super::Embedding::Embedded,
            report.receipt.candidates > 0,
        )
    }

    /// Which scalars the verdict door answers at: every one with
    /// certification rights, each having read the cube's cell pairs. A
    /// dual cannot name it ([`super::embedded`]'s `compile_fail` row).
    #[test]
    fn the_verdict_door_answers_at_every_certifying_scalar() {
        use geom_core::interval::Interval;
        #[cfg_attr(not(feature = "probe"), allow(unused_mut))]
        let mut table = vec![
            ("f64", the_verdict_door_on_a_cube::<f64>()),
            ("Interval", the_verdict_door_on_a_cube::<Interval>()),
            (
                "Sym<f64>",
                the_verdict_door_on_a_cube::<geom_core::Sym<f64>>(),
            ),
            (
                "Sym<Interval>",
                the_verdict_door_on_a_cube::<geom_core::Sym<Interval>>(),
            ),
        ];
        #[cfg(feature = "probe")]
        table.push(("Probe", the_verdict_door_on_a_cube::<geom_core::Probe>()));
        let expected: Vec<_> = table
            .iter()
            .map(|&(name, _)| (name, (true, true)))
            .collect();
        assert_eq!(
            table, expected,
            "(scalar, (answers embedded, read the cube's cell pairs))"
        );
    }

    /// **Once an ask's refusal is held, no later pair is asked**, and the
    /// refusal told is that of the first pair met: a unit cube with every
    /// ask refusing ([`super::ask_stand_in`]), its faces in each of two
    /// orders. Twelve of its pairs of faces share an edge; one is asked,
    /// the first face given and the next that meets it. Red where a later
    /// pair is asked, or names the refusal.
    #[test]
    #[allow(clippy::expect_used, clippy::panic)]
    fn once_a_refusal_is_held_no_later_pair_is_asked() {
        use super::ask_stand_in::{counting, refusing};
        let tol = geom_core::Tol::witness();
        let cube: crate::Body<f64> =
            crate::test_support_fixtures::brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let geometric = crate::geometric(&cube, tol).expect("a brick passes tier 3");
        let ask = |faces: &[crate::FaceKey]| {
            counting(|| {
                super::embedded(
                    &geometric,
                    faces.to_vec(),
                    geom_core::Band::linear(tol).expect("the witness tolerance has a band"),
                    super::Budgets {
                        max_cell_depth: super::DEFAULT_MAX_CELL_DEPTH,
                        max_cell_pairs: 65_536,
                        max_decisions: super::DEFAULT_MAX_DECISIONS,
                    },
                )
                .verdict
            })
        };
        let vertices = |f: crate::FaceKey| -> Vec<crate::VertexKey> {
            cube.vertices()
                .map(|(v, _)| v)
                .filter(|&v| cube.faces_of_vertex(v).expect("a live vertex").contains(&f))
                .collect()
        };
        let mut faces: Vec<crate::FaceKey> = cube.faces().map(|(k, _)| k).collect();
        assert_eq!(
            ask(&faces),
            (super::Embedding::Embedded, 12),
            "no refusal held: each pair that shares an edge is asked"
        );
        for order in ["as stored", "reversed"] {
            let first = faces[0];
            let next = faces[1..]
                .iter()
                .copied()
                .find(|&f| vertices(f).iter().any(|v| vertices(first).contains(v)))
                .expect("a face meets the first");
            let (verdict, asked) = refusing(|| ask(&faces));
            assert_eq!(asked, 1, "{order}: one pair is asked");
            let super::Embedding::Refused(super::EngineRefusal::BracketBudget { a, b, .. }) =
                verdict
            else {
                panic!("{order}: the held refusal: {verdict:?}");
            };
            assert!(
                [a, b] == [first, next] || [b, a] == [first, next],
                "{order}: the first pair met is named: {a:?}, {b:?}, not {first:?}, {next:?}"
            );
            faces.reverse();
        }
    }

    #[test]
    fn interval_is_wired_to_the_certified_clearance_lane() {
        assert_eq!(
            holds_the_certified_clearance_lane::<geom_core::interval::Interval>(),
            Ok(()),
            "`ClearanceLane::<Interval>::certified()` holds something other than the engine"
        );
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod extent_rows {
    use super::{AxisRead, Row, extent_of, row_at_interval, row_of};
    use crate::injective::Axis;
    use core::f64::consts::{PI, TAU};
    use geom_brep::{Channel, Pcurve};
    use geom_core::Point3;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Real};

    /// The harmonic image `u = t`, `v = sin t`, which bulges to `v = 1`
    /// between its ends over `[0, π]`.
    fn arch() -> Pcurve<f64> {
        Pcurve::Harmonic {
            u: Channel::Angle {
                phase: 0.0,
                winding: 1,
            },
            v: Channel::Free {
                c: 0.0,
                a: 0.0,
                b: 1.0,
                l: 0.0,
            },
        }
    }

    /// [`extent_of`]'s met hull on a chart with no singular set.
    fn hull(rows: impl Iterator<Item = Option<Row>>) -> Option<[(f64, f64); 2]> {
        extent_of(super::Meet::Enclosed, rows).map(|h| h.met)
    }

    /// The arch's chart points at `0` and `t`.
    fn flat(t: f64) -> [[geom_core::interval::Interval; 2]; 2] {
        let at = |x: f64, y: f64| {
            [
                geom_core::interval::Interval::from_bounds(x, x),
                geom_core::interval::Interval::from_bounds(y, y),
            ]
        };
        [at(0.0, 0.0), at(t, t.sin())]
    }

    /// **A harmonic row's extent holds its bulge, not its ends alone.**
    /// `v = sin t` is `0` at both ends of `[0, π]` and `1` between, so a
    /// hull of its ends misses the face's points over the bulge. Red if
    /// an axis the row is not monotone on is read by its ends.
    #[test]
    fn a_harmonic_rows_extent_holds_its_bulge() {
        let Some(Row {
            ends,
            axes: [AxisRead::Ends, AxisRead::Box(v)],
            ..
        }) = super::certified_lift(|lift| {
            row_of(
                &geom_brep::LiftedImage::Placed(arch()),
                (Interval::from_f64(0.0), Interval::from_f64(PI)),
                flat(PI),
                lift,
                (None, true),
            )
        })
        .flatten()
        else {
            panic!("the arch is read by its enclosure");
        };
        assert!(
            ends[0][0].lo() <= 0.0 && PI <= ends[1][0].hi() && v.hi() >= 1.0,
            "the arch is read at its ends on u and by its box on v: {ends:?} {v:?}"
        );
        let [(_, _), (_, top)] = hull(
            [super::certified_lift(|lift| {
                row_of(
                    &geom_brep::LiftedImage::Placed(arch()),
                    (Interval::from_f64(0.0), Interval::from_f64(PI)),
                    flat(PI),
                    lift,
                    (None, true),
                )
            })
            .flatten()]
            .into_iter(),
        )
        .expect("an extent");
        assert!(top >= 1.0, "the extent reaches the bulge: {top}");
    }

    /// A section ellipse's focal image on a cone: its slant
    /// `2 − 0.6·cos t`, greatest at the far vertex `t = π`.
    fn focal(sense: f64) -> Pcurve<f64> {
        Pcurve::FocalSection(geom_brep::FocalImage {
            u0: 0.4,
            t0: 0.0,
            second: geom_brep::Channel::Free {
                c: 2.0,
                a: -0.6,
                b: 0.0,
                l: 0.0,
            },
            beta: 0.3,
            sense,
        })
    }

    /// **A focal row's extent holds its arc: the slant's extreme between
    /// its ends, and every point of it.** The arc runs through the
    /// section's far vertex, where the slant is `2.6` and neither end's
    /// is over `2.38`; the reader itself ([`row_of`], and [`extent_of`]
    /// over it) is asked, with the row's own evaluator's ends, either
    /// sense. The extent holds the far vertex, the stored row at 201
    /// parameters of the span, both ends among them; on the azimuth,
    /// which is monotone, it is the two ends' hull and no wider (on the
    /// slant it is a superset, the chord-dip box). Red if the row is
    /// read by its ends, or its enclosure is drawn inside the arc on
    /// either axis.
    #[test]
    fn a_focal_rows_extent_holds_its_arc_and_its_slants_extreme() {
        for sense in [1.0, -1.0] {
            let p = focal(sense);
            let (t0, t1) = (PI - 1.2, PI + 0.9);
            let end = |t: f64| {
                let q = p.eval(t);
                [q.x, q.y].map(|x| Interval::from_bounds(x, x))
            };
            let row = || {
                super::certified_lift(|lift| {
                    row_of(
                        &geom_brep::LiftedImage::Placed(p.clone()),
                        (Interval::from_f64(t0), Interval::from_f64(t1)),
                        [end(t0), end(t1)],
                        lift,
                        (None, true),
                    )
                })
                .flatten()
            };
            assert!(
                matches!(
                    row(),
                    Some(Row {
                        axes: [AxisRead::Box(_), AxisRead::Box(_)],
                        ..
                    })
                ),
                "sense {sense}: the arc is read by its enclosure"
            );
            let [(u_lo, u_hi), (v_lo, v_hi)] = hull([row()].into_iter()).expect("an extent");
            let far = p.eval(PI);
            assert!(
                far.y > p.eval(t0).y.max(p.eval(t1).y) + 0.2,
                "the slant's extreme is between the ends: {far:?}"
            );
            assert!(
                v_hi >= far.y && u_lo <= far.x && far.x <= u_hi,
                "sense {sense}: the extent holds the far vertex {far:?}: {v_lo} {v_hi}"
            );
            let samples: Vec<_> = (0..=200)
                .map(|k| p.eval(t0 + (t1 - t0) * f64::from(k) / 200.0))
                .collect();
            for q in &samples {
                assert!(
                    u_lo <= q.x && q.x <= u_hi && v_lo <= q.y && q.y <= v_hi,
                    "sense {sense}: the extent holds the arc's point {q:?}: \
                     [{u_lo}, {u_hi}] × [{v_lo}, {v_hi}]"
                );
            }
            let (first, last) = (p.eval(t0).x, p.eval(t1).x);
            assert!(
                (u_hi - u_lo) <= (last - first).abs() * (1.0 + 1e-9),
                "sense {sense}: on the azimuth the extent is the two ends' hull: \
                 [{u_lo}, {u_hi}] against {first} {last}"
            );
        }
    }

    /// **A spline section's row gives its face an extent that holds it.**
    /// A rational quadratic on the unit cylinder, its height bulging past
    /// both ends, is stored as its projected image, which no closed form
    /// reads; its row is read by its chart box over its span, so the face
    /// has an extent, and the extent holds the image at 201 parameters.
    /// Red if a projected row reads `None` (no extent) or is read by its
    /// ends.
    #[test]
    fn a_spline_rows_extent_holds_its_projected_image() {
        // The ellipse `(cos θ, sin θ, 0.5·cos θ)`, `θ ∈ [−α, α]`, as a
        // rational quadratic: exactly on the cylinder, its height greatest
        // at `θ = 0`.
        let alpha = 1.1f64;
        let at = |x: f64, y: f64| geom_core::Point3::new(x, y, 0.5 * x);
        let net = geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2)
                .expect("a clamped quadratic"),
            vec![
                at(alpha.cos(), -alpha.sin()),
                at(1.0 / alpha.cos(), 0.0),
                at(alpha.cos(), alpha.sin()),
            ],
            vec![1.0, alpha.cos(), 1.0],
        )
        .expect("a rational quadratic");
        let (t0, t1) = net.domain();
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
        let surface = geom::Surface::Cylinder {
            frame: geom::Frame::new(
                geom_core::Point3::origin(),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let band = geom_core::predicate::Band::linear(geom_core::Tol::witness()).expect("a band");
        let p = geom_brep::chart_pcurve_over(&carrier, t0, t1, &surface, band)
            .expect("the ellipse lies on the cylinder");
        assert!(
            matches!(p, Pcurve::Projected(_)),
            "a spline's image is projected"
        );
        let end = |t: f64| {
            let q = p.eval(t);
            [q.x, q.y].map(|x| Interval::from_bounds(x, x))
        };
        let row = super::certified_lift(|lift| {
            row_of(
                &geom_brep::LiftedImage::Placed(p.clone()),
                (Interval::from_f64(t0), Interval::from_f64(t1)),
                [end(t0), end(t1)],
                lift,
                (None, true),
            )
        })
        .flatten();
        assert!(
            matches!(
                row,
                Some(Row {
                    axes: [AxisRead::Box(_), AxisRead::Box(_)],
                    ..
                })
            ),
            "read by its box"
        );
        let [(u_lo, u_hi), (v_lo, v_hi)] = hull([row].into_iter()).expect("an extent");
        let top = (0..=200)
            .map(|k| p.eval(t0 + (t1 - t0) * f64::from(k) / 200.0))
            .inspect(|q| {
                assert!(
                    u_lo <= q.x && q.x <= u_hi && v_lo <= q.y && q.y <= v_hi,
                    "the extent holds {q:?}: [{u_lo}, {u_hi}] × [{v_lo}, {v_hi}]"
                );
            })
            .map(|q| q.y)
            .fold(f64::NEG_INFINITY, f64::max);
        assert!(
            top > p.eval(t0).y.max(p.eval(t1).y) + 0.1,
            "the height's extreme is between the ends: {top}"
        );
    }

    /// The clamped net of `degree` through the chart points `points`, its
    /// interior knots `inner`, over `[0, 1]`.
    fn chart_net(degree: usize, inner: &[f64], points: &[[f64; 2]]) -> Pcurve<Interval> {
        let ends = |x: f64| core::iter::repeat_n(x, degree + 1);
        let knots = ends(0.0).chain(inner.iter().copied()).chain(ends(1.0));
        let net = geom::NurbsCurve2::new(
            geom_core::spline::KnotVector::clamped(knots.collect(), degree).expect("knots"),
            points
                .iter()
                .map(|p| geom_core::Point2::new(p[0], p[1]))
                .collect(),
            vec![1.0; points.len()],
        )
        .expect("a net");
        let row = Pcurve::General(std::sync::Arc::new(net));
        super::certified_lift(|lift| super::bracketed(&row, lift))
            .flatten()
            .expect("a row")
    }

    /// [`super::box_of`] over `[t0, t1]`, `[u, v]`, checked to lie in the
    /// row's own box and to hold the row at 801 parameters, half of them in
    /// its first and last thousandths.
    fn boxed_at_its_ends(row: &Pcurve<Interval>, (t0, t1): (f64, f64)) -> [(f64, f64); 2] {
        let one = Interval::from_f64;
        let sides = |w: geom_brep::ChartWindow<Interval>| {
            [(w.u_min.lo(), w.u_max.hi()), (w.v_min.lo(), w.v_max.hi())]
        };
        let read = super::box_of(row, (one(t0), one(t1))).expect("a box");
        let read = read.map(|x| (x.lo(), x.hi()));
        let own = sides(row.chart_box(one(t0), one(t1)));
        for k in 0..2 {
            assert!(own[k].0 <= read[k].0 && read[k].1 <= own[k].1, "no wider");
        }
        for n in 0..=800_u32 {
            let s = match n {
                0..200 => f64::from(n) * 5e-6,
                200..400 => 1.0 - f64::from(n - 200) * 5e-6,
                _ => f64::from(n - 400) / 400.0,
            };
            let t = (t0 + (t1 - t0) * s).min(t1);
            let point = sides(row.chart_box(one(t), one(t)));
            for k in 0..2 {
                assert!(
                    read[k].0 <= point[k].1 && point[k].0 <= read[k].1,
                    "t = {t} on axis {k}: {:?} outside {:?}",
                    point[k],
                    read[k]
                );
            }
        }
        read
    }

    /// **A projected row's box ends where the row does** ([`super::box_of`]):
    /// a cubic on the ring torus `(2, 0.5)`, its latitude rising toward `1.5`,
    /// read over a part of its span that ends inside a leg, as a section's
    /// edge ends inside its spline. Its own box runs past the row's end by
    /// more than `1e-6`, over its last thousandth alone too. One rises
    /// throughout and one falls first, so that its rate has no one sign over
    /// the span. The box read ends within `1e-12` of the row's own end, at either
    /// end of its parameter, and holds the row. Red if every stretch is read by
    /// its box, or the span is not cut.
    #[test]
    fn a_projected_rows_box_ends_where_the_row_does() {
        // On the torus at the control points, so at the ends; within a few
        // millimetres of it between, which the band admits. The row is the
        // cubic's projection either way.
        let on = |turns: bool, s: f64| {
            // Falling first, it rises from the third point as the other does.
            let up = if turns { s.max(2.0 / 3.0 - s) } else { s };
            let (u, v) = (0.7 + 0.2 * s, 0.8 + 0.7 * up);
            let rho = 2.0 + 0.5 * f64::cos(v);
            Point3::new(rho * f64::cos(u), rho * f64::sin(u), 0.5 * f64::sin(v))
        };
        let surface = geom::Surface::Torus {
            frame: geom::Frame::new(
                Point3::origin(),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            ),
            ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
        };
        let band = geom_core::Band::new(0.02, 0.2).expect("a band over the fit");
        let (t0, t1) = (0.07, 0.93);
        for (turns, turned) in [(false, false), (false, true), (true, false), (true, true)] {
            let mut points: Vec<_> = (0..=9).map(|k| on(turns, f64::from(k) / 9.0)).collect();
            if turned {
                points.reverse();
            }
            let ends = |x: f64| core::iter::repeat_n(x, 4);
            let knots = ends(0.0)
                .chain((1..=6).map(|k| f64::from(k) / 7.0))
                .chain(ends(1.0));
            let weights = vec![1.0; points.len()];
            let net = geom::NurbsCurve3::new(
                geom_core::spline::KnotVector::clamped(knots.collect(), 3)
                    .expect("a clamped cubic"),
                points,
                weights,
            )
            .expect("a net");
            let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
            let row = geom_brep::chart_pcurve_over(&carrier, t0, t1, &surface, band)
                .expect("a row on the torus");
            assert!(matches!(row, Pcurve::Projected(_)), "a projected row");
            let row = super::certified_lift(|lift| super::bracketed(&row, lift))
                .flatten()
                .expect("a row");
            let one = Interval::from_f64;
            let top = |x: f64, y: f64| row.chart_box(one(x), one(y)).v_max.hi();
            let end = top(if turned { t0 } else { t1 }, if turned { t0 } else { t1 });
            let part = (t1 - t0) / 1024.0;
            let last = if turned {
                top(t0, t0 + part)
            } else {
                top(t1 - part, t1)
            };
            assert!(
                end + 1e-6 < last,
                "its own box is loose there, turns {turns}: {last} for {end}"
            );
            let [_, (_, hi)] = boxed_at_its_ends(&row, (t0, t1));
            assert!(
                (hi - end).abs() < 1e-12,
                "turns {turns}, turned {turned}: {hi} for {end}"
            );
        }
    }

    /// **What a row really does past its end's line stays in its box**
    /// ([`super::box_of`]), so a cell the face reaches into past a corner is
    /// not missed: rows that come to the line `u = 0` and run `3 ε` and `30 ε`
    /// past it, turning back within their last ten-thousandth to end on it; that
    /// do so earlier; and that start on it and leave past it by that much, as
    /// the next edge of a corner a little reflex does. Each either way round.
    /// Red if a stretch whose rate has no one sign is read at its ends.
    #[test]
    fn a_row_that_runs_past_its_ends_line_keeps_that_in_its_box() {
        let eps = geom_core::Tol::witness().eps();
        for past in [3.0 * eps, 30.0 * eps] {
            // Control points at `−2·past` put a parabola's leg past the line
            // by at least half that.
            let late = [[0.3, 0.0], [0.1, 0.4], [-2.0 * past, 0.5], [0.0, 0.5]];
            let early = [
                [0.3, 0.0],
                [-2.0 * past, 0.3],
                [-2.0 * past, 0.4],
                [0.0, 0.5],
            ];
            let leaves = [[0.0, 0.5], [-0.5 * past, 0.7], [-past, 1.0]];
            for (what, degree, inner, points) in [
                ("late", 2, &[1.0 - 1e-4][..], &late[..]),
                ("early", 2, &[0.5][..], &early[..]),
                ("leaves", 2, &[][..], &leaves[..]),
            ] {
                for turned in [false, true] {
                    let (mut points, mut inner) = (points.to_vec(), inner.to_vec());
                    if turned {
                        points.reverse();
                        inner = inner.iter().map(|t| 1.0 - t).collect();
                    }
                    let row = chart_net(degree, &inner, &points);
                    let [(lo, _), _] = boxed_at_its_ends(&row, (0.0, 1.0));
                    assert!(
                        lo < -0.9 * past,
                        "{what}, turned {turned}, {past:e} past: kept to {lo:e}"
                    );
                }
            }
        }
    }

    /// **What a row does inside a stretch stays in its box** ([`super::box_of`]):
    /// a row that rises throughout but for one stretch, in whose middle it goes
    /// up past every other point of it, down past them, and on up, so that its
    /// rate is positive at the stretch's two ends and at every cut. One for each
    /// stretch, on either axis, each way round. Red if a stretch is dropped, or
    /// if a rate is read at a stretch's ends for the whole of it.
    #[test]
    fn a_row_that_turns_twice_in_a_stretch_keeps_both_turns_in_its_box() {
        // Forty knot spans; a control point stands over the middle of each.
        const N: u32 = 40;
        let inner: Vec<f64> = (1..N).map(|k| f64::from(k) / f64::from(N)).collect();
        for w in super::CUTS.windows(2) {
            let middle = 0.5 * (w[0] + w[1]) * f64::from(N);
            for (flip, turned) in [(false, false), (false, true), (true, false), (true, true)] {
                let mut points: Vec<[f64; 2]> = (0..N + 2)
                    .map(|k| {
                        let s = (f64::from(k) - 0.5).clamp(0.0, f64::from(N));
                        let bump = match s - middle {
                            d if (-1.5..-0.4).contains(&d) => 1.0,
                            d if (0.4..1.5).contains(&d) => -1.0,
                            _ => 0.0,
                        };
                        let p = [0.01 * s + bump, 0.02 * s];
                        if flip { [p[1], p[0]] } else { p }
                    })
                    .collect();
                if turned {
                    points.reverse();
                }
                let row = chart_net(2, &inner, &points);
                let k = usize::from(flip);
                for t in super::CUTS {
                    let at = Interval::from_f64(t);
                    let rate = row.rate_box(at, at).expect("a rate");
                    let rate = [(rate.u_min, rate.u_max), (rate.v_min, rate.v_max)][k];
                    let (lo, hi) = if turned {
                        (-rate.1.hi(), -rate.0.lo())
                    } else {
                        (rate.0.lo(), rate.1.hi())
                    };
                    assert!(0.0 < lo && lo <= hi, "rising at the cut {t}: {lo} to {hi}");
                }
                let read = boxed_at_its_ends(&row, (0.0, 1.0))[k];
                assert!(
                    read.0 < -0.3 && 0.7 < read.1,
                    "a bulge in {w:?}, on axis {k}, turned {turned}: {read:?}"
                );
            }
        }
    }

    /// **A row with no rate enclosure is read by its box** ([`super::box_of`]):
    /// a spiric wall of a plane past the torus's inner equator, whose rate is
    /// refused though its chart box is not. Over the outer equator it turns, and
    /// its two ends are one azimuth. Red if a refused rate is read as one of a
    /// sign.
    #[test]
    fn a_row_with_no_rate_is_read_by_its_box() {
        let one = Interval::from_f64;
        let row = Pcurve::Spiric {
            major: one(2.0),
            minor: one(0.5),
            offset: one(1.9),
            image: geom_brep::SpiricImage::Wall {
                u0: one(0.0),
                v0: one(0.0),
                sense: one(1.0),
                torus: geom_brep::WallTorus::Own,
            },
        };
        assert!(row.rate_box(one(-0.1), one(0.1)).is_err(), "no rate");
        let [(_, hi), _] = boxed_at_its_ends(&row, (-0.4, 0.4));
        let azimuth = |t: f64| {
            let rho = 2.0 + 0.5 * t.cos();
            (rho * rho - 1.9 * 1.9).sqrt().atan2(1.9)
        };
        assert!(azimuth(0.4) + 1e-3 < azimuth(0.0), "it turns");
        assert!(azimuth(0.0) <= hi, "{hi} for {}", azimuth(0.0));
    }

    /// **A fit read beside its deck element is read on the lift's sheet**
    /// (DL5.3): the stored fit moved one unit of `u`, boxed for the extent
    /// ([`row_of`]) and read at the interval scalar for the certificate
    /// ([`row_at_interval`]), holds the fit's points plus the translation.
    /// Built with `PCERT_RADIAL_PAIR_MUTANT=clearance-beside-unmoved`, both
    /// read the stored sheet.
    #[test]
    fn a_fit_read_beside_is_boxed_and_read_where_its_sheet_is() {
        let row = crate::pcurves::fitted_row_for_tests();
        let (t0, t1) = row.params();
        let by = geom_core::Vec2::new(1.0, 0.0);
        let image = geom_brep::LiftedImage::Beside {
            stored: row.pcurve().clone(),
            by,
        };
        let lifted = |t: f64| image.eval(t);
        let end = |t: f64| {
            let q = lifted(t);
            [q.x, q.y].map(|x| Interval::from_bounds(x, x))
        };
        let span = (Interval::from_f64(t0), Interval::from_f64(t1));
        let boxed = super::certified_lift(|lift| {
            row_of(&image, span, [end(t0), end(t1)], lift, (None, true))
        })
        .flatten()
        .expect("a fit beside reads a row");
        let [(u_lo, u_hi), (v_lo, v_hi)] = hull([Some(boxed)].into_iter()).expect("an extent");
        let read = super::certified_lift(|lift| row_at_interval(&image, span, lift))
            .flatten()
            .expect("a fit beside is read at the interval scalar");
        for k in 0..=50 {
            let t = t0 + (t1 - t0) * f64::from(k) / 50.0;
            let q = lifted(t);
            assert!(
                u_lo <= q.x && q.x <= u_hi && v_lo <= q.y && q.y <= v_hi,
                "the extent holds the point on the lift's sheet {q:?}: \
                 [{u_lo}, {u_hi}] × [{v_lo}, {v_hi}]"
            );
            let r = read.0.eval(Interval::from_f64(t));
            assert!(
                r.x.lo() <= q.x && q.x <= r.x.hi() && r.y.lo() <= q.y && q.y <= r.y.hi(),
                "the interval reading holds {q:?}: {r:?}"
            );
        }
    }

    /// **A net row gives its face an extent that holds it.** A stated
    /// net whose height bulges well past both its ends is read by its
    /// chart box over its span (the net's hull), so the face has an
    /// extent, and the extent holds the net at 201 parameters, the bulge
    /// included. Red if a net row reads `None` (no extent) or is read by
    /// its ends.
    #[test]
    fn a_stated_net_rows_extent_holds_its_net() {
        let net = geom::NurbsCurve2::new(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2)
                .expect("a clamped quadratic"),
            vec![
                geom_core::Point2::new(0.2, 0.0),
                geom_core::Point2::new(0.4, 2.0),
                geom_core::Point2::new(0.7, 1.8),
                geom_core::Point2::new(0.9, 0.1),
            ],
            vec![1.0; 4],
        )
        .expect("a net");
        // A stated net: a fit is made only by the fitted lane's door.
        let p = Pcurve::General(std::sync::Arc::new(net));
        let end = |t: f64| {
            let q = p.eval(t);
            [q.x, q.y].map(|x| Interval::from_bounds(x, x))
        };
        let row = super::certified_lift(|lift| {
            row_of(
                &geom_brep::LiftedImage::Placed(p.clone()),
                (Interval::from_f64(0.0), Interval::from_f64(1.0)),
                [end(0.0), end(1.0)],
                lift,
                (None, true),
            )
        })
        .flatten();
        assert!(
            matches!(
                row,
                Some(Row {
                    axes: [AxisRead::Box(_), AxisRead::Box(_)],
                    ..
                })
            ),
            "read by its box"
        );
        let [(u_lo, u_hi), (v_lo, v_hi)] = hull([row].into_iter()).expect("an extent");
        let top = (0..=200)
            .map(|k| p.eval(f64::from(k) / 200.0))
            .inspect(|q| {
                assert!(
                    u_lo <= q.x && q.x <= u_hi && v_lo <= q.y && q.y <= v_hi,
                    "the extent holds {q:?}: [{u_lo}, {u_hi}] × [{v_lo}, {v_hi}]"
                );
            })
            .map(|q| q.y)
            .fold(f64::NEG_INFINITY, f64::max);
        assert!(
            top > p.eval(0.0).y.max(p.eval(1.0).y) + 1.0,
            "the height's extreme is between the ends: {top}"
        );
    }

    /// A spiric's wall image: `R = 2`, `r = 0.5`, `d = 0.3`, on the
    /// carrier's own torus or its mirror, wound with `sense`.
    fn wall(sense: f64, torus: geom_brep::WallTorus) -> Pcurve<f64> {
        Pcurve::Spiric {
            major: 2.0,
            minor: 0.5,
            offset: 0.3,
            image: geom_brep::SpiricImage::Wall {
                u0: 0.4,
                v0: TAU,
                sense,
                torus,
            },
        }
    }

    /// **A wall row's lift is the pcurve's own image**
    /// ([`super::row_at_interval`], read as the certificate's chart curve):
    /// its chart point encloses the pcurve's at each parameter, wound
    /// either way on either torus, and a sense that is no unit sign is
    /// not read. Red if the lift moves the row, or the azimuth's sign
    /// forgets the torus's.
    #[test]
    fn a_wall_rows_lift_is_its_pcurves_image() {
        use geom_brep::WallTorus::{Mirror, Own};
        let curve = |p: &Pcurve<f64>| {
            super::certified_lift(|lift| {
                super::row_at_interval(
                    &geom_brep::LiftedImage::Placed(p.clone()),
                    (Interval::from_f64(-2.0), Interval::from_f64(3.0)),
                    lift,
                )
            })
            .flatten()
            .and_then(|(row, span)| crate::injective::ChartCurve::of(row, span, false))
        };
        for (sense, torus) in [(1.0, Own), (-1.0, Own), (1.0, Mirror), (-1.0, Mirror)] {
            let p = wall(sense, torus);
            let w = curve(&p).expect("a wall image");
            assert!(w.wall().is_some(), "{sense} {torus:?}: read as a wall");
            for k in 0..8 {
                let t = -2.0 + 0.6 * f64::from(k);
                let q = p.eval(t);
                let [u, v] = w.at(geom_core::interval::Interval::from_bounds(t, t));
                assert!(
                    u.lo() <= q.x && q.x <= u.hi() && v.lo() <= q.y && q.y <= v.hi(),
                    "{sense} {torus:?} at {t}: {q:?} outside {u:?} × {v:?}"
                );
            }
        }
        assert!(curve(&wall(0.5, Own)).is_none(), "no unit sign");
    }

    /// **A wall row's extent holds its bulge**: over `t ∈ [−1, 1]` its
    /// azimuth `atan2(f, d)` is greatest at `t = 0`, between its ends.
    /// Red if a wall row is read by its ends.
    #[test]
    fn a_wall_rows_extent_holds_its_bulge() {
        let p = wall(1.0, geom_brep::WallTorus::Own);
        let end = |t: f64| {
            let q = p.eval(t);
            [q.x, q.y].map(|x| geom_core::interval::Interval::from_bounds(x, x))
        };
        let Some(Row {
            axes: [AxisRead::Box(u), _],
            ..
        }) = super::certified_lift(|lift| {
            row_of(
                &geom_brep::LiftedImage::Placed(p.clone()),
                (Interval::from_f64(-1.0), Interval::from_f64(1.0)),
                [end(-1.0), end(1.0)],
                lift,
                (None, true),
            )
        })
        .flatten()
        else {
            panic!("the wall is read by its enclosure");
        };
        let top = p.eval(0.0).x;
        assert!(
            top > p.eval(1.0).x && u.hi() >= top,
            "the enclosure holds the bulge {top}: {u:?}"
        );
    }

    /// A row stated by its chain-order ends `[u, v]`, monotone on both
    /// axes, holding `held` where it is a coordinate line, entered at
    /// `joint`.
    fn stated(
        ends: [[(f64, f64); 2]; 2],
        held: Option<Axis>,
        joint: Option<Point3<Interval>>,
    ) -> Option<Row> {
        Some(Row {
            ends: ends.map(|p| p.map(|(lo, hi)| Interval::from_bounds(lo, hi))),
            axes: [AxisRead::Ends; 2],
            held,
            joint,
            meets: true,
        })
    }

    /// The vertex the arc is entered at, as a chart with a singular set
    /// would test it against its poles.
    fn corner() -> Point3<Interval> {
        Point3::new(
            Interval::from_f64(1.0),
            Interval::from_f64(0.0),
            Interval::from_f64(0.0),
        )
    }

    /// The chain the extent row read: the line `u = line` up to `v = 1`,
    /// an arc moving on `u` out to `π/2` entered at `entry`, the line
    /// `u = π/2` down, and back along `v = 0`.
    fn corner_chain(entry: (f64, f64), line: (f64, f64)) -> Vec<Option<Row>> {
        let h = core::f64::consts::FRAC_PI_2;
        vec![
            stated(
                [[line, (0.0, 0.0)], [line, (1.0, 1.0)]],
                Some(Axis::U),
                None,
            ),
            stated(
                [[entry, (1.0, 1.0)], [(h, h), (1.0, 1.0)]],
                Some(Axis::V),
                Some(corner()),
            ),
            stated(
                [[(h, h), (1.0, 1.0)], [(h, h), (0.0, 0.0)]],
                Some(Axis::U),
                None,
            ),
            stated(
                [[(h, h), (0.0, 0.0)], [line, (0.0, 0.0)]],
                Some(Axis::V),
                None,
            ),
        ]
    }

    /// **A corner is read once: a row moving into a held line ends there
    /// on the two enclosures' overlap.** The arc's entry is read
    /// `±4.3e-14` about `u = 0` and the line holds `u = 0` exactly, so
    /// the extent's `u` starts at `0`, not past the line. Red if the
    /// joint is not met.
    #[test]
    fn a_monotone_row_entering_from_a_held_line_ends_on_the_line() {
        let [(u_lo, _), _] =
            hull(corner_chain((-4.3e-14, 4.3e-14), (0.0, 0.0)).into_iter()).expect("an extent");
        assert_eq!(u_lo, 0.0, "the extent starts on the line u = 0");
    }

    /// A row read by its box on both axes, `ends` in chain order.
    fn boxed(ends: [[f64; 2]; 2], u: (f64, f64), v: (f64, f64)) -> Option<Row> {
        let at = |x: f64| Interval::from_f64(x);
        Some(Row {
            ends: ends.map(|p| p.map(at)),
            axes: [
                AxisRead::Box(Interval::from_bounds(u.0, u.1)),
                AxisRead::Box(Interval::from_bounds(v.0, v.1)),
            ],
            held: None,
            joint: None,
            meets: true,
        })
    }

    /// A torus face's outer loop through its seam's two uses, `u = 0` and
    /// `u = 2π`, between the parallels `v = 0` and `v = π`, the parallel
    /// `v = π` notched from `u = a` to `u = b` by `notch`.
    fn seamed_loop(a: f64, b: f64, notch: Option<Row>) -> Vec<Option<Row>> {
        let x = |u: f64| (u, u);
        vec![
            stated([[x(0.0), x(PI)], [x(a), x(PI)]], Some(Axis::V), None),
            notch,
            stated([[x(b), x(PI)], [x(TAU), x(PI)]], Some(Axis::V), None),
            stated([[x(TAU), x(PI)], [x(TAU), x(0.0)]], Some(Axis::U), None),
            stated([[x(TAU), x(0.0)], [x(0.0), x(0.0)]], Some(Axis::V), None),
            stated([[x(0.0), x(0.0)], [x(0.0), x(PI)]], Some(Axis::U), None),
        ]
    }

    /// **A curved row bounds the hull by its own box, a turn wide or
    /// not**: a loop through a seam's two uses, notched by a curve. The
    /// hull spans the seam's turn of `u`, and `v` is `[0, π]` whether the
    /// notch's box is `0.1` or a whole turn of `u` wide, as an oval's
    /// round a tube is. Red if a row a turn wide on one axis costs the
    /// hull on the other.
    #[test]
    fn a_curved_row_a_turn_wide_on_one_axis_leaves_the_other_bounded() {
        for u in [(1.3, 1.4), (0.0, TAU)] {
            let notch = boxed([[1.3, PI], [1.4, PI]], u, (2.97, PI));
            assert_eq!(
                hull(seamed_loop(1.3, 1.4, notch).into_iter()),
                Some([(0.0, TAU), (0.0, PI)]),
                "a notch over {u:?}: the seam's turn of u, v from parallel to parallel"
            );
        }
    }

    /// **A corner met may trim a loop that winds to a hull short of its
    /// turn, and the hull of its rows still spans it**: a helix a turn
    /// wide, its far end enclosed two ulps deep, down a line held one ulp
    /// short of a turn on. Red if the hull of the rows is trimmed too: it
    /// is what `injective::face_extent` reads the turn off.
    #[test]
    fn a_winding_loop_trimmed_at_a_corner_spans_its_turn_in_its_rows() {
        let x = |u: f64| (u, u);
        let on = 0.3 + TAU;
        let short = on.next_down();
        let helix = stated(
            [[x(0.3), x(0.0)], [(short.next_down(), on), x(1.0)]],
            None,
            None,
        )
        .map(|r| Row { meets: false, ..r });
        let line = stated(
            [[x(short), x(1.0)], [x(short), x(0.0)]],
            Some(Axis::U),
            None,
        );
        let h = extent_of(super::Meet::Enclosed, [helix, line].into_iter()).expect("an extent");
        let turn = |(lo, hi)| crate::injective::whole_turn(lo, hi);
        assert_eq!(h.met[0], (0.3, short), "met on the line");
        assert!(!turn(h.met[0]), "short of a turn");
        assert!(turn(h.unmet[0]), "a turn in its rows: {:?}", h.unmet[0]);
    }

    /// **The rows' own hull holds the one ended at a line, on a loop that
    /// winds too**: a section read by its box once round and past a turn,
    /// down a line short of one. Its own hull spans the turn, and every row
    /// ended at a line lies within it, so a winding asked of the own hull
    /// ([`injective::Hulls::own`](crate::injective::Hulls::own)) is asked
    /// of both. Red if the own hull is trimmed.
    #[test]
    fn the_rows_own_hull_holds_the_one_ended_at_a_line_on_a_winding_loop() {
        let x = |u: f64| (u, u);
        let (on, short) = (0.3 + TAU + 1e-12, 0.3 + TAU - 1e-12);
        let section = boxed([[0.3, 0.0], [on, 1.0]], (0.3, on), (0.0, 1.0))
            .map(|r| Row { meets: false, ..r });
        let line = stated(
            [[x(short), x(1.0)], [x(short), x(0.0)]],
            Some(Axis::U),
            Some(corner()),
        );
        let h = super::hulls_of(
            super::Meet::Enclosed,
            [section, line].into_iter(),
            |_, _, _| {
                Some(super::Past {
                    rest: Interval::from_bounds(0.3, short),
                    far: Interval::from_f64(2e-12),
                })
            },
        )
        .expect("an extent");
        let own = h.unmet;
        let trimmed = h.trimmed.expect("ended at the line");
        assert_eq!(trimmed.pieces.len(), 1, "the section, at its far end alone");
        assert!(crate::injective::whole_turn(own[0].0, own[0].1), "{own:?}");
        let held = |k: usize, (lo, hi): (f64, f64)| own[k].0 <= lo && hi <= own[k].1;
        for row in &trimmed.rows {
            assert!(held(0, row[0]) && held(1, row[1]), "{row:?} in {own:?}");
        }
        for p in &trimmed.pieces {
            assert!(held(p.axis.index(), p.rest), "{p:?} in {own:?}");
        }
    }

    /// **A spline net's joint is not met**: its two rows' ends need hold
    /// no common point, its joint stating a chart-space gap, so the arc
    /// keeps its own entry. Red if a spline chart's corner is met.
    #[test]
    fn a_spline_nets_joint_is_not_met() {
        let h = extent_of(
            super::Meet::Not,
            corner_chain((-4.3e-14, 4.3e-14), (0.0, 0.0)).into_iter(),
        )
        .expect("an extent");
        assert_eq!(h.met[0].0, -4.3e-14, "the arc's own entry");
        assert!(h.corners.is_empty(), "nothing met, nothing recorded");
    }

    /// **On a chart with no singular set a disjoint pair at a joint is
    /// not met**: the arc keeps its own entry, a turn away, and nothing
    /// is recorded. Red if the meet takes either end (or panics, as a
    /// loud meet of the two did).
    #[test]
    fn a_disjoint_joint_on_a_chart_with_no_singular_set_keeps_its_own_end() {
        let h = extent_of(
            super::Meet::Enclosed,
            corner_chain((-TAU - 1e-14, -TAU + 1e-14), (0.0, 0.0)).into_iter(),
        )
        .expect("an extent");
        assert_eq!(h.met[0].0, -TAU - 1e-14, "the arc's own entry");
        assert_eq!(h.met, h.unmet, "nothing met");
        assert!(h.corners.is_empty(), "nothing recorded");
    }

    /// **The coaxial seam's joint at `Interval`**: on the torus of
    /// `B − A`, the row holding `v` at the vertex `(1 + √3/10, 0.1, 0)`
    /// encloses `v = −π/6`, and the column `u = 0` leaving it is read at
    /// its edge's stored parameter, `1.8e-14` past `π/6`, an enclosure of
    /// its own image there that misses the row's by `1.5e-14`. The two
    /// are not met and the extent is read, the column's end its own. Red
    /// if the disjoint pair is met or the extent is lost.
    #[test]
    fn the_coaxial_seams_disjoint_joint_reads_the_unmet_ends() {
        let held = (-0.523_598_775_598_302_8, -0.523_598_775_598_293);
        let entry = (-0.523_598_775_598_318_7, -0.523_598_775_598_314_6);
        let (q, p) = (core::f64::consts::FRAC_PI_4, (-PI, -PI));
        let chain = [
            stated([[(q, q), held], [(0.0, 0.0), held]], Some(Axis::V), None),
            stated([[(0.0, 0.0), entry], [(0.0, 0.0), p]], Some(Axis::U), None),
            stated([[(0.0, 0.0), p], [(q, q), p]], Some(Axis::V), None),
            stated([[(q, q), p], [(q, q), held]], Some(Axis::U), None),
        ];
        let h = extent_of(super::Meet::Enclosed, chain.into_iter()).expect("an extent");
        assert_eq!(h.met, h.unmet, "the disjoint joint is not met");
        assert_eq!(h.met[1], (-PI, held.1), "v from −π to the held line");
    }

    /// **On a chart with a singular set a pair that does not overlap is
    /// read as it is, and a corner the meet narrows is recorded by its
    /// vertex**, with the hull of the rows' own ends beside it, for the
    /// reader to decide the vertex off the singular set. Red if a
    /// narrowed corner goes unrecorded, or a disjoint pair is met.
    #[test]
    fn a_corner_on_a_chart_with_a_singular_set_is_recorded_by_its_vertex() {
        let h = extent_of(
            super::Meet::Recorded,
            corner_chain((-4.3e-14, 4.3e-14), (0.0, 0.0)).into_iter(),
        )
        .expect("an extent");
        assert_eq!(h.met[0].0, 0.0, "met on the line");
        assert_eq!(h.unmet[0].0, -4.3e-14, "the arc's own entry, unmet");
        assert_eq!(h.corners.len(), 1, "one corner narrowed: {:?}", h.corners);
        assert!(
            h.corners[0].is_some_and(|q| q.x.lo() == 1.0),
            "recorded at its vertex"
        );
        let apart = extent_of(
            super::Meet::Recorded,
            corner_chain((-TAU - 1e-14, -TAU + 1e-14), (0.0, 0.0)).into_iter(),
        )
        .expect("an extent");
        assert!(apart.met[0].0 <= -TAU, "a turn away, read as it is");
        assert!(apart.corners.is_empty(), "nothing narrowed");
    }

    /// **The closing joint of a lift that winds is not met**, read through
    /// [`super::lifted_rows`]: the unit square's chain at `Interval`, each
    /// row over a computed span so its moving end has width, once closed
    /// and once stated winding a turn of `u`. Closed, the bottom row's
    /// entry meets the left column's `u = 0`; winding, it keeps its own
    /// enclosure, which reaches below `0`. Red if the closing joint is met
    /// on a lift that winds.
    #[test]
    fn the_closing_joint_of_a_lift_that_winds_is_not_met() {
        use crate::joint::{Deck, Winding};
        use crate::pcurves::{Lift as Chain, LiftedRow};
        let f = Interval::from_f64;
        let span = (f(0.1) + f(0.2), f(1.2) + f(1.0));
        let row = |v: f64, u: (f64, f64)| {
            LiftedRow::stated_for_tests(Pcurve::iso_row(f(v), (f(u.0), f(u.1)), span), span, true)
        };
        let column = |u: f64, v: (f64, f64)| {
            LiftedRow::stated_for_tests(
                Pcurve::iso_column(f(u), (f(v.0), f(v.1)), span),
                span,
                true,
            )
        };
        let square = || {
            vec![
                row(0.0, (0.0, 1.0)),
                column(1.0, (0.0, 1.0)),
                row(1.0, (1.0, 0.0)),
                column(0.0, (1.0, 0.0)),
            ]
        };
        let lo = |winding: Deck| {
            let chain = Chain::stated_for_tests(square(), Some(Winding { deck: winding }));
            let rows = super::certified_lift(|lift| {
                super::lifted_rows(
                    &chain,
                    lift,
                    |_| None,
                    |p, t| {
                        let q = p.eval(t);
                        [lift.of(q.x), lift.of(q.y)]
                    },
                )
            })
            .expect("the rows certify");
            assert_eq!(
                rows.iter().map(|r| r.map(|r| r.meets)).collect::<Vec<_>>(),
                vec![
                    Some(chain.closes_in_chart()),
                    Some(true),
                    Some(true),
                    Some(true)
                ],
                "only the closing joint of a winding lift is not met"
            );
            extent_of(super::Meet::Enclosed, rows.into_iter())
                .expect("an extent")
                .met[0]
                .0
        };
        assert_eq!(
            lo(Deck::IDENTITY),
            0.0,
            "closed: the entry meets the column"
        );
        let turn = Deck {
            u: 1,
            ..Deck::IDENTITY
        };
        assert!(lo(turn) < 0.0, "winding: the entry keeps its own end");
    }

    /// The clamped net of `degree` through `points`, its interior knots
    /// `inner`, over `[0, 1]`, as a chart row, and the curve it is on a
    /// cylinder of radius `radius` near the chart's origin: the chart unrolled
    /// on the tangent plane there, which holds the cylinder to the square of
    /// the azimuth.
    fn overrun(
        degree: usize,
        inner: &[f64],
        points: &[[f64; 2]],
        radius: f64,
    ) -> (Pcurve<Interval>, geom::Curve3<Interval>) {
        let knots = || {
            let ends = |x: f64| core::iter::repeat_n(x, degree + 1);
            let all = ends(0.0).chain(inner.iter().copied()).chain(ends(1.0));
            geom_core::spline::KnotVector::clamped(all.collect(), degree).expect("knots")
        };
        let weights = || vec![1.0; points.len()];
        let chart = points.iter().map(|p| geom_core::Point2::new(p[0], p[1]));
        let net = geom::NurbsCurve2::new(knots(), chart.collect(), weights()).expect("a net");
        let space = points
            .iter()
            .map(|p| Point3::new(radius, radius * p[0], p[1]));
        let curve = geom::NurbsCurve3::new(knots(), space.collect(), weights()).expect("a net");
        let row = Pcurve::General(std::sync::Arc::new(net));
        (
            super::certified_lift(|lift| super::bracketed(&row, lift))
                .flatten()
                .expect("a row"),
            geom::Curve3::Nurbs(std::sync::Arc::new(curve)).fixture_at(geom_core::lift::Embed),
        )
    }

    /// The vertex on the seam `u = 0` at the height `v`, on the cylinder of
    /// radius `radius`.
    fn on_seam(radius: f64, v: f64) -> Point3<Interval> {
        Point3::new(
            Interval::from_f64(radius),
            Interval::from_f64(0.0),
            Interval::from_f64(v),
        )
    }

    /// [`super::past_line`] at the seam `u = 0`, the row's end the high one
    /// where `high`.
    fn read_past(
        (row, curve): &(Pcurve<Interval>, geom::Curve3<Interval>),
        high: bool,
        v: Point3<Interval>,
    ) -> Option<super::Past> {
        let line = Interval::from_f64(0.0);
        super::past_line(row, curve, ((0.0, 1.0), high), (Axis::U, line), v)
    }

    /// The overrun of the rows below: `3e-12` rad, as the donut's section
    /// stores it.
    const OVER: f64 = 3e-12;

    /// **A row that ends past its neighbour's line is read up to the line,
    /// and every point of it on the line's near side is kept**
    /// ([`super::past_line`]): a section's row that comes to the seam from
    /// either side and ends [`OVER`] past it, at either end of its span. The
    /// rest of the row and the line between them hold the row at 4,001
    /// parameters, its last thousandth among them, wherever it is not past
    /// the line, and the piece left out is within `1e-10` m of its vertex.
    /// Red if the piece left out is longer than what lies past the line and
    /// a little more, runs the wrong way, or is measured at its end alone.
    #[test]
    fn a_row_that_ends_past_its_neighbours_line_is_read_up_to_it() {
        for side in [1.0, -1.0] {
            for high in [true, false] {
                let mut points = [[0.3, 0.0], [0.2, 0.3], [0.1, 0.4], [-OVER, 0.5]];
                for p in &mut points {
                    p[0] *= side;
                }
                if !high {
                    points.reverse();
                }
                let posed = overrun(3, &[], &points, 1.0);
                let past = read_past(&posed, high, on_seam(1.0, 0.5)).expect("read");
                let kept = (past.rest.lo().min(0.0), past.rest.hi().max(0.0));
                assert!(
                    if side > 0.0 {
                        past.rest.lo() > 0.0
                    } else {
                        past.rest.hi() < 0.0
                    },
                    "the rest is on the near side: {:?}",
                    past.rest
                );
                for k in 0..=4000_u32 {
                    let near = f64::from(k % 2000) / 2000.0;
                    let d = if k < 2000 { near } else { near * 1e-3 };
                    let t = if high { 1.0 - d } else { d };
                    let w = posed
                        .0
                        .chart_box(Interval::from_f64(t), Interval::from_f64(t));
                    let (lo, hi) = (w.u_min.lo(), w.u_max.hi());
                    let beyond = if side > 0.0 { hi < 0.0 } else { lo > 0.0 };
                    // A point's own box may round past the line it is on.
                    let held = (lo.max(0.0), hi.max(0.0));
                    let held = if side > 0.0 {
                        held
                    } else {
                        (lo.min(0.0), hi.min(0.0))
                    };
                    assert!(
                        beyond || (kept.0 <= held.0 && held.1 <= kept.1),
                        "side {side}, high {high}: t = {t} at {lo}..{hi}, kept {kept:?}"
                    );
                }
                assert!(past.far.hi() < 1e-10, "at the vertex: {:?}", past.far);
                // The piece starts inside the line, and its far point is one
                // and a half times as far from the vertex as the end alone.
                let far = past.far.lo();
                assert!(far > 1.3 * OVER, "the whole piece: {:?}", past.far);
            }
        }
    }

    /// **A row that lies past the line anywhere but at its end keeps its own
    /// end** ([`super::past_line`]): one whose middle dips past the line; one
    /// that stops short of the line; one that comes from the line's far side,
    /// no point of it near. And one that turns past the line and comes back
    /// toward it is read up to the line with all of that left out, so that it
    /// is kept or not by how far that reaches from the vertex: past ε for a
    /// leg `1e-4` of the span long, and not for one of `1e-11`. Red if the rest
    /// of the row is not asked, or if the piece is cut at the end's leg alone.
    #[test]
    fn a_row_past_its_neighbours_line_but_at_its_end_keeps_its_own_end() {
        let v = on_seam(1.0, 0.5);
        let read = |posed: &_| read_past(posed, true, v);
        let straight = [[0.3, 0.0], [0.2, 0.3], [0.1, 0.4], [-OVER, 0.5]];
        assert!(
            read(&overrun(3, &[], &straight, 1.0)).is_some(),
            "the control"
        );
        let dips = [[0.3, 0.0], [-0.4, 0.2], [0.3, 0.4], [-OVER, 0.5]];
        assert!(
            read(&overrun(3, &[], &dips, 1.0)).is_none(),
            "past it in the middle"
        );
        let short = [[0.3, 0.0], [0.2, 0.3], [0.1, 0.4], [OVER, 0.5]];
        assert!(read(&overrun(3, &[], &short, 1.0)).is_none(), "short of it");
        let beyond = [[-0.3, 0.0], [-0.2, 0.3], [-0.1, 0.4], [-OVER, 0.5]];
        assert!(
            read(&overrun(3, &[], &beyond, 1.0)).is_none(),
            "from the far side"
        );
        for (leg, height, within) in [(1e-4, 1e-3, false), (1e-11, 0.0, true)] {
            let turns = [[0.3, 0.0], [-1.5 * OVER, 0.5 - height], [-OVER, 0.5]];
            let past = read(&overrun(1, &[1.0 - leg], &turns, 1.0)).expect("read");
            let far = past.far.hi();
            assert!(
                if within {
                    far < 1e-9
                } else {
                    far > 0.9 * height
                },
                "a last leg of {leg:e}: the piece reaches {far:e}"
            );
        }
    }

    /// **What the extent leaves out is at its vertex by the metre and not by
    /// the chart** ([`super::past_line`]'s distance, decided by
    /// `injective::Boundary::chart_extent`): an overrun of `ε/1000` rad
    /// is `ε/1000` m on a cylinder of a metre and `10 ε` on one of `1e4`; and
    /// one whose vertex is a millimetre along the line is not at it though
    /// its end is within a rounding of the line. The hull ended at the line
    /// is read only for the first. Of two rows past it each is read up to it by
    /// itself, so one that is not at its vertex keeps its own end and does not
    /// hold the other back. A piece at a vertex on the chart's singular set is
    /// not left out, and with a corner met there the hull with nothing met is
    /// read. Red if the distance is not asked, is asked of the
    /// chart, or leaves the vertex's own offset out, or if the singular set is
    /// not asked.
    #[test]
    fn an_extent_ends_at_the_line_only_where_what_it_leaves_out_is_the_vertex() {
        let eps = geom_core::Tol::witness().eps();
        let band = geom_core::Band::linear(geom_core::Tol::witness()).expect("a band");
        let straight = [[0.3, 0.0], [0.2, 0.3], [0.1, 0.4], [-1e-3 * eps, 0.5]];
        let far = |radius: f64, v: f64| {
            let posed = overrun(3, &[], &straight, radius);
            read_past(&posed, true, on_seam(radius, v))
                .expect("read")
                .far
        };
        let (near, wide, along) = (far(1.0, 0.5), far(1e4, 0.5), far(1.0, 0.501));
        assert!(near.hi() < 0.1 * eps, "{near:?}");
        assert!(
            wide.lo() > eps,
            "the same overrun on a wide cylinder: {wide:?}"
        );
        assert!(along.lo() > 0.9e-3, "a vertex along the line: {along:?}");
        let unmet = [(-1.0, 0.3), (0.0, 0.5)];
        let surface = geom::Surface::Sphere {
            frame: geom::Frame::new(
                Point3::origin(),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            ),
            radius: geom::Radius::fixture(Interval::from_f64(1.0), geom_core::Tol::witness()),
        };
        let pole = Point3::new(
            Interval::from_f64(0.0),
            Interval::from_f64(0.0),
            Interval::from_f64(1.0),
        );
        // Two rows that end past the line, by one and by two parts of ε, each
        // with its own piece's reach.
        let read_at = |v: Point3<Interval>, far: [Interval; 2], corners| {
            let row = |lo: f64| [(lo, 0.3), (0.0, 0.5)];
            let piece = |row: usize| crate::injective::Overrun {
                row,
                axis: Axis::U,
                rest: (1e-5 * eps, 0.3),
                far: far[row],
                vertex: v,
            };
            crate::injective::Boundary {
                extent: Some(row(-2e-3 * eps)),
                unmet: Some(crate::injective::Hulls {
                    own: unmet,
                    trimmed: Some(crate::injective::Trimmed {
                        rows: vec![row(-2e-3 * eps), row(-1e-3 * eps), row(0.0)],
                        pieces: vec![piece(0), piece(1)],
                    }),
                }),
                corners,
                ..crate::injective::Boundary::default()
            }
            .chart_extent(&surface, band)
        };
        let read = |far, corners| read_at(on_seam(1.0, 0.0), far, corners);
        let to = |lo: f64| Some([(lo, 0.3), (0.0, 0.5)]);
        assert_eq!(read([near; 2], vec![]), to(0.0), "both at their vertex");
        assert_eq!(read([near, wide], vec![]), to(-1e-3 * eps), "the first");
        assert_eq!(read([wide, near], vec![]), to(-2e-3 * eps), "the second");
        assert_eq!(read([along; 2], vec![]), to(-2e-3 * eps), "along the line");
        assert_eq!(read_at(pole, [near; 2], vec![]), to(-2e-3 * eps), "a pole");
        assert_eq!(
            read([near; 2], vec![Some(pole)]),
            Some(unmet),
            "a corner met at a pole"
        );
    }

    /// **Only a row read by its box, apart from the line at a joint that is
    /// one chart point, is read up to the line** ([`super::hulls_of`]), at
    /// either end of the held row, on either axis, and by a rounding as by
    /// more: the hull then ends at the line and every other bound stays, and
    /// the one [`extent_of`] gives is as it was. Not asked: ends that overlap, a row read at its ends, the closing
    /// joint of a loop that winds, a spline net's chart, a joint of no known
    /// vertex. Red if any of the five is asked, or if a side of the rows' walk
    /// is not.
    #[test]
    fn only_a_boxed_row_apart_from_its_neighbours_line_is_read_up_to_it() {
        // The line at 0 from height 1 down to 0, one square to it out to 0.3,
        // and the section back up to the line, `entry` its end there; the line
        // held on `axis`.
        let chain = |axis: Axis, entry: f64, boxed_row: bool| {
            let x = |p: [f64; 2]| {
                let p = if axis == Axis::U { p } else { [p[1], p[0]] };
                p.map(|x| (x, x))
            };
            let at = |p: [f64; 2]| if axis == Axis::U { p } else { [p[1], p[0]] };
            let sides = [(entry.min(0.0), 0.3), (0.0, 1.0)];
            let sides = if axis == Axis::U {
                sides
            } else {
                [sides[1], sides[0]]
            };
            let mut section = if boxed_row {
                boxed([at([0.3, 0.0]), at([entry, 1.0])], sides[0], sides[1])
            } else {
                stated([x([0.3, 0.0]), x([entry, 1.0])], None, None)
            };
            section.as_mut().expect("a row").joint = Some(corner());
            vec![
                stated([x([0.0, 1.0]), x([0.0, 0.0])], Some(axis), Some(corner())),
                stated(
                    [x([0.0, 0.0]), x([0.3, 0.0])],
                    Some(axis.other()),
                    Some(corner()),
                ),
                section,
            ]
        };
        let reversed = |mut rows: Vec<Option<Row>>| {
            rows.reverse();
            for row in rows.iter_mut().flatten() {
                row.ends.swap(0, 1);
            }
            rows
        };
        let ask = |meet, axis: Axis, rows: Vec<Option<Row>>| {
            super::hulls_of(meet, rows.into_iter(), |(_, end), (on, line), _| {
                assert_eq!((on, line.lo()), (axis, 0.0), "the line, at end {end}");
                Some(super::Past {
                    rest: Interval::from_bounds(1e-11, 0.3),
                    far: Interval::from_f64(1e-15),
                })
            })
            .expect("an extent")
        };
        let recorded = super::Meet::Recorded;
        for axis in [Axis::U, Axis::V] {
            let hull = |lo: f64| {
                let hull = [(lo, 0.3), (0.0, 1.0)];
                if axis == Axis::U {
                    hull
                } else {
                    [hull[1], hull[0]]
                }
            };
            for over in [OVER, f64::MIN_POSITIVE] {
                for rows in [chain(axis, -over, true), reversed(chain(axis, -over, true))] {
                    let h = ask(recorded, axis, rows);
                    assert_eq!(h.met, hull(-over), "its own end");
                    let trimmed = h.trimmed.expect("read up to the line");
                    let read = crate::injective::Boundary {
                        extent: Some(h.met),
                        unmet: Some(crate::injective::Hulls {
                            own: h.unmet,
                            trimmed: Some(trimmed),
                        }),
                        ..crate::injective::Boundary::default()
                    };
                    let band = geom_core::Band::linear(geom_core::Tol::witness()).expect("a band");
                    let torus = geom::Surface::Torus {
                        frame: geom::Frame::new(
                            Point3::origin(),
                            geom_core::Vec3::unit_z(),
                            geom_core::Vec3::unit_x(),
                        ),
                        ring: geom::RingTorus::fixture(
                            Interval::from_f64(2.0),
                            Interval::from_f64(0.5),
                            geom_core::Tol::witness(),
                        ),
                    };
                    assert_eq!(
                        read.chart_extent(&torus, band),
                        Some(hull(0.0)),
                        "ended at the line"
                    );
                }
            }
            let not = |meet, rows, what| {
                assert!(ask(meet, axis, rows).trimmed.is_none(), "{what}");
            };
            not(recorded, chain(axis, 0.0, true), "ends that meet");
            not(recorded, chain(axis, -OVER, false), "read at its ends");
            not(super::Meet::Not, chain(axis, -OVER, true), "a net's chart");
            let mut winds = chain(axis, -OVER, true);
            winds[0].as_mut().expect("a row").meets = false;
            not(recorded, winds, "a winding loop's closing joint");
            let mut unknown = chain(axis, -OVER, true);
            unknown[0].as_mut().expect("a row").joint = None;
            not(recorded, unknown, "no known vertex");
        }
    }
}

#[cfg(test)]
mod patch_bound_rows {
    use crate::joint::{Deck, Winding};
    use crate::pcurves::{Lift as Chain, LiftedRow};
    use geom_brep::Pcurve;

    /// **A loop that winds a period bounds no whole patch**
    /// ([`super::iso_bounded_domain`]): the unit square's chain of iso rows,
    /// each joint the meet of its two held values, bounds `[0, 1]²` when
    /// the lift closes in the chart, and not when it is stated winding a
    /// turn of `u`, though its rows and joints are the same. Red if the
    /// winding is not asked: the polygon through the joints is then the
    /// square either way.
    #[test]
    fn a_loop_that_winds_a_period_bounds_no_whole_patch() {
        let span = (0.0, 1.0);
        let row = |v: f64, u: (f64, f64)| {
            LiftedRow::stated_for_tests(Pcurve::iso_row(v, u, span), span, true)
        };
        let column = |u: f64, v: (f64, f64)| {
            LiftedRow::stated_for_tests(Pcurve::iso_column(u, v, span), span, true)
        };
        let square = |deck: Deck| {
            Chain::stated_for_tests(
                vec![
                    row(0.0, (0.0, 1.0)),
                    column(1.0, (0.0, 1.0)),
                    row(1.0, (1.0, 0.0)),
                    column(0.0, (1.0, 0.0)),
                ],
                Some(Winding { deck }),
            )
        };
        let patch = ((0.0, 1.0), (0.0, 1.0));
        assert!(
            super::iso_bounded_domain(&square(Deck::IDENTITY), patch),
            "closed: the whole patch"
        );
        let turn = Deck {
            u: 1,
            ..Deck::IDENTITY
        };
        assert!(
            !super::iso_bounded_domain(&square(turn), patch),
            "winding a turn: no whole patch"
        );
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod winding_rate {
    use super::row_at_interval;
    use crate::injective;
    use geom_brep::{Channel, Pcurve};
    use geom_core::Real;
    use geom_core::interval::Interval;

    /// **An angle channel's rate is its winding count, exactly**, at an
    /// interval scalar. Red if it is read off the quotient of two
    /// enclosures of a turn, which is wider than the integer.
    #[test]
    fn a_windings_rate_is_its_count() {
        for winding in [-2, -1, 1, 3] {
            let zero = Interval::from_f64(0.0);
            let image = Pcurve::Harmonic {
                u: Channel::Angle {
                    phase: Interval::from_f64(core::f64::consts::PI),
                    winding,
                },
                v: Channel::Free {
                    c: zero,
                    a: zero,
                    b: zero,
                    l: zero,
                },
            };
            let h = super::certified_lift(|lift| {
                row_at_interval(
                    &geom_brep::LiftedImage::Placed(image.clone()),
                    (Interval::from_f64(0.0), Interval::from_f64(1.0)),
                    lift,
                )
            })
            .flatten()
            .and_then(|(row, span)| injective::ChartCurve::of(row, span, false))
            .and_then(|c| c.harmonic())
            .expect("a harmonic image");
            assert!(
                injective::exactly(h.pl[0], f64::from(winding)),
                "winding {winding}: rate {:?}",
                h.pl[0]
            );
        }
    }
}

/// The engine's depth read of a torus face whose rows sit off their
/// carriers, at a question finer than the rows' band.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod depth_read_rows {
    use geom_brep::{Channel, EdgeCurve, Pcurve, PcurveCache};
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::{Which, depth_read, window_of};
    use crate::live::BoundaryMember;

    /// **A sphere patch near a pole is held where its edge stands half an
    /// ε off its chart image.** The patch reaches no pole and stands
    /// within `0.1` of the axis, and its meridian edge at `u = 1.4` is a
    /// circle shifted `0.5 ε` across its own plane, inside the band it is
    /// certified on: `5 ε` of azimuth and more past the iso image its row
    /// stores.
    ///
    /// *Breaks if* `u`'s slack is read at the equator's radius, where a
    /// whole ε is `π·ε` of azimuth.
    #[test]
    fn a_high_sphere_patch_is_held_though_its_edge_stands_half_an_eps_off() {
        let ((u0, u1), (h0, h1)) = ((0.2, 1.4_f64), (0.995_f64, 0.9999));
        let tol = Tol::witness();
        let (mut body, face) =
            crate::boxes::sphere_rect_rows::sphere_zone_sheet((u0, u1), (h0, h1), tol);
        let band = Band::linear(tol).unwrap();
        let across = Vec3::new(-u1.sin(), u1.cos(), 0.0);
        let past = across * (0.5 * band.zero());
        let (edge, circle, spec) = body
            .edges()
            .find_map(|(key, edge)| {
                let curve = body.get_curve_geom(edge.curve)?.certified()?;
                let &geom::Curve3::Circle(circle) = curve.carrier() else {
                    return None;
                };
                let axis = circle.axis();
                let on = axis.z.abs() < 0.5 && axis.cross(across).norm() < 1e-9;
                on.then(|| (key, circle, curve.restated_spec()))
            })
            .expect("the meridian at u1");
        let shifted = geom::Curve3::circle(
            circle.frame().origin() + past,
            circle.axis(),
            circle.radius_size(),
            circle.u_ref(),
        );
        // Stored past the edge's door, which asks for the plane's own face:
        // the sheet has none. The certificate is the door's.
        let ends = body.edge_vertices(edge).unwrap();
        let [start, end] =
            [ends.0, ends.1].map(|v| crate::readback::vertex_point(&body, v).unwrap());
        let certified = EdgeCurve::certify(
            geom_brep::EdgeCurveSpec {
                carrier: geom_brep::StatedCurve::new(shifted),
                ..spec
            },
            start,
            end,
            |key| body.get_surface(key).cloned(),
            geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band,
            geom_brep::NurbsLane::certified(),
        )
        .unwrap();
        let curve = body.edges[edge].curve;
        body.curves[curve] = crate::null::CurveGeom::Certified(certified);
        crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
        // Every point of the edge stands `0.5 ε` across the half plane its
        // image lies in.
        let reach = |allowance| {
            crate::cover::face_cover_within(&body, face, band, allowance)
                .unwrap()
                .support(across)
        };
        let stands = 0.49 * band.zero();
        let held = reach(crate::cover::RowAllowance::decided_within(
            band.zero_width(),
        ));
        assert!(
            held >= stands,
            "the cover reaches {held:e} across the edge's plane"
        );
        // The control: the rows' own images stop at it.
        let bare = reach(crate::cover::RowAllowance::none());
        assert!(
            bare < 1e-3 * stands,
            "with no allowance the cover reaches {bare:e}"
        );
    }

    /// **The depth gap's cover of a torus face holds the face at a
    /// question finer than its rows' band.** A wall's four stored rows
    /// are certified again with their images turned back about the axis
    /// by `0.5 ε` of arc at the outer equator, so each sits up to half
    /// an ε off its carrier, inside the band it is certified on, and
    /// the images' hull ends that far short of the face's `u = 1.9`
    /// end. The engine is asked at a band a thousand times finer. Its
    /// cover's box must still hold the point of the face's boundary at
    /// that end on the outer equator, which sets the box's least `x`.
    ///
    /// Red where the cover widens by the question band's zero width
    /// (the box then ends `0.47 ε` short of the point), and red where
    /// the read hands the cover no allowance.
    #[test]
    fn the_depth_gaps_cover_holds_a_torus_face_whose_rows_sit_half_an_eps_off() {
        let (major, minor) = (2.0_f64, 0.5_f64);
        let (u1, us, vs) = (1.9_f64, (0.3, 1.9), (-0.7, 0.8));
        let (mut body, face) = crate::boxes::tests::torus_wall(
            Point3::origin(),
            Vec3::unit_z(),
            Vec3::unit_x(),
            major,
            minor,
            us,
            vs,
        );
        let rows_band = Band::linear(Tol::witness()).unwrap();
        let eps = rows_band.zero();
        let turned = 0.5 * eps / (major + minor);
        let rows: Vec<_> = {
            let f = body.proven_face(face);
            let surface = f.surface().unwrap().clone();
            f.boundary()
                .filter_map(|member| match member {
                    BoundaryMember::Edge { he, edge, .. } => Some((he, edge)),
                    BoundaryMember::Isolated { .. } => None,
                })
                .map(|(he, edge)| {
                    let stored = body.pcurve(he).expect("the mint stored the row");
                    let (t0, t1) = stored.params();
                    let image = match *stored.pcurve() {
                        Pcurve::Harmonic {
                            u: Channel::Angle { phase, winding },
                            v,
                        } => Pcurve::Harmonic {
                            u: Channel::Angle {
                                phase: phase - turned,
                                winding,
                            },
                            v,
                        },
                        ref other => panic!("a torus row's azimuth is an angle: {other:?}"),
                    };
                    let carrier = edge.certified().map(EdgeCurve::carrier).unwrap();
                    let row = PcurveCache::certify(image, t0, t1, carrier, &surface, rows_band)
                        .unwrap_or_else(|e| panic!("the turned row certifies in its band: {e:?}"));
                    (he, row)
                })
                .collect()
        };
        assert_eq!(rows.len(), 4, "the wall's four rows");
        let widest = rows
            .iter()
            .map(|(_, row)| row.certificate().envelope)
            .fold(0.0, f64::max);
        assert!(
            0.4 * eps < widest && widest <= eps,
            "the turned rows measured {widest}, not about half of {eps}"
        );
        for (he, row) in rows {
            body.attach_pcurve(he, row);
        }
        let question = Band::new(1e-3 * eps, 1e-2 * eps).unwrap();
        let w = window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap_or_else(|e| panic!("the wall windows: {e:?}"));
        let end = (major + minor) * u1.cos();
        let read = depth_read(&w, question).expect("the wall is read in depth");
        let held = read.cover().aabb(0.0);
        assert!(
            held.min_x <= end,
            "the depth gap's box starts at x = {}, {} past the face's end at {end}",
            held.min_x,
            held.min_x - end
        );
        // The control: the same box with no allowance misses that point,
        // so the row reads a box the allowance is what moves.
        let bare = crate::cover::face_cover_within(
            &body,
            face,
            question,
            crate::cover::RowAllowance::none(),
        )
        .unwrap()
        .aabb(0.0);
        assert!(
            bare.min_x > end,
            "the control: with no allowance the box ends at {}, which already holds {end}",
            bare.min_x
        );
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod receipt_rule {
    use super::CellReceipt;

    /// **`outside <= discharged` fails loud.** A sweep that counted a
    /// vacuous discharge without counting the discharge would break the
    /// receipt's meaning while `holds()` — which cannot read `outside`
    /// — went on answering `true`.
    #[test]
    #[should_panic(expected = "SUB-COUNT")]
    fn a_receipt_whose_outside_exceeds_discharged_fails_loud() {
        let bad = CellReceipt {
            candidates: 1,
            discharged: 1,
            outside: 2,
            ..CellReceipt::default()
        };
        assert!(bad.holds(), "the identity itself cannot see the defect");
        bad.check_outside_is_a_sub_count();
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod cone_window {
    use geom_core::Tol;

    use super::{Which, window_of};
    use crate::Body;
    use crate::entity::FaceKey;

    const ALPHA: f64 = 0.5;

    /// The signed slant of the cone's circle at height `z`.
    fn slant(z: f64) -> f64 {
        z / ALPHA.cos()
    }

    /// A cone cap at height `z` on the cone of half-angle [`ALPHA`]
    /// (`test_support_fixtures::cone_cap`).
    fn cone_cap(z: f64) -> (Body<f64>, FaceKey) {
        crate::test_support_fixtures::cone_cap(ALPHA, z, Tol::witness())
    }

    /// **A cone face's window ends where the face does, unless the face
    /// holds the apex.** A wall over `z ∈ [0.5, 1]` misses its apex: its
    /// `v` window ends at its rims' slants, short of the apex's `0`, and
    /// holds every point of the face. A cap bounded by its circle at
    /// `z = 1` holds the apex inside, though none of its boundary reaches
    /// it: its window runs from the apex to its rim, and so it does with
    /// any one of its joints missing. Red if the decision reads every
    /// face as reaching the apex, or none, or reads past a missing joint,
    /// or if the wall's window ends anywhere but at its rims.
    #[test]
    fn a_cone_window_ends_at_the_face_unless_the_face_holds_the_apex() {
        let (mut body, face) = crate::boxes::tests::cone_wall(ALPHA, 0.0, 1.0, 0.5, 1.0);
        crate::pcurves::mint_pcurves(&mut body, Tol::witness()).unwrap();
        let w = window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        assert!(
            (w.v.0 - slant(0.5)).abs() < 1e-12 && (w.v.1 - slant(1.0)).abs() < 1e-12,
            "the wall's window ends at its rims, short of the apex: {:?}",
            w.v
        );
        for z in [0.5, 0.75, 1.0] {
            assert!(
                w.v.0 <= slant(z) && slant(z) <= w.v.1,
                "the wall's window holds its points at z = {z}: {:?}",
                w.v
            );
        }
        let (body, face) = cone_cap(1.0);
        let lp = body.get_face(face).unwrap().outer;
        let joints: Option<Vec<_>> = body
            .loop_lift(lp)
            .unwrap()
            .iter()
            .map(|row| body.joint(row.half_edge))
            .collect();
        let winding = crate::joint::Winding::of(joints.expect("the cap's joints are stored"));
        assert!(
            winding.deck.u.abs() == 1,
            "the cap's circle winds once about the axis: {winding:?}"
        );
        let w = window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        assert!(
            w.v.0 <= 0.0 && slant(1.0) <= w.v.1,
            "the cap's window runs from the apex it holds to its rim: {:?}",
            w.v
        );
        let cycle = body
            .loop_lift(lp)
            .unwrap()
            .iter()
            .map(|row| row.half_edge)
            .collect::<Vec<_>>();
        for he in cycle {
            let (mut body, face) = cone_cap(1.0);
            body.detach_joint(he);
            let w = window_of(
                &body,
                face,
                Which::First,
                None,
                &crate::clearance::PointTies::of(&body),
            )
            .unwrap();
            assert!(
                w.v.0 <= 0.0,
                "the cap missing its joint into {he:?} still reaches the apex: {:?}",
                w.v
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rational_window {
    use std::sync::Arc;

    use geom::{Curve3, NurbsCurve3, Surface};
    use geom_core::spline::{KnotVector, SplineError};
    use geom_core::{Point3, Vec3};

    use super::{Which, window_of};
    use crate::Body;
    use crate::entity::FaceKey;

    /// The cap's plane `x = D` and the cone's half-angle: the f64
    /// conical wedge's cavity cap.
    const D: f64 = 0.0078125;
    const ALPHA: f64 = 0.245;

    /// **A plane cap cut from a cone off its axis**: the cone of
    /// half-angle [`ALPHA`] about `z` met by the plane `x = D` along the
    /// hyperbola `(D, D·sinh s, (D/tan α)·cosh s)`, `s ∈ [−s0, s0]`,
    /// stored as the rational quadratic whose middle weight is
    /// `cosh s0`, then elevated `raise` times and refined at `insert`.
    /// Two chords through a point above the arc close the cap. Returns
    /// the cap, the stored arc and its control net.
    fn hyperbola_cap(
        s0: f64,
        raise: usize,
        insert: &[f64],
    ) -> (Body<f64>, FaceKey, NurbsCurve3<f64>) {
        let top = D / ALPHA.tan();
        let at = |s: f64| Point3::new(D, D * s.sinh(), top * s.cosh());
        let arc = NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
            vec![at(-s0), Point3::new(D, 0.0, top / s0.cosh()), at(s0)],
            vec![1.0, s0.cosh(), 1.0],
        )
        .unwrap()
        .elevate_degree(raise)
        .unwrap()
        .refine_knots(insert)
        .unwrap();
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::new(D, 0.0, 0.0), Vec3::unit_x(), Vec3::unit_y()),
        };
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(ALPHA),
        ));
        let carrier = Curve3::Nurbs(Arc::new(arc.clone()));
        let (body, face) = crate::boxes::tests::conic_sector(
            plane,
            cone,
            carrier.clone(),
            (0.0, 1.0),
            carrier.eval(0.5),
            (at(-s0), at(s0), Point3::new(D, 0.0, top * s0.cosh() + D)),
        );
        (body, face, arc)
    }

    /// **A face bounded by a rational edge has a finite window that
    /// holds the edge and stays inside its net**: the cap's chart is
    /// `(y, z)`, so its window's `u` holds every sampled `y` of the
    /// arc and its `v` every sampled `z`, and neither reaches past the
    /// hull of the arc's control points and the cap's apex. Rows: the
    /// wedge's own weights `[1, 1.0722, 1]`; a wider arc (middle
    /// weight `cosh 1.5 ≈ 2.35`) elevated to degree 4 and refined to
    /// three spans, whose weights spread unevenly. Red if the edge is
    /// enclosed by a reading that is unbounded over its whole span (the
    /// window is refused), wider than the net, or narrower than the
    /// arc.
    #[test]
    fn a_cap_bounded_by_a_rational_arc_has_a_window_inside_the_arcs_net() {
        for (what, s0, raise, insert) in [
            ("the wedge's quadratic", 1.0722f64.acosh(), 0, &[][..]),
            ("a wide quartic over three spans", 1.5, 2, &[0.3, 0.7][..]),
        ] {
            let (body, face, arc) = hyperbola_cap(s0, raise, insert);
            let w = window_of(
                &body,
                face,
                Which::First,
                None,
                &crate::clearance::PointTies::of(&body),
            )
            .unwrap_or_else(|e| panic!("{what}: the cap has a window, got {e:?}"));
            let top = D / ALPHA.tan() * s0.cosh() + D;
            let net = arc.control().iter().map(|p| (p.y, p.z));
            let (lo, hi) = net.fold(((0.0f64, top), (0.0f64, top)), |(lo, hi), (y, z)| {
                ((lo.0.min(y), lo.1.min(z)), (hi.0.max(y), hi.1.max(z)))
            });
            let slack = 1e-15;
            assert!(
                lo.0 - slack <= w.u.0 && w.u.1 <= hi.0 + slack,
                "{what}: u = {:?} within the net's y [{}, {}]",
                w.u,
                lo.0,
                hi.0
            );
            assert!(
                lo.1 - slack <= w.v.0 && w.v.1 <= hi.1 + slack,
                "{what}: v = {:?} within the net's z [{}, {}]",
                w.v,
                lo.1,
                hi.1
            );
            for k in 0..=64 {
                let p = arc.eval(f64::from(k) / 64.0);
                assert!(
                    w.u.0 <= p.y && p.y <= w.u.1 && w.v.0 <= p.z && p.z <= w.v.1,
                    "{what}: the arc's point {p:?} at t = {k}/64 is in the window {:?} × {:?}",
                    w.u,
                    w.v
                );
            }
        }
    }

    /// **A spline edge on part of its carrier bounds its face by that part
    /// alone**: the cap's edge runs over `t ∈ [0, ½]` of the hyperbola
    /// arc, from its end at `y < 0` to its vertex at `y = 0`, and the
    /// chords close it on `y ≤ 0`. The window's `u` (the chart's `y`)
    /// stops at the vertex, where the arc's whole net reaches
    /// `D·sinh s0`. Red if an edge is read over its whole carrier rather
    /// than its span.
    #[test]
    fn a_spline_edge_on_part_of_its_carrier_bounds_its_face_by_that_part() {
        let s0 = 1.0722f64.acosh();
        let (_, _, arc) = hyperbola_cap(s0, 0, &[]);
        let top = D / ALPHA.tan();
        let carrier = Curve3::Nurbs(Arc::new(arc.clone()));
        let at = |s: f64| Point3::new(D, D * s.sinh(), top * s.cosh());
        let (body, face) = crate::boxes::tests::conic_sector(
            Surface::Plane {
                frame: geom::Frame::new(Point3::new(D, 0.0, 0.0), Vec3::unit_x(), Vec3::unit_y()),
            },
            Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                geom::ConeSlope::fixture_half_angle(ALPHA),
            )),
            carrier.clone(),
            (0.0, 0.5),
            carrier.eval(0.25),
            (
                at(-s0),
                carrier.eval(0.5),
                Point3::new(D, 0.0, top * s0.cosh() + D),
            ),
        );
        let w = window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let reach = D * s0.sinh();
        assert!(
            w.u.1 < 0.5 * reach,
            "the window stops near the vertex at y = 0, short of the whole net's {reach}: {:?}",
            w.u
        );
        for k in 0..=32 {
            let p = arc.eval(0.5 * f64::from(k) / 32.0);
            assert!(
                w.u.0 <= p.y && p.y <= w.u.1 && w.v.0 <= p.z && p.z <= w.v.1,
                "the edge's point {p:?} is in the window {:?} × {:?}",
                w.u,
                w.v
            );
        }
    }

    /// **A face bounded by closed forms has the window its bounds give,
    /// bit for bit**: the half disc of radius ½ on `z = 0`, its rim the
    /// half circle over `[0, π]` and its diameter two radii, reads
    /// `u = (−½, ½)` and `v` up to `½`, the circle's own bounds, not a
    /// step past them. Red if the edges' boxes are padded, even by zero.
    #[test]
    fn a_half_disc_reads_its_circles_own_bounds_as_its_window() {
        let (body, face) = crate::boxes::tests::arc_sector(0.5, core::f64::consts::PI);
        let w = window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        assert_eq!(
            [w.u.0, w.u.1, w.v.1].map(f64::to_bits),
            [-0.5f64, 0.5, 0.5].map(f64::to_bits),
            "the half disc's window: {:?} × {:?}",
            w.u,
            w.v
        );
        assert!(
            w.v.0 <= 0.0 && w.v.0 > -1e-15,
            "the diameter's side of the window is at y = 0: {:?}",
            w.v
        );
    }

    /// **A rational edge has no zero or negative weight to enclose**:
    /// construction refuses one typed, so the net hull a cap's window
    /// reads is a hull of points the arc is a convex combination of.
    #[test]
    fn a_non_positive_weight_is_refused_at_construction() {
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let control = vec![
            Point3::new(D, -1.0, 1.0),
            Point3::new(D, 0.0, 0.5),
            Point3::new(D, 1.0, 1.0),
        ];
        for w in [0.0, -1.0, f64::NAN] {
            let got = NurbsCurve3::new(knots.clone(), control.clone(), vec![1.0, w, 1.0]);
            assert!(
                matches!(got, Err(SplineError::NonPositiveWeight { index: 1, .. })),
                "the weight {w} is refused typed at index 1, got {got:?}"
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod refines_rows {
    use std::sync::Arc;

    use geom::{NurbsSurface, Surface};
    use geom_core::spline::{KnotVector, Knots};
    use geom_core::{Interval, Point3, Real};

    use super::{Aabb, narrows, refines};

    /// A patch over `[0, 1]²` linear in `v`, lifted to `Interval`: the
    /// polyline `along` in `u` (degree 1, knots at the even splits),
    /// raised by `v` in `z`.
    fn ribbon(along: &[(f64, f64, f64)], rise: f64) -> Surface<Interval> {
        let n = along.len();
        let mut knots = vec![0.0];
        knots.extend((0..n).map(|k| k as f64 / (n - 1) as f64));
        knots.push(1.0);
        let ku = KnotVector::clamped(knots, 1).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = along
            .iter()
            .flat_map(|&(x, y, z)| [Point3::new(x, y, z), Point3::new(x, y, z + rise)])
            .map(|p| p.map(Interval::from_f64))
            .collect();
        let knots = |k: KnotVector| Knots::from(k).fixture_at(Interval::from_f64);
        Surface::Nurbs(Arc::new(
            NurbsSurface::new(knots(ku), knots(kv), control, vec![Interval::one(); 2 * n]).unwrap(),
        ))
    }

    const WHOLE: (f64, f64) = (0.0, 1.0);

    /// **A wall whose extremes all lie in one `u` half refines**, by the
    /// other half moving a bound: a `min` bound for the first pair, a
    /// `max` bound only for the second. Red if the door reads only the
    /// lower halves, only the upper ones, asks both halves to move, or
    /// counts only one side's bounds.
    #[test]
    fn a_wall_reaching_its_extremes_in_one_half_refines() {
        let o = (0.0, 0.0, 0.0);
        let (i, ii) = ((1.0, 1.0, 0.0), (2.0, 2.0, 0.0));
        for (what, along) in [
            ("lower half, the upper moving a min", [o, ii, i]),
            ("upper half, the lower moving a min", [i, ii, o]),
            ("lower half, the upper moving a max", [ii, o, i]),
            ("upper half, the lower moving a max", [i, o, ii]),
        ] {
            assert!(refines(&ribbon(&along, 1.0), WHOLE, WHOLE), "{what}");
        }
    }

    /// **The x = 1 wall of a loft whose top faces down does not refine.**
    /// `PRISM_SQUARE`'s edge `(1, -1) → (1, 1)` at `z = 0`, and the same
    /// edge of a copy turned half a turn about `x` at `z = 1`, where it
    /// runs `(1, 1, 1) → (1, -1, 1)`: the degree-1 wall between them,
    /// its net written out (the loft door refuses the body at its fold,
    /// before this door). It is a bow-tie whose `u` iso collapses to
    /// `(1, 0, ½)` at `v = ½`, so each `u` half spans the whole box and
    /// neither narrows it, whichever halves the door reads.
    #[test]
    fn a_bow_tie_wall_does_not_refine() {
        let at = |x, y, z| Point3::new(x, y, z).map(Interval::from_f64);
        let kv = || Knots::from(KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap());
        let wall = Surface::Nurbs(Arc::new(
            NurbsSurface::new(
                kv().fixture_at(Interval::from_f64),
                kv().fixture_at(Interval::from_f64),
                vec![
                    at(1.0, -1.0, 0.0),
                    at(1.0, 1.0, 1.0),
                    at(1.0, 1.0, 0.0),
                    at(1.0, -1.0, 1.0),
                ],
                vec![Interval::one(); 4],
            )
            .unwrap(),
        ));
        assert!(!refines(&wall, WHOLE, WHOLE));
    }

    /// **A box that does not certify narrows nothing.** A half with a
    /// poison bound beside one that moves inward, a poison half, and a
    /// half inside an unbounded whole each give no evidence. Red if a
    /// half's or the whole's finiteness goes unread.
    #[test]
    fn a_box_that_does_not_certify_narrows_nothing() {
        let unit = Aabb {
            min_x: 0.0,
            min_y: 0.0,
            min_z: 0.0,
            max_x: 1.0,
            max_y: 1.0,
            max_z: 1.0,
        };
        let inward = Aabb { max_x: 0.5, ..unit };
        assert!(narrows(&unit, &inward), "the finite control narrows");
        let partly_poison = Aabb {
            min_y: f64::NAN,
            ..inward
        };
        assert!(!narrows(&unit, &partly_poison), "a half with a NaN bound");
        assert!(!narrows(&unit, &Aabb::poison()), "a poison half");
        let unbounded = Aabb {
            max_x: f64::INFINITY,
            ..unit
        };
        assert!(!narrows(&unbounded, &inward), "an unbounded whole");
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod trv_rows {
    use super::{
        Bracket, Budgets, Cell, CellPair, CellReceipt, MinSeparationRefusal, Question, RegionMemo,
        Side, Task, TurnWindow, Walk, Which, Window, lifted_ends, min_separation, poisoned,
        root_separations, window_of, within_turn,
    };
    use crate::test_support_fixtures::trv;
    use crate::{Body, FaceKey};
    use geom::Surface;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Band, Interval, Point3, Real, Tol};

    fn brick(x: (f64, f64)) -> Body<Interval> {
        crate::test_support_fixtures::brick::<Interval>(x, (0.0, 1.0), (0.0, 1.0), Tol::witness())
    }

    fn faces(body: &Body<Interval>) -> Vec<FaceKey> {
        body.faces().map(|(k, _)| k).collect()
    }

    /// The minimum separation of the unit cube and a copy `1` along `x`
    /// that `poison` has changed.
    fn bracket(
        poison: impl FnOnce(&mut Body<Interval>),
    ) -> Result<super::MinSeparation, MinSeparationRefusal> {
        let a = brick((0.0, 1.0));
        let mut b = brick((2.0, 3.0));
        poison(&mut b);
        min_separation(
            &Side {
                body: &a,
                faces: faces(&a),
            },
            &Side {
                body: &b,
                faces: faces(&b),
            },
            false,
            Band::linear(Tol::witness()).unwrap(),
            Budgets::MIN_SEPARATION,
        )
    }

    /// **A face whose lifted carrier or boundary does not certify is
    /// refused at its window** (`window_of`, `boundary_of`): a plane
    /// whose origin, or a vertex whose point, has one coordinate a
    /// refused value with the certified one's endpoints, each coordinate
    /// in turn. The control brackets the bricks' separation of `1`. Red
    /// if either lift reads a refused coordinate's bracket and the
    /// engine brackets the minimum off it.
    #[test]
    fn a_face_that_does_not_certify_is_refused_at_its_window() {
        let control = bracket(|_| {}).expect("the certified control");
        assert!(
            control.lo() <= 1.0 && control.hi().is_some_and(|hi| 1.0 <= hi),
            "the certified control brackets 1: {}",
            control.render()
        );
        let refusal = |poison: &dyn Fn(&mut Body<Interval>)| match bracket(poison) {
            Err(MinSeparationRefusal::Unsupported { carrier, .. }) => carrier,
            other => panic!("refused as unsupported, not {other:?}"),
        };
        let refuse = |p: &mut Point3<Interval>, axis: usize| {
            let c = [&mut p.x, &mut p.y, &mut p.z];
            let [x, y, z] = c;
            let at = [x, y, z].into_iter().nth(axis).expect("an axis");
            *at = trv(at.lo());
        };
        for axis in 0..3 {
            let carrier = refusal(&|b| {
                let Some(Surface::Plane { frame, .. }) = b
                    .surfaces
                    .values_mut()
                    .next()
                    .and_then(crate::SurfaceSlot::plain_mut_for_tests)
                else {
                    panic!("a brick's faces are planes");
                };
                let mut origin = frame.origin();
                refuse(&mut origin, axis);
                *frame = frame.with_origin(origin);
            });
            assert_eq!(
                carrier, "a face whose carrier does not certify",
                "axis {axis}"
            );
            let carrier = refusal(&|b| {
                refuse(
                    b.points.values_mut().next().expect("a brick has vertices"),
                    axis,
                );
            });
            assert_eq!(
                carrier, "a face whose boundary carries no sound enclosure",
                "axis {axis}"
            );
        }
    }

    /// **A separation that does not certify is poison** to the minimum
    /// (`poisoned`). Red if it reads only finiteness.
    #[test]
    fn a_separation_that_does_not_certify_is_poison() {
        assert!(!poisoned(Interval::from_bounds(1.0, 2.0)), "certified");
        assert!(poisoned(trv(1.0)), "refused, ends finite");
        assert!(
            poisoned(Interval::from_bounds(1.0, f64::INFINITY)),
            "unbounded"
        );
        assert!(poisoned(Interval::from_bounds(f64::NAN, 1.0)), "NaI");
    }

    /// **A window end that does not certify narrows nothing**: the
    /// torus and sheet arms take a channel's range off its ends only
    /// where both certify (`lifted_ends`), and the canonical range
    /// otherwise. Red if an end's bracket is read without its refusal:
    /// the refused pair's channel would be `(0.3, 1.9)`, which claims
    /// the face lies inside a range nothing certified.
    #[test]
    fn a_window_end_that_does_not_certify_narrows_nothing() {
        let (lo, hi) = (Interval::from_f64(0.3), Interval::from_f64(1.9));
        assert_eq!(lifted_ends((lo, hi)), Some((0.3, 1.9)), "certified");
        let part = |lo, hi| TurnWindow::Part(geom::cover::ParamWindow::new(lo, hi));
        assert_eq!(
            within_turn(part(lo, hi)),
            (0.3, 1.9),
            "certified, inside a turn"
        );
        assert_eq!(lifted_ends((trv(0.3), hi)), None, "low end refused");
        assert_eq!(lifted_ends((lo, trv(1.9))), None, "high end refused");
        assert_eq!(
            within_turn(part(trv(0.3), trv(1.9))),
            crate::injective::full_turn(),
            "a refused pair keeps the whole turn"
        );
    }

    /// `i` with its bounds intact and its decoration refused.
    fn refused(i: Interval) -> Interval {
        i + trv(0.0)
    }

    /// The unit cube's `+x` face and its copy's `-x` face, `1` apart, as
    /// windows; their root cells, the first one's enclosure refused when
    /// `refuse` says so; and the bracket the walk over them would start.
    struct Pair {
        a: Body<Interval>,
        b: Body<Interval>,
    }

    impl Pair {
        fn new() -> Self {
            Self {
                a: brick((0.0, 1.0)),
                b: brick((2.0, 3.0)),
            }
        }

        fn windows(&self) -> (Window<'_, Interval>, Window<'_, Interval>) {
            let facing = |body: &Body<Interval>, x: f64| {
                faces(body)
                    .into_iter()
                    .find(|&f| {
                        window_of(
                            body,
                            f,
                            Which::First,
                            None,
                            &crate::clearance::PointTies::of(body),
                        )
                        .is_ok_and(|w| {
                            let p = w.surface.eval(
                                Interval::from_f64(geom::mid_param(w.u.0, w.u.1)),
                                Interval::from_f64(geom::mid_param(w.v.0, w.v.1)),
                            );
                            (p.x.lo() - x).abs() < 1e-9 && (p.x.hi() - x).abs() < 1e-9
                        })
                    })
                    .expect("the facing face")
            };
            let wa = window_of(
                &self.a,
                facing(&self.a, 1.0),
                Which::First,
                None,
                &crate::clearance::PointTies::of(&self.a),
            )
            .unwrap();
            let wb = window_of(
                &self.b,
                facing(&self.b, 2.0),
                Which::Second,
                None,
                &crate::clearance::PointTies::of(&self.b),
            )
            .unwrap();
            (wa, wb)
        }
    }

    fn cells(wa: &Window<'_, Interval>, wb: &Window<'_, Interval>, refuse: bool) -> (Cell, Cell) {
        let mut ca = Cell::of(wa);
        if refuse {
            ca.enc.x = refused(ca.enc.x);
        }
        (ca, Cell::of(wb))
    }

    fn task(ca: Cell, cb: Cell) -> Task {
        Task {
            k: 0,
            i: 0,
            j: 0,
            pair: CellPair {
                a: ca,
                b: cb,
                depth: 0,
                fresh: false,
            },
            open: super::Open {
                below: true,
                above: false,
            },
        }
    }

    fn start(wa: &Window<'_, Interval>, wb: &Window<'_, Interval>) -> Bracket {
        Bracket {
            hi: None,
            floor: f64::INFINITY,
            poison: None,
            region: RegionMemo::at(Band::linear(Tol::witness()).unwrap()),
            faces: super::WindowFaces(vec![wa.face], vec![wb.face]),
            against: None,
        }
    }

    fn is_poison(r: &Option<MinSeparationRefusal>) -> bool {
        matches!(r, Some(MinSeparationRefusal::PoisonEnclosure { .. }))
    }

    /// **Each of the minimum's four reads of a separation refuses one
    /// that does not certify**, reached with a root cell whose enclosure
    /// is refused with its bounds intact: the root pass and a walked pair
    /// refuse `PoisonEnclosure`, an abandoned pair refuses it as the
    /// walked pair does, and the witness takes no incumbent off it. Each
    /// control is the same cells certified. Red if any one of the four
    /// reads only finiteness.
    #[test]
    fn each_read_of_a_separation_refuses_one_that_does_not_certify() {
        let pair = Pair::new();
        let (wa, wb) = pair.windows();
        let (wa_s, wb_s) = (core::slice::from_ref(&wa), core::slice::from_ref(&wb));
        for refuse in [false, true] {
            let (ca, cb) = cells(&wa, &wb, refuse);
            let roots = root_separations((wa_s, &[ca]), (wb_s, &[cb]), false);
            assert_eq!(
                matches!(roots, Err(MinSeparationRefusal::PoisonEnclosure { .. })),
                refuse,
                "the root pass, refused: {refuse}"
            );
            let mut q = start(&wa, &wb);
            let mut walk = Walk {
                budgets: Budgets::MIN_SEPARATION,
                receipt: CellReceipt::default(),
                left: 0,
                next: Vec::new(),
                decisions_at_start: 0,
                fine: None,
                over_pairs: false,
            };
            let _ =
                <Bracket as Question<Interval>>::pair(&mut q, &mut walk, task(ca, cb), &wa, &wb);
            assert_eq!(
                is_poison(&q.poison),
                refuse,
                "a walked pair, refused: {refuse}"
            );
            let mut q = start(&wa, &wb);
            let mut receipt = CellReceipt::default();
            <Bracket as Question<Interval>>::overflow(
                &mut q,
                &mut receipt,
                vec![task(ca, cb)],
                crate::clearance::CellBudget::Pairs { max_cell_pairs: 0 },
            );
            assert_eq!(
                is_poison(&q.poison),
                refuse,
                "an abandoned pair, refused: {refuse}"
            );
        }
        for refuse in [false, true] {
            let mut x = wa.clone();
            if refuse {
                let Surface::Plane { frame, .. } = &mut x.surface else {
                    panic!("a brick's face is a plane");
                };
                let mut origin = frame.origin();
                origin.x = refused(origin.x);
                *frame = frame.with_origin(origin);
            }
            let (ca, cb) = (Cell::of(&wa), Cell::of(&wb));
            let mut q = start(&x, &wb);
            q.witness((0, &x, ca), (0, &wb, cb));
            assert_eq!(
                q.hi.is_none(),
                refuse,
                "the witness, refused: {refuse}: {:?}",
                q.hi
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod support_rows {
    use std::sync::Arc;

    use geom::{NurbsSurface, Surface};
    use geom_core::spline::{KnotVector, Knots};
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Point3, Real, Vec3};

    use super::{
        Cell, CellPair, Hull, Which, poisoned, searched_separation, separated_by_support,
        support_separation, window_of,
    };
    use crate::test_support_fixtures::trv;
    use geom_core::{Band, Tol};

    /// The quarter of the unit cylinder from `x` to `y`, `z ∈ [0, 1]`:
    /// a rational quadratic arc in `u`, its middle weight `middle`,
    /// linear in `v`.
    fn quarter(middle: Interval) -> Surface<Interval> {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
            .iter()
            .flat_map(|&(x, y)| [Point3::new(x, y, 0.0), Point3::new(x, y, 1.0)])
            .map(|p| p.map(Interval::from_f64))
            .collect();
        let one = Interval::one();
        let knots = |k: KnotVector| Knots::from(k).fixture_at(Interval::from_f64);
        Surface::Nurbs(Arc::new(
            NurbsSurface::new(
                knots(ku),
                knots(kv),
                control,
                vec![one, one, middle, middle, one, one],
            )
            .unwrap(),
        ))
    }

    fn middle_weight() -> Interval {
        Interval::from_f64(core::f64::consts::FRAC_1_SQRT_2)
    }

    /// **A cell's support along a direction holds the patch's points
    /// over the cell, and is narrower than its box's.** Three cells of
    /// the quarter cylinder, each read along its centre normal and two
    /// other directions, meet the enclosure of `⟨S(u, v), n⟩` at each
    /// point of an 11 × 3 grid of the cell, which both hold; along its centre normal each is narrower than the box's
    /// support. Red if the hull reads a subset of the restricted points
    /// (the bulge of the arc between its ends is lost), or if the
    /// support is the box's.
    #[test]
    fn a_cells_support_holds_its_points_and_is_narrower_than_its_box() {
        let s = quarter(middle_weight());
        for u in [(0.0, 1.0), (0.25, 0.5), (0.6, 0.65)] {
            let cell = Cell::bare(&s, u, (0.0, 1.0));
            let hull = Hull::of(&s, cell);
            assert!(matches!(hull, Hull::Net(_)), "a certified net is read");
            let (um, vm) = (0.5 * (u.0 + u.1), 0.5);
            let normal = s.normal(Interval::from_f64(um), Interval::from_f64(vm));
            let mid = |i: Interval| 0.5 * (i.lo() + i.hi());
            let centre_normal = Vec3::new(mid(normal.x), mid(normal.y), mid(normal.z));
            for n in [
                centre_normal,
                Vec3::new(1.0, 0.3, -0.2),
                Vec3::new(-0.4, 1.0, 0.7),
            ] {
                let n = n.map(Interval::from_f64);
                let support = hull.support(n);
                assert!(!poisoned(support), "{u:?} {n:?}: {support:?}");
                for i in 0..=10 {
                    for j in 0..=2 {
                        let pu = u.0 + (u.1 - u.0) * f64::from(i) / 10.0;
                        let pv = f64::from(j) / 2.0;
                        let p = s.eval(Interval::from_f64(pu), Interval::from_f64(pv));
                        let at = p.x * n.x + p.y * n.y + p.z * n.z;
                        assert!(
                            support.lo() <= at.hi() && at.lo() <= support.hi(),
                            "{u:?} along {n:?}: the support {support:?} meets the point's \
                             enclosure at ({pu}, {pv}), {at:?}"
                        );
                    }
                }
            }
            let n = centre_normal.map(Interval::from_f64);
            let (support, boxed) = (hull.support(n), Hull::Box(cell.enc).support(n));
            assert!(
                support.hi() - support.lo() < 0.75 * (boxed.hi() - boxed.lo()),
                "{u:?}: along the centre normal the net's support {support:?} is narrower than \
                 the box's {boxed:?}"
            );
        }
    }

    /// **An analytic cell's support holds its points, and along its own
    /// normal is narrower than its box's.** A cell of a cone, a torus, a
    /// cylinder and a sphere, each read along its centre normal and two
    /// other directions, meets the enclosure of `⟨S(u, v), n⟩` at each
    /// point of an 11 × 11 grid of the cell, which both hold; a cell a
    /// quarter turn wide is held too. Along the centre normal a small
    /// cell's support is under a quarter of its box's. This is topo's
    /// guard on the distance arm's live path, `Hull::of` through
    /// `Hull::support`: red if an analytic cell is read by its box, or
    /// its cover is not read over the cell; how close the cover's
    /// reading is to the true range, in every pose, is
    /// [`Surface::cover_over`]'s rows'.
    #[test]
    fn an_analytic_cells_support_holds_its_points_and_is_narrower_than_its_box() {
        let o = Point3::new(0.1, -0.2, 0.3);
        let (axis, u_ref) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
        let surfaces = [
            (
                "cone",
                Surface::Cone(geom::Cone::at_apex(
                    geom::Frame::new(o, axis, u_ref),
                    geom::ConeSlope::fixture_half_angle(30f64.to_radians()),
                )),
                (1.0, 1.1),
            ),
            (
                "torus",
                Surface::Torus {
                    frame: geom::Frame::new(o, axis, u_ref),
                    ring: geom::RingTorus::fixture(1.6, 0.8, geom_core::Tol::witness()),
                },
                (2.5, 2.6),
            ),
            (
                "cylinder",
                Surface::Cylinder {
                    frame: geom::Frame::new(o, axis, u_ref),
                    radius: geom::Radius::fixture(0.7, geom_core::Tol::witness()),
                },
                (0.2, 0.3),
            ),
            (
                "sphere",
                Surface::Sphere {
                    frame: geom::Frame::new(o, axis, u_ref),
                    radius: geom::Radius::fixture(0.9, geom_core::Tol::witness()),
                },
                (0.4, 0.5),
            ),
        ];
        for (what, s, v) in surfaces {
            let s = s.fixture_at(geom_core::lift::Embed);
            for (u, v, small) in [
                ((0.30, 0.35), v, true),
                ((0.0, core::f64::consts::FRAC_PI_2), (v.0, v.0 + 0.5), false),
            ] {
                let cell = Cell::bare(&s, u, v);
                let hull = Hull::of(&s, cell);
                assert!(
                    matches!(hull, Hull::Chart(_)),
                    "{what}: an analytic cell is read by its cover"
                );
                let (um, vm) = (0.5 * (u.0 + u.1), 0.5 * (v.0 + v.1));
                let normal = s.normal(Interval::from_f64(um), Interval::from_f64(vm));
                let mid = |i: Interval| 0.5 * (i.lo() + i.hi());
                let centre_normal = Vec3::new(mid(normal.x), mid(normal.y), mid(normal.z));
                for n in [
                    centre_normal,
                    Vec3::new(1.0, 0.3, -0.2),
                    Vec3::new(-0.4, 1.0, 0.7),
                ] {
                    let n = n.map(Interval::from_f64);
                    let support = hull.support(n);
                    assert!(!poisoned(support), "{what} {u:?} {n:?}: {support:?}");
                    for i in 0..=10 {
                        for j in 0..=10 {
                            let pu = u.0 + (u.1 - u.0) * f64::from(i) / 10.0;
                            let pv = v.0 + (v.1 - v.0) * f64::from(j) / 10.0;
                            let p = s.eval(Interval::from_f64(pu), Interval::from_f64(pv));
                            let at = p.x * n.x + p.y * n.y + p.z * n.z;
                            assert!(
                                support.lo() <= at.hi() && at.lo() <= support.hi(),
                                "{what} {u:?} × {v:?} along {n:?}: the support {support:?} \
                                 meets the point's enclosure at ({pu}, {pv}), {at:?}"
                            );
                        }
                    }
                }
                if small {
                    let n = centre_normal.map(Interval::from_f64);
                    let (support, boxed) = (hull.support(n), Hull::Box(cell.enc).support(n));
                    assert!(
                        support.hi() - support.lo() < 0.25 * (boxed.hi() - boxed.lo()),
                        "{what} {u:?} × {v:?}: along the centre normal the chart's support \
                         {support:?} is under a quarter of the box's {boxed:?}"
                    );
                }
            }
        }
    }

    /// **A net whose weights do not certify is not read**: the quarter
    /// cylinder with its middle weights carrying a refused decoration,
    /// which a walk can hand a net and the net's mint refuses,
    /// reads the cell's box, whose support does not certify, against
    /// the certified control. Red if the support reads a restricted net
    /// without every weight certified positive.
    #[test]
    fn a_net_whose_weights_do_not_certify_reads_the_box() {
        let n = Vec3::new(1.0, 1.0, 0.0).map(Interval::from_f64);
        let certified = quarter(middle_weight());
        let Surface::Nurbs(net) = &certified else {
            panic!("a spline patch")
        };
        let middle = core::f64::consts::FRAC_1_SQRT_2;
        let walked = net.fixture_at(|x: Interval| if x.lo() == middle { trv(middle) } else { x });
        assert!(
            walked.held_weights().iter().any(|w| !w.is_certified()),
            "the middle weights do not certify"
        );
        let walked = Surface::Nurbs(Arc::new(walked));
        for (refused, s) in [(false, certified.clone()), (true, walked)] {
            let cell = Cell::bare(&s, (0.25, 0.5), (0.0, 1.0));
            let hull = Hull::of(&s, cell);
            assert_eq!(
                matches!(hull, Hull::Box(_)),
                refused,
                "the box is read where a weight is refused: {refused}"
            );
            assert_eq!(
                poisoned(hull.support(n)),
                refused,
                "the support certifies where every weight does: {refused}"
            );
        }
    }

    /// **The support compare discharges only off the band.** The unit
    /// cube's `+x` face and its copy's `-x` face are `1` apart, and
    /// their planes' supports read that exactly. Against a bound `1 − m`
    /// with `m` inside the band, the margin is in band and the pair is
    /// not separated; against `0.5` it is.
    #[test]
    fn the_support_compare_discharges_only_off_the_band() {
        let brick = |x| {
            crate::test_support_fixtures::brick::<Interval>(
                x,
                (0.0, 1.0),
                (0.0, 1.0),
                Tol::witness(),
            )
        };
        let (a, b) = (brick((0.0, 1.0)), brick((2.0, 3.0)));
        fn facing(
            body: &crate::Body<Interval>,
            x: f64,
            which: Which,
        ) -> super::Window<'_, Interval> {
            body.faces()
                .find_map(|(f, _)| {
                    let w = window_of(body, f, which, None, &crate::clearance::PointTies::of(body))
                        .ok()?;
                    let p = w.surface.eval(
                        Interval::from_bounds(w.u.0, w.u.0),
                        Interval::from_bounds(w.v.0, w.v.0),
                    );
                    let normal = w.surface.normal(
                        Interval::from_bounds(w.u.0, w.u.0),
                        Interval::from_bounds(w.v.0, w.v.0),
                    );
                    ((p.x.lo() - x).abs() < 1e-9 && normal.x.lo().abs() > 0.5).then_some(w)
                })
                .expect("the facing face")
        }
        let (wa, wb) = (
            facing(&a, 1.0, Which::First),
            facing(&b, 2.0, Which::Second),
        );
        let pair = CellPair {
            a: Cell::of(&wa),
            b: Cell::of(&wb),
            depth: 0,
            fresh: false,
        };
        let band = Band::linear(Tol::witness()).unwrap();
        let in_band = 0.5 * (band.zero() + band.escalate());
        for (c, separated) in [(1.0 - in_band, false), (0.5, true)] {
            let read = separated_by_support(pair, &wa, &wb, super::Ask::past(c), band, false);
            assert_eq!(read, separated, "separated against {c}");
        }
    }

    /// **A pair the five directions leave undecided is parted along a
    /// searched one, by a gap under the pair's distance.** A cell of a
    /// cylinder about `z`, `3e-3` rad round and straddling `z = 0`, beside
    /// a cell of the plane `z = 0` whose near side stands off the arc's
    /// end: `review_curved`'s pair at the depth budget, reduced. The
    /// cylinder's normal at its cell's centre is `6.5e-3` rad off the
    /// direction that parts them, which over the cells' extent costs more
    /// than the gap, so the best of the five reads no gap. The lengths are
    /// scaled so that the pair's distance, the closed form
    /// `r (1 − cos 0.005) − 3e-7` at `r = 0.05`, is `1.9` escalations;
    /// the angles, and so the search, are the same at every scale. The
    /// search stops at a gap decided positive, at least one escalation,
    /// and a certified gap is at most the distance, so a gap read one
    /// escalation too far reads past it. Red if the search is not taken,
    /// or reads a gap the pair does not have.
    #[test]
    fn a_pair_the_five_directions_miss_is_parted_along_a_searched_one() {
        let band = Band::linear(Tol::witness()).unwrap();
        let gap = 0.05 * (1.0 - 0.005f64.cos()) - 3e-7;
        let closed = 1.9 * band.escalate();
        let k = closed / gap;
        let r = 0.05 * k;
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, -r, 0.0), Vec3::unit_z(), Vec3::unit_y()),
            radius: geom::Radius::fixture(r, Tol::witness()),
        }
        .fixture_at(geom_core::lift::Embed);
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        }
        .fixture_at(geom_core::lift::Embed);
        let a = Cell::bare(&cylinder, (-0.008, -0.005), (-6e-5 * k, 6e-5 * k));
        let b = Cell::bare(&plane, (1.5e-4 * k, 3e-4 * k), (-3e-7 * k, 6e-5 * k));
        let (ha, hb) = (Hull::of(&cylinder, a), Hull::of(&plane, b));
        let five = support_separation((&cylinder, a, &ha), (&plane, b, &hb))
            .expect("a finite direction among the five");
        assert!(
            five.1.lo() < 0.0,
            "the best of the five reads no gap: {five:?}"
        );
        let decided = |d: Interval| d.lo() >= band.escalate();
        let searched = searched_separation(&ha, &hb, five, decided);
        assert!(
            decided(searched),
            "the searched gap {searched:?} is decided positive at the band"
        );
        assert!(
            searched.lo() <= closed,
            "the searched gap {searched:?} is under the pair's distance {closed:e}"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod depth_rows {
    use geom_core::{Band, Interval, Point3, Real, RigidMotion, Tol, Turns, UnitVec3, Vec3};

    use super::{
        BoundVerdict, Budgets, Cell, CellPair, ClearanceBound, DEFAULT_MAX_CELL_DEPTH, Side, Sweep,
        Which, Window, parted_in_depth, separated_by_support, window_of,
    };
    use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet};
    use crate::{Body, FaceKey};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// Two cylinder wall sheets in one body, over one azimuth span and
    /// height, sharing nothing.
    fn walls(a: CylFrame, b: CylFrame) -> (Body<f64>, FaceKey, FaceKey) {
        let mut body = Body::<f64>::new();
        let mut wall =
            |frame| cyl_wall_sheet(&mut body, frame, (0.2, 1.4), (0.0, 1.0), Tol::witness());
        let (fa, fb) = (wall(a), wall(b));
        (body, fa, fb)
    }

    /// The injectivity question over the two walls, with a verifier
    /// that confirms nothing.
    fn injective(body: &Body<f64>, faces: [FaceKey; 2]) -> super::BoundReport<()> {
        let side = Side {
            body,
            faces: faces.to_vec(),
        };
        let windows = side.windows(Which::First).expect("each wall has a window");
        let sweep = Sweep {
            bound: ClearanceBound::StrictlyPositive,
            band: band(),
            budgets: Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 128,
                max_decisions: crate::clearance::DEFAULT_MAX_DECISIONS,
            },
        };
        sweep.run(&windows, &windows, true, |_| Err("no witness".to_owned()))
    }

    /// **Two walls a thin gap apart that share nothing are apart at
    /// their root, off the band only, and two that cross are not.**
    /// Coaxial cylinder sheets of radius 1 and 1.001: the pair is apart
    /// in the axis's depth against a bound of zero and of half the gap,
    /// and not against one within the band of the gap, though the
    /// supports along a direction separate the two sheets at no bound.
    /// The injectivity question holds without a split. Three sheets are
    /// not apart in depth: one a gap inside the band away, one whose
    /// gap is past the census's pads by less than the band, and a unit
    /// sheet about an axis 0.1 off the first's, which crosses it at
    /// mid-span. Of the first and the last the question does not hold.
    /// Red where the root's depth gap is not asked (the pair then spends
    /// the row's 128 pairs), where the gap is read by its sign rather
    /// than against the band, where a margin of zero is read as parting,
    /// where the bound is not taken off it, or where a gap that does not
    /// certify parts the pair.
    #[test]
    fn walls_a_thin_gap_apart_are_apart_at_their_root_and_only_off_the_band() {
        let band = band();
        let in_band = 0.5 * (band.zero() + band.escalate());
        let apart = |wa: &Window<'_, f64>, wb: &Window<'_, f64>, c: f64| {
            parted_in_depth(wa, wb, super::Ask::past(c), band, Interval::from_certified)
        };
        // The gap the reading takes its bound off, as `depth_gap`
        // computes it: the walls' radii apart, less both faces' pads.
        // Written out here so that a change to the pad reds this row,
        // which is the certificate's guard on a number it does not own.
        let pads = 2.0 * crate::boxes::sweep_pad(band);
        let padded_gap = 1.001 - 1.0 - pads;
        let read = |b: CylFrame| {
            let (body, fa, fb) = walls(CylFrame::canonical(1.0), b);
            let window = |f| {
                window_of(
                    &body,
                    f,
                    Which::First,
                    None,
                    &crate::clearance::PointTies::of(&body),
                )
                .expect("a wall has a window")
            };
            let (wa, wb) = (window(fa), window(fb));
            let pair = CellPair {
                a: Cell::of(&wa),
                b: Cell::of(&wb),
                depth: 0,
                fresh: false,
            };
            (
                [0.0, 5e-4, 1e-3 - in_band, padded_gap].map(|c| apart(&wa, &wb, c)),
                separated_by_support(pair, &wa, &wb, super::Ask::past(0.0), band, false),
                injective(&body, [fa, fb]),
                parted_in_depth(
                    &wa,
                    &wb,
                    super::Ask::past(0.0),
                    band,
                    crate::test_support_fixtures::trv,
                ),
            )
        };

        let (parted, along, report, uncertified) = read(CylFrame::canonical(1.001));
        assert_eq!(
            parted,
            [true, true, false, false],
            "a gap of 0.001, against 0, 0.0005, the gap less half the band, and the padded gap \
             itself, a margin of zero"
        );
        assert!(
            !uncertified,
            "a gap whose crossing does not certify parts nothing"
        );
        assert!(
            !along,
            "the supports along a direction do not separate the whole sheets"
        );
        assert!(
            matches!(report.verdict, BoundVerdict::Holds),
            "the walls hold: {:?}",
            report.verdict
        );
        assert_eq!(
            report.receipt.splits, 0,
            "at their roots: {:?}",
            report.receipt
        );

        let past_the_pads = pads + in_band;
        for (what, other, never_holds) in [
            (
                "a gap in the band",
                CylFrame::canonical(1.0 + in_band),
                true,
            ),
            (
                "a gap past the pads by less than the band",
                CylFrame::canonical(1.0 + past_the_pads),
                false,
            ),
            (
                "a wall that crosses",
                CylFrame {
                    origin: geom_core::Point3::new(0.0718, -0.0696, 0.0),
                    ..CylFrame::canonical(1.0)
                },
                true,
            ),
        ] {
            let (parted, _, report, _) = read(other);
            assert_eq!(parted, [false; 4], "{what}: not apart in depth");
            assert!(
                !(never_holds && matches!(report.verdict, BoundVerdict::Holds)),
                "{what}: the question does not hold: {:?}",
                report.verdict
            );
        }
    }

    /// **No wall pair is parted in depth past its sampled distance.**
    /// 600 pairs of trimmed cylinder wall sheets, each in its own body:
    /// coaxial a thin or a wide gap apart, the axis nudged off or
    /// tilted, or in general position. No pair is parted by more than
    /// the least distance between 49 × 13 points of each, and none is
    /// parted at all with two of those points within the pads. The
    /// draws are one fixed stream: the row is the review's probe of PR
    /// 7119 kept as it was run, and its floor (over 300 pairs drawn,
    /// over 50 parted) says the stream still reaches the reading.
    #[test]
    fn no_wall_pair_is_parted_in_depth_past_its_sampled_distance() {
        struct Lcg(u64);
        impl Lcg {
            fn next(&mut self) -> f64 {
                self.0 = self
                    .0
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
            }
            fn sym(&mut self) -> f64 {
                2.0 * self.next() - 1.0
            }
            fn unit(&mut self) -> Vec3<f64> {
                loop {
                    let v = Vec3::new(self.sym(), self.sym(), self.sym());
                    let n = v.norm();
                    if n > 0.2 && n < 1.0 {
                        return v * (1.0 / n);
                    }
                }
            }
        }
        let band = band();
        let mut rng = Lcg(0x7119);
        let (mut parted, mut crossing_near, mut draws) = (0usize, 0usize, 0usize);
        for i in 0..600 {
            let axis = rng.unit();
            let u_ref = axis.cross(rng.unit()).normalize();
            let origin = Point3::new(0.0, 0.0, 0.0);
            let ra = 0.3 + 1.5 * rng.next();
            let fa = CylFrame {
                origin,
                axis,
                radius: ra,
                u_ref,
            };
            // The second wall: coaxial a thin or wide gap away, the axis
            // nudged off or tilted, or a wall in general position.
            let kind = i % 4;
            let gap = match i % 3 {
                0 => 1e-3 * rng.next(),
                1 => 0.2 * rng.next(),
                _ => 1e-7 * rng.next(),
            };
            let fb = match kind {
                0 => CylFrame {
                    radius: ra + gap,
                    ..fa
                },
                1 => CylFrame {
                    origin: origin + u_ref * (gap * 1.5 * rng.sym()) + axis * rng.sym(),
                    radius: ra + gap,
                    u_ref: (u_ref + axis.cross(u_ref) * rng.sym()).normalize(),
                    ..fa
                },
                2 => {
                    let tilt = (axis + u_ref * (0.01 * rng.sym())).normalize();
                    CylFrame {
                        origin,
                        axis: tilt,
                        radius: ra + gap,
                        u_ref: tilt.cross(axis.cross(u_ref)).normalize(),
                    }
                }
                _ => {
                    let ax = rng.unit();
                    CylFrame {
                        origin: origin + rng.unit() * (2.0 * rng.next()),
                        axis: ax,
                        radius: 0.3 + 1.5 * rng.next(),
                        u_ref: ax.cross(rng.unit()).normalize(),
                    }
                }
            };
            let span = |rng: &mut Lcg| {
                let u0 = 0.1 + 2.0 * rng.next();
                let v0 = rng.sym();
                (
                    (u0, u0 + 0.3 + 3.0 * rng.next()),
                    (v0, v0 + 0.2 + 1.5 * rng.next()),
                )
            };
            let (sa, sb) = (span(&mut rng), span(&mut rng));
            let build = |frame: CylFrame, (us, vs): ((f64, f64), (f64, f64))| {
                std::panic::catch_unwind(|| {
                    let mut body = Body::<f64>::new();
                    let f = cyl_wall_sheet(&mut body, frame, us, vs, Tol::witness());
                    (body, f)
                })
                .ok()
            };
            let (Some((ba, ka)), Some((bb, kb))) = (build(fa, sa), build(fb, sb)) else {
                continue;
            };
            let (Ok(wa), Ok(wb)) = (
                window_of(
                    &ba,
                    ka,
                    Which::First,
                    None,
                    &crate::clearance::PointTies::of(&ba),
                ),
                window_of(
                    &bb,
                    kb,
                    Which::Second,
                    None,
                    &crate::clearance::PointTies::of(&bb),
                ),
            ) else {
                continue;
            };
            draws += 1;
            let sample = |f: &CylFrame, (us, vs): ((f64, f64), (f64, f64))| -> Vec<Point3<f64>> {
                let n = 48;
                let m = 12;
                (0..=n)
                    .flat_map(|a| {
                        (0..=m).map(move |b| {
                            f.at::<f64>(
                                us.0 + (us.1 - us.0) * (a as f64) / (n as f64),
                                vs.0 + (vs.1 - vs.0) * (b as f64) / (m as f64),
                            )
                        })
                    })
                    .collect()
            };
            let (pa, pb) = (sample(&fa, sa), sample(&fb, sb));
            let least = pa
                .iter()
                .flat_map(|p| pb.iter().map(move |q| (*p - *q).norm()))
                .fold(f64::INFINITY, f64::min);
            let apart = |c: f64| {
                parted_in_depth(
                    &wa,
                    &wb,
                    super::Ask::past(c),
                    band,
                    Interval::from_certified,
                ) || parted_in_depth(
                    &wb,
                    &wa,
                    super::Ask::past(c),
                    band,
                    Interval::from_certified,
                )
            };
            let zero = apart(0.0);
            parted += usize::from(zero);
            crossing_near += usize::from(least < 1e-2);
            assert!(
                !apart(least),
                "draw {i} kind {kind}: read apart by more than the sampled least distance {least:e}\n{fa:?} {sa:?}\n{fb:?} {sb:?}"
            );
            assert!(
                !(zero && least < 2.0 * crate::boxes::sweep_pad(band)),
                "draw {i} kind {kind}: read apart with a sampled pair {least:e} apart"
            );
        }
        println!("draws {draws}, read apart {parted}, sampled within 1e-2: {crossing_near}");
        assert!(
            draws > 300 && parted > 50,
            "the probe draws and parts pairs"
        );
    }

    /// **Each face's depths are read in its own body, under a metric
    /// bound as under the strict one.** The two walls in two bodies,
    /// the second after walls of its own body's that the first body has
    /// no face for: the pair is parted in depth, either way round, and
    /// the two-body sweep answers at the root, `≥ 0.0005` holding and
    /// `≤ 0.0005` exceeded with no split. Red where one body reads both
    /// faces, or where a metric bound is not asked the depth gap (each
    /// then spends the row's 128 pairs).
    #[test]
    fn walls_in_two_bodies_are_each_read_in_their_own_under_either_bound() {
        let (inner, fa, _) = walls(CylFrame::canonical(1.0), CylFrame::canonical(3.0));
        let (outer, fb) = {
            let mut body = Body::<f64>::new();
            let mut wall = |r| {
                cyl_wall_sheet(
                    &mut body,
                    CylFrame::canonical(r),
                    (0.2, 1.4),
                    (0.0, 1.0),
                    Tol::witness(),
                )
            };
            let faces = [wall(5.0), wall(7.0), wall(1.001)];
            (body, faces[2])
        };
        assert!(
            inner.faces().all(|(k, _)| k != fb),
            "the first body has no face of the second wall's key"
        );
        let wa = window_of(
            &inner,
            fa,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&inner),
        )
        .expect("a wall has a window");
        let wb = window_of(
            &outer,
            fb,
            Which::Second,
            None,
            &crate::clearance::PointTies::of(&outer),
        )
        .expect("a wall has a window");
        let at = Interval::from_f64;
        for (x, y) in [(&wa, &wb), (&wb, &wa)] {
            assert!(
                parted_in_depth(
                    x,
                    y,
                    super::Ask::past(0.0),
                    band(),
                    Interval::from_certified
                ),
                "walls 0.001 apart, each in its own body"
            );
        }
        let side = |body, face| Side {
            body,
            faces: vec![face],
        };
        let (a, b) = (side(&inner, fa), side(&outer, fb));
        let xa = a.windows(Which::First).expect("a wall has a window");
        let xb = b.windows(Which::Second).expect("a wall has a window");
        for (bound, holds) in [
            (ClearanceBound::AtLeast(at(5e-4)), true),
            (ClearanceBound::AtMost(at(5e-4)), false),
        ] {
            let sweep = Sweep {
                bound,
                band: band(),
                budgets: Budgets {
                    max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                    max_cell_pairs: 128,
                    max_decisions: crate::clearance::DEFAULT_MAX_DECISIONS,
                },
            };
            let report: super::BoundReport<()> =
                sweep.run(&xa, &xb, false, |_| Err("no witness".to_owned()));
            assert_eq!(
                (
                    matches!(report.verdict, BoundVerdict::Holds),
                    matches!(report.verdict, BoundVerdict::Exceeded),
                    report.receipt.splits
                ),
                (holds, !holds, 0),
                "{bound:?} answers at the root: {:?} {:?}",
                report.verdict,
                report.receipt
            );
        }
    }

    /// **A side read through a motion is parted in depth as the same
    /// pair built in place is** (`[placement.frame]`), at `f64` and at
    /// `Interval`. Two walls of radius 1 and 1.001 about `z`, each in its
    /// own body:
    ///
    /// - parted in one frame, and with both read through one shift;
    /// - not parted with either read through a shift of 0.5 across the
    ///   axis, where the walls cross, and the question does not hold;
    /// - the outer wall built about an axis 0.5 off: parted read through
    ///   the shift that carries it onto the inner's axis, and not through
    ///   the opposite one, which a map read backwards would align;
    /// - the inner wall built about an axis 0.5 off the other way, its
    ///   seam a quarter turn back, and read through a quarter turn about
    ///   `z`, the outer through a shift: the two motions put the walls
    ///   over each other on one axis only composed in that order
    ///   (`a⁻¹ ∘ b`, not `b ∘ a⁻¹`), and they are parted;
    /// - the inner read through a skew turn and shift, against the outer
    ///   built where that motion puts it: parted, as in place.
    ///
    /// Red where a placed window's depths are not asked (the agreeing
    /// cases then read `false`), where a placed face's depth is read in
    /// the question's frame against the other's own (the crossing walls
    /// read 0.001 apart), or where the relative motion is inverted,
    /// composed in the other order, or carries a site's origin without
    /// turning its axis.
    #[test]
    fn walls_read_through_a_motion_are_parted_as_built_in_place() {
        macro_rules! read {
            ($T:ty) => {{
                let lane = stringify!($T);
                let at = <$T>::from_f64;
                let sheet = |frame: CylFrame| {
                    let mut body = Body::<$T>::new();
                    let f =
                        cyl_wall_sheet(&mut body, frame, (0.2, 1.4), (0.0, 1.0), Tol::witness());
                    (body, f)
                };
                let wall = |radius: f64, origin: Point3<f64>| {
                    sheet(CylFrame {
                        origin,
                        ..CylFrame::canonical(radius)
                    })
                };
                let shift = |x: f64, y: f64| {
                    RigidMotion::translation(Vec3::new(at(x), at(y), at(0.0)))
                        .expect("a finite shift")
                };
                type Read<'b> = Result<super::Windows<'b, $T>, super::EngineRefusal>;
                fn windows<'b>(
                    (a, fa): &'b (Body<$T>, FaceKey),
                    ma: Option<RigidMotion<$T>>,
                    (b, fb): &'b (Body<$T>, FaceKey),
                    mb: Option<RigidMotion<$T>>,
                ) -> (Read<'b>, Read<'b>) {
                    let side = |body, face| Side {
                        body,
                        faces: vec![face],
                    };
                    (
                        side(a, *fa).windows_at(Which::First, ma.as_ref()),
                        side(b, *fb).windows_at(Which::Second, mb.as_ref()),
                    )
                }
                let parted = |a, ma, b, mb| {
                    let (Ok(wa), Ok(wb)) = windows(a, ma, b, mb) else {
                        panic!("{lane}: a wall has a window");
                    };
                    let apart = |x: &Window<'_, $T>, y: &Window<'_, $T>| {
                        parted_in_depth(
                            x,
                            y,
                            super::Ask::past(0.0),
                            band(),
                            Interval::from_certified,
                        )
                    };
                    (apart(&wa.of[0], &wb.of[0]), apart(&wb.of[0], &wa.of[0]))
                };
                let origin = Point3::origin();
                let (inner, outer) = (wall(1.0, origin), wall(1.001, origin));
                let outer_off = wall(1.001, Point3::new(0.5, 0.0, 0.0));
                // Its seam a quarter turn back, so the quarter turn brings its
                // azimuths over the outer's and the two overlap on one axis.
                let inner_off = sheet(CylFrame {
                    origin: Point3::new(0.0, -0.5, 0.0),
                    u_ref: -Vec3::unit_y(),
                    ..CylFrame::canonical(1.0)
                });
                let quarter =
                    RigidMotion::turned(Point3::origin(), UnitVec3::exact_z(), Turns::quarters(1));
                let axis = |x: f64, y: f64, z: f64| Vec3::new(at(x), at(y), at(z));
                let skew = RigidMotion::translation(axis(7.0, -3.0, 4.0))
                    .unwrap()
                    .compose(
                        RigidMotion::rotation(
                            UnitVec3::new(
                                axis(1.0, -2.0, 0.5),
                                geom_core::test_support::StandIn::Reading,
                                band(),
                            )
                            .unwrap(),
                            at(0.9),
                        )
                        .unwrap(),
                    )
                    .unwrap();
                let skew64 = RigidMotion::translation(Vec3::new(7.0, -3.0, 4.0))
                    .unwrap()
                    .compose(
                        RigidMotion::rotation(
                            UnitVec3::new(
                                Vec3::new(1.0, -2.0, 0.5),
                                geom_core::test_support::StandIn::Reading,
                                band(),
                            )
                            .unwrap(),
                            0.9,
                        )
                        .unwrap(),
                    )
                    .unwrap();
                let outer_moved = sheet(CylFrame {
                    origin: skew64.transform_point(origin),
                    axis: skew64.transform_vec(Vec3::unit_z()),
                    radius: 1.001,
                    u_ref: skew64.transform_vec(Vec3::unit_x()),
                });
                for (what, a, ma, b, mb, want) in [
                    ("in one frame", &inner, None, &outer, None, true),
                    (
                        "both shifted",
                        &inner,
                        Some(shift(0.5, 0.0)),
                        &outer,
                        Some(shift(0.5, 0.0)),
                        true,
                    ),
                    (
                        "the second shifted across",
                        &inner,
                        None,
                        &outer,
                        Some(shift(0.5, 0.0)),
                        false,
                    ),
                    (
                        "the first shifted across",
                        &inner,
                        Some(shift(-0.5, 0.0)),
                        &outer,
                        None,
                        false,
                    ),
                    (
                        "the outer carried onto the axis",
                        &inner,
                        None,
                        &outer_off,
                        Some(shift(-0.5, 0.0)),
                        true,
                    ),
                    (
                        "the outer carried off it",
                        &inner,
                        None,
                        &outer_off,
                        Some(shift(0.5, 0.0)),
                        false,
                    ),
                    (
                        "the inner carried onto it",
                        &outer_off,
                        None,
                        &inner,
                        Some(shift(0.5, 0.0)),
                        true,
                    ),
                    (
                        "a turn and a shift composed",
                        &inner_off,
                        Some(quarter),
                        &outer,
                        Some(shift(0.5, 0.0)),
                        true,
                    ),
                    (
                        "a skew motion, as in place",
                        &inner,
                        Some(skew),
                        &outer_moved,
                        None,
                        true,
                    ),
                ] {
                    assert_eq!(parted(a, ma, b, mb), (want, want), "{lane}: {what}");
                }
                let (Ok(wa), Ok(wb)) = windows(&inner, None, &outer, Some(shift(0.5, 0.0))) else {
                    panic!("{lane}: a wall has a window");
                };
                let sweep = Sweep {
                    bound: ClearanceBound::StrictlyPositive,
                    band: band(),
                    budgets: Budgets {
                        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                        max_cell_pairs: 128,
                        max_decisions: crate::clearance::DEFAULT_MAX_DECISIONS,
                    },
                };
                let report: super::BoundReport<()> =
                    sweep.run(&wa, &wb, false, |_| Err("no witness".to_owned()));
                assert!(
                    !matches!(report.verdict, BoundVerdict::Holds),
                    "{lane}: the crossing walls do not hold: {:?} {:?}",
                    report.verdict,
                    report.receipt
                );
            }};
        }
        read!(f64);
        read!(Interval);
    }

    /// **Nested tori read through a motion hold at their root, as built
    /// in place.** Two torus patches about one core, tube radii 0.45 and
    /// 0.425, over one chart window, each in its own body: 0.025 apart,
    /// sharing nothing. Built in place, with the inner held in its own
    /// coordinates and read through a skew motion beside an outer built
    /// where the motion puts it, and with both read through the motion,
    /// the question holds at the root, with no split. Red where a placed
    /// window is not asked its depths: each placed pair then refuses for
    /// pairs at the row's 4,096, and at 65,536 holds only after about
    /// 37,000 splits.
    #[test]
    fn nested_tori_read_through_a_motion_hold_at_their_root_as_built_in_place() {
        let band = band();
        let axis = UnitVec3::new(
            Vec3::new(1.0, -2.0, 0.5),
            geom_core::test_support::StandIn::Reading,
            band,
        )
        .unwrap();
        let m = RigidMotion::translation(Vec3::new(7.0, -3.0, 4.0))
            .unwrap()
            .compose(RigidMotion::rotation(axis, 0.9).unwrap())
            .unwrap();
        let torus = |minor: f64, motion: Option<&RigidMotion<f64>>| {
            let (o, z, x) = (Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
            let (o, z, x) = motion.map_or((o, z, x), |m| {
                (m.transform_point(o), m.transform_vec(z), m.transform_vec(x))
            });
            crate::boxes::tests::torus_wall(o, z, x, 2.0, minor, (0.1, 3.0), (-3.0, 3.0))
        };
        let (outer, inner, outer_moved) =
            (torus(0.45, None), torus(0.425, None), torus(0.45, Some(&m)));
        let sweep = Sweep {
            bound: ClearanceBound::StrictlyPositive,
            band,
            budgets: Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 4_096,
                max_decisions: crate::clearance::DEFAULT_MAX_DECISIONS,
            },
        };
        let run = |(a, fa): &(Body<f64>, FaceKey),
                   at_a: Option<&RigidMotion<f64>>,
                   (b, fb): &(Body<f64>, FaceKey),
                   at_b: Option<&RigidMotion<f64>>| {
            let side = |body, face| Side {
                body,
                faces: vec![face],
            };
            let wa = side(a, *fa).windows_at(Which::First, at_a).unwrap();
            let wb = side(b, *fb).windows_at(Which::Second, at_b).unwrap();
            let report: super::BoundReport<()> =
                sweep.run(&wa, &wb, false, |_| Err("no witness".to_owned()));
            report
        };
        for (what, report) in [
            ("built in place", run(&outer, None, &inner, None)),
            (
                "the inner placed",
                run(&outer_moved, None, &inner, Some(&m)),
            ),
            ("both placed", run(&outer, Some(&m), &inner, Some(&m))),
        ] {
            assert!(
                matches!(report.verdict, BoundVerdict::Holds) && report.receipt.splits == 0,
                "{what}: the tori hold at their root: {:?} {:?}",
                report.verdict,
                report.receipt
            );
        }
    }

    /// **A sphere's centre is carried through the relative motion.** A
    /// unit-sphere zone at heights 0.9 to 0.99 read through a shift of 0.8,
    /// against a wall of radius 0.3, heights 0 to 0.5, about an axis at
    /// `(0.8, 0, 0)`: only the sphere's centre parts them (the wall lies
    /// within 0.59 of it, the zone at 1), either side placed, either way
    /// round. Then a smaller wall about an axis at `(0.3, 0, 0)`, which the
    /// zone crosses when read through the shift `(0.211, −0.092, −0.795)`:
    /// not parted. Red where the centre is not carried: the first reads
    /// the wall about the uncarried centre, and the crossing pair reads the
    /// whole small wall within 0.6 of it, a spurious part.
    #[test]
    fn a_sphere_centre_is_carried_through_the_relative_motion() {
        let sphere = crate::boxes::sphere_rect_rows::sphere_zone_sheet(
            (0.2, 1.4),
            (0.9, 0.99),
            Tol::witness(),
        );
        let wall = |x: f64, radius: f64, height: f64| {
            let mut body = Body::<f64>::new();
            let frame = CylFrame {
                origin: Point3::new(x, 0.0, 0.0),
                ..CylFrame::canonical(radius)
            };
            let f = cyl_wall_sheet(&mut body, frame, (0.2, 1.4), (0.0, height), Tol::witness());
            (body, f)
        };
        let shift = |x: f64, y: f64, z: f64| RigidMotion::translation(Vec3::new(x, y, z)).unwrap();
        let parted = |a: &(Body<f64>, FaceKey),
                      ma: Option<RigidMotion<f64>>,
                      b: &(Body<f64>, FaceKey),
                      mb: Option<RigidMotion<f64>>| {
            let wa = window_of(
                &a.0,
                a.1,
                Which::First,
                ma.as_ref(),
                &crate::clearance::PointTies::of(&a.0),
            )
            .unwrap();
            let wb = window_of(
                &b.0,
                b.1,
                Which::Second,
                mb.as_ref(),
                &crate::clearance::PointTies::of(&b.0),
            )
            .unwrap();
            let at = |x: &Window<'_, f64>, y: &Window<'_, f64>| {
                parted_in_depth(
                    x,
                    y,
                    super::Ask::past(0.0),
                    band(),
                    Interval::from_certified,
                )
            };
            (at(&wa, &wb), at(&wb, &wa))
        };
        let (wide, small) = (wall(0.8, 0.3, 0.5), wall(0.3, 0.2, 0.3));
        for (what, a, ma, b, mb, want) in [
            (
                "the zone across the small wall",
                &sphere,
                Some(shift(0.211, -0.092, -0.795)),
                &small,
                None,
                false,
            ),
            (
                "the sphere placed",
                &sphere,
                Some(shift(0.8, 0.0, 0.0)),
                &wide,
                None,
                true,
            ),
            (
                "the sphere placed, second",
                &wide,
                None,
                &sphere,
                Some(shift(0.8, 0.0, 0.0)),
                true,
            ),
            (
                "the wall placed",
                &sphere,
                None,
                &wide,
                Some(shift(-0.8, 0.0, 0.0)),
                true,
            ),
        ] {
            assert_eq!(parted(a, ma, b, mb), (want, want), "{what}");
        }
    }

    /// **Crossing torus patches read through a motion are never parted.**
    /// Tubes 0.425 and 0.45 over one chart window, their cores 0.2 apart
    /// along the axis, so the patches cross; the inner read through a skew
    /// motion beside the outer built at its image. Red where a core's axis
    /// is not carried, or a site is read in the wrong frame: the tubes'
    /// core depths then read 0.025 apart, a spurious part.
    #[test]
    fn crossing_tori_read_through_a_motion_are_not_parted() {
        let axis = UnitVec3::new(
            Vec3::new(1.0, -2.0, 0.5),
            geom_core::test_support::StandIn::Reading,
            band(),
        )
        .unwrap();
        let m = RigidMotion::translation(Vec3::new(7.0, -3.0, 4.0))
            .unwrap()
            .compose(RigidMotion::rotation(axis, 0.9).unwrap())
            .unwrap();
        let torus = |minor: f64, lift: f64, motion: Option<&RigidMotion<f64>>| {
            let (o, z, x) = (Point3::new(0.0, 0.0, lift), Vec3::unit_z(), Vec3::unit_x());
            let (o, z, x) = motion.map_or((o, z, x), |m| {
                (m.transform_point(o), m.transform_vec(z), m.transform_vec(x))
            });
            crate::boxes::tests::torus_wall(o, z, x, 2.0, minor, (0.1, 3.0), (-3.0, 3.0))
        };
        let (inner, outer_moved) = (torus(0.425, 0.2, None), torus(0.45, 0.0, Some(&m)));
        let wa = window_of(
            &inner.0,
            inner.1,
            Which::First,
            Some(&m),
            &crate::clearance::PointTies::of(&inner.0),
        )
        .unwrap();
        let wb = window_of(
            &outer_moved.0,
            outer_moved.1,
            Which::Second,
            None,
            &crate::clearance::PointTies::of(&outer_moved.0),
        )
        .unwrap();
        let at = |p: &Window<'_, f64>, q: &Window<'_, f64>| {
            parted_in_depth(
                p,
                q,
                super::Ask::past(0.0),
                band(),
                Interval::from_certified,
            )
        };
        assert_eq!(
            (at(&wa, &wb), at(&wb, &wa)),
            (false, false),
            "the patches cross"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod cap_rows {
    use core::f64::consts::TAU;
    use geom_core::interval::Interval;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Band, Tol, Vec3};

    use super::{Cell, Hull, RegionMemo, Which, window_of};
    use crate::cell_region::CellRegion;

    /// A sphere face with the north pole at a corner, between the
    /// meridians `u = 0.3` and `u = 1.2` above the height `0.6`.
    fn pole_corner() -> (crate::Body<f64>, crate::FaceKey) {
        crate::boxes::sphere_rect_rows::sphere_pole_sheet((0.3, 1.2), 0.6, Tol::witness())
    }

    /// The cap's points: on the unit sphere, `t` of the outset from the
    /// north pole, at 32 azimuths, with the unit direction to each from
    /// the axis.
    fn cap_points(outset: f64) -> Vec<([f64; 3], [f64; 3])> {
        let mut points = Vec::new();
        for k in 0..32 {
            let phi = TAU * f64::from(k) / 32.0;
            for t in [0.25, 0.5, 0.999] {
                let theta = 2.0 * (t * outset * 0.5).asin();
                points.push((
                    [
                        theta.sin() * phi.cos(),
                        theta.sin() * phi.sin(),
                        theta.cos(),
                    ],
                    [phi.cos(), phi.sin(), 0.0],
                ));
            }
        }
        points
    }

    /// **A capped cell's hull holds its cap.** The support test reads a
    /// cell's points off [`Hull::of`]; a top-row cell of a pole-cornered
    /// sphere face stands for the face's cap about the pole, at every
    /// azimuth, so its hull's support along each horizontal direction
    /// must reach the cap's points that way. The control: the hull of the
    /// same rectangle read bare misses some.
    ///
    /// *Breaks if* [`Hull::of`] reads a capped cell by its carrier's
    /// cover over the bare rectangle in place of its box.
    #[test]
    fn a_capped_cells_hull_holds_the_cap_about_its_pole() {
        let (body, face) = pole_corner();
        let w = window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let cap = w
            .cap
            .expect("a pole-cornered sphere face's window is capped");
        assert!(cap.north, "the corner's pole is the north one");
        let deep = cap.outset * 1e-3;
        let (u, v) = ((w.u.0, w.u.0 + deep), (w.v.1 - deep, w.v.1));
        let c = Cell::on(&w, u, v);
        assert!(c.capped, "a cell reaching the window's pole end is capped");
        let (hull, bare) = (
            Hull::of(&w.surface, c),
            Hull::of(&w.surface, Cell::bare(&w.surface, u, v)),
        );
        let mut missed = 0;
        for (p, n) in cap_points(cap.outset) {
            let along = p[0] * n[0] + p[1] * n[1];
            let n = Vec3::new(
                Interval::from_bounds(n[0], n[0]),
                Interval::from_bounds(n[1], n[1]),
                Interval::from_bounds(n[2], n[2]),
            );
            assert!(
                hull.support(n).hi() >= along,
                "the cap point {p:?} lies past the capped hull's support along {n:?}"
            );
            if bare.support(n).hi() < along {
                missed += 1;
            }
        }
        assert!(
            missed > 0,
            "the control: the bare hull holds the whole cap (outset {}), so the row \
             shows nothing",
            cap.outset
        );
    }

    /// **A capped cell is never read off its face.** A top-row cell at
    /// the window's `u` low end, short of the face's meridian `u = 0.3`:
    /// its rectangle lies off the face, but it stands for the cap about
    /// the pole, whose points the face holds at every azimuth, so its
    /// region must not be read [`CellRegion::Outside`], which would
    /// discharge it unread.
    ///
    /// This row stays green with [`RegionMemo::ask`]'s capped arm
    /// dropped: the rectangle's image holds the pole, a vertex of the
    /// face, and the region reader then reads it `Undecided` on its own.
    /// It pins the outcome, whichever reading gives it.
    #[test]
    fn a_capped_cell_short_of_its_faces_meridian_is_not_read_outside() {
        let (body, face) = pole_corner();
        let w = window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let cap = w
            .cap
            .expect("a pole-cornered sphere face's window is capped");
        assert!(
            w.u.0 < 0.3,
            "the window's u starts short of the meridian: {:?}",
            w.u
        );
        let deep = cap.outset * 1e-3;
        let u = (w.u.0, w.u.0 + (0.3 - w.u.0) * 0.5);
        let c = Cell::on(&w, u, (w.v.1 - deep, w.v.1));
        assert!(c.capped);
        let band = Band::linear(Tol::witness()).unwrap();
        let region = RegionMemo::at(band).ask(false, 0, &w, c);
        assert_ne!(region, CellRegion::Outside, "the capped cell {c:?}");
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod seated_windows {
    use geom_core::{Band, Point3, RigidMotion, Tol, UnitVec3, Vec3};

    use super::{Budgets, ClearanceBound, DEFAULT_MAX_CELL_DEPTH, Side, Sweep, Which};

    /// Whether `w` is a whole turn, wherever it starts.
    fn whole_turn((lo, hi): (f64, f64)) -> bool {
        (lo, hi) == crate::injective::turn_from(lo)
    }

    /// **A torus face's window is its loop's chart rectangle only on the
    /// loop's bounded side.** The patch `[0.3, 1.9] × [−0.7, 0.8]` and its
    /// complement have one loop and the same images; the patch's window
    /// is that rectangle, widened by its slack alone, and the
    /// complement's is the whole tube. Red if the window is read off the
    /// images without the side (the complement's would be the patch's,
    /// missing every point of the complement), or if a torus window is
    /// the whole tube again.
    #[test]
    fn a_torus_window_is_its_loops_rectangle_on_the_bounded_side_alone() {
        let patch = |clockwise: bool| {
            let at = (Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
            if clockwise {
                crate::boxes::tests::torus_wall_clockwise(
                    at.0,
                    at.1,
                    at.2,
                    2.0,
                    0.5,
                    (0.3, 1.9),
                    (-0.7, 0.8),
                )
            } else {
                crate::boxes::tests::torus_wall(at.0, at.1, at.2, 2.0, 0.5, (0.3, 1.9), (-0.7, 0.8))
            }
        };
        let (body, face) = patch(false);
        let w = super::window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let near = |(lo, hi): (f64, f64), (a, b): (f64, f64)| {
            lo <= a && b <= hi && a - lo < 1e-9 && hi - b < 1e-9
        };
        assert!(
            near(w.u, (0.3, 1.9)) && near(w.v, (-0.7, 0.8)),
            "the patch's window is its rectangle: {:?} × {:?}",
            w.u,
            w.v
        );
        let (body, face) = patch(true);
        let w = super::window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        assert!(
            whole_turn(w.u) && whole_turn(w.v),
            "the complement's window is the whole tube: {:?} × {:?}",
            w.u,
            w.v
        );
    }

    /// **A torus window's side reads alike reverted and across the
    /// seam.** The patch and its complement, each as built and reverted
    /// (all four sense-and-direction quadrants), on a patch inside the
    /// chart, one past the turn and one straddling `u = 0`: the patch's
    /// window spans it (modulo a turn), the complement's is the whole
    /// tube. Red if the side reads the sense alone or the direction
    /// alone (`bounded = !sense` passes the as-built pair only), or if a
    /// lift past the seam reads the wrong side.
    #[test]
    fn a_torus_windows_side_reads_alike_reverted_and_across_the_seam() {
        let at = (Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let turn = core::f64::consts::TAU;
        for us in [(0.3, 1.9), (5.8, 6.9), (-0.4, 0.4)] {
            let vs = (-0.7, 0.8);
            let patch = crate::boxes::tests::torus_wall(at.0, at.1, at.2, 2.0, 0.5, us, vs);
            let comp =
                crate::boxes::tests::torus_wall_clockwise(at.0, at.1, at.2, 2.0, 0.5, us, vs);
            for ((body, face), is_patch) in [(patch, true), (comp, false)] {
                for rev in [false, true] {
                    let b = if rev {
                        body.revert().unwrap()
                    } else {
                        body.clone()
                    };
                    let w = super::window_of(
                        &b,
                        face,
                        Which::First,
                        None,
                        &crate::clearance::PointTies::of(&b),
                    )
                    .unwrap();
                    if is_patch {
                        let k = |lo: f64, a: f64| ((a - lo) / turn).round() * turn;
                        let span = |(lo, hi): (f64, f64), (a, b): (f64, f64)| {
                            lo + k(lo, a) <= a && b <= hi + k(lo, a)
                        };
                        assert!(
                            span(w.u, us) && span(w.v, vs),
                            "patch {us:?} rev={rev}: {:?}x{:?}",
                            w.u,
                            w.v
                        );
                    } else {
                        assert!(
                            whole_turn(w.u) && whole_turn(w.v),
                            "complement {us:?} rev={rev}: {:?}x{:?}",
                            w.u,
                            w.v
                        );
                    }
                }
            }
        }
    }

    /// **A sheet window's side reads alike reverted**: the sheet's patch
    /// `[0.3, 1.9] × [−0.7, 0.8]` (`R = 0.5`, `r = 1`, apexes at
    /// `v* ≈ 2.09`) windows to its latitude, and the sheet with that
    /// patch cut out keeps the whole sheet, each as built and reverted.
    /// Red if the sheet's latitude is read without the side.
    #[test]
    fn a_sheet_windows_side_reads_alike_reverted() {
        let at = (Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let (us, vs) = ((0.3, 1.9), (-0.7, 0.8));
        let patch = crate::boxes::tests::sheet_wall(at.0, at.1, at.2, 0.5, 1.0, us, vs);
        let hole = crate::boxes::tests::sheet_wall_clockwise(at.0, at.1, at.2, 0.5, 1.0, us, vs);
        let sheet = super::sheet_latitude(
            geom_core::interval::Interval::from_bounds(0.5, 0.5),
            geom_core::interval::Interval::from_bounds(1.0, 1.0),
        );
        for ((body, face), is_patch) in [(patch, true), (hole, false)] {
            for rev in [false, true] {
                let b = if rev {
                    body.revert().unwrap()
                } else {
                    body.clone()
                };
                let w = super::window_of(
                    &b,
                    face,
                    Which::First,
                    None,
                    &crate::clearance::PointTies::of(&b),
                )
                .unwrap();
                assert_eq!(
                    w.u,
                    crate::injective::full_turn(),
                    "rev={rev}: the whole turn"
                );
                if is_patch {
                    assert!(
                        w.v.0 <= vs.0
                            && vs.1 <= w.v.1
                            && vs.0 - w.v.0 < 1e-9
                            && w.v.1 - vs.1 < 1e-9,
                        "patch rev={rev}: {:?}",
                        w.v
                    );
                } else {
                    assert_eq!(w.v, sheet, "the holed sheet rev={rev}: the whole sheet");
                }
            }
        }
    }

    /// **A cylinder face's window holds the face and ends where it does,
    /// across the seam.** Wall patches of radius `0.7`, upright and on a
    /// generic frame, over azimuths ending at the turn and wrapping it
    /// from either side, under each sense, one of them reverted, at both
    /// scalars: the stored azimuth of every sampled point of the
    /// face lies in the window modulo a turn, and the window is no wider
    /// than the face's span past a hair. A drum's wall, the whole turn,
    /// keeps the whole turn. Red if the window misses part of the face (a
    /// span read off the images without their lift across the seam, or
    /// without its slack), or if a patch's window is the whole turn again.
    #[test]
    fn a_cylinder_window_holds_its_face_and_ends_where_it_does_across_the_seam() {
        use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet, set_sheet_sense};
        macro_rules! read {
            ($T:ty, $lane:expr) => {{
                type T = $T;
                let lane: &str = $lane;
                let turn = core::f64::consts::TAU;
                let tol = Tol::witness();
                let mid = |x: T| {
                    let (lo, hi) = geom_core::CertifiedEnclosure::certified_bracket(x)
                        .expect("a certified frame")
                        .pair();
                    0.5 * (lo + hi)
                };
                let vs = (-0.3, 0.8);
                let frames = [
                    CylFrame::canonical(0.7),
                    CylFrame {
                        origin: Point3::new(0.3, -1.2, 0.5),
                        ..CylFrame::tilted(0.7, 0.9)
                    },
                ];
                for (fi, frame) in frames.into_iter().enumerate() {
                    for us in [(4.5, turn), (5.8, 6.9), (-0.4, 0.4)] {
                        for (sense, rev) in [(false, true), (true, false)] {
                            let what = format!("{lane} frame {fi} {us:?} sense={sense} rev={rev}");
                            let mut body = crate::Body::<T>::new();
                            let face = cyl_wall_sheet(&mut body, frame, us, vs, tol);
                            set_sheet_sense(
                                &mut body,
                                face,
                                geom_brep::FaceSense::of_same_sense(sense),
                                tol,
                            );
                            let body = if rev { body.revert().unwrap() } else { body };
                            let w = super::window_of(
                                &body,
                                face,
                                Which::First,
                                None,
                                &crate::clearance::PointTies::of(&body),
                            )
                            .unwrap();
                            assert!(
                                w.u.1 - w.u.0 < us.1 - us.0 + 1e-9,
                                "{what}: the window ends where the face does: {:?}",
                                w.u
                            );
                            let chart = match body.proven_face(face).surface() {
                                Ok(geom::Surface::Cylinder { frame, .. }) => Some(*frame),
                                _ => None,
                            }
                            .expect("a cylinder face");
                            let (o, x, y) = (chart.origin(), chart.u_ref(), chart.v_ref());
                            let (o, x, y) = (o.map(mid), x.map(mid), y.map(mid));
                            for i in 0..=64 {
                                for j in 0..=4 {
                                    let p: Point3<f64> = frame.at(
                                        us.0 + (us.1 - us.0) * f64::from(i) / 64.0,
                                        vs.0 + (vs.1 - vs.0) * f64::from(j) / 4.0,
                                    );
                                    let d = p - o;
                                    let u = geom_core::Real::atan2(d.dot(y), d.dot(x));
                                    let lifted = u + ((w.u.0 - u) / turn).ceil() * turn;
                                    assert!(
                                        lifted <= w.u.1,
                                        "{what}: the face's azimuth {u} lies outside {:?}",
                                        w.u
                                    );
                                }
                            }
                        }
                    }
                }
                let drum = crate::test_support_fixtures::seamless_drum::<T>(0.7, 0.5, tol);
                let mut walls = 0;
                for (face, _) in drum.faces() {
                    if let Ok(geom::Surface::Cylinder { .. }) = drum.proven_face(face).surface() {
                        walls += 1;
                        let w = super::window_of(
                            &drum,
                            face,
                            Which::First,
                            None,
                            &crate::clearance::PointTies::of(&drum),
                        )
                        .unwrap();
                        assert_eq!(
                            w.u,
                            crate::injective::full_turn(),
                            "{lane}: the drum's wall"
                        );
                    }
                }
                assert_eq!(walls, 1, "{lane}: the drum has one wall");
            }};
        }
        read!(f64, "f64");
        read!(geom_core::interval::Interval, "Interval");
    }

    /// **A brick beside a seam-crossing cylinder patch is read at either
    /// end.** The patch `u ∈ [5.8, 6.9]` of radius `1` wraps the seam; a
    /// brick `0.05` off its wall inside either end is never read to hold
    /// `≥ 0.2`, and one `0.4` past its far end is. The verifier confirms
    /// nothing, so only a walk that certified every cell pair clear says
    /// `Holds`; the far brick and any brick a window misses are cleared
    /// at the root, so a small budget keeps the row's power. Red if the
    /// walk's window misses the stretch on either side of the seam: the
    /// brick there then reads `Holds`.
    #[test]
    fn a_brick_beside_a_seam_crossing_cylinder_patch_is_read_at_either_end() {
        use crate::test_support_fixtures::{CylFrame, brick, cyl_wall_sheet, set_sheet_sense};
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut patch = crate::Body::<f64>::new();
        let face = cyl_wall_sheet(
            &mut patch,
            CylFrame::canonical(1.0),
            (5.8, 6.9),
            (0.0, 1.0),
            tol,
        );
        set_sheet_sense(&mut patch, face, geom_brep::FaceSense::ALONG, tol);
        let wall = Side {
            body: &patch,
            faces: vec![face],
        }
        .windows(Which::First)
        .unwrap();
        let sweep = Sweep {
            bound: ClearanceBound::at_least(0.2),
            band,
            budgets: Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 64,
                max_decisions: crate::clearance::DEFAULT_MAX_DECISIONS,
            },
        };
        for (azimuth, holds) in [(5.85_f64, false), (6.85, false), (7.3, true)] {
            let at = Point3::origin() + Vec3::new(azimuth.cos(), azimuth.sin(), 0.0) * 1.05;
            let near: crate::Body<f64> = brick(
                (at.x - 0.02, at.x + 0.02),
                (at.y - 0.02, at.y + 0.02),
                (0.48, 0.52),
                tol,
            );
            let wn = Side {
                body: &near,
                faces: near.faces().map(|(k, _)| k).collect(),
            }
            .windows(Which::Second)
            .unwrap();
            let report = sweep.run(&wall, &wn, false, |_| Err::<(), _>("no witness".to_owned()));
            assert_eq!(
                matches!(report.verdict, super::BoundVerdict::Holds),
                holds,
                "a brick at azimuth {azimuth}: {:?} {:?}",
                report.verdict,
                report.receipt
            );
        }
    }

    /// **A walk past its work bound refuses the split it would still make,
    /// naming the bound** ([`Budgets::max_decisions`]). The seam-crossing
    /// patch of the row above, its near brick at azimuth 5.85: with no
    /// decisions to spend, the first split refuses
    /// [`CellBudget::Decisions`], and the walk takes no more than that one
    /// level's work. The far brick at 7.3 still holds: its one root task
    /// is admitted before the walk has spent a decision, and is decided
    /// clear with no split. The bound is read as a task or a split is
    /// admitted, never in the middle of one.
    /// Red if the bound is read nowhere (the near brick refuses on some
    /// other ground, or answers), or within a task (the far brick
    /// refuses).
    #[test]
    fn a_walk_past_its_work_bound_refuses_the_split_naming_the_bound() {
        use crate::clearance::{CellBudget, DEFAULT_MAX_DECISIONS, EngineRefusal};
        use crate::test_support_fixtures::{CylFrame, brick, cyl_wall_sheet, set_sheet_sense};
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut patch = crate::Body::<f64>::new();
        let face = cyl_wall_sheet(
            &mut patch,
            CylFrame::canonical(1.0),
            (5.8, 6.9),
            (0.0, 1.0),
            tol,
        );
        set_sheet_sense(
            &mut patch,
            face,
            geom_brep::FaceSense::of_same_sense(true),
            tol,
        );
        let wall = Side {
            body: &patch,
            faces: vec![face],
        }
        .windows(Which::First)
        .unwrap();
        let sweep = |max_decisions| Sweep {
            bound: ClearanceBound::at_least(0.2),
            band,
            budgets: Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 64,
                max_decisions,
            },
        };
        let report_at = |azimuth: f64, max_decisions| {
            let at = Point3::origin() + Vec3::new(azimuth.cos(), azimuth.sin(), 0.0) * 1.05;
            let near: crate::Body<f64> = brick(
                (at.x - 0.02, at.x + 0.02),
                (at.y - 0.02, at.y + 0.02),
                (0.48, 0.52),
                tol,
            );
            let wn = Side {
                body: &near,
                faces: near.faces().map(|(k, _)| k).collect(),
            }
            .windows(Which::Second)
            .unwrap();
            sweep(max_decisions).run(&wall, &wn, false, |_| Err::<(), _>("no witness".to_owned()))
        };
        let near = report_at(5.85, 0);
        assert!(
            matches!(
                near.verdict,
                super::BoundVerdict::Refused(EngineRefusal::Budget {
                    stop: CellBudget::Decisions { max_decisions: 0 },
                    ..
                })
            ),
            "the near brick refuses at the work bound: {:?} {:?}",
            near.verdict,
            near.receipt
        );
        let near_free = report_at(5.85, DEFAULT_MAX_DECISIONS);
        assert!(
            !matches!(
                near_free.verdict,
                super::BoundVerdict::Refused(EngineRefusal::Budget {
                    stop: CellBudget::Decisions { .. },
                    ..
                })
            ),
            "under the shipped bound the near brick is not stopped by it: {:?}",
            near_free.verdict
        );
        let far = report_at(7.3, 0);
        assert!(
            matches!(far.verdict, super::BoundVerdict::Holds),
            "the far brick, cleared with no split, holds at a bound of zero: {:?} {:?}",
            far.verdict,
            far.receipt
        );
    }

    /// **A trimmed face read across a turn sweeps as the placed face does**
    /// (`[placement.frame]`; [`Side::windows_at`]). A sphere lune, its
    /// window the whole sphere and its face a quarter of it, against a
    /// brick that cuts the sphere away from the lune, so the only cells
    /// of the window near the brick hold none of the face, and the sweep
    /// holds only by reading them off it.
    ///
    /// **Why the window is wider than the face.** The lune runs from pole
    /// to pole between the meridians `u = 0.3` and `u = 1.9`, so its chart
    /// window reaches both poles. The chart-window door then gives it the
    /// whole turn in `u` (`cover.rs`'s "a sphere": both poles reached).
    /// [`window_of`] puts that turn on `full_turn()` and ends `v` past
    /// both poles. A door that narrows a face reaching both poles makes
    /// this row's `outside > 0` premise false and turns the row red by
    /// name; the row then needs a face that door still widens.
    /// Read with the patch built where a skew motion puts it, and with the
    /// patch held in its own coordinates and its window read through that
    /// motion,
    /// the sweep holds in both, each reading cells off the face as off it
    /// and deciding some; and a cell straddling the patch's edge reads its
    /// region alike in both, undecided. The straddling cell's region carries
    /// the pin against a window read without the placed face's own lift:
    /// the Holds and Violated asserts pass under that mutant, the region
    /// assert does not.
    ///
    /// A second brick stands 0.1 off the lune's middle, and `≥ 0.3` is
    /// violated in both frames: the cells there read on the face.
    ///
    /// *Breaks if* a cell's region is read against the placed carrier and
    /// the face's own boundary together (the window's own lift dropped):
    /// the two frames disagree, every cell reads clear of the boundary, and
    /// a cell straddling the lune's edge reads by its centre alone.
    #[test]
    fn a_trimmed_face_read_across_a_turn_sweeps_as_the_placed_face() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let axis = UnitVec3::new(
            Vec3::new(1.0, -2.0, 0.5),
            geom_core::test_support::StandIn::Reading,
            band,
        )
        .unwrap();
        let m = RigidMotion::translation(Vec3::new(7.0, -3.0, 4.0))
            .unwrap()
            .compose(RigidMotion::rotation(axis, 0.9).unwrap())
            .unwrap();
        let (patch, face) = crate::boxes::sphere_rect_rows::sphere_lune_sheet((0.3, 1.9), tol);
        let (moved, moved_face) = (crate::transform_rigid(&patch, &m).unwrap(), face);
        let brick: crate::Body<f64> = crate::transform_rigid(
            &crate::test_support_fixtures::brick((0.7, 1.1), (-0.7, -0.3), (-0.2, 0.2), tol),
            &m,
        )
        .unwrap();
        let brick_side = Side {
            body: &brick,
            faces: brick.faces().map(|(k, _)| k).collect(),
        };
        let wb = brick_side.windows(Which::Second).unwrap();
        let sweep = Sweep {
            bound: ClearanceBound::at_least(0.3),
            band,
            budgets: Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 200_000,
                max_decisions: crate::clearance::DEFAULT_MAX_DECISIONS,
            },
        };
        fn windows<'b>(
            (body, face): (&'b crate::Body<f64>, crate::FaceKey),
            at: Option<&RigidMotion<f64>>,
        ) -> super::Windows<'b, f64> {
            Side {
                body,
                faces: vec![face],
            }
            .windows_at(Which::First, at)
            .unwrap()
        }
        let run = |placed, at| {
            sweep.run(&windows(placed, at), &wb, false, |_| {
                Err::<(), _>("no witness".to_owned())
            })
        };
        let (held, seated) = (
            run((&moved, moved_face), None),
            run((&patch, face), Some(&m)),
        );
        for (what, report) in [("placed", &held), ("read through its motion", &seated)] {
            assert_eq!(
                report.verdict,
                super::BoundVerdict::Holds,
                "{what}: the brick cuts the sphere off the lune, so only cells off the face \
                 come near it: {:?}",
                report.receipt
            );
            assert!(
                report.receipt.outside > 0 && report.decided > 0,
                "{what}: the sweep reads cells off the face as off it: {:?}",
                report.receipt
            );
        }
        // A second brick, 0.1 past the lune's middle along its outward
        // radial: the cells there hold the face, so `≥ 0.3` is violated,
        // and the sweep sees it only if it reads those cells on the face.
        let radial = Vec3::new(1.1f64.cos(), 1.1f64.sin(), 0.0);
        let at = Point3::origin() + radial * 1.1;
        let near: crate::Body<f64> = crate::transform_rigid(
            &crate::test_support_fixtures::brick(
                (at.x - 0.02, at.x + 0.02),
                (at.y - 0.02, at.y + 0.02),
                (-0.02, 0.02),
                tol,
            ),
            &m,
        )
        .unwrap();
        let wn = Side {
            body: &near,
            faces: near.faces().map(|(k, _)| k).collect(),
        }
        .windows(Which::Second)
        .unwrap();
        // One cell straddling the patch's `u = 1.9` edge reads its region
        // alike in both frames: undecided, the edge inside its reach, its
        // centre just off the face.
        let cell_u = (1.88, 1.98);
        let cell_v = (-0.05, 0.05);
        let region = |placed: (&crate::Body<f64>, crate::FaceKey), motion| {
            let w = super::window_of(
                placed.0,
                placed.1,
                Which::First,
                motion,
                &super::PointTies::of(placed.0),
            )
            .unwrap();
            let cell = super::Cell::on(&w, cell_u, cell_v);
            super::RegionMemo::at(band).ask(false, 0, &w, cell)
        };
        let here = region((&moved, moved_face), None);
        assert_eq!(
            here,
            crate::cell_region::CellRegion::Undecided,
            "the premise: the cell straddles the patch's edge"
        );
        assert_eq!(
            region((&patch, face), Some(&m)),
            here,
            "the straddling cell's region, read through the motion"
        );
        for (what, placed, motion) in [
            ("placed", (&moved, moved_face), None),
            ("read through its motion", (&patch, face), Some(&m)),
        ] {
            let report = sweep.run(&windows(placed, motion), &wn, false, |_| {
                Ok::<(), String>(())
            });
            assert!(
                matches!(report.verdict, super::BoundVerdict::Violated(())),
                "{what}: a brick 0.1 off the face's middle violates `≥ 0.3`: {:?} {:?}",
                report.verdict,
                report.receipt
            );
        }
    }
}

/// **A claim on a clearance is open only past its bound**
/// (`[verdicts.bound]`), at both of the sweep's bounds: the whole sweep's
/// verdict and [`Ask::reading`]'s against the rule written out over the
/// two ends of the margin.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod claim_rows {
    use super::{
        Ask, BoundVerdict, Budgets, Cell, ClearanceBound, ClearanceRead, Hull, Reading, Side,
        Sweep, Which, apart_about_loci, support_separation,
    };
    use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet, prism_z};
    use crate::{Body, FaceKey};
    use geom_core::k_stats::Kept;
    use geom_core::test_support::claim_on_a_bound;
    use geom_core::{Band, Interval, Point3, Real, Tol};

    /// What a claim answers.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Says {
        Holds,
        Fails,
        Open,
    }

    /// The rule for one bound, over the ends of how far past it the
    /// separation is, in ε.
    fn one_sided((lo, hi): (f64, f64)) -> Says {
        let eps = band().zero();
        match claim_on_a_bound((-hi * eps, -lo * eps), band()) {
            Some(Kept::Holds) => Says::Holds,
            Some(Kept::Fails) => Says::Fails,
            None => Says::Open,
        }
    }

    /// `=`: both bounds at once.
    fn both(a: Says, b: Says) -> Says {
        match (a, b) {
            (Says::Fails, _) | (_, Says::Fails) => Says::Fails,
            (Says::Holds, Says::Holds) => Says::Holds,
            _ => Says::Open,
        }
    }

    /// How far the separation stands above its bound, in ε, as the ends
    /// of an enclosure: each a point, and the near or the far end of a
    /// wide enclosure.
    fn poses() -> Vec<(f64, f64)> {
        [
            -40.0, -20.0, -9.0, -3.0, -1.5, -0.5, 0.0, 0.5, 1.5, 3.0, 9.0, 20.0, 40.0,
        ]
        .into_iter()
        .flat_map(|k| [(k, k), (k - 1e3, k), (k, k + 1e3)])
        .collect()
    }

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The poses a whole sweep is run at: well inside, 3ε inside, on it,
    /// half an ε past, 3ε past and 20ε past, read from either side; and
    /// two wide enclosures ending 3ε from the bound.
    const SWEPT: [(f64, f64); 9] = [
        (-20.0, -20.0),
        (-3.0, -3.0),
        (-0.5, -0.5),
        (0.0, 0.0),
        (3.0, 3.0),
        (0.5, 0.5),
        (20.0, 20.0),
        (-1e3, -3.0),
        (3.0, 1e3),
    ];

    /// The bound a separation of `gap` stands `(lo, hi)` ε above.
    fn bound_at(gap: f64, (lo, hi): (f64, f64)) -> Interval {
        let eps = Tol::witness().eps();
        Interval::from_bounds(gap - hi * eps, gap - lo * eps)
    }

    /// Two pairs of faces `gap` apart: the facing sides of two bricks,
    /// which their boxes and supports part, and two coaxial walls, whose
    /// cells sag past the gap along every direction and are parted in
    /// depth alone.
    fn pairs<T: crate::props::AtRestPolicy>(gap: f64) -> [[(Body<T>, FaceKey); 2]; 2] {
        let tol = Tol::witness();
        let brick = |x0: f64, side: usize| {
            let prism = prism_z::<T>(
                &[(x0, 0.0), (x0 + 1.0, 0.0), (x0 + 1.0, 1.0), (x0, 1.0)],
                0.0,
                1.0,
                tol,
            );
            (prism.body, prism.side_faces[side])
        };
        let wall = |r: f64| {
            let mut body = Body::new();
            let face = cyl_wall_sheet(
                &mut body,
                CylFrame::canonical(r),
                (0.2, 1.4),
                (0.0, 1.0),
                tol,
            );
            (body, face)
        };
        [
            [brick(0.0, 1), brick(1.0 + gap, 3)],
            [wall(1.0), wall(1.0 + gap)],
        ]
    }

    /// The sweep's verdict of `pair` under each of `≥`, `≤` and `=`, at
    /// every [`SWEPT`] pose, against the rule, on a budget that an
    /// undecided pair spends at once: at each scalar by a macro, so the
    /// walk names no bound of its own.
    macro_rules! sweeps {
        ($($lane:ident: $t:ty),*) => {$(
            fn $lane() {
                let lane = stringify!($t);
                let gap = 0.25;
                for (what, pair) in ["bricks", "walls"].into_iter().zip(pairs::<$t>(gap)) {
                    let [a, b] = &pair;
                    let side = |(body, face): &'_ (Body<$t>, FaceKey)| (*face, body.clone());
                    let ((fa, ba), (fb, bb)) = (side(a), side(b));
                    let wa = Side {
                        body: &ba,
                        faces: vec![fa],
                    };
                    let wb = Side {
                        body: &bb,
                        faces: vec![fb],
                    };
                    let (wa, wb) = (
                        wa.windows(Which::First).unwrap(),
                        wb.windows(Which::Second).unwrap(),
                    );
                    for (lo, hi) in SWEPT {
                        let c = bound_at(gap, (lo, hi));
                        let (above, below) = (one_sided((lo, hi)), one_sided((-hi, -lo)));
                        for (bound, says) in [
                            (ClearanceBound::AtMost(c), above),
                            (ClearanceBound::AtLeast(c), below),
                            (ClearanceBound::Within { lo: c, hi: c }, both(above, below)),
                        ] {
                            let sweep = Sweep {
                                bound,
                                band: band(),
                                budgets: Budgets {
                                    max_cell_depth: 1,
                                    max_cell_pairs: 2,
                                    max_decisions: crate::clearance::DEFAULT_MAX_DECISIONS,
                                },
                            };
                            let report = sweep.run(&wa, &wb, false, |pair| {
                                pair.ask.confirms(Interval::from_f64(gap), band())
                            });
                            let read = match report.verdict {
                                BoundVerdict::Holds | BoundVerdict::Within(()) => Says::Holds,
                                BoundVerdict::Violated(()) | BoundVerdict::Exceeded => Says::Fails,
                                BoundVerdict::Refused(_) => Says::Open,
                                BoundVerdict::Crossed(at) => panic!("no crossing is asked: {at:?}"),
                            };
                            assert_eq!(
                                read, says,
                                "{what} at {lane}, {lo} to {hi} ε above {bound:?}: {:?}",
                                report.verdict
                            );
                        }
                    }
                }
            }
        )*};
    }
    sweeps!(sweeps_f64: f64, sweeps_interval: Interval);

    /// **A clearance short of its bound holds, however near.** Each pose
    /// against `≥`, `≤` and `=`, of two pairs of faces, one parted by its
    /// cells and one in depth. Red where the band is read on both sides of
    /// a bound (3ε inside is then refused), where the two bounds' sides
    /// are swapped, where a separation at its bound is not within it, or
    /// where an arm that parts the walls keeps the two-sided band.
    #[test]
    fn a_clearance_is_in_doubt_only_past_its_bound() {
        sweeps_f64();
        sweeps_interval();
    }

    /// **A lower bound on the separation that falls short of a claim
    /// proves nothing.** Two nested walls, radii 1 and 1.5, the outer's
    /// axis 0.1 off the inner's: they are 0.52 apart at their nearest,
    /// and `≥ 0.45` holds. At the root the support gap is a metre short of
    /// the claim, a reading that breaks it, and no gap about either axis
    /// clears it; their depths do. Red where a gap's broken reading
    /// answers the pair.
    #[test]
    fn a_gap_short_of_a_claim_breaks_nothing() {
        let wall = |radius: f64, x: f64| {
            let mut body = Body::<f64>::new();
            let frame = CylFrame {
                origin: Point3::new(x, 0.0, 0.0),
                ..CylFrame::canonical(radius)
            };
            let tol = Tol::witness();
            let face = cyl_wall_sheet(&mut body, frame, (0.2, 1.4), (0.0, 1.0), tol);
            (body, face)
        };
        let ((inner, fa), (outer, fb)) = (wall(1.0, 0.0), wall(1.5, 0.1));
        let windows = |body, face, which| {
            Side {
                body,
                faces: vec![face],
            }
            .windows(which)
            .unwrap()
        };
        let (wa, wb) = (
            windows(&inner, fa, Which::First),
            windows(&outer, fb, Which::Second),
        );
        let (x, y) = (&wa.of[0], &wb.of[0]);
        let c = 0.45;
        let ask = Ask::Below {
            bound: Interval::from_f64(c),
            strict: false,
        };
        let (a, b) = (Cell::of(x), Cell::of(y));
        let (ha, hb) = (Hull::of(&x.surface, a), Hull::of(&y.surface, b));
        let (sa, sb) = (&x.surface, &y.surface);
        let support = support_separation((sa, a, &ha), (sb, b, &hb)).unwrap().1;
        assert!(
            matches!(
                ask.reading_at(ClearanceRead::SupportGap, support, band()),
                Reading::Answers
            ),
            "the support gap is short of the claim: {support:?}"
        );
        assert!(!apart_about_loci((sa, &ha), (sb, &hb), ask, band()));
        let sweep = Sweep {
            bound: ClearanceBound::at_least(c),
            band: band(),
            budgets: Budgets {
                max_cell_depth: 1,
                max_cell_pairs: 2,
                max_decisions: crate::clearance::DEFAULT_MAX_DECISIONS,
            },
        };
        let report = sweep.run(&wa, &wb, false, |pair| {
            pair.ask.confirms(Interval::from_f64(0.52), band())
        });
        assert!(
            matches!(report.verdict, BoundVerdict::Holds),
            "{:?}",
            report.verdict
        );
    }

    /// **The strict question keeps the band on both sides**, and a claim
    /// does not: [`Ask::reading`] at every pose. Red where the strict
    /// question is read one-sided: it is then answered `Clear` or
    /// `Answers` on a gap inside the sliver band.
    #[test]
    fn the_strict_question_keeps_the_whole_band() {
        let gap = 0.25;
        for (lo, hi) in poses() {
            let bound = bound_at(gap, (lo, hi));
            let read = |ask: Ask| match ask.reading(Interval::from_f64(gap), band()) {
                Reading::Clear => Some(false),
                Reading::Answers => Some(true),
                Reading::Undecided(_) => None,
            };
            let answers = |says: Says, yes: Says| (says != Says::Open).then_some(says == yes);
            let (zero, past) = (band().zero(), band().escalate());
            let (near, far) = (lo * zero, hi * zero);
            let strict = if near >= past {
                Some(false)
            } else if far <= -past || (-zero <= near && far <= zero) {
                Some(true)
            } else {
                None
            };
            assert_eq!(
                [
                    read(Ask::Below {
                        bound,
                        strict: true
                    }),
                    read(Ask::Below {
                        bound,
                        strict: false
                    }),
                    read(Ask::Within { bound }),
                ],
                [
                    strict,
                    answers(one_sided((-hi, -lo)), Says::Fails),
                    answers(one_sided((lo, hi)), Says::Holds),
                ],
                "{lo} to {hi} ε above the bound"
            );
        }
    }
}

/// **The bracket of two faces that share nothing, read directly**
/// ([`least_distance`]) on hand-built pairs: two bricks' facing faces
/// set a gap apart or crossing, two coaxial cylinder walls, and a cone
/// against a brick's face at a shallow depth budget; and through the
/// injectivity question's own `pair`, two faces that touch and the cone
/// and the brick's face.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod bracket_rows {
    use std::collections::BTreeMap;

    use super::{
        Against, AtRefusal, AtStall, Bound, BracketBudget, Budgets, Candidate, Cell, CellBudget,
        CellPair, CellReceipt, ClearanceBound, DEFAULT_MAX_BRACKET_PAIRS, DEFAULT_MAX_CELL_DEPTH,
        DepthLimit, DischargeWidths, EngineRefusal, Hull, Least, LocalMemo, Open, Question,
        RegionMemo, Shared, Side, Sweep, Task, Walk, Which, Window, WindowFaces, Windows,
        least_distance, lower_end, separation, split, support_separation, window_of,
    };
    use crate::test_support_fixtures::{CylFrame, cone_cap, cyl_wall_sheet, prism_z};
    use crate::{Body, FaceKey};
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Band, Tol};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The bracket's budgets: the walk's depth budget `depth`, and the
    /// question's pair budget `max_pairs`.
    fn budgets(depth: u32, max_pairs: usize) -> Budgets {
        Budgets {
            max_cell_depth: depth,
            max_cell_pairs: max_pairs,
            max_decisions: crate::clearance::DEFAULT_MAX_DECISIONS,
        }
    }

    /// A unit brick over `x ∈ [x0, x0 + 1]`, `y ∈ [y0, y0 + 1]`,
    /// `z ∈ [0, 1]`, with its faces at `y0`, at `x0` and at `x0 + 1`.
    fn brick(x0: f64, y0: f64) -> (Body<f64>, [FaceKey; 3]) {
        let prism = prism_z::<f64>(
            &[
                (x0, y0),
                (x0 + 1.0, y0),
                (x0 + 1.0, y0 + 1.0),
                (x0, y0 + 1.0),
            ],
            0.0,
            1.0,
            Tol::witness(),
        );
        // Side `i` runs from corner `i` to corner `i + 1`.
        let s = prism.side_faces;
        (prism.body, [s[0], s[3], s[1]])
    }

    fn window_of_face(body: &Body<f64>, face: FaceKey) -> Windows<'_, f64> {
        Side {
            body,
            faces: vec![face],
        }
        .windows(Which::First)
        .unwrap()
    }

    /// The bracket of two windows, read at the strict bound.
    fn read(x: &Window<'_, f64>, y: &Window<'_, f64>, budgets: Budgets) -> Least {
        least_distance(
            (0, x),
            (1, y),
            &mut RegionMemo::at(band()),
            (ClearanceBound::StrictlyPositive, band()),
            budgets,
        )
    }

    /// The bracket of the far face of a brick at the origin and the near
    /// face of a brick `gap` past it, set `shift` along `y`, read with a
    /// budget of `max_pairs`.
    fn bracket(gap: f64, shift: f64, max_pairs: usize) -> Least {
        bracket_at(gap, shift, budgets(DEFAULT_MAX_CELL_DEPTH, max_pairs))
    }

    /// [`bracket`] at both `budgets`.
    fn bracket_at(gap: f64, shift: f64, budgets: Budgets) -> Least {
        let (a, [_, _, far]) = brick(0.0, 0.0);
        let (b, [_, near, _]) = brick(1.0 + gap, shift);
        let (wa, wb) = (window_of_face(&a, far), window_of_face(&b, near));
        read(&wa.of[0], &wb.of[0], budgets)
    }

    /// **A bracket the work bound stops names the work bound.** The
    /// offset facing faces `K·ε/2` apart, whose bracket straddles the
    /// band's edge and is refined, read at the question's pair budget
    /// with a work bound of no decisions, inside a frame of its own so
    /// the count starts at zero. The first split past the bound is
    /// refused for it, so the bracket is undecided at the work bound
    /// ([`BracketBudget::Decisions`]), and the bound question refuses
    /// [`EngineRefusal::BracketBudget`] naming it.
    ///
    /// Red if a split the work bound refuses leaves the bracket unspent:
    /// the level reads exhausted, it stalls, and a budget stop is read in
    /// the band ([`Least::AtBand`], [`EngineRefusal::BandGap`]); or if
    /// the bound is named as the bracket's pair budget.
    #[test]
    fn a_bracket_the_work_bound_stops_names_the_work_bound() {
        let (zero, k) = (band().zero(), band().escalate());
        let (a, [_, _, far]) = brick(0.0, 0.0);
        let (b, [_, near, _]) = brick(1.0 + 0.5 * k, 0.3);
        let (wa, wb) = (window_of_face(&a, far), window_of_face(&b, near));
        let frame = geom_core::k_stats::Bracket::open();
        let got = read(
            &wa.of[0],
            &wb.of[0],
            Budgets {
                max_decisions: 0,
                ..budgets(DEFAULT_MAX_CELL_DEPTH, DEFAULT_MAX_BRACKET_PAIRS)
            },
        );
        drop(frame.finish());
        assert!(
            matches!(
                got,
                Least::Undecided(BracketBudget::Decisions { max_decisions: 0 }, (lo, hi))
                    if zero < lo && lo <= k && k < hi
            ),
            "offset, K·ε/2 apart, no decisions: undecided at the work bound: {got:?}"
        );
        // The walk reads its own count as it admits a pair, and may stop there
        // before a bracket is asked, so the bound at which a bracket is the one
        // stopped is looked for.
        let named = (0..64).find(|&max_decisions| {
            let frame = geom_core::k_stats::Bracket::open();
            let (refusal, _, _) = root_pair_within(
                &wa.of[0],
                &wb.of[0],
                Budgets {
                    max_decisions,
                    ..budgets(DEFAULT_MAX_CELL_DEPTH, 65_536)
                },
                AtStall::Refuses,
            );
            drop(frame.finish());
            match refusal {
                Some(EngineRefusal::BracketBudget {
                    stop: BracketBudget::Decisions { max_decisions: n },
                    a,
                    b,
                    ..
                }) => {
                    assert_eq!((n, a, b), (max_decisions, far, near));
                    true
                }
                Some(EngineRefusal::Budget {
                    stop: CellBudget::Decisions { max_decisions: n },
                    ..
                }) => {
                    assert_eq!(n, max_decisions, "the walk's own stop names it too");
                    false
                }
                other => panic!("at {max_decisions} decisions: {other:?}"),
            }
        });
        assert!(
            named.is_some(),
            "a bracket the bound question asks is stopped"
        );
    }

    /// **A bracket held at the depth budget refuses there or is the walk's,
    /// as the question's policy says** ([`AtStall`]): the offset facing faces
    /// `K·ε/2` apart at a depth budget of none. The walk may read a pair past
    /// that depth ([`Fine`]), and a bracket not. Red if the at-rest policy
    /// refuses for the bracket, or main's walks one on.
    #[test]
    fn a_bracket_at_the_depth_budget_refuses_or_walks_by_the_question() {
        let (a, [_, _, far]) = brick(0.0, 0.0);
        let (b, [_, near, _]) = brick(1.0 + 0.5 * band().escalate(), 0.3);
        let (wa, wb) = (window_of_face(&a, far), window_of_face(&b, near));
        for (at_stall, refuses) in [(AtStall::Refuses, true), (AtStall::Walks, false)] {
            let (refusal, _, _) =
                root_pair_within(&wa.of[0], &wb.of[0], budgets(0, 65_536), at_stall);
            let bracket = matches!(
                refusal,
                Some(EngineRefusal::BracketBudget {
                    stop: BracketBudget::Depth { max_cell_depth: 0 },
                    ..
                })
            );
            assert_eq!(bracket, refuses, "{at_stall:?}: {refusal:?}");
        }
    }

    /// **A stalled bracket refuses or walks on as the question's policy
    /// says; a bracket wholly in the band refuses under both.** The
    /// facing faces `K·ε/2` apart, read by the injectivity question's own
    /// `pair` at its root:
    /// - set `0.3` along `y`, the bracket stalls with its lower end in
    ///   the band and its upper end past it ([`Least::AtBand`], not
    ///   wholly). Under [`AtStall::Refuses`] the pair refuses
    ///   [`EngineRefusal::BandGap`] carrying that bracket; under
    ///   [`AtStall::Walks`] it refuses nothing and the walk splits the
    ///   pair;
    /// - aligned, the bracket sits wholly in the band: it refuses
    ///   `BandGap` under both policies, and nothing is split.
    ///
    /// Red if the at-rest policy refuses a stall, if main's policy walks
    /// one on, or if a bracket wholly in the band is walked on.
    #[test]
    fn a_stalled_bracket_refuses_or_walks_by_the_question_and_a_wholly_in_band_one_refuses() {
        let (zero, k) = (band().zero(), band().escalate());
        let at = |shift: f64, at_stall: AtStall| {
            let (a, [_, _, far]) = brick(0.0, 0.0);
            let (b, [_, near, _]) = brick(1.0 + 0.5 * k, shift);
            let (wa, wb) = (window_of_face(&a, far), window_of_face(&b, near));
            let (refusal, _, split) = root_pair_within(
                &wa.of[0],
                &wb.of[0],
                budgets(DEFAULT_MAX_CELL_DEPTH, 65_536),
                at_stall,
            );
            (refusal, split)
        };
        let (refusal, split) = at(0.3, AtStall::Refuses);
        assert!(
            matches!(
                refusal,
                Some(EngineRefusal::BandGap { separation: (lo, hi), .. })
                    if zero < lo && lo <= k && k < hi
            ),
            "stalled, main's policy: refused at the band: {refusal:?}"
        );
        assert_eq!(split, 0, "stalled, main's policy: nothing is split");
        let (refusal, split) = at(0.3, AtStall::Walks);
        assert_eq!(refusal, None, "stalled, at rest: no refusal");
        assert!(split > 0, "stalled, at rest: the walk splits the pair");
        for at_stall in [AtStall::Refuses, AtStall::Walks] {
            let (refusal, split) = at(0.0, at_stall);
            assert!(
                matches!(
                    refusal,
                    Some(EngineRefusal::BandGap { separation: (lo, hi), .. })
                        if zero < lo && hi <= k
                ),
                "wholly in the band, {at_stall:?}: refused at the band: {refusal:?}"
            );
            assert_eq!(
                split, 0,
                "wholly in the band, {at_stall:?}: nothing is split"
            );
        }
    }

    /// **The injectivity question's own `pair` on a root pair of two
    /// faces that share nothing**, with a verifier that confirms nothing,
    /// at the depth budget `depth`: the lower bound's refusal, the receipt,
    /// and how many children the pair was split into.
    fn root_pair(
        x: &Window<'_, f64>,
        y: &Window<'_, f64>,
        depth: u32,
    ) -> (Option<EngineRefusal>, CellReceipt, usize) {
        root_pair_within(x, y, budgets(depth, 65_536), AtStall::Refuses)
    }

    /// [`root_pair`] within `budgets`, under the stall policy `at_stall`.
    fn root_pair_within(
        x: &Window<'_, f64>,
        y: &Window<'_, f64>,
        budgets: Budgets,
        at_stall: AtStall,
    ) -> (Option<EngineRefusal>, CellReceipt, usize) {
        let sweep = Sweep {
            bound: ClearanceBound::StrictlyPositive,
            band: band(),
            budgets,
        };
        let shared = [Shared::default()];
        let mut q = Bound {
            sweep: &sweep,
            at_stall,
            injective: true,
            shared: &shared,
            at_refusal: AtRefusal::End,
            faces: WindowFaces(vec![x.face], vec![y.face]),
            region: RegionMemo::at(band()),
            one_list: false,
            locals: LocalMemo::default(),
            across: BTreeMap::new(),
            cornered: 0,
            widths: DischargeWidths::empty(),
            lower_refusal: None,
            at_depth: super::AtDepth::default(),
            upper_refusal: None,
            violation: None,
            side_change: None,
            within: None,
            box_dependent: core::cell::Cell::new(None),
            verify: |_: Candidate<'_, '_, f64>| Err::<(), _>("no witness".to_owned()),
        };
        let mut walk = Walk {
            budgets: sweep.budgets,
            receipt: CellReceipt {
                candidates: 1,
                ..CellReceipt::default()
            },
            left: 0,
            next: Vec::new(),
            decisions_at_start: 0,
            fine: None,
            over_pairs: false,
        };
        let task = Task {
            k: 0,
            i: 0,
            j: 0,
            pair: CellPair {
                a: Cell::of(x),
                b: Cell::of(y),
                depth: 0,
                fresh: true,
            },
            open: Open {
                below: true,
                above: false,
            },
        };
        let _ = q.pair(&mut walk, task, x, y);
        (q.lower_refusal, walk.receipt, walk.next.len())
    }

    /// **Facing faces read by their bracket against the band.** Two unit
    /// bricks' facing faces, which share nothing, a gap apart:
    /// - `K·ε/2` apart and aligned: the centre stations face each other,
    ///   so the bracket sits wholly in the band at its root
    ///   ([`Least::AtBand`]);
    /// - `K·ε/2` apart and set `0.3` along `y`: no two centre stations
    ///   face each other, so the bracket straddles the band's edge, its
    ///   lower end holding the gap. At a budget of one pair, or with no depth
    ///   to split in, it is still straddling when that budget runs out
    ///   ([`Least::Undecided`], naming it); at
    ///   the question's budgets its upper end stops narrowing (at `0.05`,
    ///   measured) and its lower end is in the band when it stalls
    ///   ([`Least::AtBand`]);
    /// - `2K·ε` apart, either way: [`Least::Parted`].
    ///
    /// Red where a bracket in the band or across its edge parts the pair,
    /// where one undecided at a budget is read as in the band or names the
    /// other, or where one past the band does not part.
    #[test]
    fn facing_faces_read_by_their_bracket_against_the_band() {
        let (zero, k) = (band().zero(), band().escalate());
        let half = 0.5 * k;
        let got = bracket(half, 0.0, DEFAULT_MAX_BRACKET_PAIRS);
        assert!(
            matches!(got, Least::AtBand { separation: (lo, hi), wholly: true } if zero < lo && hi <= k),
            "aligned, K·ε/2 apart: wholly in the band: {got:?}"
        );
        let pairs = BracketBudget::Pairs {
            max_bracket_pairs: 1,
        };
        let depth = BracketBudget::Depth { max_cell_depth: 0 };
        for (budgets, spent) in [
            (budgets(DEFAULT_MAX_CELL_DEPTH, 1), pairs),
            (budgets(0, DEFAULT_MAX_BRACKET_PAIRS), depth),
        ] {
            let got = bracket_at(half, 0.3, budgets);
            assert!(
                matches!(got, Least::Undecided(stop, (lo, hi))
                    if stop == spent && zero < lo && lo <= k && k < hi),
                "offset, K·ε/2 apart: undecided at {spent:?}: {got:?}"
            );
        }
        let got = bracket(half, 0.3, DEFAULT_MAX_BRACKET_PAIRS);
        assert!(
            matches!(
                got,
                Least::AtBand { separation: (lo, hi), wholly: false }
                    if zero < lo && lo <= k && k < hi
            ),
            "offset, K·ε/2 apart: in the band at its edge when it stalls: {got:?}"
        );
        for shift in [0.0, 0.3] {
            let got = bracket(2.0 * k, shift, DEFAULT_MAX_BRACKET_PAIRS);
            assert_eq!(got, Least::Parted, "2K·ε apart, shift {shift}");
        }
    }

    /// **A pair on the `f64` grid is what a stopped bracket says, ahead of
    /// a budget**: a bracket straddling the band's edge from inside it,
    /// stopped by its pairs or stalled over a pair the depth budget stopped,
    /// is undecided at that budget, and at the band where a pair on the grid
    /// holds it there ([`Against::gridded`]). No body is known whose bracket
    /// meets the grid inside its budgets, so the rows are the reading's own.
    /// Red where a budget is asked first.
    #[test]
    fn a_pair_on_the_grid_is_said_before_a_spent_budget() {
        let (lo, hi) = (0.5 * band().escalate(), 0.05);
        let bracket = (lo, hi);
        let (max_bracket_pairs, max_cell_depth) = (4096, 40);
        let read = |gridded, spent: bool, deep| {
            let mut against = Against {
                keys: (0, 1),
                predicate: ClearanceBound::StrictlyPositive.predicate(),
                c: ClearanceBound::StrictlyPositive.lower().unwrap(),
                band: band(),
                lower: f64::NEG_INFINITY,
                halved: f64::INFINITY,
                descent: None,
                spent: spent.then_some(BracketBudget::Pairs { max_bracket_pairs }),
                gridded,
                deep,
                verdict: None,
            };
            // The same bracket level after level: it stalls.
            (0..64)
                .find_map(|_| against.after_level(lo, Some(hi), false))
                .expect("a bracket that does not narrow stops")
        };
        let pairs = BracketBudget::Pairs { max_bracket_pairs };
        let depth = BracketBudget::Depth { max_cell_depth };
        let deep = Some((lo, max_cell_depth));
        assert_eq!(read(false, true, None), Least::Undecided(pairs, bracket));
        assert_eq!(read(false, false, deep), Least::Undecided(depth, bracket));
        let at_band = Least::AtBand {
            separation: bracket,
            wholly: false,
        };
        assert_eq!(read(false, false, None), at_band);
        // One stopped past the bracket's lower end does not hold it.
        let past = Some((2.0 * lo, max_cell_depth));
        assert_eq!(read(false, false, past), at_band);
        for (spent, deep) in [(true, None), (false, deep), (true, deep)] {
            assert_eq!(
                read(true, spent, deep),
                at_band,
                "on the grid, pairs spent {spent}, at depth {deep:?}"
            );
        }
    }

    /// **The least pair at the depth budget holds the bracket.** A brick's
    /// far face and one leaning off it, from `0.4·K·ε` at one end to
    /// `0.8·K·ε` at the other, set `0.3` along, each cell halved once: the
    /// pairs the depth budget stops have lower bounds of their own, and the
    /// bracket's lower end is the least of them. Red where another of them is
    /// asked whether it holds the lower end.
    #[test]
    fn the_least_pair_at_the_depth_budget_holds_the_bracket() {
        let k = band().escalate();
        let (a, [_, _, far]) = brick(0.0, 0.0);
        let b = prism_z::<f64>(
            &[
                (1.0 + 0.4 * k, 0.3),
                (2.0, 0.3),
                (2.0, 1.3),
                (1.0 + 0.8 * k, 1.3),
            ],
            0.0,
            1.0,
            Tol::witness(),
        );
        let (wa, wb) = (
            window_of_face(&a, far),
            window_of_face(&b.body, b.side_faces[3]),
        );
        let once = budgets(1, DEFAULT_MAX_BRACKET_PAIRS);
        let got = read(&wa.of[0], &wb.of[0], once);
        let depth = BracketBudget::Depth { max_cell_depth: 1 };
        assert!(
            matches!(got, Least::Undecided(stop, _) if stop == depth),
            "{got:?}"
        );
    }

    /// **A face against itself is never apart.** The bracket's lower end
    /// is zero and its centre stations coincide, so it reads within ε of
    /// zero: a coincidence, the walk's to witness ([`Least::Open`]). Red
    /// where a bracket within ε of zero parts the pair.
    #[test]
    fn a_face_against_itself_is_open() {
        let (a, [_, _, far]) = brick(0.0, 0.0);
        let w = window_of_face(&a, far);
        let got = least_distance(
            (0, &w.of[0]),
            (0, &w.of[0]),
            &mut RegionMemo::at(band()),
            (ClearanceBound::StrictlyPositive, band()),
            budgets(DEFAULT_MAX_CELL_DEPTH, DEFAULT_MAX_BRACKET_PAIRS),
        );
        assert_eq!(got, Least::Open);
    }

    /// **Faces that touch or cross are left to the walk when their
    /// bracket stalls.** A unit brick's far face against the near face of
    /// a brick stood against it set `0.3` along `y` (touching over part
    /// of it), and against the `y = y0` face of a brick over
    /// `x ∈ [0.5, 1.5]`, which crosses it along a segment, at two `y0`.
    /// Each bracket's lower end is zero and its centre stations are apart,
    /// so it straddles the band's edge until it stalls, and a stall with
    /// its lower end out of the band reads [`Least::Open`]. Red where such
    /// a stall is read as in the band: a band refusal where the walk would
    /// find a crossing.
    #[test]
    fn faces_that_touch_or_cross_are_open_when_their_bracket_stalls() {
        let got = bracket(0.0, 0.3, DEFAULT_MAX_BRACKET_PAIRS);
        assert_eq!(got, Least::Open, "touching, set 0.3 along y");
        let (a, [_, _, far]) = brick(0.0, 0.0);
        let wa = window_of_face(&a, far);
        for y0 in [0.5, 0.8] {
            let (b, [side, _, _]) = brick(0.5, y0);
            let wb = window_of_face(&b, side);
            let got = read(
                &wa.of[0],
                &wb.of[0],
                budgets(DEFAULT_MAX_CELL_DEPTH, DEFAULT_MAX_BRACKET_PAIRS),
            );
            assert_eq!(got, Least::Open, "crossing at y = {y0}");
        }
    }

    /// **The bracket decides nothing on coaxial cylinder walls**, at a
    /// gap in the band or far past it. Each wall's window is its whole
    /// turn, so the first levels' lower end is zero and stays there while
    /// the bracket stalls: both read [`Least::Open`], the commonest
    /// `Open`, and the pair is the bound question's walk's. Red where a
    /// stall with the lower end out of the band is read as in the band,
    /// or where walls in the band are parted.
    #[test]
    fn coaxial_walls_are_left_to_the_walk_at_any_gap() {
        let b = band();
        for gap in [0.5 * (b.zero() + b.escalate()), 30.0 * b.escalate()] {
            let mut body = Body::<f64>::new();
            let mut wall =
                |frame| cyl_wall_sheet(&mut body, frame, (0.2, 1.4), (0.0, 1.0), Tol::witness());
            let (fa, fb) = (
                wall(CylFrame::canonical(1.0)),
                wall(CylFrame::canonical(1.0 + gap)),
            );
            let window = |f| {
                window_of(
                    &body,
                    f,
                    Which::First,
                    None,
                    &crate::clearance::PointTies::of(&body),
                )
                .expect("a wall has a window")
            };
            let (wa, wb): (Window<'_, f64>, Window<'_, f64>) = (window(fa), window(fb));
            let got = read(
                &wa,
                &wb,
                budgets(DEFAULT_MAX_CELL_DEPTH, DEFAULT_MAX_BRACKET_PAIRS),
            );
            assert_eq!(got, Least::Open, "walls {gap:e} apart");
        }
    }

    /// **A cell pair's lower end is its supports' gap at its low end.**
    /// Coaxial walls of radius 1 and 1.1, halved down a chain of first
    /// children: at every level where the gap is above the boxes'
    /// separation and its two ends differ (they differ by rounding on
    /// every pair, [`super::support_gap`]), the lower end is the gap's
    /// low end to the bit. Red where it is read off the gap's high end.
    #[test]
    fn a_cell_pairs_lower_end_is_its_supports_gap_at_its_low_end() {
        let mut body = Body::<f64>::new();
        let mut wall =
            |frame| cyl_wall_sheet(&mut body, frame, (0.2, 1.4), (0.0, 1.0), Tol::witness());
        let (fa, fb) = (
            wall(CylFrame::canonical(1.0)),
            wall(CylFrame::canonical(1.1)),
        );
        let window = |f| {
            window_of(
                &body,
                f,
                Which::First,
                None,
                &crate::clearance::PointTies::of(&body),
            )
            .expect("a wall has a window")
        };
        let (x, y): (Window<'_, f64>, Window<'_, f64>) = (window(fa), window(fb));
        let mut pair = CellPair {
            a: Cell::of(&x),
            b: Cell::of(&y),
            depth: 0,
            fresh: false,
        };
        let mut binding = 0;
        for level in 0..24 {
            let boxed = separation(&pair.a.enc, &pair.b.enc);
            let (ha, hb) = (Hull::of(&x.surface, pair.a), Hull::of(&y.surface, pair.b));
            let gap = support_separation((&x.surface, pair.a, &ha), (&y.surface, pair.b, &hb))
                .map(|(_, gap)| gap);
            let got = lower_end((&x.surface, pair.a), (&y.surface, pair.b), boxed);
            if let Some(gap) = gap
                && gap.lo() > boxed.lo()
                && gap.lo() < gap.hi()
            {
                binding += 1;
                assert_eq!(got.to_bits(), gap.lo().to_bits(), "level {level}: {gap:?}");
            }
            pair = split(pair, &x, &y, DepthLimit::at(DEFAULT_MAX_CELL_DEPTH))
                .expect("the chain stays above the depth budget")
                .0;
        }
        assert!(binding > 0, "no level's lower end was its supports' gap");
    }

    /// A placement of a face inside a cone: `(s, φ, d, len, along, (z0,
    /// z1))` ([`cone_and_face`]).
    type Trial = (f64, f64, f64, f64, f64, (f64, f64));

    /// The cone of half-angle `π/4` up to height `s`, and the near face of
    /// a thin brick inside it, from the trial `(s, φ, d, len, along,
    /// (z0, z1))`: the face spans `len` along `t = (cos φ, sin φ)` from
    /// `along`, `d` from the cone's axis along `−n`, `n = (−sin φ, cos φ)`,
    /// over `z ∈ [z0, z1]`.
    fn cone_and_face(
        (s, phi, d, len, along, (z0, z1)): Trial,
    ) -> ((Body<f64>, FaceKey), (Body<f64>, FaceKey)) {
        // The trials were found at the default ε; scaled with it, each
        // stands the same share of the band from the cone.
        let scale = Tol::witness().eps() / 1e-9;
        let (s, d, len, along, z0, z1) = (
            s * scale,
            d * scale,
            len * scale,
            along * scale,
            z0 * scale,
            z1 * scale,
        );
        let cone = cone_cap(core::f64::consts::FRAC_PI_4, s, Tol::witness());
        let (t, n) = ((phi.cos(), phi.sin()), (-phi.sin(), phi.cos()));
        let p0 = (-d * n.0 + along * t.0, -d * n.1 + along * t.1);
        let p1 = (p0.0 + len * t.0, p0.1 + len * t.1);
        let w = 0.5 * s;
        let prism = prism_z::<f64>(
            &[
                p1,
                p0,
                (p0.0 - w * n.0, p0.1 - w * n.1),
                (p1.0 - w * n.0, p1.1 - w * n.1),
            ],
            z0,
            z1,
            Tol::witness(),
        );
        (cone, (prism.body, prism.side_faces[0]))
    }

    /// Two placements of [`cone_and_face`] whose least distance is in the
    /// band: about `0.54·K·ε` and `0.82·K·ε` (sampled, an upper bound), at
    /// the default ε, and scaled with ε.
    const IN_THE_CONE: [Trial; 2] = [
        (
            2.7554852800285763e-7,
            1.3975107561531166,
            7.552430114183981e-8,
            1.2103425557726685e-7,
            -2.235795998518766e-8,
            (1.3185981049414406e-7, 3.2114197269803295e-7),
        ),
        (
            1.8160154240288191e-6,
            1.44177963139107,
            5.907977804583563e-7,
            7.687339315733072e-7,
            -1.4348405954971215e-7,
            (8.717497855175027e-7, 2.0228045629618895e-6),
        ),
    ];

    /// **A pair the depth budget refused stays in the bracket's lower
    /// end.** A cone's cells differ in size across it, so at a depth budget
    /// of 7 one level holds pairs at the budget beside pairs still halved.
    /// For each of [`IN_THE_CONE`]'s placements, a face a distance in the
    /// band inside the cone, the bracket is not parted: read directly, and
    /// through the injectivity question's own `pair`, which refuses or
    /// splits it and does not discharge it. Red where a level's lower end
    /// forgets a pair the budget refused, which parts these.
    #[test]
    fn a_pair_at_the_depth_budget_stays_in_the_lower_end() {
        let mut parted = Vec::new();
        for trial in IN_THE_CONE {
            let ((cone, fc), (brick, fb)) = cone_and_face(trial);
            let (wc, wb) = (window_of_face(&cone, fc), window_of_face(&brick, fb));
            let (x, y) = (&wc.of[0], &wb.of[0]);
            let got = read(x, y, budgets(7, DEFAULT_MAX_BRACKET_PAIRS));
            if got == Least::Parted {
                parted.push(format!("{trial:?}: read directly: {got:?}"));
            }
            let (refusal, r, next) = root_pair(x, y, 7);
            if r.discharged != 0 || (refusal.is_none() && next == 0) {
                parted.push(format!("{trial:?}: through `pair`: {refusal:?} {r:?}"));
            }
        }
        assert!(parted.is_empty(), "parted in the band: {parted:#?}");
    }

    /// **A bracket idle as its pairs run out is the pairs'.** One idle level
    /// with splits still to spend, then one whose pair at the lower end was
    /// refused its split for the pair budget: the budget holds the bracket,
    /// as the depth budget does where it refuses that pair. Red where the
    /// second idle level is told as a stall no budget holds.
    #[test]
    fn a_bracket_idle_as_its_pairs_run_out_names_the_pairs() {
        let (lo, hi) = (0.5 * band().escalate(), 0.05);
        let mut against = Against {
            keys: (0, 1),
            predicate: ClearanceBound::StrictlyPositive.predicate(),
            c: ClearanceBound::StrictlyPositive.lower().unwrap(),
            band: band(),
            lower: f64::NEG_INFINITY,
            halved: f64::INFINITY,
            descent: None,
            spent: None,
            gridded: false,
            deep: None,
            verdict: None,
        };
        assert_eq!(against.after_level(lo, Some(hi), false), None);
        assert_eq!(against.after_level(lo, Some(hi), false), None, "one idle");
        let pairs = BracketBudget::Pairs {
            max_bracket_pairs: 4096,
        };
        against.spent = Some(pairs);
        assert_eq!(
            against.after_level(lo, Some(hi), false),
            Some(Least::Undecided(pairs, (lo, hi)))
        );
    }

    /// **Two faces that share nothing and touch are split on, never
    /// discharged, when no witness is found at their root.** A unit
    /// brick's far face and the near face of a brick stood against it,
    /// through the injectivity question's own `pair`, with a verifier
    /// that confirms nothing: the bracket reads within ε of zero
    /// ([`Least::Open`]), so the pair is split for the walk to witness.
    /// Red where an open bracket, or one within ε of zero, discharges
    /// the pair.
    #[test]
    fn touching_faces_with_no_witness_at_their_root_are_split() {
        let (a, [_, _, far]) = brick(0.0, 0.0);
        let (b, [_, near, _]) = brick(1.0, 0.0);
        let (wa, wb) = (window_of_face(&a, far), window_of_face(&b, near));
        let (refusal, r, next) = root_pair(&wa.of[0], &wb.of[0], DEFAULT_MAX_CELL_DEPTH);
        assert!(refusal.is_none(), "{refusal:?}");
        assert_eq!(r.discharged, 0, "{r:?}");
        assert!(next > 0, "the pair is split: {r:?}");
    }
}

/// **The stop at two sites no built body reaches**, driven at the
/// engine: a face its kind does not make injective, and a witness the
/// verifier declines.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod first_finding_rows {
    use std::collections::BTreeMap;
    use std::ops::ControlFlow;

    use super::{
        AtRefusal, Bound, BoundVerdict, Bucket, Budgets, Candidate, Cell, CellPair, CellReceipt,
        ClearanceBound, DischargeWidths, EngineRefusal, LocalMemo, Offer, Open, Question, Reading,
        Readings, RegionMemo, Shared, Side, Sweep, Task, Walk, Which, WindowFaces, Windows,
    };
    use crate::Body;
    use geom::Surface;
    use geom_core::{Band, Interval, Point3, Tol};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn brick() -> Body<Interval> {
        crate::test_support_fixtures::brick::<Interval>(
            (0.0, 1.0),
            (0.0, 1.0),
            (0.0, 1.0),
            Tol::witness(),
        )
    }

    fn windows(body: &Body<Interval>) -> Windows<'_, Interval> {
        Side {
            body,
            faces: body.faces().map(|(k, _)| k).collect(),
        }
        .windows(Which::First)
        .unwrap()
    }

    fn strict() -> Sweep {
        Sweep {
            bound: ClearanceBound::StrictlyPositive,
            band: band(),
            budgets: Budgets {
                max_cell_depth: super::DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 65_536,
                max_decisions: crate::clearance::DEFAULT_MAX_DECISIONS,
            },
        }
    }

    /// **A face its kind does not make injective ends the ask where it
    /// is met.** A brick's second window is given an approximating
    /// surface, a free-form kind the walk does not reach the monotone arm
    /// for. The first face is discharged by its kind, the
    /// second refuses, and every other candidate is abandoned unread. Red
    /// where the site keeps its refusal and reads on: nothing is
    /// abandoned.
    #[test]
    fn a_face_refused_by_its_kind_ends_the_ask_before_the_walk() {
        let body = brick();
        let mut w = windows(&body);
        w.of[1].surface =
            Surface::Approx(std::sync::Arc::new(crate::fixtures::bowed_offset_approx::<
                Interval,
            >()));
        let face = w.of[1].face;
        let report = strict().run(&w, &w, true, |_| Err::<(), _>("unasked".to_owned()));
        assert!(
            matches!(
                &report.verdict,
                BoundVerdict::Refused(EngineRefusal::Unsupported { face: f, .. }) if *f == face
            ),
            "{:?}",
            report.verdict
        );
        let r = report.receipt;
        assert!(r.holds(), "{r:?}");
        assert_eq!(
            (r.discharged, r.by_kind, r.refused, r.splits),
            (1, 1, 1, 0),
            "one face by its kind, then the refusal: {r:?}"
        );
        assert_eq!(r.abandoned, r.candidates - 2, "the rest unread: {r:?}");
    }

    /// **A witness the verifier declines is a refusal on its two faces,
    /// and ends the question that ends at one.** A pair the interval pass
    /// classed violating, offered to a verifier that declines: under
    /// [`AtRefusal::End`] the sweep ends with the pair counted refused;
    /// under [`AtRefusal::ReadOn`] it goes on, the pair counted as the
    /// interval pass classed it. Red where the site reads on under `End`,
    /// or lands the pair it ends on among the violated.
    #[test]
    fn a_declined_witness_names_its_faces_and_ends_the_question_that_ends_at_a_refusal() {
        let body = brick();
        let w = windows(&body);
        let (x, y) = (&w.of[0], &w.of[1]);
        let sweep = strict();
        for (at_refusal, flow) in [
            (AtRefusal::End, ControlFlow::Break(Bucket::Refused)),
            (AtRefusal::ReadOn, ControlFlow::Continue(Bucket::Violated)),
        ] {
            let mut q = Bound {
                sweep: &sweep,
                at_stall: crate::clearance::AtStall::Refuses,
                injective: true,
                shared: &[],
                at_refusal,
                faces: WindowFaces::of(&w.of, &w.of),
                region: RegionMemo::at(band()),
                one_list: false,
                locals: LocalMemo::default(),
                across: BTreeMap::new(),
                cornered: 0,
                widths: DischargeWidths::empty(),
                lower_refusal: None,
                at_depth: super::AtDepth::default(),
                upper_refusal: None,
                violation: None,
                side_change: None,
                within: None,
                box_dependent: core::cell::Cell::new(None),
                verify: |_: Candidate<'_, '_, Interval>| Err::<(), _>("declined".to_owned()),
            };
            let offer = Offer {
                x,
                ca: Cell::of(x),
                ia: 0,
                y,
                cb: Cell::of(y),
                ib: 1,
                meeting: None,
            };
            let readings = Readings {
                below: Some(Reading::Answers),
                above: None,
            };
            assert_eq!(q.settle(&readings, &offer, None), flow, "{at_refusal:?}");
            assert_eq!(
                q.lower_refusal,
                Some(EngineRefusal::WitnessUnverified {
                    what: "declined".to_owned(),
                    a: x.face,
                    b: y.face,
                }),
                "{at_refusal:?}"
            );
        }
    }

    /// **A pair the walk ends on for a declined witness is counted
    /// refused, once.** Two faces of a brick that share nothing, their
    /// cells' enclosures set to one point, so the interval pass classes
    /// the pair at zero and offers it; the verifier declines. Through the
    /// question's own `pair`: the walk breaks, and the receipt reads one
    /// refused and none violated. Red where the pair is counted among
    /// the violated.
    #[test]
    fn a_pair_ended_on_for_a_declined_witness_is_counted_refused() {
        let body = brick();
        let w = windows(&body);
        let (i, j) = (0..w.of.len())
            .flat_map(|i| (i + 1..w.of.len()).map(move |j| (i, j)))
            .find(|&(i, j)| Shared::of(&w.of[i].boundary, &w.of[j].boundary, false).is_empty())
            .expect("a brick has opposite faces");
        let (x, y) = (&w.of[i], &w.of[j]);
        let at = Interval::from_bounds(0.5, 0.5);
        let point = |mut c: Cell| {
            c.enc = Point3::new(at, at, at);
            c
        };
        let sweep = strict();
        let shared = [Shared::default()];
        let mut q = Bound {
            sweep: &sweep,
            at_stall: crate::clearance::AtStall::Refuses,
            injective: true,
            shared: &shared,
            at_refusal: AtRefusal::End,
            faces: WindowFaces::of(&w.of, &w.of),
            region: RegionMemo::at(band()),
            one_list: false,
            locals: LocalMemo::default(),
            across: BTreeMap::new(),
            cornered: 0,
            widths: DischargeWidths::empty(),
            lower_refusal: None,
            at_depth: super::AtDepth::default(),
            upper_refusal: None,
            violation: None,
            side_change: None,
            within: None,
            box_dependent: core::cell::Cell::new(None),
            verify: |_: Candidate<'_, '_, Interval>| Err::<(), _>("declined".to_owned()),
        };
        let mut walk = Walk {
            budgets: sweep.budgets,
            receipt: CellReceipt {
                candidates: 1,
                ..CellReceipt::default()
            },
            left: 0,
            next: Vec::new(),
            decisions_at_start: 0,
            fine: None,
            over_pairs: false,
        };
        let task = Task {
            k: 0,
            i,
            j,
            pair: CellPair {
                a: point(Cell::of(x)),
                b: point(Cell::of(y)),
                depth: 0,
                fresh: true,
            },
            open: Open {
                below: true,
                above: false,
            },
        };
        assert!(q.pair(&mut walk, task, x, y).is_break(), "the walk ends");
        assert!(
            matches!(
                q.lower_refusal,
                Some(EngineRefusal::WitnessUnverified { a, b, .. }) if a == x.face && b == y.face
            ),
            "{:?}",
            q.lower_refusal
        );
        let r = walk.receipt;
        assert_eq!((r.refused, r.violated), (1, 0), "{r:?}");
        assert!(r.holds(), "{r:?}");
    }
}

/// **A plane face's part is read piece by piece** ([`Hull::support`]'s
/// `Part` arm).
#[cfg(test)]
mod part_support_rows {
    use std::rc::Rc;

    use super::Hull;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Point3, Real, Vec3};

    /// A quadrilateral spanning `x ∈ [lo, hi]` on the `x` axis, its
    /// first corner's `x` moved by `shift`.
    fn quad(lo: f64, hi: f64, shift: Interval) -> [Point3<Interval>; 4] {
        let at = |x: f64| Interval::from_bounds(x, x);
        let zero = at(0.0);
        [
            Point3::new(at(lo) + shift, zero, zero),
            Point3::new(at(hi), zero, zero),
            Point3::new(at(lo), at(1.0), zero),
            Point3::new(at(hi), at(1.0), zero),
        ]
    }

    /// Along `+x`: a piece read as two overlapping quadrilaterals is
    /// their meet, and the part is the hull over its pieces, `[1, 6]`.
    /// Where a piece's quadrilaterals are disjoint, or one's reading does
    /// not certify (a corner carrying a square root clamped at zero,
    /// decoration `Trv`), no meet is read and the part is the hull of
    /// every corner, `[0, 6]`. Red if the meet is never read (`[0, 6]`
    /// throughout), or is read across pieces as well as within one.
    #[test]
    fn a_parts_support_is_its_pieces_meets_hulled_or_every_corner() {
        let x = Vec3::new(
            Interval::from_bounds(1.0, 1.0),
            Interval::from_bounds(0.0, 0.0),
            Interval::from_bounds(0.0, 0.0),
        );
        let none = Interval::from_bounds(0.0, 0.0);
        let violated = Interval::from_bounds(-1.0, 4.0).sqrt().powi(0) - Interval::from_f64(1.0);
        assert!(
            !violated.is_certified(),
            "the violated shift does not certify"
        );
        let far = vec![quad(5.0, 6.0, none)];
        let read = |first: Vec<[Point3<Interval>; 4]>| {
            let s = Hull::Part(Rc::new(vec![first, far.clone()])).support(x);
            (s.lo(), s.hi())
        };
        assert_eq!(
            read(vec![quad(0.0, 2.0, none), quad(1.0, 3.0, none)]),
            (1.0, 6.0),
            "a piece is its quadrilaterals' meet, the part the hull over its pieces"
        );
        assert_eq!(
            read(vec![quad(0.0, 1.0, none), quad(2.0, 3.0, none)]),
            (0.0, 6.0),
            "disjoint quadrilaterals read every corner"
        );
        assert_eq!(
            read(vec![quad(0.0, 2.0, none), quad(1.0, 3.0, violated)]),
            (0.0, 6.0),
            "an uncertified quadrilateral reads every corner"
        );
    }
}

/// **The lens's pencil, one cell pair about its node** (`injective`'s
/// `pencil`): a lens's two faces through the node `(r, 0, 0)`, each
/// face's cell the square of side `2·10⁻³·r` about the node in its chart,
/// asked of the departure at `band`. The lens: the top piece of two equal rods'
/// difference, axes meeting at `θ`, by hand, `B`'s radius moved by `δ`
/// (`node_lens::node_lens`).
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod lens_pencil_rows {
    use super::{Cell, Side, Which, ball_of, piece_of};
    use crate::clearance::{CertificateArm, EngineRefusal, SharedCell};
    use crate::injective::{self, FacePoses, Local, Near, Outcome, Piece, Shared};
    use crate::node_lens::node_lens;
    use geom::Surface;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Band, Point3, Sign, Tol};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn eps() -> f64 {
        Tol::witness().eps()
    }

    /// `read` asked of the lens pair through the node `(r, 0, 0)` of
    /// `done`, the wall about `z` first.
    fn on_node<R>(
        done: &crate::AtRestBody<f64>,
        r: f64,
        band: Band,
        read: impl FnOnce(&Piece<'_>, &Piece<'_>, &Near, (&FacePoses, &FacePoses)) -> R,
    ) -> R {
        let h = 1e-3;
        let node = Point3::new(r, 0.0, 0.0);
        on_node_in(
            done,
            r,
            node,
            band,
            [[-h, h], [-h, h]],
            [[-h, h], [-h, h]],
            read,
        )
    }

    /// [`on_node`] on cells reaching `a` and `b` of `r` off the node's
    /// chart point, `[[u below, u above], [v below, v above]]` on the
    /// wall about `z` and on the other face, clamped to each window.
    #[allow(clippy::too_many_arguments)]
    fn on_node_in<R>(
        done: &crate::AtRestBody<f64>,
        r: f64,
        node: Point3<f64>,
        band: Band,
        a: [[f64; 2]; 2],
        b: [[f64; 2]; 2],
        read: impl FnOnce(&Piece<'_>, &Piece<'_>, &Near, (&FacePoses, &FacePoses)) -> R,
    ) -> R {
        let of = done.geometric();
        let body = of.body();
        let faces = body.faces().map(|(k, _)| k).collect();
        let windows = Side::windows_of(&of, faces, Which::First).unwrap();
        let gap = |w: &super::Window<'_, f64>, u: f64, v: f64| {
            let p = w.surface.point_eval(u, v);
            let m = |c: geom_core::interval::Interval| geom::mid_param(c.lo(), c.hi());
            (m(p.x) - node.x)
                .hypot(m(p.y) - node.y)
                .hypot(m(p.z) - node.z)
        };
        // Each cylinder window's chart point nearest the node: a grid,
        // narrowed about its best point.
        let mut through = Vec::new();
        for (i, w) in windows.of.iter().enumerate() {
            if !matches!(w.surface, Surface::Cylinder { .. }) {
                continue;
            }
            let (mut u, mut v) = (w.u, w.v);
            let mut best = (f64::INFINITY, 0.0, 0.0);
            for _ in 0..9 {
                for a in 0..=64 {
                    for b in 0..=64 {
                        let (pu, pv) = (
                            u.0 + (u.1 - u.0) * f64::from(a) / 64.0,
                            v.0 + (v.1 - v.0) * f64::from(b) / 64.0,
                        );
                        let d = gap(w, pu, pv);
                        if d < best.0 {
                            best = (d, pu, pv);
                        }
                    }
                }
                let (du, dv) = ((u.1 - u.0) / 16.0, (v.1 - v.0) / 16.0);
                u = ((best.1 - du).max(w.u.0), (best.1 + du).min(w.u.1));
                v = ((best.2 - dv).max(w.v.0), (best.2 + dv).min(w.v.1));
            }
            if best.0 < 1e-6 * r {
                through.push((i, best.1, best.2));
            }
        }
        // The two of them that share the node's vertex.
        let pair = through
            .iter()
            .flat_map(|&a| through.iter().map(move |&b| (a, b)))
            .find(|&((i, ..), (j, ..))| {
                i < j
                    && !Shared::of(&windows.of[i].boundary, &windows.of[j].boundary, false)
                        .is_empty()
            });
        let Some(((i, ui, vi), (j, uj, vj))) = pair else {
            panic!("two walls through the node sharing it: {through:?}");
        };
        let cell = |w: &super::Window<'_, f64>, u: f64, v: f64, d: [[f64; 2]; 2]| {
            let clamp = |(lo, hi): (f64, f64), (a, b): (f64, f64)| (lo.max(a), hi.min(b));
            Cell::on(
                w,
                clamp((u + d[0][0] * r, u + d[0][1] * r), w.u),
                clamp((v + d[1][0] * r, v + d[1][1] * r), w.v),
            )
        };
        let (wa, wb) = (&windows.of[i], &windows.of[j]);
        let (ca, cb) = (cell(wa, ui, vi, a), cell(wb, uj, vj, b));
        let la = Local::of(&wa.boundary, ball_of(&wa.surface, ca), band);
        let lb = Local::of(&wb.boundary, ball_of(&wb.surface, cb), band);
        let near = Near::of(&Shared::of(&wa.boundary, &wb.boundary, false), &la, &lb);
        read(
            &piece_of(wa, ca, &la),
            &piece_of(wb, cb, &lb),
            &near,
            (&wa.poses, &wb.poses),
        )
    }

    fn ask(done: &crate::AtRestBody<f64>, r: f64, band: Band) -> Outcome {
        on_node(done, r, band, |x, y, near, poses| {
            injective::certify_pair_in(x, y, near, band, poses)
        })
    }

    /// The lens at `θ = 0.5`, radius 1, re-posed by `verbs_germarms2`'s
    /// rigid motion, and where its node `(1, 0, 0)` went.
    fn re_posed_lens() -> (crate::AtRestBody<f64>, Point3<f64>) {
        let turn = geom_core::Affine3::rotation_about_axis(
            Point3::new(0.0, 0.0, 0.0),
            geom_core::Vec3::new(1.0, 2.0, 3.0).normalize(),
            0.7,
        );
        let place = geom_core::Affine3::from_parts(
            turn.linear,
            turn.translation + geom_core::Vec3::new(0.3, -0.45, 0.6),
        );
        let motion = geom_core::test_support::rigid(&place, Tol::witness());
        let done = crate::test_support::finished(
            "the lens, re-posed",
            crate::transform_rigid(&node_lens(1.0, 0.5, 0.0), &motion).unwrap(),
            Tol::witness(),
        );
        (done, place.transform_point(Point3::new(1.0, 0.0, 0.0)))
    }

    /// A chart cell, `u × v`.
    type Uv = ((f64, f64), (f64, f64));

    /// `read` asked of [`node_lens`] at radius 1 and right angles over
    /// the wall's cell `wall` and the lune's `lune` (absolute chart
    /// rectangles), each with its own [`Local`], the lune's boundary
    /// passed through `doctor` first.
    fn lens_cells<R>(
        wall: Uv,
        lune: Uv,
        doctor: impl FnOnce(&mut injective::Boundary),
        read: impl FnOnce(&Piece<'_>, &Piece<'_>, &Near, &Shared, (&FacePoses, &FacePoses)) -> R,
    ) -> R {
        let done = node_lens(1.0, core::f64::consts::FRAC_PI_2, 0.0);
        let of = done.geometric();
        let faces = of.body().faces().map(|(k, _)| k).collect();
        let mut windows = Side::windows_of(&of, faces, Which::First).unwrap();
        // The wall about `z` holds `(1, 0, ½)` at its chart's `(0, ½)`;
        // the lune about `y` is the other cylinder.
        let height = |w: &super::Window<'_, f64>| {
            let p = w.surface.point_eval(0.0, 0.5);
            geom::mid_param(p.z.lo(), p.z.hi())
        };
        let cylinders: Vec<usize> = (0..windows.of.len())
            .filter(|&i| matches!(windows.of[i].surface, Surface::Cylinder { .. }))
            .collect();
        let (Some(&i), Some(&j)) = (
            cylinders
                .iter()
                .find(|&&i| (height(&windows.of[i]) - 0.5).abs() < 1e-9),
            cylinders
                .iter()
                .find(|&&i| (height(&windows.of[i]) - 0.5).abs() >= 1e-9),
        ) else {
            panic!("the lens holds a wall and a lune");
        };
        doctor(&mut windows.of[j].boundary);
        let (wa, wb) = (&windows.of[i], &windows.of[j]);
        let (ca, cb) = (Cell::on(wa, wall.0, wall.1), Cell::on(wb, lune.0, lune.1));
        let la = Local::of(&wa.boundary, ball_of(&wa.surface, ca), band());
        let lb = Local::of(&wb.boundary, ball_of(&wb.surface, cb), band());
        let shared = Shared::of(&wa.boundary, &wb.boundary, false);
        let near = Near::of(&shared, &la, &lb);
        read(
            &piece_of(wa, ca, &la),
            &piece_of(wb, cb, &lb),
            &near,
            &shared,
            (&wa.poses, &wb.poses),
        )
    }

    /// The wall's cell beside the arc `y = z`, `3e-4` along it from the
    /// node and `3e-5` off it, `3e-6` wide, and the lune's cell beside it.
    const WALL_BESIDE: Uv = ((3e-4, 3.03e-4), (3.3e-4, 3.33e-4));
    const LUNE_BESIDE: Uv = (
        (
            core::f64::consts::FRAC_PI_2 - 3.3e-4,
            core::f64::consts::FRAC_PI_2 - 3.27e-4,
        ),
        (3e-4, 3.03e-4),
    );

    /// Whether the run is at the witness band, where the lens pair's gap
    /// (about `9e-9`) is inside the band's escalation zone; elsewhere the
    /// pair parts on its own cells, and the row says so and stands down.
    fn at_the_witness_band() -> bool {
        if band().escalate() == 1e-8 {
            return true;
        }
        test_utils::vacuity::stood_down(
            "the witness band only",
            "the pair's gap is about 9e-9: in the band at ε 1e-9, far past it at any smaller ε",
        );
        false
    }

    /// The routed pair asked both ways: on its own cells near every
    /// shared edge, as the walk asks it after the strip, and on the strip.
    fn routed_and_strip(
        x: &Piece<'_>,
        y: &Piece<'_>,
        near: &Near,
        shared: &Shared,
        poses: (&FacePoses, &FacePoses),
    ) -> (bool, Outcome, Option<Outcome>) {
        (
            near.is_empty(),
            injective::certify_pair_in(x, y, &shared.as_near(), band(), poses),
            injective::strip(x, y, shared, band(), poses),
        )
    }

    /// **A routed lens pair parting within the band beside the arc it
    /// shares certifies on the strip**: [`node_lens`]'s wall and lune at
    /// right angles, over cells `3e-4` along the arc `y = z` from the
    /// node and `3e-5` off it, which hold neither arc nor the node. The
    /// walls open at a sine of about `3e-4` there, so the faces are about
    /// `9e-9` apart, inside the band, and no reading by value in the cells
    /// parts them. Presented toward the arc, each grows to the part of it
    /// beside its cell and the pair certifies by the arc's rate.
    ///
    /// Asked on its own cells the pair certifies too, by the lune's bend past
    /// the arc (`injective`'s `bowed`). Along the lune at one height `y` its
    /// distance off the wall's cylinder is `√(1 − z² + y²) − 1`: zero at the
    /// arc `z = |y|`, falling from there as `z` grows, and concave beside the
    /// node, where the fall begins at zero. So the lune is inside the wall's
    /// cylinder all the way out from the arc.
    ///
    /// This is the witness shape of the seam
    /// test's refusals (`bisector_nodes`, the wall `6v3` against `7v3`).
    /// Red if the strip skips a curved shared edge, or presents a piece
    /// toward it without reading it as a wall.
    #[test]
    fn a_routed_lens_pair_parting_in_the_band_beside_its_arc_certifies_on_the_strip() {
        if !at_the_witness_band() {
            return;
        }
        let (routed_pair, alone, strip) =
            lens_cells(WALL_BESIDE, LUNE_BESIDE, |_| {}, routed_and_strip);
        assert!(routed_pair, "the cells hold no shared feature in common");
        assert!(
            matches!(alone, Outcome::Certified { .. }),
            "on its own cells the bend past the arc signs it: {alone:?}"
        );
        assert!(
            matches!(strip, Some(Outcome::Certified { .. })),
            "on the strip it certifies: {strip:?}"
        );
    }

    /// **The same across the wall's chart seam**: the mirror image of
    /// [`a_routed_lens_pair_parting_in_the_band_beside_its_arc_certifies_on_the_strip`]
    /// in `y`, beside the arc `y = −z`, where the wall's cell lies just
    /// under `u = 2π` and the arc's chart image runs from the node at
    /// `u = 0`. The run read is the arc's copy a turn up, the one nearest
    /// the cell on the chart's cover. Red if the run is read on one copy
    /// only.
    #[test]
    fn a_routed_lens_pair_beside_its_arc_across_the_walls_chart_seam_certifies_on_the_strip() {
        if !at_the_witness_band() {
            return;
        }
        let tau = core::f64::consts::TAU;
        let wall = ((tau - 3.03e-4, tau - 3e-4), (3.3e-4, 3.33e-4));
        let lune = (LUNE_BESIDE.0, (-3.03e-4, -3e-4));
        let (routed_pair, alone, strip) = lens_cells(wall, lune, |_| {}, routed_and_strip);
        assert!(routed_pair, "the cells hold no shared feature in common");
        assert!(
            matches!(alone, Outcome::Certified { .. }),
            "on its own cells the bend past the arc signs it: {alone:?}"
        );
        assert!(
            matches!(strip, Some(Outcome::Certified { .. })),
            "on the strip it certifies: {strip:?}"
        );
    }

    /// The lune carried across `y = −z`: its arc there is no wall of it
    /// (no carrier) and shared with nothing (a fresh key), so the two
    /// faces share the arc `y = z` alone.
    fn carried_across(b: &mut injective::Boundary) {
        let below: Vec<usize> = (0..b.edges.len())
            .filter(|&k| {
                b.edges[k].over().is_some_and(|(c, (t0, t1))| {
                    let m = c.eval(geom_core::interval::Interval::from_bounds(
                        geom::mid_param(t0.lo(), t1.hi()),
                        geom::mid_param(t0.lo(), t1.hi()),
                    ));
                    m.y.hi() < 0.0
                })
            })
            .collect();
        let &[k] = below.as_slice() else {
            panic!("the lune has one arc at y < 0: {below:?}");
        };
        b.edges[k].arc = None;
        b.edges[k].key = crate::EdgeKey::default();
    }

    /// **A lune carried across the arc it no longer shares is never
    /// certified on the strip**: [`carried_across`]'s lune, so the
    /// faces cross where the lune passes through the wall's arc on
    /// `y = −z`. Over cells straddling that arc `3e-4` from the node, the
    /// pair is routed and presented toward `y = z`, and the lune's region
    /// grown to it spans `y = −z`, where the wall's carrier changes sign
    /// over it. Neither the strip nor the pair's own cells certify it.
    /// The control: beside `y = z`, the same lune certifies on the strip
    /// as [`a_routed_lens_pair_parting_in_the_band_beside_its_arc_certifies_on_the_strip`]'s
    /// does. Red if the strip keeps a grown pair that is not certified,
    /// or certifies a region it did not sign whole.
    #[test]
    fn a_lune_carried_across_the_arc_it_no_longer_shares_never_certifies_on_the_strip() {
        let (_, _, beside) = lens_cells(WALL_BESIDE, LUNE_BESIDE, carried_across, routed_and_strip);
        assert!(
            matches!(beside, Some(Outcome::Certified { .. })),
            "the control certifies beside y = z: {beside:?}"
        );
        let tau = core::f64::consts::TAU;
        let h = 1.5e-6;
        let wall = ((tau - 3e-4 - h, tau - 3e-4 + h), (3e-4 - h, 3e-4 + h));
        let lune = (
            (
                core::f64::consts::FRAC_PI_2 - 3e-4 - h,
                core::f64::consts::FRAC_PI_2 - 3e-4 + h,
            ),
            (-3e-4 - h, -3e-4 + h),
        );
        let (routed_pair, alone, strip) = lens_cells(wall, lune, carried_across, routed_and_strip);
        assert!(routed_pair, "the cells hold no shared feature in common");
        assert!(
            strip.is_none(),
            "across y = −z the strip is none: {strip:?}"
        );
        assert!(
            !matches!(alone, Outcome::Certified { .. }),
            "across y = −z the pair's own cells do not certify: {alone:?}"
        );
    }

    /// **A plane's side undecided over a wide cell splits the lens, and is
    /// never refused at once**: the lens at `θ = 0.5`, radius 1, re-posed
    /// by a generic rigid motion (`verbs_germarms2`'s re-pose), its wall
    /// asked over the cell reaching `1.7` up both its chart axes from the
    /// node, and the other face over the cell reaching `1.7` down `u` and
    /// up `v`. Neither cell reaches boundary other than the node's arcs, and
    /// both reach far past the ball the pencil concedes. Over that wide a
    /// rectangle the rate of arc 0's plane across the arc straddles zero,
    /// so its side is undecided. A smaller cell holding the node decides
    /// it: over the cells reaching `1.5` the rate, sampled, runs about
    /// `[0.069, 0.97]`, and the side is read positive, as on the lens as
    /// built. So the wide pair splits `SecondOrder` at the node. Red if an
    /// undecided side is read as a presentation no smaller cell changes,
    /// or if the pencil answers it `Unread`: the pair is then refused at
    /// once. Red too if the re-posed lens's side over the cells reaching
    /// `1.5` is not read `Positive`: a rate read wider than the pose-free
    /// reading gives.
    #[test]
    fn a_plane_side_undecided_over_a_wide_cell_splits_the_lens() {
        let (done, node) = re_posed_lens();
        let ask = |s: f64| {
            on_node_in(
                &done,
                1.0,
                node,
                band(),
                [[0.0, s], [0.0, s]],
                [[-s, 0.0], [0.0, s]],
                |x, y, near, poses| {
                    (
                        injective::pencil_plane_read(x, y, near, 0, band(), poses.0),
                        injective::certify_pair_in(x, y, near, band(), poses),
                    )
                },
            )
        };
        let (side, got) = ask(1.7);
        assert_eq!(
            side,
            Some(Err(injective::Unsided::Undecided)),
            "over the wide cells, arc 0's side is undecided"
        );
        assert!(
            matches!(
                got,
                Outcome::Split {
                    arm: CertificateArm::SecondOrder,
                    shared: SharedCell::Vertex(_),
                    ..
                }
            ),
            "the wide pair splits SecondOrder at the node: {got:?}"
        );
        let (side, _) = ask(1.5);
        assert_eq!(
            side,
            Some(Ok(Sign::Positive)),
            "over the cells reaching 1.5, arc 0's side is read positive"
        );
    }

    fn certified(what: &str, o: &Outcome) {
        assert!(
            matches!(o, Outcome::Certified { .. }),
            "{what}: certified: {o:?}"
        );
    }

    /// Refused, or split, typed `SecondOrder` at the node: never
    /// certified. A cell pair whose one-arc presentation is `Local`
    /// while its cell reaches past the conceded ball splits.
    fn refuses_at_the_node(what: &str, o: &Outcome) {
        assert!(
            matches!(
                o,
                Outcome::Refuse(EngineRefusal::Uncertified {
                    shared: SharedCell::Vertex(_),
                    arm: CertificateArm::SecondOrder,
                    ..
                }) | Outcome::Split {
                    shared: SharedCell::Vertex(_),
                    arm: CertificateArm::SecondOrder,
                    ..
                }
            ),
            "{what}: refuses or splits SecondOrder at the node: {o:?}"
        );
    }

    /// **The pencil parts the lens at its node, on the side its planes
    /// read**: the exact lens at right angles, radius 1, at the run's
    /// band, certified, and the pencil's side the one its product reads
    /// on the face of the wall about `z` (`x² + z² − 1 = z² − y² > 0`
    /// over it, `B`'s carrier positive there) or of the lune
    /// (`y² − z² < 0`). Red if the pencil is withdrawn or either plane's
    /// side is misread, here or by the turn it then contradicts.
    #[test]
    fn the_pencil_parts_a_lens_at_its_node() {
        let done = node_lens(1.0, core::f64::consts::FRAC_PI_2, 0.0);
        certified("the lens at its node", &ask(&done, 1.0, band()));
        let (side, wall_first) = on_node(&done, 1.0, band(), |x, y, near, poses| {
            let about_z = |p: &Piece<'_>| match p.surface {
                Surface::Cylinder { frame, .. } => {
                    let a = frame.axis_unit().get();
                    a.z.lo() > 0.5 || a.z.hi() < -0.5
                }
                _ => false,
            };
            (
                injective::pencil_side(x, y, near, band(), poses),
                about_z(x),
            )
        });
        let want = if wall_first {
            Sign::Positive
        } else {
            Sign::Negative
        };
        assert_eq!(side, Some(want), "the side the product reads");
    }

    /// **Each plane is read over the face presented against its own arc,
    /// and decided**: against arc 0 the arc's own plane reads a side;
    /// read as arc 1's (its plane does not vanish on arc 0's curve) it
    /// reads none; and the plane through the node that holds the face's
    /// normal and the direction it leaves arc 0 in, which the face's corner
    /// lies on both sides of, reads none. Red if the arc-membership guard or the sign's decision is
    /// dropped.
    #[test]
    fn each_plane_is_read_on_its_own_arc_and_decided() {
        let done = node_lens(1.0, core::f64::consts::FRAC_PI_2, 0.0);
        let reads = on_node(&done, 1.0, band(), |x, y, near, poses| {
            let read = |which, across| {
                injective::pencil_plane_side(x, y, near, which, across, band(), poses.0)
            };
            [read((0, 0), false), read((0, 1), false), read((0, 0), true)]
        });
        assert!(reads[0].is_some(), "its own plane reads a side: {reads:?}");
        assert_eq!(reads[1], None, "another arc's plane reads none: {reads:?}");
        assert_eq!(
            reads[2], None,
            "a plane the face crosses reads none: {reads:?}"
        );
    }

    /// **The lens is read with no length of its faces, at any angle and
    /// radius**: the lens with `B`'s axis turned `θ` from `A`'s, radius
    /// `r`, certified at its node at the run's band, and the whole body
    /// embedded. The pencil's relative curvature, read from below along
    /// the bisector, is decided one sign; no depth is read at the node,
    /// the pencil's residual holding the crossing beside it within ε, and
    /// the curvature's lower bound sets only the ball that routes an
    /// unparted cell to refuse at once or to split. Red if the curvature
    /// is read so low that the ball swallows a cell a split would part
    /// (the body refuses).
    #[test]
    fn the_lens_is_read_with_no_length_at_any_angle_and_radius() {
        for (theta, r) in [(0.5_f64, 0.7_f64), (0.7, 1.3)] {
            let done = node_lens(r, theta, 0.0);
            let what = format!("θ = {theta}, r = {r}");
            certified(&what, &ask(&done, r, band()));
            let of = done.geometric();
            let faces = of.body().faces().map(|(k, _)| k).collect();
            let got = super::embedded(
                &of,
                faces,
                band(),
                super::Budgets {
                    max_cell_depth: super::DEFAULT_MAX_CELL_DEPTH,
                    max_cell_pairs: 65_536,
                    max_decisions: crate::clearance::DEFAULT_MAX_DECISIONS,
                },
            )
            .verdict;
            assert!(
                matches!(got, super::Embedding::Embedded),
                "{what}: the body embedded: {got:?}"
            );
        }
    }

    /// **A carrier moved within the band is read; moved past it, or into
    /// it, the lens refuses at the node**: the lens at radius `1.3`, `B`'s
    /// radius moved by `δ = ε/4`, which the at-rest gate admits. The
    /// residual, `r² − (r + δ)²` over the face, read over the radius, is
    /// about `2δ`. At the run's band, and at a band whose zero is `2.3δ`,
    /// it is within, and the pencil parts the lens: the carrier moved by ε
    /// the reading concedes. At a band whose escalation is `δ/10` it is
    /// decided past it, the node no tangency to that band, and at a band
    /// whose zero is `δ` and escalation `4δ` it is in the band; both refuse
    /// (or split) `SecondOrder` at the node, never certified. Red if the
    /// residual is not decided, or not read over the radius (`2.6δ`).
    #[test]
    fn a_lens_with_a_carrier_moved_is_read_within_the_band_and_refuses_past_it() {
        let (r, delta) = (1.3, eps() / 4.0);
        let done = node_lens(r, core::f64::consts::FRAC_PI_2, delta);
        certified("moved by ε/4, at the run's band", &ask(&done, r, band()));
        let wide = Band::new(2.3 * delta, 10.0 * delta).unwrap();
        certified("moved by ε/4, within 2.3δ", &ask(&done, r, wide));
        let past = Band::new(delta / 100.0, delta / 10.0).unwrap();
        refuses_at_the_node("moved past the band", &ask(&done, r, past));
        let straddle = Band::new(delta, 4.0 * delta).unwrap();
        refuses_at_the_node("moved into the band", &ask(&done, r, straddle));
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod loop_hull_rows {
    use super::boundary_of;
    use crate::live::BoundaryMember;
    use geom_core::{Interval, Tol};

    /// The seamless drum of radius 1 and height 2, and its wall.
    fn drum_and_wall() -> (crate::Body<Interval>, crate::FaceKey) {
        let drum =
            crate::test_support_fixtures::seamless_drum::<Interval>(1.0, 2.0, Tol::witness());
        let wall = drum
            .faces()
            .map(|(k, _)| k)
            .find(|&k| {
                matches!(
                    drum.proven_face(k).surface(),
                    Ok(geom::Surface::Cylinder { .. })
                )
            })
            .expect("the drum has a wall");
        (drum, wall)
    }

    /// **A seamless wall's outer loop winds**: the drum's wall is bounded
    /// by its two rims, each once round the axis, so its outer loop lifts,
    /// spans a turn of `u`, and does not close in the chart. Red if the
    /// boundary's word is not the lift's.
    #[test]
    fn the_seamless_drums_wall_has_an_outer_loop_that_winds() {
        let (drum, wall) = drum_and_wall();
        let (_, b, _) = boundary_of(&drum, wall, &crate::clearance::PointTies::of(&drum))
            .expect("the wall lifts");
        let [(lo, hi), _] = b.extent.expect("its outer loop lifts");
        assert!(crate::injective::whole_turn(lo, hi), "a turn: {lo}, {hi}");
        assert!(!b.closes, "it winds");
    }

    /// **The seamless drum's wall lies between both its rims**: its two
    /// loops are its rims, each a whole turn at one height, so its hull
    /// of every loop is `v` exactly `[0, 2]`; its outer loop alone says
    /// `v = 0` or `v = 2`. With one rim's rows dropped, that loop has no
    /// lift, and no hull of every loop is claimed. Red if the hull reads
    /// the outer loop only, or a loop with no lift is passed over.
    #[test]
    fn the_drums_wall_hull_is_both_rims_and_none_with_a_rim_unlifted() {
        let (mut drum, wall) = drum_and_wall();
        let loops = |drum: &crate::Body<Interval>| {
            boundary_of(drum, wall, &crate::clearance::PointTies::of(drum))
                .expect("the wall lifts")
                .1
                .loops
        };
        assert_eq!(loops(&drum), [None, Some((0.0, 2.0))], "both rims");
        let ring: Vec<_> = drum
            .face(wall)
            .unwrap()
            .boundary_by_loop()
            .filter(|(.., role)| !role.is_outer())
            .flat_map(|(_, members, _)| members)
            .filter_map(|m| match m {
                BoundaryMember::Edge { he, .. } => Some(he),
                _ => None,
            })
            .collect();
        assert!(!ring.is_empty(), "the wall has a ring");
        drum.drop_rows(ring);
        let (_, b, _) = boundary_of(&drum, wall, &crate::clearance::PointTies::of(&drum))
            .expect("the wall still lifts");
        assert!(b.extent.is_some(), "the outer loop still lifts");
        assert_eq!(b.loops, [None; 2], "a ring with no lift");
    }
}

/// **The turn rule's readings** ([`turn_of`], [`turned_axis`]): what a
/// touching cell is halved on by its turn alone.
#[cfg(test)]
mod turn_rows {
    use super::{Interval, Vec3, direction, turn_of, turned_axis};
    use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

    /// The unit direction at `a` radians round a circle, as a derivative.
    fn at(a: f64) -> Option<[f64; 3]> {
        let p = |x: f64| Interval::from_bounds(x, x);
        direction(Vec3::new(p(-a.sin()), p(a.cos()), p(0.0)))
    }

    /// A circle's arc turns its angle, read to rounding; a line, none.
    #[test]
    fn an_arc_turns_its_angle_and_a_line_none() {
        for (span, what) in [
            (FRAC_PI_4, "an eighth turn"),
            (FRAC_PI_2, "a quarter turn"),
            (PI, "a half turn"),
        ] {
            let t = turn_of([at(0.0), at(span / 2.0), at(span)]);
            assert!((t - span).abs() < 1e-12, "{what} reads {t}");
        }
        let line = turn_of([at(0.3), at(0.3), at(0.3)]);
        assert!(line.abs() < 1e-12, "a line turns nothing: {line}");
    }

    /// A direction that does not normalise (a collapsed side) turns the
    /// line nothing, and the metric rule's next reading takes it: the
    /// relative rule where the cell meets the singular set, metres
    /// elsewhere.
    #[test]
    fn a_collapsed_direction_turns_nothing() {
        let zero = Interval::from_bounds(0.0, 0.0);
        let none = direction(Vec3::new(zero, zero, zero));
        assert!(none.is_none(), "a zero derivative has no direction");
        assert_eq!(turn_of([at(0.0), none, at(PI)]), 0.0);
    }

    /// The axis that alone turns a quarter turn is halved, whichever it
    /// is; where both turn so or neither does, metres choose. A quarter
    /// turn as read, rounding and all, reaches the floor, and an eighth
    /// turn does not.
    #[test]
    fn the_axis_that_alone_turns_a_quarter_turn_is_halved() {
        let quarter = turn_of([at(0.0), at(FRAC_PI_4), at(FRAC_PI_2)]);
        let eighth = turn_of([at(0.0), at(FRAC_PI_4 / 2.0), at(FRAC_PI_4)]);
        assert_eq!(turned_axis(quarter, 0.0), Some(false), "u alone turns");
        assert_eq!(turned_axis(eighth, quarter), Some(true), "v alone turns");
        assert_eq!(turned_axis(quarter, PI), None, "both turn: metres choose");
        assert_eq!(
            turned_axis(eighth, 0.0),
            None,
            "neither turns: metres choose"
        );
    }
}

/// **The touching split's collapse reading** ([`Axes::Metric`],
/// [`meets_singular_set`]): a cell meeting its chart's singular set is
/// halved by the relative rule, and every other cell of the same face by
/// metres.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod collapse_rows {
    use geom_core::{Point3, Tol};

    use super::{Axes, Axis, Cell, Interval, Which, Window, split_axis, window_of};
    use crate::injective::TURN;

    /// A cell a sixteenth of a turn wide from `u = 0`, over `v`.
    fn cell(v: (f64, f64)) -> Cell {
        Cell {
            u: (0.0, TURN / 16.0),
            v,
            enc: Point3::<f64>::origin().map(|x| Interval::from_bounds(x, x)),
            capped: false,
            cuts: 0,
        }
    }

    /// The axis the cell is halved on, and the relative rule's.
    fn read(w: &Window<'_, f64>, v: (f64, f64)) -> (Axis, Axis) {
        let c = cell(v);
        (
            split_axis(c, w, Axes::Metric),
            split_axis(c, w, Axes::Relative),
        )
    }

    /// **A cell at a cone's apex or a sphere's pole is halved by the
    /// relative rule; the same cell off it, by metres.** Each cell is a
    /// sixteenth of a turn wide, short of the turn floor, and a 32nd of
    /// its window's `v` tall: relatively wider in `u`, so the relative
    /// rule halves `u`, while in metres it is shorter across the axis
    /// than along `v`, so metres halve `v`. At the singular point the
    /// collapse reading takes the relative rule; a 32nd off it the
    /// cell meets no singular point and metres take it. Red if the
    /// collapse reading is dropped (the apex and pole cells read `v`), or
    /// keyed to anything other than the cell meeting the singular set
    /// (the cells off it read `u`).
    #[test]
    fn a_cell_meeting_the_charts_singular_set_takes_the_relative_rule() {
        let tol = Tol::witness();
        let (cone, apex_face) = crate::test_support_fixtures::cone_cap(0.5, 1.0, tol);
        let (ball, pole_face) = crate::test_support_fixtures::sphere_cap(0.5, tol);
        for (what, body, face) in [
            ("cone apex", &cone, apex_face),
            ("south pole", &ball, pole_face),
        ] {
            let w = window_of(
                body,
                face,
                Which::First,
                None,
                &crate::clearance::PointTies::of(body),
            )
            .unwrap();
            let (lo, hi) = w.v;
            let at = (lo, lo + (hi - lo) / 32.0);
            let off = (at.1, lo + (hi - lo) / 16.0);
            assert_eq!(
                read(&w, at),
                (Axis::U, Axis::U),
                "{what}: the cell at the singular point takes the relative rule"
            );
            assert_eq!(
                read(&w, off),
                (Axis::V, Axis::U),
                "{what}: the cell off the singular point is cut by metres"
            );
        }
    }

    /// A cell `w` wide about `at` on `axis`, over `across` on the other.
    fn cell_on(axis: Axis, at: f64, w: f64, across: (f64, f64)) -> Cell {
        let along = (at - w / 2.0, at + w / 2.0);
        let (u, v) = match axis {
            Axis::U => (along, across),
            Axis::V => (across, along),
        };
        Cell {
            u,
            v,
            enc: Point3::<f64>::origin().map(|x| Interval::from_bounds(x, x)),
            capped: false,
            cuts: 0,
        }
    }

    /// The most distance from the first point to any other, along the
    /// iso at `at` on `axis`, over `across`.
    fn spread(stored: &geom::Surface<f64>, axis: Axis, at: f64, across: (f64, f64)) -> f64 {
        let points: Vec<_> = (0..=8)
            .map(|i| across.0 + (across.1 - across.0) * f64::from(i) / 8.0)
            .map(|t| match axis {
                Axis::U => stored.eval(at, t),
                Axis::V => stored.eval(t, at),
            })
            .collect();
        points
            .iter()
            .map(|p| (*p - points[0]).norm())
            .fold(0.0, f64::max)
    }

    /// **A spindle sheet's apexes and a spline net's collapsed sides are
    /// read as the lines the carrier collapses on.** Each line
    /// [`super::singular_lines`] gives is checked against the carrier:
    /// along it the surface is one point. A cell about the line meets
    /// the singular set and one off it does not ([`super::meets`]).
    /// - A lemon's and an apple's sheet: the two apexes at `v = ±v*`,
    ///   one each side of the equator.
    /// - A bilinear net collapsed on each of its four sides in turn, its
    ///   `u` and `v` knot domains different: each net gives one line, and
    ///   the four lines are the four sides.
    ///
    /// Red if an arm reads the wrong axis, the wrong end or the wrong
    /// sign, or if no cell ever meets the set.
    #[test]
    fn a_sheet_apex_and_a_collapsed_side_are_the_lines_their_carriers_collapse_on() {
        use geom::{Frame, NurbsSurface, SpindleSheet, Surface};
        use geom_core::Vec3;
        use geom_core::spline::{KnotVector, Knots};

        use super::{meets, singular_lines};
        let tol = Tol::witness();
        let lift = |s: &Surface<f64>| s.fixture_at(geom_core::lift::Embed);
        let mid = |(lo, hi): (f64, f64)| geom::mid_param(lo, hi);

        for (what, major) in [("lemon", -0.5), ("apple", 0.4)] {
            let stored = Surface::Spindle {
                frame: Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                sheet: SpindleSheet::fixture(major, 1.0, tol),
            };
            let turn = (0.0, TURN);
            let lines = singular_lines(&stored, &lift(&stored), (turn, (-3.0, 3.0)));
            assert_eq!(lines.len(), 2, "{what}: two apexes, {lines:?}");
            let (up, down) = (mid(lines[0].1), mid(lines[1].1));
            assert!(
                lines.iter().all(|l| l.0 == Axis::V) && up > 0.0 && down == -up,
                "{what}: the apexes at v = ±v*, {lines:?}"
            );
            for at in [up, down] {
                let off = spread(&stored, Axis::V, at, turn);
                assert!(off < 1e-12, "{what}: v {at} is one point, {off}");
                assert!(meets(&lines, cell_on(Axis::V, at, 1e-3, turn)));
            }
            assert!(
                !meets(&lines, cell_on(Axis::V, 0.0, up, turn)),
                "{what}: the equator's cell meets no apex"
            );
        }

        let knots =
            |lo: f64, hi: f64| Knots::from(KnotVector::clamped(vec![lo, lo, hi, hi], 1).unwrap());
        let (u, v) = ((0.5, 2.0), (-1.0, 3.0));
        let corners = [
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.0, 1.0, 0.3),
            Point3::new(1.0, 0.0, 0.2),
            Point3::new(1.2, 1.1, 0.5),
        ];
        let mut sides = Vec::new();
        for (keep, onto) in [(0, 1), (2, 3), (0, 2), (1, 3)] {
            let mut control = corners.to_vec();
            control[onto] = control[keep];
            let net =
                NurbsSurface::new(knots(u.0, u.1), knots(v.0, v.1), control, vec![1.0; 4]).unwrap();
            let stored = Surface::Nurbs(std::sync::Arc::new(net));
            let lines = singular_lines(&stored, &lift(&stored), (u, v));
            assert_eq!(
                lines.len(),
                1,
                "points {keep} and {onto}: one side, {lines:?}"
            );
            let (axis, (lo, hi)) = lines[0];
            assert_eq!(lo, hi, "a side is one knot");
            let (span, across) = match axis {
                Axis::U => (u, v),
                Axis::V => (v, u),
            };
            assert!(
                lo == span.0 || lo == span.1,
                "{axis:?} {lo}: an end of its domain"
            );
            let off = spread(&stored, axis, lo, across);
            assert!(
                off < 1e-14,
                "points {keep} and {onto}: {axis:?} {lo} is one point, {off}"
            );
            let w = (span.1 - span.0) / 8.0;
            assert!(meets(&lines, cell_on(axis, lo, w, across)));
            assert!(!meets(&lines, cell_on(axis, mid(span), w, across)));
            sides.push((axis, lo));
        }
        sides.sort_by(|a, b| format!("{a:?}").cmp(&format!("{b:?}")));
        sides.dedup();
        assert_eq!(
            sides.len(),
            4,
            "the four nets collapse the four sides: {sides:?}"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod radial_rows {
    use std::rc::Rc;

    use geom::{Frame, Surface};
    use geom_core::{Band, Interval, Point3, Real, Tol, Vec3};

    use super::{Cell, Hull, apart_about_loci, apart_by_support};

    /// One cell of a carrier, or a hull read against one, at the lane
    /// scalar the walk reads.
    struct Read {
        surface: Surface<Interval>,
        cell: Cell,
        hull: Hull,
    }

    fn lift(surface: Surface<f64>) -> Surface<Interval> {
        surface.fixture_at(geom_core::lift::Embed)
    }

    fn read(surface: Surface<f64>, u: (f64, f64), v: (f64, f64)) -> Read {
        let surface = lift(surface);
        let cell = Cell::bare(&surface, u, v);
        let hull = Hull::of(&surface, cell);
        Read {
            surface,
            cell,
            hull,
        }
    }

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn at(p: Point3<f64>) -> Point3<Interval> {
        p.map(Interval::from_f64)
    }

    /// **A rigid pose a row's fixture is built in**: a turn, as the
    /// images of the three axes, then a move to `origin`.
    #[derive(Clone, Copy)]
    struct Pose {
        name: &'static str,
        origin: Point3<f64>,
        turn: [Vec3<f64>; 3],
    }

    impl Pose {
        fn home() -> Self {
            Self {
                name: "at home",
                origin: Point3::new(0.0, 0.0, 0.0),
                turn: [x(), Vec3::new(0.0, 1.0, 0.0), z()],
            }
        }

        /// Turned `0.9` rad about `(1, 2, 3)` and moved to `(3, −2, 5)`:
        /// no axis of the fixture's along a coordinate axis.
        fn turned() -> Self {
            let k = Vec3::new(1.0, 2.0, 3.0).normalize();
            let (sin, cos) = 0.9_f64.sin_cos();
            let turn = |v: Vec3<f64>| v * cos + k.cross(v) * sin + k * (k.dot(v) * (1.0 - cos));
            Self {
                name: "turned and moved",
                origin: Point3::new(3.0, -2.0, 5.0),
                turn: [turn(x()), turn(Vec3::new(0.0, 1.0, 0.0)), turn(z())],
            }
        }

        /// Moved to `(3, −2, 5)`, not turned: a box stays a box.
        fn moved() -> Self {
            Self {
                name: "moved",
                origin: Point3::new(3.0, -2.0, 5.0),
                ..Self::home()
            }
        }

        fn all() -> [Self; 2] {
            [Self::home(), Self::turned()]
        }

        fn vec(&self, v: Vec3<f64>) -> Vec3<f64> {
            self.turn[0] * v.x + self.turn[1] * v.y + self.turn[2] * v.z
        }

        fn point(&self, p: Point3<f64>) -> Point3<f64> {
            self.origin + self.vec(Vec3::new(p.x, p.y, p.z))
        }

        fn frame(&self, origin: Point3<f64>, axis: Vec3<f64>, u_ref: Vec3<f64>) -> Frame<f64> {
            Frame::new(self.point(origin), self.vec(axis), self.vec(u_ref))
        }
    }

    /// Whether the walk's support arm parts the two cells at a bound of
    /// zero, the depth budget's search included: production's reading
    /// ([`apart_by_support`]), so the rows' premise that no support
    /// parts them is read against the arm itself.
    fn supports_part(a: &Read, b: &Read) -> bool {
        apart_by_support(
            (&a.surface, a.cell, &a.hull),
            (&b.surface, b.cell, &b.hull),
            super::Ask::past(0.0),
            band(),
            true,
        )
    }

    fn apart(a: &Read, b: &Read, c: f64) -> bool {
        apart_about_loci(
            (&a.surface, &a.hull),
            (&b.surface, &b.hull),
            super::Ask::past(c),
            band(),
        )
    }

    /// The pair `make(gap)` builds, a curved carrier's cell and a hull
    /// `gap` deeper about its locus, read at two gaps: two escalation
    /// widths, which the depths part, though never by the closed-form
    /// gap itself; and half of one, truly inside the band, which the
    /// depths must not part.
    fn depth_rows(what: &str, make: impl Fn(f64) -> (Read, Read)) {
        let wide = 2.0 * band().escalate();
        let (a, b) = make(wide);
        assert!(
            apart(&a, &b, 0.0),
            "{what}: the depths about the locus part the pair {wide:e} apart"
        );
        assert!(
            !apart(&a, &b, wide),
            "{what}: the depths bound the separation by no more than the closed-form gap {wide:e}"
        );
        let within = 0.5 * band().escalate();
        let (a, b) = make(within);
        assert!(
            !apart(&a, &b, 0.0),
            "{what}: a pair {within:e} apart, inside the band, is not parted"
        );
    }

    /// [`depth_rows`] over two carriers' cells, each pose, where the
    /// cells are coarse enough that the walk's support arm does not part
    /// them at the wider gap.
    fn rows(what: &str, make: impl Fn(Pose, f64) -> (Read, Read)) {
        for pose in Pose::all() {
            let what = format!("{what}, {}", pose.name);
            let (a, b) = make(pose, 2.0 * band().escalate());
            assert!(
                !supports_part(&a, &b),
                "{what}: the coarse cells sag past the gap, so no support parts them"
            );
            depth_rows(&what, |gap| make(pose, gap));
        }
    }

    fn z() -> Vec3<f64> {
        Vec3::new(0.0, 0.0, 1.0)
    }

    fn x() -> Vec3<f64> {
        Vec3::new(1.0, 0.0, 0.0)
    }

    /// The unit cylinder's cell about the `z` axis of `pose`, a tenth of
    /// a radian round about azimuth `phi`, `0.5` long.
    fn wall(pose: Pose, phi: f64) -> Read {
        read(
            Surface::Cylinder {
                frame: pose.frame(Point3::new(0.0, 0.0, 0.0), z(), x()),
                radius: geom::Radius::fixture(1.0, Tol::witness()),
            },
            (phi - 0.05, phi + 0.05),
            (0.0, 0.5),
        )
    }

    /// A hull read against a curved cell, on a plane that lies at no
    /// level, so its own cover is read as it is.
    fn against(pose: Pose, hull: Hull) -> Read {
        let surface = lift(Surface::Plane {
            frame: pose.frame(Point3::new(0.0, 0.0, 0.0), z(), x()),
        });
        let cell = Cell::bare(&surface, (0.0, 1.0), (0.0, 1.0));
        Read {
            surface,
            cell,
            hull,
        }
    }

    /// The quadrilateral of the plane through the axis at azimuth `phi`
    /// running in from `depth` off it, `0.05` across and `0.5` long, as
    /// its four corners in `pose`.
    fn quad(pose: Pose, phi: f64, depth: f64) -> [Point3<Interval>; 4] {
        let n = Vec3::new(phi.cos(), phi.sin(), 0.0);
        let p = |r: f64, h: f64| at(pose.point(Point3::new(0.0, 0.0, 0.0) + n * r + z() * h));
        [
            p(depth, 0.0),
            p(depth - 0.05, 0.0),
            p(depth - 0.05, 0.5),
            p(depth, 0.5),
        ]
    }

    /// **A cylinder cell against a plane cell `gap` inside its wall.**
    /// The unit cylinder's cell a tenth of a radian round, and a strip
    /// of the plane through its axis at azimuth `0.7` running in from
    /// `1 − gap`: its corners' greatest distance from the axis is
    /// `1 − gap`, and the cell lies at `1`. At home and turned and moved
    /// off the origin. Red if the radial reading is off, or reads a gap
    /// past the true one.
    #[test]
    fn a_plane_strip_inside_a_cylinder_wall_is_parted_about_the_axis() {
        let phi = 0.7_f64;
        let n = Vec3::new(phi.cos(), phi.sin(), 0.0);
        let tangent = Vec3::new(-phi.sin(), phi.cos(), 0.0);
        rows("cylinder", |pose, gap| {
            let strip = read(
                Surface::Plane {
                    frame: pose.frame(Point3::new(0.0, 0.0, 0.0) + n * (1.0 - gap), tangent, -n),
                },
                (0.0, 0.05),
                (0.0, 0.5),
            );
            (wall(pose, phi), strip)
        });
    }

    /// **A sphere cell against a cavity's cell `gap` inside it**: the
    /// sphere of radius `1.3` about the origin, and the cavity of radius
    /// `0.4` about `(0.9 − gap, 0, 0)`, each read over the cell a tenth
    /// of a radian square about `+x`, at home and turned and moved. The
    /// cavity's greatest distance from the outer centre is `1.3 − gap`.
    #[test]
    fn a_cavity_cell_inside_a_sphere_cell_is_parted_about_the_centre() {
        rows("sphere", |pose, gap| {
            let sphere = |centre: Point3<f64>, r: f64| {
                read(
                    Surface::Sphere {
                        frame: pose.frame(centre, z(), x()),
                        radius: geom::Radius::fixture(r, Tol::witness()),
                    },
                    (-0.05, 0.05),
                    (-0.05, 0.05),
                )
            };
            (
                sphere(Point3::new(0.0, 0.0, 0.0), 1.3),
                sphere(Point3::new(0.9 - gap, 0.0, 0.0), 0.4),
            )
        });
    }

    /// **Two coaxial tori's cells, their minor radii `gap` apart**: the
    /// torus of radii `2` and `0.5`, and the one of minor radius
    /// `0.5 − gap` about the same core, each over a tenth of a radian
    /// square of their charts, at home and turned and moved. Each lies
    /// at its minor radius from the core.
    #[test]
    fn coaxial_tori_cells_are_parted_about_their_core() {
        rows("torus", |pose, gap| {
            let torus = |minor: f64| {
                read(
                    Surface::Torus {
                        frame: pose.frame(Point3::new(0.0, 0.0, 0.0), z(), x()),
                        ring: geom::RingTorus::fixture(2.0, minor, Tol::witness()),
                    },
                    (0.0, 0.1),
                    (-0.05, 0.05),
                )
            };
            (torus(0.5), torus(0.5 - gap))
        });
    }

    /// **A net's points `gap` inside a cylinder wall are read by their
    /// hull** ([`Hull::Net`]): the quadrilateral through the axis at
    /// azimuth `0.7` running in from `1 − gap`, its corners as a net, at
    /// home and turned and moved.
    #[test]
    fn a_net_inside_a_cylinder_wall_is_parted_about_the_axis() {
        for pose in Pose::all() {
            depth_rows(&format!("net, {}", pose.name), |gap| {
                let net = Hull::net(quad(pose, 0.7, 1.0 - gap).to_vec()).unwrap();
                (wall(pose, 0.7), against(pose, net))
            });
        }
    }

    /// **A plane face's part of a cell is read whole** ([`Hull::Part`]):
    /// two pieces, the first deep inside the wall (`0.8` off the axis at
    /// most) and the second running in from `1 − gap` at another
    /// azimuth, so the pair is only `gap` apart through the second, at
    /// home and turned and moved. Red if a part is read by its first
    /// piece alone: the pair inside the band then reads `0.2` apart.
    #[test]
    fn a_plane_parts_pieces_are_each_read_about_the_axis() {
        for pose in Pose::all() {
            depth_rows(&format!("part, {}", pose.name), |gap| {
                let pieces = vec![vec![quad(pose, 0.5, 0.8)], vec![quad(pose, 0.7, 1.0 - gap)]];
                let part = Hull::part(Rc::new(pieces)).unwrap();
                (wall(pose, 0.7), against(pose, part))
            });
        }
    }

    /// **A box is read over its whole extent** ([`Hull::Box`]): the box
    /// `x ∈ [0.5, 1 − gap]` on the `y = 0` plane, `z ∈ [0, 0.5]`, against
    /// the unit wall's cell about azimuth `0`, at home and moved off the
    /// origin (a box is not turned). Its farthest points from the axis
    /// stand `1 − gap` off it. Red if the box is read at its midpoint,
    /// which stands `0.75 − gap / 2` off: the pair inside the band then
    /// reads a quarter apart.
    #[test]
    fn a_box_inside_a_cylinder_wall_is_read_over_its_extent() {
        for pose in [Pose::home(), Pose::moved()] {
            depth_rows(&format!("box, {}", pose.name), |gap| {
                let (lo, hi) = (
                    pose.point(Point3::new(0.5, 0.0, 0.0)),
                    pose.point(Point3::new(1.0 - gap, 0.0, 0.5)),
                );
                let enc = Point3::new(
                    Interval::from_bounds(lo.x, hi.x),
                    Interval::from_bounds(lo.y, hi.y),
                    Interval::from_bounds(lo.z, hi.z),
                );
                (wall(pose, 0.0), against(pose, Hull::Box(enc)))
            });
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod walk_rows {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Point3, Tol, Vec3};

    use super::{boundary_for_rows, injective};
    use crate::test_support_fixtures::{plant_ring_face, prism_z};

    /// **The lift keeps every loop's walk as the body runs it**: the top
    /// of a square prism with a triangle and a five-sided rim planted in
    /// it. Its walk is the square's four edges, and a ring each of three
    /// and five. In each loop every row ends where the next starts, each
    /// runs its edge the way the face's use of it does, and the rings wind
    /// against the outer loop about the face's normal.
    ///
    /// Red if the lift drops a ring, or lists a loop's rows backward, with
    /// their senses turned or not.
    #[test]
    fn a_ringed_faces_walks_are_its_loops_as_the_body_runs_them() {
        let tol = Tol::witness();
        let square = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];
        let mut prism = prism_z::<f64>(&square, 0.0, 1.0, tol);
        let outer = prism.body.get_face(prism.top_face).unwrap().outer;
        let crate::LoopBoundary::Cycle { first: at } = prism.body.get_loop(outer).unwrap().boundary
        else {
            panic!("the top's rim is a cycle");
        };
        let top = |(x, y): (f64, f64)| Point3::new(x, y, 1.0);
        for rim in [
            &[(0.5, 0.5), (1.5, 0.5), (0.5, 1.5)][..],
            &[(2.0, 2.0), (3.5, 2.0), (3.5, 3.0), (3.0, 3.5), (2.0, 3.0)],
        ] {
            let rim: Vec<_> = rim.iter().copied().map(top).collect();
            plant_ring_face(&mut prism.body, at, &rim, tol);
        }
        let top = boundary_for_rows(&prism.body, prism.top_face).unwrap();
        let injective::Walk { outer, rings, .. } = top.walk.as_ref().unwrap();
        let mut sizes: Vec<_> = rings.iter().map(Vec::len).collect();
        sizes.sort_unstable();
        assert_eq!((outer.len(), sizes), (4, vec![3, 5]), "every loop");
        let wound = |rows: &[injective::Step]| {
            let ends = |(i, plus): injective::Step| {
                let r = &top.edges[i];
                assert_eq!(r.uses.len(), 1, "edge {i}: used once");
                assert_eq!(r.uses[0].plus, plus, "edge {i}: run as the face uses it");
                if plus { r.ends } else { [r.ends[1], r.ends[0]] }
            };
            let at = |v| top.vertices[&v].map(|c| 0.5 * (c.lo() + c.hi()));
            let base = at(ends(rows[0])[0]);
            let next = rows.iter().cycle().skip(1);
            let mut sum = Vec3::new(0.0, 0.0, 0.0);
            for (&step, &next) in rows.iter().zip(next) {
                let [from, to] = ends(step);
                assert_eq!(to, ends(next)[0], "a row ends where the next starts");
                sum = sum + (at(from) - base).cross(at(to) - base);
            }
            sum.z
        };
        assert!(wound(outer) > 0.0, "the rim, about the top's normal");
        for ring in rings {
            assert!(wound(ring) < 0.0, "a ring, against it");
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod depth_budget_rows {
    use geom_core::{Band, Tol};

    use super::{
        AtDepth, Budgets, Cell, CellBudget, CellFloor, CellPair, CellReceipt, ClearanceBound,
        DEFAULT_MAX_CELL_DEPTH, DepthLimit, EngineRefusal, Fine, Open, Rect, Side, Sweep, Taken,
        Task, Uncut, Unsplit, Walk, Which, Window, at_depth_budget, cell_box, cut, diameter, share,
        split, splittable,
    };
    use crate::FaceKey;
    use crate::injective::Axis;
    use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet};

    /// How many midpoint cuts `root` takes from whole before its cell is
    /// at the budget `budget`, alternating the axes from `first` (or on
    /// `first` alone), following the first part each time.
    fn cuts_to_the_budget(root: Rect, budget: u32, first: Axis, alternate: bool) -> u32 {
        let mut cell = root;
        let mut axis = first;
        for taken in 0..=budget + 2 {
            let (lo, hi) = match axis {
                Axis::U => cell.0,
                Axis::V => cell.1,
            };
            match cut(cell, taken, axis, geom::mid_param(lo, hi), Some(budget)) {
                Ok([part, _]) => cell = part,
                Err(Uncut::Depth) => return taken,
                Err(Uncut::Grid) => panic!("{root:?}: the grid at {taken} cuts"),
            }
            if alternate {
                axis = match axis {
                    Axis::U => Axis::V,
                    Axis::V => Axis::U,
                };
            }
        }
        panic!("{root:?} at dial {budget}: past the budget")
    }

    /// **A window's cell takes exactly the dial's halvings, and the
    /// next is refused**, at dials 0, 1, 6 and 40: on a dyadic window,
    /// on windows whose spans and offsets are not dyadic, and on a very
    /// thin one, halved on one axis or alternating. Red where the budget
    /// is a halving loose or tight.
    #[test]
    fn a_window_takes_exactly_its_dials_halvings() {
        let roots: [Rect; 6] = [
            ((0.0, 1.0), (0.0, 1.0)),
            ((-2.0, 6.0), (0.25, 0.5)),
            ((0.1, 0.4), (1.0 / 3.0, 2.0)),
            ((0.2, 1.4), (-0.7, 0.3)),
            ((core::f64::consts::PI, 7.3), (0.01, 0.0137)),
            ((0.0, 1e-9), (-1e6, 3e6)),
        ];
        for root in roots {
            for budget in [0, 1, 6, 40] {
                for (first, alternate) in [
                    (Axis::U, true),
                    (Axis::V, true),
                    (Axis::U, false),
                    (Axis::V, false),
                ] {
                    assert_eq!(
                        cuts_to_the_budget(root, budget, first, alternate),
                        budget,
                        "{root:?} at dial {budget}, from {first:?}, alternating {alternate}"
                    );
                }
            }
        }
    }

    /// **An axis the window spans no width of counts whole**: a
    /// window one parameter wide on `u` takes the dial's halvings on
    /// `v`, and the walk's axis rule never picks the empty axis.
    #[test]
    fn an_axis_the_window_does_not_span_counts_whole() {
        let root: Rect = ((0.5, 0.5), (0.0, 1.0));
        assert_eq!(share(root.0, root.0), None);
        for budget in [1, 6, 40] {
            assert_eq!(cuts_to_the_budget(root, budget, Axis::V, false), budget);
        }
    }

    /// **A corner cut costs one cut, whatever it leaves**: a never-cut
    /// window cut `1e-13` from its side is cut, at dial 40, and the
    /// sliver it leaves is then cut along its length as its sibling is.
    /// Red where the budget reads a cell's area: the sliver, `2^-43` of
    /// its window, is then at the budget at birth.
    #[test]
    fn a_corner_cut_is_read_on_the_cell_not_its_sliver() {
        let root: Rect = ((0.0, 1.0), (0.0, 1.0));
        let [sliver, rest] =
            cut(root, 0, Axis::U, 1e-13, Some(40)).expect("the whole window is cut");
        for part in [sliver, rest] {
            assert_eq!(
                cut(part, 1, Axis::V, 0.5, Some(40)).map(|_| ()),
                Ok(()),
                "{part:?}"
            );
        }
    }

    /// **An axis no float splits gives way to the other**: a cell an ulp
    /// wide on `u` is cut on `v`; one two ulps wide is still cut on `u`;
    /// one an ulp wide on both is refused at the grid, by its midpoint
    /// too, and never made into a copy of itself and an empty part. Red
    /// where [`splittable`] answers the axis it was given.
    #[test]
    fn an_axis_no_float_splits_gives_way_to_the_other() {
        let ulps = |n: u32| (0..n).fold(1.0_f64, |x, _| x.next_up());
        let axis = |u, v| splittable(((1.0, u), (1.0, v)), Axis::U);
        assert_eq!(axis(ulps(1), 2.0), Axis::V);
        assert_eq!(axis(ulps(2), 2.0), Axis::U);
        let cell = ((1.0, ulps(1)), (1.0, ulps(1)));
        for a in [Axis::U, Axis::V] {
            let a = splittable(cell, a);
            let mid = geom::mid_param(1.0, ulps(1));
            assert_eq!(cut(cell, 0, a, mid, Some(40)), Err(Uncut::Grid));
        }
    }

    /// **The budget is read before the grid**: a cell at the budget whose
    /// cut also misses its inside is refused at the budget, as the walk
    /// reported it before the budget was per cell. Red where the grid is
    /// read first.
    #[test]
    fn the_budget_is_read_before_the_grid() {
        let cell: Rect = ((0.0, 0.5), (0.0, 1.0));
        assert_eq!(cut(cell, 1, Axis::U, 0.75, Some(1)), Err(Uncut::Depth));
        assert_eq!(cut(cell, 1, Axis::U, 0.75, Some(2)), Err(Uncut::Grid));
        assert!(cut(cell, 1, Axis::U, 0.25, None).is_ok());
    }

    /// `f` of two whole walls that share nothing, and the pair of them.
    fn with_walls(f: impl FnOnce(&Window<'_, f64>, &Window<'_, f64>, Task)) {
        let mut body = crate::Body::<f64>::new();
        let mut wall = |r| {
            cyl_wall_sheet(
                &mut body,
                CylFrame::canonical(r),
                (0.2, 1.4),
                (0.0, 1.0),
                Tol::witness(),
            )
        };
        let faces = vec![wall(1.0), wall(1.1)];
        let side = Side { body: &body, faces };
        let windows = side.windows(Which::First).expect("each wall has a window");
        let [x, y] = windows.of.as_slice() else {
            panic!("two walls")
        };
        let pair = CellPair {
            a: Cell::of(x),
            b: Cell::of(y),
            depth: 0,
            fresh: false,
        };
        let task = Task {
            k: 0,
            i: 0,
            j: 1,
            pair,
            open: Open {
                below: true,
                above: false,
            },
        };
        f(x, y, task);
    }

    /// `f` of a pair of whole walls.
    fn with_task(f: impl FnOnce(Task)) {
        with_walls(|_, _, task| f(task));
    }

    /// **A question's splits past the budget are counted, and run out as the
    /// budget**: a pair of whole cells with the budget at their windows, and
    /// two splits past it, asked of three pairs of faces in turn. Two are
    /// taken, each said to be past the budget, and the third refuses as the
    /// depth budget does; so does the first where the cells are no wider than
    /// what may be cut on. Red where a split past the budget is not counted,
    /// is counted for its pair of faces alone, or a refusal there names
    /// another bound.
    #[test]
    fn the_splits_past_the_budget_run_out_as_the_budget() {
        with_walls(|x, y, task| {
            let taken = |wider_than: f64| {
                let mut walk = Walk {
                    budgets: Budgets {
                        max_cell_depth: 0,
                        max_cell_pairs: 1 << 16,
                        max_decisions: crate::clearance::DEFAULT_MAX_DECISIONS,
                    },
                    receipt: CellReceipt::default(),
                    left: 0,
                    next: Vec::new(),
                    decisions_at_start: 0,
                    fine: Some(Fine {
                        left: 2,
                        wider_than,
                    }),
                    over_pairs: false,
                };
                [0, 1, 2].map(|k| {
                    walk.split(Task { k, ..task }, false, |f| {
                        split(task.pair, x, y, f).map(|(p, q)| [p, q])
                    })
                })
            };
            let budget = CellBudget::Depth { max_cell_depth: 0 };
            let past = Ok(Taken::Past(budget));
            let stopped = Err(Unsplit::Budget(budget));
            assert_eq!(taken(0.1), [past, past, stopped]);
            assert_eq!(taken(10.0), [stopped; 3]);
        });
    }

    /// **A pair of faces proved since it was cut past the budget names no
    /// refusal**: three candidates cut on there, the first of them proved,
    /// so what refuses next is told as the second. It is the first refusal
    /// each gave that is kept, and one that is still open though this level
    /// is past it (a pair of it is in the next) is told before a later one.
    /// Red where a candidate's entry outlives its last pair, or is replaced.
    #[test]
    fn a_pair_proved_past_the_budget_names_no_refusal() {
        let told = |n: u32| EngineRefusal::Budget {
            stop: CellBudget::Depth { max_cell_depth: n },
            a: FaceKey::default(),
            b: FaceKey::default(),
        };
        let named = |r: Option<EngineRefusal>| match r {
            Some(EngineRefusal::Budget {
                stop: CellBudget::Depth { max_cell_depth },
                ..
            }) => Some(max_cell_depth),
            None => None,
            Some(r) => panic!("{r:?}"),
        };
        let mut at = AtDepth::default();
        for (k, n) in [(0, 1), (4, 2), (4, 3), (7, 4)] {
            at.cut_on(k, || told(n));
        }
        assert_eq!(named(at.first(|_| true)), Some(1), "the first of all");
        assert_eq!(named(at.first(|k| k >= 4)), Some(2), "0 proved this level");
        assert_eq!(named(at.first(|k| k > 7)), None, "none is open");
        with_task(|task| {
            at.level(&[Task { k: 4, ..task }, Task { k: 7, ..task }]);
            assert_eq!(named(at.first(|_| true)), Some(2), "0 left with its level");
            at.level(&[Task { k: 7, ..task }]);
            assert_eq!(named(at.first(|_| true)), Some(4), "4 left with its");
            at.level(&[]);
            assert_eq!(named(at.first(|_| true)), None, "all proved");
        });
    }

    /// **A pair the `f64` grid does not cut is stopped by the grid, before
    /// either budget**: the pair of cells one grid step wide, with the
    /// depth dial at its windows, the depth dial out of the way, a split
    /// past the depth budget to spend, and no room for a pair, each refuses
    /// as [`CellFloor::Cell`]. A pair that does halve is the budget's that
    /// stops it. A bracket still hears that the pair budget was spent
    /// wherever a pair above the depth budget met it. Red where a budget is
    /// asked first, or the grid is told as one.
    #[test]
    fn the_grid_stops_a_pair_before_either_budget() {
        with_walls(|x, y, whole_task| {
            let step = |lo: f64| (lo, lo.next_up());
            let whole = [Cell::of(x), Cell::of(y)];
            let uncut = [x, y].map(|w| Cell::on(w, step(0.7), step(0.5)));
            let stop = |[a, b]: [Cell; 2], max_cell_depth, max_cell_pairs, fine: Option<f64>| {
                let pair = CellPair {
                    a,
                    b,
                    depth: 0,
                    fresh: false,
                };
                let mut walk = Walk {
                    budgets: Budgets {
                        max_cell_depth,
                        max_cell_pairs,
                        max_decisions: crate::clearance::DEFAULT_MAX_DECISIONS,
                    },
                    receipt: CellReceipt::default(),
                    left: 0,
                    next: Vec::new(),
                    decisions_at_start: 0,
                    fine: fine.map(|wider_than| Fine {
                        left: 1,
                        wider_than,
                    }),
                    over_pairs: false,
                };
                let task = Task { pair, ..whole_task };
                let got = walk.split(task, false, |f| split(pair, x, y, f).map(|(p, q)| [p, q]));
                assert_eq!(walk.receipt.refused, usize::from(got.is_err()));
                (got, walk.over_pairs)
            };
            for (depth, pairs, fine, over) in [
                (0, 1 << 16, None, false),
                (0, 1 << 16, Some(0.0), false),
                (0, 0, None, false),
                (200, 1 << 16, None, false),
                (200, 0, None, true),
            ] {
                assert_eq!(
                    stop(uncut, depth, pairs, fine),
                    (Err(Unsplit::Grid), over),
                    "dials {depth} and {pairs}, past the budget {fine:?}"
                );
            }
            let depth = CellBudget::Depth { max_cell_depth: 0 };
            let pairs = CellBudget::Pairs { max_cell_pairs: 0 };
            assert_eq!(
                stop(whole, 0, 0, None),
                (Err(Unsplit::Budget(depth)), false)
            );
            assert_eq!(
                stop(whole, 200, 0, None),
                (Err(Unsplit::Budget(pairs)), true)
            );
            let k = crate::FaceKey::default();
            assert_eq!(
                [Unsplit::Grid, Unsplit::Budget(pairs)].map(|stop| stop.refusal(k, k)),
                [
                    EngineRefusal::Floor {
                        at: CellFloor::Cell,
                        a: k,
                        b: k
                    },
                    EngineRefusal::Budget {
                        stop: pairs,
                        a: k,
                        b: k
                    },
                ]
            );
        });
    }

    /// **Only the injectivity question splits past the budget, and at no
    /// budget shallower than the shipped one.** Red where another question
    /// does, or the dial is not read.
    #[test]
    fn only_injectivity_at_the_shipped_budget_or_deeper_splits_past_it() {
        let at = |max_cell_depth| Sweep {
            bound: ClearanceBound::StrictlyPositive,
            band: Band::linear(Tol::witness()).expect("the band"),
            budgets: Budgets {
                max_cell_depth,
                max_cell_pairs: 1,
                max_decisions: crate::clearance::DEFAULT_MAX_DECISIONS,
            },
        };
        for depth in [DEFAULT_MAX_CELL_DEPTH, DEFAULT_MAX_CELL_DEPTH + 8] {
            assert!(Fine::of(&at(depth), true).is_some(), "at {depth}");
            assert!(Fine::of(&at(depth), false).is_none(), "metric, at {depth}");
        }
        assert!(Fine::of(&at(DEFAULT_MAX_CELL_DEPTH - 1), true).is_none());
    }

    /// **A sliver is as wide as it is long**: a cell a few ulps across and a
    /// metre along is cut on past the budget, and one a few ulps both ways is
    /// not. Red where the width past the budget is read off the narrow side.
    #[test]
    fn a_sliver_past_the_budget_is_read_by_its_length() {
        let mut body = crate::Body::<f64>::new();
        let wall = cyl_wall_sheet(
            &mut body,
            CylFrame::canonical(1.0),
            (0.2, 1.4),
            (0.0, 1.0),
            Tol::witness(),
        );
        let side = Side {
            body: &body,
            faces: vec![wall],
        };
        let windows = side.windows(Which::First).expect("the wall has a window");
        let x = &windows.of[0];
        let past = DepthLimit {
            wider_than: Some(1e-8),
            ..DepthLimit::at(40)
        };
        let thin = (0.7, 0.7 + 4.0 * f64::EPSILON);
        let sliver = Cell::on(x, thin, (0.0, 1.0));
        assert_eq!(
            past.of(&sliver),
            None,
            "{}",
            diameter(&cell_box(&sliver.enc))
        );
        assert_eq!(past.of(&Cell::on(x, thin, (0.5, 0.5 + 1e-9))), Some(40));
    }

    /// The halvings a cell's area share stands for, to the nearest.
    fn halvings(c: &Cell, root: ((f64, f64), (f64, f64))) -> u32 {
        let mut area = share(c.u, root.0).unwrap_or(1.0) * share(c.v, root.1).unwrap_or(1.0);
        let mut k = 0;
        while area < core::f64::consts::FRAC_1_SQRT_2 {
            area *= 2.0;
            k += 1;
        }
        k
    }

    /// **The walk probes a pair with a cell at the budget**: two
    /// cylinder wall sheets that cross, asked at dial 3 with a verifier
    /// that confirms nothing, are offered a pair one of whose cells is
    /// at the budget though the pair has been split other than three
    /// times, before the budget refuses it. Red where the probe's budget
    /// rule is dropped: the pair is then offered only at its root and at
    /// three splits.
    #[test]
    fn the_walk_probes_a_pair_with_a_cell_at_the_budget() {
        let mut body = crate::Body::<f64>::new();
        let mut wall =
            |frame| cyl_wall_sheet(&mut body, frame, (0.2, 1.4), (0.0, 1.0), Tol::witness());
        let fa = wall(CylFrame::canonical(1.0));
        let fb = wall(CylFrame {
            origin: geom_core::Point3::new(0.0718, -0.0696, 0.0),
            ..CylFrame::canonical(1.0)
        });
        let side = Side {
            body: &body,
            faces: vec![fa, fb],
        };
        let windows = side.windows(Which::First).expect("each wall has a window");
        let budget = 3;
        let sweep = Sweep {
            bound: ClearanceBound::StrictlyPositive,
            band: Band::linear(Tol::witness()).unwrap(),
            budgets: Budgets {
                max_cell_depth: budget,
                max_cell_pairs: 1 << 16,
                max_decisions: crate::clearance::DEFAULT_MAX_DECISIONS,
            },
        };
        let mut offered = Vec::new();
        let report = sweep.run(&windows, &windows, true, |c| {
            let (ra, rb) = ((c.x.u, c.x.v), (c.y.u, c.y.v));
            offered.push((
                at_depth_budget(c.ca.cuts, budget) || at_depth_budget(c.cb.cuts, budget),
                halvings(&c.ca, ra) + halvings(&c.cb, rb),
            ));
            Err::<(), _>("no witness".to_owned())
        });
        assert!(
            offered.iter().any(|&(at, k)| at && k != budget),
            "offered {offered:?}; {:?}",
            report.verdict
        );
    }
}

/// **A sphere face's cell holding the face at most at its poles is read
/// as its slivers there** ([`LocalMemo::poles`],
/// [`injective::sphere_pole_slivers`]).
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod pole_part_rows {
    use core::f64::consts::{FRAC_PI_2, TAU};

    use geom_core::interval::Interval;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Band, Point2, Point3, Real, Tol, Vec3};

    use super::{
        Cell, CellPair, Hull, LocalMemo, Open, Task, Which, Window, parted_on_faces,
        support_separation, window_of,
    };
    use crate::FaceContainment;
    use crate::cell_region::station_region;
    use crate::injective::{Axis, Boundary, Iso, Use, few_ulps, floats, sphere_pole_slivers};

    type Rects = Option<Vec<((f64, f64), (f64, f64))>>;

    /// The south end of a cell at the pole: a whole window's, an ulp past.
    pub(super) fn south_end() -> f64 {
        (-FRAC_PI_2).next_down()
    }
    /// The north end likewise.
    fn north_end() -> f64 {
        FRAC_PI_2.next_up()
    }

    /// The unit sphere's lune between the meridians `u = 0.3` and
    /// `u = 1.9` about `ẑ`, holding both of its poles, and the rest of
    /// the sphere: the lune sheet's second face, its sense turned to the
    /// lune's, so it lies on the far side of the loop the two faces
    /// share. The sphere is charted about an axis `tilt` from `ẑ` toward
    /// the azimuth `2.5`, so at a tilt both of the chart's poles (at the
    /// azimuths `2.5` and `2.5 + π`) lie in the rest of the sphere, the
    /// face on the far side of a loop that does not wind the chart's
    /// axis, and the lune's rows are not coordinate lines.
    pub(super) fn lune_tilted(tilt: f64) -> (crate::Body<f64>, crate::FaceKey, crate::FaceKey) {
        let tol = Tol::witness();
        let toward = Vec3::new((2.5f64).cos(), (2.5f64).sin(), 0.0);
        let axis = Vec3::unit_z() * tilt.cos() + toward * tilt.sin();
        let frame = geom::Frame::new(Point3::origin(), axis, Vec3::unit_x());
        two_sided(crate::boxes::sphere_rect_rows::sphere_lune_sheet_on(
            frame,
            (0.3, 1.9),
            tol,
        ))
    }

    /// A lune sheet with its second face's sense turned to the lune's, so
    /// each face is one side of the loop they share: the body, the lune
    /// and the rest of the sphere.
    pub(super) fn two_sided(
        (mut body, face): (crate::Body<f64>, crate::FaceKey),
    ) -> (crate::Body<f64>, crate::FaceKey, crate::FaceKey) {
        let other = body
            .faces()
            .map(|(k, _)| k)
            .find(|&k| k != face)
            .expect("the sheet's second face");
        body.set_face_sense(other, geom_brep::FaceSense::AGAINST)
            .unwrap();
        crate::pcurves::mint_pcurves(&mut body, Tol::witness()).unwrap();
        (body, face, other)
    }

    /// [`lune_tilted`] untilted, the chart's poles the lune's.
    pub(super) fn lune() -> (crate::Body<f64>, crate::FaceKey, crate::FaceKey) {
        let (body, face, other) = lune_tilted(0.0);
        let place = |f, u: f64| station_region(&body, f, (u, -0.9), band());
        assert_eq!(
            (
                place(face, 1.0),
                place(other, 1.0),
                place(face, 2.6),
                place(other, 2.6)
            ),
            (
                Some(FaceContainment::In),
                Some(FaceContainment::Out),
                Some(FaceContainment::Out),
                Some(FaceContainment::In)
            ),
            "the lune holds u = 1, the rest of the sphere u = 2.6"
        );
        (body, face, other)
    }

    pub(super) fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// Where the face's point door places the station `p` of `face`.
    pub(super) fn door(
        body: &crate::Body<f64>,
        face: crate::FaceKey,
        p: (f64, f64),
    ) -> Option<FaceContainment> {
        station_region(body, face, p, band())
    }

    /// Whether the face's point door places the station `p` off `face`.
    pub(super) fn off(body: &crate::Body<f64>, face: crate::FaceKey, p: (f64, f64)) -> bool {
        matches!(door(body, face, p), Some(FaceContainment::Out))
    }

    /// The window's slivers of the cell `(u, v)` read off `boundary`.
    fn slivers(w: &Window<'_, f64>, boundary: &Boundary, u: (f64, f64), v: (f64, f64)) -> Rects {
        sphere_pole_slivers(&w.surface, boundary, (u, v), |p| off(w.body, w.face, p))
    }

    pub(super) fn task(i: usize, j: usize, a: Cell, b: Cell) -> Task {
        Task {
            k: 0,
            i,
            j,
            pair: CellPair {
                a,
                b,
                depth: 1,
                fresh: true,
            },
            open: Open {
                below: true,
                above: false,
            },
        }
    }

    /// The first use of the boundary's first edge whose row has a closed
    /// form: a meridian of the lune.
    fn meridian(b: &mut Boundary) -> &mut Use {
        b.edges
            .iter_mut()
            .flat_map(|e| e.uses.iter_mut())
            .find(|us| us.curve.is_some() && us.image.is_some())
            .expect("a meridian read by its closed form")
    }

    /// The canonical sheet's slack at the poles.
    fn slack() -> f64 {
        few_ulps(TAU)
    }

    /// **A cell holding its face only at the pole is read as the pole,
    /// and parted from a cell of the other face inside its rectangle.**
    /// The lune's cell `u ∈ [2.5, 2.6]` from the window's south end to
    /// `v = −1.4` lies off the lune but for the pole, and the other
    /// face's cell `[2.5, 2.6] × [−1.45, −1.42]` lies inside its
    /// rectangle: the two cells overlap on the one carrier, so their
    /// whole hulls part along no direction (the control), as on the two
    /// lunes of `the_door_reads_seam_regions_as_tier_3_does`. Read as its
    /// sliver at the south pole, the lune's cell is the pole, `0.12` from
    /// the other cell, and parts at once. A cell reaching both poles
    /// names a sliver at each.
    ///
    /// The reading does not ask the extent's `u`: with the extent widened
    /// past the cell to `u ≤ 3`, as a cut face's hull of its rows can be,
    /// it reads the same, and with the station's door answering "on the
    /// face" it reads nothing, so the station is asked.
    ///
    /// *Breaks if* a sphere cell holding its face only at the pole is
    /// read whole (the pair is then not parted), or its sliver reaches
    /// off the pole, or the reading names slivers without its station.
    #[test]
    fn a_cell_holding_its_face_only_at_the_pole_is_read_as_the_pole_and_parted() {
        let (body, face, other) = lune();
        let band = band();
        let x = window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let y = window_of(
            &body,
            other,
            Which::Second,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        assert!(
            x.cap.is_none() && y.cap.is_none(),
            "faces reaching both poles have whole windows, uncapped"
        );
        let u = (2.5, 2.6);
        let pole = Cell::on(&x, u, (x.v.0, -1.4));
        let inside = Cell::on(&y, u, (-1.45, -1.42));
        let at_the_pole = |read: &Rects| {
            matches!(read.as_deref(), Some(&[(su, (lo, hi))])
                if su == u && lo == pole.v.0 && hi < -FRAC_PI_2 + 1e-12)
        };
        let read = slivers(&x, &x.boundary, pole.u, pole.v);
        assert!(
            at_the_pole(&read),
            "one sliver, at the south pole: {read:?}"
        );
        let mut wide = x.boundary.clone();
        let unmet = wide.unmet.as_mut().map(|h| &mut h.own);
        for extent in [wide.extent.as_mut(), unmet].into_iter().flatten() {
            extent[0].1 = 3.0;
        }
        let widened = slivers(&x, &wide, pole.u, pole.v);
        assert_eq!(widened, read, "the extent's u is not read");
        let on_face = sphere_pole_slivers(&x.surface, &wide, (pole.u, pole.v), |_| false);
        assert!(
            on_face.is_none(),
            "a station on the face reads nothing: {on_face:?}"
        );
        let whole = slivers(&x, &x.boundary, u, x.v);
        assert!(
            whole.as_ref().is_some_and(|w| w.len() == 2),
            "a sliver at each pole: {whole:?}"
        );

        let (ha, hb) = (Hull::of(&x.surface, pole), Hull::of(&y.surface, inside));
        let gap = support_separation((&x.surface, pole, &ha), (&y.surface, inside, &hb));
        assert!(
            gap.is_none_or(|(_, g)| g.hi() <= 0.0),
            "the control: the whole cells part along a direction, {gap:?}, so the row shows \
             nothing"
        );
        let zero = super::Ask::past(0.0);
        assert!(
            parted_on_faces(
                &mut LocalMemo::default(),
                &task(0, 1, pole, inside),
                (&x, &y),
                zero,
                band,
                false,
                &mut |b, p| door(&body, if b { other } else { face }, p),
            ),
            "the lune's cell, read as its pole, parts from the other face's cell"
        );
    }

    /// The window with every joint of its boundary at a pole moved to `n`
    /// floats past the pole's latitude, short of it where `n` is negative:
    /// a rounding a row's value there may land on.
    pub(super) fn poles_rounded<'a>(w: &Window<'a, f64>, n: i32) -> Window<'a, f64> {
        let end = floats(FRAC_PI_2, n);
        let mut w = w.clone();
        let uses = w.boundary.edges.iter_mut().flat_map(|e| &mut e.uses);
        let mut moved = 0;
        for joint in uses.flat_map(|us| us.image.iter_mut().flatten()) {
            let v = joint.y.hi();
            if FRAC_PI_2 - v.abs() < 1e-12 {
                let v = end.copysign(v);
                joint.y = Interval::from_bounds(v, v);
                moved += 1;
            }
        }
        assert_eq!(moved, 4, "the lune's two meridians each end at both poles");
        w
    }

    /// **A cell no taller than the pole joints' rounding is the pole.** The
    /// lune's joints one to eight floats short of each pole's latitude,
    /// and its cell `u ∈ [1, 1.1]`, inside the lune, from the window's end
    /// to the joints' own latitude: it holds the face at the pole alone,
    /// and is its sliver there. (The rows' own boxes run past the pole,
    /// and their fold alone reaches the joints up to four floats short.)
    /// A tall cell beside the lune names its sliver out to that latitude,
    /// so the strip between the joints and the pole is read with it.
    ///
    /// *Breaks if* a joint short of a pole is read as in the band, or the
    /// strip past it is left out of the sliver.
    #[test]
    fn a_cell_at_the_latitude_a_pole_joint_rounds_to_is_the_pole() {
        let (body, face, _) = lune();
        let x = window_of(
            &body,
            face,
            Which::First,
            None,
            &super::PointTies::of(&body),
        )
        .unwrap();
        for n in 1..=8 {
            let short = poles_rounded(&x, -n);
            let joint = floats(FRAC_PI_2, -n);
            for v in [(south_end(), -joint), (joint, north_end())] {
                let read = slivers(&short, &short.boundary, (1.0, 1.1), v);
                assert_eq!(read, Some(vec![((1.0, 1.1), v)]), "{n} floats short, {v:?}");
                let tall = if v.0 < 0.0 { (v.0, -1.4) } else { (1.4, v.1) };
                let read = slivers(&short, &short.boundary, (2.5, 2.6), tall);
                assert!(
                    matches!(read.as_deref(), Some(&[(_, (lo, hi))]) if lo <= v.0 && v.1 <= hi),
                    "{n} floats short, the strip {v:?} in the sliver: {read:?}"
                );
            }
        }
    }

    /// **The injectivity walk on one task**, `(a of w[i], b of w[j])`, at
    /// depth 20 (so nothing above it is asked): whether the walk went on,
    /// its receipt, and whether it queued nothing. The walk's own [`Bound`], as [`Sweep::run`]
    /// builds it for one body under the strict bound.
    pub(super) fn walk_one(
        w: &super::Windows<'_, f64>,
        (i, j): (usize, usize),
        (a, b): (Cell, Cell),
    ) -> (bool, super::CellReceipt, bool) {
        use std::collections::BTreeMap;

        use super::{
            AtRefusal, Bound, Candidate, CellReceipt, ClearanceBound, DischargeWidths, Question,
            RegionMemo, Shared, Sweep, Walk, WindowFaces,
        };
        let (x, y) = (&w.of[i], &w.of[j]);
        let sweep = Sweep {
            bound: ClearanceBound::StrictlyPositive,
            band: band(),
            budgets: super::Budgets {
                max_cell_depth: super::DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 65_536,
                max_decisions: crate::clearance::DEFAULT_MAX_DECISIONS,
            },
        };
        let shared = [Shared::of(&x.boundary, &y.boundary, false)];
        let mut q = Bound {
            sweep: &sweep,
            at_stall: crate::clearance::AtStall::Refuses,
            injective: true,
            shared: &shared,
            at_refusal: AtRefusal::End,
            faces: WindowFaces::of(&w.of, &w.of),
            region: RegionMemo::at(band()),
            one_list: false,
            locals: LocalMemo::default(),
            across: BTreeMap::new(),
            cornered: 0,
            widths: DischargeWidths::empty(),
            lower_refusal: None,
            at_depth: super::AtDepth::default(),
            upper_refusal: None,
            violation: None,
            side_change: None,
            within: None,
            box_dependent: core::cell::Cell::new(None),
            verify: |_: Candidate<'_, '_, f64>| Err::<(), _>("unasked".to_owned()),
        };
        let mut walk = Walk {
            budgets: sweep.budgets,
            receipt: CellReceipt {
                candidates: 1,
                ..CellReceipt::default()
            },
            left: 0,
            next: Vec::new(),
            decisions_at_start: 0,
            fine: None,
            over_pairs: false,
        };
        let mut t = task(i, j, a, b);
        t.pair.depth = 20;
        let went_on = q.pair(&mut walk, t, x, y).is_continue();
        (went_on, walk.receipt, walk.next.is_empty())
    }

    /// **The two lunes' pair at the budget is discharged by the walk.**
    /// The cells `the_door_reads_seam_regions_as_tier_3_does`'s union
    /// refused on, on the lune sheet: the lune's cell
    /// `u ∈ [2.63845, 2.64458]` from the window's south end to
    /// `v = −1.56466`, holding the lune only at the pole, and the rest of
    /// the sphere's cell over the same `u` at `v ∈ [−1.56773, −1.56466]`,
    /// inside its rectangle, `3.07e-3` off the pole and holding nothing
    /// shared. Asked of the injectivity walk as one task, the pair is
    /// settled with nothing split; the cells overlap on the one carrier,
    /// so read whole the pair splits, at every depth.
    ///
    /// *Breaks if* the walk reads the lune's cell whole on its distance
    /// path.
    #[test]
    fn the_two_lunes_pair_at_the_budget_is_discharged_unsplit() {
        use super::Side;
        let (body, face, other) = lune();
        let w = Side {
            body: &body,
            faces: vec![face, other],
        }
        .windows(Which::First)
        .unwrap();
        let at = |f| w.of.iter().position(|w| w.face == f).unwrap();
        let (i, j) = (at(face), at(other));
        let (x, y) = (&w.of[i], &w.of[j]);
        let u = (2.63845, 2.64458);
        let pole = Cell::on(x, u, (x.v.0, -1.56466));
        let near = Cell::on(y, u, (-1.56773, -1.56466));
        let (went_on, r, queued_none) = walk_one(&w, (i, j), (pole, near));
        assert!(went_on, "the walk goes on");
        assert!(
            r.splits == 0 && queued_none && r.discharged + r.outside >= 1,
            "settled unsplit: {r:?}"
        );
    }

    /// **A pole cell the face holds off the pole is read whole.**
    /// - The lune's cell `u ∈ [1.85, 2.25]` from the south end to
    ///   `v = −1.4` straddles the meridian `u = 1.9`, so the lune holds a
    ///   strip of it beside the pole, though the cell's station,
    ///   `u = 2.05`, is off the lune: the meridian's row meets the
    ///   cell's band. No sliver is named, and against the lune's own cell
    ///   `[1.86, 1.89] × [−1.45, −1.42]`, inside it, the pair is not
    ///   parted (their faces meet there).
    /// - The lune's cell `u ∈ [1.0, 1.1]` to the pole meets no row, and
    ///   its station is on the lune.
    /// - A cell across the seam reaching the meridian's copy a turn on is
    ///   read whole too, and one a little short of that copy is read.
    ///
    /// *Breaks if* the reading names slivers without the meridians' rows
    /// read clear of the band, or without its station off the face: one
    /// of these cells is then read as its pole, the straddling one parted
    /// from a cell its face holds.
    #[test]
    fn a_pole_cell_its_face_holds_off_the_pole_is_read_whole() {
        let (body, face, _) = lune();
        let band = band();
        let x = window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let straddle = Cell::on(&x, (1.85, 2.25), (x.v.0, -1.4));
        let inner = Cell::on(&x, (1.86, 1.89), (-1.45, -1.42));
        let read = slivers(&x, &x.boundary, straddle.u, straddle.v);
        assert!(read.is_none(), "the lune reaches into the cell: {read:?}");
        let zero = super::Ask::past(0.0);
        assert!(
            !parted_on_faces(
                &mut LocalMemo::default(),
                &task(0, 0, straddle, inner),
                (&x, &x),
                zero,
                band,
                false,
                &mut |_, p| door(&body, face, p),
            ),
            "the straddling cell holds the inner cell's points of the face"
        );
        let read = slivers(&x, &x.boundary, (1.0, 1.1), (x.v.0, -1.4));
        assert!(read.is_none(), "the lune holds the cell: {read:?}");
        let across = |u| slivers(&x, &x.boundary, u, (x.v.0, -1.4));
        assert!(
            across((6.0, 6.7)).is_none(),
            "a cell reaching the meridian's copy a turn on, at 0.3 + τ"
        );
        assert!(
            across((6.0, 6.5)).is_some(),
            "a cell short of every copy is read"
        );
    }

    /// **A cell one latitude tall is read by its latitude.** The lune's
    /// cells `u ∈ [1.0, 1.1]` at one latitude `4` to `100` ulps off
    /// either pole hold the lune there, and are read whole, or, within
    /// the twin latitudes' fold of the pole, as the sliver the cell lies
    /// in; never vacant. (Their stations lie within the band of the pole
    /// vertex, where the point door does not place them off the face.)
    ///
    /// *Breaks if* a cell with no height between the slivers is read as
    /// having no band: the lune's cells are then vacant.
    #[test]
    fn a_cell_one_latitude_tall_is_read_by_its_latitude() {
        let (body, face, _) = lune();
        let x = window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        for k in [4, 8, 16, 32, 64, 100] {
            for pole in [-FRAC_PI_2, FRAC_PI_2] {
                let lat = (0..k).fold(pole, |x: f64, _| {
                    if pole < 0.0 {
                        x.next_up()
                    } else {
                        x.next_down()
                    }
                });
                let cell = ((1.0, 1.1), (lat, lat));
                let on = slivers(&x, &x.boundary, cell.0, cell.1);
                assert!(
                    on.is_none() || on == Some(vec![cell]),
                    "{k} ulps off {pole}: the lune is there, so the cell is read whole or as \
                     the sliver it lies in: {on:?}"
                );
            }
        }
    }

    /// **Every arm of the boundary's reading is asked.** On the lune's
    /// cell at the south pole that reads one sliver
    /// (`u ∈ [2.5, 2.6]` to `v = −1.4`), a boundary changed in one use
    /// reads nothing:
    /// - a joint box moved into the cell's band, the row left;
    /// - the meridian's row read as a latitude line in the band;
    /// - the meridian's row not read at all (no closed form, no line),
    ///   and read only as its held `u`, which states no latitude;
    ///
    /// and at the north pole cell `[2.5, 2.6] × [1.4, …]`:
    /// - a joint box past the pole by `0.37` (the latitude `1.94`, a row
    ///   lifted through the pole onto the twin sheet, whose point at
    ///   `(u + π, π − v)` is in the band) is off the canonical sheet;
    /// - a joint box past the pole by half the sheet's slack is read, and
    ///   its twin latitude moves the sliver's low end down to it.
    ///
    /// *Breaks if* any arm of the reading is dropped: joints, latitude
    /// lines, unread rows, the canonical sheet or the twin latitudes.
    #[test]
    fn every_arm_of_the_boundarys_reading_is_asked() {
        let (body, face, _) = lune();
        let x = window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let at = Interval::from_f64;
        let u = (2.5, 2.6);
        let south = (x.v.0, -1.4);
        assert!(
            slivers(&x, &x.boundary, u, south).is_some(),
            "the cell reads"
        );
        let changed = |change: &dyn Fn(&mut Use)| {
            let mut b = x.boundary.clone();
            change(meridian(&mut b));
            b
        };
        let joint = changed(&|us| {
            let ends = us.image.unwrap();
            us.image = Some([Point2::new(at(2.55), at(-1.45)), ends[1]]);
        });
        let read = slivers(&x, &joint, u, south);
        assert!(read.is_none(), "a joint box in the band: {read:?}");
        let latitude = changed(&|us| {
            us.curve = None;
            us.iso = Some(Iso {
                held: Axis::V,
                at: at(-1.45),
                full: false,
            });
        });
        let read = slivers(&x, &latitude, u, south);
        assert!(read.is_none(), "a latitude line in the band: {read:?}");
        let unread = changed(&|us| {
            us.curve = None;
            us.iso = None;
        });
        let read = slivers(&x, &unread, u, south);
        assert!(read.is_none(), "an unread row: {read:?}");
        let held = changed(&|us| {
            us.curve = None;
            us.iso = Some(Iso {
                held: Axis::U,
                at: at(0.3),
                full: false,
            });
        });
        let read = slivers(&x, &held, u, south);
        assert!(read.is_none(), "a meridian read as its u alone: {read:?}");

        let north = (1.4, x.v.1);
        let n_hi = (Interval::pi() * at(0.5)).hi();
        let base = slivers(&x, &x.boundary, u, north);
        assert!(
            matches!(base.as_deref(), Some(&[(_, (lo, _))]) if lo > 1.57),
            "the north cell reads its sliver: {base:?}"
        );
        let past = |lat: f64| {
            changed(&|us| {
                let ends = us.image.unwrap();
                let end = if ends[0].y.hi() > 0.0 { 0 } else { 1 };
                let mut ends = ends;
                ends[end] = Point2::new(ends[end].x, at(lat));
                us.image = Some(ends);
            })
        };
        let read = slivers(&x, &past(1.94), u, north);
        assert!(read.is_none(), "a box on the twin sheet: {read:?}");
        let lat = n_hi + 0.5 * slack();
        let twin = (Interval::pi() - at(lat)).lo();
        let read = slivers(&x, &past(lat), u, north);
        assert!(
            matches!(read.as_deref(), Some(&[(_, (lo, _))]) if lo <= twin),
            "the sliver reaches down to the twin latitude {twin}: {read:?}"
        );
    }

    /// **The memo keys a cell by its side and window, and a capped cell
    /// is not read.** The lune's pole cell reads one sliver; the same
    /// rectangle of the other face, which holds it, reads none, through
    /// one memo; and the lune's cell capped reads none.
    ///
    /// *Breaks if* the memo answers one face's cell for another's of the
    /// same rectangle, or a capped cell, whose enclosure holds a cap that
    /// is none of its image's points, is read as its slivers.
    #[test]
    fn the_memo_keys_the_side_and_a_capped_cell_is_not_read() {
        let (body, face, other) = lune();
        let x = window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let y = window_of(
            &body,
            other,
            Which::Second,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let rect = ((2.5, 2.6), (x.v.0, -1.4));
        let (a, b) = (Cell::on(&x, rect.0, rect.1), Cell::on(&y, rect.0, rect.1));
        let mut memo = LocalMemo::default();
        let body = &body;
        let on = |f| move |p| off(body, f, p);
        assert!(
            memo.poles(false, 0, &x, a, on(face)).is_some(),
            "the lune's cell reads"
        );
        assert!(
            memo.poles(true, 1, &y, b, on(other)).is_none(),
            "the other face's cell, through the same memo, reads none"
        );
        let capped = Cell { capped: true, ..a };
        assert!(
            LocalMemo::default()
                .poles(false, 0, &x, capped, on(face))
                .is_none(),
            "a capped cell reads none"
        );
    }

    /// **No face point of a read cell lies off its slivers**, on lunes
    /// charted about axes tilted `0`, `1e-3`, `0.05`, `0.3` and `0.5`
    /// from their own (both faces; at a tilt the rows are no coordinate
    /// lines and the chart's poles lie in the rest of the sphere), a zone
    /// between the latitudes `±0.5236` and a cap corner above `0.5236`.
    /// The sphere is charted from `x̂` about the tilted axis.
    /// Each cell of a grid at either pole is read, and each read cell
    /// sampled on a `4 × 4` grid off its slivers: the face's point door
    /// places every sample off the face. Each fixture reads some cell,
    /// and the lunes hold cells whose station is off the face while the
    /// face reaches into the band, which only the rows read whole.
    ///
    /// *Breaks if* a cell is read as its slivers while its face holds a
    /// point of its band: a row of any kind or a joint read clear of a
    /// band it meets, a face on the far side of a loop that does not wind
    /// the chart's axis read by the loop's bounded side.
    #[test]
    fn no_face_point_of_a_read_cell_lies_off_its_slivers() {
        let tol = Tol::witness();
        // Each fixture, and whether it must read some cell: at the two
        // least tilts the lune's own vertex lies within `0.05` of a chart
        // pole, and its rows' piece boxes there span the pole cells.
        let mut fixtures: Vec<(String, crate::Body<f64>, Vec<crate::FaceKey>, bool)> = Vec::new();
        for tilt in [0.0, 1e-3, 0.05, 0.3, 0.5] {
            let (body, face, other) = lune_tilted(tilt);
            let label = format!("lune at tilt {tilt}");
            fixtures.push((label, body, vec![face, other], tilt == 0.0 || tilt >= 0.3));
        }
        let (zone, zf) =
            crate::boxes::sphere_rect_rows::sphere_zone_sheet((0.3, 1.9), (-0.5, 0.5), tol);
        fixtures.push(("zone".to_owned(), zone, vec![zf], true));
        let (cap, cf) = crate::boxes::sphere_rect_rows::sphere_pole_sheet((0.3, 1.9), 0.5, tol);
        fixtures.push(("cap corner".to_owned(), cap, vec![cf], true));
        let heights = [-1.55, -1.2, -0.6, -0.4, 0.4, 0.6, 1.2, 1.55];
        let mut decisive = 0;
        for (label, body, faces, must) in &fixtures {
            let mut reads = 0;
            for &f in faces {
                let w = window_of(
                    body,
                    f,
                    Which::First,
                    None,
                    &crate::clearance::PointTies::of(body),
                )
                .unwrap();
                let at = |p| station_region(body, f, p, band());
                for i in 0..24 {
                    let u = (TAU * f64::from(i) / 24.0, TAU * f64::from(i + 1) / 24.0);
                    for h in heights {
                        let v = if h < 0.0 {
                            (south_end(), h)
                        } else {
                            (h, north_end())
                        };
                        let read = slivers(&w, &w.boundary, u, v);
                        let samples = (0..16).map(|s| {
                            let (a, b) = (f64::from(s % 4) + 0.5, f64::from(s / 4) + 0.5);
                            let lat = v.0.max(-FRAC_PI_2)
                                + (v.1.min(FRAC_PI_2) - v.0.max(-FRAC_PI_2)) * b / 4.0;
                            (u.0 + (u.1 - u.0) * a / 4.0, lat)
                        });
                        match &read {
                            Some(rects) => {
                                reads += 1;
                                for p in samples {
                                    let kept = rects.iter().any(|&((u0, u1), (v0, v1))| {
                                        u0 <= p.0 && p.0 <= u1 && v0 <= p.1 && p.1 <= v1
                                    });
                                    let placed = at(p);
                                    assert!(
                                        kept || placed == Some(FaceContainment::Out),
                                        "{label}: the cell {u:?} × {v:?} reads {rects:?}, \
                                         but {p:?} is {placed:?}"
                                    );
                                }
                            }
                            None => {
                                let station = (
                                    geom::mid_param(u.0, u.1),
                                    geom::mid_param(v.0.max(-FRAC_PI_2), v.1.min(FRAC_PI_2)),
                                );
                                if at(station) == Some(FaceContainment::Out)
                                    && samples
                                        .into_iter()
                                        .any(|p| at(p) == Some(FaceContainment::In))
                                {
                                    decisive += 1;
                                }
                            }
                        }
                    }
                }
            }
            assert!(reads > 0 || !must, "{label}: some cell reads");
        }
        assert!(
            decisive > 0,
            "some cell's station is off its face while the face reaches its band"
        );
    }

    /// **The cap corner's cell from the south pole to above its rim is
    /// read whole**: the face above `v ≈ 0.5236` over `u ∈ [0.3, 1.9]`
    /// holds the cell `[1.0, 1.1] × [−π/2, 0.6]` between its rim and
    /// `0.6`, though the cell's station, at `v ≈ −0.485`, is off it; the
    /// rim's latitude row meets the band. The cell to `0.4` reads its
    /// sliver at the south pole.
    ///
    /// *Breaks if* a latitude row is read clear of a band it lies in.
    #[test]
    fn the_cap_corners_cell_above_its_rim_is_read_whole() {
        let (body, face) =
            crate::boxes::sphere_rect_rows::sphere_pole_sheet((0.3, 1.9), 0.5, Tol::witness());
        let w = window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let above = slivers(&w, &w.boundary, (1.0, 1.1), (south_end(), 0.6));
        assert!(above.is_none(), "the rim is in the band: {above:?}");
        let below = slivers(&w, &w.boundary, (1.0, 1.1), (south_end(), 0.4));
        assert!(
            matches!(below.as_deref(), Some(&[_])),
            "below the rim, the south sliver: {below:?}"
        );
    }
}

/// **Two faces on one sphere record are read as one chart**
/// ([`one_sphere`], [`injective::one_sphere_meets_on_shared`]): the lune
/// sheet's two faces, the lune `u ∈ [0.3, 1.9]` and the rest of the
/// sphere, sharing both meridians and both poles.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod one_chart_rows {
    use core::f64::consts::{FRAC_PI_2, TAU};

    use geom::{Frame, Surface};
    use geom_core::interval::Interval;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Point3, Tol, Vec3};

    use super::pole_part_rows::{
        band, door, lune, lune_tilted, off, poles_rounded, south_end, task, two_sided, walk_one,
    };
    use super::{
        Cell, CellReceipt, LocalMemo, Side, Which, Window, Windows, injective, one_sphere,
        window_of,
    };
    use crate::FaceContainment;
    use crate::boxes::sphere_rect_rows::sphere_lune_sheet_on;
    use crate::injective::{Axis, Iso};

    /// Whether [`one_sphere`] reads the pair `(a of x, b of y)` as
    /// meeting only on what the faces share, the stations placed by
    /// `place(side_b, p)`.
    fn read(
        x: &Window<'_, f64>,
        y: &Window<'_, f64>,
        (a, b): (Cell, Cell),
        place: &mut dyn FnMut(bool, (f64, f64)) -> Option<FaceContainment>,
    ) -> bool {
        one_sphere(
            &mut LocalMemo::default(),
            &task(0, 1, a, b),
            (x, y),
            band(),
            place,
        )
    }

    /// The lune sheet's two faces' windows, and the two windows' indices.
    fn sides(
        body: &crate::Body<f64>,
        (fx, fy): (crate::FaceKey, crate::FaceKey),
    ) -> (Windows<'_, f64>, (usize, usize)) {
        let w = Side {
            body,
            faces: vec![fx, fy],
        }
        .windows(Which::First)
        .unwrap();
        let at = |f| w.of.iter().position(|w| w.face == f).unwrap();
        let ij = (at(fx), at(fy));
        (w, ij)
    }

    /// The lune's cell `[1.85, 1.95] × [−0.5, −0.4]` and the rest's cell
    /// `[1.88, 1.92] × [−0.48, −0.44]`, inside it: both straddle the
    /// meridian `u = 1.9`, across which the two faces continue each other.
    fn meridian_cells(x: &Window<'_, f64>, y: &Window<'_, f64>) -> (Cell, Cell) {
        meridian_cells_turned(x, y, 0.0)
    }

    /// [`meridian_cells`] in a chart whose `u` is measured from the
    /// azimuth `turn`.
    fn meridian_cells_turned(x: &Window<'_, f64>, y: &Window<'_, f64>, turn: f64) -> (Cell, Cell) {
        (
            Cell::on(x, (1.85 - turn, 1.95 - turn), (-0.5, -0.4)),
            Cell::on(y, (1.88 - turn, 1.92 - turn), (-0.48, -0.44)),
        )
    }

    /// The two faces' cells at the south pole, `[1.8, 2.0]` and
    /// `[1.85, 2.0]` from the window's south end: both hold the pole and
    /// the meridian `u = 1.9` into it, so no plane parts them and the
    /// departure splits them.
    fn pole_cells(x: &Window<'_, f64>, y: &Window<'_, f64>) -> (Cell, Cell) {
        (
            Cell::on(x, (1.8, 2.0), (south_end(), -1.4)),
            Cell::on(y, (1.85, 2.0), (south_end(), -1.45)),
        )
    }

    /// Whether every datum of the sphere `surface` is one point.
    fn is_one_point(surface: &Surface<Interval>) -> bool {
        let Surface::Sphere { frame, radius } = surface else {
            panic!("a sphere's window holds a sphere: {surface:?}");
        };
        let (o, a, r) = (frame.origin(), frame.axis(), frame.u_ref());
        [o.x, o.y, o.z, a.x, a.y, a.z, r.x, r.y, r.z, radius.get()]
            .into_iter()
            .all(|x| x.lo() == x.hi())
    }

    /// The walk on the pair at the shared pole ([`pole_cells`]), each
    /// window given empty tier-3 facts where `facts`.
    fn walk_at_the_pole(facts: bool) -> (bool, CellReceipt) {
        let (body, face, other) = lune();
        let (mut w, (i, j)) = sides(&body, (face, other));
        if facts {
            for window in &mut w.of {
                window.boundary.facts = Some(crate::injective::Facts::default());
            }
        }
        let cells = pole_cells(&w.of[i], &w.of[j]);
        let (went_on, r, _) = walk_one(&w, (i, j), cells);
        (went_on, r)
    }

    /// **A meridian pair of the two faces is read, and so is a pair at
    /// the pole they share.**
    /// - The meridian cells ([`meridian_cells`]): each column beside the
    ///   meridian holds one face only.
    /// - The two faces' cells at the south pole ([`pole_cells`]) both
    ///   hold the pole and the meridian into it.
    ///
    /// *Breaks if* two faces on one sphere record across a shared
    /// meridian, or at a shared pole, are not read through their one chart.
    #[test]
    fn a_meridian_pair_of_two_faces_on_one_sphere_is_read() {
        let (body, face, other) = lune();
        let x = window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let y = window_of(
            &body,
            other,
            Which::Second,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let mut place = |b: bool, p| door(&body, if b { other } else { face }, p);
        assert!(
            read(&x, &y, meridian_cells(&x, &y), &mut place),
            "the meridian pair"
        );
        assert!(
            read(&x, &y, pole_cells(&x, &y), &mut place),
            "the pair at the shared pole"
        );
    }

    /// **One record is read whatever its lift**, on the meridian pair:
    /// the unit sphere charted with its `u` from the azimuth `0.4`, so
    /// its frame's `u_ref` is no axis and lifts to no point. Two lifts
    /// that are no point are never read bit for bit as one value, so
    /// nothing but the record ties the two faces here.
    ///
    /// *Breaks if* the reading compares the two carriers' values, beside
    /// the record or instead of it.
    #[test]
    fn one_record_whose_lift_is_no_point_is_read() {
        let tol = Tol::witness();
        let turn = 0.4_f64;
        let frame = Frame::new(
            Point3::origin(),
            Vec3::unit_z(),
            Vec3::new(turn.cos(), turn.sin(), 0.0),
        );
        let (body, face, other) = two_sided(sphere_lune_sheet_on(frame, (0.3, 1.9), tol));
        let x = window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let y = window_of(
            &body,
            other,
            Which::Second,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        assert!(!is_one_point(&x.surface), "the premise: {:?}", x.surface);
        let mut place = |b: bool, p| door(&body, if b { other } else { face }, p);
        let cells = meridian_cells_turned(&x, &y, turn);
        assert!(read(&x, &y, cells, &mut place), "a turned chart");
    }

    /// **A window read through a motion is not read**, on the meridian
    /// pair: either face's window placed, or both. The motion slides the
    /// sphere, so with one face placed the two are on two spheres, though
    /// they wear one record; unplaced, the pair is read.
    ///
    /// *Breaks if* the reading takes one record for one carrier where a
    /// window holds it moved.
    #[test]
    fn a_window_read_through_a_motion_is_not_read() {
        let (body, face, other) = lune();
        let slide = geom_core::RigidMotion::translation(Vec3::new(0.25, 0.0, 0.0)).unwrap();
        let asked = |at_x, at_y| {
            let x = window_of(
                &body,
                face,
                Which::First,
                at_x,
                &crate::clearance::PointTies::of(&body),
            )
            .unwrap();
            let y = window_of(
                &body,
                other,
                Which::Second,
                at_y,
                &crate::clearance::PointTies::of(&body),
            )
            .unwrap();
            let mut place = |b: bool, p| door(&body, if b { other } else { face }, p);
            read(&x, &y, meridian_cells(&x, &y), &mut place)
        };
        assert!(asked(None, None), "the control: neither placed");
        assert!(!asked(Some(&slide), None), "the lune placed");
        assert!(!asked(None, Some(&slide)), "the rest placed");
        assert!(!asked(Some(&slide), Some(&slide)), "both placed");
    }

    /// **The pair at a pole the two faces share is read whichever way its
    /// joints round.** The two faces' cells `[1.8, 2.0]` and `[1.85, 2.0]`
    /// at each pole, the two faces' joints there each two floats short of
    /// the pole's latitude to one past it. A second copy of the lune in
    /// the rest's place, its joints rounded alike, overlaps the lune at
    /// the pole, and is not read.
    ///
    /// *Breaks if* a joint short of a pole is read as in the band, where
    /// its box over the face's whole `u` crosses the cells, or if a column
    /// at the pole is not shown off one face.
    #[test]
    fn a_pair_at_a_shared_pole_is_read_whichever_way_its_joints_round() {
        let (body, face, other) = lune();
        let x = window_of(
            &body,
            face,
            Which::First,
            None,
            &super::PointTies::of(&body),
        )
        .unwrap();
        let y = window_of(
            &body,
            other,
            Which::Second,
            None,
            &super::PointTies::of(&body),
        )
        .unwrap();
        let mut place = |b: bool, p| door(&body, if b { other } else { face }, p);
        let mut as_lune = |_: bool, p| door(&body, face, p);
        for (na, nb) in (-2..=1).flat_map(|na| (-2..=1).map(move |nb| (na, nb))) {
            let (x, y) = (poles_rounded(&x, na), poles_rounded(&y, nb));
            let mut twin = poles_rounded(&x, nb);
            twin.face = other;
            for (va, vb) in [
                ((south_end(), -1.4), (south_end(), -1.45)),
                ((1.4, -south_end()), (1.45, -south_end())),
            ] {
                let cells = |y| (Cell::on(&x, (1.8, 2.0), va), Cell::on(y, (1.85, 2.0), vb));
                let what = format!("the joints {na} and {nb} floats past the pole, {va:?}");
                assert!(read(&x, &y, cells(&y), &mut place), "{what}");
                assert!(
                    !read(&x, &twin, cells(&twin), &mut as_lune),
                    "{what}, two copies of the lune"
                );
            }
        }
    }

    /// **The walk certifies the pair at the shared pole unsplit, on the
    /// touching path.** The pole cells ([`pole_cells`]) asked of the
    /// injectivity walk as one task: the departure splits them, and the
    /// one-chart reading certifies them, nothing split. That the
    /// departure splits them is
    /// [`two_records_of_equal_values_are_not_read`]'s to show.
    ///
    /// The walk runs with empty tier-3 facts (`Facts::default()`) on each
    /// window: the departure refuses a face with none read
    /// (`Unsupported`), and the sheet does not pass tier 3, whose
    /// adjacency check fails on the meridians described as the sphere cut
    /// by a plane. Empty facts are those of a face tier 3 kept nothing on.
    ///
    /// *Breaks if* the touching path does not read a pair the departure
    /// splits through the one chart.
    #[test]
    fn the_walk_certifies_the_pair_at_the_shared_pole_unsplit() {
        let (went_on, r) = walk_at_the_pole(true);
        assert!(went_on, "the walk goes on");
        assert!(
            r.splits == 0 && r.certified == 1,
            "certified unsplit: {r:?}"
        );
    }

    /// **The departure's refusal stands.** The pair at the pole with no
    /// tier-3 facts on its windows: the departure refuses it
    /// (`Unsupported`), and the one-chart reading, which would read it,
    /// is not asked.
    ///
    /// *Breaks if* the one-chart reading overrides an outcome other than
    /// a split.
    #[test]
    fn the_departures_refusal_stands() {
        let (_, r) = walk_at_the_pole(false);
        assert!(
            r.refused == 1 && r.certified == 0,
            "refused, not certified: {r:?}"
        );
    }

    /// **On the distance path, the one-chart reading parts a pair no
    /// other arm does.** The lune's cell `[1.85, 2.2] × [−0.5, −0.4]`
    /// straddles the meridian `u = 1.9`, and the rest's cell
    /// `[2.1, 2.15] × [−0.47, −0.43]`, inside it, lies `0.2` east of the
    /// meridian, its ball clear of every shared edge and vertex: the pair
    /// does not touch, and the cells overlap on the carrier. Asked of the
    /// walk as one task, it is discharged with nothing split.
    ///
    /// *Breaks if* the distance path does not read two faces on one
    /// sphere record through their one chart.
    #[test]
    fn the_distance_path_reads_the_one_chart() {
        let (body, face, other) = lune();
        let (w, (i, j)) = sides(&body, (face, other));
        let cells = (
            Cell::on(&w.of[i], (1.85, 2.2), (-0.5, -0.4)),
            Cell::on(&w.of[j], (2.1, 2.15), (-0.47, -0.43)),
        );
        let (went_on, r, queued_none) = walk_one(&w, (i, j), cells);
        assert!(went_on, "the walk goes on");
        assert!(
            r.splits == 0 && queued_none && r.discharged == 1 && r.certified == 0,
            "discharged unsplit: {r:?}"
        );
    }

    /// **A column beside a shared meridian near the shared pole is placed
    /// off a face by the chart.** The rest's cell `[1.9, w]`, `w` 1.2e-5
    /// east of the meridian `u = 1.9`, from the window's south end to a
    /// latitude `d` above the pole, holding the pole; and the lune's cell
    /// `[w, w + 6e-6]` over `d ± 1.5e-6·d/4.5e-6`, off the lune. The cells
    /// meet along `u = w`, the one column, whose station lies about
    /// `d·1.2e-5 = ε/16` from the meridian, within the band, so the
    /// lune's point door does not place it; the lune's chart does, and the
    /// pair is read. `d` is set by ε, so the station is within the band at
    /// every ε.
    ///
    /// *Breaks if* a column within the band of a shared meridian, but
    /// apart from it in the chart, is not placed off a face by the chart.
    #[test]
    fn a_column_beside_a_shared_meridian_near_the_pole_is_placed_by_the_chart() {
        let (body, face, other) = lune();
        let x = window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let y = window_of(
            &body,
            other,
            Which::Second,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let du = 1.2e-5;
        let d = geom_core::Tol::witness().eps() / (16.0 * du);
        let w = 1.9 + du;
        let lat = -FRAC_PI_2 + d;
        let (lo, hi) = (lat - d / 3.0, lat + d / 3.0);
        let cells = (
            Cell::on(&x, (w, w + du / 2.0), (lo, hi)),
            Cell::on(&y, (1.9, w), (south_end(), hi)),
        );
        let station = (w, geom_core::mid_param(lo, hi));
        let placed = door(&body, face, station);
        assert!(
            !matches!(placed, Some(FaceContainment::Out | FaceContainment::In)),
            "the lune's door places the station neither off it nor on it: {placed:?}"
        );
        let chain = crate::injective::sphere_chain(&x.boundary).expect("the lune's chain");
        assert!(
            chain.places_off(station),
            "the lune's chart places the station off it"
        );
        let mut place = |b: bool, p| door(&body, if b { other } else { face }, p);
        assert!(read(&x, &y, cells, &mut place), "the pair is read");
    }

    /// **The chart places a station off a face by the ray parity over its
    /// outer loop's boxes, in every whole-turn copy.**
    /// - On the lune `u ∈ [0.3, 1.9]`, at `v = −0.45`: the stations at
    ///   `u = 1.0`, and a turn on and back, lie in it and are not placed
    ///   off it; those at `2.5`, a turn on and back, and `−0.5` are.
    /// - The lune's chain read with its face's sense turned: its loop then
    ///   runs against the sense, and no station is placed off it.
    ///
    /// *Breaks if* a parity is read flipped, a copy is not read, or a
    /// loop running against its face's sense is read.
    #[test]
    fn the_chart_places_a_station_by_ray_parity() {
        let (body, face, _) = lune();
        let x = window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let chain = crate::injective::sphere_chain(&x.boundary).expect("the lune's chain");
        let off = |u: f64| chain.places_off((u, -0.45));
        for u in [1.0, 1.0 + TAU, 1.0 - TAU] {
            assert!(!off(u), "u = {u} lies in a copy of the lune");
        }
        for u in [2.5, 2.5 + TAU, 2.5 - TAU, -0.5] {
            assert!(off(u), "u = {u} lies in no copy of the lune");
        }
        let mut turned = x.boundary.clone();
        turned.sense = !turned.sense;
        let against = crate::injective::sphere_chain(&turned).expect("the turned chain");
        assert!(
            !against.places_off((2.5, -0.45)),
            "a loop running against its face's sense"
        );
    }

    /// **A station on the edge of a row's box is not placed.** The
    /// meridian `u = 1.9` at `v = −0.45`, as each face's chain reads it
    /// (its coordinate line, or its closed form's piece boxes, on
    /// whichever copy of the chart the face's lift puts it): a station
    /// at the east end of the boxes there is not placed off the face, the
    /// lune's or the rest's; one an ulp east of the lune's is placed off
    /// the lune.
    ///
    /// *Breaks if* a box's edge is read as clear of a station on it.
    #[test]
    fn a_station_on_a_rows_box_edge_is_not_placed() {
        let (body, face, other) = lune();
        let x = window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let y = window_of(
            &body,
            other,
            Which::Second,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let east = |chain: &crate::injective::SphereChain| {
            chain
                .boxes()
                .into_iter()
                .map(|(r, _)| r)
                .filter(|&((u0, u1), (v0, v1))| {
                    let near = |u: f64| ((u - 1.9) - ((u - 1.9) / TAU).round() * TAU).abs() < 1e-3;
                    near(u0) && near(u1) && v0 <= -0.45 && -0.45 <= v1
                })
                .map(|((_, u1), _)| u1)
                .reduce(f64::max)
                .expect("the meridian u = 1.9 at v = -0.45")
        };
        for w in [&x, &y] {
            let chain = crate::injective::sphere_chain(&w.boundary).expect("a chain");
            assert!(
                !chain.places_off((east(&chain), -0.45)),
                "on the box's east edge, {:?}",
                w.face
            );
        }
        let chain = crate::injective::sphere_chain(&x.boundary).expect("the lune's chain");
        assert!(
            chain.places_off((east(&chain).next_up(), -0.45)),
            "an ulp east of the lune's boxes"
        );
    }

    /// **A station its door does not decide is placed by its own face's
    /// chart.** Cells of both faces beside the meridian `u = 1.9`, no row
    /// in them, so the one column between them; the door says one face
    /// holds its station and does not decide the other, so the pair is
    /// read exactly where the other face's chart places it off.
    /// - `u ∈ [1.95, 2.0]`, in the rest: the lune's chart does.
    /// - `u ∈ [1.7, 1.8]`, in the lune: the rest's chart does.
    ///
    /// *Breaks if* a face's station is read against the other face's
    /// chart.
    #[test]
    fn a_station_is_placed_by_its_own_faces_chart() {
        let (body, face, other) = lune();
        let x = window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let y = window_of(
            &body,
            other,
            Which::Second,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        for (u, holds_b, what) in [
            ((1.95, 2.0), true, "off the lune, by the lune's chart"),
            ((1.7, 1.8), false, "off the rest, by the rest's chart"),
        ] {
            let v = (-0.5, -0.4);
            let cells = (Cell::on(&x, u, v), Cell::on(&y, u, v));
            let mut place = |b: bool, _| (b == holds_b).then_some(FaceContainment::In);
            assert!(read(&x, &y, cells, &mut place), "{what}");
        }
    }

    /// **Beside a curved row the chart places a station once the row's
    /// boxes are halved clear of it, whichever way the loop runs the row,
    /// and never one the door holds in the face.** The lune charted 0.3
    /// and 1 off its own axis, its rows closed forms read as piece boxes.
    /// The stations are the four corners, a tenth in, of every fourth
    /// piece's box: each lies in the box, so only halving clears it, and
    /// two of the four lie across the row from the other two.
    /// - The lune's loop runs its rows backward, and some of its stations
    ///   are placed.
    /// - The lune as a face of the other sense, its loop walked the other
    ///   way, runs them forward, and some are again.
    /// - The rest of the sphere, the unbounded side of its loop in such a
    ///   chart, has none placed.
    ///
    /// *Breaks if* a piece is not halved, its halves or a backward row's
    /// pieces are read out of the loop's order, or a face on the unbounded
    /// side of its loop is read.
    #[test]
    fn beside_a_curved_row_the_chart_places_what_halving_clears() {
        for tilt in [0.3, 1.0] {
            let (body, face, other) = lune_tilted(tilt);
            // How many stations beside a row run backward, and forward, are
            // placed off `f`.
            let placed = |f, boundary| {
                let chain = crate::injective::sphere_chain(boundary).expect("a chain");
                let mut placed = [0usize; 2];
                let pieces = chain.boxes().into_iter().filter_map(|(r, p)| Some((r, p?)));
                for (((u0, u1), (v0, v1)), plus) in pieces.step_by(4) {
                    for (s, t) in [(0.1, 0.1), (0.9, 0.1), (0.1, 0.9), (0.9, 0.9)] {
                        let q = (u0 + (u1 - u0) * s, v0 + (v1 - v0) * t);
                        if chain.places_off(q) {
                            placed[usize::from(plus)] += 1;
                            assert_ne!(
                                door(&body, f, q),
                                Some(FaceContainment::In),
                                "tilt {tilt}, {f:?}: {q:?} is in the face"
                            );
                        }
                    }
                }
                placed
            };
            let own = window_of(
                &body,
                face,
                Which::First,
                None,
                &crate::clearance::PointTies::of(&body),
            )
            .unwrap()
            .boundary;
            let mut turned = own.clone();
            turned.sense = !turned.sense;
            let walk = &mut turned.walk.as_mut().expect("the lune's walk").outer;
            walk.reverse();
            for (_, plus) in walk {
                *plus = !*plus;
            }
            for us in turned.edges.iter_mut().flat_map(|e| &mut e.uses) {
                us.plus = !us.plus;
            }
            let (back, forward) = (placed(face, &own), placed(face, &turned));
            assert!(
                back[0] > 0 && back[1] == 0 && forward[0] == 0 && forward[1] > 0,
                "tilt {tilt}: beside rows run back {back:?}, and forward {forward:?}"
            );
            let rest = window_of(
                &body,
                other,
                Which::First,
                None,
                &crate::clearance::PointTies::of(&body),
            )
            .unwrap();
            assert_eq!(
                placed(other, &rest.boundary),
                [0, 0],
                "tilt {tilt}: the rest of the sphere"
            );
        }
    }

    /// **Two faces of one carrier that overlap, or cells the chart folds,
    /// are not read.**
    /// - The rest of the sphere read as a second copy of the lune (its
    ///   boundary and its point door the lune's): the two faces overlap,
    ///   so the column of the lune's side holds both, and the meridian
    ///   pair is not read.
    /// - Every station placed on both faces: no column is shown to hold
    ///   one face only.
    /// - Cells reaching `0.2` past the south pole: the chart folds there
    ///   (`S(u, v) = S(u + π, −π − v)`), off the canonical sheet.
    ///
    /// *Breaks if* the reading certifies a pair without a column shown
    /// off one face, or past a pole.
    #[test]
    fn overlapping_faces_and_a_folded_chart_are_not_read() {
        let (body, face, other) = lune();
        let x = window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let y = window_of(
            &body,
            other,
            Which::Second,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let meridian = meridian_cells(&x, &y);
        let mut twin = x.clone();
        twin.face = other;
        let mut as_lune = |_: bool, p| door(&body, face, p);
        assert!(
            !read(&x, &twin, meridian, &mut as_lune),
            "two copies of the lune overlap"
        );
        assert!(
            !read(&x, &y, meridian, &mut |_, _| Some(FaceContainment::In)),
            "no station off either face"
        );
        let mut place = |b: bool, p| door(&body, if b { other } else { face }, p);
        let folded = (
            Cell::on(&x, (1.85, 1.95), (-FRAC_PI_2 - 0.2, -1.4)),
            Cell::on(&y, (1.88, 1.92), (-FRAC_PI_2 - 0.2, -1.45)),
        );
        assert!(!read(&x, &y, folded, &mut place), "past the pole");
    }

    /// **Two faces on two records are not read, whatever their values**,
    /// on the meridian pair: the rest of the sphere re-charted onto a
    /// second record of the lune's own stored sphere, its rows, edges and
    /// cells as they were. Asked of the walk as one task the pair at the
    /// shared pole is split, neither certified nor refused, where the lune
    /// sheet's one record is certified unsplit
    /// ([`the_walk_certifies_the_pair_at_the_shared_pole_unsplit`]). Back on the one
    /// record the same two faces are read. A clone of the body holds the
    /// same keys and is another body, so a face of it is not read either.
    ///
    /// *Breaks if* the reading is asked of two records, equal values or
    /// not, or a key is compared across two bodies.
    #[test]
    fn two_records_of_equal_values_are_not_read() {
        let (mut body, face, other) = lune();
        let one = body.get_face(face).unwrap().surface;
        let sense = body.get_face(other).unwrap().sense.same_sense();
        let stored = body.face(face).unwrap().surface().unwrap().clone();
        let two = body.add_surface(stored);
        body.rechart_in_place(other, (two, sense));
        let asked = |body: &crate::Body<f64>| {
            let x = window_of(
                body,
                face,
                Which::First,
                None,
                &crate::clearance::PointTies::of(body),
            )
            .unwrap();
            let y = window_of(
                body,
                other,
                Which::Second,
                None,
                &crate::clearance::PointTies::of(body),
            )
            .unwrap();
            let mut place = |b: bool, p| door(body, if b { other } else { face }, p);
            read(&x, &y, meridian_cells(&x, &y), &mut place)
        };
        assert!(!asked(&body), "two records of one sphere's values");

        let (mut w, (i, j)) = sides(&body, (face, other));
        for window in &mut w.of {
            window.boundary.facts = Some(crate::injective::Facts::default());
        }
        let cells = pole_cells(&w.of[i], &w.of[j]);
        let (went_on, r, queued_none) = walk_one(&w, (i, j), cells);
        assert!(
            went_on && !queued_none && r.splits == 1,
            "the walk splits two records' pair: {r:?}"
        );
        assert_eq!(
            (r.certified, r.discharged, r.refused),
            (0, 0, 0),
            "and settles nothing of it: {r:?}"
        );

        body.rechart_in_place(other, (one, sense));
        assert!(asked(&body), "back on the one record");

        let twin = body.clone();
        let x = window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let y = window_of(
            &twin,
            other,
            Which::Second,
            None,
            &crate::clearance::PointTies::of(&twin),
        )
        .unwrap();
        let mut place = |b: bool, p| door(&body, if b { other } else { face }, p);
        assert!(
            !read(&x, &y, meridian_cells(&x, &y), &mut place),
            "one key in two bodies"
        );
    }

    /// **Two faces on one record that is no sphere are not read**: two
    /// sheets of one cylinder record, `u ∈ [0.2, 1.0]` and `[2.0, 3.0]`,
    /// on one cell inside the second. The sphere's argument, asked of
    /// their frontiers and cells alone, would hold (the control).
    ///
    /// *Breaks if* the reading is asked of a record of another kind.
    #[test]
    fn one_record_that_is_no_sphere_is_not_read() {
        let tol = geom_core::Tol::witness();
        let along = geom_brep::FaceSense::ALONG;
        let sheet = crate::test_support_fixtures::unit_cyl_sheet;
        let mut body = crate::Body::<f64>::new();
        let (first, cyl) = sheet(&mut body, None, (0.2, 1.0), (-0.5, 0.5), along, tol);
        let (second, _) = sheet(&mut body, Some(cyl), (2.0, 3.0), (-0.5, 0.5), along, tol);
        crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
        let x = window_of(
            &body,
            first,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let y = window_of(
            &body,
            second,
            Which::Second,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let (u, v) = ((2.4, 2.5), (-0.1, 0.1));
        let mut off_first = |b: bool, _| {
            Some(if b {
                FaceContainment::In
            } else {
                FaceContainment::Out
            })
        };
        let frontier = |w: &Window<'_, f64>| injective::sphere_frontier(&w.boundary).unwrap();
        assert!(
            injective::one_sphere_meets_on_shared(
                (&frontier(&x), &frontier(&y)),
                ((u, v), (u, v)),
                (Interval::from_bounds(1.0, 1.0), band()),
                |b, _| !b,
            ),
            "the control: the chart argument alone holds"
        );
        let cells = (Cell::on(&x, u, v), Cell::on(&y, u, v));
        assert!(!read(&x, &y, cells, &mut off_first), "a cylinder's record");
    }

    /// **One face, or a capped cell, is not read.** The lune against
    /// itself on the cells `[2.0, 2.1] × [−0.5, −0.4]`, off it, which the
    /// chart alone would read; and the meridian pair with either cell
    /// capped.
    ///
    /// *Breaks if* one face's pair, or a cell whose enclosure holds a cap
    /// the chart does not, is read as two faces' chart regions.
    #[test]
    fn one_face_and_capped_cells_are_not_read() {
        let (body, face, other) = lune();
        let x = window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let y = window_of(
            &body,
            other,
            Which::Second,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let off_lune = Cell::on(&x, (2.0, 2.1), (-0.5, -0.4));
        let mut on_lune = |_: bool, p| door(&body, face, p);
        assert!(
            !read(&x, &x.clone(), (off_lune, off_lune), &mut on_lune),
            "one face"
        );
        let mut place = |b: bool, p| door(&body, if b { other } else { face }, p);
        let (a, b) = meridian_cells(&x, &y);
        let capped = |c: Cell| Cell { capped: true, ..c };
        assert!(!read(&x, &y, (capped(a), b), &mut place), "a capped");
        assert!(!read(&x, &y, (a, capped(b)), &mut place), "b capped");
    }

    /// **Each kind of row is read as its frontier.**
    /// - The lune's meridians read by their closed forms alone (each
    ///   use's coordinate line dropped): the meridian pair is read.
    /// - The lune charted `0.3` off its own axis, its rows no coordinate
    ///   lines: the faces' cells over every `u` at `v ∈ [−0.3, 0.3]`
    ///   hold the rows, and are not read.
    /// - A zone between the latitudes `±0.5236` beside the rest of its
    ///   sphere: the cells `[1.0, 1.1] × [0.45, 0.6]` hold the rim, read
    ///   by its closed form as piece boxes, and are not read; nor are
    ///   they with the rim read as its latitude line alone (each rim
    ///   use's closed form dropped).
    ///
    /// *Breaks if* a closed-form meridian is not read as one, or a row
    /// box or a latitude line is dropped from the frontier.
    #[test]
    fn each_kind_of_row_is_read_as_its_frontier() {
        let (body, face, other) = lune();
        let mut x = window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let mut y = window_of(
            &body,
            other,
            Which::Second,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        for w in [&mut x, &mut y] {
            for e in &mut w.boundary.edges {
                for us in &mut e.uses {
                    us.iso = None;
                }
            }
        }
        let mut place = |b: bool, p| door(&body, if b { other } else { face }, p);
        assert!(
            read(&x, &y, meridian_cells(&x, &y), &mut place),
            "the closed-form meridians"
        );

        let (body, face, other) = lune_tilted(0.3);
        let x = window_of(
            &body,
            face,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let y = window_of(
            &body,
            other,
            Which::Second,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let mut place = |b: bool, p| door(&body, if b { other } else { face }, p);
        let around = (
            Cell::on(&x, (0.0, TAU), (-0.3, 0.3)),
            Cell::on(&y, (0.0, TAU), (-0.3, 0.3)),
        );
        assert!(!read(&x, &y, around, &mut place), "the tilted rows");

        let tol = geom_core::Tol::witness();
        let (mut body, zone) =
            crate::boxes::sphere_rect_rows::sphere_zone_sheet((0.3, 1.9), (-0.5, 0.5), tol);
        let rest = body
            .faces()
            .map(|(k, _)| k)
            .find(|&k| k != zone)
            .expect("the sheet's second face");
        body.set_face_sense(rest, geom_brep::FaceSense::AGAINST)
            .unwrap();
        crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
        assert!(
            !off(&body, zone, (1.05, 0.0))
                && off(&body, rest, (1.05, 0.0))
                && off(&body, zone, (1.05, 0.55))
                && !off(&body, rest, (1.05, 0.55)),
            "the zone holds the equator at u = 1.05, the rest above its rim"
        );
        let mut x = window_of(
            &body,
            zone,
            Which::First,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let mut y = window_of(
            &body,
            rest,
            Which::Second,
            None,
            &crate::clearance::PointTies::of(&body),
        )
        .unwrap();
        let mut place = |b: bool, p| door(&body, if b { rest } else { zone }, p);
        let rim = (
            Cell::on(&x, (1.0, 1.1), (0.45, 0.6)),
            Cell::on(&y, (1.0, 1.1), (0.45, 0.6)),
        );
        assert!(!read(&x, &y, rim, &mut place), "the rim's piece boxes");
        let mut lines = 0;
        for w in [&mut x, &mut y] {
            for e in &mut w.boundary.edges {
                for us in &mut e.uses {
                    if matches!(us.iso, Some(Iso { held: Axis::V, .. })) {
                        us.curve = None;
                        lines += 1;
                    }
                }
            }
        }
        assert!(lines >= 4, "both rims, a use in each face: {lines}");
        assert!(!read(&x, &y, rim, &mut place), "the rim's latitude line");
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod self_join_rows {
    use geom_core::scalar_map::Included as _;
    use std::sync::Arc;

    use geom::{NurbsSurface, Surface};
    use geom_core::k_stats::decide;
    use geom_core::spline::KnotVector;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Band, Interval, Margin, Point3, Real, Sign, Tol};

    use super::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, Enclosure};
    use crate::test_support_fixtures::{cube_topped_by, folded_top, thin_fold};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn lifted(net: &NurbsSurface<f64>) -> Surface<Interval> {
        Surface::Nurbs(Arc::new(net.included::<geom_core::Interval>()))
    }

    /// A wall ruled in `v` over the unit segment in `x`, its ruling at
    /// `u = ½` `ruling` long and every other one longer: the loft elbow's
    /// pinch.
    fn pinched(ruling: f64) -> Surface<Interval> {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = [(0.0, 1.0), (0.5, 2.0 * ruling - 1.0), (1.0, 1.0)]
            .iter()
            .flat_map(|&(x, y)| [Point3::new(x, 0.0, 0.0), Point3::new(x, y, 0.0)])
            .collect();
        lifted(&NurbsSurface::new(ku, kv, control, vec![1.0; 6]).unwrap())
    }

    /// The bilinear sheet `S(u, v) = (u − v, height · v, 0)` over the
    /// unit square: its rulings in `v` run oblique to its `u` isos, so two
    /// stations one ruling's step apart along `(1, 1)` sit `height` times
    /// that step apart while their chart rectangle's corners stand the
    /// whole step off.
    fn sheared(height: f64) -> Surface<Interval> {
        let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(-1.0, height, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(0.0, height, 0.0),
        ];
        lifted(&NurbsSurface::new(k(), k(), control, vec![1.0; 4]).unwrap())
    }

    fn on<'s>(
        s: &Surface<Interval>,
        one_patch: bool,
        cell: &'s core::cell::Cell<Option<(f64, f64)>>,
    ) -> Enclosure<'s> {
        Enclosure {
            a: s.clone(),
            b: s.clone(),
            coincident: None,
            one_patch,
            box_dependent: cell,
        }
    }

    fn coincide(d: Interval) -> bool {
        matches!(
            decide(
                crate::clearance::ClearanceRead::SelfGap,
                Margin::of(d),
                band()
            ),
            Ok(Sign::Zero)
        )
    }

    /// The parameter `t` in `(0.05, 0.45)` at which [`folded_top`]'s iso
    /// `v = ½` passes through itself, meeting its point at `1 − t`: the
    /// iso's `z` is symmetric about `u = ½`, so the two meet where
    /// their `x` do.
    fn fold_station(s: &Surface<Interval>) -> f64 {
        let x = |u: f64| {
            let p = s.eval(Interval::from_f64(u), Interval::from_f64(0.5));
            0.5 * (p.x.lo() + p.x.hi())
        };
        let gap = |t: f64| x(t) - x(1.0 - t);
        let (mut lo, mut hi) = (0.05, 0.45);
        assert!(gap(lo) < 0.0 && gap(hi) > 0.0, "the iso loops");
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if gap(mid) < 0.0 { lo = mid } else { hi = mid }
        }
        lo
    }

    /// **Two stations of one short ruling are joined.** On [`pinched`]
    /// with its shortest ruling `8 ·` the band's zero, the stations
    /// `(½, 1/32)` and `(½, 1/16)` sit a quarter of the zero apart, a
    /// coincidence at `ClearanceRead::SelfGap`, and the face's ruling
    /// joins them within the band. Red if the guard reads nothing, so
    /// that a self-crossing is confirmed between two points of one short
    /// ruling.
    #[test]
    fn a_short_ruling_joins_its_stations() {
        let cell = core::cell::Cell::new(None);
        let wall = pinched(8.0 * band().zero());
        let (a, b) = ((0.5, 1.0 / 32.0), (0.5, 1.0 / 16.0));
        let over = on(&wall, true, &cell);
        assert!(
            coincide(over.separation(a, b)),
            "the ruling's stations coincide at the band: {:?}",
            over.separation(a, b)
        );
        assert!(
            over.joins(a, b, band()),
            "the ruling joins its two stations within the band"
        );
    }

    /// **Two windows that are not one face's whole patch join nothing**:
    /// [`a_short_ruling_joins_its_stations`]'s stations, on an enclosure
    /// not marked one patch. Red if the guard reads a pair whose chart
    /// rectangle need not lie in the face.
    #[test]
    fn windows_that_are_not_one_whole_patch_join_nothing() {
        let cell = core::cell::Cell::new(None);
        let wall = pinched(8.0 * band().zero());
        let (a, b) = ((0.5, 1.0 / 32.0), (0.5, 1.0 / 16.0));
        assert!(
            !on(&wall, false, &cell).joins(a, b, band()),
            "two windows that are not one whole patch join nothing"
        );
    }

    /// **The path between two stations is read leg by leg.** On
    /// [`sheared`], two stations a step of `1.5 ·` the zero apart along
    /// `(1, 1)` coincide, though their chart rectangle's corner stands
    /// the step off, past the band: the face joins them along the
    /// oblique path. Red if the guard reads only the rectangle the two
    /// stations span.
    #[test]
    fn an_oblique_path_is_joined_leg_by_leg() {
        let cell = core::cell::Cell::new(None);
        let sheet = sheared(0.1);
        let step = 1.5 * band().zero();
        let (a, b) = ((0.5, 0.5), (0.5 + step, 0.5 + step));
        let over = on(&sheet, true, &cell);
        assert!(
            coincide(over.separation(a, b)),
            "the oblique stations coincide: {:?}",
            over.separation(a, b)
        );
        assert!(
            !coincide(over.separation(a, (b.0, a.1))),
            "the oblique stations' chart rectangle reaches past the band: {:?}",
            over.separation(a, (b.0, a.1))
        );
        assert!(
            over.joins(a, b, band()),
            "the face joins two stations along an oblique path"
        );
    }

    /// **Two stations of a fold are not joined.** On [`folded_top`] the
    /// stations `(t, ½)` and `(1 − t, ½)` where the iso passes through
    /// itself coincide, but the face between them reaches the loop. Red
    /// if every coincidence of one face is withdrawn, the face between
    /// the two stations unread.
    #[test]
    fn a_folds_stations_are_not_joined() {
        let cell = core::cell::Cell::new(None);
        let fold = lifted(&folded_top());
        let t = fold_station(&fold);
        let (a, b) = ((t, 0.5), (1.0 - t, 0.5));
        let over = on(&fold, true, &cell);
        assert!(
            coincide(over.separation(a, b)),
            "the fold's stations {a:?} {b:?} coincide: {:?}",
            over.separation(a, b)
        );
        assert!(
            !over.joins(a, b, band()),
            "the face does not join the fold's two stations"
        );
    }

    /// **A fold is joined by the band's own scale**: on [`thin_fold`]
    /// with its loop standing `k ·` the band's zero above the crossing,
    /// the two stations `(½ ∓ s₀, ½)` where the iso passes through itself
    /// coincide at every `k`, and the face joins them at `k = ¼`, its
    /// whole loop within the zero of the path's middle point, but not at
    /// `k = 4`. Red if an undecided sign joins, or if each leg is read
    /// against a point of its own rather than the path's middle one:
    /// either joins the loop of `4 ·` the zero.
    #[test]
    fn a_thin_fold_is_joined_under_the_band_and_not_past_it() {
        let cell = core::cell::Cell::new(None);
        for (k, joined) in [(0.25, true), (4.0, false)] {
            let height = k * band().zero();
            let eta = 4.0 * height / (1.35 - 6.0 * height);
            let s0 = (1.5 * eta / (4.0 + 6.0 * eta)).sqrt();
            let fold = lifted(&thin_fold(eta));
            let (a, b) = ((0.5 - s0, 0.5), (0.5 + s0, 0.5));
            let over = on(&fold, true, &cell);
            assert!(
                coincide(over.separation(a, b)),
                "k {k}: the thin fold's stations {a:?} {b:?} coincide: {:?}",
                over.separation(a, b)
            );
            assert_eq!(
                over.joins(a, b, band()),
                joined,
                "k {k}: the loop {height:e} high joins its stations {a:?} {b:?}"
            );
        }
    }

    /// **A face folded through itself crosses itself at the verdict
    /// door**: the cube topped by [`folded_top`], its top asked against
    /// itself, reads `Crosses` on the top alone, at two stations far apart
    /// along `u`. Red if the door withdraws a true self-crossing of one
    /// face.
    #[test]
    fn a_face_folded_through_itself_crosses_itself() {
        let (body, top) = cube_topped_by(folded_top());
        let report = super::embedded(
            &crate::Geometric::fixture(&body),
            vec![top],
            band(),
            Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 65_536,
                max_decisions: crate::clearance::DEFAULT_MAX_DECISIONS,
            },
        );
        println!(
            "[self-join] the folded top: {:?} {:?}",
            report.verdict, report.receipt
        );
        let Embedding::Crosses(c) = report.verdict else {
            panic!(
                "the folded top crosses itself: {:?} {:?}",
                report.verdict, report.receipt
            )
        };
        let super::Crossing::Coincidence {
            faces, stations, ..
        } = c
        else {
            panic!("the folded top crosses itself at a coincidence: {c:?}")
        };
        assert_eq!(faces, (top, top), "the crossing is the top's own: {c:?}");
        assert!(
            (stations[0].0 - stations[1].0).abs() > 0.2,
            "the stations are far apart along the face: {c:?}"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(crate) mod vertex_alone_rows {
    use geom_core::{Band, Point3, Tol};

    use super::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
    use crate::FaceKey;
    use crate::test_support_meeting::{Pose, posed_pyramid};

    fn tol() -> Tol {
        Tol::witness()
    }

    /// The slotted base: the rectangle `[−1, 3] × [−1, 1]` in `z = 0`, a
    /// slot of half-width `s` cut into it from `x = 3` to `x = ½`,
    /// counterclockwise from above.
    fn base(s: f64) -> [[f64; 3]; 8] {
        [
            [-1.0, -1.0, 0.0],
            [3.0, -1.0, 0.0],
            [3.0, -s, 0.0],
            [0.5, -s, 0.0],
            [0.5, s, 0.0],
            [3.0, s, 0.0],
            [3.0, 1.0, 0.0],
            [-1.0, 1.0, 0.0],
        ]
    }

    /// **A pyramid over a slotted base**: the apex `(0, 0, h)` over the
    /// rectangle `[−1, 3] × [−1, 1]` in `z = 0`, a slot of half-width `s`
    /// cut into it from `x = 3` to `x = ½`. The two lateral faces over the
    /// slot's walls, `y = −s` and `y = s`, share the apex alone; their
    /// planes meet along the line through the apex parallel to `x`, at an
    /// angle of about `2s / h`, and beside the apex every point of either
    /// is within the band of the other out to about `K·ε·h / 2s`. Returns
    /// the body and the two wall faces.
    fn slotted(s: f64, h: f64) -> (crate::AtRestBody<f64>, FaceKey, FaceKey) {
        let body = posed_pyramid(&base(s), [0.0, 0.0, h], &Pose::rest(), tol());
        let wall = |y: f64| {
            let of = |p: Point3<f64>| {
                let (v, _) = body
                    .vertex_points()
                    .find(|&(_, q)| (q - p).norm() < 1e-12)
                    .unwrap();
                body.faces_of_vertex(v).unwrap()
            };
            let (near, far, apex) = (
                of(Point3::new(0.5, y, 0.0)),
                of(Point3::new(3.0, y, 0.0)),
                of(Point3::new(0.0, 0.0, h)),
            );
            let common: Vec<FaceKey> = near
                .into_iter()
                .filter(|f| far.contains(f) && apex.contains(f))
                .collect();
            assert_eq!(
                common.len(),
                1,
                "one face over the wall y = {y}: {common:?}"
            );
            common[0]
        };
        let (a, b) = (wall(-s), wall(s));
        (body, a, b)
    }

    fn ask(body: &crate::AtRestBody<f64>, faces: Vec<FaceKey>) -> Embedding {
        embedded(
            &body.geometric(),
            faces,
            Band::linear(tol()).unwrap(),
            Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 1 << 16,
                max_decisions: super::DEFAULT_MAX_DECISIONS,
            },
        )
        .verdict
    }

    /// **A pair of cells beside a vertex two faces share alone is the
    /// certificate's, never the verifier's, and it is read near that
    /// vertex.** The slotted pyramid at a half-width of ten bands (`1e-7`
    /// at the default ε, whose band is `1e-8`), with tier 3's facts: its
    /// two walls part from the apex at about twenty bands a unit, so
    /// beside the apex each is within the band of the other. Two cell
    /// pairs are asked through the question's own `pair`, with a verifier
    /// that confirms whatever it is offered:
    /// - small cells `1e-2` from the apex, their enclosures set to a point
    ///   so the interval pass would class them at once: never offered.
    ///   Red where the touching rule leaves the pair to distance.
    /// - cells across each wall's corner at the apex, holding both its
    ///   edges there and not the apex: certified, by the plane through the
    ///   apex, and so without growing either to it. Red where the routed
    ///   pair is read near nothing ([`Shared::as_near`] dropping the vertex).
    ///
    /// On the gate the body is certified at its finish at every ε, the
    /// pairs above are asked, and the row is red if the finish refuses. At
    /// `1e-12` its slot, ten bands half-width (twenty wide), opens at
    /// `2e-10` a unit: there the needle's frame is read tight, its normal
    /// about a vertex (`geom_brep::newell_plane`), where about the centroid
    /// it was `1e-6` wide and the walk ended at the depth budget
    /// (`work/embedgate/the-slotted-pyramid-floors-at-eps-1e-12.md`).
    #[test]
    fn a_pair_beside_a_vertex_two_faces_share_alone_is_never_offered_to_the_verifier() {
        use super::{
            AtRefusal, Bound, Candidate, Cell, CellPair, CellReceipt, ClearanceBound,
            DischargeWidths, LocalMemo, Open, Question as _, RegionMemo, Shared, Side, Sweep, Task,
            Walk, Which, WindowFaces,
        };
        use geom::Surface;
        use geom_core::test_support::RawEnds as _;
        use geom_core::{Interval, Real as _};
        let mid = |c: Interval| 0.5 * (c.lo() + c.hi());
        use std::collections::BTreeMap;

        let (s, r) = (10.0 * Band::linear(tol()).unwrap().escalate(), 1e-2);
        let body = match crate::test_support_meeting::posed_pyramid_kept::<Interval>(
            &base(s),
            [0.0, 0.0, 1.0],
            &Pose::rest(),
            tol(),
        ) {
            Ok(body) => body,
            // The gate's whole-body ask certifies the pyramid at every ε:
            // its needle's corner read off its edge's end
            // (`injective::plane_corner_value`), and at 1e-12 its needle's
            // normal read tight (`geom_brep::newell_plane` about a vertex,
            // work/embedgate/the-slotted-pyramid-floors-at-eps-1e-12.md).
            Err(e) => panic!("the slotted pyramid finishes at every ε: {e:?}"),
        };
        let of = body.geometric();
        let w =
            Side::windows_of(&of, body.faces().map(|(k, _)| k).collect(), Which::First).unwrap();
        let normal = |i: usize| {
            let Surface::Plane { frame } = &w.of[i].surface else {
                panic!("a pyramid's faces are planes");
            };
            frame.axis().map(mid)
        };
        // The walls: the one pair that shares a vertex alone whose planes
        // are within a hundredth of parallel and face across the slot
        // (the two faces over the rectangle's side `x = 3` lie in one
        // plane, facing `+x`).
        let walls: Vec<(usize, usize)> = (0..w.of.len())
            .flat_map(|i| (i + 1..w.of.len()).map(move |j| (i, j)))
            .filter(|&(i, j)| {
                let sh = Shared::of(&w.of[i].boundary, &w.of[j].boundary, false);
                let (ni, nj) = (normal(i), normal(j));
                !sh.is_empty()
                    && sh.as_near().side(false).is_empty()
                    && ni.cross(nj).norm() < 1e-2 * ni.norm() * nj.norm()
                    && ni.y.abs() > 0.9 * ni.norm()
            })
            .collect();
        let [(i, j)] = walls[..] else {
            panic!("one pair of walls: {walls:?}");
        };
        let (x, y) = (&w.of[i], &w.of[j]);
        let apex = Point3::new(0.0, 0.0, 1.0);
        // `side`'s chart point of `p`, and the point `t` from the apex
        // towards `(x, ±s, 0)` on `side`'s wall.
        let chart = |side: &super::Window<'_, Interval>, p: Point3<f64>| {
            let Surface::Plane { frame } = &side.surface else {
                unreachable!()
            };
            let d = p.map(Interval::from_f64) - frame.origin();
            (mid(d.dot(frame.u_ref())), mid(d.dot(frame.v_ref())))
        };
        let toward = |side: &super::Window<'_, Interval>, x: f64, t: f64| {
            let Surface::Plane { frame } = &side.surface else {
                unreachable!()
            };
            let y_wall = if frame.axis().map(mid).y < 0.0 { -s } else { s };
            let foot = Point3::new(x, y_wall, 0.0);
            apex + (foot - apex) * (t / (foot - apex).norm())
        };
        let band = Band::linear(tol()).unwrap();
        let sweep = Sweep {
            bound: ClearanceBound::StrictlyPositive,
            band,
            budgets: Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 1 << 16,
                max_decisions: super::DEFAULT_MAX_DECISIONS,
            },
        };
        let shared = [Shared::of(&x.boundary, &y.boundary, false)];
        // The pair asked through the question's own `pair`, with a
        // verifier that confirms whatever it is offered: how often it was
        // offered, and the receipt.
        let ask = |a: Cell, b: Cell| {
            let offered = core::cell::Cell::new(0_usize);
            let mut q = Bound {
                sweep: &sweep,
                injective: true,
                shared: &shared,
                at_refusal: AtRefusal::End,
                at_stall: super::AtStall::Refuses,
                faces: WindowFaces::of(&w.of, &w.of),
                region: RegionMemo::at(sweep.band),
                one_list: false,
                locals: LocalMemo::default(),
                across: BTreeMap::new(),
                cornered: 0,
                widths: DischargeWidths::empty(),
                lower_refusal: None,
                at_depth: super::AtDepth::default(),
                upper_refusal: None,
                violation: None,
                side_change: None,
                within: None,
                box_dependent: core::cell::Cell::new(None),
                verify: |_: Candidate<'_, '_, Interval>| {
                    offered.set(offered.get() + 1);
                    Ok::<(), String>(())
                },
            };
            let mut walk = Walk {
                budgets: sweep.budgets,
                receipt: CellReceipt {
                    candidates: 1,
                    ..CellReceipt::default()
                },
                left: 0,
                next: Vec::new(),
                decisions_at_start: geom_core::k_stats::decisions(),
                fine: None,
                over_pairs: false,
            };
            let task = Task {
                k: 0,
                i,
                j,
                pair: CellPair {
                    a,
                    b,
                    depth: 1,
                    fresh: true,
                },
                open: Open {
                    below: true,
                    above: false,
                },
            };
            let flow = q.pair(&mut walk, task, x, y);
            println!(
                "the walls beside the apex: {flow:?}, offered {}, {:?}, {:?}",
                offered.get(),
                q.lower_refusal,
                walk.receipt
            );
            assert_eq!(
                walk.receipt.abandoned, 0,
                "the pair is read: {:?}",
                walk.receipt
            );
            (offered.get(), walk.receipt)
        };
        // A small cell about the point `r` from the apex towards the
        // middle of its wall's foot, its enclosure that point, so the
        // interval pass would class the pair at once. Red where the
        // touching rule leaves the pair to distance.
        let point = |side: &super::Window<'_, Interval>| {
            let p = toward(side, 1.75, r);
            let (u, v) = chart(side, p);
            let mut c = Cell::on(side, (u - 1e-4, u + 1e-4), (v - 1e-4, v + 1e-4));
            c.enc = p.map(Interval::from_f64);
            c
        };
        let (offered, receipt) = ask(point(x), point(y));
        assert_eq!(offered, 0, "the verifier is never offered the pair");
        assert_eq!(receipt.violated, 0, "{receipt:?}");
        // A cell across its wall's corner at the apex, from `r / 2` to
        // `3r / 2` out along both of its edges there: it holds both edges
        // and not the apex, which is a third of the cell's reach off it.
        // Only a separator through the vertex the pair is near parts it
        // (the plane through the apex between the walls): red where a
        // routed pair of faces that share a vertex alone is read near
        // nothing.
        let corner = |side: &super::Window<'_, Interval>| {
            let ends = [
                toward(side, 0.5, r / 2.0),
                toward(side, 3.0, r / 2.0),
                toward(side, 0.5, 1.5 * r),
                toward(side, 3.0, 1.5 * r),
            ]
            .map(|p| chart(side, p));
            let lo = |k: fn(&(f64, f64)) -> f64| ends.iter().map(k).fold(f64::INFINITY, f64::min);
            let hi =
                |k: fn(&(f64, f64)) -> f64| ends.iter().map(k).fold(f64::NEG_INFINITY, f64::max);
            Cell::on(side, (lo(|e| e.0), hi(|e| e.0)), (lo(|e| e.1), hi(|e| e.1)))
        };
        let (offered, receipt) = ask(corner(x), corner(y));
        assert_eq!(offered, 0, "the verifier is never offered the pair");
        assert_eq!(
            receipt.certified, 1,
            "the plane through the apex parts them: {receipt:?}"
        );
        // By that plane on the cells themselves, and not on the two grown
        // to the apex, which are asked where these split.
        let locals = [(x, corner(x)), (y, corner(y))]
            .map(|(w, c)| super::Local::of(&w.boundary, super::ball_of(&w.surface, c), band));
        let on_its_cells = crate::injective::certify_pair_in(
            &super::piece_of(x, corner(x), &locals[0]),
            &super::piece_of(y, corner(y), &locals[1]),
            &shared[0].as_near(),
            band,
            (&x.poses, &y.poses),
        );
        assert!(
            matches!(on_its_cells, crate::injective::Outcome::Certified { .. }),
            "near the apex, on their own cells: {on_its_cells:?}"
        );
    }

    /// **Two faces parting at a shallow angle from a vertex they share
    /// alone are certified, the pair and the body.** The slotted pyramid
    /// at half-widths from `1e-2` down to ten bands (`1e-7` at the default
    /// ε), where its walls part at about `2e-7` a unit and beside the apex
    /// are within the band of each other out to about `0.05`: the cells that hold the apex are certified by
    /// the departure, and a pair beside it that distance does not clear
    /// is the certificate's too. Red where routing a pair of faces that
    /// share a vertex alone to the certificate loses a certificate the
    /// walk reached before.
    #[test]
    pub(crate) fn two_faces_parting_shallowly_from_a_vertex_they_share_alone_are_certified() {
        let band = Band::linear(tol()).unwrap().escalate();
        for s in [1e-2, 1e-3, 1e-4, 1e-5, 1e-6, 1e-7]
            .into_iter()
            .filter(|&s| s > 5.0 * band)
        {
            let (body, a, b) = slotted(s, 1.0);
            let pair = ask(&body, vec![a, b]);
            let whole = ask(&body, body.faces().map(|(k, _)| k).collect());
            assert!(
                matches!(pair, Embedding::Embedded),
                "the walls at s = {s}: {pair:?}"
            );
            assert!(
                matches!(whole, Embedding::Embedded),
                "the pyramid at s = {s}: {whole:?}"
            );
        }
    }
}

/// **What a walk records of the pairs of two faces that share a vertex
/// alone** ([`CellReceipt::vertex_alone_deepest`]).
#[cfg(test)]
#[allow(clippy::expect_used)]
mod vertex_alone_deepest_rows {
    use geom_core::{Band, Tol};

    use super::{Budgets, DEFAULT_MAX_CELL_DEPTH, DEFAULT_MAX_DECISIONS, Embedding, embedded};
    use crate::FaceKey;
    use crate::test_support_meeting::{Pose, posed_box, posed_pyramid};

    fn tol() -> Tol {
        Tol::witness()
    }

    fn whole(body: &crate::AtRestBody<f64>) -> super::EmbeddingReport {
        embedded(
            &body.geometric(),
            body.faces().map(|(f, _)| f).collect::<Vec<FaceKey>>(),
            Band::linear(tol()).expect("the witness band"),
            Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 1 << 16,
                max_decisions: DEFAULT_MAX_DECISIONS,
            },
        )
    }

    /// **A walk records how deep it read the pairs of two faces that share
    /// a vertex alone, within the depth budget.** The slotted pyramid with a
    /// slot of half-width `0.1`, its apex `(0, 0, 1)`: its two faces over
    /// `x = 3` lie in one plane and share the apex alone, and the walk
    /// splits their cell pairs beside it before it certifies the body, so
    /// the receipt's deepest such pair is above zero and within twice the
    /// cell depth budget (a pair's split count halves each of its two cells
    /// at most that often). A box's faces share an edge or nothing, so its
    /// walk records none. Red where the walk stops recording the route, or
    /// records a pair that shares an edge.
    #[test]
    fn a_walk_records_how_deep_it_read_a_pair_sharing_a_vertex_alone() {
        let s = 0.1;
        let pyramid = posed_pyramid(
            &[
                [-1.0, -1.0, 0.0],
                [3.0, -1.0, 0.0],
                [3.0, -s, 0.0],
                [0.5, -s, 0.0],
                [0.5, s, 0.0],
                [3.0, s, 0.0],
                [3.0, 1.0, 0.0],
                [-1.0, 1.0, 0.0],
            ],
            [0.0, 0.0, 1.0],
            &Pose::rest(),
            tol(),
        );
        let read = whole(&pyramid);
        assert!(
            matches!(read.verdict, Embedding::Embedded),
            "{:?}",
            read.verdict
        );
        let deepest = read.receipt.vertex_alone_deepest;
        assert!(
            0 < deepest && deepest <= 2 * DEFAULT_MAX_CELL_DEPTH,
            "the pyramid's walk read its faces over x = 3 beside the apex: {deepest}"
        );
        let cube = posed_box("the cube", [(0.0, 1.0); 3], &Pose::rest(), tol());
        let read = whole(&cube);
        assert!(
            matches!(read.verdict, Embedding::Embedded),
            "{:?}",
            read.verdict
        );
        assert_eq!(
            read.receipt.vertex_alone_deepest, 0,
            "a box's faces share an edge or nothing"
        );
    }
}
