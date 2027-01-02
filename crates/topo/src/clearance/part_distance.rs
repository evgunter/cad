//! **The asks beside what two faces share** (`docs/DESIGN.md`
//! `[topology.tiers]`), asked of each pair of faces that share an edge or
//! a vertex before any cell of the pair is read:
//!
//! - each part of either face's boundary that does not meet what they
//!   share ([`Keyed::parts_beside`]) is asked its least distance to the
//!   other face as trimmed ([`distance_to_face`]): more than the band
//!   clears it, and a reading inside the band refuses naming the part,
//!   the face and the gap;
//! - each unshared edge with an end on what they share
//!   ([`Keyed::rests_beside`]) is split ([`split`]) into a head from each
//!   such end, every point of which is decided within the band to ε of
//!   the other face from above ([`within_band_from`] at [`head_level`]),
//!   and the rest between the heads, which is asked its distance as a
//!   part is; an edge the heads hold whole has no rest
//!   ([`Split::NoRest`]) and refuses. At a box scalar no rest is asked
//!   ([`RestAsk::StoodDown`]);
//! - a face with no such part and no such rest is asked for a point
//!   certified more than the band from the other face
//!   ([`a_point_clear_of`]): that is what "neither face lies wholly
//!   within the band of the other" asks, and a part or a rest that
//!   cleared is such a point.
//!
//! **What is read, in order** ([`read_to_face`]), each reading ending the
//! ask where it decides:
//! 1. the part's distance to the face's whole carrier ([`piece_of`]), and
//!    its box's to the face's window: past the band from either, it clears;
//! 2. its distance to the face's boundary: a point of it within the band
//!    refuses;
//! 3. **its feet**, where the trim is past the band ([`by_feet`]): the
//!    points of the carrier nearest to it, placed off the face or on it a
//!    run at a time. Most parts beside a face end here;
//! 4. the cells of the face's window, for what the feet hand on (a carrier
//!    with no closed form, a station the face's door does not place, a
//!    window read through a motion, a part that would take more pieces than
//!    the feet may spend). The cells may not decide it: such a part can end
//!    as a refusal.
//!
//! The window clears before the boundary is read, so at the resolution the
//! face's extent is known at: an edge's stored curve may lie off the
//! carrier, and out of the window's box, by the edge's certified error
//! ([`crate::cell_region::StopError`]), and a part past the band from the
//! window and within it of such a point clears.
//!
//! **The cells: a distance to the face, never to its surface run on.** The low end
//! is the least, over pairs of a piece of the part and a cell of the
//! other face's window, of their distance read from below, every cell its
//! window's region decides [`CellRegion::Outside`] dropped: the window
//! holds the face ([`window_of`](super::window_of)), a cell decided
//! outside holds no point of it, so every point of the face lies in a
//! kept cell, and a kept cell's enclosure holds its points. Cells neither decided are kept,
//! which only lowers the bound.
//!
//! **How a pair is read**, each where those before it do not clear it:
//! - by the two's boxes, and by the piece's distance to the face's whole
//!   carrier where that has a closed form ([`piece_of`]), a distance to any
//!   part of it from below: off a plane a straight piece is read exactly in any
//!   pose, where its box is as thick as it is long;
//! - along the cell's own normal ([`along_the_normal`]), which follows a
//!   part running beside a curved face at a slant, where both boxes are as
//!   thick as they are long;
//! - beside a spline face, which has no such form, hull against hull: the
//!   piece's cover and the cell's restricted net along one direction
//!   (`super::piece_off_cell`), and the pair cut where it bends
//!   ([`cut_of`]). There the pair is read before its cell is placed about
//!   the trim, the dearer question, and one past the band is kept without
//!   it;
//! - an undecided cell of a plane face as the face's part of it, the walk's
//!   own reading (`super::part_gap`, over `injective::plane_part_corners`):
//!   every point of the face in the cell lies in the convex hull of each of
//!   its piece's quadrilaterals' corners, so a gap between a piece's support
//!   and the part's along any direction (`super::support_gap`) is a
//!   distance to the face's points in the cell from below, and a part with
//!   no piece drops the cell. Nothing curved is read as a face's part. The
//!   piece is read there by what holds every point of it
//!   ([`Stretch::extent`]): a line's by its two ends, any other's by its box.
//!
//! **The high end** is a distance between a
//! point of the part and a point certainly on the face: a point of the
//! face's boundary ([`NearRun`]'s high end, over every boundary edge and
//! vertex of the face, each over its own span), a station of a cell
//! decided [`CellRegion::Inside`], every point of which is a point of the
//! face, or a station of an undecided cell that the face's point door places
//! inside. The door is asked only of a station not past the band, since no
//! other can refuse the part: so where the high end stands past the band, a
//! nearer point may have been passed over.
//! Nothing asks where on the face the least is attained.
//!
//! Each reading is refined best-first (the pair holding the least low,
//! cut in two by [`cut_of`]) until its low end passes the band or its high
//! end falls inside it, under [`RUN_CUTS`]; the boundary's bracket is
//! first cut to where it decides, under a quarter of that. A reading
//! whose low end is in the band and whose cuts have stopped paying (no
//! end moved, no pair taken off those at the least low, and no low below
//! zero shrunk by [`BELOW_ZERO_SHARE`], over [`STALL_CUTS`] cuts in a row)
//! stops at the band ([`Read::AtBand`]).

use crate::clearance::ClearanceRead;
use geom::cover::{Cover, least_magnitude};
use geom_brep::curve_face::carrier_distance::{self, MedialDistance};
use geom_brep::{NearRun, RunEdge, RunFrom, RunPart};
use geom_core::{CertifiedEnclosure as _, Real as _, Vec3};

use super::{
    Band, Cell, CellBudget, CellFloor, CellRegion, EngineRefusal, Extent, FaceContainment, FaceKey,
    FaceRead, Hull, Interval, Margin, NearPart, PartGap, Parting, PieceHull, Point3, Regions,
    Shared, SharedCell, Sign, SingularLine, StrangerPart, Which, separation,
};
use crate::cell_region::{ClearedBy, FacePath, Near, NearPiece, centre, spline_domain};
use crate::injective::Axis;
use crate::injective::near_run::{Keyed, Part, PartAt, RUN_CUTS, Rest};

/// **The carrier's signed distances at `p`, with their gradients**: the
/// one a plane, a sphere, a cylinder or a ring torus has in closed form
/// (`carrier_distance::distance`, its unit normal the gradient), else a
/// cone's two lines ([`geom::cover::cone_lines`]), the distance the
/// lesser magnitude. `None` for any other carrier.
fn signed_forms(
    surface: &geom::Surface<Interval>,
    p: &Point3<Interval>,
) -> Option<Vec<(Interval, geom_core::Vec3<Interval>)>> {
    carrier_distance::distance(surface, *p)
        .map(|(d, _, n)| vec![(d, n)])
        .or_else(|| geom::cover::cone_lines(surface, p).map(Vec::from))
}

/// **How far the region `piece` stands off a carrier at a level, from
/// below** ([`geom::Surface::level_over`]): about each of the level's
/// sites, the piece's nearest less the level's farthest, or the level's
/// nearest less the piece's farthest. Zero where the carrier lies at no
/// level.
fn off_level(surface: &geom::Surface<Interval>, piece: &Cover<Interval>) -> f64 {
    let Some(level) = surface.level_over(piece) else {
        return 0.0;
    };
    level
        .about()
        .iter()
        .map(|site| {
            let (near, far) = piece.range_about(site);
            let (level_near, level_far) = level.range_about(site);
            // Each is a difference of distances from a site, true values in
            // every operation's domain: a clamped bracket's ends are a
            // reading here, the exception `geom::cover::low_end` states.
            // (Cost, beside that reason: read as none, the turned bracket
            // spends its cuts, `the_bracket_a_hair_short_of_its_bands_…`.)
            lo_signed(near - level_far)
                .max(lo_signed(level_near - far))
                .max(0.0)
        })
        .fold(0.0, f64::max)
}

/// **How far the region `piece` stands off a plane, from below**: a
/// plane's distance is affine (`carrier_distance::reach` unbounded), so
/// over the piece it is the distance at `at` plus the piece's range
/// along the normal from `at` (a line's ends, an arc's harmonic). Zero
/// for any other carrier.
fn off_flat(
    surface: &geom::Surface<Interval>,
    piece: &Cover<Interval>,
    at: &Point3<Interval>,
) -> f64 {
    let (Some(MedialDistance::Unbounded), Some((d, _, n))) = (
        carrier_distance::reach(surface),
        carrier_distance::distance(surface, *at),
    ) else {
        return 0.0;
    };
    let (down, up) = piece.range_along(*at, n);
    // An affine form of the piece's points: a clamped bracket's ends are
    // a reading here, the exception `geom::cover::low_end` states.
    let (low, high) = (lo_signed(d + down), hi(d + up));
    if low > 0.0 {
        low
    } else if high < 0.0 {
        -high
    } else {
        0.0
    }
}

/// The least magnitude among a carrier's signed `forms`, from below.
fn least_form(forms: impl IntoIterator<Item = Interval>) -> f64 {
    let magnitudes = forms.into_iter().map(least_magnitude);
    magnitudes.reduce(f64::min).unwrap_or(0.0)
}

/// **The box `b`'s distance to the whole carrier, from below**: the
/// least magnitude of its signed forms ([`signed_forms`]), and its range
/// off a carrier at a level ([`off_level`]), the greater. A carrier with
/// neither, a spheroid, is read in its meridian half-plane
/// ([`geom::cover::off_meridian`]); a spindle sheet is not read there from
/// a box, and [`off_round_along`] reads it from a stretch. Zero for any
/// other carrier.
fn carrier_floor(surface: &geom::Surface<Interval>, b: &Point3<Interval>) -> f64 {
    let round = || {
        if geom::cover::Meridian::of(surface).is_some() {
            return None;
        }
        let frame = surface.frame()?;
        let (w, n) = (*b - frame.origin(), frame.axis_unit().get());
        let (rho, h) = (w.cross(n).norm(), w.dot(n));
        Some(geom::cover::off_meridian(surface, rho, h))
    };
    let forms = signed_forms(surface, b)
        .map(|forms| least_form(forms.into_iter().map(|(g, _)| g)))
        .or_else(round);
    let level = Cover::points(vec![*b]).map_or(0.0, |point| off_level(surface, &point));
    forms.unwrap_or(0.0).max(level)
}

/// What one reading of a distance to a face came to.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Read {
    /// More than the band: the low end passed.
    Clear,
    /// A distance found within the band: the two points' distance.
    InBand(Interval),
    /// Neither, where the reading stopped ([`RunStop`]), and the bracket
    /// `(low, high)` of the distance as it stood.
    Undecided(RunStop, (f64, f64)),
    /// **Stalled at the band**: the bracket `(low, high)` of the
    /// distance, its low end in the band, after [`STALL_CUTS`] idle cuts
    /// in a row (what a cut pays by is stated there). Its high end may be
    /// past the band: a deeper reading might clear it.
    AtBand((f64, f64)),
}

/// **What stopped a reading that cuts its pieces, undecided**: a part's
/// ([`Read::Undecided`]) or a head's ([`HeadStop`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RunStop {
    /// [`RUN_CUTS`] cuts, its budget.
    Cuts,
    /// The cutter's floor, asked before the budget ([`next_cut`]): nothing
    /// left to cut. Of a part, neither the piece nor the cell it was read
    /// against halves, the `f64` grid itself the bound; of a head, that, or
    /// a piece too short to matter ([`gives_up`]).
    Floor,
}

/// **Whether a reading that has made `cuts` cuts makes the next**, whose
/// `halves` are `None` where nothing is left to cut. The floor is asked
/// before the budget: there is no cut there for one to buy.
fn next_cut<T>(halves: Option<T>, cuts: u32) -> Result<T, RunStop> {
    match halves {
        None => Err(RunStop::Floor),
        Some(_) if cuts >= RUN_CUTS => Err(RunStop::Cuts),
        Some(halves) => Ok(halves),
    }
}

/// A piece of a part: a stretch of its curve, or the part's one point.
#[derive(Clone, Debug)]
struct Piece<'a> {
    stretch: Stretch<'a>,
    /// Its distance from the other face's whole carrier, from below:
    /// zero where no reading holds one.
    floor: f64,
    /// What it is read by beside a spline face's cells
    /// ([`super::piece_off_cell`]). `None` beside any other face.
    hull: Option<std::rc::Rc<PieceHull>>,
}

impl<'a> Piece<'a> {
    /// `stretch` beside `surface`, with its floor. Beside a spline it is
    /// read by its cover ([`cover_of`]), or by what else holds it
    /// ([`Stretch::extent`]) where it has none.
    fn of(stretch: Stretch<'a>, floor: f64, surface: &geom::Surface<Interval>) -> Self {
        let hull = surface.spline_chart().map(|_| {
            let cover = stretch.over.and_then(|(carrier, t)| cover_of(carrier, t));
            std::rc::Rc::new(PieceHull {
                hull: cover.map_or_else(
                    || stretch.extent().hull(),
                    |cover| Hull::Chart {
                        cover: Box::new(cover),
                        over: None,
                    },
                ),
                along: stretch.samples(),
            })
        });
        Self {
            stretch,
            floor,
            hull,
        }
    }
}

/// A live pair: a piece and a kept cell, and their separation's low end.
#[derive(Clone, Debug)]
struct Pair<'a> {
    piece: Piece<'a>,
    cell: Cell,
    /// Below zero where nothing reads a distance and the two overlap along
    /// the cell's normal, by how far they do: the lesser overlap of
    /// [`along_the_normal`]'s and, beside a spline face, their hulls'
    /// ([`super::piece_off_cell`]). That is no distance, but the least of
    /// them is the pair to cut, and how far a cut brings it up is what the
    /// cut paid ([`BELOW_ZERO_SHARE`]).
    low: f64,
    /// Where `low` stood when a cut below zero last paid.
    paid_at: f64,
    /// The hulls' own reading, where one was taken: what [`cut_of`] cuts by.
    parting: Option<Parting>,
}

/// The low end of a distance's enclosure, from below: zero where it is
/// poison.
///
/// **Why a value's ends here are read off its bracket, certified or
/// not**: the exception `geom::cover::low_end` (crate-private there)
/// states. Every enclosure [`lo`], [`lo_signed`] and [`hi`] take the
/// ends of is a distance or a signed distance: a norm, a square root of a sum of squares, an affine
/// form of a point, whose true value lies in the domain of every
/// operation that computes it, so the bracket of the values that were
/// defined still holds it ([`Interval::is_certified`]). That is the
/// reason, and it is soundness; that reading such a value as nothing
/// would only weaken the reading, which then spends its cuts, is cost.
/// Poison, which brackets nothing, reads nothing. `off_level` and
/// `off_flat` read their ranges so too, with the reason at each site; the
/// carrier's signed forms, at a point and along a piece, are read by the
/// certified ends ([`least_magnitude`]).
fn lo(x: Interval) -> f64 {
    use geom_core::spline::SpanLocate as _;
    #[expect(
        clippy::disallowed_methods,
        reason = "domain: a distance or a signed distance, whose true value every defined value brackets"
    )]
    let ends = x.unasked_ends();
    ends.map_or(0.0, |(l, _)| l.max(0.0))
}

/// **The bracket of a place**: a parameter, or a point to read the
/// surface or the curve at, where any point of the bracket serves and no
/// value is decided from it, so it is read whether or not the enclosure
/// certifies. A value's ends are read by [`lo`], [`lo_signed`] and
/// [`hi`].
fn place(x: Interval) -> (f64, f64) {
    use geom_core::spline::SpanLocate as _;
    #[expect(
        clippy::disallowed_methods,
        reason = "place: a parameter or a point to read at, which any point of the bracket serves"
    )]
    let ends = x.unasked_ends();
    ends.unwrap_or((f64::NAN, f64::NAN))
}

/// The middle of a place's bracket ([`place`]).
fn place_mid(x: Interval) -> f64 {
    let (a, b) = place(x);
    geom::mid_param(a, b)
}

/// The diameter of an enclosure's box.
fn width(enc: &Point3<Interval>) -> f64 {
    let d = |x: Interval| hi(x) - lo_signed(x);
    (d(enc.x).powi(2) + d(enc.y).powi(2) + d(enc.z).powi(2)).sqrt()
}

/// The low end of a value's enclosure, `−∞` where it is poison ([`lo`]
/// says why a clamped enclosure's is read).
fn lo_signed(x: Interval) -> f64 {
    use geom_core::spline::SpanLocate as _;
    #[expect(
        clippy::disallowed_methods,
        reason = "domain: a distance or a signed distance, whose true value every defined value brackets"
    )]
    let ends = x.unasked_ends();
    ends.map_or(f64::NEG_INFINITY, |(l, _)| l)
}

/// The high end of a value's enclosure, `+∞` where it is poison
/// ([`lo`]).
fn hi(x: Interval) -> f64 {
    use geom_core::spline::SpanLocate as _;
    #[expect(
        clippy::disallowed_methods,
        reason = "domain: a distance or a signed distance, whose true value every defined value brackets"
    )]
    let ends = x.unasked_ends();
    ends.map_or(f64::INFINITY, |(_, h)| h)
}

/// Whether `d` is decided more than the band, at the gap's site. An
/// unbounded `d` (a plane's reach, a bound not yet read) is past it,
/// which the site's bracket of an infinite end does not decide.
fn past_the_band(d: f64, band: Band) -> bool {
    d == f64::INFINITY
        || matches!(
            crate::validate::decide(
                ClearanceRead::SelfGap,
                // from_f64: concrete — a bound decided at f64, entered as the value it is
                Margin::of(Interval::from_f64(d)),
                band
            ),
            Ok(Sign::Positive)
        )
}

/// The steps [`settle`] takes toward a near place of a cell.
// work-bound: construction — another place of the cell is taken, and any of them serves
pub(super) const NEAR_STEPS: u32 = 3;

/// **A point of `cell` near `p`**, in its chart: a guess, [`NEAR_STEPS`] steps
/// toward the foot of `p` from the cell's centre ([`settle`]). Every
/// point of a cell decided inside is a point of the face, so the distance
/// to whatever this returns is a distance to the face; nothing rests on
/// its being the nearest.
fn nearest_in(surface: &geom::Surface<Interval>, cell: Cell, p: &Point3<Interval>) -> (f64, f64) {
    settle(
        surface,
        (cell.u, cell.v),
        centre(cell.u, cell.v),
        p,
        NEAR_STEPS,
    )
}

/// **Where a search toward the foot of `p` comes to** from `from`: at
/// most `steps` Gauss–Newton steps, each clamped to the chart rectangle
/// `within`, ending where one no longer moves the place. A place, and
/// nothing is certified of it.
pub(super) fn settle(
    surface: &geom::Surface<Interval>,
    within: ((f64, f64), (f64, f64)),
    from: (f64, f64),
    p: &Point3<Interval>,
    steps: u32,
) -> (f64, f64) {
    let mid = place_mid;
    let target = p.map(mid);
    let (mut u, mut v) = from;
    for _ in 0..steps {
        let jet = surface.point_jet(u, v);
        let (s, su, sv) = (jet.point.map(mid), jet.du.map(mid), jet.dv.map(mid));
        let r = s - target;
        let (a, b, c) = (su.dot(su), su.dot(sv), sv.dot(sv));
        let (g, h) = (su.dot(r), sv.dot(r));
        let det = a * c - b.powi(2);
        if !(det.is_finite() && det > 0.0) {
            break;
        }
        let du = (c * g - b * h) / det;
        let dv = (a * h - b * g) / det;
        let next = (
            (u - du).clamp(within.0.0, within.0.1),
            (v - dv).clamp(within.1.0, within.1.1),
        );
        if !(next.0.is_finite() && next.1.is_finite()) || next == (u, v) {
            break;
        }
        (u, v) = next;
    }
    (u, v)
}

/// **A point of the part in `piece` near `toward`**: on an edge, the
/// curve at the parameter where `toward`'s foot on the piece's chord
/// falls, clamped to the piece; a point part is itself. A point of the
/// part whichever parameter is taken.
fn point_on(piece: &Stretch<'_>, toward: &Point3<Interval>) -> Point3<Interval> {
    let Some((carrier, (t0, t1))) = piece.over else {
        return piece.mid;
    };
    let mid = place_mid;
    let [a, b] = piece.ends().map(|end| end.map(mid));
    let d = b - a;
    let dd = d.dot(d);
    let f = if dd > 0.0 {
        ((toward.map(mid) - a).dot(d) / dd).clamp(0.0, 1.0)
    } else {
        0.5
    };
    // from_f64: concrete — a parameter place the reading chose, an exact f64
    carrier.eval(Interval::from_f64(t0 + (t1 - t0) * f))
}

/// **What [`by_feet`] spends on a part**, past which the part is handed on:
/// a piece costs one, and [`BY_STOPS`] where its stops are read to clear it.
///
/// A choice, but not one of cost alone: a part handed on is read by the cells,
/// which may refuse it. A tube circle just past the side of a torus's patch
/// can take a thousand pieces (`feet_rows`), and the cells do not decide it.
// work-bound: cap — the part is left to the cells, which refuse by their own bounds
const FEET_BUDGET: u32 = 2048;

/// **What a piece costs that its stops clear and the part's own distance does
/// not** ([`ClearedBy`]). A reading by that distance alone cuts such a piece,
/// and spends three on it at least, itself and two halves. Over the face it
/// spends no less than [`on_the_face`] reads of the piece, so that is charged
/// only past the price already paid.
// work-bound: unspendable — no loop: a price on `FEET_BUDGET`
const BY_STOPS: u32 = 3;

/// After how many pieces [`by_feet`] first asks whether those it has left
/// will be enough ([`will_fit`]); it asks again each time they double.
// work-bound: unspendable — no loop: when `FEET_BUDGET` is first asked whether it will do
const FIRST_LOOK: u32 = 16;

/// How many stretches of what is left of a part [`will_fit`] looks at.
// work-bound: unspendable — each stretch is looked at until the cost is past what is left, and whether the part is left to the cells turns on how many there are
const LOOKS: u32 = 8;

/// How many of a run's stations [`side_of_run`] places before it leaves the
/// run unread.
// work-bound: cap — the run is left with no side, and the part is left to the cells
const RUN_STATIONS: usize = 8;

/// **The part read by its feet beside a trim it is clear of**
/// (`docs/DESIGN.md` `[topology.tiers]`): `trim_low` is a distance from the
/// part to the face's trim from below ([`distance_to_trim`]).
///
/// **What a foot says.** Take a point `c` of the part, and the carrier
/// points within the band of it: where there are any they are one connected
/// set ([`crate::cell_region::cuts_in_one_piece`]), and `c`'s nearest
/// carrier point, its foot, is one of them. None of them is a point of the
/// trim, which is past the band from `c`. So they lie on one side of the
/// trim together, the foot's: where the foot is off the face, the face is
/// past the band from `c`. Two carrier points as near as each other are
/// both in the set, and either says the same.
///
/// The trim is the lifted edges `trim_low` is read against, and the face
/// ends at them to within each stop's certified error
/// ([`crate::cell_region::StopError`]): the edge's own residual off the
/// face's carrier, so the face's extent is known no finer than it,
/// whichever of the two is taken. `trim_low` is decided past the band at
/// that resolution. A stop with no error of its own is cleared at the band:
/// that asks more of the feet and nothing less of `trim_low`, so a clear
/// says the same there.
///
/// **Why one station places a run of pieces.** The part is read in pieces,
/// in order along it, whole pieces and never samples. A piece not shown
/// past the band from the carrier needs its feet placed. The set read for
/// it holds the foot of every point of it, its two ends among them, and is
/// connected ([`feet_of`]); where it clears every stop of the trim
/// ([`crate::cell_region::near_is_free`]) it lies on one side of it. Every
/// edge and vertex of every loop is a stop, so a hole or a spike of the
/// face in the set would have a stop in it. A seam is none, the face lying
/// on both sides of it, and a set across one is on one side of the trim all
/// the same. Two consecutive pieces share an end, and both sets hold that
/// end's foot (every one, where it has several), so a run of such pieces
/// lies on one side as a whole. One station in any of its sets says which
/// ([`crate::cell_region::witness`]). A set and a station are
/// points in space: a period of the chart or a lap of a closed carrier
/// changes nothing.
///
/// **A run ends** at a piece past the band from the whole carrier, which
/// clears alone and hands no side on, and at the part's own ends. A piece
/// whose set does not clear is cut.
///
/// `Outside`: the run clears. `Inside`: the face near the run is the
/// carrier near it, so a foot within the band refuses, and a piece whose
/// carrier distance straddles the band is cut until its foot or its floor
/// decides ([`on_the_face`]).
///
/// `None` where this reading does not decide, and the cells then read the
/// part: `trim_low` not past the band; a carrier with no closed form, or not
/// shown cut in one piece at the band; a piece not cleared at the cutter's
/// floor; a run none of whose stations is placed, an answer on the trim
/// itself being no side; a window read through a motion; a point of the part
/// that does not clear alone, which no piece about it then does; its budget
/// ([`FEET_BUDGET`]) spent, or not enough of it left ([`will_fit`]).
///
/// **What it costs.** A part on the carrier takes one piece
/// ([`on_the_carrier`], asked before a part is cut), and so does a circle
/// that follows both the carrier and the trim ([`forms_along`]). Any other
/// piece's length is set by its own feet's distance
/// from the trim and not by the part's, so a part takes tens of pieces. The
/// dear part is a curve that runs a little off the carrier beside a
/// curved trim, or a piece whose feet alone stand off it: its set is as
/// thick as the piece bulges, so its length goes as the root of the
/// distance, and a long one is handed on.
///
/// Most parts stand far enough off the trim for their own distance to clear
/// every stop of every piece, a comparison each ([`Near`]'s `apart`). Where
/// it does not, a stop farther off than the piece is long costs one more, and
/// any other a near run.
fn by_feet(
    at: &PartAt<'_, Interval>,
    w: &FaceRead<'_>,
    trim_low: f64,
    region: &mut Regions<'_>,
    band: Band,
) -> Option<Read> {
    if w.posed || !past_the_band(trim_low, band) {
        return None;
    }
    // A carrier with no closed form is handed on before it is cut.
    signed_forms(w.surface, &stretch_of(at, whole_of(at))?.mid)?;
    let (mut read, mut spent) = (0u32, 0u32);
    let mut stack = vec![whole_of(at)];
    let mut run: Vec<RunFeet> = Vec::new();
    // The run's side, where its first piece's station already says it: a
    // part over the face is then refused at its first piece within the band.
    let mut side = None;
    let mut held = Held {
        trim: trim_low,
        off: None,
    };
    let search = geom_core::work::Search::open();
    loop {
        search.round();
        let next = stack.pop();
        if let Some(t) = next {
            read += 1;
            spent += 1;
            if spent > FEET_BUDGET
                || (read >= FIRST_LOOK
                    && read.is_power_of_two()
                    && !will_fit(at, t, w, held, FEET_BUDGET - spent, region, band))
            {
                return None;
            }
            // question-mark: not-a-search — `None` hands the part to the cell reading, which
            // reads it whole: a fallback, never a refusal ahead of a later reading that
            // could answer
            let mut piece = read_piece(at, t, w, held, region, band)?;
            // Before a part is cut, whether it lies on the carrier all along: within
            // ε, and closer where a set that thick does not clear.
            if read == 1 && matches!(piece, FeetPiece::Unread) {
                for close in closeness(trim_low, band) {
                    let Some(off) = on_the_carrier(at, w.surface, close) else {
                        break;
                    };
                    held.off = Some(off);
                    // question-mark: not-a-search — `None` hands the part to the cell reading,
                    // which reads it whole: a fallback, never a refusal ahead of a later
                    // reading that could answer
                    piece = read_piece(at, t, w, held, region, band)?;
                    if !matches!(piece, FeetPiece::Unread) {
                        break;
                    }
                }
            }
            match piece {
                FeetPiece::StandsOff => {}
                FeetPiece::Clear(uv, by) => {
                    spent += price(by) - 1;
                    if run.is_empty() {
                        side = uv.and_then(|uv| placed(w, uv, region));
                    }
                    if side == Some(CellRegion::Inside) {
                        match on_the_face(at, t, w, price(by), &mut spent, band) {
                            OnFace::Gap(gap) => return Some(Read::InBand(gap)),
                            OnFace::PastTheBand => {}
                            OnFace::Undecided => return None,
                        }
                    }
                    let paid = price(by);
                    run.push(RunFeet { t, uv, paid });
                    continue;
                }
                FeetPiece::Unread => {
                    let halves = halves(t?)?;
                    // Every set read of a piece holds the one read of a point
                    // of it, so where its middle does not clear alone no
                    // piece about it ever does.
                    let middle = PartAt::Point(stretch_of(at, t)?.mid);
                    // question-mark: not-a-search — `None` hands the part to the cell reading, which
                    // reads it whole: a fallback, never a refusal ahead of a later reading that
                    // could answer
                    let alone = read_piece(&middle, None, w, held, region, band)?;
                    if matches!(alone, FeetPiece::Unread) {
                        return None;
                    }
                    stack.extend(halves.map(Some).into_iter().rev());
                    continue;
                }
            }
        }
        // The run ends here, at a piece past the band or the part's end.
        if !run.is_empty() && side.is_none() && side_of_run(&run, w, region)? == CellRegion::Inside
        {
            for piece in &run {
                match on_the_face(at, piece.t, w, piece.paid, &mut spent, band) {
                    OnFace::Gap(gap) => return Some(Read::InBand(gap)),
                    OnFace::PastTheBand => {}
                    OnFace::Undecided => return None,
                }
            }
        }
        run.clear();
        side = None;
        if next.is_none() {
            return Some(Read::Clear);
        }
    }
}

/// **What is held of a whole part, and so of each of its pieces**
/// ([`by_feet`]).
#[derive(Clone, Copy, Debug)]
struct Held {
    /// Its distance to the face's trim, from below ([`distance_to_trim`]).
    trim: f64,
    /// How far any point of it lies from the carrier, from above, where it is
    /// read on the carrier ([`on_the_carrier`]).
    off: Option<f64>,
}

/// **How close to its carrier a part is asked to lie** ([`on_the_carrier`]),
/// in turn while its set does not clear. At ε, which clears a stop whose own
/// error is certified. Then, where the trim is nearer than that leaves room
/// for, at half of what it stands past the band, which clears a stop read at
/// the band as well. Not that alone: beside a trim that barely stands past
/// the band it is less than a fitted spline lies off its carrier.
///
/// Never wider than ε, which the reading's closed forms take to be small
/// beside the carrier's radii.
fn closeness(trim: f64, band: Band) -> impl Iterator<Item = f64> {
    let eps = band.zero();
    let closer = 0.5 * (trim - band.escalate());
    core::iter::once(eps).chain((closer < eps).then_some(closer))
}

/// **How far any point of the whole part lies from the carrier, from above**,
/// where the part is read within `close` of it
/// ([`crate::cell_region::lies_within`]), over every kind of edge and carrier
/// that reading takes. `None` where it does not say so.
///
/// A stretch's own reading ([`farthest_from_carrier`]) grows with its length
/// wherever it lies, so a part on the carrier is cut to pieces that this
/// reads whole.
///
/// **What it costs.** It is outside [`FEET_BUDGET`]. The reading is asked with
/// no gap to its band, so a part with an end, a quarter or its middle farther
/// off than is asked is told so by that point, in under a tenth of a
/// millisecond. One whose five points are near enough and which is not on the
/// carrier between them is read by enclosure, and can take up to about a
/// second to say nothing.
fn on_the_carrier(
    at: &PartAt<'_, Interval>,
    surface: &geom::Surface<Interval>,
    close: f64,
) -> Option<f64> {
    let PartAt::Edge(edge) = at else {
        return None;
    };
    let asked = Band::new(close, close.next_up()).ok()?;
    crate::cell_region::lies_within(edge, surface, asked)
}

/// What a piece costs that `by` cleared ([`FEET_BUDGET`]).
const fn price(by: ClearedBy) -> u32 {
    match by {
        ClearedBy::Held => 1,
        ClearedBy::Stops => BY_STOPS,
    }
}

/// What a piece of a part reads by its feet ([`by_feet`]).
enum FeetPiece {
    /// Past the band from the whole carrier.
    StandsOff,
    /// Its feet clear of the trim: the station of their set, where the chart
    /// reads one, and what cleared it.
    Clear(Option<(f64, f64)>, ClearedBy),
    /// Neither: it is cut.
    Unread,
}

/// The piece of the part over `t` ([`FeetPiece`]); `None` where a spline's
/// enclosure does not evaluate.
fn read_piece(
    at: &PartAt<'_, Interval>,
    t: Option<(f64, f64)>,
    w: &FaceRead<'_>,
    held: Held,
    region: &mut Regions<'_>,
    band: Band,
) -> Option<FeetPiece> {
    let s = stretch_of(at, t)?;
    Some(if stands_off(at, t, &s, w.surface, band) {
        FeetPiece::StandsOff
    } else if one_side_at_the_band(&s, w.surface, band) {
        feet_of(&s, w, held, region, band)
    } else {
        FeetPiece::Unread
    })
}

/// **Whether what is `left` of the budget may be enough for the part from the
/// piece `t` on**: an estimate. What is left of the part is taken as
/// [`LOOKS`] equal stretches, each to be cut into pieces as long as one that
/// clears at its middle, found by halving. That count can be twice what is
/// needed, and reading `n` pieces cuts about `n` more: the two make up for
/// each other where a piece costs one. The part is handed on where the count
/// passes `left`, and not where it only may.
///
/// No stretch counts for more than half of `left`: a part whose pieces are
/// short only beside one place (where it leaves a corner, or comes nearest
/// the trim) takes few of them, wherever a middle falls.
fn will_fit(
    at: &PartAt<'_, Interval>,
    t: Option<(f64, f64)>,
    w: &FaceRead<'_>,
    held: Held,
    left: u32,
    region: &mut Regions<'_>,
    band: Band,
) -> bool {
    let (Some((from, _)), Some((_, to))) = (t, whole_of(at)) else {
        return true;
    };
    let each = (to - from) / f64::from(LOOKS);
    let mut need = 0;
    for k in 0..LOOKS {
        let start = from + each * f64::from(k);
        let mut pieces = (left / (4 * LOOKS)).max(1);
        let mut cost = left / 2;
        while pieces < left / 2 {
            let half = 0.5 * each / f64::from(pieces);
            let mid = start + 0.5 * each;
            let t = Some((mid - half, mid + half));
            match read_piece(at, t, w, held, region, band) {
                Some(FeetPiece::Unread) => pieces *= 2,
                Some(FeetPiece::Clear(_, by)) => {
                    // At [`BY_STOPS`] a piece, `n` cost `4 · n` with the ones
                    // cut among them, and not `2 · n`.
                    cost = match by {
                        ClearedBy::Held => pieces,
                        ClearedBy::Stops => 2 * pieces,
                    };
                    break;
                }
                Some(FeetPiece::StandsOff) | None => {
                    cost = pieces;
                    break;
                }
            }
        }
        need += cost.min(left / 2);
        if need > left {
            return false;
        }
    }
    true
}

/// A piece of a run ([`by_feet`]): its range, and the station of its set,
/// where one was read.
struct RunFeet {
    t: Option<(f64, f64)>,
    uv: Option<(f64, f64)>,
    /// What it cost ([`price`]).
    paid: u32,
}

/// The whole part's parameter range; `None` for a point.
fn whole_of(at: &PartAt<'_, Interval>) -> Option<(f64, f64)> {
    match at {
        PartAt::Edge(edge) => {
            let (from, to) = edge.span();
            Some((place(from).0, place(to).1))
        }
        PartAt::Point(_) => None,
    }
}

/// The part over `t`; `None` where a spline's enclosure does not evaluate.
fn stretch_of<'a>(at: &PartAt<'a, Interval>, t: Option<(f64, f64)>) -> Option<Stretch<'a>> {
    match (at, t) {
        (PartAt::Edge(edge), Some(t)) => {
            use geom_core::spline::SpanLocate as _;
            let (from, to) = edge.span();
            let whole = (from.point_value(), to.point_value()) == (Some(t.0), Some(t.1));
            Stretch::of(edge.carrier(), t).map(|s| Stretch {
                edge: whole.then_some(*edge),
                ..s
            })
        }
        (PartAt::Point(p), _) => Some(Stretch::point(*p)),
        (PartAt::Edge(_), None) => None,
    }
}

/// Whether the part over `t` stands past the band from the whole carrier:
/// by its box ([`carrier_floor`]), and where that does not say so by every
/// floor of the piece ([`piece_of`]).
fn stands_off(
    at: &PartAt<'_, Interval>,
    t: Option<(f64, f64)>,
    s: &Stretch<'_>,
    surface: &geom::Surface<Interval>,
    band: Band,
) -> bool {
    past_the_band(carrier_floor(surface, &s.enc), band)
        || matches!((at, t), (PartAt::Edge(edge), Some(t))
            if past_the_band(piece_of(edge.carrier(), t, surface).floor, band))
}

/// A range's two halves, in order; `None` at the cutter's floor.
fn halves((t0, t1): (f64, f64)) -> Option<[(f64, f64); 2]> {
    let tm = geom::mid_param(t0, t1);
    (t0 < tm && tm < t1).then_some([(t0, tm), (tm, t1)])
}

/// **Whether the carrier points within the band of each point of a stretch
/// are one connected set** ([`by_feet`]).
fn one_side_at_the_band(s: &Stretch<'_>, surface: &geom::Surface<Interval>, band: Band) -> bool {
    crate::cell_region::cuts_in_one_piece(surface, &near_piece(s), band.escalate(), band)
}

/// A stretch as the piece a set is read about.
fn near_piece(s: &Stretch<'_>) -> NearPiece {
    if let Some(edge) = s.edge {
        return NearPiece::Span(edge.clone());
    }
    s.over
        .map_or(NearPiece::Point(s.mid), |(carrier, (t0, t1))| {
            // from_f64: concrete — a parameter place the reading chose, an exact f64
            let span = (Interval::from_f64(t0), Interval::from_f64(t1));
            NearPiece::over(carrier.clone(), span)
        })
}

/// **A connected set of the carrier that holds every foot of a stretch and
/// clears the trim**, as the station of the stretch's middle in it
/// ([`FeetPiece::Clear`]); [`FeetPiece::Unread`] where neither of two sets
/// clears. The feet lie in:
/// - the carrier points within the stretch's greatest carrier distance
///   of it, as thin as the stretch is near the carrier; on a plane, a
///   straight stretch's projection instead ([`plane_feet`]);
/// - the box of the feet themselves, each point less its signed distance
///   along the normal, which clears where the stretch stands off the
///   carrier by more than its feet stand off the trim.
fn feet_of(
    s: &Stretch<'_>,
    w: &FaceRead<'_>,
    held: Held,
    region: &mut Regions<'_>,
    band: Band,
) -> FeetPiece {
    let Some((form, nearest_all_along)) = nearest_form(w.surface, s) else {
        return FeetPiece::Unread;
    };
    let Some(middle_foot) = foot_by(w.surface, form, s.mid) else {
        return FeetPiece::Unread;
    };
    let uv = foot_station(w.surface, s.mid, band);
    let mut clears = |set: FeetSet| {
        // The set reaches as far as the station that places it. That is the
        // middle's own foot, no farther than the piece's greatest distance
        // but for rounding.
        let holding = uv.map_or(0.0, |(u, v)| {
            hi(separation(&set.about, &w.surface.point_jet(u, v).point))
        });
        let far = piece_farthest_from_carrier(w.surface, &set.piece)?;
        // Of the stretch itself, what is held of the whole part holds too.
        let off = held.off.filter(|_| set.own).map_or(far, |off| off.min(far));
        region.free(
            w,
            Near {
                piece: set.piece,
                off,
                holding,
                apart: set.apart,
            },
        )
    };
    let first = match s.straight_ends() {
        Some(ends) if is_plane(w.surface) => plane_feet(w, *ends).map(|piece| FeetSet {
            piece,
            about: middle_foot,
            apart: farthest_from_carrier(w.surface, s)
                .map_or(0.0, |far| (held.trim - far).next_down().max(0.0)),
            own: false,
        }),
        _ => Some(FeetSet {
            piece: near_piece(s),
            about: s.mid,
            apart: held.trim,
            own: true,
        }),
    };
    if let Some(by) = first.and_then(&mut clears) {
        return FeetPiece::Clear(uv, by);
    }
    // A cone has two forms, one a line. The box is of the feet on one of
    // them, so it is read only where that is the nearer all along: else a
    // point's nearest foot, which the next piece's set holds, is not in it.
    let feet = nearest_all_along
        .then(|| foot_by(w.surface, form, s.enc))
        .flatten();
    let boxed = feet.map(|feet| FeetSet {
        piece: NearPiece::Point(feet),
        about: middle_foot,
        apart: 0.0,
        own: false,
    });
    boxed
        .and_then(clears)
        .map_or(FeetPiece::Unread, |by| FeetPiece::Clear(uv, by))
}

/// **A piece a set of feet is read about** ([`feet_of`]), with what is known
/// of that piece: `about`, a point of it, and `apart`, its distance to every
/// stop of the trim from below. That is the part's own distance to the trim
/// from a piece of the part; from a piece's projection, that less the piece's
/// greatest carrier distance, the farthest a foot lies from its point; and of
/// the box of its feet, which holds points that are no foot, nothing.
struct FeetSet {
    piece: NearPiece,
    about: Point3<Interval>,
    apart: f64,
    /// Whether the piece is the stretch, and not made of its feet.
    own: bool,
}

/// **Which of the carrier's signed forms is the nearer at a stretch's
/// middle**, and whether it is the nearer all along the stretch. `None` on a
/// carrier with no closed form.
fn nearest_form(surface: &geom::Surface<Interval>, s: &Stretch<'_>) -> Option<(usize, bool)> {
    let far = |g: &Interval| hi(g.abs());
    let nearer = signed_forms(surface, &s.mid)?
        .iter()
        .enumerate()
        .min_by(|(_, (a, _)), (_, (b, _))| far(a).total_cmp(&far(b)))
        .map(|(k, _)| k)?;
    let forms = forms_along(surface, s)?;
    let own = far(&forms[nearer]);
    let all_along = forms
        .iter()
        .enumerate()
        .all(|(k, g)| k == nearer || least_magnitude(*g) > own);
    Some((nearer, all_along))
}

/// The foot of `p` by the carrier's signed form `form`: `p` less its distance
/// along the normal.
fn foot_by(
    surface: &geom::Surface<Interval>,
    form: usize,
    p: Point3<Interval>,
) -> Option<Point3<Interval>> {
    let (off, normal) = *signed_forms(surface, &p)?.get(form)?;
    Some(p - normal * off)
}

/// Which side of the trim the face's door places the station `uv` on; `None`
/// where it does not: an answer on the trim is no side.
fn placed(w: &FaceRead<'_>, uv: (f64, f64), region: &mut Regions<'_>) -> Option<CellRegion> {
    Some(region.side(w, uv)).filter(|side| *side != CellRegion::Undecided)
}

/// **Which side of the trim a run lies on**, where its first piece did not
/// say: the first of its stations the
/// face's door places, the longest pieces' first. `None` where none is
/// placed.
fn side_of_run(run: &[RunFeet], w: &FaceRead<'_>, region: &mut Regions<'_>) -> Option<CellRegion> {
    let length = |p: &RunFeet| p.t.map_or(0.0, |(a, b)| b - a);
    let mut order: Vec<&RunFeet> = run.iter().filter(|p| p.uv.is_some()).collect();
    order.sort_by(|a, b| length(b).total_cmp(&length(a)));
    order
        .into_iter()
        .take(RUN_STATIONS)
        .find_map(|p| placed(w, p.uv?, region))
}

/// What a piece whose feet lie on the face reads ([`on_the_face`]).
enum OnFace {
    /// The gap from one of its points to that point's foot, within the band.
    Gap(Interval),
    /// Past the band from the carrier, every sub-piece by its floor.
    PastTheBand,
    /// Neither, at the cutter's floor or once all its pieces are read.
    Undecided,
}

/// **A piece whose feet lie on the face**, read against the band
/// ([`OnFace`]): cut until its middle's foot or its floor decides. The first
/// `paid` pieces read of it are paid for.
fn on_the_face(
    at: &PartAt<'_, Interval>,
    t: Option<(f64, f64)>,
    w: &FaceRead<'_>,
    mut paid: u32,
    spent: &mut u32,
    band: Band,
) -> OnFace {
    let mut stack = vec![t];
    let search = geom_core::work::Search::open();
    while let Some(t) = stack.pop() {
        search.round();
        if paid > 0 {
            paid -= 1;
        } else {
            *spent += 1;
        }
        let Some(s) = stretch_of(at, t).filter(|_| *spent <= FEET_BUDGET) else {
            return OnFace::Undecided;
        };
        if stands_off(at, t, &s, w.surface, band) {
            continue;
        }
        let Some((u, v)) = foot_station(w.surface, s.mid, band) else {
            return OnFace::Undecided;
        };
        let gap = separation(&s.mid, &w.surface.point_jet(u, v).point);
        if !past_the_band(hi(gap), band) {
            return OnFace::Gap(gap);
        }
        let Some(halves) = t.and_then(halves) else {
            return OnFace::Undecided;
        };
        stack.extend(halves.map(Some).into_iter().rev());
    }
    OnFace::PastTheBand
}

/// **The station of a face's chart under `p`**: the foot of `p` on the
/// carrier (`chart_point`), read as one place of the chart. `None` where
/// the foot does not read or lies on the chart's singular set. At a
/// sphere's pole, where the chart's azimuth may be the whole turn, it is
/// read off the foot's direction about the axis at its middle: only a
/// place, whose own distance each reader takes. A path's ends are read by
/// [`chart_place`], which says how the two differ.
fn foot_station(
    surface: &geom::Surface<Interval>,
    p: Point3<Interval>,
    band: Band,
) -> Option<(f64, f64)> {
    let foot = surface.chart_point(p, band).ok()?;
    let v = place_mid(foot.uv.y);
    let Some(frame) = surface.frame().filter(|_| is_sphere(surface)) else {
        // A foot past a spindle's apex is the apex.
        let singular = foot.singular || on_the_sheet(surface, v) != v;
        return (!singular).then(|| (place_mid(foot.uv.x), v));
    };
    let (x, y, _) = frame.local(p);
    let (x, y) = (place_mid(x), place_mid(y));
    let rho = (x.powi(2) + y.powi(2)).sqrt();
    if rho == 0.0 {
        return Some((0.0, v));
    }
    // from_f64: concrete — a direction the reading chose, exact f64s
    let [y, x] = [y, x].map(|c| Interval::from_f64(c / rho));
    Some((place_mid(geom::Azimuth::of(y, x).principal(band)), v))
}

/// **The feet on a plane face's carrier of the segment between `ends`**:
/// its projection, a segment of the plane ([`NearPiece::chord`]). `None` on
/// a carrier with no frame.
fn plane_feet(w: &FaceRead<'_>, ends: [Point3<Interval>; 2]) -> Option<NearPiece> {
    let frame = w.surface.frame()?;
    let (origin, normal) = (frame.origin(), frame.axis_unit().get());
    let project = |p: Point3<Interval>| p - normal * (p - origin).dot(normal);
    Some(NearPiece::chord(ends.map(project)))
}

/// **A stretch's distance to the whole carrier from below, by its signed
/// forms**: the least magnitude over them ([`forms_along`]), or over a
/// circle's by its own angle alone ([`geom::cover::arc_forms`]) off a
/// spindle sheet, which has no other. A stretch running along the carrier (an arc
/// concentric with a cone, a line in a parallel plane) reads its distance
/// however long it is, where its box, as thick as it is long once posed,
/// reads none. Zero where it does not certify.
fn off_carrier_along(surface: &geom::Surface<Interval>, s: &Stretch<'_>) -> f64 {
    let circles = || {
        let (carrier, t) = s.over?;
        geom::cover::arc_forms(surface, carrier, t)
    };
    forms_along(surface, s)
        .or_else(circles)
        .map_or(0.0, least_form)
}

/// **A stretch's distance to a whole surface of revolution from below,
/// read in its meridian half-plane** ([`geom::cover::off_meridian`]): its
/// height `h = w·n` along the axis and its offset `ρ = |w × n|` from it,
/// `w` from the frame's origin and `n` the axis, each by the mean value
/// ([`Stretch::mean`]) of a quantity affine in the point. On the axis the
/// distance has no gradient for [`off_carrier_along`] to read, and `h`
/// and `w × n` have theirs. Zero for a carrier with no such meridian, and
/// where a spline's derivative does not evaluate.
fn off_round_along(surface: &geom::Surface<Interval>, s: &Stretch<'_>) -> f64 {
    let (Some(frame), Some(rate)) = (surface.frame(), s.rate()) else {
        return 0.0;
    };
    let (w, n) = (s.mid - frame.origin(), frame.axis_unit().get());
    let h = s.mean(w.dot(n), rate.dot(n));
    let rho = s.mean(w.cross(n), rate.cross(n)).norm();
    geom::cover::off_meridian(surface, rho, h)
}

/// **The gap between a stretch and a cell of `surface` along the cell's
/// normal, from below, with its sign.** `n` is one fixed vector for the
/// pair, square to the partials' middles over the cell. Every point of the
/// stretch less every point of the cell, along `n`, lies in one range: each
/// side its value at its middle and its mean value over its own whole
/// extent ([`Stretch::mean`]; for the cell `S_u·du + S_v·dv`, the partials
/// enclosed over it, as the segment from its middle to any point of it
/// stays in it). Over `|n|`, enclosed, the range's end nearer zero is a
/// distance from below, and one that holds zero reads how far the two
/// overlap, negative.
///
/// **Any `n` reads a distance from below**, `|p − q| ≥ |n·(p − q)|/|n|`:
/// one that suits the cell badly reads a weaker one. Where it suits, what
/// each side adds to the range falls as the square of its length, where a
/// box's thickness falls as the length.
///
/// `None` on a capped cell, whose enclosure stands for points of the face
/// that are none of its rectangle's image ([`Cell`]'s `capped`); on a
/// plane, whose own readings along its normal are exact ([`off_flat`],
/// [`off_carrier_along`]); and where a partial or the stretch's rate does
/// not evaluate, the partials have no normal, or the range does not
/// certify ([`lo`] says which ends may be read off a bracket that does
/// not; this one is a range of mean values, not of a distance).
fn along_the_normal(s: &Stretch<'_>, surface: &geom::Surface<Interval>, cell: Cell) -> Option<f64> {
    use geom_core::CertifiedEnclosure as _;
    if cell.capped || is_plane(surface) {
        return None;
    }
    let (du, dv, _) = crate::injective::rect_jet(surface, cell.u, cell.v);
    let mid = |v: geom_core::Vec3<Interval>| v.map(place_mid);
    let (n, _) = mid(du).cross(mid(dv)).checked_direction().ok()?;
    // from_f64: concrete — a direction the reading chose, an exact f64 per component
    let n = n.map(Interval::from_f64);
    let (cu, cv) = centre(cell.u, cell.v);
    let on = surface.point_jet(cu, cv).point;
    let part = s.mean((s.mid - on).dot(n), s.rate()?.dot(n));
    let gap =
        (part - du.dot(n) * about_middle(cell.u) - dv.dot(n) * about_middle(cell.v)) / n.norm();
    let (low, high) = gap.certified_bracket()?.pair();
    let low = low.max(-high);
    low.is_finite().then_some(low)
}

/// `h` kept where it is the least distance found yet.
fn keep_least(h: Interval, high: &mut Option<Interval>) {
    if high.is_none_or(|best| hi(h) < hi(best)) {
        *high = Some(h);
    }
}

/// **The distance of `carrier`'s stretch over `t` to the whole of
/// `surface`, from below, by the stretch's cover**: its range about a
/// level's sites ([`off_level`]), and its support along a plane's normal
/// from its middle `on`'s distance ([`off_flat`]). Zero where it has no
/// cover.
fn off_cover_along(
    surface: &geom::Surface<Interval>,
    carrier: &geom::Curve3<Interval>,
    t: (f64, f64),
    on: &Point3<Interval>,
) -> f64 {
    cover_of(carrier, t).map_or(0.0, |piece| {
        off_level(surface, &piece).max(off_flat(surface, &piece, on))
    })
}

/// The cover of `carrier`'s stretch over `t`; `None` where it refuses.
fn cover_of(carrier: &geom::Curve3<Interval>, (t0, t1): (f64, f64)) -> Option<Cover<Interval>> {
    // from_f64: concrete — parameter places the reading chose, exact f64s
    let [t0, t1] = [t0, t1].map(Interval::from_f64);
    carrier
        .cover_over(geom::cover::ParamWindow::new(t0, t1))
        .ok()
}

/// **The piece of `carrier` over `t`, enclosed, with its floor**: its
/// distance to the WHOLE carrier of `surface` from below, the greatest
/// of these readings, each a distance from below wherever it applies and
/// zero elsewhere, so their max is one too:
/// - [`carrier_floor`], the box's: the least magnitude of the carrier's
///   signed forms (plane, sphere, cylinder, ring torus; a cone's two
///   lines), and its range off a carrier at a level;
/// - [`off_cover_along`], the piece's cover's, about a level's sites or
///   along a plane's normal, which reads an arc or a segment as it runs
///   rather than as its box; off a sphere, and for a segment beside the
///   axis of a cylinder or a ring torus, the level's is the whole distance;
/// - [`off_round_along`], the piece's `ρ` and `h` each along it, which
///   reads a piece on the axis of a cone, a spindle or a spheroid, or beside
///   it;
/// - [`off_carrier_along`], the signed forms along the piece, which read a
///   piece running along the carrier however long it is.
fn piece_of<'a>(
    carrier: &'a geom::Curve3<Interval>,
    (t0, t1): (f64, f64),
    surface: &geom::Surface<Interval>,
) -> Piece<'a> {
    let stretch = Stretch::of(carrier, (t0, t1)).unwrap_or_else(|| {
        // A spline whose enclosure does not evaluate lies anywhere.
        let line = Interval::from_bounds(f64::NEG_INFINITY, f64::INFINITY);
        Stretch {
            over: Some((carrier, (t0, t1))),
            edge: None,
            mid: carrier.eval(middle((t0, t1))),
            enc: Point3::new(line, line, line),
            ends: geom_core::work::OnceHere::new(),
        }
    });
    let floor = carrier_floor(surface, &stretch.enc)
        .max(off_cover_along(surface, carrier, (t0, t1), &stretch.mid))
        .max(off_round_along(surface, &stretch))
        .max(off_carrier_along(surface, &stretch));
    Piece::of(stretch, floor, surface)
}

/// **The cells the wholeness ask reads, at most**: the budget of its
/// search for a point away from the face's boundary, spent one cell's
/// region at a time ([`a_point_clear_of`]). Spent with no point found,
/// the ask refuses as [`CellBudget::WitnessCells`].
// work-bound: cap — refuses as `EngineRefusal::Budget`, at `CellBudget::WitnessCells`
pub(crate) const WITNESS_CELLS: u32 = RUN_CUTS;

/// **How far the part `at` stands from the face of window `face`**,
/// bounded from below over the face's kept cells and from above by
/// points certainly on it ([module docs](self)). `boundary` is that
/// face's boundary by key; `(side_b, index)` the window's place in the
/// region memo.
pub(super) fn distance_to_face(
    at: &PartAt<'_, Interval>,
    w: &FaceRead<'_>,
    boundary: &Keyed<Interval>,
    region: &mut Regions<'_>,
    band: Band,
) -> Read {
    read_to_face(at, w, boundary, region, band, STALL_CUTS)
}

/// **The part's distance to the face's trim, from below**: the low end of
/// its near run to every edge but the seams, cut until it passes the band or
/// to a quarter of [`RUN_CUTS`], and then on toward twice the band for at
/// most [`CLOSER_CUTS`] more. A face with no seam has its whole boundary
/// for a trim, and `whole`, the run already read to that, is it. `None`
/// where the face has no trim.
///
/// **Why twice the band.** A piece whose feet are asked for lies about
/// within the band of the carrier, and a stop's place is known to the band
/// at worst, so past twice the band this one distance clears any such piece
/// ([`by_feet`]).
fn distance_to_trim(
    from: RunFrom<'_, Interval>,
    boundary: &Keyed<Interval>,
    whole: NearRun<Interval>,
    band: Band,
) -> Option<f64> {
    let (trim, seams) = boundary.trim_parts();
    let mut run = if seams {
        NearRun::of(from, &trim)?
    } else {
        whole
    };
    let search = geom_core::work::Search::open();
    while run.cuts() < RUN_CUTS / 4 && !past_the_band(lo(run.low()), band) && run.step() {
        search.round();
    }
    let (until, twice) = (run.cuts() + CLOSER_CUTS, 2.0 * band.escalate());
    if past_the_band(lo(run.low()), band) {
        while run.cuts() < until
            && lo(run.low()) <= twice
            && run.high().is_none_or(|(h, _)| hi(h) > twice)
            && run.step()
        {}
    }
    Some(lo(run.low()))
}

/// The cuts [`distance_to_trim`] spends past the band.
// work-bound: cap — the distance to the trim is lower than more would leave it, and the part can be left to the cells, which refuse at the walk's own bounds
const CLOSER_CUTS: u32 = 64;

/// [`distance_to_face`], stopped at the band after `stall` idle cuts in a
/// row ([`STALL_CUTS`] is the ask's).
pub(super) fn read_to_face<'a>(
    at: &PartAt<'a, Interval>,
    w: &FaceRead<'_>,
    boundary: &Keyed<Interval>,
    region: &mut Regions<'_>,
    band: Band,
    stall: u32,
) -> Read {
    let (from, first) = match at {
        PartAt::Edge(edge) => {
            let (carrier, span) = edge.parts();
            let t = (place(span.0).0, place(span.1).1);
            (RunFrom::Edge(edge), piece_of(carrier, t, w.surface))
        }
        PartAt::Point(p) => (
            RunFrom::Point(*p),
            Piece::of(Stretch::point(*p), carrier_floor(w.surface, p), w.surface),
        ),
    };
    // The whole part past the band from the face's whole carrier (its
    // floor, a distance from below to every point of the carrier) is
    // past it from the face, before the boundary is read. So is one past
    // the band from the face's window, which holds the face: an edge that
    // runs along the carrier beside the face can stand off it by that alone.
    // That is at the resolution of the face's extent ([module docs](self)).
    if past_the_band(first.floor, band)
        || past_the_band(lo(separation(&first.stretch.enc, &w.root.enc)), band)
    {
        return Read::Clear;
    }
    let targets: Vec<RunPart<'_, Interval>> = boundary.all_parts();
    // The least distance found between a point of the part and a point
    // of the face's boundary, and its enclosure.
    let mut high = None;
    if let Some(mut run) = NearRun::of(from, &targets) {
        // The face's boundary, read to where its own bracket decides: a
        // point of it within the band of the part, or its low end past
        // the band (the boundary is clear, and the surface decides).
        let search = geom_core::work::Search::open();
        while run.cuts() < RUN_CUTS / 4 {
            search.round();
            let near = run.high().is_some_and(|(h, _)| !past_the_band(hi(h), band));
            if near || past_the_band(lo(run.low()), band) || !run.step() {
                break;
            }
        }
        high = run.high().map(|(h, _)| h);
        if let Some(h) = high
            && !past_the_band(hi(h), band)
        {
            return Read::InBand(h);
        }
        // **Beside a trim it is clear of, by its feet** ([`by_feet`]): the low
        // end of the part's distance to the trim, which is the whole boundary's where the
        // face has no seam.
        let trim_low = distance_to_trim(from, boundary, run, band);
        if let Some(trim_low) = trim_low
            && let Some(read) = by_feet(at, w, trim_low, region, band)
        {
            return read;
        }
    }
    let root = w.root;
    let mut live: Vec<Pair<'a>> = Vec::new();
    let place = |cell: Cell,
                 piece: &Piece<'a>,
                 (floor, paid_at): (f64, f64),
                 region: &mut Regions<'_>,
                 high: &mut Option<Interval>,
                 live: &mut Vec<Pair<'a>>| {
        // The pair's low end, and the hulls' reading where one was taken.
        let low_of = || {
            let mut parting = None;
            let mut low = lo(separation(&piece.stretch.enc, &cell.enc)).max(piece.floor);
            if !past_the_band(low.max(floor), band) {
                let mut along = along_the_normal(&piece.stretch, w.surface, cell);
                // Beside a spline face the two are read hull against hull as
                // well, where the normal does not part them.
                if along.is_none_or(|along| !past_the_band(along, band)) {
                    parting = piece
                        .hull
                        .as_ref()
                        .and_then(|hull| super::piece_off_cell(w.surface, cell, hull));
                    along = along
                        .into_iter()
                        .chain(parting.map(|parting| parting.gap))
                        .reduce(f64::max);
                }
                if let Some(along) = along {
                    // The greater of them where one reads a distance; how far
                    // the two overlap where none does.
                    low = if low > 0.0 { low.max(along) } else { along };
                }
            }
            (low.max(floor), parting)
        };
        // Beside a spline face the low end is read first: past the band the
        // pair holds nothing the reading asks, and where its cell lies about
        // the trim is the dearer question.
        let ahead = piece.hull.is_some().then(low_of);
        if let Some((low, parting)) = ahead.filter(|&(low, _)| past_the_band(low, band)) {
            live.push(Pair {
                piece: piece.clone(),
                cell,
                low,
                paid_at,
                parting,
            });
            return;
        }
        let undecided = match region.ask(w, cell) {
            CellRegion::Outside => return,
            CellRegion::Inside => {
                let (cu, cv) = centre(cell.u, cell.v);
                let toward = w.surface.point_jet(cu, cv).point;
                let on = point_on(&piece.stretch, &toward);
                let (u, v) = nearest_in(w.surface, cell, &on);
                let station = w.surface.point_jet(u, v).point;
                keep_least(separation(&on, &station), high);
                false
            }
            CellRegion::Undecided => {
                // A cell the region does not decide (one across the
                // trim, or capped at a chart's pole) still has points of
                // the face: its station near the piece, where the face's
                // point door places it on the face, is one, and its
                // distance bounds the reading from above as an inside
                // cell's does.
                let (cu, cv) = centre(cell.u, cell.v);
                let toward = w.surface.point_jet(cu, cv).point;
                let on = point_on(&piece.stretch, &toward);
                let (u, v) = nearest_in(w.surface, cell, &on);
                let off = separation(&on, &w.surface.point_jet(u, v).point);
                // Asked only of a station that can refuse the part, one not
                // past the band: on a spline face the point door is the
                // dearest question here.
                if !past_the_band(lo(off), band)
                    && region.station(w, (u, v)) == Some(FaceContainment::In)
                {
                    keep_least(off, high);
                }
                true
            }
        };
        let (mut low, parting) = ahead.unwrap_or_else(low_of);
        // An undecided cell of a plane face is read as the face's part of
        // it where the box does not part the pair ([`Regions::part`]):
        // every point of the face in the cell lies in that part, so the
        // gap to it is a distance to the face's points in the cell from
        // below, and a part with no piece holds none of them.
        if undecided && !past_the_band(low, band) {
            match region.part(w, cell, piece.stretch.extent(), band) {
                PartGap::Vacant => return,
                PartGap::Low(gap) => low = low.max(gap),
                PartGap::Unread => {}
            }
        }
        live.push(Pair {
            piece: piece.clone(),
            cell,
            low,
            paid_at,
            parting,
        });
    };
    // No low, and no cut yet to have paid.
    let start = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    place(root, &first, start, region, &mut high, &mut live);
    let mut cuts = 0u32;
    // The idle cuts in a row ([`STALL_CUTS`]).
    let mut idle = 0u32;
    let search = geom_core::work::Search::open();
    loop {
        search.round();
        if let Some(h) = high
            && !past_the_band(hi(h), band)
        {
            return Read::InBand(h);
        }
        let high_at = high.map_or(f64::INFINITY, hi);
        live.retain(|p| p.low < high_at);
        let least = live
            .iter()
            .enumerate()
            .fold(None, |best: Option<(usize, f64)>, (k, p)| match best {
                Some((_, b)) if b <= p.low => best,
                _ => Some((k, p.low)),
            });
        let low = least.map_or(high_at, |(_, l)| l.min(high_at)).max(0.0);
        if past_the_band(low, band) {
            return Read::Clear;
        }
        // With no pair live the low is `high_at`: unbounded where no
        // point was found, past the band; else a found distance not
        // inside the band (the first test of the loop), so past it.
        let Some((k, _)) = least else {
            unreachable!("no pair live and the low not past the band: {low}")
        };
        // **The stall** ([`STALL_CUTS`]): the low end in the band, and
        // that many idle cuts in a row. Read at the band, never at the
        // budget.
        if idle >= stall {
            return Read::AtBand((low, high_at));
        }
        let pair = live.remove(k);
        let kept = live.len();
        let halves = match pair.piece.stretch.over {
            Some(over) => cut_of(over, &pair, w, band),
            None => {
                cell_halves(&pair.cell, w).map(|cells| cells.map(|cell| (pair.piece.clone(), cell)))
            }
        };
        let halves = match next_cut(halves, cuts) {
            Ok(halves) => halves,
            Err(stop) => return Read::Undecided(stop, (low, high_at)),
        };
        for (piece, cell) in halves {
            let kept_low = (pair.low, pair.paid_at);
            place(cell, &piece, kept_low, region, &mut high, &mut live);
        }
        cuts += 1;
        // Whether the cut paid ([`STALL_CUTS`]). It pays where it lowers
        // the high end. Else its halves must rise: above their pair's low
        // where that is a distance, which takes a pair off those tied at
        // the least; and where it is below zero, an overlap any cut
        // lessens a little, to the overlap's share since it last paid
        // ([`BELOW_ZERO_SHARE`]). That is measured from `paid_at` and not
        // from the pair's own low, so that two cuts which shrink an overlap
        // to its share between them pay. No row tells the two apart: from
        // the pair's own low `rows::beside_a_quarter_wall`'s arc on a
        // cylinder runs 240 cuts idle in place of 232, and the one off a
        // spline 13 in place of 4.
        let halves = &mut live[kept..];
        let risen = if pair.low < 0.0 {
            let from = if pair.paid_at.is_finite() {
                pair.paid_at
            } else {
                pair.low
            };
            let shrunk = halves.iter().all(|p| p.low >= BELOW_ZERO_SHARE * from);
            for p in halves {
                p.paid_at = if shrunk { p.low } else { from };
            }
            shrunk
        } else {
            halves.iter().all(|p| p.low > pair.low)
        };
        let paid = risen || high.map_or(f64::INFINITY, hi) < high_at;
        idle = if paid { 0 } else { idle + 1 };
    }
}

/// A cell halved across its side on `axis`; `None` where the `f64` grid does
/// not halve it.
fn halved(cell: &Cell, w: &FaceRead<'_>, axis: Axis) -> Option<[Cell; 2]> {
    let (u, v) = (cell.u, cell.v);
    Some(match axis {
        Axis::U => halves(u)?.map(|u| (w.cell_on)(u, v)),
        Axis::V => halves(v)?.map(|v| (w.cell_on)(u, v)),
    })
}

/// **A cell's two halves, across its side longer in model space**
/// ([`longer_side`]): the cut of every walk of a face's cells here.
/// `None` where the `f64` grid does not halve that side.
fn cell_halves(cell: &Cell, w: &FaceRead<'_>) -> Option<[Cell; 2]> {
    halved(cell, w, longer_side(w.surface, cell.u, cell.v))
}

/// **Which side of the cell `u` × `v` of `surface` is the longer in model
/// space**: the two half-chords across `u` through the cell's middle
/// against the two across `v` (two, so a whole turn's side is not read as
/// its closed chord's nothing). A chart's `u` and `v` have no common unit
/// (an angle against a length), so their spans are never compared: by them
/// a small cone's cells are cut round its axis and never along it. At a
/// pole, which shrinks the `u` side to nothing, a cell is cut toward the
/// pole.
///
/// Plain `f64` middles, which only choose: any cut is sound.
fn longer_side(surface: &geom::Surface<Interval>, u: (f64, f64), v: (f64, f64)) -> Axis {
    let (um, vm) = (geom::mid_param(u.0, u.1), geom::mid_param(v.0, v.1));
    let at = |a: f64, b: f64| surface.point_eval(a, b).map(place_mid);
    let mid = at(um, vm);
    let across = |p: Point3<f64>, q: Point3<f64>| (p - mid).norm() + (q - mid).norm();
    if across(at(u.0, vm), at(u.1, vm)) >= across(at(um, v.0), at(um, v.1)) {
        Axis::U
    } else {
        Axis::V
    }
}

/// The places a curve is sampled at to read how it bends ([`bend`]): its
/// ends, and enough between them that one which bends both ways about its
/// middle is not read as straight.
const BEND_SAMPLES: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];

/// A range's places at [`BEND_SAMPLES`].
fn sampled((t0, t1): (f64, f64)) -> [f64; BEND_SAMPLES.len()] {
    BEND_SAMPLES.map(|f| t0 + (t1 - t0) * f)
}

/// **How far a curve bends along the unit vector `n`**, by samples in order
/// along it: how far its points stand off its chord, whatever its speed.
fn bend(samples: &[Point3<f64>], n: Vec3<f64>) -> f64 {
    let (Some(&a), Some(&b)) = (samples.first(), samples.last()) else {
        return 0.0;
    };
    let chord = b - a;
    let long = chord.dot(chord);
    samples
        .iter()
        .map(|&p| {
            let off = p - a;
            let along = if long > 0.0 {
                off.dot(chord) / long
            } else {
                0.0
            };
            (off - chord * along).dot(n).abs()
        })
        .fold(0.0, f64::max)
}

/// The side of a pair that a cut halves.
#[derive(Clone, Copy, Debug)]
enum Side {
    Piece,
    Cell(Axis),
}

/// The least share of what a pair's gap lacks of the band that a bend is
/// cut at ([`bend_in_the_way`]). A choice.
const BEND_SHARE: f64 = 0.25;

/// **The bend to cut beside a spline face**: of the piece's and the cell's
/// across either axis, the greatest along the direction the two are to be
/// parted in ([`Pair::parting`]). `None` where none is in the way, and the
/// wider side is cut instead ([`cut_of`]).
///
/// Only what bends along that direction keeps the two hulls from being told
/// apart: an arc in a face's tangent plane turns across it, and its bend
/// takes nothing from the gap.
///
/// A bend is in the way where it makes up a good share ([`BEND_SHARE`]) of
/// what the gap lacks of the band, an overlap counted with it: where the
/// two overlap by far more than either bends, they are aslant, and shorter
/// ones overlap by less. And the piece has to stand off the cell's own
/// points: one on the carrier, parted from the face by its trim alone,
/// gains nothing from flatter cells.
fn bend_in_the_way(pair: &Pair<'_>, w: &FaceRead<'_>, band: Band) -> Option<Side> {
    let along = &pair.piece.hull.as_ref()?.along;
    let parting = pair.parting?;
    let n = parting.along.normalize();
    let [us, vs] = [pair.cell.u, pair.cell.v].map(sampled);
    let on = |u: f64, v: f64| w.surface.point_eval(u, v).map(place_mid);
    // The cell's two ends and its middle on the other axis.
    let across = [0, BEND_SAMPLES.len() / 2, BEND_SAMPLES.len() - 1];
    let greatest = |curves: [[Point3<f64>; BEND_SAMPLES.len()]; 3]| {
        curves.iter().map(|c| bend(c, n)).fold(0.0, f64::max)
    };
    let (greatest, side) = [
        (bend(along, n), Side::Piece),
        (
            greatest(across.map(|k| us.map(|u| on(u, vs[k])))),
            Side::Cell(Axis::U),
        ),
        (
            greatest(across.map(|k| vs.map(|v| on(us[k], v)))),
            Side::Cell(Axis::V),
        ),
    ]
    .into_iter()
    .max_by(|(a, _), (b, _)| a.total_cmp(b))?;
    if greatest < BEND_SHARE * (band.escalate() - parting.gap) {
        return None;
    }
    let off = |p: &Point3<f64>| {
        // from_f64: concrete — a place the reading chose, exact f64s
        let (u, v) = nearest_in(w.surface, pair.cell, &p.map(Interval::from_f64));
        (*p - on(u, v)).norm()
    };
    along
        .iter()
        .all(|p| off(p) > band.escalate())
        .then_some(side)
}

/// **A pair's cut**: its two halves, the piece's or the cell's, whichever
/// is the wider; `None` where that one does not halve. Beside a spline face
/// a bend is cut first where one is in the way ([`bend_in_the_way`]): a long
/// piece beside a cell that bends across it is parted by thin cells, and cut
/// by width it takes as many pieces as cells.
///
/// The bends and the direction they are read along are plain `f64`, and only
/// choose: any cut is sound.
fn cut_of<'a>(
    (carrier, t): (&'a geom::Curve3<Interval>, (f64, f64)),
    pair: &Pair<'a>,
    w: &FaceRead<'_>,
    band: Band,
) -> Option<[(Piece<'a>, Cell); 2]> {
    let of_piece = || halves(t).map(|ts| ts.map(|t| (piece_of(carrier, t, w.surface), pair.cell)));
    let of_cell = |cells: [Cell; 2]| cells.map(|cell| (pair.piece.clone(), cell));
    let bent = bend_in_the_way(pair, w, band).and_then(|side| match side {
        Side::Piece => of_piece(),
        Side::Cell(axis) => halved(&pair.cell, w, axis).map(of_cell),
    });
    if bent.is_some() {
        return bent;
    }
    if width(&pair.piece.stretch.enc) >= width(&pair.cell.enc) {
        return of_piece();
    }
    cell_halves(&pair.cell, w).map(of_cell)
}

/// **The hand-over between the head of an edge that meets what two faces
/// share and its rest**, decided here and nowhere else
/// (`docs/DESIGN.md` `[topology.tiers]`, "the rest of an edge that meets
/// what they share"): from each end on what they share, a head every
/// point of which is within the band to ε, read from above
/// ([`within_band_from`] at [`head_level`]); the rest, between the heads,
/// is the part the rest reading asks past the band. The cut is the
/// furthest point the head reading reached, a point where both hold if
/// the rest clears; it is not kept.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Split {
    /// The rest, over `span` of the edge's parameter, and how each head
    /// before it ended (`None` for an end off what they share)
    /// ([`Within::stop`]). What a rest read within the band means after
    /// each: [`short_head`].
    Rest {
        span: (f64, f64),
        stops: [Option<HeadStop>; 2],
    },
    /// The heads hold the whole edge: it has no rest, and refuses.
    NoRest,
}

/// **The level every point of a head is within**: the band to ε, today
/// `K·ε + ε`.
pub(crate) fn head_level(band: Band) -> f64 {
    band.escalate() + band.zero()
}

/// **The pieces heads read, counted on this thread** (test builds).
#[cfg(test)]
pub(crate) mod probe {
    use std::cell::Cell;

    std::thread_local! {
        static HEAD_PIECES: Cell<u64> = const { Cell::new(0) };
    }

    /// A piece asked of a head, counted ([`head_pieces_of`]).
    pub(crate) fn head_piece() {
        HEAD_PIECES.with(|c| c.set(c.get() + 1));
    }

    /// What `f` returns, and the pieces the heads it read asked on this
    /// thread.
    pub(crate) fn head_pieces_of<R>(f: impl FnOnce() -> R) -> (R, u64) {
        let before = HEAD_PIECES.with(Cell::get);
        let r = f();
        (r, HEAD_PIECES.with(Cell::get) - before)
    }
}

/// **An edge's heads and its rest** ([`Split`]): `on` says which of its
/// ends (its curve's start, then its end) lie on what the two faces
/// share; the heads read from those ends against the face `w`.
pub(super) fn split(
    carrier: &geom::Curve3<Interval>,
    span: (f64, f64),
    on: [bool; 2],
    w: &FaceRead<'_>,
    boundary: &Keyed<Interval>,
    region: &mut Regions<'_>,
    band: Band,
) -> (Split, [Option<Within>; 2]) {
    let heads = [false, true].map(|from_end| {
        on[usize::from(from_end)]
            .then(|| within_band_from(carrier, span, from_end, w, boundary, region, band))
    });
    let start = heads[0].map_or(span.0, |h| h.reached);
    let end = heads[1].map_or(span.1, |h| h.reached);
    let split = if start < end {
        Split::Rest {
            span: (start, end),
            stops: heads.map(|h| h.and_then(|h| h.stop)),
        }
    } else {
        Split::NoRest
    };
    (split, heads)
}

/// **How far along an edge from one end every point is within the head's
/// level of a face** ([`within_band_from`]): the parameter reached, and
/// how it ended short of the edge's other end (`None` where it reached
/// it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Within {
    pub(crate) reached: f64,
    pub(crate) stop: Option<HeadStop>,
}

/// **How a head ended short of its edge's other end** ([`Within`]), by where
/// its last point stands from the face ([`Feet::off_face`]). That is read by
/// plain values, distances from above: a point named past the band may still
/// be decided inside it, and whoever refuses by it asks. A foot decided of
/// neither side is no point found on the face, so none is named `Inside` by
/// it, nor `Leave` against it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HeadStop {
    /// In the window of a leave ([`Window`]), past the band with room for
    /// the rest, whether guessed or cut down to.
    Leave,
    /// Not found inside the band nor in the window, at a piece it did not
    /// decide: between the two, or its foot is of neither side.
    Past(RunStop),
    /// Inside the band, at a piece it did not decide: the head is short, and
    /// its rest starts in the band.
    Inside(RunStop),
}

/// **What a head may give up of the slack between the band's top and its
/// level** ([`head_level`]). The rest that starts at a head's end is read
/// from below with the slack left over, so the more is given up, the
/// shorter the rest's first pieces.
const SHARE: f64 = 0.125;

/// **Where a head may end as at its leave, in distances from the face**: from
/// `least`, the level less [`SHARE`] of the slack, to `level`. An end is held
/// to it by one reading ([`Feet::off_face`]). A guess aims at `low..=high`
/// inside it: the edge's distance is read again at the end, where another
/// start of a search may round it otherwise, and the piece up to it is
/// certified with room under the level.
#[derive(Clone, Copy, Debug)]
struct Window {
    /// The band's top.
    top: f64,
    least: f64,
    low: f64,
    high: f64,
    level: f64,
}

impl Window {
    fn of(band: Band) -> Self {
        let (top, level) = (band.escalate(), head_level(band));
        let give = SHARE * (level - top);
        Self {
            top,
            least: level - give,
            low: level - 0.75 * give,
            high: level - 0.25 * give,
            level,
        }
    }

    /// The middle of what a guess aims at.
    fn aim(self) -> f64 {
        0.5 * (self.low + self.high)
    }

    fn holds(self, off: f64) -> bool {
        self.least <= off && off <= self.level
    }

    /// How a head ended whose last point stands `least` to `most` off the
    /// face, `by` what stopped it.
    fn ended(self, [least, most]: [f64; 2], by: RunStop) -> HeadStop {
        if least >= self.least {
            HeadStop::Leave
        } else if most >= self.top {
            HeadStop::Past(by)
        } else {
            HeadStop::Inside(by)
        }
    }
}

/// **A stretch of an edge's parameter in the order it is read**, `to` below
/// `from` where it is read against the parameter. An edge is turned here
/// ([`Self::along`]) and nowhere else: what reads a `Way` reads onward.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Way {
    from: f64,
    to: f64,
}

impl Way {
    /// The whole of `span`, from its end where `from_end` and else from its
    /// start.
    fn along((t0, t1): (f64, f64), from_end: bool) -> Self {
        let (from, to) = if from_end { (t1, t0) } else { (t0, t1) };
        Self { from, to }
    }

    /// Its two ends, low to high.
    fn range(self) -> (f64, f64) {
        (self.from.min(self.to), self.from.max(self.to))
    }

    fn long(self) -> f64 {
        (self.to - self.from).abs()
    }

    /// The place `on` of the parameter past `from`, or `to` where that is
    /// not past it.
    fn at(self, on: f64) -> f64 {
        if on >= self.long() {
            self.to
        } else if self.to < self.from {
            self.from - on
        } else {
            self.from + on
        }
    }

    /// Whether `t` lies on it past `from`.
    fn passes(self, t: f64) -> bool {
        self.from < t && t <= self.to || self.to <= t && t < self.from
    }

    /// Its two halves, in order; `None` where the parameter no longer
    /// halves.
    fn halves(self) -> Option<[Self; 2]> {
        let mid = geom::mid_param(self.from, self.to);
        (self.passes(mid) && mid != self.to)
            .then_some([Self { to: mid, ..self }, Self { from: mid, ..self }])
    }
}

/// **Every point of a stretch of an edge within the head's level
/// ([`head_level`]) of a face, read from above**: the head of an edge that
/// meets what two faces share ([`split`]), from the end `from_end` names
/// (its start where `false`).
///
/// Any place will do as a head's end whose head is decided within the level
/// and whose rest starts clear of the band. So the place where the edge
/// leaves is guessed by plain values ([`leave`]), and the stretch up to it
/// is then certified ([`head_to`]). **Nothing rests on the guess**: every
/// stretch called head is decided by [`piece_within`], and the guess only
/// picks which stretch to ask.
pub(super) fn within_band_from(
    carrier: &geom::Curve3<Interval>,
    span: (f64, f64),
    from_end: bool,
    w: &FaceRead<'_>,
    boundary: &Keyed<Interval>,
    region: &mut Regions<'_>,
    band: Band,
) -> Within {
    let mut feet = Feet::on(carrier, (w.surface, w.singular), head_level(band));
    let way = Way::along(span, from_end);
    let guess = leave(feet.rate_at(way.from), way, Window::of(band), |t| {
        feet.apart((w, boundary), t)
    });
    head_to(guess, &mut feet, way, (w, boundary), region, band)
}

/// **The head certified along `way`, by way of `goal`**
/// ([`within_band_from`]), in pieces cut first where one stratum is guessed
/// to give way to the next ([`course`]).
///
/// The last place of the course is an end where it is `way`'s own or stands
/// off the face by the least of a leave ([`Window`]). One that stands short
/// of it is no end, and the head goes on, `way`'s whole remainder the next
/// piece.
///
/// A piece that no one stratum decides is halved, until an undecided one is
/// too short to matter ([`gives_up`]) or does not halve, or the cuts are
/// spent. The head ends there, and says where that is.
fn head_to(
    goal: Option<f64>,
    feet: &mut Feet<'_>,
    way: Way,
    face: (&FaceRead<'_>, &Keyed<Interval>),
    region: &mut Regions<'_>,
    band: Band,
) -> Within {
    let window = Window::of(band);
    let goal = goal.filter(|&t| way.passes(t)).unwrap_or(way.to);
    // The pieces still to read, the next on top. Two places guessed apart
    // may lie a rounding out of order, and the second is then the first.
    let mut stack = Vec::new();
    let mut from = way.from;
    for to in course(feet, way, goal, face, region, window) {
        if (Way { from, ..way }).passes(to) {
            stack.push(Way { from, to });
            from = to;
        }
    }
    stack.reverse();
    let rest = |from: f64| Way { from, ..way };
    let mut reached = way.from;
    let mut cuts = 0u32;
    let search = geom_core::work::Search::open();
    let by = loop {
        search.round();
        let Some(piece) = stack.pop() else {
            if reached == way.to {
                return Within {
                    reached,
                    stop: None,
                };
            }
            if feet.off_face(face, region, rest(reached), |[off, _]| off >= window.least) {
                return Within {
                    reached,
                    stop: Some(HeadStop::Leave),
                };
            }
            stack.push(rest(reached));
            continue;
        };
        #[cfg(test)]
        probe::head_piece();
        if piece_within(feet, piece, face.0, face.1, region) {
            reached = piece.to;
            continue;
        }
        let length = feet.length_of(piece);
        if gives_up(feet, face, region, rest(reached), length, window) {
            break RunStop::Floor;
        }
        let [next, after] = match next_cut(piece.halves(), cuts) {
            Ok(halves) => halves,
            Err(stop) => break stop,
        };
        cuts += 1;
        stack.push(after);
        stack.push(next);
    };
    let stop = feet.off_face(face, region, rest(reached), |off| window.ended(off, by));
    Within {
        reached,
        stop: Some(stop),
    }
}

/// **Where to cut a head of `way` up to its `goal`**, in order and the head's
/// end last, by plain values alone. A vertex of the face may hold the edge up
/// to where it leaves every vertex, one edge of the boundary from there to
/// where it leaves the boundary, and a path of the chart past that, which no
/// stretch that starts on the boundary has.
///
/// The first of these places that stands in the window of a leave
/// ([`Window`], by [`Feet::off_face`]) ends the head: the edge has left the
/// face there. The goal took the edge's foot for a point of the face
/// ([`Feet::apart`]). Where that foot is not placed inside, the edge may have
/// run off over the trim on the way, and the head is to end past that
/// ([`run_off`]).
fn course(
    feet: &mut Feet<'_>,
    way: Way,
    goal: f64,
    face: (&FaceRead<'_>, &Keyed<Interval>),
    region: &mut Regions<'_>,
    window: Window,
) -> Vec<f64> {
    let (to_goal, boundary) = (Way { to: goal, ..way }, face.1);
    let speed = feet.rate_at(way.from);
    let mut ends = |feet: &mut Feet<'_>, t: f64| {
        let on = Way { from: t, ..way };
        t == goal || feet.off_face(face, region, on, |[off, _]| window.holds(off))
    };
    let vertices = leave(speed, to_goal, window, |t| feet.off_vertices(boundary, t));
    let mut places: Vec<f64> = vertices.into_iter().collect();
    if vertices.is_some_and(|t| ends(feet, t)) {
        return places;
    }
    let sides = leave(speed, to_goal, window, |t| {
        feet.off_boundary(boundary, t, 2.0 * window.level)
    });
    places.extend(sides);
    if sides.is_some_and(|t| ends(feet, t)) {
        return places;
    }
    let inside = feet
        .guessed(face.0, goal)
        .is_some_and(|foot| region.side(face.0, foot.at) == CellRegion::Inside);
    let past = Way {
        from: sides.unwrap_or(way.from),
        ..way
    };
    let over = if inside {
        None
    } else {
        run_off(feet, past, goal, boundary, window)
    };
    match over {
        Some(over_and_end) => places.extend(over_and_end),
        None => places.push(goal),
    }
    places
}

/// The most steps [`run_off`] takes back to the trim.
// work-bound: construction — the place reached is where the leave is looked for from
const TRIM_STEPS: u32 = 80;

/// **The leave of an edge that runs off the face over `way`**, looked for
/// from `goal` back, and before it the place where the edge comes over the
/// trim. Off the face the boundary is the face's nearest, so a leave there is
/// the boundary's own. Each step back is no longer than the way to it
/// ([`Feet::no_longer`]), so none passes the first place that near the
/// boundary. Where the edge came over the trim high above it that place is
/// over the face and no leave, which [`head_to`] asks of it as of any end.
/// `None` where a step comes to `way`'s start.
fn run_off(
    feet: &Feet<'_>,
    way: Way,
    goal: f64,
    boundary: &Keyed<Interval>,
    window: Window,
) -> Option<[f64; 2]> {
    let to = way.from;
    let mut t = goal;
    for _ in 0..TRIM_STEPS {
        let past = feet.off_boundary(boundary, t, f64::INFINITY);
        if past <= window.high {
            break;
        }
        t = feet.no_longer(Way { from: t, to }, past - window.aim())?;
    }
    // Back over the trim, to where it lets go on the face's side.
    let over = leave(feet.rate_at(t), Way { from: t, to }, window, |t| {
        feet.off_boundary(boundary, t, 2.0 * window.level)
    });
    Some([over.unwrap_or(to), t])
}

/// **Whether a head gives up the undecided piece that `rest`, the way after
/// it, starts with, `length` long**: one no longer than [`SHARE`] of the
/// slack that brings the head past neither the band's top nor the window's
/// least ([`Window`]). The distance to a face moves no faster than the point, so
/// all a piece can add to the head's distance is its length.
fn gives_up(
    feet: &mut Feet<'_>,
    face: (&FaceRead<'_>, &Keyed<Interval>),
    region: &mut Regions<'_>,
    rest: Way,
    length: f64,
    window: Window,
) -> bool {
    if length > window.level - window.least {
        return false;
    }
    let bars = [window.top, window.least];
    feet.off_face(face, region, rest, |off| {
        off.into_iter()
            .all(|off| bars.iter().all(|&bar| off >= bar || off + length < bar))
    })
}

/// **The least a row lets an edge stand off the face where its head reached
/// its leave**: the level less an eighth of ε. A number of the rows' own, and
/// not [`Window`]'s, so that a head that gives up more than it does today
/// turns them red.
#[cfg(test)]
pub(crate) fn head_least(band: Band) -> f64 {
    head_level(band) - 0.125 * band.zero()
}

/// The most places [`leave`] reads closing in on one.
// work-bound: construction — no place is guessed, and the head is read to another
const LEAVE_STEPS: u32 = 80;

/// **Where an edge first leaves the head's level of something, guessed**: a
/// place of `way` where `apart`, its plain distance from it, is in the
/// window's `low..=high` ([`Window`]), or `way`'s end where no place read is
/// past that; `None` where no such place is found.
///
/// Stepped out by doubling, the first step the level's own length at the
/// edge's `speed` where `way` starts, then closed in between the last place
/// short of the window's `high` and the first past it, by false position and
/// halving in turn: the speed only sizes that first step. **A guess**: an
/// edge that leaves and is back between two places read is passed over, and
/// whoever takes the place certifies the stretch up to it.
fn leave(speed: f64, way: Way, window: Window, mut apart: impl FnMut(f64) -> f64) -> Option<f64> {
    let long = way.long();
    let mut off = |on: f64| apart(way.at(on));
    let first = window.level / speed;
    if !(first.is_finite() && first > 0.0) {
        return None;
    }
    let (mut a, mut off_a) = (0.0, off(0.0));
    if off_a.is_nan() || off_a > window.high {
        return None;
    }
    let mut b = first.min(long);
    let mut off_b = off(b);
    while off_b <= window.high {
        if b >= long {
            return Some(way.to);
        }
        (a, off_a) = (b, off_b);
        b = (2.0 * b).min(long);
        off_b = off(b);
    }
    for step in 0..LEAVE_STEPS {
        if off_a >= window.low {
            return Some(way.at(a));
        }
        let chord = a + (b - a) * ((window.aim() - off_a) / (off_b - off_a));
        let mid = if step % 2 == 1 || !(a < chord && chord < b) {
            0.5 * (a + b)
        } else {
            chord
        };
        if !(a < mid && mid < b) {
            return None;
        }
        let off_mid = off(mid);
        if off_mid <= window.high {
            (a, off_a) = (mid, off_mid);
        } else {
            (b, off_b) = (mid, off_mid);
        }
    }
    None
}

/// **Whether every point of the edge over `way` is within the level of the
/// face** (the edge and the level [`Feet`]'s): one stratum of the face's
/// closure decides it, each read as a distance from above to points
/// decided on the face ([`within_band_from`]). The cheap strata first,
/// the path after them, the middle last.
fn piece_within(
    feet: &mut Feet<'_>,
    way: Way,
    w: &FaceRead<'_>,
    boundary: &Keyed<Interval>,
    region: &mut Regions<'_>,
) -> bool {
    let level = feet.level;
    let Some(s) = Stretch::of(feet.carrier, way.range()) else {
        return false;
    };
    let within = |d: f64| d <= level;
    if boundary
        .vertices
        .values()
        .any(|v| within(farthest_from_vertex(v, &s)))
    {
        return true;
    }
    let mut arcs = boundary.edges.values().filter_map(Part::over);
    if arcs.any(|(edge, span)| farthest_from_edge(edge, *span, &s, level).is_some_and(within)) {
        return true;
    }
    // No path is read of a window seen through a motion, whose carrier
    // stands in its own frame and the edge in the posed one
    // (`RegionMemo::path`), so no foot is searched on it.
    if !w.posed && within_by_path(&s, feet.of_piece(way), w, region, level) {
        return true;
    }
    // About the middle: the distance to a set moves no faster than the
    // point, so the middle's distance to a point decided on the face plus
    // the piece's reach about its middle bounds every point's.
    let mid = Stretch::point(s.mid);
    let reach = hi(separation(&s.enc, &s.mid));
    // from_f64: concrete — two bounds from above, summed outward
    let about = |near: f64| within(hi(Interval::from_f64(near) + Interval::from_f64(reach)));
    if reach > level {
        return false;
    }
    about(off_boundary(boundary, &mid, level))
        || !w.posed
            && feet.at_middle(way).is_some_and(|foot| {
                about(foot.off) && region.path(w, FacePath::at(w.surface, foot.at))
            })
}

/// The distance from above from the point `p` to the nearest of a face's
/// vertices.
fn off_vertices(boundary: &Keyed<Interval>, p: &Stretch) -> f64 {
    let vertices = boundary.vertices.values();
    vertices
        .map(|v| farthest_from_vertex(v, p))
        .fold(f64::INFINITY, f64::min)
}

/// The distance from above from the point `p` to the nearest of a face's
/// vertices and edges, a closed chart's seams among them. An edge is searched
/// only as far as `reach` and as the nearest found, which a spline's search
/// needs told: it finds every branch within what it is given.
fn off_boundary(boundary: &Keyed<Interval>, p: &Stretch, reach: f64) -> f64 {
    let edges = boundary.edges.values().filter_map(Part::over);
    edges.fold(off_vertices(boundary, p), |near, (edge, span)| {
        farthest_from_edge(edge, *span, p, near.min(reach)).map_or(near, |off| near.min(off))
    })
}

/// **A place of a face's chart near a point of an edge**, and the
/// distance from that point to the carrier's point there, from above. A
/// guess and not a foot: the place is whatever a search came to, and only
/// `off`, read at the place itself, is certified.
#[derive(Clone, Copy, Debug)]
struct Foot {
    at: (f64, f64),
    off: f64,
}

/// A place of a spline's chart a search may start at, and its point there.
type Seed = ((f64, f64), Point3<f64>);

/// **The feet of an edge's points on a face's carrier.** Those a piece is
/// certified by ([`Self::at`]) are each found once for a head: consecutive
/// pieces share an end, and a halved piece's middle is its halves' end.
///
/// The feet a guess reads ([`Self::guessed`]) are not kept for them. A
/// foot's `off` is certified at its own place whatever start found it, so a
/// guess's foot would certify nothing false. But the start picks the lift of
/// an angle and the branch of a spline, and a piece's path runs between its
/// two feet: a foot found from a start far along the edge may lie a turn from
/// its neighbour, and no path between the two would do.
struct Feet<'a> {
    carrier: &'a geom::Curve3<Interval>,
    surface: &'a geom::Surface<Interval>,
    /// The carrier's singular set ([`FaceRead::singular`]).
    singular: &'a [SingularLine],
    level: f64,
    seen: std::collections::BTreeMap<u64, Option<Foot>>,
    /// The place of the last foot [`Self::guessed`] found, where its next
    /// search starts: read by guesses alone.
    last: Option<(f64, f64)>,
    /// [`Self::seed`]'s places of the chart and its points there, once asked.
    seeds: geom_core::work::OnceHere<Vec<Seed>>,
}

impl<'a> Feet<'a> {
    fn on(
        carrier: &'a geom::Curve3<Interval>,
        (surface, singular): (&'a geom::Surface<Interval>, &'a [SingularLine]),
        level: f64,
    ) -> Self {
        Self {
            carrier,
            surface,
            singular,
            level,
            seen: std::collections::BTreeMap::new(),
            last: None,
            seeds: geom_core::work::OnceHere::new(),
        }
    }

    /// The edge's speed at `t`, a plain value.
    fn rate_at(&self, t: f64) -> f64 {
        // from_f64: concrete — a parameter place the reading chose, an exact f64
        place_mid(self.carrier.deriv(Interval::from_f64(t)).norm())
    }

    /// **A place of `way` up to which the edge is no longer than `length`**,
    /// read over the whole stretch ([`Self::length_of`]) and not off the
    /// speed at one place: as near `length` as the speed's range over the
    /// step allows. `None` where that comes to `way`'s end, or goes nowhere.
    fn no_longer(&self, way: Way, length: f64) -> Option<f64> {
        let on = (length / self.rate_at(way.from)).min(way.long());
        let long = self.length_of(Way {
            to: way.at(on),
            ..way
        });
        // A shorter step is no faster at its fastest.
        let to = way.at(if long > length {
            on * (length / long)
        } else {
            on
        });
        (way.passes(to) && to != way.to).then_some(to)
    }

    /// How long the edge is over `way`, from above.
    fn length_of(&self, way: Way) -> f64 {
        let t = way.range();
        // from_f64: concrete — a parameter place the reading chose, an exact f64
        let along = Interval::from_f64(t.1) - Interval::from_f64(t.0);
        rate_over(self.carrier, t).map_or(f64::INFINITY, |rate| hi(rate.norm() * along))
    }

    /// The edge's point at `t`.
    fn point(&self, t: f64) -> Point3<Interval> {
        // from_f64: concrete — a parameter place the reading chose, an exact f64
        self.carrier.eval(Interval::from_f64(t))
    }

    /// The foot of the edge's point at `t` as a guess reads it: searched from
    /// the last one so read, and not kept ([`Self`]). None on a window seen
    /// through a motion, as none is there for a path ([`piece_within`]).
    fn guessed(&mut self, w: &FaceRead<'_>, t: f64) -> Option<Foot> {
        if w.posed {
            return None;
        }
        let foot = self.search(t, self.last.as_slice());
        // A search from the last foot stays in that foot's cell. Out of a side
        // that is a point another cell's may be the nearer one.
        let near = if self.singular.is_empty() {
            None
        } else {
            self.seed(&self.point(t))
        };
        let out = near.and_then(|at| self.out_of_a_point(t, at));
        let nearest = |a: &Foot, b: &Foot| a.off.total_cmp(&b.off);
        let foot = foot.into_iter().chain(out).min_by(nearest);
        self.last = foot.map(|f| f.at).or(self.last);
        foot
    }

    /// How far the edge's point at `t` stands from the face, by plain values,
    /// **its foot on the carrier taken for a point of the face unasked**: from
    /// the nearest of the face's boundary and that foot. It reads short where
    /// the foot is off the face, and serves to guess a place;
    /// [`Self::off_face`] is what an end is held to.
    fn apart(&mut self, (w, boundary): (&FaceRead<'_>, &Keyed<Interval>), t: f64) -> f64 {
        let off = self.guessed(w, t).map_or(f64::INFINITY, |f| f.off);
        // Well under the level the foot says enough. Near it the boundary is
        // read too: a spline's foot held to the end of its domain is not
        // the nearest point there, and reads long.
        if off <= 0.5 * self.level {
            off
        } else {
            off.min(self.off_boundary(boundary, t, 2.0 * self.level))
        }
    }

    /// **What `says` makes of how far the edge's point where `on` starts
    /// stands from the face as trimmed**, by plain values, at the least and at
    /// the most: the boundary's distance where its foot on the carrier is off
    /// the face, else the foot's where that is nearer. Past twice the level it
    /// says that much and no more.
    ///
    /// **The foot's side is asked only where `says` turns on it.** The two
    /// distances are known before it, and `says` only holds them to bars: where
    /// it makes the same of either alone, it does of the two together.
    ///
    /// **The end is a guess, and the rest shows it.** The foot is the one a
    /// search came to, so its distance is from above, and a nearer point of the
    /// face may be missed: the edge has then not left. Nothing is admitted by
    /// that, since the rest is read from below from this very point, and reads
    /// clear only where it has. A wrong end costs a valid body, which refuses
    /// at a rest that starts inside the band. A side of the chart that is a
    /// point is searched for ([`Self::out_of_a_point`]); a crease through the
    /// shared vertex, and two feet that compete beside the boundary, are not.
    ///
    /// Beside the trim a foot may be decided of neither side, and either
    /// distance be far from the other's. Where the boundary is past the level
    /// the foot is taken for the face's: a head certified up to the point has
    /// nothing else to be within the level of. Else it is taken for the side
    /// the edge goes on to: that of the first foot decided further along `on`,
    /// looked for by doubling. That is a guess, wrong where the edge crosses
    /// the trim in between, and no head is certified by it. Where none is
    /// decided the two distances differ; and on a window seen through a
    /// motion, of which no foot is read, the least is none.
    fn off_face<R: PartialEq>(
        &mut self,
        (w, boundary): (&FaceRead<'_>, &Keyed<Interval>),
        region: &mut Regions<'_>,
        on: Way,
        says: impl Fn([f64; 2]) -> R,
    ) -> R {
        let sides = self.off_boundary(boundary, on.from, 2.0 * self.level);
        if w.posed {
            return says([0.0, sides]);
        }
        let outside = says([sides; 2]);
        let Some(foot) = self.guessed(w, on.from).filter(|foot| foot.off < sides) else {
            return outside;
        };
        let inside = says([foot.off; 2]);
        if inside == outside {
            return inside;
        }
        let mut side = region.side(w, foot.at);
        if side == CellRegion::Undecided && sides > self.level {
            side = CellRegion::Inside;
        }
        let (mut t, mut past) = (on.from, self.level / self.rate_at(on.from));
        while side == CellRegion::Undecided && past > 0.0 && t != on.to {
            t = on.at(past);
            past *= 2.0;
            side = self
                .guessed(w, t)
                .map_or(CellRegion::Undecided, |foot| region.side(w, foot.at));
        }
        match side {
            CellRegion::Outside => outside,
            CellRegion::Inside => inside,
            CellRegion::Undecided => says([foot.off, sides]),
        }
    }

    /// [`off_boundary`] of the edge's point at `t`: a leave of the face only
    /// where the edge's foot is off it.
    fn off_boundary(&self, boundary: &Keyed<Interval>, t: f64, reach: f64) -> f64 {
        off_boundary(boundary, &Stretch::point(self.point(t)), reach)
    }

    /// [`off_vertices`] of the edge's point at `t`.
    fn off_vertices(&self, boundary: &Keyed<Interval>, t: f64) -> f64 {
        off_vertices(boundary, &Stretch::point(self.point(t)))
    }

    /// The feet of a piece's two ends, in the parameter's order; `None`
    /// where one is past the level, or has no foot.
    fn of_piece(&mut self, piece: Way) -> Option<[Foot; 2]> {
        let level = self.level;
        let held = |foot: Option<Foot>| foot.filter(|f| f.off <= level);
        let first = held(self.at(piece.from, &[]))?;
        let second = held(self.at(piece.to, &[first.at]))?;
        let first = self.beside(piece.from, first, second);
        let second = self.beside(piece.to, second, first);
        Some(if piece.from <= piece.to {
            [first, second]
        } else {
            [second, first]
        })
    }

    /// The foot of the edge's point at `t`, on the end of a closed spline's
    /// domain where that is nearer the place of `other`: a foot on the seam
    /// is a point of both ends. A foot half the domain or more from `other`
    /// lies on a seam's far side, and is held to the seam where that is
    /// within the level of the point: a path between the two would go the
    /// whole way round. So a piece across a seam has a path beside it
    /// wherever one of its ends lies within the level of the seam, however
    /// near.
    fn beside(&self, t: f64, foot: Foot, other: Foot) -> Foot {
        let apart = |(u, v): (f64, f64)| (u - other.at.0).abs() + (v - other.at.1).abs();
        let held = spline_domain(self.surface).map(|[us, vs]| {
            let end = |x: f64, other: f64, (lo, hi): (f64, f64)| {
                let end = if other - lo <= hi - other { lo } else { hi };
                ((x - other).abs() >= 0.5 * (hi - lo)).then_some(end)
            };
            let ((u, v), (ou, ov)) = (foot.at, other.at);
            [
                end(u, ou, us).map(|u| (u, v)),
                end(v, ov, vs).map(|v| (u, v)),
            ]
        });
        self.across(t, foot.at)
            .into_iter()
            .chain(
                held.into_iter()
                    .flatten()
                    .flatten()
                    .map(|at| self.foot_at(t, at)),
            )
            .filter(|twin| twin.off <= self.level)
            .fold(foot, |best, twin| {
                if apart(twin.at) < apart(best.at) {
                    twin
                } else {
                    best
                }
            })
    }

    /// The places across a spline's domain from one on its end, each with
    /// the distance from the edge's point at `t`: one from a side, three
    /// from a corner; none from inside the domain, and off a spline. On a
    /// closed chart they are one point; on an open one they are far off, as
    /// their distances say.
    fn across(&self, t: f64, (u, v): (f64, f64)) -> Vec<Foot> {
        let Some([us, vs]) = spline_domain(self.surface) else {
            return Vec::new();
        };
        let opposite = |x: f64, (lo, hi): (f64, f64)| {
            if x <= lo {
                hi
            } else if x >= hi {
                lo
            } else {
                x
            }
        };
        let at = (opposite(u, us), opposite(v, vs));
        let mut twins = vec![(at.0, v), at, (u, at.1)];
        twins.dedup();
        twins.retain(|&twin| twin != (u, v));
        twins
            .into_iter()
            .map(|twin| self.foot_at(t, twin))
            .collect()
    }

    /// **The foot of the edge's point at `t`, searched from `held` on a side of
    /// the chart that is a point** ([`super::Window::singular`]); `None` where
    /// `held` is on no such side.
    ///
    /// All of the side's places are the one point, and the partial along it is
    /// nothing, so a search has no step from there. The chart about the point
    /// is a fan of rays, one from each place of the side, and each of the
    /// chart's cells across the side is a sector of it, with a nearest place of
    /// its own. So each sector is searched by itself, from its ray that passes
    /// nearest the edge's point ([`nearest_ray`]), and the nearest foot is kept. The
    /// ray's own place is one too: nothing is nearer where the sector ends in
    /// a crease.
    fn out_of_a_point(&self, t: f64, held: (f64, f64)) -> Option<Foot> {
        let [us, vs] = spline_domain(self.surface)?;
        #[allow(clippy::float_cmp)] // a place held to the domain is on its end to the bit
        let on = |&&(axis, (side, _)): &&SingularLine| match axis {
            Axis::U => held.0 == side,
            Axis::V => held.1 == side,
        };
        let &(side, _) = self.singular.iter().find(on)?;
        let p = self.point(t);
        let off = p.map(place_mid) - self.surface.point_eval(held.0, held.1).map(place_mid);
        // The place of the ray from `across` nearest the point, held to the
        // domain, and how far off it is by the ray's first order at the side.
        let ray = |across: f64| {
            let (u, v) = match side {
                Axis::U => (held.0, across),
                Axis::V => (across, held.1),
            };
            let jet = self.surface.point_jet(u, v);
            let rate = match side {
                Axis::U => jet.du,
                Axis::V => jet.dv,
            }
            .map(place_mid);
            let on = off.dot(rate) / rate.dot(rate);
            let at = match side {
                Axis::U => ((u + on).clamp(us.0, us.1), v),
                Axis::V => (u, (v + on).clamp(vs.0, vs.1)),
            };
            let left = off - rate * (at.0 - u + at.1 - v);
            (left.dot(left), at)
        };
        self.sectors(side)?
            .iter()
            .filter_map(|places| {
                let sector = (*places.first()?, *places.last()?);
                let within = match side {
                    Axis::U => (us, sector),
                    Axis::V => (sector, vs),
                };
                let from =
                    nearest_ray(places, |across| ray(across).0).map(|across| ray(across).1)?;
                Some([from, settle(self.surface, within, from, &p, FOOT_STEPS)])
            })
            .flatten()
            .map(|at| self.foot_at(t, at))
            .min_by(|a, b| a.off.total_cmp(&b.off))
    }

    /// The chart's cells across a side square to `axis`, each by the seeds'
    /// places in it, in order. A cell that ends at a knot ends just short of
    /// it, where the chart's partials are still the cell's own.
    fn sectors(&self, axis: Axis) -> Option<Vec<Vec<f64>>> {
        let net = self.surface.spline_chart()?;
        let knots = match axis {
            Axis::U => net.knot_values_v(),
            Axis::V => net.knot_values_u(),
        };
        let across = |&((u, v), _): &Seed| match axis {
            Axis::U => v,
            Axis::V => u,
        };
        let mut places: Vec<f64> = self.seeds()?.iter().map(across).collect();
        places.sort_by(f64::total_cmp);
        places.dedup();
        let last = *places.last()?;
        let sector = |cell: &[f64]| {
            let end = if cell[1] < last {
                cell[1].next_down()
            } else {
                last
            };
            let inner = (places.iter().copied()).filter(|&x| cell[0] <= x && x < end);
            inner.chain([end]).collect()
        };
        Some(knots.breakpoint_values()?.windows(2).map(sector).collect())
    }

    /// The seed of a search for `p`'s foot: the nearest to it of a spline
    /// chart's seeds, which are evaluated once for a head
    /// ([`geom::NurbsSurface::each_seed`]); `None` off a spline.
    fn seed(&self, p: &Point3<Interval>) -> Option<(f64, f64)> {
        let p = p.map(place_mid);
        let far = |at: &Point3<f64>| (*at - p).dot(*at - p);
        self.seeds()?
            .iter()
            .min_by(|(_, a), (_, b)| far(a).total_cmp(&far(b)))
            .map(|(uv, _)| *uv)
    }

    /// A spline chart's seeds, evaluated once; `None` off a spline.
    fn seeds(&self) -> Option<&[Seed]> {
        let net = self.surface.spline_chart()?;
        Some(self.seeds.get_or_init(|| {
            let mut seeds = Vec::new();
            net.each_seed(|uv, at| seeds.push((uv, at.map(place_mid))));
            seeds
        }))
    }

    /// A chart place, with the distance from the edge's point at `t` to
    /// the carrier's point there.
    fn foot_at(&self, t: f64, at: (f64, f64)) -> Foot {
        // from_f64: concrete — a parameter place the reading chose, an exact f64
        let p = self.carrier.eval(Interval::from_f64(t));
        let off = hi(separation(&p, &self.surface.point_eval(at.0, at.1)));
        Foot { at, off }
    }

    /// The foot of a piece's middle, searched from its ends' feet.
    fn at_middle(&mut self, piece: Way) -> Option<Foot> {
        let seen = |t: f64| self.seen.get(&t.to_bits()).copied().flatten();
        let from: Vec<_> = [piece.from, piece.to]
            .into_iter()
            .filter_map(seen)
            .map(|f| f.at)
            .collect();
        self.at(geom::mid_param(piece.from, piece.to), &from)
    }

    /// The foot of the edge's point at `t` ([`Self::search`]), kept.
    fn at(&mut self, t: f64, from: &[(f64, f64)]) -> Option<Foot> {
        if let Some(foot) = self.seen.get(&t.to_bits()) {
            return *foot;
        }
        let foot = self.search(t, from);
        self.seen.insert(t.to_bits(), foot);
        foot
    }

    /// The foot of the edge's point at `t`: the first found within the
    /// level, searched from each place of `from` in turn; the nearest
    /// found where none is.
    fn search(&self, t: f64, from: &[(f64, f64)]) -> Option<Foot> {
        // from_f64: concrete — a parameter place the reading chose, an exact f64
        let p = self.carrier.eval(Interval::from_f64(t));
        let found = |guess| chart_place(self.surface, &p, guess).map(|at| self.foot_at(t, at));
        let nearer = |a: Foot, b: Option<Foot>| b.filter(|b| b.off < a.off).unwrap_or(a);
        let mut best: Option<Foot> = None;
        for guess in from.iter().copied().map(Some).chain([None]) {
            let start = guess.or_else(|| self.seed(&p));
            let out = start.and_then(|at| self.out_of_a_point(t, at));
            let Some(mut foot) = out.or_else(|| found(start)) else {
                continue;
            };
            // A search held at the domain's end goes on from the other end,
            // however far off that is: where the end is a seam, the point's
            // foot may lie just inside it.
            for twin in self.across(t, foot.at) {
                foot = nearer(nearer(foot, Some(twin)), found(Some(twin.at)));
            }
            best = Some(nearer(foot, best));
            if foot.off <= self.level || self.surface.spline_chart().is_none() {
                break;
            }
        }
        best
    }
}

/// The place across a sector whose ray is nearest, by how far `off` says each
/// is: the nearest of `places`, closed in on by halving between its
/// neighbours. `None` where none reads a number.
///
/// A search over the chart does not close in on it by itself where the fan
/// bends: beside a point its bend is sharper than the edge is near.
fn nearest_ray(places: &[f64], off: impl Fn(f64) -> f64) -> Option<f64> {
    let nearer = |a: &(f64, f64), b: &(f64, f64)| a.0.total_cmp(&b.0);
    let read = |across: f64| Some((off(across), across)).filter(|(off, _)| off.is_finite());
    let on = |k: usize| places.get(k).copied();
    let (k, mut best) = (0..places.len())
        .filter_map(|k| Some((k, read(places[k])?)))
        .min_by(|(_, a), (_, b)| nearer(a, b))?;
    let mut low = k.checked_sub(1).and_then(on).unwrap_or(best.1);
    let mut high = on(k + 1).unwrap_or(best.1);
    for _ in 0..RAY_STEPS {
        let (a, b) = (geom::mid_param(low, best.1), geom::mid_param(best.1, high));
        let near = [a, b].into_iter().filter_map(read).min_by(nearer);
        match near.filter(|near| near.0 < best.0) {
            Some(near) => {
                if near.1 < best.1 {
                    high = best.1;
                } else {
                    low = best.1;
                }
                best = near;
            }
            None => (low, high) = (a, b),
        }
    }
    Some(best.1)
}

/// How often [`nearest_ray`] halves: to a four thousandth of the seeds'
/// spacing, from where a search squares what is left.
///
/// All of them run, and the nearest ray they reached is the place returned.
// work-bound: unspendable — every step is taken, and the ray that a foot is sought from turns on how many
const RAY_STEPS: u32 = 12;

/// **A place of a carrier's chart near `p`'s foot**: the closed form's
/// where the carrier has one ([`geom::Surface::chart_point`]), each
/// angle on the lift within half a turn of `near`'s; on a spline a search
/// from `near`, held to the chart's domain, and `None` where none is given.
/// Nothing is certified of it, so a closed form read where its angle is
/// loose (beside a pole, an axis or an apex) is a place like any other.
///
/// [`foot_station`] reads a place too, for a reading from below, whose
/// station has to lie in a set already shown clear of the trim: it takes
/// the band's word on where the chart is singular and answers `None` there.
/// Here a place at a singular point is of use, being an end of a path.
fn chart_place(
    surface: &geom::Surface<Interval>,
    p: &Point3<Interval>,
    near: Option<(f64, f64)>,
) -> Option<(f64, f64)> {
    let at = if let Some([us, vs]) = spline_domain(surface) {
        settle(surface, (us, vs), near?, p, FOOT_STEPS)
    } else {
        // Each decision picks between names of one place, so it is taken
        // at the least band.
        let uv = surface.chart_point(*p, Band::least()).ok()?.uv;
        let (u_period, v_period) = surface.angle_periods()?;
        // Only a torus wraps in `v`: a sphere's latitude and a spindle
        // sheet's tube angle each keep to their own window.
        let v_period = v_period.filter(|_| surface.kind() == geom::SurfaceKind::Torus);
        let lift = |x: Interval, period: Option<geom_core::period::Period<Interval>>, near| {
            // from_f64: concrete — a chart place the reading chose, an exact f64
            let near = Interval::from_f64(near);
            place_mid(period.map_or(x, |p| p.near(x, near)))
        };
        let near = near.unwrap_or((place_mid(uv.x), place_mid(uv.y)));
        let v = lift(uv.y, v_period, near.1);
        (lift(uv.x, u_period, near.0), on_the_sheet(surface, v))
    };
    (at.0.is_finite() && at.1.is_finite()).then_some(at)
}

/// **A tube angle held to a spindle's sheet**; any other carrier's `v`, and
/// one on the sheet, as it is. The sheet is the arc of its meridian circle
/// on the half-plane's side of the axis, `R + r cos v ≥ 0`, and the chart
/// runs on past the apex over the circle's other arc, which sweeps the
/// other sheet. A point beside the axis may stand under that arc: its
/// nearest point of the sheet is the apex ([`geom::sheet_apex`]).
fn on_the_sheet(surface: &geom::Surface<Interval>, v: f64) -> f64 {
    let geom::Surface::Spindle { sheet, .. } = surface else {
        return v;
    };
    let (major, minor) = sheet.radii();
    let apex = geom::sheet_apex(place_mid(major), place_mid(minor)).v;
    v.clamp(-apex, apex)
}

/// The middle of a parameter range, as a place.
fn middle((t0, t1): (f64, f64)) -> Interval {
    // from_f64: concrete — a parameter place the reading chose, an exact f64
    Interval::from_f64(geom::mid_param(t0, t1))
}

/// A curve's derivative over a parameter range, enclosed; `None` where a
/// spline's does not evaluate.
fn rate_over(
    carrier: &geom::Curve3<Interval>,
    (t0, t1): (f64, f64),
) -> Option<geom_core::Vec3<Interval>> {
    match carrier {
        geom::Curve3::Nurbs(n) if t0 < t1 => n.span_deriv(t0, t1),
        _ => Some(carrier.deriv(Interval::from_bounds(t0, t1))),
    }
}

/// **The mean value's step**: how far a parameter of the range is from its
/// middle, either way, rounded outward. A form that is `f(tm)` at the middle
/// and whose derivative lies in `F′` all over the range lies in
/// `f(tm) + F′ · step`.
fn about_middle(t: (f64, f64)) -> Interval {
    Interval::from_bounds(t.0, t.1) - middle(t)
}

/// **Two enclosures of one value, met**: both where both certify, and the one
/// that does where one alone does, since each holds the value by itself.
fn met(a: Interval, b: Interval) -> Interval {
    match (a.is_certified(), b.is_certified()) {
        (true, false) => a,
        (false, true) => b,
        _ => geom_core::Real::meet_readings(a, || b),
    }
}

/// **A closed-form curve's middle over a parameter range, and its box there
/// enclosed two ways that meet**: by its form over the range, and by its
/// middle with its rate all over the range ([`about_middle`]).
///
/// The first adds up the widths of a sum's terms. At the tip of an ellipse of
/// half-axis `1e5` held half a unit away, they cancel as numbers alone, and the
/// box of a piece `1e-8` long is `6e-6` wide. The second is as wide there as the
/// piece is long, and wider than the first on a long piece, which turns.
///
/// **Why the second holds every point.** For one member of the curve and one
/// coordinate `f` of it, `f(t) = f(tm) + f′(ξ)·(t − tm)` with `ξ` in the range,
/// by the mean value theorem, and the rate encloses `f′` over the whole range.
/// The theorem wants `f` smooth there: the curve is a circle, an ellipse or a
/// spiric, each one formula, and a spline, which has knots, is not read here
/// ([`Stretch::of`]). Where only one of the two certifies, as where a
/// spiric's formula divides by zero, it is the one kept ([`met`]).
///
/// The curve's cover ([`cover_of`]) would bound it a third way, tighter on
/// pieces of about `1e-2` and longer. It is not asked: over the pairs this was
/// counted on it moved no verdict and no split.
fn about_its_middle(
    carrier: &geom::Curve3<Interval>,
    t: (f64, f64),
) -> (Point3<Interval>, Point3<Interval>) {
    let over = Interval::from_bounds(t.0, t.1);
    let (mid, form, rate) = (
        carrier.eval(middle(t)),
        carrier.eval(over),
        carrier.deriv(over),
    );
    let mean = mid + rate * about_middle(t);
    let enc = Point3::new(
        met(form.x, mean.x),
        met(form.y, mean.y),
        met(form.z, mean.z),
    );
    (mid, enc)
}

/// **A stretch of a curve, read for its distances**: the curve over a
/// parameter range `T`, its middle `c(tm)` and its enclosure `c(T)`; or a
/// point, a stretch of no length.
#[derive(Clone, Debug)]
struct Stretch<'a> {
    /// The curve and its range; `None` for a point.
    over: Option<(&'a geom::Curve3<Interval>, (f64, f64))>,
    /// The edge it is the whole of, where its maker holds one: a run from
    /// the stretch is then from that edge, as it was started.
    edge: Option<&'a RunEdge<Interval>>,
    mid: Point3<Interval>,
    enc: Point3<Interval>,
    /// [`Self::ends`]'s, once asked.
    ends: geom_core::work::OnceHere<[Point3<Interval>; 2]>,
}

impl<'a> Stretch<'a> {
    /// The stretch of `carrier` over `t`; `None` where a spline's
    /// enclosure over it does not evaluate.
    fn of(carrier: &'a geom::Curve3<Interval>, t: (f64, f64)) -> Option<Self> {
        let mid = || carrier.eval(middle(t));
        let (mid, enc) = match carrier {
            geom::Curve3::Nurbs(n) => (mid(), n.span_enclosure(t.0, t.1)?),
            // A line's form names the parameter once, and a periodic spline
            // has knots: each is read by its form alone.
            geom::Curve3::Line(_) | geom::Curve3::Periodic(_) => {
                (mid(), carrier.eval(Interval::from_bounds(t.0, t.1)))
            }
            geom::Curve3::Circle(_) | geom::Curve3::Ellipse(_) | geom::Curve3::Spiric { .. } => {
                about_its_middle(carrier, t)
            }
        };
        Some(Self {
            over: Some((carrier, t)),
            edge: None,
            mid,
            enc,
            ends: geom_core::work::OnceHere::new(),
        })
    }

    /// The point `p`.
    fn point(p: Point3<Interval>) -> Self {
        Self {
            over: None,
            edge: None,
            mid: p,
            enc: p,
            ends: geom_core::work::OnceHere::new(),
        }
    }

    /// Its two ends (a point's are the point), evaluated once for all of a
    /// face's vertices and edges.
    fn ends(&self) -> &[Point3<Interval>; 2] {
        self.ends.get_or_init(|| match self.over {
            None => [self.mid; 2],
            // from_f64: concrete — a parameter place the reading chose, an exact f64
            Some((carrier, (t0, t1))) => [t0, t1].map(|t| carrier.eval(Interval::from_f64(t))),
        })
    }

    /// Its two ends where it is straight; `None` where it bends.
    fn straight_ends(&self) -> Option<&[Point3<Interval>; 2]> {
        let bends = self.over.is_some_and(|(c, _)| c.as_line().is_none());
        (!bends).then(|| self.ends())
    }

    /// **What holds every point of it**: a line's two ends, any other
    /// curve's enclosure, a point. A spline's is its enclosure at every
    /// degree: a stretch of a straight-sided one may hold a corner.
    fn extent(&self) -> Extent {
        match (self.over, self.straight_ends()) {
            (Some(_), Some(ends)) => Extent::Straight(*ends),
            _ => Extent::Boxed(self.enc),
        }
    }

    /// Places along it, in order ([`BEND_SAMPLES`]); a point's one.
    fn samples(&self) -> Vec<Point3<f64>> {
        match self.over {
            None => vec![self.mid.map(place_mid)],
            Some((carrier, t)) => sampled(t)
                // from_f64: concrete — parameter places the reading chose, exact f64s
                .map(|t| carrier.eval(Interval::from_f64(t)).map(place_mid))
                .to_vec(),
        }
    }

    /// The curve's derivative over the range, enclosed; `None` where a
    /// spline's does not evaluate.
    fn rate(&self) -> Option<geom_core::Vec3<Interval>> {
        match self.over {
            None => Some(geom_core::Vec3::zero()),
            Some((carrier, t)) => rate_over(carrier, t),
        }
    }

    /// **The mean value**: a form of the stretch's points that is
    /// `at_mid` at its middle and whose derivative in the parameter lies
    /// in `rate` all along it lies in `at_mid + rate · (T − tm)`
    /// ([`about_middle`]).
    fn mean<V>(&self, at_mid: V, rate: V) -> V
    where
        V: core::ops::Add<Output = V> + core::ops::Mul<Interval, Output = V>,
    {
        match self.over {
            None => at_mid,
            Some((_, t)) => at_mid + rate * about_middle(t),
        }
    }
}

/// **The carrier's signed forms over a stretch**, each enclosed by its
/// mean value ([`Stretch::mean`]): the form at the middle, its gradient
/// over the stretch's enclosure along the curve's derivative; and a
/// circle's by its own angle too ([`geom::cover::arc_forms`]), where the
/// mean value reads past them by about the square of the stretch's length
/// however closely the arc follows the carrier. `None` on a
/// carrier with no closed form ([`signed_forms`]), or where a spline's
/// derivative does not evaluate.
fn forms_along(surface: &geom::Surface<Interval>, s: &Stretch<'_>) -> Option<Vec<Interval>> {
    let rate = s.rate()?;
    let (at_mid, over) = (
        signed_forms(surface, &s.mid)?,
        signed_forms(surface, &s.enc)?,
    );
    let by_angle = s
        .over
        .and_then(|(carrier, t)| geom::cover::arc_forms(surface, carrier, t));
    Some(
        at_mid
            .iter()
            .zip(&over)
            .enumerate()
            .map(|(k, ((g, _), (_, grad)))| {
                let mean = s.mean(*g, grad.dot(rate));
                by_angle.as_ref().map_or(mean, |forms| met(mean, forms[k]))
            })
            .collect(),
    )
}

/// **A stretch's greatest distance to a vertex, from above**: a straight
/// stretch's ends' (the distance to a point is convex along a line), a
/// curved one's enclosure's farthest.
///
/// The vertex is read at its stored point, which lies on the face's
/// carrier to the model's precision and not exactly. The `ε` of the
/// head's level ([`head_level`]) is what holds that residual: a head's
/// points are within the band *to the model's precision*, as the edges
/// and the surface are read as stored too.
fn farthest_from_vertex(v: &Point3<Interval>, s: &Stretch<'_>) -> f64 {
    match s.straight_ends() {
        Some(ends) => ends
            .iter()
            .map(|q| hi(separation(q, v)))
            .fold(0.0, f64::max),
        None => hi(separation(&s.enc, v)),
    }
}

/// How far a curve's rate turns over a parameter range: the rate over it
/// ([`rate_over`]) less the rate at its middle, so that what is left is the
/// turning and not the rate's rounding.
fn turning(carrier: &geom::Curve3<Interval>, t: (f64, f64)) -> Option<geom_core::Vec3<Interval>> {
    Some(rate_over(carrier, t)? - carrier.deriv(middle(t)))
}

/// **How long a difference of two curves is, from above, by its ends and by
/// how far it turns.**
///
/// Let `D` be continuous and piecewise smooth over a range of length `L`,
/// `ends` at least its length at either end, and `turns` an enclosure of
/// `L · (D′ − k)` all over the range, for one constant `k`. `D` differs
/// from the segment between its two ends by a term `E` that is zero at
/// both. Let `G = D′ − k`. At a fraction `λ` along the range, `E` is
/// `1 − λ` times `G`'s integral up to there less `λ` times its integral
/// from there, so `|E| ≤ 2λ(1 − λ)L · sup|G| ≤ ½L · sup|G|`, and
/// `|D| ≤ ends + ½|turns|`.
///
/// Any `k` serves; a rate at the middle is near all of `D′`
/// ([`turning`]). Only the ends and the rate over the whole range say
/// anything of the points between: a rate read at a few places would miss
/// what lies between them.
pub(crate) fn longest_between(ends: f64, turns: geom_core::Vec3<Interval>) -> f64 {
    // from_f64: concrete — a bound from above and a half, exact f64s
    let [ends, half] = [ends, 0.5].map(Interval::from_f64);
    hi(ends + turns.norm() * half)
}

/// **The parameters strictly inside an edge's span**: past each end's
/// bracket, low to high; `None` where the brackets meet. An end lies
/// anywhere in its bracket, so only a parameter past the bracket's far
/// side is in the span wherever the end lies.
///
/// The end vertices' certified errors are not added. The edge is the
/// stored curve over its stored span, so a foot past the bracket is a
/// point of the edge whatever the error of the vertex at its end; and
/// the reading only takes the distance to that point, from above. A
/// placement clears a stop past its error because it reads *which side*
/// of the trim a set lies on, which a trim off by that error can turn.
fn inside_span((a, b): (Interval, Interval)) -> Option<(f64, f64)> {
    let (a, b) = (place(a), place(b));
    if a.1 < b.0 {
        Some((a.1, b.0))
    } else if b.1 < a.0 {
        Some((b.1, a.0))
    } else {
        None
    }
}

/// The most steps a search for a foot takes, along an edge ([`foot_near`])
/// or over a spline's chart ([`chart_place`]). From a start within a level
/// or so of the foot each squares the error, so two or three reach rounding
/// and the loop stops itself. From farther (an ellipse whose parameter of a
/// point is not its foot, a chart's seed) the first few close the distance.
// work-bound: construction — the place reached is the one that a distance is read to
const FOOT_STEPS: u32 = 8;

/// The most pieces [`nearest_foot`]'s walk reads.
// work-bound: construction — the nearest foot found by then is the one taken
const FOOT_PIECES: u32 = 512;

/// **The parameter of `edge` the search about `p` settles at from `near`**:
/// the carrier's nearest point where it has one in closed form
/// ([`geom::Curve3::nearest`]: a line, a circle), read near `near`; else
/// Gauss–Newton on the enclosures' middles, held to `(a, b)`, from the
/// carrier's own parameter of `p` where it has an angle, or `near`. A
/// place and not a foot: nothing is certified of it.
fn foot_near(
    edge: &geom::Curve3<Interval>,
    p: &Point3<Interval>,
    near: f64,
    (a, b): (f64, f64),
) -> f64 {
    // from_f64: concrete — a parameter place the reading chose, an exact f64
    let about = Interval::from_f64(near);
    match edge.nearest(*p, about) {
        geom::Nearest::At(t) => return place_mid(t),
        geom::Nearest::Every { .. } => return near,
        geom::Nearest::Unread => {}
    }
    let seed = edge.param_near(*p, about).map_or(near, place_mid);
    let (mut t, mut last) = (seed.clamp(a, b), f64::INFINITY);
    for _ in 0..FOOT_STEPS {
        // from_f64: concrete — a parameter place the reading chose, an exact f64
        let (on, along) = edge.ders1(Interval::from_f64(t));
        let next = (t + place_mid((*p - on).dot(along) / along.dot(along))).clamp(a, b);
        let step = (next - t).abs();
        t = next;
        // Each step is far shorter than the last until they are rounding.
        if step >= last {
            break;
        }
        last = step;
    }
    t
}

/// **`p`'s nearest foot strictly inside `(a, b)` on `edge`**, where the
/// edge comes within `level` of `p`; `None` where it does not, or where
/// every foot is at an end.
///
/// An edge decided farther than `level` is left first: by its carrier's
/// clearance, or on a spline by its net's box. A line, a circle, an
/// ellipse and an oval are then searched once, from `p`'s own parameter
/// on them ([`foot_near`]).
///
/// A spline may pass near `p` on several branches, two of them ending at
/// one corner. The walk over `(a, b)` ([`geom::Curve3::point_walk`]), in
/// the edge's own parameter, leaves a piece only where it is decided
/// farther than `level` or than a foot already found, and searches from
/// each piece whose points are all within `level` of its middle. So no
/// branch that near is passed over, whatever the spline's number of
/// spans, and the foot kept is the nearest the searches reach.
/// [`FOOT_PIECES`] bounds the walk: a parametrisation that all but stalls
/// beside `p` can spend it, and the foot is then the nearest found so far.
fn nearest_foot(
    edge: &geom::Curve3<Interval>,
    p: &Point3<Interval>,
    (a, b): (f64, f64),
    level: f64,
) -> Option<f64> {
    let inside = |t: f64| a < t && t < b;
    let Some(net) = edge.whole_net() else {
        if edge.clearance(*p).is_some_and(|d| lo_signed(d) > level) {
            return None;
        }
        return Some(foot_near(edge, p, geom::mid_param(a, b), (a, b))).filter(|t| inside(*t));
    };
    let at = bvh::Aabb::from_points([*p])?;
    if geom::curves::boxes::nurbs_curve_aabb(net).separation_lo(&at) > level {
        return None;
    }
    // from_f64: concrete — a parameter place the reading chose, an exact f64
    let place = Interval::from_f64;
    let speed = geom::carrier_speed::speed_sup(edge);
    let (mut found, mut least, mut read) = (None, level, 0);
    let walked = edge.point_walk(*p, (place(a), place(b)), speed, |piece| {
        read += 1;
        if read > FOOT_PIECES {
            return geom::PieceStep::Stop(());
        }
        if lo_signed(piece.gap - piece.reach) > least {
            return geom::PieceStep::Settled;
        }
        if hi(piece.reach) > level {
            return geom::PieceStep::Halve;
        }
        let t = foot_near(edge, p, place_mid(piece.mid), (a, b));
        let gap = hi(separation(p, &edge.eval(place(t))));
        if inside(t) && gap <= least {
            (found, least) = (Some(t), gap);
        }
        geom::PieceStep::Settled
    });
    walked.ok().and(found)
}

/// **A stretch's greatest distance to a boundary edge, from above**, on
/// any carrier, where it may be within `level`: its distance to points of
/// the edge the reading chooses, one for each point of the stretch.
///
/// Let `c` be the stretch over `[t₀, t₁]`, `e` the edge's curve, and `s`
/// the affine map that takes `t₀` and `t₁` to two parameters `s₀` and
/// `s₁` strictly inside the edge's span ([`inside_span`]). Then all of `s`
/// is inside it, and `D(t) = c(t) − e(s(t))` is at least as long as
/// `c(t)`'s distance to the edge, and is bounded by its two ends and how
/// far the two curves turn ([`longest_between`]).
///
/// **The bound holds for any `s₀` and `s₁` in the span; how near it comes
/// rests on which.** They are the feet of the stretch's two ends: the
/// first end's nearest ([`nearest_foot`]), and the last end's on the same
/// branch. A foot a little off costs length, and a cut. A foot on another
/// branch costs the head: the stretch leaves that branch while it is still
/// on its own, however finely it is cut.
///
/// `None`: an end past `level` of the edge; a foot at the span's end or
/// past it; a spline whose derivative does not evaluate. On a closed edge
/// a stretch whose feet fall either side of the seam reads a map the whole
/// way round, far too long, and is cut; the stretch at the seam is its
/// vertex's.
fn farthest_from_edge(
    edge: &geom::Curve3<Interval>,
    span: (Interval, Interval),
    s: &Stretch<'_>,
    level: f64,
) -> Option<f64> {
    let (a, b) = inside_span(span)?;
    let ends = s.ends();
    let s0 = nearest_foot(edge, &ends[0], (a, b), level)?;
    let s1 = Some(foot_near(edge, &ends[1], s0, (a, b))).filter(|t| a < *t && *t < b)?;
    // from_f64: concrete — a parameter place the reading chose, an exact f64
    let at = Interval::from_f64;
    let off = |end: usize, t: f64| hi(separation(&ends[end], &edge.eval(at(t))));
    let far = off(0, s0).max(off(1, s1));
    let Some((carrier, (t0, t1))) = s.over else {
        return Some(far);
    };
    if far > level {
        return None;
    }
    let length = at(t1) - at(t0);
    let slope = (at(s1) - at(s0)) / length;
    let turned = turning(carrier, (t0, t1))? - turning(edge, (s0.min(s1), s0.max(s1)))? * slope;
    Some(longest_between(far, turned * length))
}

/// **Whether every point of a stretch is within `level` of a point of the
/// face, by a path of the face's chart beside it.**
///
/// Let `c` be the stretch over `[t₀, t₁]` and `p` the path between the
/// chart places of `feet` ([`path_beside`]). What is claimed, for every `t`
/// in the range:
/// - **`|c(t) − p(t)| ≤ level`**: [`path_beside`]'s bound;
/// - **`p(t)` is a point of the face**: `p` is the image of a connected
///   set of the chart that comes no nearer any stop of the trim than the
///   trim's error, and one of its points is decided in the face by its
///   chart point ([`crate::cell_region::path_on_face`]).
///
/// It asks nothing of the carrier's shape: a path is connected on any of
/// them. Not read through a motion.
fn within_by_path(
    s: &Stretch<'_>,
    feet: Option<[Foot; 2]>,
    w: &FaceRead<'_>,
    region: &mut Regions<'_>,
    level: f64,
) -> bool {
    feet.and_then(|feet| path_beside(s, feet, w.surface))
        .is_some_and(|(off, path)| off <= level && region.path(w, path))
}

/// **The path of a carrier's chart between the places of a stretch's two
/// ends, and how far the stretch stands from it**, from above: at every
/// `t`, `|c(t) − p(t)|` is at most the bound returned.
///
/// `c` is the stretch over `[t₀, t₁]`, `S` the chart, `q` the affine map
/// that takes `t₀` and `t₁` to the two places, and `p = S ∘ q`. `D = c − p`
/// is bounded by its lengths at the two ends and how far it turns
/// ([`longest_between`]): `c`'s turning over the whole range less the
/// path's ([`FacePath::between`], which bounds the path's own bow from its
/// chord the same way). `c` and `p` are continuous and piecewise smooth,
/// which is all that argument asks, so a crease of either is no exception.
///
/// **Nothing rests on the places.** They are guesses, exact `f64`s, and
/// `q` is defined by them: how near they lie to the true feet costs length
/// and a cut. Two an angle's turn apart make a path the whole way round,
/// which only lengthens it, and the bound with it; [`chart_place`] picks
/// the lift within half a turn. A spline's path lies in its domain, which
/// is convex, so it never crosses a seam: a stretch across one is read
/// about its middle. All else is interval arithmetic on the carriers' own
/// brackets.
///
/// `None` for a point, and where a spline's derivative does not evaluate.
fn path_beside(
    s: &Stretch<'_>,
    [from, to]: [Foot; 2],
    surface: &geom::Surface<Interval>,
) -> Option<(f64, FacePath)> {
    let (carrier, (t0, t1)) = s.over?;
    // from_f64: concrete — parameter places the reading chose, exact f64s
    let at = Interval::from_f64;
    let path = FacePath::between(surface, [from.at, to.at]);
    let turns = turning(carrier, (t0, t1))? * (at(t1) - at(t0)) - path.turns;
    Some((longest_between(from.off.max(to.off), turns), path))
}

/// Whether a carrier is a plane.
fn is_plane(surface: &geom::Surface<Interval>) -> bool {
    matches!(surface.kind(), geom::SurfaceKind::Plane)
}

/// Whether a carrier is a sphere.
fn is_sphere(surface: &geom::Surface<Interval>) -> bool {
    matches!(surface.kind(), geom::SurfaceKind::Sphere)
}

/// **A stretch's greatest distance to the whole carrier, from above**: a
/// straight stretch over a plane by its ends (the distance is the
/// magnitude of an affine form, convex along the line); any other by its
/// signed forms ([`forms_along`]), the least of their
/// greatest magnitudes, and by its middle's distance and how far it runs
/// from its middle, since a distance changes by no more than the point
/// moves. `None` on a carrier with no closed form.
fn farthest_from_carrier(surface: &geom::Surface<Interval>, s: &Stretch<'_>) -> Option<f64> {
    let nearest = |forms: Vec<Interval>| {
        forms
            .iter()
            .map(|g| hi(g.abs()))
            .fold(f64::INFINITY, f64::min)
    };
    let of = |s: &Stretch<'_>| {
        let at_mid = signed_forms(surface, &s.mid)?;
        let about = nearest(at_mid.iter().map(|(g, _)| *g).collect()) + hi((s.enc - s.mid).norm());
        Some(nearest(forms_along(surface, s)?).min(about))
    };
    match s.straight_ends() {
        Some([a, b]) if is_plane(surface) => {
            Some(of(&Stretch::point(*a))?.max(of(&Stretch::point(*b))?))
        }
        _ => of(s),
    }
}

/// **A piece's greatest distance to the whole carrier, from above**
/// ([`farthest_from_carrier`]): `carrier` over `t`, or the point `p`.
/// `None` where the bound is not finite: it says nothing of the piece, and
/// a set read at it would hold [`crate::cell_region::Near`]'s premise by an
/// infinity against itself.
pub(crate) fn piece_farthest_from_carrier(
    surface: &geom::Surface<Interval>,
    piece: &NearPiece,
) -> Option<f64> {
    let far = match piece {
        NearPiece::Point(p) => farthest_from_carrier(surface, &Stretch::point(*p)),
        NearPiece::Span(arc) => {
            let (carrier, (a, b)) = (arc.carrier(), arc.span());
            farthest_from_carrier(surface, &Stretch::of(carrier, (place(a).0, place(b).1))?)
        }
    };
    far.filter(|d| d.is_finite())
}

/// **A piece's distance from the plane through `origin` square to
/// `normal`, from below**: the magnitude of its offset, read by the mean
/// value ([`Stretch::mean`]), zero in its low end where the piece may
/// meet the plane. `None` where a spline does not evaluate.
pub(crate) fn piece_off_plane(
    (origin, normal): (Point3<Interval>, geom_core::UnitVec3<Interval>),
    piece: &NearPiece,
) -> Option<Interval> {
    let n = normal.get();
    let off = |s: Stretch<'_>| Some(s.mean((s.mid - origin).dot(n), s.rate()?.dot(n)).abs());
    match piece {
        NearPiece::Point(p) => off(Stretch::point(*p)),
        NearPiece::Span(arc) => {
            let (carrier, (a, b)) = (arc.carrier(), arc.span());
            off(Stretch::of(carrier, (place(a).0, place(b).1))?)
        }
    }
}

/// **How many idle cuts in a row stop a part's reading at the band**
/// ([`Read::AtBand`]), its low end in the band. A cut pays where it lowers
/// the bracket's high end, or where both its halves rise off the low of the
/// pair it cut: above it, or, where that low is below zero, to
/// [`BELOW_ZERO_SHARE`] of what it was when a cut last paid. Any other cut
/// is idle, one that passes over a station past the band among them.
///
/// **An idle run grows with a part's length over its gap.** Pairs are cut
/// least low first, so level by level, and a pair whose two sides are of a
/// size is cut twice before its overlap falls to its share: once on the
/// piece, once on the cell. Every first cut of a level then comes before any
/// second, and the run is about as long as the level has pairs. Beside a
/// spline face a bend is cut first ([`cut_of`]), which quarters what its side
/// adds to the overlap, and the runs are short.
///
/// **The margin is thin.** The longest idle run ended by a cut that paid, in
/// a reading that went on to clear:
///
/// | reading | cuts |
/// |---|---:|
/// | a thin lemon's lune, a point against a spindle's wall (`sweep`'s `the_football_revolves::a_thin_lemons_lune_and_half_take_no_row`, on the at-rest gate, ε 1e-9) | 215 |
/// | a thin slab's cap against the end wall leaning out past it, turned or mirrored (`sweep`'s `a_thin_slabs_end_face_is_read_whole`, asked alone, ε 1e-9) | 64 at `Interval`, 38 at `f64` |
/// | a bowed strip's caps beside its spline wall, 20,000 times as long as it is thick (`sweep`'s `a_bowed_strip_thin_beside_its_length_is_embedded`, ε 1e-9) | 31 |
/// | the tour's coil springs, asked alone, ε 1e-9 | 13 |
/// | an arc seven bands off a spline wall a million ε across, at three ε (`rows::an_arc_beside_a_spline_wall_never_clears_inside_the_band`) | 4 |
///
/// The runs are these readings' alone: no other body's is measured. So off a
/// spline face a body a little thinner than the lemon may stall, and be
/// refused at the band.
/// The constant cannot simply be raised: the slit ring's edge at the band,
/// which no cut decides, stalls at 256
/// (`share_nothing_rows::a_slit_ring_is_refused_by_the_caps_edge_across_its_slit`),
/// and at 1024 that row no longer refuses as it states.
///
/// **A part lying on the other face is not sure to stall**, since its pairs
/// go on halving their overlaps: such a reading ends at the first level of
/// more pairs than this, or at [`RUN_CUTS`], whichever comes first
/// (`rows::an_arc_on_a_wall_is_read_at_the_band_at_any_size`).
///
/// It is not `geom_core::descent`'s stop rule: that one tracks one
/// bound over rounds that each rebuild the whole object, at a patience
/// of two; this reading keeps two ends and cuts one pair a round.
// work-bound: cap — refuses as `EngineRefusal::BandGap`, whose bracket is the one reached and which does not say that this bound ended it
pub(crate) const STALL_CUTS: u32 = 256;

/// **What is left of a low below zero where a cut pays** ([`STALL_CUTS`]):
/// a cut of a pair whose two overlap along the cell's normal pays once both
/// halves' overlap is at most this share of what it was when one last paid. A
/// cut that lessens it by less is idle. Both readings of an overlap take that
/// one direction ([`along_the_normal`], [`super::piece_off_cell`]), and a
/// half's normal is its pair's but for what the cell turns, so the two
/// overlaps are measures of one thing.
///
/// A choice, between two costs. Clipped at zero instead, no cut pays until a
/// half's low passes zero, and a bowed strip 20,000 times as long as it is
/// thick, beside a spline wall, then stalls at 437 cuts. At 0.9, or where any rise pays, an arc lying on a cylinder
/// spends [`RUN_CUTS`] where it stalls at 1,033 cuts so.
pub(crate) const BELOW_ZERO_SHARE: f64 = 0.5;

/// **What the wholeness search came to** ([`a_point_clear_of`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Whole {
    /// A point of the face decided more than the band from the other
    /// face.
    Found,
    /// Every cell of the face dropped with its bound not past the band:
    /// every point of the face is decided no farther than the band from
    /// the other face. `(lo, hi)` brackets how far its farthest point
    /// stands: the greatest floor read at a station on it, and the
    /// greatest bound a cell was dropped with.
    WithinBand((f64, f64)),
    /// A cell whose bound is past the band could not be halved: the
    /// `f64` grid itself the bound.
    Floor,
    /// [`WITNESS_CELLS`] cells read, its budget, with cells still live.
    Spent,
}

/// **What the wholeness search met**, each cell's leaving, reported to
/// its [`Tally`].
#[derive(Clone, Copy, Debug)]
enum Met {
    /// A cell its region decides outside the face.
    Outside,
    /// A station off the face whose reading clears.
    ClearOff,
    /// A station the point door places off the face.
    StationOut,
    /// A station the point door does not place.
    StationUnplaced,
    /// A station whose reading is undecided.
    Undecided,
    /// A station on the face read within the band.
    InBandOn,
    /// A station off the face read within the band.
    InBandOff,
    /// A cell dropped by its bound.
    DroppedBound,
    /// A cell halved.
    Halved,
    /// A cell that does not halve.
    Unhalvable,
}

/// **The wholeness search's tally**, in a test build: the counts a row
/// reads ([`witness_stats`]) and the budget a row may set.
#[cfg(test)]
use witness_stats::Search as Tally;

/// **The wholeness search's tally**, in a build without tests: nothing,
/// each report an empty call and the budget [`WITNESS_CELLS`], so the
/// search reads the same in either build.
#[cfg(not(test))]
struct Tally;

#[cfg(not(test))]
impl Tally {
    const fn start() -> Self {
        Self
    }
    fn budget() -> u32 {
        WITNESS_CELLS
    }
    fn met(&mut self, _: Met) {}
    fn live(&mut self, _: usize) {}
    fn best(&mut self, _: f64, _: (f64, f64), _: f64) {}
    fn stop(self, _: &'static str, _: u32, _: usize) {}
}

/// **Whether the face of `mine` has a point certified more than the band
/// from the face of `other`** ([`Whole`]): its boundary's vertices and
/// edge middles, then stations of cells of its own window that its
/// point door places [`FaceContainment::In`] (points certainly on it),
/// each read as a part ([`distance_to_face`]) until one clears.
///
/// **The search is a branch and bound on how far the face stands from
/// the other.** Each live cell carries a bound from above on how far any
/// point of the face in it stands from the other face, taken least
/// along its ancestry ([`stands_within`]), and a cell whose bound is
/// not past the band holds no witness and is dropped: a face all of
/// whose cells are dropped so is decided within the band, the finding
/// DESIGN's `[topology.tiers]` refuses as ("a face refuses as within
/// the band only where every point of it is decided so"). The search
/// reads first the live cell whose parent's station stood farthest from
/// the other face's carrier ([`carrier_floor`], a distance from below,
/// read where the station is on the face), the widest among equals, and
/// halves it across its wider side, so it climbs toward where the face
/// stands off the other. A cell whose station is not on the face is
/// read after every cell read on it, nearest the face's own boundary
/// first, so a face small in its window (a cap on a whole sphere's
/// chart) is found where its boundary is rather than by gridding the
/// window. No width stops it: a
/// cell is dropped only by its bound, by its region
/// ([`CellRegion::Outside`]), or not halved at the `f64` grid, which
/// refuses as [`Whole::Floor`]. A capped cell, which the region never
/// decides, is read by its station like any other.
///
/// **What keeps a count from deciding is the bound and the order on
/// and off the face, together**, as the mutants show (the cap scan's
/// seventeen charts, `near_run_bodies::cap_rows`):
/// - **The bound** drops every cell that holds no witness. Without it
///   the hole row spends its budget on cells over the solid face; read
///   from below instead of above, it drops cells that hold the witness,
///   and caps 1.1 bands deep refuse.
/// - **Every cell on the face is read before any cell off it.** Order
///   the cells on the face toward the boundary, as the cells off it
///   are, and caps 1.1 to 1.2 bands deep refuse at the budget on eleven
///   of the seventeen charts.
/// - **The order among the cells on the face**, by their stations'
///   floors, only saves cells: kept at the parent's key, every cap still
///   clears, the most cells read before a witness rising from 228 to
///   282 on the worst chart.
///
/// The search stops at a station that clears ([`Whole::Found`]), with
/// every cell dropped by its bound ([`Whole::WithinBand`]), at a cell it
/// cannot halve ([`Whole::Floor`]), or at [`WITNESS_CELLS`] cells read
/// ([`Whole::Spent`]).
fn a_point_clear_of(
    mine: (&Keyed<Interval>, &FaceRead<'_>),
    shared: &[Point3<Interval>],
    other: &FaceRead<'_>,
    other_keyed: &Keyed<Interval>,
    region: &mut Regions<'_>,
    band: Band,
) -> Whole {
    let (mine, mine_w) = mine;
    let mid = |p: &Point3<Interval>| p.map(place_mid);
    let reach = |p: &Point3<Interval>| {
        let p = mid(p);
        shared
            .iter()
            .map(|q| (p - mid(q)).norm())
            .fold(f64::INFINITY, f64::min)
    };
    let clears = |p: Point3<Interval>, region: &mut Regions<'_>| {
        distance_to_face(&PartAt::Point(p), other, other_keyed, region, band)
    };
    // The boundary's vertices and edge middles first, farthest from what
    // the two share first.
    let mut boundary: Vec<Point3<Interval>> = mine.vertices.values().copied().collect();
    for part in mine.edges.values() {
        if let Some((carrier, span)) = part.over() {
            let t = geom::mid_param(place(span.0).0, place(span.1).1);
            // from_f64: concrete — a parameter place the reading chose, an exact f64
            boundary.push(carrier.eval(Interval::from_f64(t)));
        }
    }
    boundary.sort_by(|a, b| reach(b).total_cmp(&reach(a)));
    // A cell whose station is not on the face is ordered by how near it
    // comes to the face's own boundary, nearest first and behind every
    // cell read on the face: a face small in its window lies where its
    // boundary is.
    let toward_the_face = |cell: &Cell| {
        -boundary
            .iter()
            .map(|p| lo(separation(&cell.enc, p)))
            .fold(f64::INFINITY, f64::min)
    };
    if boundary
        .iter()
        .any(|&p| matches!(clears(p, region), Read::Clear))
    {
        return Whole::Found;
    }
    // Then stations away from the boundary, which a face whose boundary
    // lies wholly within the band of the other (a cap on a rim it
    // shares) needs, climbing toward its farthest point.
    // (the floor its station stood at, its bound, its width, the cell)
    let mut live = vec![(0.0_f64, f64::INFINITY, width(&mine_w.root.enc), mine_w.root)];
    // How far the face's farthest point stands, as read so far.
    let mut farthest = (0.0_f64, 0.0_f64);
    let mut floored = false;
    let mut read = 0;
    let mut tally = Tally::start();
    let budget = Tally::budget();
    let search = geom_core::work::Search::open();
    while let Some(k) = live
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.0.total_cmp(&b.0).then(a.2.total_cmp(&b.2)))
        .map(|(k, _)| k)
    {
        search.round();
        tally.live(live.len());
        if read >= budget {
            tally.stop("budget", read, live.len());
            return Whole::Spent;
        }
        read += 1;
        let (key, bound, w, cell) = live.swap_remove(k);
        let placed = region.ask(mine_w, cell);
        if placed == CellRegion::Outside {
            tally.met(Met::Outside);
            continue;
        }
        let uv = centre(cell.u, cell.v);
        let station = mine_w.surface.point_jet(uv.0, uv.1).point;
        let at_station = if placed == CellRegion::Inside {
            Some(FaceContainment::In)
        } else {
            region.station(mine_w, uv)
        };
        let on = matches!(at_station, Some(FaceContainment::In));
        if at_station.is_none() {
            tally.met(Met::StationUnplaced);
        } else if !on {
            tally.met(Met::StationOut);
        }
        let bound = match clears(station, region) {
            Read::Clear if on => {
                tally.stop("found", read, live.len());
                return Whole::Found;
            }
            Read::InBand(length) => {
                if on {
                    tally.met(Met::InBandOn);
                } else {
                    tally.met(Met::InBandOff);
                }
                bound.min(hi(length) + w)
            }
            Read::Clear => {
                tally.met(Met::ClearOff);
                bound
            }
            Read::Undecided(..) | Read::AtBand(_) => {
                tally.met(Met::Undecided);
                bound
            }
        };
        let bound = bound.min(stands_within(cell, other, region, band));
        let key = if on {
            let floor = carrier_floor(other.surface, &station);
            farthest.0 = farthest.0.max(floor);
            tally.best(floor, uv, w);
            floor
        } else {
            key.min(toward_the_face(&cell))
        };
        if !past_the_band(bound, band) {
            tally.met(Met::DroppedBound);
            farthest.1 = farthest.1.max(bound);
            continue;
        }
        let Some(halves) = cell_halves(&cell, mine_w) else {
            tally.met(Met::Unhalvable);
            floored = true;
            continue;
        };
        tally.met(Met::Halved);
        for cell in halves {
            live.push((key, bound, width(&cell.enc), cell));
        }
    }
    if floored {
        tally.stop("floor", read, 0);
        return Whole::Floor;
    }
    tally.stop("within", read, 0);
    Whole::WithinBand(farthest)
}

/// **How far any point of a face's cell stands from the face of
/// `other`, from above, by its foot**: where the foot on `other`'s
/// carrier of every point of the cell's enclosure lies in a cell of
/// `other`'s window its region decides [`CellRegion::Inside`], every
/// such foot is a point of that face, so each point of the cell stands
/// from the face no farther than from its foot: the greatest magnitude
/// of the carrier's signed distance over the enclosure
/// (`carrier_distance::distance`). Unbounded where the carrier has no
/// foot or no signed distance in closed form, where its chart reads
/// the foot singular, or where the foot's chart box does not lie in a
/// cell of the window the region decides inside.
fn stands_within(cell: Cell, other: &FaceRead<'_>, region: &mut Regions<'_>, band: Band) -> f64 {
    let surface = other.surface;
    let Some((d, _, _)) = carrier_distance::distance(surface, cell.enc) else {
        return f64::INFINITY;
    };
    let Some(foot) = surface.foot(cell.enc) else {
        return f64::INFINITY;
    };
    let Ok(at) = surface.chart_point(foot, band) else {
        return f64::INFINITY;
    };
    if at.singular {
        return f64::INFINITY;
    }
    let (Some(u), Some(v)) = (at.uv.x.certified_bracket(), at.uv.y.certified_bracket()) else {
        return f64::INFINITY;
    };
    let root = other.root;
    // A periodic channel's chart reads the foot in its canonical turn;
    // the window may hold it a turn along.
    let within = |(lo, hi): (f64, f64), (r0, r1): (f64, f64)| {
        [0.0, crate::injective::TURN, -crate::injective::TURN]
            .into_iter()
            .map(|turn| (lo + turn, hi + turn))
            .find(|&(lo, hi)| r0 <= lo && hi <= r1)
    };
    let (Some(u), Some(v)) = (within(u.pair(), root.u), within(v.pair(), root.v)) else {
        return f64::INFINITY;
    };
    if region.ask(other, (other.cell_on)(u, v)) != CellRegion::Inside {
        return f64::INFINITY;
    }
    hi(d).max(-lo_signed(d))
}

/// **Where the asks' time goes** (test support): inside `armed`, each
/// reading [`ask`] makes (a part's distance, an edge's heads, a rest's
/// distance, a wholeness search) is
/// timed and tallied by its kind, on this thread. Off the test build, a
/// reading is only run.
pub(crate) mod ask_times {
    /// The kind of a reading [`super::ask`] makes.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub(crate) enum Kind {
        Part,
        Head,
        Rest,
        Whole,
    }

    #[cfg(test)]
    std::thread_local! {
        static TALLY: std::cell::RefCell<Option<std::collections::BTreeMap<Kind, (u32, f64)>>> =
            const { std::cell::RefCell::new(None) };
    }

    /// `f`, timed into the tally where `armed` runs it.
    pub(crate) fn timed<R>(kind: Kind, f: impl FnOnce() -> R) -> R {
        #[cfg(test)]
        if TALLY.with(|t| t.borrow().is_some()) {
            let start = std::time::Instant::now();
            let out = f();
            let secs = start.elapsed().as_secs_f64();
            TALLY.with(|t| {
                if let Some(tally) = t.borrow_mut().as_mut() {
                    let entry = tally.entry(kind).or_default();
                    entry.0 += 1;
                    entry.1 += secs;
                }
            });
            return out;
        }
        let _ = kind;
        f()
    }

    /// `f` run with the readings it makes tallied: per kind, how many and
    /// their seconds.
    #[cfg(test)]
    pub(crate) fn armed(f: impl FnOnce()) -> Vec<(Kind, u32, f64)> {
        TALLY.with(|t| *t.borrow_mut() = Some(std::collections::BTreeMap::new()));
        f();
        TALLY
            .with(|t| t.borrow_mut().take())
            .unwrap_or_default()
            .into_iter()
            .map(|(kind, (n, secs))| (kind, n, secs))
            .collect()
    }
}

/// **What the wholeness search met, counted** (test support): per
/// search, the cells read and how each was left, and why the search
/// stopped, so a row can name what decided a refusal.
#[cfg(test)]
pub(crate) mod witness_stats {
    use std::cell::RefCell;

    /// One search's counts.
    #[derive(Clone, Debug, Default)]
    pub(crate) struct Search {
        pub read: u32,
        pub outside: u32,
        pub clear_off: u32,
        pub station_out: u32,
        pub station_unplaced: u32,
        pub undecided: u32,
        pub in_band_on: u32,
        pub in_band_off: u32,
        pub dropped_bound: u32,
        pub halved: u32,
        pub unhalvable: u32,
        pub most_live: usize,
        pub stop: &'static str,
        pub live_at_stop: usize,
        pub best: (f64, (f64, f64), f64),
    }

    thread_local! {
        static SEARCHES: RefCell<Vec<Search>> = const { RefCell::new(Vec::new()) };
        static BUDGET: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) };
    }

    /// The search's budget on this thread: `WITNESS_CELLS`, or the
    /// count a row set with [`with_budget`].
    pub(crate) fn budget() -> u32 {
        BUDGET.with(|b| b.get()).unwrap_or(super::WITNESS_CELLS)
    }

    /// Runs `f` with the search's budget at `cells`.
    pub(crate) fn with_budget<R>(cells: u32, f: impl FnOnce() -> R) -> R {
        let was = BUDGET.with(|b| b.replace(Some(cells)));
        let out = f();
        BUDGET.with(|b| b.set(was));
        out
    }

    impl Search {
        pub(super) fn start() -> Self {
            Self::default()
        }

        pub(super) fn budget() -> u32 {
            budget()
        }

        pub(super) fn met(&mut self, met: super::Met) {
            use super::Met as M;
            let n = match met {
                M::Outside => &mut self.outside,
                M::ClearOff => &mut self.clear_off,
                M::StationOut => &mut self.station_out,
                M::StationUnplaced => &mut self.station_unplaced,
                M::Undecided => &mut self.undecided,
                M::InBandOn => &mut self.in_band_on,
                M::InBandOff => &mut self.in_band_off,
                M::DroppedBound => &mut self.dropped_bound,
                M::Halved => &mut self.halved,
                M::Unhalvable => &mut self.unhalvable,
            };
            *n += 1;
        }

        pub(super) fn live(&mut self, live: usize) {
            self.most_live = self.most_live.max(live);
        }

        pub(super) fn best(&mut self, floor: f64, uv: (f64, f64), w: f64) {
            if floor > self.best.0 {
                self.best = (floor, uv, w);
            }
        }

        /// Ends the search's count, `read` cells read and `live` still
        /// live, and keeps it for [`take`].
        pub(super) fn stop(mut self, why: &'static str, read: u32, live: usize) {
            self.read = read;
            self.stop = why;
            self.live_at_stop = live;
            SEARCHES.with(|v| v.borrow_mut().push(self));
        }
    }

    /// The searches since the last take, in order.
    pub(crate) fn take() -> Vec<Search> {
        SEARCHES.with(|v| std::mem::take(&mut *v.borrow_mut()))
    }
}

/// **Whether a pair is asked its rests** (`docs/DESIGN.md`
/// `[topology.tiers]`, "an unshared edge that meets what they share"),
/// decided from the body's scalar here and nowhere else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RestAsk {
    /// Asked: each rest is read ([`split`]).
    Asked,
    /// **Stood down at a box scalar** (`Interval`, and `Sym` and a dual
    /// over it): no rest is read, and those edges keep the cell walk's
    /// reading alone. The rest is read off the edge's points and the
    /// other face's carrier as separate enclosures, so over a family of
    /// bodies the family's width stands between them where every member
    /// has its head and its rest.
    ///
    /// The condition reads the scalar's kind and no width, so a body at
    /// `Interval` that is no family (one point body, a few ulps wide)
    /// stands down with the families: no width tells the two apart but by
    /// a length chosen here.
    StoodDown,
}

impl RestAsk {
    /// The ask at the body scalar `T`: asked where a value is one float
    /// ([`geom_brep::ValueLanes::ROUNDED`]).
    pub(super) const fn at<T: geom_brep::ScalarLanes>() -> Self {
        if T::ROUNDED {
            Self::Asked
        } else {
            Self::StoodDown
        }
    }
}

/// **The asks of the pair of windows `x` and `y`**, which share `sh`
/// ([module docs](self)): `None` where every part and every rest of each
/// clears and each face with neither has a point clear of the other; else
/// the first finding, typed by what stopped it:
/// - a part or a rest read inside the band: an [`EngineRefusal::Sliver`]
///   naming the shared cell, the part's side and key and the distance
///   found;
/// - an edge its heads hold whole ([`Split::NoRest`]): a `Sliver` naming
///   it as [`StrangerPart::WholeEdge`];
/// - a rest read inside the band or stalled at it after a head that
///   stopped short of where the edge leaves the band
///   ([`short_head`]): a stop naming the edge and how far its head
///   reached ([`CellBudget::HeadCuts`], [`CellFloor::Head`]);
/// - a face with no part and no rest, every point of it decided within
///   the band of the other ([`Whole::WithinBand`]): a `Sliver` naming the
///   face as its part ([`StrangerPart::Face`]) and how far its farthest
///   point stands. `[topology.tiers]` mandates the refusal; that it is a
///   `Sliver` naming the face is this module's shape, not the clause's;
/// - a part's or a rest's reading stalled with its low end in the band
///   ([`STALL_CUTS`]): an [`EngineRefusal::BandGap`] naming the part and
///   its bracket;
/// - a part's or a rest's reading undecided at its budget: an
///   [`EngineRefusal::BracketBudget`] naming the part and its bracket;
/// - one undecided at the cutter's floor: [`CellFloor::Run`], naming
///   the part;
/// - a face with neither whose search for a point clear of the other
///   spent its budget ([`CellBudget::WitnessCells`]) or met a cell it
///   cannot halve ([`CellFloor::Witness`]).
pub(super) fn ask(
    (x, y): (&FaceRead<'_>, &FaceRead<'_>),
    sh: &Shared,
    rest_ask: RestAsk,
    region: &mut Regions<'_>,
    band: Band,
) -> Option<EngineRefusal> {
    let pair = AskedPair {
        // A shared cell no rule names (an edge index that does not resolve)
        // is named by the face, as the walk names it; the asks are asked all
        // the same.
        shared: sh.cell(x.boundary).unwrap_or(SharedCell::Face(x.face)),
        a: x.face,
        b: y.face,
    };
    let (kx, ky) = (Keyed::of(x.boundary), Keyed::of(y.boundary));
    let sides = [
        (&kx, x, y, &ky, Which::First),
        (&ky, y, x, &kx, Which::Second),
    ];
    for (mine, w, face, theirs, of) in sides {
        // A part with no geometry and no point to read it at is one no
        // reading can read: the pair refuses, as an enclosure that did
        // not evaluate.
        let Ok(parts) = mine.parts_beside(theirs) else {
            return Some(EngineRefusal::PoisonEnclosure {
                a: x.face,
                b: y.face,
            });
        };
        let rests = match rest_ask {
            RestAsk::Asked => mine.rests_beside(theirs),
            RestAsk::StoodDown => Vec::new(),
        };
        let other = (face, theirs);
        let refusal = if parts.is_empty() && rests.is_empty() {
            ask_whole(pair, of, (mine, w), other, region, band)
        } else {
            // One that clears is a point of the face more than the band
            // from the other, so the face is not searched for one.
            parts
                .into_iter()
                .find_map(|(stranger, at)| {
                    let read = ask_times::timed(ask_times::Kind::Part, || {
                        distance_to_face(&at, face, theirs, region, band)
                    });
                    pair.refused(read, of, stranger)
                })
                .or_else(|| {
                    rests
                        .iter()
                        .find_map(|rest| ask_rest(pair, of, rest, other, region, band))
                })
        };
        if refusal.is_some() {
            return refusal;
        }
    }
    None
}

/// The two faces an ask is of, and the cell they share: what its refusals
/// name.
#[derive(Clone, Copy)]
struct AskedPair {
    shared: SharedCell,
    a: FaceKey,
    b: FaceKey,
}

impl AskedPair {
    fn budget(self, stop: CellBudget) -> EngineRefusal {
        EngineRefusal::Budget {
            stop,
            a: self.a,
            b: self.b,
        }
    }

    fn floor(self, at: CellFloor) -> EngineRefusal {
        EngineRefusal::Floor {
            at,
            a: self.a,
            b: self.b,
        }
    }

    fn near(self, of: Which, stranger: StrangerPart, length: (f64, f64)) -> Option<Box<NearPart>> {
        Some(Box::new(NearPart {
            shared: self.shared,
            of,
            stranger,
            length,
        }))
    }

    fn sliver(self, of: Which, stranger: StrangerPart, length: (f64, f64)) -> EngineRefusal {
        EngineRefusal::Sliver {
            predicate: ClearanceRead::SelfGap.erased(),
            a: self.a,
            b: self.b,
            near: self.near(of, stranger, length),
        }
    }

    /// What the reading of `stranger`'s distance refuses by; `None` where
    /// it clears.
    fn refused(self, read: Read, of: Which, stranger: StrangerPart) -> Option<EngineRefusal> {
        Some(match read {
            Read::Clear => return None,
            Read::InBand(length) => self.sliver(of, stranger, (lo(length), hi(length))),
            Read::Undecided(RunStop::Cuts, separation) => EngineRefusal::BracketBudget {
                predicate: ClearanceRead::SelfGap.erased(),
                a: self.a,
                b: self.b,
                stop: super::BracketBudget::Pairs {
                    max_bracket_pairs: RUN_CUTS as usize,
                },
                separation,
                near: self.near(of, stranger, separation),
            },
            Read::Undecided(RunStop::Floor, _) => self.floor(CellFloor::Run { of, stranger }),
            Read::AtBand(separation) => EngineRefusal::BandGap {
                predicate: ClearanceRead::SelfGap.erased(),
                a: self.a,
                b: self.b,
                separation,
                near: self.near(of, stranger, separation),
            },
        })
    }
}

/// One rest's ask: its heads split off, and what is left asked its distance
/// as a part is.
fn ask_rest(
    pair: AskedPair,
    of: Which,
    rest: &Rest<'_, Interval>,
    (face, theirs): (&FaceRead<'_>, &Keyed<Interval>),
    region: &mut Regions<'_>,
    band: Band,
) -> Option<EngineRefusal> {
    let (carrier, ends) = rest.edge.parts();
    let span = (place(ends.0).0, place(ends.1).1);
    let (cut, _) = ask_times::timed(ask_times::Kind::Head, || {
        split(carrier, span, rest.on, face, theirs, region, band)
    });
    let Split::Rest {
        span: (a, b),
        stops,
    } = cut
    else {
        let whole = StrangerPart::WholeEdge(rest.key);
        return Some(pair.sliver(of, whole, (0.0, head_level(band))));
    };
    // The rest is another span than its edge's, so its runs start afresh: no
    // caller holds one started.
    // from_f64: concrete — the hand-overs' parameters, exact f64 places
    let left = RunEdge::new(
        carrier.clone(),
        (Interval::from_f64(a), Interval::from_f64(b)),
    );
    let at = PartAt::Edge(&left);
    let read = ask_times::timed(ask_times::Kind::Rest, || {
        distance_to_face(&at, face, theirs, region, band)
    });
    let short = matches!(read, Read::InBand(_) | Read::AtBand(_))
        .then(|| {
            let heads = [(span.0, a, stops[0]), (span.1, b, stops[1])];
            short_head(pair, rest, heads, face, theirs, region, band)
        })
        .flatten();
    short.map_or_else(
        || pair.refused(read, of, StrangerPart::Rest(rest.key)),
        Some,
    )
}

/// The wholeness ask of the face of `w`, which has no part and no rest: a
/// point of it more than the band from the other.
fn ask_whole(
    pair: AskedPair,
    of: Which,
    (mine, w): (&Keyed<Interval>, &FaceRead<'_>),
    (face, theirs): (&FaceRead<'_>, &Keyed<Interval>),
    region: &mut Regions<'_>,
    band: Band,
) -> Option<EngineRefusal> {
    let at: Vec<Point3<Interval>> = mine
        .vertices
        .iter()
        .filter(|(v, _)| theirs.vertices.contains_key(v))
        .map(|(_, &p)| p)
        .collect();
    match ask_times::timed(ask_times::Kind::Whole, || {
        a_point_clear_of((mine, w), &at, face, theirs, region, band)
    }) {
        Whole::Found => None,
        Whole::WithinBand(length) => Some(pair.sliver(of, StrangerPart::Face(w.face), length)),
        Whole::Floor => Some(pair.floor(CellFloor::Witness)),
        Whole::Spent => Some(pair.budget(CellBudget::WitnessCells {
            max_witness_cells: WITNESS_CELLS,
        })),
    }
}

/// **The head that stopped short of where its edge leaves the band**, as
/// what it refuses by; `None` where no head did. A rest read inside
/// the band after such a head may be the head's own stretch left unread, so
/// it is a stop of the reading and not a distance found.
///
/// A head stopped short where its last point is still within the band, read
/// from above by the strata it was followed by ([`piece_within`]). One that
/// ran out to its edge's leave ends past the band's top, so what its rest
/// reads in the band is the rest's own. [`HeadStop`] is read by plain values
/// and does not say whether the head was short; it says whether a budget or
/// a floor names it. Each of `heads` is the end it was read from, where it
/// reached and its stop, `None` where no head was read from that end
/// ([`Split::Rest`]).
fn short_head(
    pair: AskedPair,
    rest: &Rest<'_, Interval>,
    heads: [(f64, f64, Option<HeadStop>); 2],
    face: &FaceRead<'_>,
    theirs: &Keyed<Interval>,
    region: &mut Regions<'_>,
    band: Band,
) -> Option<EngineRefusal> {
    let carrier = rest.edge.carrier();
    // from_f64: concrete — parameters of the edge the reading chose, exact f64 places
    let at = |t: f64| carrier.eval(Interval::from_f64(t));
    heads.into_iter().find_map(|(end, last, stop)| {
        let stop = stop?;
        let mut feet = Feet::on(carrier, (face.surface, face.singular), band.escalate());
        let point = Way::along((last, last), false);
        let within = piece_within(&mut feet, point, face, theirs, region);
        within.then(|| {
            let (edge, reached) = (rest.key, hi(separation(&at(end), &at(last))));
            match stop {
                HeadStop::Inside(RunStop::Cuts) | HeadStop::Past(RunStop::Cuts) => {
                    pair.budget(CellBudget::HeadCuts {
                        edge,
                        reached,
                        max_run_cuts: RUN_CUTS,
                    })
                }
                HeadStop::Leave
                | HeadStop::Inside(RunStop::Floor)
                | HeadStop::Past(RunStop::Floor) => pair.floor(CellFloor::Head { edge, reached }),
            }
        })
    })
}

#[cfg(test)]
#[path = "head_end_rows.rs"]
mod head_end_rows;

#[cfg(test)]
#[path = "path_rows.rs"]
mod path_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod feet_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod axis_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod about_its_middle_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod spline_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(super) mod rows {
    use geom::{Curve3, Surface};
    use geom_brep::RunEdge;
    use geom_core::{Interval, Point3, Tol, UnitVec3, Vec3};

    use super::super::Cell;
    use super::{
        Stretch, along_the_normal, carrier_floor, lo_signed, off_carrier_along, off_cover_along,
        off_round_along, piece_of,
    };
    use crate::test_support_fixtures::exact_segment;

    /// The carriers a floor reads, posed about a generic axis and off the
    /// origin: a plane, a sphere, a spheroid flat and one long, a cylinder,
    /// a cone, a ring torus and the two sheets of a spindle.
    pub(super) fn carriers() -> Vec<(&'static str, Surface<f64>)> {
        let o = Point3::new(0.3, -0.2, 0.1);
        let axis = Vec3::new(1.0, 2.0, 3.0);
        let u = Vec3::new(3.0, 0.0, -1.0);
        let frame = || geom::Frame::new(o, axis, u);
        let tol = Tol::witness();
        vec![
            ("plane", Surface::Plane { frame: frame() }),
            (
                "sphere",
                Surface::Sphere {
                    frame: frame(),
                    radius: geom::Radius::fixture(0.7, tol),
                },
            ),
            (
                "flat spheroid",
                Surface::Spheroid {
                    frame: frame(),
                    radii: geom::SpheroidRadii::fixture(0.9, 0.3, tol),
                },
            ),
            (
                "long spheroid",
                Surface::Spheroid {
                    frame: frame(),
                    radii: geom::SpheroidRadii::fixture(0.3, 0.9, tol),
                },
            ),
            (
                "cylinder",
                Surface::Cylinder {
                    frame: frame(),
                    radius: geom::Radius::fixture(0.7, tol),
                },
            ),
            (
                "cone",
                Surface::Cone(geom::Cone::at_apex(
                    frame(),
                    geom::ConeSlope::fixture_half_angle(0.4),
                )),
            ),
            (
                "torus",
                Surface::Torus {
                    frame: frame(),
                    ring: geom::RingTorus::fixture(1.0, 0.3, tol),
                },
            ),
            (
                "apple",
                Surface::Spindle {
                    frame: frame(),
                    sheet: geom::SpindleSheet::fixture(0.4, 0.8, tol),
                },
            ),
            (
                "lemon",
                Surface::Spindle {
                    frame: frame(),
                    sheet: geom::SpindleSheet::fixture(-0.4, 0.8, tol),
                },
            ),
        ]
    }

    /// **The reading along a cell's normal is a distance from below,
    /// however badly the normal suits the cell** ([`along_the_normal`]):
    /// every piece of [`pieces`] and its middle point, against cells of
    /// each curved carrier and of a spline patch, from a hundredth to a
    /// third of its chart across, read no farther than the least distance
    /// a dense sample of both finds. The row's own premise: some wide
    /// cell's reading is weak, under half the sampled least where that is a
    /// tenth or more, and some small one's is within a hundredth of it. A
    /// capped cell and a plane's have none.
    #[test]
    fn a_reading_along_a_cells_normal_is_a_distance_from_below_at_any_normal() {
        const N: u32 = 4;
        let mut roster = carriers();
        roster.push((
            "spline",
            Surface::Nurbs(std::sync::Arc::new(crate::fixtures::bowed_patch())),
        ));
        let at = |(a, b): (f64, f64), i: u32| a + (b - a) * f64::from(i) / f64::from(N);
        let (mut weak, mut near) = (0, 0);
        for (name, surface) in roster {
            let lifted = surface.clone().fixture_at(geom_core::lift::Certified);
            // A chart window clear of every pole and apex, and the pieces
            // about it.
            let ((u0, v0), reach, about) = match name {
                "spline" => ((0.45, 0.55), 0.4, carriers().remove(0).1),
                "cone" => ((0.8, 0.9), 0.6, surface.clone()),
                _ => ((0.8, 0.3), 0.9, surface.clone()),
            };
            for share in [0.01, 1.0] {
                let half = reach * share;
                let (u, v) = ((u0 - half, u0 + half), (v0 - half, v0 + half));
                let cell = Cell::bare(&lifted, u, v);
                let capped = Cell {
                    capped: true,
                    ..cell
                };
                let on: Vec<Point3<f64>> = (0..=N)
                    .flat_map(|i| (0..=N).map(move |j| (i, j)))
                    .map(|(i, j)| surface.eval(at(u, i), at(v, j)))
                    .collect();
                for (carrier, t) in pieces(&about) {
                    let lifted_carrier = carrier.clone().fixture_at(geom_core::lift::Certified);
                    let whole = Stretch::of(&lifted_carrier, t).unwrap();
                    let middle = Stretch::point(whole.mid);
                    let m = f64::midpoint(t.0, t.1);
                    for (stretch, over) in [(&whole, t), (&middle, (m, m))] {
                        if name == "plane" {
                            assert_eq!(along_the_normal(stretch, &lifted, cell), None);
                            continue;
                        }
                        assert_eq!(along_the_normal(stretch, &lifted, capped), None);
                        let Some(low) = along_the_normal(stretch, &lifted, cell) else {
                            panic!("{name}, {share}: no reading");
                        };
                        let least = (0..=N)
                            .map(|i| carrier.eval(at(over, i)))
                            .flat_map(|p| on.iter().map(move |q| p.distance(*q)))
                            .fold(f64::INFINITY, f64::min);
                        assert!(
                            low <= least * (1.0 + 1e-12),
                            "{name}, {share}: read {low}, sampled {least}"
                        );
                        if least >= 0.1 {
                            weak += u32::from(share == 1.0 && low < 0.5 * least);
                            near += u32::from(share < 0.1 && low > 0.99 * least);
                        }
                    }
                }
            }
        }
        assert!(weak > 0 && near > 0, "weak {weak}, near {near}");
    }

    /// **The reading along a cell's normal counts the whole extent of each
    /// of the cell's sides** ([`along_the_normal`]): against a point just
    /// past a corner of a cell bent more than a radian along one side and a
    /// thousandth along the other, below its chord. The corner is the cell's
    /// nearest point there, and the other side adds nothing to hide a short
    /// one: a cylinder's cell bent along `u`, a torus's along `v`. Red where
    /// that side's mean value is taken over half its extent.
    #[test]
    fn a_reading_along_a_cells_normal_counts_each_sides_whole_extent() {
        // On axes square to the box's, so that its enclosures hide nothing.
        let frame = geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x());
        let radius = geom::Radius::fixture(0.7, Tol::witness());
        let cylinder = Surface::Cylinder { frame, radius };
        let ring = geom::RingTorus::fixture(1.0, 0.3, Tol::witness());
        let torus = Surface::Torus { frame, ring };
        let (bent, thin) = ((0.1, 2.5), (0.0, 0.001));
        for (wanted, surface, u, v) in [
            ("cylinder", cylinder, bent, thin),
            ("torus", torus, thin, bent),
        ] {
            let lifted = surface.clone().fixture_at(geom_core::lift::Certified);
            let centre = (f64::midpoint(u.0, u.1), f64::midpoint(v.0, v.1));
            let middle = surface.eval(centre.0, centre.1);
            let normal = surface.normal(centre.0, centre.1);
            for corner in [(u.0, v.0), (u.1, v.1)] {
                let q = surface.eval(corner.0, corner.1);
                // Away from the middle: the side the corner stands on.
                let side = if normal.dot(q - middle) < 0.0 {
                    -1.0
                } else {
                    1.0
                };
                let off = 0.01;
                let p = q + normal * (side * off);
                let stretch = Stretch::point(p.map(|x| Interval::from_bounds(x, x)));
                let low = along_the_normal(&stretch, &lifted, Cell::bare(&lifted, u, v)).unwrap();
                assert!(
                    low <= off * (1.0 + 1e-12),
                    "{wanted} at {corner:?}: read {low}"
                );
            }
        }
    }

    /// The least distance from `p` to a surface of revolution over its own
    /// points, read off its chart and no closed form: along the meridian
    /// at `p`'s azimuth, where the nearest point lies (a cone's other
    /// nappe is on the meridian across from it), in so many `passes`
    /// ([`least_over`]). Never less than the least distance.
    pub(super) fn to_its_points(surface: &Surface<f64>, p: Point3<f64>, passes: u32) -> f64 {
        use core::f64::consts::{FRAC_PI_2, PI};
        let (x, y, _) = surface.frame().unwrap().local(p);
        let u = y.atan2(x);
        let of = |u: f64, span| least_over(span, passes, |v| (surface.eval(u, v) - p).norm()).1;
        match surface {
            Surface::Sphere { .. } | Surface::Spheroid { .. } => of(u, (-FRAC_PI_2, FRAC_PI_2)),
            Surface::Torus { .. } => of(u, (-PI, PI)),
            Surface::Spindle { sheet, .. } => {
                let (major, minor) = sheet.radii();
                let end = (-major / minor).acos();
                of(u, (-end, end))
            }
            Surface::Cone(_) => of(u, (0.0, 8.0)).min(of(u + PI, (-8.0, 0.0))),
            Surface::Cylinder { .. } => of(u, (-8.0, 8.0)),
            _ => unreachable!("a surface of revolution"),
        }
    }

    /// Where `f` is least over `span` and its value there: the best of a
    /// coarse pass, closed in on by each of the `passes` after it, so a
    /// value `f` takes.
    fn least_over((first, last): (f64, f64), passes: u32, f: impl Fn(f64) -> f64) -> (f64, f64) {
        let mut best = (first, f64::INFINITY);
        let (mut lo, mut hi) = (first, last);
        for _ in 0..passes {
            let step = (hi - lo) / 32.0;
            for i in 0..=32 {
                let at = (lo + step * f64::from(i)).clamp(first, last);
                let d = f(at);
                if d < best.1 {
                    best = (at, d);
                }
            }
            (lo, hi) = ((best.0 - step).max(first), (best.0 + step).min(last));
        }
        best
    }

    /// Every floor [`piece_of`] takes the greatest of, by name.
    pub(super) fn floors(
        carrier: &Curve3<Interval>,
        t: (f64, f64),
        surface: &Surface<Interval>,
    ) -> [(&'static str, f64); 4] {
        let stretch = Stretch::of(carrier, t).unwrap();
        [
            ("box", carrier_floor(surface, &stretch.enc)),
            ("cover", off_cover_along(surface, carrier, t, &stretch.mid)),
            ("forms", off_carrier_along(surface, &stretch)),
            ("along", off_round_along(surface, &stretch)),
        ]
    }

    /// The pieces read: chords through each carrier's singular set (the
    /// axis, the centre, the apex and its plane, the torus's spine) and
    /// a spread of segments and arcs about it.
    fn pieces(surface: &Surface<f64>) -> Vec<(Curve3<f64>, (f64, f64))> {
        let frame = surface.frame().unwrap();
        let (o, a, u) = (frame.origin(), frame.axis_unit().get(), frame.u_ref());
        let v = a.cross(u);
        let mut out = Vec::new();
        let seg = |p: Point3<f64>, q: Point3<f64>| {
            let d = q - p;
            let len = d.norm();
            (
                Curve3::line(p, UnitVec3::along(d * (1.0 / len))),
                (0.0, len),
            )
        };
        // Through the axis and the centre, across the apex plane, along
        // the axis through the apex, and through the torus's spine.
        out.push(seg(o - u * 0.2 + a * 0.5, o + u * 0.2 + a * 0.5));
        out.push(seg(o - u * 0.3 - v * 0.1, o + u * 0.3 + v * 0.1));
        out.push(seg(o + u * 0.4 - a * 0.3, o + u * 0.4 + a * 0.3));
        out.push(seg(o - a * 0.2, o + a * 0.2));
        out.push(seg(o + u * 0.8 - a * 0.1, o + u * 1.2 + a * 0.1));
        // A spread of segments and arcs.
        let mut x = 0.123_f64;
        let mut next = || {
            x = (x * 3.917 + 0.31).fract();
            2.0 * x - 1.0
        };
        for _ in 0..40 {
            let p = o + u * (1.5 * next()) + v * (1.5 * next()) + a * (1.5 * next());
            let q = p + u * (0.6 * next()) + v * (0.6 * next()) + a * (0.6 * next());
            out.push(seg(p, q));
            let n = Vec3::new(next(), next(), next() + 0.01);
            let (r, span) = (0.2 + 0.4 * (next() + 1.0), 1.0 + next());
            let w = n.cross(Vec3::new(1.0, 0.0, 0.0));
            let circle = Curve3::circle(p, n, geom_core::Size::fixture(r), w);
            let t0 = 3.0 * next();
            out.push((circle, (t0, t0 + 0.1 + span)));
        }
        out
    }

    /// **Each run of a part is placed on its own** ([`super::by_feet`]):
    /// a segment a metre and a half either side of a ring torus's axis
    /// (`R = 1`, `r = 0.3`), half a band over the top of the tube at both
    /// `x = −1` and `x = 1`, and far from the torus between, so its
    /// pieces near the carrier form two runs. The face's point door is a
    /// fixture that places a station on the face where `x > 0` and off it
    /// where `x < 0`: the first run is off the face, the second on it, half
    /// a band under the part, so the reading refuses in the band. Red if
    /// one station answers for the whole part (the first run's `Out` would
    /// clear it). The trim is read half a unit off and two units off. A
    /// door that answers every station on the trim places no run, and the
    /// part is handed on: red if a run with no side is cleared.
    #[test]
    fn each_run_of_a_part_is_placed_on_its_own() {
        use super::super::{Cell, CellRegion, FaceRead, RegionAnswer, RegionAsk, Regions};
        use super::Read;
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let over = 0.5 * band.escalate();
        let torus = Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(1.0, 0.3, tol),
        };
        let lifted = torus.fixture_at(geom_core::lift::Certified);
        let start = Point3::new(-1.5, 0.0, 0.3 + over);
        let part = Curve3::line(start, UnitVec3::along(Vec3::new(1.0, 0.0, 0.0)))
            .fixture_at(geom_core::lift::Certified);
        let boundary = crate::injective::Boundary::default();
        let w = FaceRead {
            face: crate::FaceKey::default(),
            surface: &lifted,
            boundary: &boundary,
            singular: &[],
            root: Cell {
                u: (0.0, 1.0),
                v: (0.0, 1.0),
                enc: super::super::enclosure(&lifted, (0.0, 1.0), (0.0, 1.0)),
                capped: false,
                cuts: 0,
            },
            posed: false,
            side_b: true,
            // No cell is read: the reading under test places stations only.
            cell_on: Box::new(|_, _| unreachable!("by_feet reads no cell")),
        };
        // The widest set the door calls clear of the trim: a quarter of the
        // tube's radius, under either distance to the trim asked below.
        const FREE: f64 = 0.25 * 0.3;
        // Whether the door places a station, or answers that it is on the
        // trim.
        let places = std::cell::Cell::new(true);
        let mut read = |of: &FaceRead<'_>, ask: RegionAsk| match ask {
            RegionAsk::Station((u, v)) => {
                let x = of.surface.point_jet(u, v).point.x;
                RegionAnswer::Station(Some(if lo_signed(x) > 0.0 {
                    crate::FaceContainment::In
                } else {
                    crate::FaceContainment::Out
                }))
            }
            // The trim is far off, so a set about a piece near the carrier
            // is clear of it ([`FREE`]).
            RegionAsk::Free(near) => RegionAnswer::Free(
                (near.within() < FREE).then_some(crate::cell_region::ClearedBy::Held),
            ),
            RegionAsk::Side(_) if !places.get() => RegionAnswer::Cell(CellRegion::Undecided),
            RegionAsk::Side((u, v)) => {
                let x = of.surface.point_jet(u, v).point.x;
                RegionAnswer::Cell(if lo_signed(x) > 0.0 {
                    CellRegion::Inside
                } else {
                    CellRegion::Outside
                })
            }
            RegionAsk::Cell(_) => RegionAnswer::Cell(CellRegion::Undecided),
            RegionAsk::Path(_) => RegionAnswer::Path(false),
            RegionAsk::Part(..) => RegionAnswer::Part(super::super::PartGap::Unread),
        };
        // A trim half a unit off, and two units off: past [`FREE`] either
        // way, so the sets the reading asks of stay as thin as their pieces
        // are near the carrier; read at the trim's distance, the two-unit
        // set holds the whole line, one run placed once at its start off
        // the face.
        for (trim_low, placed) in [(0.5, true), (2.0, true), (0.5, false)] {
            places.set(placed);
            let got = super::by_feet(
                &crate::injective::near_run::PartAt::Edge(&RunEdge::new(
                    part.clone(),
                    (
                        Interval::from_bounds(0.0, 0.0),
                        Interval::from_bounds(3.0, 3.0),
                    ),
                )),
                &w,
                trim_low,
                &mut Regions { read: &mut read },
                band,
            );
            assert!(
                if placed {
                    matches!(got, Some(Read::InBand(_)))
                } else {
                    got.is_none()
                },
                "trim {trim_low} off, a station placed {placed}: {got:?}"
            );
        }
    }

    /// **A lemon's own points stand at no floor**: a spindle sheet's
    /// lemon lies nearer its core circle than its minor radius, so a
    /// floor read as `|d_core − r|` (true of a ring torus and an apple,
    /// whose points stand at `r` from the core) clears a point of the
    /// lemon itself. Points of a lemon (`R = −0.4`, `r = 1`), posed off
    /// the origin, each read a floor within rounding of zero. Red if the
    /// spindle's floor reads the inner side of the tube.
    #[test]
    fn a_lemons_own_points_stand_at_no_floor() {
        let lemon = Surface::Spindle {
            frame: geom::Frame::new(
                Point3::new(0.3, -0.2, 0.1),
                Vec3::new(1.0, 2.0, 3.0),
                Vec3::new(3.0, 0.0, -1.0),
            ),
            sheet: geom::SpindleSheet::fixture(-0.4, 1.0, Tol::witness()),
        };
        let lifted = lemon.fixture_at(geom_core::lift::Certified);
        let mut wrong = Vec::new();
        for i in 0..16 {
            for j in 1..16 {
                let (u, v) = (
                    std::f64::consts::TAU * f64::from(i) / 16.0,
                    -1.0 + 2.0 * f64::from(j) / 16.0,
                );
                let p = lifted.point_jet(u, v).point;
                let floor = carrier_floor(&lifted, &p);
                if floor > 1e-12 {
                    wrong.push(format!("({u}, {v}): floor {floor:e}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// **Every carrier floor is a distance to the carrier from below, its
    /// singular sets included**: over chords through a cylinder's or
    /// cone's axis, a sphere's centre, a cone's apex and apex plane and a
    /// torus's spine, and a spread of posed segments and arcs, each
    /// floor ([`floors`], and [`piece_of`]'s) is no more than the least
    /// distance found from the piece's points to the carrier's own
    /// ([`to_its_points`]; a plane's by its normal); and its greatest
    /// distance from above ([`farthest_from_carrier`](super::farthest_from_carrier)),
    /// where it reads one, no less than the distance of the farthest point
    /// found. Read at `Interval`, where the floors are taken. Red if a
    /// floor encloses a gradient that does not hold on its box (the axis,
    /// the centre, where the cone's two lines are equally near), or reads a
    /// circle's coefficients wrongly (`geom::cover::arc_forms`).
    #[test]
    fn every_carrier_floor_is_a_distance_from_below_across_its_singular_sets() {
        let mut wrong = Vec::new();
        for (name, surface) in carriers() {
            let lifted = surface.fixture_at(geom_core::lift::Certified);
            let off = |p: Point3<f64>, passes| match &surface {
                Surface::Plane { frame } => (p - frame.origin()).dot(frame.axis_unit().get()).abs(),
                _ => to_its_points(&surface, p, passes),
            };
            for (k, (curve, span)) in pieces(&surface).into_iter().enumerate() {
                let (_, least) = least_over(span, 3, |t| off(curve.eval(t), 3));
                let icurve = curve.fixture_at(geom_core::lift::Certified);
                let along = Stretch::of(&icurve, span).unwrap();
                if let Some(far) = super::farthest_from_carrier(&lifted, &along) {
                    let (at, _) = least_over(span, 1, |t| -off(curve.eval(t), 1));
                    let greatest = off(curve.eval(at), 8);
                    if far.is_nan() || far < greatest - 1e-12 {
                        wrong.push(format!(
                            "{name} piece {k}: read as within {far:e}, {greatest:e} off"
                        ));
                    }
                }
                let piece = ("piece", piece_of(&icurve, span, &lifted).floor);
                for (which, floor) in floors(&icurve, span, &lifted).into_iter().chain([piece]) {
                    if floor.is_nan() || floor > least + 1e-12 {
                        wrong.push(format!(
                            "{name} piece {k}: {which} floor {floor:e} past the least {least:e}"
                        ));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// **A straight part beside a plane face clears by its feet only where
    /// they stand wholly off the face.** The
    /// face is the unit square of the plane `z = 0`, its trim four line
    /// edges, read against a region door that knows the square exactly.
    /// Each row is a segment in the plane `y = ½`:
    /// - over the square's middle, half a band up, more than a band from
    ///   its trim: its feet lie on the face, so the reading does
    ///   not clear it there: it reads inside the band. Red where
    ///   feet placed on the face clear.
    /// - from far outside the square, high over its edge `x = 0`, down to
    ///   half a band over the square at `x = 0.2`, its middle over
    ///   outside: its feet cross the trim, so no one station
    ///   answers for it: it reads inside the band. Red where feet
    ///   that meet the trim are read as wholly off the face.
    /// - in the face's plane, beside the edge `x = 0`, a millionth of a
    ///   band (at least `1e-14`) past the band from it: clear, by one
    ///   station. As far inside the band: inside it. Red where the
    ///   feet are not read: no cell parts a coplanar part from the
    ///   trim at a millionth of a band.
    #[test]
    fn a_straight_part_beside_a_plane_face_is_read_by_its_feet() {
        use super::super::{
            Cell, CellRegion, FaceRead, PartGap, RegionAnswer, RegionAsk, Regions, enclosure,
        };
        use super::{Read, distance_to_face};
        use crate::injective::near_run::{Keyed, PartAt};
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let b = band.escalate();
        let surface = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        }
        .fixture_at(geom_core::lift::Certified);
        let at = |x: f64| Interval::from_bounds(x, x);
        let point = |p: [f64; 3]| Point3::new(at(p[0]), at(p[1]), at(p[2]));
        let key = |n: u64| slotmap::KeyData::from_ffi(n | (1 << 32));
        let corners = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ];
        let mut boundary = crate::injective::Boundary::default();
        for k in 0..4u64 {
            let (a, z) = (corners[k as usize], corners[(k as usize + 1) % 4]);
            let ends = [key(k + 1), key((k + 1) % 4 + 1)].map(crate::VertexKey::from);
            boundary.vertices.insert(ends[0], point(a));
            boundary.edges.push(crate::injective::Rim {
                key: crate::EdgeKey::from(key(k + 1)),
                arc: Some(crate::injective::run_edge(exact_segment(a, z))),
                ends,
                ..crate::injective::Rim::bare()
            });
        }
        let keyed = Keyed::of(&boundary);
        let window = (-1.5, 2.0);
        let face = FaceRead {
            face: crate::FaceKey::default(),
            surface: &surface,
            boundary: &boundary,
            singular: &[],
            root: Cell {
                u: window,
                v: window,
                enc: enclosure(&surface, window, window),
                capped: false,
                cuts: 0,
            },
            posed: false,
            side_b: false,
            cell_on: Box::new(|u, v| Cell {
                u,
                v,
                enc: enclosure(&surface, u, v),
                capped: false,
                cuts: 0,
            }),
        };
        // The square's own reading of a set about a piece in its plane: clear
        // where no side meets the piece and the set has no reach but
        // rounding, on its
        // station's side.
        let clear = |near: &crate::cell_region::Near| {
            let mid = super::place_mid;
            let flat = |p: Point3<Interval>| (mid(p.x), mid(p.y));
            let (a, z) = match &near.piece {
                crate::cell_region::NearPiece::Span(arc) => {
                    let (t0, t1) = arc.span();
                    (flat(arc.carrier().eval(t0)), flat(arc.carrier().eval(t1)))
                }
                crate::cell_region::NearPiece::Point(p) => (flat(*p), flat(*p)),
            };
            // A side is crossed where the piece's ends lie on its two
            // sides within the side's span, or an end is on it.
            let crosses = |k: usize| {
                let (c, at) = (k / 2, (k % 2) as f64);
                let (pa, pz) = if c == 0 { (a.0, z.0) } else { (a.1, z.1) };
                let (qa, qz) = if c == 0 { (a.1, z.1) } else { (a.0, z.0) };
                if (pa - at) * (pz - at) > 0.0 {
                    return false;
                }
                let t = if pa == pz { 0.0 } else { (at - pa) / (pz - pa) };
                (0.0..=1.0).contains(&(qa + t * (qz - qa)))
            };
            let met = (0..4).any(crosses);
            !met && near.within() <= 1e-12
        };
        let side = |clear: bool, (u, v): (f64, f64)| match clear {
            false => CellRegion::Undecided,
            true if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) => CellRegion::Inside,
            true => CellRegion::Outside,
        };
        let mut read = |_: &FaceRead<'_>, ask: RegionAsk| match ask {
            RegionAsk::Cell(c) => {
                let inside = c.u.0 > 0.0 && c.u.1 < 1.0 && c.v.0 > 0.0 && c.v.1 < 1.0;
                let apart = c.u.1 < 0.0 || c.u.0 > 1.0 || c.v.1 < 0.0 || c.v.0 > 1.0;
                RegionAnswer::Cell(if inside {
                    CellRegion::Inside
                } else if apart {
                    CellRegion::Outside
                } else {
                    CellRegion::Undecided
                })
            }
            RegionAsk::Station((u, v)) => RegionAnswer::Station(Some(
                if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
                    crate::FaceContainment::In
                } else {
                    crate::FaceContainment::Out
                },
            )),
            RegionAsk::Free(near) => {
                RegionAnswer::Free(clear(&near).then_some(crate::cell_region::ClearedBy::Held))
            }
            RegionAsk::Side(uv) => RegionAnswer::Cell(side(true, uv)),
            RegionAsk::Path(_) => RegionAnswer::Path(false),
            RegionAsk::Part(..) => RegionAnswer::Part(PartGap::Unread),
        };
        // A millionth of a band, but never under a few hundred roundings
        // of the square's unit coordinates.
        let margin = (1e-6 * b).max(1e-14);
        let rows: [(&str, [f64; 3], [f64; 3], bool); 4] = [
            (
                "over the middle",
                [0.3, 0.5, 0.5 * b],
                [0.7, 0.5, 0.5 * b],
                false,
            ),
            (
                "across the edge",
                [-0.8, 0.5, 10.5 * b],
                [0.2, 0.5, 0.5 * b],
                false,
            ),
            (
                "coplanar, past",
                [-0.5, 0.5, 0.0],
                [-(b + margin), 0.5, 0.0],
                true,
            ),
            (
                "coplanar, within",
                [-0.5, 0.5, 0.0],
                [-(b - margin), 0.5, 0.0],
                false,
            ),
        ];
        for (what, a, z, clears) in rows {
            let (carrier, span) = exact_segment(a, z);
            let got = distance_to_face(
                &PartAt::Edge(&RunEdge::new(carrier.clone(), span)),
                &face,
                &keyed,
                &mut Regions { read: &mut read },
                band,
            );
            if clears {
                assert!(matches!(got, Read::Clear), "{what}: clears: {got:?}");
            } else {
                assert!(
                    matches!(got, Read::InBand(_)),
                    "{what}: inside the band: {got:?}"
                );
            }
        }
    }

    /// What [`on_body`] does, at the body's own scalar.
    macro_rules! through_the_door {
        ($body:expr, $face:expr, $motion:expr, $band:expr, $f:expr) => {{
            use super::super::{
                FaceRead, LocalMemo, RegionAsk, RegionMemo, Regions, Which, answer, window_of,
            };
            let Ok(w) = window_of($body, $face, Which::Second, $motion) else {
                panic!("the face's window reads");
            };
            let mut memo = RegionMemo::at($band);
            let mut locals = LocalMemo::default();
            let mut read = |of: &FaceRead<'_>, ask: RegionAsk| {
                answer((&mut memo, &mut locals), (of.side_b, 0), &w, ask)
            };
            let keyed = crate::injective::near_run::Keyed::of(&w.boundary);
            ($f)(&w.face_read(true), &keyed, &mut Regions { read: &mut read })
        }};
    }

    /// **A face of a body read through the engine's own region door**
    /// (`RegionMemo`, as the asks read it): the face's window, posed by
    /// `motion` where one is given, its boundary by key, and the door, all
    /// handed to `f`.
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: test support that reads no
    // bracket; the bound carries the body to window_of and the region memo, which read it
    pub(super) fn on_body<
        T: geom_core::Certifies + geom_core::CertifiedBounds + geom_brep::ScalarLanes,
        R,
    >(
        body: &crate::Body<T>,
        face: crate::FaceKey,
        motion: Option<&geom_core::RigidMotion<T>>,
        band: geom_core::Band,
        f: impl FnOnce(
            &super::super::FaceRead<'_>,
            &crate::injective::near_run::Keyed<Interval>,
            &mut super::super::Regions<'_>,
        ) -> R,
    ) -> R {
        through_the_door!(body, face, motion, band, f)
    }

    /// **A part's distance is read off the edges the face and the part
    /// hold** ([`RunEdge`]): once a segment through the cube's top face
    /// has been read against it, that face's four edges and the
    /// segment are started where the caller holds them, so the next part's
    /// reading finds them so. Red where either is handed to the runs as an
    /// edge made for them, and started again for every part.
    #[test]
    fn a_parts_reading_starts_the_edges_that_are_held() {
        use super::Read;
        use crate::injective::near_run::PartAt;
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let (cube, top) = cube_top(tol);
        let (line, span) = exact_segment([0.5, 0.2, 1.5], [0.5, 0.8, 0.5]);
        let part = RunEdge::new(line, span);
        on_body(&cube, top, None, band, |w, keyed, regions| {
            let started = || {
                keyed
                    .edges
                    .values()
                    .filter(|held| held.arc.as_ref().is_some_and(RunEdge::is_started))
                    .count()
            };
            assert_eq!((started(), part.is_started()), (0, false), "before");
            let read = super::distance_to_face(&PartAt::Edge(&part), w, keyed, regions, band);
            assert!(
                matches!(read, Read::InBand(_)),
                "it crosses the face: {read:?}"
            );
            assert_eq!((started(), part.is_started()), (4, true), "after");
        });
    }

    /// **A piece whose distance to the carrier does not certify has none**
    /// (`super::piece_farthest_from_carrier`): a point known nowhere, and a
    /// segment to it, beside a plane; the same at known places reads its
    /// height. Red where an unbounded bound is handed on as a distance:
    /// `Near`'s premise, a piece no farther from the carrier than the set's
    /// reach, is then an infinity held against itself.
    #[test]
    fn a_piece_whose_distance_does_not_certify_has_none() {
        use super::piece_farthest_from_carrier;
        use crate::cell_region::NearPiece;
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        }
        .fixture_at(geom_core::lift::Certified);
        let far = |piece| piece_farthest_from_carrier(&plane, &piece);
        let (line, (start, end)) = exact_segment([0.0, 0.0, 0.5], [1.0, 0.0, 0.5]);
        let nowhere = Interval::from_bounds(f64::NEG_INFINITY, f64::INFINITY);
        let at = |x: f64| Interval::from_bounds(x, x);
        let point = |z| NearPiece::Point(Point3::new(at(0.0), at(0.0), z));
        assert_eq!(far(point(at(0.5))), Some(0.5), "a point known");
        assert_eq!(far(point(nowhere)), None, "a point known nowhere");
        let lifted = Curve3::line(
            Point3::new(at(0.0), at(0.0), nowhere),
            line.as_line().unwrap().dir,
        );
        assert_eq!(
            far(NearPiece::over(line, (start, end))),
            Some(0.5),
            "a segment known"
        );
        assert_eq!(
            far(NearPiece::over(lifted, (start, end))),
            None,
            "a segment known nowhere"
        );
    }

    /// The described unit cube, and its top face `z = 1`.
    pub(super) fn cube_top(tol: Tol) -> (crate::Body<f64>, crate::FaceKey) {
        let mut body = crate::test_support_fixtures::geometric_cube::<f64>(tol).body;
        crate::test_support_fixtures::describe_as_intersections(&mut body, tol);
        let top = body
            .faces()
            .map(|(k, _)| k)
            .find(|&k| match body.face(k).unwrap().surface().unwrap() {
                Surface::Plane { frame } => {
                    let (o, n) = (frame.origin(), frame.axis_unit().get());
                    n.z.abs() > 0.5 && (o.z - 1.0).abs() < 1e-12
                }
                _ => false,
            })
            .expect("the cube's top face");
        (body, top)
    }

    /// **The feet clear only what their premises hold**, read
    /// through the engine's region door. Each part lies within the band
    /// of the face, and its trim distance is read from below as the
    /// asks read it; each must read inside the band, never `Clear`:
    /// - on the described cube's top face, a segment in its plane 3ε
    ///   outside its edge `y = 0`: its feet are decided off the face, but
    ///   its trim distance is inside the band, and the boundary reads it
    ///   inside the band before the feet are asked (the feet's
    ///   own check of that premise is pinned by
    ///   `the_feet_are_not_read_where_the_trim_distance_is_inside_the_band`).
    /// - on that face, an arc in `x = ½` over its inside, half a band
    ///   over it at `y = 0.3`, passing `0.1` over the edge `y = 0`, both
    ///   ends outside it at `y = −0.1`: its chord's feet are one point
    ///   off the face. Red where a curved part is read by its chord.
    /// - on a unit cylinder's wall trimmed to `z ∈ [0.25, 1]` and the
    ///   azimuths within a radian of `+x`, a segment tangent to it half a
    ///   band out at `+x`, `z = 0.5`: its feet on
    ///   the plane through the frame's origin square to the axis lies on
    ///   the wall below the face. Red where a curved face is read by a
    ///   plane's feet.
    /// - the cube moved two units along `y`, a segment from over its
    ///   outside `0.8` short of its edge, high, down to half a band over
    ///   its inside: its feet cross the moved face's trim, and their set
    ///   is read against the unmoved trim and station only where a window
    ///   read through a motion is placed. Red where it is.
    #[test]
    fn the_feet_clear_only_what_their_premises_hold() {
        use super::Read;
        use crate::injective::near_run::PartAt;
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let (b, eps) = (band.escalate(), band.zero());
        let (cube, top) = cube_top(tol);
        let read = |body: &crate::Body<f64>,
                    face: crate::FaceKey,
                    motion: Option<&geom_core::RigidMotion<f64>>,
                    part: &PartAt<'_, Interval>| {
            on_body(body, face, motion, band, |w, keyed, regions| {
                super::distance_to_face(part, w, keyed, regions, band)
            })
        };
        let mut got = Vec::new();
        let (line, span) = exact_segment([0.2, -3.0 * eps, 1.0], [0.8, -3.0 * eps, 1.0]);
        got.push((
            "3 eps outside, in the plane",
            read(&cube, top, None, &PartAt::Edge(&RunEdge::new(line, span))),
        ));
        // The circle of radius ½ about (½, 0.3, 1 + ½b + ½) in x = ½, from
        // its point at y = −0.1 below its centre round through its lowest
        // point, half a band over the face, to its point at y = −0.1 above.
        let t = 0.8f64.atan2(0.6);
        let circle: Curve3<Interval> =
            geom_core::scalar_map::Reads::read_brackets(&Curve3::<f64>::circle(
                Point3::new(0.5, 0.3, 1.5 + 0.5 * b),
                Vec3::new(1.0, 0.0, 0.0),
                geom_core::Size::fixture(0.5),
                Vec3::new(0.0, 0.0, -1.0),
            ));
        let far = core::f64::consts::PI + t;
        let arc = (
            Interval::from_bounds(-t, -t),
            Interval::from_bounds(far, far),
        );
        got.push((
            "an arc dipping over the face, its chord off it",
            read(&cube, top, None, &PartAt::Edge(&RunEdge::new(circle, arc))),
        ));
        let mut sheet = crate::Body::<f64>::new();
        let (wall, _) = crate::test_support_fixtures::unit_cyl_sheet(
            &mut sheet,
            None,
            (-1.0, 1.0),
            (0.25, 1.0),
            geom_brep::FaceSense::AGAINST,
            tol,
        );
        let (line, span) = exact_segment([1.0 + 0.5 * b, -0.1, 0.5], [1.0 + 0.5 * b, 0.1, 0.5]);
        got.push((
            "tangent to a cylinder's wall",
            read(&sheet, wall, None, &PartAt::Edge(&RunEdge::new(line, span))),
        ));
        let moved = geom_core::RigidMotion::translation(Vec3::new(0.0, 2.0, 0.0)).unwrap();
        let (line, span) = exact_segment([0.5, 1.2, 2.0], [0.5, 2.4, 1.0 + 0.5 * b]);
        got.push((
            "down over the moved face",
            read(
                &cube,
                top,
                Some(&moved),
                &PartAt::Edge(&RunEdge::new(line, span)),
            ),
        ));
        let wrong: Vec<_> = got
            .iter()
            .filter(|(_, r)| !matches!(r, Read::InBand(_)))
            .collect();
        assert!(wrong.is_empty(), "each reads inside the band: {wrong:#?}");
    }

    /// **A part square to the plane, and a point, are cleared by their
    /// feet** (`by_feet`, asked alone through the engine's
    /// region door): on the described cube's top face, a segment rising
    /// from `0.3` outside its edge `y = 0`, half a unit up from the face's
    /// plane, and a point there `0.2` up, each with its trim distance
    /// read as `0.3`. Each projects to one point a third of a unit off
    /// the face, which `plane_feet` reads as its ends' box. Red where
    /// that box is not taken: a projection with no length has no
    /// direction to run along.
    #[test]
    fn a_part_square_to_the_plane_and_a_point_are_cleared_by_their_feet() {
        use super::Read;
        use crate::injective::near_run::PartAt;
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let (cube, top) = cube_top(tol);
        let (line, span) = exact_segment([0.5, -0.3, 1.0], [0.5, -0.3, 1.5]);
        let at = |x: f64| Interval::from_bounds(x, x);
        let point = Point3::new(at(0.5), at(-0.3), at(1.2));
        for (what, part) in [
            (
                "square to the plane",
                PartAt::Edge(&RunEdge::new(line.clone(), span)),
            ),
            ("a point", PartAt::Point(point)),
        ] {
            let got = on_body(&cube, top, None, band, |w, _, regions| {
                super::by_feet(&part, w, 0.3, regions, band)
            });
            assert!(matches!(got, Some(Read::Clear)), "{what}: {got:?}");
        }
    }

    /// **The feet are not read where the trim distance is inside
    /// the band** (`by_feet`, asked alone through the engine's
    /// region door): on the described cube's top face, a segment in its
    /// plane 3ε outside its edge `y = 0`, its trim distance read as `3ε`.
    /// Its feet are decided off the face past the stop's error, so a
    /// reading of them without its premise would clear a part 3ε from
    /// the face. The asks never hand it one: a boundary whose distance is
    /// inside the band reads `InBand` before the feet are asked (the
    /// row `the_feet_clear_only_what_their_premises_hold` reads the
    /// same part whole). Red where the feet's reading does not check the
    /// premise itself.
    #[test]
    fn the_feet_are_not_read_where_the_trim_distance_is_inside_the_band() {
        use crate::injective::near_run::PartAt;
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let eps = band.zero();
        let (cube, top) = cube_top(tol);
        let (line, span) = exact_segment([0.2, -3.0 * eps, 1.0], [0.8, -3.0 * eps, 1.0]);
        let got = on_body(&cube, top, None, band, |w, _, regions| {
            super::by_feet(
                &PartAt::Edge(&RunEdge::new(line.clone(), span)),
                w,
                3.0 * eps,
                regions,
                band,
            )
        });
        assert!(got.is_none(), "3 eps outside: {got:?}");
    }

    /// **Only a line is held by its ends** ([`Stretch::extent`]): every point
    /// of a piece lies in the extent its cells are read by. An arc's and a
    /// cornered degree-one spline's is its box, since its ends' convex hull
    /// does not hold it. Red where either is held by its chord.
    #[test]
    fn only_a_line_is_held_by_its_ends_beside_a_plane() {
        use super::super::Extent;
        use geom_core::Real as _;
        let plane = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(1.0, 2.0, 3.0),
                Vec3::new(3.0, 0.0, -1.0),
            ),
        }
        .fixture_at(geom_core::lift::Certified);
        let line = Curve3::line(
            Point3::new(0.1, 0.2, 0.3),
            UnitVec3::along(Vec3::new(1.0, 2.0, -2.0)),
        );
        let arc = Curve3::circle(
            Point3::new(0.1, 0.2, 0.3),
            Vec3::new(1.0, 2.0, 3.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(3.0, 0.0, -1.0),
        );
        let cornered = plane_spline(
            &[[0.0, 0.0], [1.0, 1.0], [2.0, 0.0]],
            &[0.0, 0.0, 0.5, 1.0, 1.0],
            1,
        );
        for (what, carrier, straight) in [
            ("a line", line, true),
            ("an arc", arc, false),
            ("a cornered spline of degree one", cornered, false),
        ] {
            let carried = certified(&carrier);
            let extent = piece_of(&carried, (0.0, 1.0), &plane).stretch.extent();
            assert_eq!(
                matches!(extent, Extent::Straight(_)),
                straight,
                "{what}: {extent:?}"
            );
            for k in 0..=8 {
                let p = carrier.eval(f64::from(k) / 8.0);
                for n in [
                    Vec3::new(1.0, 0.0, 0.0),
                    Vec3::new(0.0, 1.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(2.0, -1.0, 0.5),
                ] {
                    let at = p.x * n.x + p.y * n.y + p.z * n.z;
                    let along = extent.hull().support(n.map(Interval::from_f64));
                    let (low, high) = (lo_signed(along), super::hi(along));
                    assert!(
                        low - 1e-12 <= at && at <= high + 1e-12,
                        "{what}: its point at {k}/8 lies at {at} along {n:?}, its extent \
                         {low}..{high}"
                    );
                }
            }
        }
    }

    /// The motion of [`beside_the_top`]'s turned cube.
    fn turned<T: geom_core::Real>() -> geom_core::RigidMotion<T> {
        let c = T::from_f64;
        geom_core::RigidMotion::rotation_about_normalized_axis(
            Point3::origin(),
            Vec3::new(c(2.0), c(3.0), c(6.0)).normalize(),
            c(0.9),
        )
        .unwrap()
    }

    /// The door [`beside_the_top`] reads a whole part through.
    #[derive(Clone, Copy, PartialEq)]
    enum Door {
        /// None: the plane part's gap alone is asked.
        Shut,
        /// The engine's own.
        Engine,
        /// The engine's for the plane part, placing no cell, no set and no station,
        /// the face's boundary not read, stopped at its first idle cut: with no
        /// distance found from above, a low end past the band clears, so a
        /// gap too large does.
        Unplaced,
    }

    /// The plane part's gap, and the whole part's reading through its door.
    type Beside = (super::PartGap, Option<super::Read>);

    /// [`beside_the_top`] on a body at `$t`.
    macro_rules! beside_the_top_at {
        ($t:ty, $turn:expr, $piece:expr, $foot:expr, $door:expr) => {{
            use super::super::{CellRegion, RegionAnswer, RegionAsk};
            let tol = Tol::witness();
            let band = geom_core::Band::linear(tol).unwrap();
            let (carrier, span): (&Curve3<Interval>, (Interval, Interval)) = $piece;
            let mut cube = crate::test_support_fixtures::geometric_cube::<$t>(tol).body;
            crate::test_support_fixtures::describe_as_intersections(&mut cube, tol);
            let body = if $turn {
                crate::transform_rigid(&cube, &turned::<$t>()).unwrap()
            } else {
                cube
            };
            let read = |face: &super::super::FaceRead<'_>,
                        keyed: &crate::injective::near_run::Keyed<Interval>,
                        regions: &mut super::super::Regions<'_>|
             -> Beside {
                let foot = $foot.map(<Interval as geom_core::Real>::from_f64);
                let (u, v) = super::foot_station(face.surface, foot, band).unwrap();
                let near = |x: f64| (x - 2.0 * band.escalate(), x + 2.0 * band.escalate());
                let cell = (face.cell_on)(near(u), near(v));
                let t = (super::place(span.0).0, super::place(span.1).1);
                let piece = piece_of(carrier, t, face.surface);
                let edge = RunEdge::new(carrier.clone(), span);
                let part = crate::injective::near_run::PartAt::Edge(&edge);
                let gap = regions.part(face, cell, piece.stretch.extent(), band);
                let read = match $door {
                    Door::Shut => None,
                    Door::Engine => {
                        Some(super::distance_to_face(&part, face, keyed, regions, band))
                    }
                    Door::Unplaced => {
                        let mut unplaced =
                            |of: &super::super::FaceRead<'_>, ask: RegionAsk| match ask {
                                RegionAsk::Part(cell, piece, band) => {
                                    RegionAnswer::Part(regions.part(of, cell, piece, band))
                                }
                                RegionAsk::Station(_) => RegionAnswer::Station(None),
                                RegionAsk::Free(_) => RegionAnswer::Free(None),
                                RegionAsk::Path(_) => RegionAnswer::Path(false),
                                RegionAsk::Cell(_) | RegionAsk::Side(_) => {
                                    RegionAnswer::Cell(CellRegion::Undecided)
                                }
                            };
                        let boundary = crate::injective::Boundary::default();
                        Some(super::read_to_face(
                            &part,
                            face,
                            &crate::injective::near_run::Keyed::of(&boundary),
                            &mut super::super::Regions {
                                read: &mut unplaced,
                            },
                            band,
                            1,
                        ))
                    }
                };
                (gap, read)
            };
            through_the_door!(&body, cube_top(tol).1, None, band, read)
        }};
    }

    /// **A piece beside the described cube's top face**, the cube as built or
    /// [`turned`], a body at `f64` and one at `Interval`, by name: the plane
    /// part's gap from `piece` over the cell about `foot`'s, four bands across,
    /// and the whole part's reading through `door`.
    fn beside_the_top(
        turn: bool,
        piece: (&Curve3<Interval>, (Interval, Interval)),
        foot: Point3<f64>,
        door: Door,
    ) -> [(&'static str, Beside); 2] {
        [
            ("f64", beside_the_top_at!(f64, turn, piece, foot, door)),
            (
                "Interval",
                beside_the_top_at!(Interval, turn, piece, foot, door),
            ),
        ]
    }

    /// Whether `gap` is a distance `d` from below, to rounding, and within a
    /// hundredth of it.
    fn is_its_distance(gap: super::PartGap, d: f64) -> bool {
        matches!(gap, super::PartGap::Low(g) if g <= d * (1.0 + 1e-4) && g > 0.99 * d)
    }

    /// **The plane part's gap beside a trim is the distance, from below, in
    /// a turned pose.** The cube turned `0.9` about `(2, 3, 6)`, and a
    /// segment a band long parallel to a top edge, `9/10` and `11/10` of a
    /// band from it (9 and 11 ε), square across the trim at 45 degrees:
    /// above the top's plane and below it, beside two opposite edges, on a
    /// body at `f64` and at `Interval`. The gap over the cell about its foot
    /// is never past the distance and within a hundredth of it, so it is
    /// past the band at 11 ε alone. The whole reading refuses the first and
    /// clears the second. Red where a line's extent is its box, and where the
    /// gap is read past the distance. What the whole reading hands the gap is
    /// held by [`a_segment_parted_by_its_slant_alone_is_clear_whichever_end_is_nearer`]
    /// and by the row at a slant.
    #[test]
    fn a_turned_segments_gap_to_a_faces_part_is_its_distance_on_both_sides_of_the_band() {
        use super::Read;
        let b = geom_core::Band::linear(Tol::witness()).unwrap().escalate();
        let at = |x: f64, y: f64, z: f64| turned::<f64>().transform_point(Point3::new(x, y, z));
        for (d, past) in [(0.9 * b, false), (1.1 * b, true)] {
            for (trim, out) in [(0.0, -1.0), (1.0, 1.0)] {
                for up in [1.0, -1.0] {
                    let off = d * core::f64::consts::FRAC_1_SQRT_2;
                    let end = |x: f64| {
                        let p = at(x, trim + out * off, 1.0 + up * off);
                        [p.x, p.y, p.z]
                    };
                    let (line, span) = exact_segment(end(0.5), end(0.5 + b));
                    let (piece, foot) = ((&line, span), at(0.5 + 0.5 * b, trim, 1.0));
                    for (scalar, (gap, read)) in beside_the_top(true, piece, foot, Door::Engine) {
                        let what = format!("{scalar}: {d} from y = {trim}, {up} up");
                        assert!(is_its_distance(gap, d), "{what}: the part's gap {gap:?}");
                        assert!(
                            match read {
                                Some(Read::Clear) => past,
                                Some(Read::InBand(_)) => !past,
                                _ => false,
                            },
                            "{what}: {read:?}"
                        );
                    }
                }
            }
        }
    }

    /// **A straight piece at a slant is as near as its nearer end, whichever
    /// that is.** Half a band inside a trim of the turned cube's top face, a segment
    /// from `9/10` or `11/10` of a band off its plane to a band farther, at 45
    /// degrees, run either way and on either side of the plane, on a body at
    /// `f64` and at `Interval`: the gap over the cell about the trim there is
    /// its nearer end's height, from below; and the whole reading, with no
    /// distance found from above, clears the segment only past the band. Red
    /// where either end alone is read, by [`Stretch::extent`] or where
    /// [`super::read_to_face`] asks, and where a line's extent is its box.
    #[test]
    fn a_slanted_segments_gap_to_a_faces_part_is_its_nearer_ends_whichever_end_that_is() {
        let b = geom_core::Band::linear(Tol::witness()).unwrap().escalate();
        let at = |x: f64, y: f64, z: f64| turned::<f64>().transform_point(Point3::new(x, y, z));
        for d in [0.9 * b, 1.1 * b] {
            for up in [1.0, -1.0] {
                let end = |out: f64| {
                    let p = at(0.5 + out, 0.5 * b, 1.0 + up * (d + out));
                    [p.x, p.y, p.z]
                };
                for (nearer, a, z) in [("first", 0.0, b), ("second", b, 0.0)] {
                    let (line, span) = exact_segment(end(a), end(z));
                    let (piece, foot) = ((&line, span), at(0.5, 0.0, 1.0));
                    for (scalar, (gap, unplaced)) in
                        beside_the_top(true, piece, foot, Door::Unplaced)
                    {
                        assert!(
                            is_its_distance(gap, d),
                            "{scalar}: {d} off, {up} up, its {nearer} end nearer: {gap:?}"
                        );
                        assert_eq!(
                            matches!(unplaced, Some(super::Read::Clear)),
                            d > b,
                            "{scalar}: {d} off, {up} up, its {nearer} end nearer: {unplaced:?}"
                        );
                    }
                }
            }
        }
    }

    /// **A segment parted from a face by its slant alone is clear, whichever
    /// end is nearer.** Beside the turned cube's top face, a segment a band
    /// long whose nearer end is a band over the face's plane and `3/10` of an ε
    /// outside its trim, so `√(K² + 0.09)·ε` from the face, under a thousandth
    /// past the band, and whose other end is a ten-thousandth of a band higher;
    /// run either way, on a body at `f64`. Its foot is too near the trim to be
    /// placed, so the cells part it, in two cuts. Red where
    /// [`super::read_to_face`] asks the part's gap of the piece's box, which
    /// stalls. (At `Interval` it holds nothing: it is clear before any cut,
    /// whichever is asked, or the turned body is enclosed too loosely, at ε
    /// 1e-12.)
    #[test]
    fn a_segment_parted_by_its_slant_alone_is_clear_whichever_end_is_nearer() {
        let band = geom_core::Band::linear(Tol::witness()).unwrap();
        let (b, eps) = (band.escalate(), band.zero());
        let at = |x: f64, y: f64, z: f64| turned::<f64>().transform_point(Point3::new(x, y, z));
        let end = |out: f64| {
            let p = at(0.5 + out, -0.3 * eps, 1.0 + b + 1e-4 * out);
            [p.x, p.y, p.z]
        };
        for (nearer, a, z) in [("first", 0.0, b), ("second", b, 0.0)] {
            let (line, span) = exact_segment(end(a), end(z));
            let [(_, (_, read)), _] =
                beside_the_top(true, (&line, span), at(0.5, 0.0, 1.0), Door::Engine);
            assert!(
                matches!(read, Some(super::Read::Clear)),
                "its {nearer} end nearer: {read:?}"
            );
        }
    }

    /// **An arc bulging toward a face is no farther than its bulge.** Half a
    /// band inside a trim of the cube's top face, a half circle half a band in radius,
    /// its lowest point `9/10` or `11/10` of a band off the plane and its ends
    /// half a band farther, on either side of the plane, on a body at `f64`
    /// and at `Interval`. The gap over the cell about the trim there is
    /// never past the bulge's height. As built, square to the axes, the arc's box
    /// holds the bulge exactly and the gap is the height; turned, the box is
    /// thicker and the gap less. Red where the arc is held by its chord,
    /// whose gap is half a band too far.
    #[test]
    fn an_arcs_gap_to_a_faces_part_is_never_past_its_bulge() {
        use super::PartGap;
        let b = geom_core::Band::linear(Tol::witness()).unwrap().escalate();
        let quarter = core::f64::consts::FRAC_PI_2;
        let span = (
            Interval::from_bounds(-quarter, -quarter),
            Interval::from_bounds(quarter, quarter),
        );
        for turn in [false, true] {
            let posed = |v: Point3<f64>| {
                if turn {
                    turned::<f64>().transform_point(v)
                } else {
                    v
                }
            };
            let along = |v: Vec3<f64>| {
                if turn {
                    turned::<f64>().transform_vec(v)
                } else {
                    v
                }
            };
            for d in [0.9 * b, 1.1 * b] {
                for up in [1.0, -1.0] {
                    let arc: Curve3<Interval> =
                        geom_core::scalar_map::Reads::read_brackets(&Curve3::<f64>::circle(
                            posed(Point3::new(0.5, 0.5 * b, 1.0 + up * (d + 0.5 * b))),
                            along(Vec3::new(1.0, 0.0, 0.0)),
                            geom_core::Size::fixture(0.5 * b),
                            along(Vec3::new(0.0, 0.0, -up)),
                        ));
                    let (piece, foot) = ((&arc, span), posed(Point3::new(0.5, 0.0, 1.0)));
                    for (scalar, (gap, _)) in beside_the_top(turn, piece, foot, Door::Shut) {
                        let holds = if turn {
                            matches!(gap, PartGap::Low(g) if g <= d * (1.0 + 1e-4))
                        } else {
                            is_its_distance(gap, d)
                        };
                        assert!(
                            holds,
                            "{scalar}, turned {turn}: its bulge {d} off, {up} up: {gap:?}"
                        );
                    }
                }
            }
        }
    }

    /// **The wholeness search finds the point over a hole**: a plateau
    /// face 0.9 bands over a plane face with a square hole 2 mm wide
    /// (one in 500 of the window), on a dyadic centre and between
    /// stations. Every point of the plateau but those over the hole is
    /// within the band of the face below, so the search's one witness
    /// is over the hole: read alone, the point over its middle clears.
    /// Red where the search grids the plateau to its budget instead of
    /// going to the hole (R1's fixture: it gave up after 20,497 cell
    /// asks).
    #[test]
    fn the_witness_search_finds_the_point_over_a_hole() {
        use super::super::{
            Cell, CellRegion, FaceRead, RegionAnswer, RegionAsk, Regions, enclosure,
        };
        use super::{Read, a_point_clear_of, distance_to_face};
        use crate::injective::near_run::{Keyed, PartAt};
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let b = band.escalate();
        let plane_at = |z: f64| {
            Surface::Plane {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, z),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
            }
            .fixture_at(geom_core::lift::Certified)
        };
        let boundary = crate::injective::Boundary::default();
        let keyed = Keyed::of(&boundary);
        fn face<'a>(
            s: &'a Surface<Interval>,
            b: &'a crate::injective::Boundary,
            side_b: bool,
        ) -> FaceRead<'a> {
            FaceRead {
                face: crate::FaceKey::default(),
                surface: s,
                boundary: b,
                singular: &[],
                root: Cell {
                    u: (0.0, 1.0),
                    v: (0.0, 1.0),
                    enc: enclosure(s, (0.0, 1.0), (0.0, 1.0)),
                    capped: false,
                    cuts: 0,
                },
                posed: false,
                side_b,
                cell_on: Box::new(move |u, v| Cell {
                    u,
                    v,
                    enc: enclosure(s, u, v),
                    capped: false,
                    cuts: 0,
                }),
            }
        }
        let (lower, upper) = (plane_at(0.0), plane_at(0.9 * b));
        for (cx, cy) in [(0.75, 0.25), (0.7131, 0.2987)] {
            let hw = 0.001;
            let hole = move |u: f64, v: f64| (u - cx).abs() < hw && (v - cy).abs() < hw;
            let mut read = |of: &FaceRead<'_>, ask: RegionAsk| {
                // The plateau is whole; the face below is the window less
                // the hole.
                if !of.side_b {
                    return match ask {
                        RegionAsk::Cell(_) | RegionAsk::Side(_) => {
                            RegionAnswer::Cell(CellRegion::Inside)
                        }
                        RegionAsk::Path(_) => RegionAnswer::Path(true),
                        RegionAsk::Free(..) => {
                            RegionAnswer::Free(Some(crate::cell_region::ClearedBy::Held))
                        }
                        RegionAsk::Station(_) => {
                            RegionAnswer::Station(Some(crate::FaceContainment::In))
                        }
                        RegionAsk::Part(..) => RegionAnswer::Part(super::super::PartGap::Unread),
                    };
                }
                match ask {
                    RegionAsk::Cell(c) => {
                        let within = c.u.0 > cx - hw
                            && c.u.1 < cx + hw
                            && c.v.0 > cy - hw
                            && c.v.1 < cy + hw;
                        let apart = c.u.1 < cx - hw
                            || c.u.0 > cx + hw
                            || c.v.1 < cy - hw
                            || c.v.0 > cy + hw;
                        RegionAnswer::Cell(if within {
                            CellRegion::Outside
                        } else if apart {
                            CellRegion::Inside
                        } else {
                            CellRegion::Undecided
                        })
                    }
                    RegionAsk::Station((u, v)) => RegionAnswer::Station(Some(if hole(u, v) {
                        crate::FaceContainment::Out
                    } else {
                        crate::FaceContainment::In
                    })),
                    // The fixture knows its hole for cells and stations, not
                    // for a set about a piece: the set is left to the cells.
                    RegionAsk::Side(_) => RegionAnswer::Cell(CellRegion::Undecided),
                    RegionAsk::Free(..) => RegionAnswer::Free(None),
                    RegionAsk::Path(_) => RegionAnswer::Path(false),
                    RegionAsk::Part(..) => RegionAnswer::Part(super::super::PartGap::Unread),
                }
            };
            let at = |x: f64| Interval::from_bounds(x, x);
            let over = Point3::new(at(cx), at(cy), at(0.9 * b));
            let alone = distance_to_face(
                &PartAt::Point(over),
                &face(&lower, &boundary, true),
                &keyed,
                &mut Regions { read: &mut read },
                band,
            );
            assert!(
                matches!(alone, Read::Clear),
                "over the hole at ({cx}, {cy}): {alone:?}"
            );
            super::witness_stats::take();
            let found = a_point_clear_of(
                (&keyed, &face(&upper, &boundary, false)),
                &[],
                &face(&lower, &boundary, true),
                &keyed,
                &mut Regions { read: &mut read },
                band,
            );
            let searches = super::witness_stats::take();
            assert_eq!(
                found,
                super::Whole::Found,
                "the hole at ({cx}, {cy}): {searches:?}"
            );
        }
    }

    /// **A head that stopped short of where its edge leaves the band is
    /// told from one that ran out to it** ([`super::short_head`]), on the
    /// described unit cube's top face against the segment from its middle
    /// straight up, whose points stand off the face by their height:
    /// - stopped on the face, or a thousandth of the band under its top: a
    ///   budget naming the edge and its reach, its cuts where it stopped on
    ///   them and the cutter's floor where it stopped there or at the leave
    ///   guessed for it, from either end;
    /// - stopped between the band's top and the level a head is followed
    ///   to, or far past both, at any stop: no head was short, and what
    ///   the rest reads is the rest's.
    ///
    /// Red where every head is taken as short that was read within the
    /// level it is followed to, where one stopped on its cuts is taken as
    /// short wherever it reached, or where none is.
    /// Both readings that cut take their next cut here, so one that ends
    /// at its floor and its budget at once is the floor's in either.
    #[test]
    fn a_reading_at_its_floor_with_its_cuts_spent_is_the_floors() {
        use super::{RUN_CUTS, RunStop, next_cut};
        let floor: Option<()> = None;
        for cuts in [0, RUN_CUTS] {
            assert_eq!(next_cut(floor, cuts), Err(RunStop::Floor));
        }
        assert_eq!(next_cut(Some(()), RUN_CUTS), Err(RunStop::Cuts));
        assert_eq!(next_cut(Some(()), RUN_CUTS - 1), Ok(()));
    }

    #[test]
    fn a_head_stopped_short_of_its_leave_is_told_from_one_that_ran_out_to_it() {
        use super::HeadStop::{Inside, Leave, Past};
        use super::RunStop::{Cuts, Floor};
        use crate::clearance::{CellBudget, CellFloor, EngineRefusal, SharedCell};
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let (cube, top) = cube_top(tol);
        let (carrier, span) = piece([0.5, 0.5, 1.0], [0.5, 0.5, 2.0]);
        let at = |x: f64| Interval::from_bounds(x, x);
        let edge = crate::EdgeKey::default();
        let held = RunEdge::new(carrier.clone(), (at(span.0), at(span.1)));
        let rest = crate::injective::near_run::Rest {
            key: edge,
            edge: &held,
            on: [true, true],
        };
        let pair = super::AskedPair {
            shared: SharedCell::Face(top),
            a: top,
            b: top,
        };
        let read = |heads| {
            on_body(&cube, top, None, band, |face, square, regions| {
                super::short_head(pair, &rest, heads, face, square, regions, band)
            })
        };
        let none = (1.0, 1.0, None);
        // Whatever the head says of itself, its end decides.
        let stops = [Leave, Past(Floor), Past(Cuts), Inside(Floor), Inside(Cuts)];
        let top_of_band = band.escalate();
        for height in [0.0, 0.999 * top_of_band] {
            for stop in stops {
                for (heads, from) in [
                    ([(0.0, height, Some(stop)), none], 0.0),
                    (
                        [(0.0, 0.25, Some(Past(Floor))), (1.0, height, Some(stop))],
                        1.0,
                    ),
                ] {
                    let got = read(heads);
                    let (named, reached, on_cuts) = match got {
                        Some(EngineRefusal::Floor {
                            at: CellFloor::Head { edge, reached },
                            ..
                        }) => (edge, reached, false),
                        Some(EngineRefusal::Budget {
                            stop:
                                CellBudget::HeadCuts {
                                    edge,
                                    reached,
                                    max_run_cuts: super::RUN_CUTS,
                                },
                            ..
                        }) => (edge, reached, true),
                        _ => panic!("a head stopped {height:e} up at {stop:?}: {got:?}"),
                    };
                    assert!(
                        named == edge
                            && on_cuts == matches!(stop, Past(Cuts) | Inside(Cuts))
                            && (reached - (height - from).abs()).abs() < 1e-12,
                        "a head stopped {height:e} up at {stop:?}: {got:?}"
                    );
                }
            }
        }
        for height in [f64::midpoint(top_of_band, super::head_level(band)), 0.5] {
            for stop in stops {
                let got = read([(0.0, height, Some(stop)), (1.0, height, Some(stop))]);
                assert!(
                    got.is_none(),
                    "heads that ran {height:e} up, stopped at {stop:?}: {got:?}"
                );
            }
        }
    }

    /// **An edge whose head ran out of cuts within the band refuses by that
    /// budget, and not as an edge found in the band** ([`super::ask_rest`]).
    /// A half circle of radius 0.4 over the described unit cube's top face,
    /// from a point of the face, tilted to stand 13 `ε` off it at its far end:
    /// it leaves the head's level, 11 `ε`, some two radians round, so it has a
    /// rest. A path of the face is straight and the arc is not, so each piece
    /// of the head is some `√ε` long, and at `ε` 1e-9 or finer there are more
    /// of them than a head may cut: it stops where the arc is still in the
    /// band, which says nothing of whether the arc comes back into it. At `ε`
    /// 1e-6 they are few, and the edge clears. So does the arc tilted
    /// by a thousandth at any `ε`, whose head is short.
    ///
    /// Red where the ask does not look at whether the head was short
    /// ([`super::short_head`]).
    #[test]
    fn an_arc_whose_head_runs_out_of_cuts_in_the_band_refuses_by_the_head() {
        use super::super::{FaceRead, RegionAnswer, RegionAsk, Regions};
        use crate::clearance::{CellBudget, EngineRefusal, SharedCell, Which};
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let (cube, top) = cube_top(tol);
        let at = |x: f64| Interval::from_bounds(x, x);
        let key = crate::EdgeKey::default();
        let read = |tilt: f64| {
            let (n, u) = (Vec3::new(-tilt, 0.0, 1.0), Vec3::new(-1.0, 0.0, -tilt));
            let long = tilt.hypot(1.0);
            let arc = circle([0.5, 0.5, 1.0 + 0.4 * tilt], n / long, u / long, 0.4);
            let held = RunEdge::new(arc, (at(0.0), at(core::f64::consts::PI)));
            let rest = crate::injective::near_run::Rest {
                key,
                edge: &held,
                on: [true, false],
            };
            let pair = super::AskedPair {
                shared: SharedCell::Face(top),
                a: top,
                b: top,
            };
            on_body(&cube, top, None, band, |face, square, regions| {
                // The arc is over the square's inside, so every path beside it
                // lies in the square: the door is not asked some thousands of
                // times.
                let mut read = |w: &FaceRead<'_>, ask: RegionAsk| match ask {
                    RegionAsk::Path(_) => RegionAnswer::Path(true),
                    ask => (regions.read)(w, ask),
                };
                let mut door = Regions { read: &mut read };
                super::ask_rest(pair, Which::First, &rest, (face, square), &mut door, band)
            })
        };
        assert_eq!(read(1e-3), None, "an arc that leaves at once clears");
        let got = read(13.0 * band.zero() / 0.8);
        if tol.eps() > 1e-8 {
            assert_eq!(got, None, "few pieces to its leave");
            return;
        }
        assert!(
            matches!(
                got,
                Some(EngineRefusal::Budget {
                    stop: CellBudget::HeadCuts {
                        edge,
                        reached,
                        max_run_cuts: super::RUN_CUTS,
                    },
                    ..
                }) if edge == key && reached > 0.0 && reached < 0.8
            ),
            "{got:?}"
        );
    }

    /// **An edge's heads end where it leaves the level of a face, and its
    /// rest runs between them.** Against the described unit cube's top
    /// face, the unit square in `z = 1`, read through the engine's region
    /// door ([`on_body`]):
    /// - a half circle over its side `y = 0`, both ends on it (an edge
    ///   whose two ends lie on what two faces share): a head from each
    ///   end, each stopped where it leaves, and a rest between them, clear;
    /// - a segment lying on the square: its head holds it whole, no rest;
    /// - a segment rising off the square's middle that leaves the level
    ///   a two-thousandth of its length short of its far end: a head out
    ///   to the leave, and that short rest, clear.
    ///
    /// Red where a curved piece is read as within by its ends alone (the
    /// half circle would have no rest), where two heads or a short rest
    /// are read as no rest, where a head that held the edge leaves a rest
    /// of no length, or where a head stops short of the level `K·ε + ε`.
    #[test]
    fn an_edges_heads_end_where_it_leaves_the_level_and_its_rest_runs_between_them() {
        use super::{Read, Split, distance_to_face, head_level, split};
        use crate::injective::near_run::PartAt;
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let level = band.escalate() + band.zero();
        let least = super::head_least(band) / level;
        let lift = |c: Curve3<f64>| c.fixture_at(geom_core::lift::Certified);
        let at = |x: f64| Interval::from_bounds(x, x);
        let (cube, top) = cube_top(tol);
        // A head may read past the leave by the rounding of the heights
        // about `z = 1`: a few ulps of it, over the piece's slope.
        let ulps = 4.0 * f64::EPSILON;
        let heads_and_rest = |carrier: &Curve3<Interval>, span: (f64, f64), on: [bool; 2]| {
            on_body(&cube, top, None, band, |face, square, regions| {
                let (cut, heads) = split(carrier, span, on, face, square, regions, band);
                let rest = match cut {
                    Split::Rest { span: (a, b), .. } => Some(distance_to_face(
                        &PartAt::Edge(&RunEdge::new(carrier.clone(), (at(a), at(b)))),
                        face,
                        square,
                        regions,
                        band,
                    )),
                    Split::NoRest => None,
                };
                (cut, heads, rest)
            })
        };
        assert_eq!(head_level(band), level, "the head's level is the band to ε");

        // The half circle over (0, 0, 1)–(1, 0, 1), up into z, its start at
        // (1, 0, 1); it leaves the square along z, so each head is the
        // arc out to the level.
        let half = lift(Curve3::circle(
            Point3::new(0.5, 0.0, 1.0),
            -Vec3::unit_y(),
            geom_core::Size::fixture(0.5),
            Vec3::unit_x(),
        ));
        let pi = core::f64::consts::PI;
        let (cut, heads, rest) = heads_and_rest(&half, (0.0, pi), [true, true]);
        let leave = (2.0 * level).asin();
        let Split::Rest {
            span: (a, b),
            stops,
        } = cut
        else {
            panic!("the half circle: no rest, {heads:?}")
        };
        assert!(
            stops.iter().all(Option::is_some) && heads.iter().all(Option::is_some),
            "the half circle: a head from each end, each stopped: {heads:?} {stops:?}"
        );
        assert!(
            [a, pi - b]
                .iter()
                .all(|t| (0.999_99 * least * leave..=leave + 2.0 * ulps).contains(t)),
            "the half circle: heads to {a:e} and {:e} along, the leave {leave:e} along",
            pi - b
        );
        assert!(
            matches!(rest, Some(Read::Clear)),
            "the half circle's rest: {rest:?}"
        );

        // A segment lying on the square: no rest.
        let (on_face, span) = piece([0.2, 0.2, 1.0], [0.6, 0.7, 1.0]);
        let (cut, heads, rest) = heads_and_rest(&on_face, span, [true, false]);
        assert!(
            cut == Split::NoRest
                && rest.is_none()
                && heads[0].is_some_and(|h| h.stop.is_none() && h.reached == span.1),
            "a segment on the square: {cut:?} {heads:?}"
        );

        // A segment from the middle rising `level / 0.25` per unit: it
        // leaves at 0.25 along, its far end at 0.25·1.0005.
        let rise = level / 0.25;
        let far = 0.25 * 1.0005;
        let (shallow, span) = piece(
            [0.5, 0.5, 1.0],
            [
                0.5 + far * (1.0 - rise * rise).sqrt(),
                0.5,
                1.0 + far * rise,
            ],
        );
        let (cut, heads, rest) = heads_and_rest(&shallow, span, [true, false]);
        let Split::Rest {
            span: (a, b),
            stops,
        } = cut
        else {
            panic!("the shallow segment: no rest, {heads:?}")
        };
        assert!(
            (0.999_99 * least * 0.25..=0.25 + ulps / rise).contains(&a)
                && b == span.1
                && stops[0].is_some()
                && stops[1].is_none(),
            "the shallow segment: its rest {a:e}..{b:e} of {span:?}, stops {stops:?}"
        );
        assert!(
            matches!(rest, Some(Read::Clear)),
            "the shallow segment's rest: {rest:?}"
        );
    }

    /// What a stand-in region says of a wall's cells and stations
    /// ([`beside_a_quarter_wall`]).
    #[derive(Clone, Copy, Debug)]
    enum Placed {
        /// Every cell and every station inside.
        Cells,
        /// No cell, and every station inside.
        Stations,
        /// None of either.
        Nothing,
    }

    /// **What a concentric arc reads against a wall**, as the part of an
    /// edge ([`super::read_to_face`]), at the stall's constant: the wall a
    /// quarter of a cylinder of radius and height `r` about `z`, its carrier
    /// or the same quarter as a rational spline; the arc of radius `r + off`
    /// at half its height, clear of the wall's ends, so `|off|` is the
    /// distance. `placed` is what the region says of the wall's cells and
    /// stations. With the reading, how many cells and stations it asked of.
    fn asks_beside_a_quarter_wall(
        r: f64,
        spline: bool,
        off: f64,
        placed: Placed,
    ) -> (super::Read, [u32; 2]) {
        use super::super::{CellRegion, FaceRead, PartGap, RegionAnswer, RegionAsk, Regions};
        use crate::injective::near_run::{Keyed, PartAt};
        let band = geom_core::Band::linear(Tol::witness()).unwrap();
        let circle = |z: f64, r: f64| {
            Curve3::circle(
                Point3::new(0.0, 0.0, z),
                Vec3::new(0.0, 0.0, 1.0),
                geom_core::Size::fixture(r),
                Vec3::new(1.0, 0.0, 0.0),
            )
        };
        let (wall, chart) = if spline {
            use geom_core::spline::KnotVector;
            let control = [(r, 0.0), (r, r), (0.0, r)]
                .iter()
                .flat_map(|&(x, y)| [0.0, r].map(|z| Point3::new(x, y, z)))
                .collect();
            let half = core::f64::consts::FRAC_1_SQRT_2;
            let net = geom::NurbsSurface::new(
                KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
                KnotVector::unit_segment(core::num::NonZeroUsize::MIN),
                control,
                vec![1.0, 1.0, half, half, 1.0, 1.0],
            );
            (
                Surface::Nurbs(std::sync::Arc::new(net.unwrap())),
                ((0.0, 1.0), (0.0, 1.0)),
            )
        } else {
            (
                Surface::Cylinder {
                    frame: geom::Frame::new(
                        Point3::new(0.0, 0.0, 0.0),
                        Vec3::unit_z(),
                        Vec3::unit_x(),
                    ),
                    radius: geom::Radius::fixture(r, Tol::witness()),
                },
                ((0.0, core::f64::consts::FRAC_PI_2), (0.0, r)),
            )
        };
        let wall = wall.fixture_at(geom_core::lift::Certified);
        let boundary = crate::injective::Boundary::default();
        let face = FaceRead {
            face: crate::FaceKey::default(),
            surface: &wall,
            boundary: &boundary,
            singular: &[],
            root: Cell::bare(&wall, chart.0, chart.1),
            posed: false,
            side_b: true,
            cell_on: Box::new(|u, v| Cell::bare(&wall, u, v)),
        };
        let arc = circle(0.5 * r, r + off).fixture_at(geom_core::lift::Certified);
        let span = [0.1, 1.4].map(|t| Interval::from_bounds(t, t));
        let (mut cells, mut stations) = (0, 0);
        let mut region = |_: &FaceRead<'_>, ask: RegionAsk| match ask {
            RegionAsk::Cell(_) | RegionAsk::Side(_) => {
                cells += 1;
                RegionAnswer::Cell(match placed {
                    Placed::Cells => CellRegion::Inside,
                    Placed::Stations | Placed::Nothing => CellRegion::Undecided,
                })
            }
            // The wall has no trim, so its feet are never asked.
            RegionAsk::Free(_) => RegionAnswer::Free(None),
            // A head's alone.
            RegionAsk::Path(_) => RegionAnswer::Path(false),
            RegionAsk::Station(_) => {
                stations += 1;
                RegionAnswer::Station(match placed {
                    Placed::Cells | Placed::Stations => Some(crate::FaceContainment::In),
                    Placed::Nothing => None,
                })
            }
            RegionAsk::Part(..) => RegionAnswer::Part(PartGap::Unread),
        };
        let got = super::read_to_face(
            &PartAt::Edge(&RunEdge::new(arc, (span[0], span[1]))),
            &face,
            &Keyed::of(&boundary),
            &mut Regions { read: &mut region },
            band,
            super::STALL_CUTS,
        );
        (got, [cells, stations])
    }

    /// [`asks_beside_a_quarter_wall`]'s reading alone, with every cell and
    /// station placed inside (`decided`) or none.
    fn beside_a_quarter_wall(r: f64, spline: bool, off: f64, decided: bool) -> super::Read {
        let placed = if decided {
            Placed::Cells
        } else {
            Placed::Nothing
        };
        asks_beside_a_quarter_wall(r, spline, off, placed).0
    }

    /// **A station is asked for only where it can refuse the part**
    /// ([`beside_a_quarter_wall`]): of a wall whose cells the region leaves
    /// undecided and whose every station it places inside, an arc seven
    /// bands off asks for none and clears, and one half a band off asks for
    /// one and is refused by it. Red where a station past the band is asked
    /// for.
    #[test]
    fn a_station_past_the_band_is_not_asked_for() {
        use super::Read;
        let tol = Tol::witness();
        let b = geom_core::Band::linear(tol).unwrap().escalate();
        let read = |bands: f64| {
            asks_beside_a_quarter_wall(1.0e6 * tol.eps(), true, bands * b, Placed::Stations)
        };
        let (got, [cells, stations]) = read(7.0);
        assert!(matches!(got, Read::Clear), "{got:?}");
        assert!(cells > 0, "the walk reads the wall's cells");
        assert_eq!(stations, 0, "seven bands off, in {cells} cells");
        let (got, [_, stations]) = read(0.5);
        assert!(matches!(got, Read::InBand(_)), "{got:?}");
        assert_eq!(stations, 1, "half a band off");
    }

    /// **An arc beside a spline wall never clears inside the band, and
    /// clears past it** ([`beside_a_quarter_wall`], `1e6·ε` across). Within
    /// the band it reads `InBand`; seven bands off it reads `Clear`, which
    /// boxes alone do not reach in `RUN_CUTS`. At 0.99 of the band the
    /// found distance's enclosure may cross the band's edge, so only a
    /// false `Clear` is refused there. Red where the reading along the
    /// cell's normal reads past the distance, or where a cut that closes an
    /// overlap counts as idle.
    #[test]
    fn an_arc_beside_a_spline_wall_never_clears_inside_the_band() {
        use super::Read;
        let tol = Tol::witness();
        let k = geom_core::Band::linear(tol).unwrap().escalate();
        let read = |bands: f64| beside_a_quarter_wall(1.0e6 * tol.eps(), true, bands * k, true);
        for bands in [-0.9, -0.5, 0.0, 0.5, 0.9] {
            let got = read(bands);
            assert!(matches!(got, Read::InBand(_)), "{bands} bands: {got:?}");
        }
        for bands in [-0.99, 0.99] {
            let got = read(bands);
            assert!(!matches!(got, Read::Clear), "{bands} bands: {got:?}");
        }
        for bands in [-7.0, 7.0] {
            let got = read(bands);
            assert!(matches!(got, Read::Clear), "{bands} bands: {got:?}");
        }
    }

    /// **An arc on a wall whose region decides nothing is read at the band,
    /// its bracket kept, at any size** ([`STALL_CUTS`]): no point of the wall
    /// is placed, so the bracket is all a refusal has to show. The low end is
    /// a distance, never below zero. Red at a share of 0.9 or 1
    /// ([`super::BELOW_ZERO_SHARE`]), where an overlap is handed out as the low
    /// end, and where a cell is cut across the wider of its chart's spans: the
    /// small wall's are then halved across their turn long after they are
    /// longer along the axis, and run to the budget.
    #[test]
    fn an_arc_on_a_wall_is_read_at_the_band_at_any_size() {
        use super::Read;
        for r in [1.0, 1.0e-3] {
            let got = beside_a_quarter_wall(r, false, 0.0, false);
            assert!(
                matches!(got, Read::AtBand((0.0, h)) if h == f64::INFINITY),
                "a cylinder of radius {r}: {got:?}"
            );
        }
    }

    /// **A frontier of more pairs than the stall tied at the least low,
    /// worked through, is no stall.** A point over a plane face whose
    /// region decides no cell, every cell's part read at a gap the row
    /// chooses: at half the band (tied at the least low) or at twice it
    /// (past it). Both halves of a cut share one fate: they rise where
    /// the top two bits of a multiplicative mix of the cut cell's place
    /// and the halves' depth are zero (a quarter of the cuts), else stay
    /// tied, and every half rises seventeen cuts down. The tied frontier
    /// grows by about half each level to more than [`STALL_CUTS`] pairs,
    /// each taken off it by a cut whose halves both rise, until none is
    /// left and the reading clears. Red where a cut that takes a
    /// pair off the tied frontier counts as idle: the least low then
    /// stands still for every cut and the reading stops at the band.
    #[test]
    fn a_tied_frontier_wider_than_the_stall_worked_through_is_no_stall() {
        use super::super::{
            Cell, CellRegion, FaceRead, PartGap, RegionAnswer, RegionAsk, Regions, enclosure,
        };
        use super::{Read, STALL_CUTS, read_to_face};
        use crate::injective::near_run::{Keyed, PartAt};
        let band = geom_core::Band::linear(Tol::witness()).unwrap();
        let (tied, risen) = (0.5 * band.escalate(), 2.0 * band.escalate());
        // The face's chart, about a hundredth of the band across (a power
        // of two, so every cut halves it exactly): every point of it is far
        // closer to the point than the gaps read.
        let side = (0.01 * band.escalate()).log2().round().exp2();
        const LEVELS: i32 = 17;
        let plane = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        }
        .fixture_at(geom_core::lift::Certified);
        let boundary = crate::injective::Boundary::default();
        let face = FaceRead {
            face: crate::FaceKey::default(),
            surface: &plane,
            boundary: &boundary,
            singular: &[],
            root: Cell {
                u: (0.0, side),
                v: (0.0, side),
                enc: enclosure(&plane, (0.0, side), (0.0, side)),
                capped: false,
                cuts: 0,
            },
            posed: false,
            side_b: true,
            cell_on: Box::new(|u, v| Cell {
                u,
                v,
                enc: enclosure(&plane, u, v),
                capped: false,
                cuts: 0,
            }),
        };
        // Per level, how many cells were read tied.
        let mut at_level = [0u32; LEVELS as usize];
        let mut read = |_: &FaceRead<'_>, ask: RegionAsk| match ask {
            // The tied frontier the row works through is the cells'; a set
            // about the point is left to them, as every cell is.
            RegionAsk::Cell(_) | RegionAsk::Side(_) => RegionAnswer::Cell(CellRegion::Undecided),
            RegionAsk::Free(..) => RegionAnswer::Free(None),
            RegionAsk::Path(_) => RegionAnswer::Path(false),
            RegionAsk::Station(_) => RegionAnswer::Station(Some(crate::FaceContainment::Out)),
            RegionAsk::Part(cell, ..) => {
                let (wu, wv) = (cell.u.1 - cell.u.0, cell.v.1 - cell.v.0);
                let level = |w: f64| (side / w).log2().round() as i32;
                let depth = level(wu) + level(wv);
                // The cell cut to make this one: u is halved first, so a
                // cell narrower in u than in v was cut along u.
                let slot = |lo: f64, w: f64| (lo / w).floor() as u64;
                let parent = if wu < wv {
                    (slot(cell.u.0, 2.0 * wu), slot(cell.v.0, wv))
                } else {
                    (slot(cell.u.0, wu), slot(cell.v.0, 2.0 * wv))
                };
                // A quarter of the parents, by the top bits of a mix.
                let hash = ((parent.0 << 40) ^ (parent.1 << 20) ^ depth as u64)
                    .wrapping_mul(0x9E37_79B9_7F4A_7C15)
                    >> 62;
                let rises = depth >= LEVELS || (depth > 0 && hash == 0);
                if !rises {
                    at_level[depth as usize] += 1;
                }
                RegionAnswer::Part(PartGap::Low(if rises { risen } else { tied }))
            }
        };
        let over = Point3::new(
            Interval::from_bounds(side / 2.0, side / 2.0),
            Interval::from_bounds(side / 2.0, side / 2.0),
            Interval::from_bounds(0.0, 0.0),
        );
        let got = read_to_face(
            &PartAt::Point(over),
            &face,
            &Keyed::of(&boundary),
            &mut Regions { read: &mut read },
            band,
            STALL_CUTS,
        );
        assert!(
            matches!(got, Read::Clear),
            "a tied frontier worked through to its end: {got:?}"
        );
        let widest = at_level.iter().copied().max().unwrap_or(0);
        assert!(
            widest > STALL_CUTS,
            "the tied frontier reaches {widest} pairs at a level: {at_level:?}"
        );
    }

    /// **A reading that can cut no finer stops at the `f64` grid, not at a
    /// budget.** A plane face whose chart is one grid step wide on each
    /// axis, its region deciding no cell and placing no station:
    /// - a point half a band over it is read against its one cell, which
    ///   does not halve, with no point of the face found: undecided at
    ///   [`RunStop::Floor`](super::RunStop::Floor);
    /// - searched for a point clear of a face a thousand bands off, it has
    ///   none placed on it and its one cell's bound is past the band:
    ///   [`Whole::Floor`](super::Whole::Floor).
    ///
    /// Red where either is told as its budget, and where the search reads
    /// a cell it cannot halve as within the band.
    #[test]
    fn a_face_one_grid_step_wide_stops_a_reading_at_the_floor() {
        use super::super::{
            Cell, CellRegion, FaceRead, PartGap, RegionAnswer, RegionAsk, Regions, enclosure,
        };
        use super::{Read, RunStop, STALL_CUTS, Whole, a_point_clear_of, read_to_face};
        use crate::injective::near_run::{Keyed, PartAt};
        let band = geom_core::Band::linear(Tol::witness()).unwrap();
        let k = band.escalate();
        let plane_at = |z: f64| {
            Surface::Plane {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, z),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
            }
            .fixture_at(geom_core::lift::Certified)
        };
        let boundary = crate::injective::Boundary::default();
        fn face<'a>(
            s: &'a Surface<Interval>,
            b: &'a crate::injective::Boundary,
            side_b: bool,
        ) -> FaceRead<'a> {
            let step = (1.0, 1.0_f64.next_up());
            FaceRead {
                face: crate::FaceKey::default(),
                surface: s,
                boundary: b,
                singular: &[],
                root: Cell {
                    u: step,
                    v: step,
                    enc: enclosure(s, step, step),
                    capped: false,
                    cuts: 0,
                },
                posed: false,
                side_b,
                cell_on: Box::new(|u, v| Cell {
                    u,
                    v,
                    enc: enclosure(s, u, v),
                    capped: false,
                    cuts: 0,
                }),
            }
        }
        let mut read = |_: &FaceRead<'_>, ask: RegionAsk| match ask {
            RegionAsk::Cell(_) | RegionAsk::Side(_) => RegionAnswer::Cell(CellRegion::Undecided),
            RegionAsk::Free(..) => RegionAnswer::Free(None),
            RegionAsk::Path(_) => RegionAnswer::Path(false),
            RegionAsk::Station(_) => RegionAnswer::Station(Some(crate::FaceContainment::Out)),
            RegionAsk::Part(..) => RegionAnswer::Part(PartGap::Unread),
        };
        let (here, away) = (plane_at(0.0), plane_at(1.0e3 * k));
        let at = |x: f64| Interval::from_bounds(x, x);
        let keyed = Keyed::of(&boundary);
        let got = read_to_face(
            &PartAt::Point(Point3::new(at(1.0), at(1.0), at(0.5 * k))),
            &face(&here, &boundary, true),
            &keyed,
            &mut Regions { read: &mut read },
            band,
            STALL_CUTS,
        );
        assert!(
            matches!(got, Read::Undecided(RunStop::Floor, (_, h)) if h == f64::INFINITY),
            "a point over the face: {got:?}"
        );
        let found = a_point_clear_of(
            (&keyed, &face(&here, &boundary, false)),
            &[],
            &face(&away, &boundary, true),
            &keyed,
            &mut Regions { read: &mut read },
            band,
        );
        assert_eq!(found, Whole::Floor);
    }

    /// **A face every point of which stands within the band of the other
    /// refuses as within the band, by name**: the hole row's plateau with
    /// no hole, half a band over a whole face. Every cell's foot lands on
    /// the face below, so the search drops each by its bound and the pair
    /// refuses as a `Sliver` naming the face as its part
    /// ([`StrangerPart::Face`]), never clearing it. The two faces have
    /// their own keys, and either way round the pair names the face asked
    /// first, as the first ([`Which::First`](super::super::Which)).
    #[test]
    fn a_face_wholly_within_the_band_of_the_other_refuses_naming_it() {
        use super::super::EngineRefusal;
        use super::super::{
            Cell, CellRegion, FaceRead, NearPart, RegionAnswer, RegionAsk, Regions, StrangerPart,
            enclosure,
        };
        use crate::injective::Shared;
        use geom_core::Interval;
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let b = band.escalate();
        let plane_at = |z: f64| {
            Surface::Plane {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, z),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
            }
            .fixture_at(geom_core::lift::Certified)
        };
        let boundary = crate::injective::Boundary::default();
        fn face<'a>(
            key: crate::FaceKey,
            s: &'a Surface<Interval>,
            b: &'a crate::injective::Boundary,
            side_b: bool,
        ) -> FaceRead<'a> {
            FaceRead {
                face: key,
                surface: s,
                boundary: b,
                singular: &[],
                root: Cell {
                    u: (0.0, 1.0),
                    v: (0.0, 1.0),
                    enc: enclosure(s, (0.0, 1.0), (0.0, 1.0)),
                    capped: false,
                    cuts: 0,
                },
                posed: false,
                side_b,
                cell_on: Box::new(move |u, v| Cell {
                    u,
                    v,
                    enc: enclosure(s, u, v),
                    capped: false,
                    cuts: 0,
                }),
            }
        }
        let key =
            |n: u64| -> crate::FaceKey { slotmap::KeyData::from_ffi((1u64 << 32) | n).into() };
        let (lower, upper) = (plane_at(0.0), plane_at(0.5 * b));
        let (below, above) = (key(1), key(2));
        // Both faces are their whole windows.
        let mut read = |_: &FaceRead<'_>, ask: RegionAsk| match ask {
            RegionAsk::Cell(_) | RegionAsk::Side(_) => RegionAnswer::Cell(CellRegion::Inside),
            RegionAsk::Free(..) => RegionAnswer::Free(Some(crate::cell_region::ClearedBy::Held)),
            RegionAsk::Path(_) => RegionAnswer::Path(true),
            RegionAsk::Station(_) => RegionAnswer::Station(Some(crate::FaceContainment::In)),
            RegionAsk::Part(..) => RegionAnswer::Part(super::super::PartGap::Unread),
        };
        // Asked either way round, the first face is searched first and
        // named, as the first.
        for (first, second) in [
            ((above, &upper), (below, &lower)),
            ((below, &lower), (above, &upper)),
        ] {
            let found = super::ask(
                (
                    &face(first.0, first.1, &boundary, false),
                    &face(second.0, second.1, &boundary, true),
                ),
                &Shared::default(),
                super::RestAsk::at::<f64>(),
                &mut Regions { read: &mut read },
                band,
            );
            let Some(EngineRefusal::Sliver {
                a,
                b: other,
                near: Some(near),
                ..
            }) = &found
            else {
                panic!("half a band over a whole face: {found:?}");
            };
            let NearPart {
                stranger,
                of,
                length,
                ..
            } = near.as_ref();
            assert!(
                (*a, *other) == (first.0, second.0)
                    && matches!(stranger, StrangerPart::Face(f) if *f == first.0)
                    && matches!(of, super::super::Which::First)
                    && length.1 <= b,
                "half a band over a whole face, {:?} first: {found:?}",
                first.0
            );
        }
    }

    /// The head's strata rows' level: today's, at the witness tolerance.
    fn strata_level() -> f64 {
        super::head_level(geom_core::Band::linear(Tol::witness()).unwrap())
    }

    /// The straight piece from `a` to `b`, over places.
    fn piece(a: [f64; 3], b: [f64; 3]) -> (Curve3<Interval>, (f64, f64)) {
        let (line, (_, length)) = exact_segment(a, b);
        (line, (0.0, super::place_mid(length)))
    }

    /// The circle of radius `r` about `c`, its axis `n` and its angle
    /// zero along `u`, all exact.
    fn circle(c: [f64; 3], n: Vec3<f64>, u: Vec3<f64>, r: f64) -> Curve3<Interval> {
        Curve3::circle(
            Point3::new(c[0], c[1], c[2]),
            n,
            geom_core::Size::fixture(r),
            u,
        )
        .fixture_at(geom_core::lift::Certified)
    }

    /// **A piece is read against a boundary edge only where its feet lie
    /// within the edge's span, and its distance to the edge's carrier is
    /// enclosed from above** (`super::farthest_from_edge`), at the head's
    /// level `L`.
    ///
    /// On the edge `x ∈ [0, 1]` of the `x` axis:
    /// - a segment `0.5 L` off the line, over `x ∈ [0.2, 0.8]`: its
    ///   distance, `0.5 L`; over `[1.1, 1.5]`, past the span, and over
    ///   `[0.8, 1.2]`, across its end: none;
    /// - an arc of radius `0.2` touching the line from below, `1e-4`
    ///   either side of `x = 0.5`, and of `x = 1 − 2e-4`: within four
    ///   times its true greatest distance, `0.2 (1 − cos 5e-4)`, and not
    ///   under it; of `x = 1 − 5e-5`, its middle's foot in the span and
    ///   its far end's past it: none.
    ///
    /// On the same edge with each end known to `1e-3` alone: a segment
    /// from past the end's bracket reads its distance; one from inside
    /// it, `x = 5e-4`, none, the end perhaps past it. The same on the arc
    /// below, its start known to `1e-3`.
    ///
    /// On the quarter arc of the unit circle about `z` from angle 0 to
    /// 1.2:
    /// - a chord of the circle between angles `0.1` and `0.5`, both ends on
    ///   it: not under its middle's distance, `1 − cos 0.2`;
    /// - a segment tangent to the circle at angle `0.5`, `1e-4` long: within
    ///   four times its true greatest distance `√(1 + 1e-8) − 1`, and not
    ///   under it; at angle `1.5`, past the arc's end: none;
    /// - that tangent `1e-6` over the circle's plane, as far under it, and
    ///   from the one to the other: `1e-6` to a hundredth, and not under
    ///   its true distance.
    ///
    /// On arcs of the same circle past a half turn, over `[0, 3.17]` and
    /// over `[0, 4]`, a tangent at angle 1.5 reads its distance and one at
    /// angle 5 none.
    ///
    /// Red where an edge's span is not read (the rows past it are read at
    /// the line's distance); where a curved piece's feet are read at its
    /// middle's alone (the arc across the end); where a bracket is read at
    /// its near side (the wide ends); where a straight piece is read by its
    /// ends alone against a circle (the chord reads zero); or by one end
    /// (the tangent).
    #[test]
    fn a_piece_is_read_against_an_edge_only_where_its_feet_lie_in_its_span() {
        use super::{Stretch, farthest_from_edge};
        let level = strata_level();
        let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        let x_axis = exact_segment([0.0; 3], [1.0, 0.0, 0.0]).0;
        let unit_circle = circle([0.0; 3], z, x, 1.0);
        let wide = |a: f64, w: f64| Interval::from_bounds(a - w, a + w);
        let read_over = |edge: &Curve3<Interval>,
                         span: (Interval, Interval),
                         (c, t): (Curve3<Interval>, (f64, f64))| {
            farthest_from_edge(edge, span, &Stretch::of(&c, t).unwrap(), f64::INFINITY)
        };
        let read = |edge: &Curve3<Interval>, (a, b): (f64, f64), of| {
            read_over(edge, (wide(a, 0.0), wide(b, 0.0)), of)
        };
        let line_span = (0.0, 1.0);
        let off = 0.5 * level;
        let along = |x0: f64, x1: f64| piece([x0, -off, 0.0], [x1, -off, 0.0]);
        let beside = |d: Option<f64>| d.is_some_and(|d| (off..=1.001 * off).contains(&d));
        let d = read(&x_axis, line_span, along(0.2, 0.8));
        assert!(beside(d), "beside the line: {d:?}");
        for (what, piece) in [("past", along(1.1, 1.5)), ("across", along(0.8, 1.2))] {
            assert_eq!(
                read(&x_axis, line_span, piece),
                None,
                "{what} the span's end"
            );
        }
        let r = 0.2;
        let half = 1e-4 / r;
        let touching = |at: f64| (circle([at, -r, 0.0], z, y, r), (-half, half));
        let truth = r * (1.0 - half.cos());
        for at in [0.5, 1.0 - 2e-4] {
            let d = read(&x_axis, line_span, touching(at)).expect("the arc's feet lie in the span");
            assert!(
                (truth..=4.0 * truth).contains(&d),
                "the arc touching the line at {at}: {d:e}, truly {truth:e}"
            );
        }
        assert_eq!(
            read(&x_axis, line_span, touching(1.0 - 5e-5)),
            None,
            "the arc across the span's end"
        );
        let loose = (wide(0.0, 1e-3), wide(1.0, 1e-3));
        let d = read_over(&x_axis, loose, along(2e-3, 0.998));
        assert!(beside(d), "past both ends' brackets: {d:?}");
        for (what, piece) in [("start", along(5e-4, 0.5)), ("end", along(0.5, 1.0 - 5e-4))] {
            assert_eq!(
                read_over(&x_axis, loose, piece),
                None,
                "inside the {what}'s bracket"
            );
        }
        let arc_span = (0.0, 1.2);
        let on = |a: f64| [a.cos(), a.sin(), 0.0];
        let sagitta = 1.0 - 0.2_f64.cos();
        let chord = read(&unit_circle, arc_span, piece(on(0.1), on(0.5)));
        assert!(
            chord.is_some_and(|d| d >= sagitta),
            "the chord: {chord:?}, its middle {sagitta:e} off the circle"
        );
        let len = 1e-4;
        let tangent = |a: f64, h0: f64, h1: f64| {
            piece(
                [a.cos(), a.sin(), h0],
                [a.cos() - len * a.sin(), a.sin() + len * a.cos(), h1],
            )
        };
        let truth = (1.0 + len * len).sqrt() - 1.0;
        let d =
            read(&unit_circle, arc_span, tangent(0.5, 0.0, 0.0)).expect("its feet lie in the arc");
        assert!(
            (truth..=4.0 * truth).contains(&d),
            "the tangent against the circle: {d:e}, truly {truth:e}"
        );
        assert_eq!(
            read(&unit_circle, arc_span, tangent(1.5, 0.0, 0.0)),
            None,
            "past the arc's end"
        );
        let h = 1e-6;
        for (h0, h1) in [(h, h), (-h, -h), (h, -h)] {
            let d = read(&unit_circle, arc_span, tangent(0.5, h0, h1))
                .expect("its feet lie in the arc");
            assert!(
                (h.hypot(truth) * (1.0 - 1e-9)..=1.01 * h).contains(&d),
                "the tangent from {h0:e} to {h1:e} over the circle's plane: {d:e}"
            );
        }
        let loose = (wide(0.0, 1e-3), wide(1.2, 1e-3));
        assert!(
            read_over(&unit_circle, loose, tangent(2e-3, 0.0, 0.0)).is_some()
                && read_over(&unit_circle, loose, tangent(5e-4, 0.0, 0.0)).is_none(),
            "past the arc's start's bracket, and inside it"
        );
        for turn in [3.17, 4.0] {
            let at = |a: f64| read(&unit_circle, (0.0, turn), tangent(a, 0.0, 0.0));
            assert!(
                at(1.5).is_some_and(|d| d <= 4.0 * truth) && at(5.0).is_none(),
                "an arc of {turn}: {:?} in it, {:?} past it",
                at(1.5),
                at(5.0)
            );
        }
    }

    /// **A piece's distance to an edge on any carrier is read from above,
    /// and closely**: on an ellipse's arc, the same arc on a rational
    /// spline, a whole ellipse, and a spline whose parametrisation stalls
    /// at a corner in its middle, each a unit or so across; against a
    /// tangent segment, a chord and an arc of the osculating radius, `1e-4`
    /// and `1e-2` long, offset by up to `1e-6` in the plane and across it,
    /// about nine places along the edge and one astride each end.
    ///
    /// Each piece is read not at all or no nearer than its farthest sample
    /// is from the edge, whose own distance is the one the carrier's own foot
    /// search finds. At `1e-4` long and clear of the ends and the stall each
    /// is read, within three times that and the square of its length, the
    /// order of the reading's slack. Astride an end each reads none; so
    /// does one astride the whole ellipse's seam.
    ///
    /// Red where the reading leaves out what a stretch does between its
    /// ends (the chords), or is taken at its middle alone (the tangents),
    /// or where an edge's span is not read, or at its ends too.
    #[test]
    fn a_piece_is_read_against_an_edge_on_any_carrier_from_above() {
        use super::{Stretch, farthest_from_edge};
        let band = geom_core::Band::linear(Tol::witness()).unwrap();
        let exact = |x: f64| Interval::from_bounds(x, x);
        let ellipse = Curve3::<f64>::ellipse(
            Point3::new(0.1, 0.2, 0.3),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            geom_core::Size::fixture(0.6),
            Vec3::unit_x(),
        )
        .unwrap();
        let spline = crate::region::fixture_spline_of_conic(&ellipse, (0.3, 2.5));
        let stalled = {
            let knots =
                geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2)
                    .unwrap();
            let net = [[0.0, 0.0], [0.5, 0.1], [0.5, 0.1], [1.0, -0.2]];
            let net = net.map(|[x, y]| Point3::new(x, y, 0.0)).to_vec();
            let net = geom::NurbsCurve3::new(knots, net, vec![1.0; 4]).unwrap();
            Curve3::Nurbs(std::sync::Arc::new(net))
        };
        let turn = core::f64::consts::TAU;
        let edges = [
            ("an ellipse's arc", ellipse.clone(), (0.3, 2.5), None),
            ("that arc on a spline", spline, (0.0, 1.0), None),
            ("a whole ellipse", ellipse, (0.0, turn), None),
            ("a spline that stalls", stalled, (0.0, 1.0), Some(0.5)),
        ];
        let mut close = 0;
        for (what, edge, (a, b), stall) in edges {
            let lifted = edge.fixture_at(geom_core::lift::Certified);
            let places = (1..=9).map(|k| (f64::from(k) / 10.0, false));
            for (f, astride) in places.chain([(0.0, true), (1.0, true)]) {
                let t = a + (b - a) * f;
                let at_stall = stall.is_some_and(|s: f64| (s - t).abs() < 0.15);
                let at = edge.eval(t);
                let along = edge.deriv(if at_stall { t + 0.1 } else { t });
                let along = along / along.norm();
                let across = Vec3::unit_z().cross(along);
                for (long, off, up) in [
                    (1e-4, 0.0, 0.0),
                    (1e-4, 1e-6, 0.0),
                    (1e-4, -1e-7, 1e-6),
                    (1e-2, 0.0, 1e-6),
                ] {
                    let mid = at + across * off + Vec3::unit_z() * up;
                    let ends = [mid - along * (0.5 * long), mid + along * (0.5 * long)];
                    let xyz = |p: Point3<f64>| [p.x, p.y, p.z];
                    let chord = [-0.5, 0.5].map(|x| {
                        let q = edge.foot_within(mid + along * (x * long), (a, b), t, band);
                        edge.eval(q.seed()) + Vec3::unit_z() * up
                    });
                    let mut pieces = vec![("a tangent", piece(xyz(ends[0]), xyz(ends[1])))];
                    if !astride {
                        pieces.push(("a chord", piece(xyz(chord[0]), xyz(chord[1]))));
                    }
                    let arc = circle(xyz(mid - across), Vec3::unit_z(), across, 1.0);
                    pieces.push(("an arc", (arc, (-0.5 * long, 0.5 * long))));
                    for (kind, (c, (t0, t1))) in pieces {
                        let read = farthest_from_edge(
                            &lifted,
                            (exact(a), exact(b)),
                            &Stretch::of(&c, (t0, t1)).unwrap(),
                            1e-3,
                        );
                        let gap = |p: Point3<f64>| edge.foot_within(p, (a, b), t, band).gap();
                        let truth = (0..=4)
                            .map(|k| t0 + (t1 - t0) * f64::from(k) / 4.0)
                            .map(|t| c.eval(exact(t)).map(super::place_mid))
                            .map(gap)
                            .fold(0.0, f64::max);
                        let row =
                            format!("{kind} {long:e} long, {off:e} and {up:e} off {what} at {t}");
                        let Some(d) = read else {
                            assert!(
                                astride || at_stall || long > 1e-3,
                                "{row}: not read, truly {truth:e}"
                            );
                            continue;
                        };
                        assert!(d >= truth - 1e-15, "{row}: read {d:e}, truly {truth:e}");
                        if astride {
                            assert!(
                                what == "a whole ellipse" && d > 0.1,
                                "{row}: read {d:e} astride the span's end"
                            );
                        } else if long < 1e-3 && !at_stall {
                            assert!(
                                d <= 3.0 * (truth + long * long),
                                "{row}: read {d:e}, truly {truth:e}"
                            );
                            close += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(close, 3 * 3 * (9 * 3 + 6), "the pieces read closely");
    }

    /// A clamped spline of unit weights in the plane `z = 0`.
    fn plane_spline(net: &[[f64; 2]], knots: &[f64], degree: usize) -> Curve3<f64> {
        let knots = geom_core::spline::KnotVector::clamped(knots.to_vec(), degree).unwrap();
        let net: Vec<_> = net.iter().map(|[x, y]| Point3::new(*x, *y, 0.0)).collect();
        let weights = vec![1.0; net.len()];
        let net = geom::NurbsCurve3::new(knots, net, weights).unwrap();
        Curve3::Nurbs(std::sync::Arc::new(net))
    }

    /// The line from `at` along `d`, by its length.
    fn along(at: Point3<f64>, d: Vec3<f64>) -> Curve3<f64> {
        Curve3::line(at, geom::stated_direction(d / d.norm()))
    }

    /// `carrier` over exact places.
    fn certified(carrier: &Curve3<f64>) -> Curve3<Interval> {
        carrier.fixture_at(geom_core::lift::Certified)
    }

    /// `farthest_from_edge` on the edge over the exact span `(a, b)`.
    fn off_edge(
        edge: &Curve3<Interval>,
        (a, b): (f64, f64),
        (c, t): (&Curve3<Interval>, (f64, f64)),
        level: f64,
    ) -> Option<f64> {
        let exact = |x: f64| Interval::from_bounds(x, x);
        let stretch = Stretch::of(c, t).unwrap();
        super::farthest_from_edge(edge, (exact(a), exact(b)), &stretch, level)
    }

    /// **A head beside a spline edge runs out to where it leaves it, on
    /// whichever branch and in whatever parameter**: a straight head along
    /// an edge's tangent, cut as [`super::within_band_from`] cuts one and
    /// read against that edge alone, reaches at least `0.9` of its leave
    /// and no farther.
    /// - A closed cubic with a corner at its seam, of `0.1`, `0.5` and `1.5`
    ///   radians: from the corner, at the vertex's reach, along the branch
    ///   that starts there and along the one that ends there.
    /// - A periodic loop over its base turn, over the next, over one from
    ///   `0.6`, and run back over the turn before zero: from a point of it,
    ///   at five places each.
    ///
    /// The leave is where the head's distance to its own branch passes the
    /// level, the distance found by a ternary search of the branch.
    ///
    /// Red where the first foot within the span, or within the level, is
    /// taken and not the nearest (the corner's end branches); and where a
    /// seed is read in the loop's stored parameter (the turns past the base
    /// and the loop run back).
    #[test]
    fn a_head_beside_a_spline_edge_reaches_its_leave_on_every_branch_and_turn() {
        let level = strata_level();
        let mut heads = Vec::new();
        for corner in [0.1_f64, 0.5, 1.5] {
            let (sin, cos) = (corner / 2.0).sin_cos();
            let net = [
                [0.0, 0.0],
                [cos, sin],
                [2.0 * cos, 0.0],
                [cos, -sin],
                [0.0, 0.0],
            ];
            let knots = [0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0];
            let edge = plane_spline(&net, &knots, 3);
            for (branch, up, own) in [("start", 1.0, (0.0, 0.1)), ("end", -1.0, (0.9, 1.0))] {
                let head = along(Point3::origin(), Vec3::new(cos, up * sin, 0.0));
                let what = format!("a corner of {corner}, its {branch} branch");
                heads.push((what, edge.clone(), (0.0, 1.0), own, head, 0.95 * level));
            }
        }
        let ring: Vec<_> = (0..23)
            .map(|k| core::f64::consts::TAU * f64::from(k) / 23.0)
            .map(|x| Point3::new(2.0 * x.cos(), x.sin(), 0.3 * (2.0 * x).sin()))
            .collect();
        let ring = geom::PeriodicNurbs3::interpolate(&ring).unwrap();
        for (turn, ring, (a, b)) in [
            ("its base turn", ring.clone(), (0.0, 1.0)),
            ("the next", ring.clone(), (1.0, 2.0)),
            ("a turn from 0.6", ring.clone(), (0.6, 1.6)),
            ("the loop run back", ring.reversed(), (-1.0, 0.0)),
        ] {
            let edge = Curve3::Periodic(std::sync::Arc::new(ring));
            for f in [0.1, 0.3, 0.5, 0.7, 0.9] {
                let t = a + f;
                let head = along(edge.eval(t), edge.deriv(t));
                let what = format!("{turn}, at {t}");
                heads.push((what, edge.clone(), (a, b), (t - 0.05, t + 0.05), head, 0.0));
            }
        }
        for (what, edge, span, own, head, from) in heads {
            let gap = |x: f64| {
                let p = head.eval(x);
                let to = |t: f64| (edge.eval(t) - p).norm();
                let (mut lo, mut hi) = own;
                for _ in 0..100 {
                    let third = (hi - lo) / 3.0;
                    if to(lo + third) < to(hi - third) {
                        hi -= third;
                    } else {
                        lo += third;
                    }
                }
                to(lo)
            };
            let (mut on, mut off) = (from, 0.03);
            assert!(
                gap(on) <= level && gap(off) > level,
                "{what}: leaves between"
            );
            for _ in 0..60 {
                let mid = 0.5 * (on + off);
                if gap(mid) <= level {
                    on = mid;
                } else {
                    off = mid;
                }
            }
            let (edge, head) = (certified(&edge), certified(&head));
            let (mut pieces, mut reached) = (vec![(from, 0.5)], from);
            while let Some((t0, t1)) = pieces.pop() {
                if off_edge(&edge, span, (&head, (t0, t1)), level).is_some_and(|d| d <= level) {
                    reached = t1;
                    continue;
                }
                let tm = geom::mid_param(t0, t1);
                if !(t0 < tm && tm < t1) {
                    break;
                }
                pieces.extend([(tm, t1), (t0, tm)]);
            }
            assert!(
                (0.9 * on..=1.001 * on).contains(&reached),
                "{what}: the head reaches {reached:e}, its leave {on:e}"
            );
        }
    }

    /// **The bound is no less than the farthest point, and not twice
    /// it**, on the pieces that hold each of its terms, at a level `L`:
    /// - a degree-one spline over the `x` axis, up to `1.5 L`, a short flat
    ///   about its middle, and down: its height, which half the turn's
    ///   supremum reads exactly and no smaller part reads;
    /// - a segment `0.45 L` over a line known to `±0.4 L` alone: the
    ///   farthest line's distance, `0.85 L`;
    /// - a creased spline and itself `0.1 L` off, the crease past the
    ///   middle: no more than `0.1 L` and half the crease's turn over the
    ///   length. Each turn is one-sided, so the two added and not
    ///   subtracted would read all of it: a looser bound, though as sound a
    ///   one, the two enclosures being of one width;
    /// - a segment square to a straight spline, both its feet one place:
    ///   its far end's distance.
    #[test]
    fn each_term_of_a_pieces_bound_against_an_edge_is_held() {
        let level = strata_level();
        let (axis, x) = (Point3::origin(), Vec3::unit_x());
        let line = certified(&along(axis, x));
        let near = |read: Option<f64>, truth: f64, most: f64, what: &str| {
            let d = read.unwrap_or_else(|| panic!("{what}: not read"));
            assert!(
                (truth * (1.0 - 1e-6)..=most * (1.0 + 1e-6)).contains(&d),
                "{what}: read {d:e}, truly {truth:e}, at most {most:e}"
            );
        };

        let (top, half) = (1.5 * level, 1e-3);
        let (up, down) = (0.5 - half, 0.5 + half);
        let net = [[0.0, 0.0], [up, top], [down, top], [1.0, 0.0]];
        let trapezoid = certified(&plane_spline(&net, &[0.0, 0.0, up, down, 1.0, 1.0], 1));
        let read = off_edge(&line, (-1.0, 2.0), (&trapezoid, (0.0, 1.0)), level);
        near(read, top, 1.01 * top, "a trapezoid over a line");

        let exact = |x: f64| Interval::from_bounds(x, x);
        let wide = Interval::from_bounds(-0.4 * level, 0.4 * level);
        let wide = Curve3::line(
            Point3::new(exact(0.0), wide, exact(0.0)),
            geom_core::UnitVec3::exact_x(),
        );
        let over = certified(&along(Point3::new(0.0, 0.45 * level, 0.0), x));
        let read = off_edge(&wide, (0.0, 1.0), (&over, (0.2, 0.8)), level);
        near(read, 0.85 * level, 0.85 * level, "an edge known to a box");

        let creased = |y: f64| {
            let net = [[0.0, y], [0.6, y + 0.24 * level], [1.0, y]];
            certified(&plane_spline(&net, &[0.0, 0.0, 0.6, 1.0, 1.0], 1))
        };
        let read = off_edge(
            &creased(0.0),
            (0.0, 1.0),
            (&creased(0.1 * level), (0.1, 0.9)),
            level,
        );
        near(read, 0.1 * level, 0.51 * level, "a creased pair");

        let straight = plane_spline(
            &[[0.0, 0.0], [0.5, 0.0], [1.0, 0.0]],
            &[0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            2,
        );
        let square = certified(&along(Point3::new(0.5, 0.0, 0.0), Vec3::unit_y()));
        let read = off_edge(
            &certified(&straight),
            (0.0, 1.0),
            (&square, (0.1 * level, 0.5 * level)),
            level,
        );
        near(
            read,
            0.5 * level,
            0.5 * level,
            "a segment square to a spline",
        );
    }

    /// **A piece is within the head's level of a face where one stratum of
    /// its closure decides it** (`super::piece_within`, through the
    /// engine's region door), at the head's level `L`.
    ///
    /// On the unit cube's top face `z = 1`:
    /// - **a vertex**: a segment `1.8 L` long passing the corner `(1, 1)`
    ///   `0.2 L` out along its diagonal, in the top's plane: within, its
    ///   ends `0.92 L` from the corner (its middle's distance plus its
    ///   reach is `1.1 L`, and its feet lie in no edge's span nor inside
    ///   the face);
    /// - **an edge**: a segment `0.5 L` outside the edge `y = 0`, over
    ///   `x ∈ [0.2, 0.8]`: within; over `[1.2, 1.5]`, past its end, and
    ///   over `[0.8, 1.2]`, across it: not; an arc of radius 1 in the
    ///   top's plane touching that edge from outside, `√L / 2` either
    ///   side of `x = 0.5` (an eighth of `L` off it at its ends): within;
    ///   of `x = 1 − √L / 4`, across the edge's end: not;
    /// - **the surface**: a segment `0.5 L` over the face, `0.6` long:
    ///   within, its feet decided inside the trim; one from its middle
    ///   across the edge to `y = −0.5` (its feet undecided), and one over
    ///   `x ∈ [1.2, 1.5]` (its feet outside): not.
    ///
    /// On a drum's wall, the cylinder of radius ½ over `z ∈ [0, 1]`,
    /// **the surface** again, the piece placed by itself: a ruling
    /// `0.5 L` out over `z ∈ [0.2, 0.8]`, and one from `0.2` to `100 L`
    /// short of the rim: within; one across the rim, and one past it:
    /// not.
    ///
    /// Red where a vertex is read about the piece's middle alone (the
    /// corner row), where an edge's span is not read (the rows past it
    /// read the line's distance) or a curved piece's feet are read at its
    /// middle's (the arc across the end), where the surface stratum is
    /// read without the placement (the row across the edge reads its
    /// height), or where the wall's rulings are placed at no reach (the
    /// first two are undecided) or at half their length (the second is).
    #[test]
    fn a_piece_is_within_the_level_of_a_face_where_one_stratum_decides_it() {
        let level = strata_level();
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let within = |(body, face): &(crate::Body<f64>, crate::FaceKey),
                      (c, t): &(Curve3<Interval>, (f64, f64))| {
            on_body(body, *face, None, band, |w, boundary, regions| {
                let mut feet = super::Feet::on(c, (w.surface, w.singular), level);
                super::piece_within(
                    &mut feet,
                    super::Way::along(*t, false),
                    w,
                    boundary,
                    regions,
                )
            })
        };
        let cube = cube_top(tol);
        let drum = crate::test_support_fixtures::seamless_drum::<f64>(0.5, 1.0, tol);
        let wall = drum
            .faces()
            .map(|(k, _)| k)
            .find(|&k| {
                matches!(
                    drum.face(k).unwrap().surface().unwrap(),
                    Surface::Cylinder { .. }
                )
            })
            .expect("the drum's wall");
        let drum = (drum, wall);
        let h = 0.5 * level;
        let (d, a) = (0.2 * level / 2f64.sqrt(), 0.9 * level / 2f64.sqrt());
        let half = 0.5 * level.sqrt();
        let touching = |at: f64| {
            (
                circle([at, -1.0, 1.0], Vec3::unit_z(), Vec3::unit_y(), 1.0),
                (-half, half),
            )
        };
        let over = |x0: f64, x1: f64, y1: f64| piece([x0, 0.5, 1.0 + h], [x1, y1, 1.0 + h]);
        let beside = |x0: f64, x1: f64| piece([x0, -h, 1.0], [x1, -h, 1.0]);
        let ruling = |z0: f64, z1: f64| piece([0.5 + h, 0.0, z0], [0.5 + h, 0.0, z1]);
        let corner = piece(
            [1.0 + d - a, 1.0 + d + a, 1.0],
            [1.0 + d + a, 1.0 + d - a, 1.0],
        );
        let rows = [
            ("a vertex", &cube, corner, true),
            ("an edge, in its span", &cube, beside(0.2, 0.8), true),
            ("an edge, past its end", &cube, beside(1.2, 1.5), false),
            ("an edge, across its end", &cube, beside(0.8, 1.2), false),
            ("an edge touched in its span", &cube, touching(0.5), true),
            (
                "an edge touched across its end",
                &cube,
                touching(1.0 - 0.5 * half),
                false,
            ),
            ("a plane, inside", &cube, over(0.2, 0.8, 0.5), true),
            (
                "a plane, across the edge",
                &cube,
                over(0.5, 0.5, -0.5),
                false,
            ),
            ("a plane, outside", &cube, over(1.2, 1.5, 0.5), false),
            ("a wall, inside", &drum, ruling(0.2, 0.8), true),
            (
                "a wall, to its rim",
                &drum,
                ruling(0.2, 1.0 - 100.0 * level),
                true,
            ),
            ("a wall, across its rim", &drum, ruling(0.8, 1.2), false),
            ("a wall, past its rim", &drum, ruling(1.2, 1.5), false),
        ];
        for (what, on, piece, want) in rows {
            assert_eq!(within(on, &piece), want, "{what}");
        }
    }
}
