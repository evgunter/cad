//! **Two faces of a moved body meet only where they are joined**: the one
//! reading of an operation that moves walls and keeps the topology, asked of
//! the body it made.
//!
//! Such an operation solves each corner and each edge alone. That its edges
//! are apart on every face ([`crate::edges_apart`]) says nothing of the
//! faces behind them: a wall that moves out past the place where two bores
//! cross has two rims that stand apart, and bores that cross behind them.
//! Tier 3 does not read that either.
//!
//! Every changed face is read against every other of its solid. Two solids of
//! one body are not read against each other: each is moved by itself
//! (`docs/DESIGN.md` `[operations.operators]`), and the pieces of an assembly
//! may overlap before the operation does. **A flat pair** is cut by
//! the line that its planes share ([`crate::shell::walls_cross`]), which is
//! right for faces no two of whose edges cross. **A pair with a curved face**
//! is clear where the walls swept nothing near what the two have in common
//! ([`stood_apart`]), or where their loci are proved apart
//! ([`crate::census::faces_apart`]), and is otherwise asked of the clearance
//! engine.
//!
//! **A draft is made where every pair is shown apart, and an offset is refused
//! where a pair is shown to cross** ([`Wanted`]). The engine does not yet
//! certify every pair of a right body, a face and the spline beside it above
//! all, and offsets serve such bodies. So an offset can still make a body that
//! crosses itself where nothing shows it. Two holes cross in what a wall moved
//! over where the rim of one passed the other's on the way, so a pair that is
//! not read refuses there ([`passed_on_the_way`]), and is otherwise passed by
//! (`work/newverbs/an-offset-passes-by-the-faces-it-cannot-show-apart.md`).

use std::collections::{BTreeMap, BTreeSet};

use geom::Surface;
use geom_core::Real;
use geom_core::k_stats::decide;
use geom_core::{Band, Decide, Indeterminate, Margin, Point3, Sign, Tol, Vec3};

use crate::body::Body;
use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, EngineRefusal, embedded};
use crate::entity::{EdgeKey, EntityId, FaceKey};
use crate::live::proven;
use crate::moved_cells::MovedCells;

/// The cell pairs the clearance engine may read for one pair of faces: a
/// recorded run dial, and exhausting it refuses.
// work-bound: cap — refuses with the engine's `CellBudget::Pairs`
const PAIR_MAX_CELL_PAIRS: usize = 65_536;

/// The cell pairs, and the halvings of a cell, that the engine may spend to
/// find one crossing: a recorded run dial. A crossing of two walls is found
/// early, where a proof that they are apart goes on to their joints.
// work-bound: cap — the pair is passed by, as one that is not shown to cross
const CROSSING_MAX_CELL_PAIRS: usize = 512;
/// [`CROSSING_MAX_CELL_PAIRS`]'s depth.
// work-bound: cap — the pair is passed by, as one that is not shown to cross
const CROSSING_MAX_CELL_DEPTH: u32 = 8;

geom_core::decisions! {
    /// What an operation that moved walls reads of what they swept.
    pub enum MovedRead {
        /// What two faces have in common is on one side of a wall's plane.
        Swept,
        /// Two flat faces overlap, away from what joins them.
        Overlap,
        /// A face reaches past the plane of a flat one that it meets.
        Past,
        /// Two rims stand apart on the way from where they were to where they
        /// are.
        OnTheWay,
        /// A face at a rim's corner crosses the rim there.
        EndsAcross,
        /// Of two runs of edges, one as it was and one as it is, which comes to
        /// the end of an edge first.
        EndsFirst,
        /// Two rims change more over a cell's time than they are long in it.
        HalvesTheTime,
    }
}

/// The two planes that a flat wall was on and is on, each by a point and a
/// normal: what is on one side of both, the wall did not pass over.
pub(crate) struct Swept<T: Real> {
    pub(crate) was: (Point3<T>, Vec3<T>),
    pub(crate) now: (Point3<T>, Vec3<T>),
}

/// What an operation moved, as the reading asks it.
pub(crate) struct Moved<'a, T: Real> {
    /// Every face whose surface or boundary changed.
    pub(crate) changed: &'a [FaceKey],
    /// Whether a face took a new surface.
    pub(crate) is_moved: &'a dyn Fn(FaceKey) -> bool,
    /// What the walls at a face that holds swept, or `None` where one of
    /// them is not flat.
    pub(crate) swept: &'a dyn Fn(FaceKey) -> Option<Vec<Swept<T>>>,
    /// Whether a rim of one of two faces passed the other's
    /// ([`passed_on_the_way`]). Asked where the operation passes a pair by.
    pub(crate) passed: &'a dyn Fn([FaceKey; 2]) -> bool,
    /// What the operation is made on.
    pub(crate) wanted: Wanted,
}

/// What an operation is made on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Wanted {
    /// Every pair is shown to meet only where it is joined.
    ShownApart,
    /// No pair is shown to cross: a touch, and a pair that is not decided,
    /// are passed by, unless a rim of one passed the other's on the way.
    NotShownToCross,
}

/// Two faces that are not shown to meet only where they are joined.
#[derive(Debug)]
pub struct FacesMeet {
    /// The two, one that moved first.
    pub faces: [FaceKey; 2],
    /// What the reading came to.
    pub how: HowFacesMeet,
}

/// What a pair of faces that refuses reads as ([`FacesMeet`]).
#[derive(Debug)]
pub enum HowFacesMeet {
    /// They meet away from everything that joins them.
    Meet,
    /// A decision of the reading fell in the band.
    Undecided(Indeterminate),
    /// The clearance engine did not answer.
    Uncertified(EngineRefusal),
    /// The body does not pass tier 3, whose facts the engine reads.
    NotFinished(crate::NotFinished),
    /// The pair is not read, and a rim of one passed the other's on the way.
    PassedUnread,
}

/// **No changed face meets another away from where they are joined**
/// (module docs).
///
/// # Errors
///
/// The first pair that is not as [`Moved::wanted`] asks, the moved faces
/// first.
// bounds: at-rest — 2026-12-23, the certified at-rest validator: asks the clearance verdict door of
// the staged clone; the bound is the door's own and reads no bracket
pub(crate) fn faces_moved_apart<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(
    staged: &Body<T>,
    moved: &Moved<'_, T>,
    band: Band,
    tol: Tol,
) -> Result<(), FacesMeet> {
    let changed: BTreeSet<FaceKey> = moved.changed.iter().copied().collect();
    let asked = |a: FaceKey, b: FaceKey| {
        (changed.contains(&a) || changed.contains(&b))
            && staged.solid_of_face(a) == staged.solid_of_face(b)
    };
    let refused = |a: FaceKey, b: FaceKey, how| Err(FacesMeet { faces: [a, b], how });
    let crossing = moved.wanted == Wanted::NotShownToCross;
    let partition = crate::offset_together::Scope::whole(staged);
    let mut flats = crate::shell::moved_walls(staged, &partition);
    // Moved walls first, so a refusal names one wherever one interferes.
    flats.sort_by_key(|f| !(moved.is_moved)(f.face));
    for (i, a) in flats.iter().enumerate() {
        for b in &flats[i + 1..] {
            if !asked(a.face, b.face) || crate::shell::boxes_apart(a, b, band) {
                continue;
            }
            match crate::shell::walls_cross(a, b, band) {
                Ok(None) => {}
                // The overlap is not negative, or it would clear. In the
                // band it is a touch.
                Ok(Some(overlap)) if crossing && !overlaps(overlap, band) => {}
                Ok(Some(_)) => return refused(a.face, b.face, HowFacesMeet::Meet),
                Err(_) if crossing => {}
                Err(source) => return refused(a.face, b.face, HowFacesMeet::Undecided(source)),
            }
        }
    }
    let pad = crate::boxes::sweep_pad(band);
    let mut geometric = None;
    let mut faces: Vec<FaceKey> = staged.face_views().map(|f| f.key()).collect();
    faces.sort_by_key(|&f| !(moved.is_moved)(f));
    // Most pairs of a part with many holes are nowhere near each other, and each
    // reading of a pair covers both its faces again.
    let boxes: Vec<bvh::Aabb> = (faces.iter())
        .map(|&f| crate::boxes::face_box(staged, f, pad, band))
        .collect();
    for (i, &face) in faces.iter().enumerate() {
        for (j, &beside) in faces.iter().enumerate().skip(i + 1) {
            if !asked(face, beside)
                || (is_flat(staged, face) && is_flat(staged, beside))
                || !boxes[i].overlaps(&boxes[j])
            {
                continue;
            }
            // Asked first: it reads one face, where the others read both, and a
            // wall with many holes is long to read beside each.
            if crossing && one_touches(staged, [face, beside], band) {
                continue;
            }
            // One that is passed by where it is not read, and else refused.
            let passed_by = crossing && !(moved.passed)([face, beside]);
            // The engine's cells on a spline cost seconds and show no crossing
            // within the budget.
            let spline = [face, beside].iter().any(|&f| is_spline(staged, f));
            if passed_by && spline {
                continue;
            }
            // Either shows the pair clear. What the walls swept is one conic's
            // reading, and the loci are read over every loop of both faces, so
            // a plate would be read whole for each of its holes.
            if stood_apart(staged, moved, [face, beside], band)
                || crate::census::faces_apart((staged, face), (staged, beside), &[], pad, band)
            {
                continue;
            }
            if crossing && !passed_by && spline {
                return refused(face, beside, HowFacesMeet::PassedUnread);
            }
            // The engine reads the finish's facts of the whole body.
            let facts = match geometric.get_or_insert_with(|| crate::geometric(staged, tol)) {
                Ok(facts) => facts,
                Err(_) if passed_by => continue,
                Err(_) if crossing => return refused(face, beside, HowFacesMeet::PassedUnread),
                Err(findings) => {
                    let findings = crate::NotFinished::new(core::mem::take(findings));
                    return refused(face, beside, HowFacesMeet::NotFinished(findings));
                }
            };
            let budgets = if passed_by {
                Budgets {
                    max_cell_depth: CROSSING_MAX_CELL_DEPTH,
                    max_cell_pairs: CROSSING_MAX_CELL_PAIRS,
                }
            } else {
                Budgets {
                    max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                    max_cell_pairs: PAIR_MAX_CELL_PAIRS,
                }
            };
            match embedded(facts, vec![face, beside], band, budgets).verdict {
                Embedding::Embedded => {}
                Embedding::Crosses(_) => return refused(face, beside, HowFacesMeet::Meet),
                Embedding::Refused(_) if passed_by => {}
                Embedding::Refused(_) if crossing => {
                    return refused(face, beside, HowFacesMeet::PassedUnread);
                }
                Embedding::Refused(refusal) => {
                    return refused(face, beside, HowFacesMeet::Uncertified(refusal));
                }
            }
        }
    }
    Ok(())
}

/// **Whether one of two faces that meet only touches the other**: one is flat,
/// and the other is shown to reach past its plane on one side at most, so it
/// passes through no point of it. The reach bounds the whole face, its
/// carrier's crests with its edges, and not its corners alone
/// ([`crate::cover::face_support_along`]): a face can bulge over a plane that
/// all its corners are under. The engine tells a touch and a crossing alike,
/// by two points that coincide, so it is not asked of a touch. `false` where a side is not shown.
fn one_touches<T: geom_brep::ScalarLanes>(body: &Body<T>, pair: [FaceKey; 2], band: Band) -> bool {
    let [a, b] = pair;
    [(a, b), (b, a)].into_iter().any(|(flat, other)| {
        let Some(plane) = crate::face_normal::face_plane(body, flat) else {
            return false;
        };
        let (at, up) = (plane.origin, plane.normal);
        [up, -up].into_iter().any(|n| {
            // cover-reader: refuses — how far the whole face reaches past the plane, from above: a bigger cover reaches past it, and the pair refuses
            crate::cover::face_support_along(body, other, at, n, band)
                .is_some_and(|past| stays_within(past, band))
        })
    })
}

/// Whether two flat faces' overlap is shown to be one.
fn overlaps(overlap: impl Decide, band: Band) -> bool {
    let shown = |read: &Result<Sign, _>| matches!(read, Ok(Sign::Positive));
    let read = geom_core::k_stats::step(
        "an overlap that is not shown is passed by",
        || decide(MovedRead::Overlap, Margin::of(overlap), band),
        |read| !shown(read),
    );
    shown(&read)
}

/// Whether a reach past a plane is shown to be none.
fn stays_within(past: impl Decide, band: Band) -> bool {
    let shown = |read: &Result<Sign, _>| matches!(read, Ok(Sign::Zero | Sign::Negative));
    let read = geom_core::k_stats::step(
        "the pair is refused on the engine's witness where the reach is not shown to be none",
        || decide(MovedRead::Past, Margin::of(past), band),
        |read| !shown(read),
    );
    shown(&read)
}

fn is_spline<T: Real>(body: &Body<T>, face: FaceKey) -> bool {
    matches!(
        body.proven_face(face).expect_described(),
        Surface::Nurbs(_) | Surface::Approx(_)
    )
}

fn is_flat<T: Real>(body: &Body<T>, face: FaceKey) -> bool {
    body.proven_face(face).expect_described().kind() == geom::SurfaceKind::Plane
}

/// **Whether two faces that both hold meet only as they met**, by what the
/// walls beside them swept. A face that holds gains only points that a wall
/// turned over, which are off the wall's two planes on different sides. So
/// where all that the two can have in common is on one side of both planes
/// of every wall beside either, neither gained a point of the other, and the
/// operand is a body, so they met in no other point before. That is read of
/// the covers of what holds all they have in common:
///
/// - one of them, where it is flat, by the edges of its outer loop;
/// - the one closed conic that a plane meets a cylinder, a cone or a ball
///   in, where an edge between the two lies on it.
///
/// Two that hold are asked at all because one of them can grow into the
/// other with no wall on either
/// (`draft_rims_that_slide::a_side_that_grows_into_a_rod_refuses`,
/// `crates/sweep/tests/`).
///
/// `false` where that is not shown, and the engine is asked.
fn stood_apart<T: geom_brep::ScalarLanes>(
    staged: &Body<T>,
    moved: &Moved<'_, T>,
    pair: [FaceKey; 2],
    band: Band,
) -> bool {
    use geom::SurfaceKind as K;
    if pair.iter().any(|&f| (moved.is_moved)(f)) {
        return false;
    }
    let round = |f: FaceKey| {
        matches!(
            staged.proven_face(f).expect_described().kind(),
            K::Cylinder | K::Cone | K::Sphere
        )
    };
    let flat = pair.map(|f| is_flat(staged, f));
    let conic = (flat[0] && round(pair[1]) || flat[1] && round(pair[0]))
        .then(|| {
            staged.edge_views().find_map(|edge| {
                let sides = crate::edge_faces(staged, edge.key());
                let carrier = edge.certified()?.carrier();
                let conic = matches!(
                    carrier.kind(),
                    geom::CurveKind::Circle | geom::CurveKind::Ellipse
                ) && pair.iter().all(|f| sides.contains(f));
                let turn = carrier.period().filter(|_| conic)?.length();
                // The whole conic: a bigger cover asks the engine.
                let whole = carrier.cover_over(geom::cover::ParamWindow::new(T::zero(), turn));
                whole.ok().map(|cover| vec![cover])
            })
        })
        .flatten();
    let outlines = (pair.into_iter().zip(flat))
        .filter(|(_, flat)| *flat)
        .filter_map(|(face, _)| {
            let outer = staged.proven_face(face).outer().0;
            let halves = staged.loop_halves(outer);
            halves
                .unwrap_or_else(|| unreachable!("{outer:?} bounds a face, so it walks"))
                .into_iter()
                .map(|half_edge| {
                    let edge = proven(&staged.half_edges, half_edge, EntityId::HalfEdge).edge;
                    // cover-reader: refuses — the outline, shown clear of the walls' planes: a bigger cover asks the engine
                    crate::cover::edge_cover(staged, edge).ok()
                })
                .collect::<Option<Vec<_>>>()
        });
    let [Some(one), Some(other)] = pair.map(|f| (moved.swept)(f)) else {
        return false;
    };
    let walls: Vec<Swept<T>> = one.into_iter().chain(other).collect();
    outlines.chain(conic).any(|held| {
        walls
            .iter()
            .all(|wall| clear_of_the_swept(&held, wall, band))
    })
}

/// Whether all of `held` is shown on one side of both planes of `wall`, the
/// plane that it had and the one that it has.
fn clear_of_the_swept<T: Decide>(
    held: &[geom::cover::Cover<T>],
    wall: &Swept<T>,
    band: Band,
) -> bool {
    let within = |at: Point3<T>, n: Vec3<T>| {
        held.iter().all(|cover| {
            geom_core::k_stats::one_sided(
                MovedRead::Swept,
                Margin::of(-cover.support_from(at, n)),
                band,
                "a proof: not shown, the engine is asked of the pair whole, and a pair that is \
                 clear it does not find crossing",
            )
            .prunes(geom_core::SizedPass::Positive)
            .is_some()
        })
    };
    let ((from, was), (to, now)) = (wall.was, wall.now);
    (within(from, was) && within(to, now)) || (within(from, -was) && within(to, -now))
}

/// The cells that [`rims_meet`] may read for one pair of rims: a recorded run
/// dial.
// work-bound: cap — the rims are not shown apart on the way, and the pair refuses where it is not read
const RIM_MAX_CELLS: usize = 20_000;
/// The halvings of a cell of [`rims_meet`].
// work-bound: cap — the rims are not shown apart on the way, and the pair refuses where it is not read
const RIM_MAX_DEPTH: u32 = 12;
/// The depth at which [`rims_meet`] starts, so four parts of a rim and of the
/// way: the middle of a whole turn says nothing of how far it bends.
const RIM_FIRST_DEPTH: u32 = 2;
/// The steps that put a point on the way onto its face and its wall. Each
/// squares what the last left, and what is left is charged.
// work-bound: construction — what the last step leaves is charged to the cell
const ON_THE_WAY_STEPS: usize = 4;

/// A stretch of a face's rim on a wall that moved, where it was and where it
/// is.
struct Rim<'a, T: Real> {
    was: RimEnd<'a, T>,
    now: RimEnd<'a, T>,
    /// The shares of its run that it is from and to: a rim can be parted
    /// where a cut of a round face ended on it, and is followed as one.
    of_run: [T; 2],
    /// The corners that its run starts and ends at.
    corners: [Option<Corner<'a, T>>; 2],
}

/// A corner of a run of rims: a place on its last rim there, and the next face on
/// the wall, which crosses the rim. The corner is on all three.
#[derive(Clone, Copy)]
struct Corner<'a, T: Real> {
    /// The rim as it was and as it is, and the share of it that the corner is at.
    rim: [RimEnd<'a, T>; 2],
    s: T,
    was: &'a Surface<T>,
    now: &'a Surface<T>,
    /// Its old place and its new one in the next face's chart, where that is a
    /// spline.
    at: Option<[Vec3<T>; 2]>,
}

/// One of a rim's two places: its curve, the span that is read of it, and the
/// face and the wall it is between.
#[derive(Clone, Copy)]
struct RimEnd<'a, T: Real> {
    curve: &'a geom::Curve3<T>,
    span: (T, T),
    face: Side<'a, T>,
    wall: Side<'a, T>,
}

/// A surface beside a rim, and the rim's stored image in its chart.
#[derive(Clone, Copy)]
struct Side<'a, T: Real> {
    surface: &'a Surface<T>,
    image: Option<&'a geom_brep::Pcurve<T>>,
}

impl<T: Decide> Side<'_, T> {
    fn is_spline(&self) -> bool {
        matches!(self.surface, Surface::Nurbs(_) | Surface::Approx(_))
    }

    /// Square to the surface at `p`, which the rim has at its parameter `at`.
    /// Not a number where the surface is a spline with no image of the rim.
    fn square(&self, p: Point3<T>, at: T) -> Vec3<T> {
        match self.image {
            _ if !self.is_spline() => geom_brep::implicit_gradient(self.surface, p).normalize(),
            Some(image) => {
                let uv = image.eval(at);
                self.surface.normal(uv.x, uv.y)
            }
            None => Vec3::zero() / T::zero(),
        }
    }
}

impl<T: Decide> RimEnd<'_, T> {
    fn at(&self, s: T) -> Point3<T> {
        self.curve.eval(self.along(s))
    }

    fn along(&self, s: T) -> T {
        self.span.0 + (self.span.1 - self.span.0) * s
    }

    /// Square to the wall, a share `s` along.
    fn up(&self, s: T) -> Vec3<T> {
        self.wall.square(self.at(s), self.along(s))
    }
}

/// A part of a rim over a part of the way: its corners, by the time and then
/// along the rim, and how far it may stand off what is straight between them.
#[derive(Clone, Copy)]
struct Stretch<T: Real> {
    corners: [[Point3<T>; 2]; 2],
    off: T,
    /// The time's share of `off`.
    bent_on_the_way: T,
}

/// What a point on the way is on, as it is then.
enum Then<'a, T: Real> {
    /// A surface at the level `to` of its residual
    /// ([`geom_brep::implicit_residual`]). One that moves goes through them, an
    /// offset's parallels. One that holds is its own level 0.
    Level { surface: &'a Surface<T>, to: T },
    /// The plane through a point, square to a direction.
    Flat { through: Point3<T>, up: Vec3<T> },
}

impl<'a, T: Decide> Then<'a, T> {
    /// `surface` a share `t` of the way to where `now` is on it.
    fn level(surface: &'a Surface<T>, now: Point3<T>, t: T) -> Self {
        let to = geom_brep::implicit_residual(surface, now) * t;
        Self::Level { surface, to }
    }

    /// How far off it `p` is, and which way is off.
    fn off(&self, p: Point3<T>) -> (T, Vec3<T>) {
        match *self {
            Self::Level { surface, to } => (
                geom_brep::implicit_residual(surface, p) - to,
                geom_brep::implicit_gradient(surface, p),
            ),
            Self::Flat { through, up } => ((p - through).dot(up), up),
        }
    }
}

/// How a place on a rim is named, and a step between two: by the chart of a face
/// that keeps an image of its rims, its last coordinate 0, and else in space.
type Place<T> = Vec3<T>;

/// The wall of a rim a share `t` of the way, about a share `s` along it, and what
/// that is off by.
///
/// A spline has no residual. It is read as flat between the two places, and
/// charged twice what an arc that turns as it does stands off there.
fn wall_at<'a, T: Decide>([was, now]: [&RimEnd<'a, T>; 2], s: T, t: T) -> (Then<'a, T>, T) {
    let (from, to) = (was.at(s), now.at(s));
    if !was.wall.is_spline() {
        return (Then::level(was.wall.surface, to, t), T::zero());
    }
    let turn = [was.up(s), now.up(s)];
    let up = (turn[0] + turn[1]).normalize();
    let through = from + (to - from) * t;
    let turned = (turn[1] - turn[0]).norm() * (to - from).norm() * t * (T::one() - t);
    (Then::Flat { through, up }, turned)
}

/// Whether the rim is named in its face's chart ([`Place`]).
fn is_charted<T: Decide>([was, now]: [&RimEnd<'_, T>; 2]) -> bool {
    was.face.is_spline() || (was.face.image.is_some() && now.face.image.is_some())
}

/// Where a rim is sought a share `t` of the way: the mean of its two places. In
/// a chart it goes round a round face. Not a number on a spline with no image.
fn sought<T: Decide>([was, now]: [&RimEnd<'_, T>; 2], s: T, t: T) -> Place<T> {
    if !is_charted([was, now]) {
        let (from, to) = (was.at(s), now.at(s));
        return from + (to - from) * t - Point3::origin();
    }
    let (Some(from), Some(to)) = (was.face.image, now.face.image) else {
        return Vec3::zero() / T::zero();
    };
    let at = |s: T| [from.eval(was.along(s)), to.eval(now.along(s))];
    let [a, b] = at(s);
    // The two images can be a turn apart. The rim's middle says by how much.
    let [half_a, half_b] = at(T::from_f64(0.5));
    let (u, v) = (was.face.surface.angle_periods()).unwrap_or((None, None));
    let by = |period: Option<geom_core::period::Period<T>>, b: T, a: T| {
        period.map_or(T::zero(), |p| p.near(b, a) - b)
    };
    let b = (
        b.x + by(u, half_b.x, half_a.x),
        b.y + by(v, half_b.y, half_a.y),
    );
    let mean = |a: T, b: T| a + (b - a) * t;
    Vec3::new(mean(a.x, b.0), mean(a.y, b.1), T::zero())
}

impl<T: Decide> Corner<'_, T> {
    /// How far the corner is, a share `t` of the way, from where its rim is
    /// sought.
    fn off(&self, t: T) -> Place<T> {
        let [was, now] = &self.rim;
        let to = now.at(self.s);
        let wall = wall_at([was, now], self.s, t).0;
        let face = Then::level(was.face.surface, to, t);
        let past = Then::level(self.was, to, t);
        let from = sought([was, now], self.s, t);
        let on = [was.face.surface, now.face.surface];
        // Where the next face is a spline, the corner is found in its chart.
        let there = self.at.map(|[was, now]| {
            let on = [self.was, self.now];
            let at = corner_in_chart(on, was + (now - was) * t, t, [&wall, &face]);
            on_chart(on, at, t).0
        });
        match (is_charted([was, now]), there) {
            // Two splines meet in an edge of both charts.
            (true, Some(_)) if was.face.is_spline() => Vec3::zero(),
            (true, Some(through)) => {
                let [u, v] = (on_chart(on, from, t).1).map(|up| Then::Flat { through, up });
                corner_in_chart(on, from, t, [&u, &v]) - from
            }
            (true, None) => corner_in_chart(on, from, t, [&wall, &past]) - from,
            (false, Some(p)) => p - Point3::origin() - from,
            (false, None) => {
                let mut at = from;
                for _ in 0..ON_THE_WAY_STEPS {
                    let p = Point3::origin() + at;
                    let ((f, n), (w, m), (h, g)) = (face.off(p), wall.off(p), past.off(p));
                    let step = m.cross(g) * f + g.cross(n) * w + n.cross(m) * h;
                    at = at - step / n.dot(m.cross(g));
                }
                at - from
            }
        }
    }
}

impl<T: Decide> Rim<'_, T> {
    /// **Where the rim is a share `t` of the way, a share `s` along it**: a
    /// point of the face, as it is then, on the wall as it is then, and how far
    /// it was left from there.
    ///
    /// It is sought from [`sought`], moved as its run's two corners are from
    /// theirs ([`Corner::off`]), so that two rims with one corner have it all the
    /// way.
    fn at(&self, s: T, t: T, corners: [Place<T>; 2]) -> (Point3<T>, T) {
        let rim = [&self.was, &self.now];
        let (wall, turned) = wall_at(rim, s, t);
        let along = self.of_run[0] + (self.of_run[1] - self.of_run[0]) * s;
        let mut at = sought(rim, s, t) + corners[0] * (T::one() - along) + corners[1] * along;
        if is_charted(rim) {
            let on = [self.was.face.surface, self.now.face.surface];
            for _ in 0..ON_THE_WAY_STEPS {
                let (p, [du, dv]) = on_chart(on, at, t);
                let (w, m) = wall.off(p);
                let up = Vec3::new(m.dot(du), m.dot(dv), T::zero());
                at = at - up * (w / up.norm_squared());
            }
            let p = on_chart(on, at, t).0;
            return (p, wall.off(p).0.abs() + turned);
        }
        let face = Then::level(self.was.face.surface, self.now.at(s), t);
        for _ in 0..ON_THE_WAY_STEPS {
            let p = Point3::origin() + at;
            let ((f, n), (w, m)) = (face.off(p), wall.off(p));
            let (nn, nm, mm) = (n.dot(n), n.dot(m), m.dot(m));
            let whole = nn * mm - nm.powi(2);
            at = at - n * ((f * mm - w * nm) / whole) - m * ((w * nn - f * nm) / whole);
        }
        let p = Point3::origin() + at;
        (p, face.off(p).0.abs() + wall.off(p).0.abs() + turned)
    }

    /// The part over `s` and `t`. The middles of its sides and its own say how
    /// far it bends, and it is charged twice that.
    fn stretch(&self, s: (T, T), t: (T, T)) -> Stretch<T> {
        let half = T::from_f64(0.5);
        let over = |(from, to)| [from, geom::mid_param(from, to), to];
        let points = over(t).map(|t| {
            let corners = (self.corners).map(|c| c.map_or(Vec3::zero(), |c| c.off(t)));
            over(s).map(|s| self.at(s, t, corners))
        });
        let bend = |a: (usize, usize), m: (usize, usize), b: (usize, usize)| {
            let [a, m, b] = [a, m, b].map(|(t, s)| points[t][s].0);
            (m - (a + (b - a) * half)).norm()
        };
        let along = [0, 1, 2].map(|t| bend((t, 0), (t, 1), (t, 2)));
        let on = [0, 1, 2].map(|s| bend((0, s), (1, s), (2, s)));
        let most = |of: [T; 3]| of[0].max(of[1]).max(of[2]);
        let left = points
            .iter()
            .flatten()
            .fold(T::zero(), |sum, (_, left)| sum + *left);
        Stretch {
            corners: [0, 2].map(|t| [points[t][0].0, points[t][2].0]),
            off: (most(along) + most(on)) * T::from_f64(2.0) + left,
            bent_on_the_way: most(on) * T::from_f64(2.0),
        }
    }
}

/// The point that `at` names in the charts of a surface before its move and after
/// it, a share `t` of the way from one to the other, and its two partials.
fn on_chart<T: Decide>(
    [was, now]: [&Surface<T>; 2],
    at: Vec3<T>,
    t: T,
) -> (Point3<T>, [Vec3<T>; 2]) {
    let [a, b] = [was, now].map(|on| on.jet(at.x, at.y));
    let mean = |a: Vec3<T>, b: Vec3<T>| a + (b - a) * t;
    (
        a.point + (b.point - a.point) * t,
        [mean(a.du, b.du), mean(a.dv, b.dv)],
    )
}

/// Where on a chart, near `at`, both of `others` are met.
fn corner_in_chart<T: Decide>(
    on: [&Surface<T>; 2],
    mut at: Vec3<T>,
    t: T,
    others: [&Then<'_, T>; 2],
) -> Vec3<T> {
    for _ in 0..ON_THE_WAY_STEPS {
        let (p, [du, dv]) = on_chart(on, at, t);
        let [(w, m), (h, g)] = others.map(|other| other.off(p));
        let (m, g) = ([m.dot(du), m.dot(dv)], [g.dot(du), g.dot(dv)]);
        let whole = m[0] * g[1] - m[1] * g[0];
        let u = (w * g[1] - h * m[1]) / whole;
        let v = (h * m[0] - w * g[0]) / whole;
        at = at - Vec3::new(u, v, T::zero());
    }
    at
}

/// The share that `k` of `1 << depth` parts ends the one before at, and the
/// next.
fn part<T: Real>(k: u32, depth: u32) -> (T, T) {
    let share = |k| T::share(geom_core::Share::of(k, 1_u32 << depth));
    (share(k), share(k + 1))
}

/// A rim and its parts at [`RIM_FIRST_DEPTH`], which every pair that it is in
/// reads.
struct Followed<'a, T: Real> {
    rim: Rim<'a, T>,
    /// By the part of the rim, and then of the way.
    first: Vec<Stretch<T>>,
    /// Square to the wall about the rim's middle.
    up: Vec3<T>,
}

impl<'a, T: Decide> Followed<'a, T> {
    fn new(rim: Rim<'a, T>) -> Self {
        let n = 1 << RIM_FIRST_DEPTH;
        let on = |k| part(k, RIM_FIRST_DEPTH);
        let first = (0..n * n)
            .map(|k| rim.stretch(on(k / n), on(k % n)))
            .collect();
        let up = rim.was.up(T::from_f64(0.5));
        Self { rim, first, up }
    }

    fn stretch(&self, s: u32, t: u32, depth: [u32; 2]) -> Stretch<T> {
        if depth == [RIM_FIRST_DEPTH; 2] {
            self.first[((s << RIM_FIRST_DEPTH) + t) as usize]
        } else {
            self.rim.stretch(part(s, depth[0]), part(t, depth[1]))
        }
    }
}

/// Whether `by` is shown to be positive.
fn holds_apart<T: Decide>(by: T, band: Band) -> bool {
    geom_core::k_stats::one_sided(
        MovedRead::OnTheWay,
        Margin::of(by),
        band,
        "two rims that are not shown apart on the way are read nearer, and at the cap refused \
         where the pair is not read",
    )
    .prunes(geom_core::SizedPass::Positive)
    .is_some()
}

/// Whether the two change more over the time of their cell than they are long,
/// so that it is the time that is halved. Either way the cell's halves are read
/// again, and a tie halves the rims.
fn halves_the_time<T: Decide>(p: &Stretch<T>, q: &Stretch<T>) -> bool {
    let change = |i: usize, j: usize| {
        let at = |t: usize| p.corners[t][i] - q.corners[t][j];
        (at(1) - at(0)).norm()
    };
    let most = (change(0, 0).max(change(0, 1))).max(change(1, 0).max(change(1, 1)));
    let long = |p: &Stretch<T>| (p.corners[0][1] - p.corners[0][0]).norm();
    let by = most + p.bent_on_the_way + q.bent_on_the_way - long(p) - long(q);
    match geom_core::k_stats::steer(MovedRead::HalvesTheTime, Margin::of(by), "F109") {
        geom_core::k_stats::Pick::Positive => true,
        geom_core::k_stats::Pick::Negative | geom_core::k_stats::Pick::Tie => false,
    }
}

/// Whether some direction holds all of `p` on one side of all of `q`.
fn apart<T: Decide>(p: &Stretch<T>, q: &Stretch<T>, up: Vec3<T>, band: Band) -> bool {
    let between: [Vec3<T>; 8] =
        core::array::from_fn(|k| p.corners[k >> 2][k & 1] - q.corners[k >> 2][(k >> 1) & 1]);
    let mean = between.iter().fold(Vec3::zero(), |sum, &d| sum + d);
    let across = [p.corners[0], q.corners[0]].map(|[from, to]| up.cross(to - from));
    [mean, across[0], -across[0], across[1], -across[1]]
        .into_iter()
        .any(|way| {
            let bent = (p.off + q.off) * way.norm();
            between.iter().all(|d| holds_apart(d.dot(way) - bent, band))
        })
}

/// Whether `p` and `q` leave the corner that they share, the end `i` of one
/// and `j` of the other, on two sides of some direction: then they meet there
/// alone. A chord from the corner turns by up to twice what the part bends.
fn part_ways<T: Decide>(
    (p, i): (&Stretch<T>, usize),
    (q, j): (&Stretch<T>, usize),
    band: Band,
) -> bool {
    let leaves = |p: &Stretch<T>, i: usize| p.corners.map(|ends| ends[1 - i] - ends[i]);
    let (a, b) = (leaves(p, i), leaves(q, j));
    let way = (a[0] + a[1]).normalize() - (b[0] + b[1]).normalize();
    let two = T::from_f64(2.0);
    let clear = |chord: Vec3<T>, off: T| holds_apart(chord.dot(way) - two * off * way.norm(), band);
    a.iter().all(|&a| clear(a, p.off)) && b.iter().all(|&b| clear(-b, q.off))
}

/// **Whether two rims on one wall are not shown to stay apart on the way**
/// from where they were to where they are.
///
/// Two faces that stand on a wall meet in what it moved over where their two
/// rims, each as the wall cuts it on the way, meet at one time. Read by halving
/// the two rims, or the time ([`halves_the_time`]), until each cell is clear
/// ([`apart`]).
///
/// `shared` says which ends of the two are one corner: start with start, start
/// with end, end with start, end with end. There the two meet all the way, and
/// the cell at the corner is clear where they part from it ([`part_ways`]).
fn rims_meet<T: Decide>(
    a: &Followed<'_, T>,
    b: &Followed<'_, T>,
    shared: [[bool; 2]; 2],
    band: Band,
) -> bool {
    let first = 0..1_u32 << RIM_FIRST_DEPTH;
    let mut cells: Vec<([u32; 3], [u32; 2])> = first
        .clone()
        .flat_map(|s| first.clone().map(move |r| (s, r)))
        .flat_map(|(s, r)| {
            first
                .clone()
                .map(move |t| ([s, r, t], [RIM_FIRST_DEPTH; 2]))
        })
        .collect();
    let mut read = 0;
    while let Some(([s, r, t], depth)) = cells.pop() {
        read += 1;
        if read > RIM_MAX_CELLS {
            return true;
        }
        let (p, q) = (a.stretch(s, t, depth), b.stretch(r, t, depth));
        let at_end = |k: u32| [k == 0, k + 1 == 1 << depth[0]];
        let corner = [(0, 0), (0, 1), (1, 0), (1, 1)]
            .into_iter()
            .find(|&(i, j)| shared[i][j] && at_end(s)[i] && at_end(r)[j]);
        let clear = match corner {
            Some((i, j)) => part_ways((&p, i), (&q, j), band),
            None => apart(&p, &q, a.up, band),
        };
        if clear {
            continue;
        }
        let on_the_way = usize::from(halves_the_time(&p, &q));
        if depth[on_the_way] >= RIM_MAX_DEPTH {
            return true;
        }
        let mut finer = depth;
        finer[on_the_way] += 1;
        cells.extend((0..2).flat_map(|k| {
            let halved = match on_the_way {
                1 => vec![[s, r, 2 * t + k]],
                _ => vec![[2 * s + k, 2 * r, t], [2 * s + k, 2 * r + 1, t]],
            };
            halved.into_iter().map(move |of| (of, finer))
        }));
    }
    false
}

/// A part of a face's rim on a wall that moved.
struct RimOn<'a, T: Real> {
    /// The wall, and its surface.
    wall: (FaceKey, crate::geometry::SurfaceKey),
    /// The corners that it ends at. `None` where it goes on.
    ends: [Option<crate::entity::VertexKey>; 2],
    /// `None` where the edge wears no certified curve.
    followed: Option<Followed<'a, T>>,
}

/// One edge of a loop of a wall, run the loop's own way.
#[derive(Clone, Copy)]
struct Run<'a, T: Real> {
    edge: EdgeKey,
    face: FaceKey,
    ends: [crate::entity::VertexKey; 2],
    /// `None` where the edge wears no certified curve.
    rim: Option<RimEnd<'a, T>>,
}

/// The loops of `wall`, edge by edge.
fn runs_of<T: geom_brep::ScalarLanes>(body: &Body<T>, wall: FaceKey) -> Vec<Vec<Run<'_, T>>> {
    let run = |half| {
        let edge = proven(&body.half_edges, half, EntityId::HalfEdge).edge;
        let forward = proven(&body.edges, edge, EntityId::Edge).he_plus == half;
        let (from, to) = crate::query::edge_ends(body, edge);
        let other = crate::edge_faces(body, edge)
            .into_iter()
            .find(|&f| f != wall);
        let face = other.unwrap_or(wall);
        let rim = rim_end(body, edge, [face, wall]).map(|rim| RimEnd {
            span: if forward {
                rim.span
            } else {
                (rim.span.1, rim.span.0)
            },
            ..rim
        });
        let ends = if forward { [from, to] } else { [to, from] };
        Run {
            edge,
            face,
            ends,
            rim,
        }
    };
    (body.proven_face(wall).loops())
        .filter_map(|(lp, ..)| body.loop_halves(lp))
        .map(|halves| halves.into_iter().map(run).collect())
        .collect()
}

/// The parts of a loop that `of` answers alike for, each in order, the one that
/// the loop starts in whole.
fn parted<T: Real, K: PartialEq>(
    mut runs: Vec<Run<'_, T>>,
    of: impl Fn(&Run<'_, T>) -> K,
) -> Vec<Vec<Run<'_, T>>> {
    if let Some(first) = (1..runs.len()).find(|&k| of(&runs[k]) != of(&runs[k - 1])) {
        runs.rotate_left(first);
    }
    let mut parts: Vec<Vec<Run<'_, T>>> = Vec::new();
    for run in runs {
        match parts.last_mut() {
            Some(part) if part.last().is_some_and(|last| of(last) == of(&run)) => part.push(run),
            _ => parts.push(vec![run]),
        }
    }
    parts
}

/// How far along a run of edges each starts, and the last ends, in metres by
/// two chords an edge.
fn lengths<T: Decide>(run: &[Run<'_, T>]) -> Option<Vec<T>> {
    let mut along = vec![T::zero()];
    for edge in run {
        let rim = edge.rim?;
        let [from, half, to] = [0.0, 0.5, 1.0].map(|s| rim.at(T::from_f64(s)));
        let last = along[along.len() - 1];
        along.push(last + from.distance(half) + half.distance(to));
    }
    Some(along)
}

/// The rims of every face on the walls that moved.
///
/// A cut of a round wall can have passed a corner of it, or be laid elsewhere
/// ([`crate::cuts`]), so an edge may be several that were, or a part of them. The
/// run that they made is followed as one, each share of it as it was to the same
/// share as it is.
fn rims_on_moved_walls<'a, T: geom_brep::ScalarLanes>(
    (before, staged): (&'a Body<T>, &'a Body<T>),
    cells: &MovedCells,
    band: Band,
) -> BTreeMap<FaceKey, Vec<RimOn<'a, T>>> {
    let worn = |body: &Body<T>, f| proven(&body.faces, f, EntityId::Face).surface;
    let mut runs: Vec<Vec<Piece<'a, T>>> = Vec::new();
    for wall in staged.face_views().map(|f| f.key()) {
        let on = worn(staged, wall);
        if worn(before, cells.face(wall)) == on {
            continue;
        }
        let old_loops = runs_of(before, cells.face(wall));
        for part in (runs_of(staged, wall).into_iter())
            .flat_map(|runs| parted(runs, |run| cells.edge(run.edge).edges().to_vec()))
        {
            let origin = cells.edge(part[0].edge).edges().to_vec();
            let is_of = |run: &Run<'_, T>| origin.contains(&run.edge);
            let olds = (old_loops.iter())
                .find(|runs| runs.iter().any(is_of))
                .and_then(|runs| {
                    parted(runs.clone(), is_of)
                        .into_iter()
                        .find(|p| is_of(&p[0]))
                });
            let wall = (wall, on);
            let more = olds.and_then(|olds| matched(&olds, &part, wall));
            runs.push(more.unwrap_or_else(|| {
                (part.iter())
                    .map(|run| Piece {
                        wall,
                        face: run.face,
                        ends: run.ends.map(Some),
                        rim: None,
                        of_run: [T::zero(), T::one()],
                    })
                    .collect()
            }));
        }
    }
    let mut rims: BTreeMap<FaceKey, Vec<RimOn<'a, T>>> = BTreeMap::new();
    for run in &runs {
        let corners = match &run[..] {
            [] => continue,
            [first, .., last] => [(first, 0), (last, 1)],
            [one] => [(one, 0), (one, 1)],
        }
        .map(|(piece, end)| corner_of(piece, end, &runs, band));
        for piece in run {
            rims.entry(piece.face).or_default().push(RimOn {
                wall: piece.wall,
                ends: piece.ends,
                followed: (piece.rim).map(|[was, now]| {
                    Followed::new(Rim {
                        was,
                        now,
                        of_run: piece.of_run,
                        corners,
                    })
                }),
            });
        }
    }
    rims
}

/// A part of one edge that was and of one that is, which are the same share of
/// their runs.
struct Piece<'a, T: Real> {
    wall: (FaceKey, crate::geometry::SurfaceKey),
    face: FaceKey,
    ends: [Option<crate::entity::VertexKey>; 2],
    /// `None` where either wears no certified curve.
    rim: Option<[RimEnd<'a, T>; 2]>,
    of_run: [T; 2],
}

/// The run `was` and the run `now` by pieces, each of one edge of either.
/// `None` where an edge has no certified curve.
fn matched<'a, T: geom_brep::ScalarLanes>(
    was: &[Run<'a, T>],
    now: &[Run<'a, T>],
    wall: (FaceKey, crate::geometry::SurfaceKey),
) -> Option<Vec<Piece<'a, T>>> {
    use geom_core::k_stats::Pick;
    let (old, new) = (lengths(was)?, lengths(now)?);
    // The run as it is, drawn to the length that it was.
    let scale = old[was.len()] / new[now.len()];
    let new: Vec<T> = new.into_iter().map(|at| at * scale).collect();
    let part = |rim: RimEnd<'a, T>, ends: [T; 2], from: T, to: T| {
        let at = |x: T| rim.along((x - ends[0]) / (ends[1] - ends[0]));
        RimEnd {
            span: (at(from), at(to)),
            ..rim
        }
    };
    let (mut i, mut k) = (0, 0);
    let mut from = T::zero();
    let mut start = Some(now[0].ends[0]);
    let mut pieces = Vec::new();
    while i < was.len() && k < now.len() {
        // The last of either ends with its run.
        let first = match (i + 1 == was.len(), k + 1 == now.len()) {
            (true, true) => Pick::Tie,
            (true, false) => Pick::Positive,
            (false, true) => Pick::Negative,
            (false, false) => geom_core::k_stats::steer(
                MovedRead::EndsFirst,
                Margin::of(old[i + 1] - new[k + 1]),
                "F109",
            ),
        };
        let (to, end) = match first {
            Pick::Negative => (old[i + 1], None),
            Pick::Positive | Pick::Tie => (new[k + 1], Some(now[k].ends[1])),
        };
        pieces.push(Piece {
            wall,
            face: now[k].face,
            ends: [start, end],
            rim: Some([
                part(was[i].rim?, [old[i], old[i + 1]], from, to),
                part(now[k].rim?, [new[k], new[k + 1]], from, to),
            ]),
            of_run: [from / old[was.len()], to / old[was.len()]],
        });
        (from, start) = (to, end);
        i += usize::from(first != Pick::Positive);
        k += usize::from(first != Pick::Negative);
    }
    Some(pieces)
}

/// The corner that `piece` ends at, at its end `end`, where the next face on the
/// wall is shown to cross that rim.
fn corner_of<'a, T: geom_brep::ScalarLanes>(
    piece: &Piece<'a, T>,
    end: usize,
    runs: &[Vec<Piece<'a, T>>],
    band: Band,
) -> Option<Corner<'a, T>> {
    let (at, rim) = (piece.ends[end]?, piece.rim?);
    let share = |end: usize| T::from_f64(if end == 0 { 0.0 } else { 1.0 });
    let (s, next_s) = (share(end), share(1 - end));
    let now = &rim[1];
    let run = now.curve.deriv(now.along(s)) * (now.span.1 - now.span.0);
    let next = (runs.iter().flatten())
        .find(|next| next.wall.0 == piece.wall.0 && next.ends[1 - end] == Some(at))?;
    let [next_was, next_now] = next.rim?;
    let square = (next_now.face).square(now.at(s), next_now.along(next_s));
    // How far the rim's own length of its tangent goes off that face.
    geom_core::k_stats::one_sided(
        MovedRead::EndsAcross,
        Margin::of(run.dot(square).abs()),
        band,
        "a rim whose corner is on no third surface is followed from its two places alone",
    )
    .prunes(geom_core::SizedPass::Positive)?;
    let in_chart = |end: &RimEnd<'_, T>| {
        let uv = end.face.image?.eval(end.along(next_s));
        Some(Vec3::new(uv.x, uv.y, T::zero()))
    };
    let at = match next_now.face.is_spline() {
        true => Some([in_chart(&next_was)?, in_chart(&next_now)?]),
        false => None,
    };
    Some(Corner {
        rim,
        s,
        was: next_was.face.surface,
        now: next_now.face.surface,
        at,
    })
}

/// **Whether a rim of one of two faces passed a rim of the other** on a wall
/// that moved, or is not shown not to have ([`rims_meet`]): where one did, the
/// two faces meet in what the wall moved over. So is a rim that wears no
/// certified curve, and one that is not followed ([`Rim::at`]).
fn passed_on_the_way<T: Decide>(
    rims: &BTreeMap<FaceKey, Vec<RimOn<'_, T>>>,
    pair: [FaceKey; 2],
    band: Band,
) -> bool {
    let [ours, theirs] = pair.map(|f| rims.get(&f).map_or(&[][..], Vec::as_slice));
    ours.iter().any(|a| {
        theirs.iter().filter(|b| b.wall.1 == a.wall.1).any(|b| {
            let shared = a.ends.map(|v| b.ends.map(|w| v.is_some() && v == w));
            match (&a.followed, &b.followed) {
                (Some(one), Some(other)) => rims_meet(one, other, shared, band),
                _ => true,
            }
        })
    })
}

/// `edge` of `body` as a rim of `face` on `wall`. `None` where it wears no
/// certified curve.
fn rim_end<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    edge: EdgeKey,
    [face, wall]: [FaceKey; 2],
) -> Option<RimEnd<'_, T>> {
    let certified = body.proven_edge(edge).certified()?;
    let record = proven(&body.edges, edge, EntityId::Edge);
    let side = |face| {
        let half = [record.he_plus, record.he_minus]
            .into_iter()
            .find(|&h| body.face_of_half_edge(h) == Some(face));
        Side {
            surface: body.proven_face(face).expect_described(),
            image: half.and_then(|h| body.pcurve(h)).map(|row| row.pcurve()),
        }
    };
    Some(RimEnd {
        curve: certified.carrier(),
        span: certified.params(),
        face: side(face),
        wall: side(wall),
    })
}

/// **[`faces_moved_apart`] of what an offset door made**, `before` its
/// operand and `cells` what each cell of `staged` is of it. What changed is
/// read off the two bodies, and no route says it: a face that wears another
/// surface moved, and an edge with another curve was written.
// bounds: at-rest — 2026-12-27, the certified at-rest validator: asks the clearance verdict door of
// the staged clone; the bound is the door's own and reads no bracket
pub(crate) fn offset_faces_apart<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(
    before: &Body<T>,
    staged: &Body<T>,
    cells: &MovedCells,
    band: Band,
    tol: Tol,
) -> Result<(), FacesMeet> {
    let on = |body: &Body<T>, f| proven(&body.faces, f, EntityId::Face).surface;
    let is_moved = |f: FaceKey| on(before, cells.face(f)) != on(staged, f);
    let stands = |edge: EdgeKey| {
        let was = cells.edge(edge).edge().and_then(|old| before.get_edge(old));
        was.is_some_and(|old| old.curve == proven(&staged.edges, edge, EntityId::Edge).curve)
    };
    let changed: BTreeSet<FaceKey> = staged
        .edges()
        .map(|(edge, _)| edge)
        .filter(|&edge| !stands(edge))
        .flat_map(|edge| crate::edge_faces(staged, edge))
        .chain((staged.face_views().map(|f| f.key())).filter(|&f| is_moved(f)))
        .collect();
    if changed.is_empty() {
        return Ok(());
    }
    // The reading takes the stored rows of curved faces, which an offset
    // leaves to the finish. What cannot be completed no finish takes.
    let mut completed = staged.clone();
    let fed = crate::finish::fed(&mut completed, None, tol, |_| {
        Ok::<(), core::convert::Infallible>(())
    });
    if fed.is_err() {
        return Ok(());
    }
    let staged = &completed;
    let changed: Vec<FaceKey> = changed.into_iter().collect();
    // Most moves pass no pair by, and read none.
    let rims = std::cell::OnceCell::new();
    let moved = Moved {
        changed: &changed,
        is_moved: &is_moved,
        swept: &|f| {
            let mut out = Vec::new();
            for (lp, ..) in staged.proven_face(f).loops() {
                for v in staged.loop_vertices(lp)? {
                    for beside in staged.faces_of_vertex_linked(v) {
                        if !is_moved(beside) {
                            continue;
                        }
                        let (Surface::Plane { frame: a }, Surface::Plane { frame: b }) = (
                            before.proven_face(cells.face(beside)).expect_described(),
                            staged.proven_face(beside).expect_described(),
                        ) else {
                            return None;
                        };
                        out.push(Swept {
                            was: (a.origin(), a.axis()),
                            now: (b.origin(), b.axis()),
                        });
                    }
                }
            }
            Some(out)
        },
        passed: &|pair| {
            let rims = rims.get_or_init(|| rims_on_moved_walls((before, staged), cells, band));
            passed_on_the_way(rims, pair, band)
        },
        wanted: Wanted::NotShownToCross,
    };
    faces_moved_apart(staged, &moved, band, tol)
}

#[cfg(test)]
mod rims_meet_rows {
    use super::{Followed, Rim, RimEnd, Side, rims_meet};
    use geom::{Curve3, Surface};
    use geom_core::{Band, Interval, Point3, Size, Tol, Vec3};

    const TURN: f64 = core::f64::consts::TAU;

    /// A hole in the wall `x = 0`, which moves to `x = 1`.
    #[derive(Clone, Copy, Debug)]
    enum Hole {
        /// A round one about `(0, y, z)` that leans by `y` per `x`.
        Round { at: (f64, f64), lean: f64, r: f64 },
        /// A ball of radius `r` about `(0.5, y, 0)`.
        Ball { y: f64, r: f64 },
    }

    /// A hole with its rim at both ends of the move, each from `span.0` to
    /// `span.1`.
    struct Cut<T: geom_core::Real> {
        face: Surface<T>,
        walls: [Surface<T>; 2],
        rims: [Curve3<T>; 2],
        span: (T, T),
    }

    fn vec<T: geom_core::Decide>(x: f64, y: f64, z: f64) -> Vec3<T> {
        Vec3::new(x, y, z).map(T::from_f64)
    }

    fn cut<T: geom_core::Decide>(hole: Hole, (from, to): (f64, f64)) -> Cut<T> {
        let size = |r: f64| Size::fixture(T::from_f64(r));
        let frame = |at: [f64; 3], axis, u| {
            geom::Frame::new(Point3::new(at[0], at[1], at[2]).map(T::from_f64), axis, u)
        };
        let walls = [0.0, 1.0].map(|x| Surface::Plane {
            frame: frame([x, 0.0, 0.0], Vec3::unit_x(), Vec3::unit_y()),
        });
        let on = |x: f64, y, z| frame([x, y, z], Vec3::unit_x(), Vec3::unit_y());
        let (face, rims) = match hole {
            Hole::Round {
                at: (y, z),
                lean,
                r,
            } => {
                let long = (1.0 + lean * lean).sqrt();
                let face = Surface::Cylinder {
                    frame: frame(
                        [0.0, y, z],
                        vec(1.0 / long, lean / long, 0.0),
                        Vec3::unit_z(),
                    ),
                    radius: geom::Radius::fixture_at(r, Tol::witness()),
                };
                let rims = [0.0, 1.0].map(|x| {
                    let frame = on(x, y + lean * x, z);
                    if lean == 0.0 {
                        Curve3::Circle(geom::Circle::new(frame, size(r)))
                    } else {
                        Curve3::Ellipse(geom::Ellipse::new(frame, size(r * long), size(r)))
                    }
                });
                (face, rims)
            }
            Hole::Ball { y, r } => {
                let face = Surface::Sphere {
                    frame: frame([0.5, y, 0.0], Vec3::unit_z(), Vec3::unit_x()),
                    radius: geom::Radius::fixture_at(r, Tol::witness()),
                };
                let rim = (r * r - 0.25).sqrt();
                let rims =
                    [0.0, 1.0].map(|x| Curve3::Circle(geom::Circle::new(on(x, y, 0.0), size(rim))));
                (face, rims)
            }
        };
        Cut {
            face,
            walls,
            rims,
            span: (T::from_f64(from), T::from_f64(to)),
        }
    }

    fn meet<T: geom_core::Decide>([a, b]: [&Cut<T>; 2], shared: [[bool; 2]; 2]) -> bool {
        fn rim<T: geom_core::Decide>(cut: &Cut<T>) -> Followed<'_, T> {
            let [was, now] = [0, 1].map(|k| RimEnd {
                curve: &cut.rims[k],
                span: cut.span,
                face: Side {
                    surface: &cut.face,
                    image: None,
                },
                wall: Side {
                    surface: &cut.walls[k],
                    image: None,
                },
            });
            Followed::new(Rim {
                was,
                now,
                of_run: [T::zero(), T::one()],
                corners: [None, None],
            })
        }
        let band = Band::linear(Tol::witness()).unwrap();
        rims_meet(&rim(a), &rim(b), shared, band)
    }

    fn round(y: f64, lean: f64, r: f64) -> Hole {
        Hole::Round {
            at: (y, 0.0),
            lean,
            r,
        }
    }

    fn rows<T: geom_core::Decide>() {
        let eighth = core::f64::consts::FRAC_1_SQRT_2;
        let small = |y, z| Hole::Round {
            at: (y, z),
            lean: 0.0,
            r: 0.03,
        };
        for (what, a, b, want) in [
            (
                "one passes",
                round(3.0, -6.0, 0.2),
                round(0.0, 0.0, 0.1),
                true,
            ),
            (
                "one ends inside",
                round(4.0, -4.0, 0.2),
                round(0.0, 0.0, 0.1),
                true,
            ),
            (
                "both go far",
                round(3.0, 9.0, 0.1),
                round(0.0, 9.0, 0.1),
                false,
            ),
            (
                "one holds the other",
                round(0.0, 3.0, 1.0),
                round(0.0, 3.0, 0.98),
                false,
            ),
            // Its near end stops at 2 - 0.5 * sqrt(2), 0.0071 off the other.
            (
                "one comes near",
                round(3.0, -1.0, 0.5),
                round(0.0, 0.0, 1.2858),
                false,
            ),
            // In the bow of a quarter of the wide one, past its chord.
            (
                "the bow of an arc",
                small(eighth, eighth),
                round(0.0, 0.0, 1.0),
                true,
            ),
            (
                "inside that bow",
                small(0.9 * eighth, 0.9 * eighth),
                round(0.0, 0.0, 1.0),
                false,
            ),
            // The ball is 0.87 wide where the wall was and is, and 1 between.
            (
                "a wall that bends",
                Hole::Ball { y: 0.0, r: 1.0 },
                round(0.95, 0.0, 0.04),
                true,
            ),
            (
                "clear of that bend",
                Hole::Ball { y: 0.0, r: 1.0 },
                round(1.05, 0.0, 0.04),
                false,
            ),
            // Nothing shows two that touch apart, and the reading stops.
            (
                "two touch",
                round(0.0, 0.0, 1.0),
                round(2.0, 0.0, 1.0),
                true,
            ),
        ] {
            let whole = (0.0, TURN);
            let (a, b) = (cut::<T>(a, whole), cut::<T>(b, whole));
            for pair in [[&a, &b], [&b, &a]] {
                assert_eq!(meet(pair, [[false; 2]; 2]), want, "{what}");
            }
        }
    }

    #[test]
    fn rims_meet_where_one_passes_the_other() {
        rows::<f64>();
    }

    #[test]
    fn rims_meet_where_one_passes_the_other_at_interval() {
        rows::<Interval>();
    }

    /// **Two rims that share a corner meet there and say nothing by it**, and
    /// are read everywhere else: two parts of one rim, and two parts of two
    /// that pass.
    #[test]
    fn rims_that_share_a_corner_are_read_away_from_it() {
        let hole = round(0.0, 3.0, 1.0);
        let half = TURN / 2.0;
        let (a, b) = (cut::<f64>(hole, (0.0, half)), cut(hole, (half, TURN)));
        // The end of each is the start of the other.
        let both = [[false, true], [true, false]];
        assert!(!meet([&a, &b], both));
        assert!(meet([&a, &b], [[false; 2]; 2]));
        assert!(meet([&a, &b], [[false, true], [false; 2]]));
        let past = cut(round(4.0, -6.0, 0.2), (half, TURN));
        assert!(meet([&a, &past], both));
    }
}
