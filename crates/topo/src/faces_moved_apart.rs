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
//! crosses itself where nothing shows it. Two holes cross behind a wall that
//! moved out where a rim of one slid past the other's, so a pair that is not
//! read refuses where a rim of either slid past its own middle. Where one rim
//! of the move did, a rim whose slide is not read counts as one that did
//! ([`slid`])
//! (`work/newverbs/an-offset-passes-by-the-faces-it-cannot-show-apart.md`).

use std::collections::BTreeSet;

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
        /// A rim slid along its wall at all.
        Slides,
        /// A rim slid along its wall by no more than half its own width.
        Slid,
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
    /// The curved faces with a rim that slid past its own middle ([`slid`]).
    /// Read where the operation passes a pair by.
    pub(crate) slid: &'a BTreeSet<FaceKey>,
    /// What the operation is made on.
    pub(crate) wanted: Wanted,
}

/// What an operation is made on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Wanted {
    /// Every pair is shown to meet only where it is joined.
    ShownApart,
    /// No pair is shown to cross: a touch, and a pair that is not decided,
    /// are passed by, unless a rim of one of the two slid past its own middle
    /// and they share no edge.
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
    /// The pair is one that an offset passes by, and a rim of one of the two
    /// slid past its own middle.
    SlidUnread,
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
    for (i, &face) in faces.iter().enumerate() {
        for &beside in &faces[i + 1..] {
            if !asked(face, beside) || (is_flat(staged, face) && is_flat(staged, beside)) {
                continue;
            }
            // One that is passed by where it is not read, and else refused.
            let passed_by = crossing
                && !([face, beside].iter().any(|f| moved.slid.contains(f))
                    && share_no_edge(staged, [face, beside]));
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
                return refused(face, beside, HowFacesMeet::SlidUnread);
            }
            // The engine reads the finish's facts of the whole body.
            let facts = match geometric.get_or_insert_with(|| crate::geometric(staged, tol)) {
                Ok(facts) => facts,
                Err(_) if passed_by => continue,
                Err(_) if crossing => return refused(face, beside, HowFacesMeet::SlidUnread),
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
                Embedding::Crosses(_) if crossing && one_touches(staged, [face, beside], band) => {}
                Embedding::Crosses(_) => return refused(face, beside, HowFacesMeet::Meet),
                Embedding::Refused(_) if passed_by => {}
                Embedding::Refused(_) if crossing => {
                    return refused(face, beside, HowFacesMeet::SlidUnread);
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
/// by two points that coincide. `false` where a side is not shown.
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

/// Whether no edge is between the two.
fn share_no_edge<T: Real>(body: &Body<T>, pair: [FaceKey; 2]) -> bool {
    !(body.edges()).any(|(edge, _)| {
        let sides = crate::edge_faces(body, edge);
        sides == pair || sides == [pair[1], pair[0]]
    })
}

/// How far a rim slid along a wall that moved ([`slid`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Slide {
    /// By no more than half its own width.
    Within,
    /// Not shown to be [`Slide::Within`].
    PastItsMiddle,
    /// Its curve does not say how far it moved
    /// ([`crate::offset_derive::CentreMoved::Unread`]).
    Unread,
}

/// **The curved faces with a rim that slid along a moved wall past its own
/// middle**: the centre of the curve it is now is not shown to stand within
/// half the width that the old one has that way.
///
/// For two rims that stand apart to have passed each other, one of them must
/// have slid so: what the two slid by together is more than both whole widths.
/// A rim that slid less passed nothing.
///
/// A rim whose slide is not read, as an open arc of splines, may have slid by
/// any amount. It counts as slid where the slide of another rim is read and is
/// so. With none, the body is one that the offset made before such a rim was
/// read, and its pairs are passed by as they were.
fn slid<T: geom_brep::ScalarLanes>(
    before: &Body<T>,
    staged: &Body<T>,
    cells: &MovedCells,
    band: Band,
) -> BTreeSet<FaceKey> {
    let worn = |body: &Body<T>, f| proven(&body.faces, f, EntityId::Face).surface;
    let slide_of = |edge: EdgeKey| -> Option<Slide> {
        let old = *cells.edge(edge).edges().first()?;
        let (was, now) = (before.get_edge(old)?, staged.proven_edge(edge));
        if was.curve == now.record().curve {
            return None;
        }
        let moved_walls: Vec<(FaceKey, FaceKey)> = crate::edge_faces(staged, edge)
            .into_iter()
            .map(|f| (cells.face(f), f))
            .filter(|&(was, now)| worn(before, was) != worn(staged, now))
            .collect();
        if moved_walls.is_empty() {
            return None;
        }
        // An edge that wears no certified curve says nothing either.
        let worn = (before.proven_edge(old).certified()).zip(now.certified());
        let Some((was, now)) = worn else {
            return Some(Slide::Unread);
        };
        let (carrier, span) = (was.carrier(), was.params());
        let by = crate::offset_derive::centre_moved((carrier, span), now.carrier(), band);
        let Some(by) = by.slid_by() else {
            return Some(Slide::Unread);
        };
        // What an open arc of a rim has that way, which is less than the rim.
        let (part, over) = match carrier.period() {
            Some(turn) => (T::from_f64(0.5), (T::zero(), turn.length())),
            None => (T::one(), span),
        };
        // cover-reader: refuses — the old rim's width: a bigger cover lets a rim slide a little farther, and two rims that pass slide twice as far
        let Ok(width) = carrier.cover_over(geom::cover::ParamWindow::new(over.0, over.1)) else {
            return Some(Slide::Unread);
        };
        let at = carrier.eval(geom::mid_param(span.0, span.1));
        // Along each wall that moved: what it moved by itself is no slide.
        let mut slides = moved_walls.into_iter().map(|(wall, _)| {
            let wall = before.proven_face(wall).expect_described();
            let up = geom_brep::implicit_gradient(wall, at).normalize();
            by - up * by.dot(up)
        });
        let past = slides.all(|slide| {
            #[allow(clippy::print_stderr)]
            if std::env::var("REVIEW_LOUD").is_ok() {
                let way = slide * (T::one() / slide.norm());
                let whole = width.support_from(at, way) + width.support_from(at, -way);
                let open = carrier.period().is_none();
                eprintln!("  {edge:?} open {open} slide {:?} whole {:?} part {:?}", slide.norm(), whole, part);
            }
            let moves = geom_core::k_stats::one_sided(
                MovedRead::Slides,
                Margin::of(slide.norm()),
                band,
                "a rim that is not shown to slide passes no other",
            );
            if moves.prunes(geom_core::SizedPass::Positive).is_none() {
                return false;
            }
            let way = slide.normalize();
            let whole = width.support_from(at, way) + width.support_from(at, -way);
            let left = Margin::of(whole * part - slide.norm());
            geom_core::k_stats::one_sided(
                MovedRead::Slid,
                left,
                band,
                "a pair beside a rim that is not shown to have stayed is refused where it is not \
                 read, and not passed by",
            )
            .prunes(geom_core::SizedPass::Positive)
            .is_none()
        });
        Some(if past {
            Slide::PastItsMiddle
        } else {
            Slide::Within
        })
    };
    let slides: Vec<(EdgeKey, Slide)> = staged
        .edges()
        .filter_map(|(edge, _)| Some((edge, slide_of(edge)?)))
        .collect();
    // A review's hooks.
    let slides: Vec<(EdgeKey, Slide)> = slides
        .into_iter()
        .filter(|(_, s)| *s != Slide::Unread || std::env::var("REVIEW_NORULE").is_err())
        .collect();
    #[allow(clippy::print_stderr)]
    if std::env::var("REVIEW_LOUD").is_ok() {
        eprintln!("slides {slides:?}");
    }
    if !slides.iter().any(|(_, s)| *s == Slide::PastItsMiddle) {
        return BTreeSet::new();
    }
    slides
        .into_iter()
        .filter(|(_, s)| *s != Slide::Within)
        .flat_map(|(edge, _)| crate::edge_faces(staged, edge))
        .filter(|&f| !is_flat(staged, f))
        .collect()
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
    let slid = slid(before, staged, cells, band);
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
        slid: &slid,
        wanted: Wanted::NotShownToCross,
    };
    faces_moved_apart(staged, &moved, band, tol)
}
