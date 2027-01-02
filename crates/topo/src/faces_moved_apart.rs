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
        /// Two rims stand apart on the way from where they were to where they
        /// are.
        OnTheWay,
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
    /// are passed by, unless they share no edge and a rim of one passed the
    /// other's on the way.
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
    for (i, &face) in faces.iter().enumerate() {
        for &beside in &faces[i + 1..] {
            if !asked(face, beside) || (is_flat(staged, face) && is_flat(staged, beside)) {
                continue;
            }
            // One that is passed by where it is not read, and else refused.
            let passed_by = crossing
                && !(share_no_edge(staged, [face, beside]) && (moved.passed)([face, beside]));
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
                Embedding::Crosses(_) if crossing && one_touches(staged, [face, beside], band) => {}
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

/// The cells that [`rims_meet`] may read for one pair of rims, and the
/// halvings of one: a recorded run dial.
// work-bound: cap — the rims are not shown apart on the way, and the pair refuses where it is not read
const RIM_MAX_CELLS: usize = 20_000;
/// [`RIM_MAX_CELLS`]'s depth.
// work-bound: cap — the rims are not shown apart on the way, and the pair refuses where it is not read
const RIM_MAX_DEPTH: u32 = 12;

/// A stretch of a face's rim on a wall that moved: where it was and where it
/// is, each a curve and the span that is read of it.
struct Rim<'a, T: Real> {
    was: (&'a geom::Curve3<T>, (T, T)),
    now: (&'a geom::Curve3<T>, (T, T)),
}

/// A part of a rim, as it is at the start of a time and at the end of it: the
/// two ends of each, and how far the arc stands off its chord.
struct Stretch<T: Real> {
    ends: [[Point3<T>; 2]; 2],
    off: T,
}

impl<T: Decide> Rim<'_, T> {
    /// The point a share `s` along, a share `t` of the way.
    fn at(&self, s: T, t: T) -> Point3<T> {
        let on =
            |(curve, (from, to)): (&geom::Curve3<T>, (T, T))| curve.eval(from + (to - from) * s);
        let was = on(self.was);
        was + (on(self.now) - was) * t
    }

    fn stretch(&self, s: (T, T), t: (T, T)) -> Stretch<T> {
        let ends = [t.0, t.1].map(|t| [self.at(s.0, t), self.at(s.1, t)]);
        let mid = geom::mid_param(s.0, s.1);
        let off = [t.0, t.1].into_iter().zip(ends).map(|(t, [a, b])| {
            let chord = a + (b - a) * T::from_f64(0.5);
            (self.at(mid, t) - chord).norm()
        });
        Stretch {
            ends,
            off: off.fold(T::zero(), |sum, o| sum + o),
        }
    }
}

/// **Whether two rims on one wall are not shown to stay apart on the way**
/// from where they were to where they are.
///
/// Two walls that stand on a third cross in what it moved over where the two
/// rims, each as the third cuts it on the way, meet at one time. A wall that is
/// ruled along the move, as a cylinder, a cone, a flat one and a hole lofted
/// between like outlines are, is cut on the way in the mean of its old rim and
/// its new one, weighed by the time: each point runs straight, and this is the
/// question itself. Any other wall bends off that, and is read as if it did
/// not. `up` is square to the moved wall, and the rims are read along it.
///
/// Read by halving both rims and the time together. A cell is clear where some
/// direction holds every corner of it on one side by more than the two arcs
/// stand off their chords.
fn rims_meet<T: Decide>(a: &Rim<'_, T>, b: &Rim<'_, T>, up: Vec3<T>, band: Band) -> bool {
    let whole = (T::zero(), T::one());
    let halves = |(from, to): (T, T)| {
        let mid = geom::mid_param(from, to);
        [(from, mid), (mid, to)]
    };
    let mut cells = vec![(whole, whole, whole, 0)];
    let mut read = 0;
    while let Some((s, r, t, depth)) = cells.pop() {
        read += 1;
        if read > RIM_MAX_CELLS {
            return true;
        }
        // Four parts of an arc at least: a half turn stands off its chord by
        // more than its middle tells.
        if depth >= 2 {
            let (p, q) = (a.stretch(s, t), b.stretch(r, t));
            let between: Vec<Vec3<T>> = (0..8)
                .map(|k| {
                    let d = p.ends[k >> 2][k & 1] - q.ends[k >> 2][(k >> 1) & 1];
                    d - up * up.dot(d)
                })
                .collect();
            let mean = between.iter().fold(Vec3::zero(), |sum, &d| sum + d);
            let along = [p.ends[0], q.ends[0]].map(|[from, to]| up.cross(to - from));
            let clear = [mean, along[0], -along[0], along[1], -along[1]]
                .into_iter()
                .any(|way| {
                    let arcs = (p.off + q.off) * way.norm();
                    between.iter().all(|d| {
                        geom_core::k_stats::one_sided(
                            MovedRead::OnTheWay,
                            Margin::of(d.dot(way) - arcs),
                            band,
                            "two rims that are not shown apart on the way are read nearer, and \
                             at the cap refused where the pair is not read",
                        )
                        .prunes(geom_core::SizedPass::Positive)
                        .is_some()
                    })
                });
            if clear {
                continue;
            }
            if depth >= RIM_MAX_DEPTH {
                return true;
            }
        }
        for s in halves(s) {
            for r in halves(r) {
                for t in halves(t) {
                    cells.push((s, r, t, depth + 1));
                }
            }
        }
    }
    false
}

/// **Whether a rim of one of two faces passed a rim of the other** on a wall
/// that moved, or is not shown not to have ([`rims_meet`]): where one did, the
/// two faces cross in what the wall moved over.
fn passed_on_the_way<T: geom_brep::ScalarLanes>(
    (before, staged): (&Body<T>, &Body<T>),
    cells: &MovedCells,
    pair: [FaceKey; 2],
    band: Band,
) -> bool {
    let worn = |body: &Body<T>, f| proven(&body.faces, f, EntityId::Face).surface;
    // Each edge between the face and a wall that moved, as it was and is.
    let rims = |face: FaceKey| {
        staged
            .edges()
            .filter_map(move |(edge, _)| {
                let sides = crate::edge_faces(staged, edge);
                if !sides.contains(&face) {
                    return None;
                }
                let wall = sides.into_iter().find(|&f| f != face)?;
                (worn(before, cells.face(wall)) != worn(staged, wall)).then_some((edge, wall))
            })
            .flat_map(|(edge, wall)| {
                let olds = cells.edge(edge);
                olds.edges()
                    .iter()
                    .map(|&old| (old, edge, wall))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>()
    };
    let [ours, theirs] = pair.map(rims);
    ours.iter().any(|&(was, now, wall)| {
        theirs
            .iter()
            .filter(|(.., beside)| worn(staged, *beside) == worn(staged, wall))
            .any(|&(other_was, other_now, _)| {
                let read = [
                    before.proven_edge(was),
                    staged.proven_edge(now),
                    before.proven_edge(other_was),
                    staged.proven_edge(other_now),
                ]
                .map(|edge| edge.certified().map(|c| (c.carrier(), c.params())));
                let [Some(a), Some(b), Some(c), Some(d)] = read else {
                    return true;
                };
                let at = a.0.eval(geom::mid_param(a.1.0, a.1.1));
                let on = before.proven_face(cells.face(wall)).expect_described();
                let up = geom_brep::implicit_gradient(on, at).normalize();
                rims_meet(&Rim { was: a, now: b }, &Rim { was: c, now: d }, up, band)
            })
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
        passed: &|pair| passed_on_the_way((before, staged), cells, pair, band),
        wanted: Wanted::NotShownToCross,
    };
    faces_moved_apart(staged, &moved, band, tol)
}

#[cfg(test)]
mod rims_meet_rows {
    use super::{Rim, rims_meet};
    use geom_core::{Band, Interval, Point3, Tol, Vec3};

    /// The circle of radius `r` about `(x, y, 0)`, square to `x`.
    fn ring<T: geom_core::Decide>(x: f64, y: f64, r: f64) -> geom::Curve3<T> {
        let frame = geom::Frame::new(
            Point3::new(x, y, 0.0).map(T::from_f64),
            Vec3::unit_x(),
            Vec3::unit_y(),
        );
        geom::Curve3::Circle(geom::Circle::new(
            frame,
            geom_core::Size::fixture(T::from_f64(r)),
        ))
    }

    /// Whether the circle of radius `a.2` that goes from `a.0` to `a.1` is not
    /// shown to stay clear of `b`'s.
    fn meets<T: geom_core::Decide>(a: (f64, f64, f64), b: (f64, f64, f64)) -> bool {
        let pair = |(from, to, r)| (ring::<T>(0.0, from, r), ring::<T>(1.0, to, r));
        let whole = (T::zero(), T::from_f64(core::f64::consts::TAU));
        let (a, b) = (pair(a), pair(b));
        rims_meet(
            &Rim {
                was: (&a.0, whole),
                now: (&a.1, whole),
            },
            &Rim {
                was: (&b.0, whole),
                now: (&b.1, whole),
            },
            Vec3::unit_x(),
            Band::linear(Tol::witness()).unwrap(),
        )
    }

    /// **Two rims meet on the way where one passes the other**, and where one
    /// ends inside the other, and not where both go far side by side, one holds
    /// the other all the way, or one comes near.
    fn rows<T: geom_core::Decide>() {
        for (a, b, want) in [
            ((3.0, -3.0, 1.0), (0.0, 0.0, 0.1), true),
            ((3.0, 0.0, 1.0), (0.0, 0.0, 0.1), true),
            ((3.0, 1.0, 1.0), (0.0, 4.0, 0.5), true),
            ((3.0, 53.0, 1.0), (0.0, 50.0, 1.0), false),
            ((3.0, 3.0, 1.0), (0.0, 0.0, 1.0), false),
            ((0.0, 5.0, 1.0), (0.0, 5.0, 0.98), false),
            ((3.0, 2.02, 1.0), (0.0, 0.0, 1.0), false),
        ] {
            assert_eq!(meets::<T>(a, b), want, "{a:?}, {b:?}");
            assert_eq!(meets::<T>(b, a), want, "{b:?}, {a:?}");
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
}
