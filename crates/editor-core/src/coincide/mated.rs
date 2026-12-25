//! **Two cells read against the pose their mates make one**
//! (`[coincidence.structural]`: "a wall each part builds through the edge
//! of a mated flag, at one angle to it by construction, is one
//! construction read over both").
//!
//! The first rung says that two poses are one ([`super::stated`]): a flag
//! read in one copy and a flag read in another. What each part builds
//! about its own pose, that rung does not say, since only the operations
//! that built the cells do. So it is read off the replay ([`against`]):
//! each cell's carrier in the coordinates of its own part's pose, by what
//! no motion that keeps the pose changes. Where the two readings are one
//! as polynomials in the symbols, every placement that seats one pose on
//! the other lays the two carriers on each other, whatever its values.
//!
//! No copy's placement is read, so what a value slides or spins the copy
//! by is in no form, and neither is where the parts stand.

use geom_brep::CarrierDesc;
use geom_core::linalg::{Point3, Vec3};
use geom_core::sym::deferred;
use geom_core::sym::resting::Rests;
use geom_core::{Band, Tol};

use super::replay::{Lane, ReplayRead};
use super::stated::{Key, Mates, held_on, pose_at};
use super::{Construction, Decided, Map, NamedCell, Origin, Walked};
use crate::eval::{Framed, ReadEvaluation};
use crate::names::{EntityKey, EntityRef, Entry, StableName};
use crate::node::{Node, RecipeNodeId};
use crate::pose::{PoseValue, RoleRead};
use crate::{ProfileDoc, VarId, VarKind};

/// **One of a row's two cells, beside a pose its own part holds**: the
/// two are read in one space, before any placement moves them apart.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Beside {
    /// The body the cell is read in, and its name there.
    body: VarId,
    name: StableName,
    /// The pose.
    pose: VarId,
}

/// **A row's two cells, each beside a pose, the two poses one by the
/// mates**: turned over, one against the other, where `turned`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Mated {
    cells: [Beside; 2],
    turned: bool,
}

impl Mated {
    /// The operations read of it.
    pub(super) fn reads(&self, doc: &ProfileDoc) -> Vec<RecipeNodeId> {
        (self.cells.iter())
            .flat_map(|cell| [cell.body, cell.pose])
            .flat_map(|read| doc.port_reaches(read))
            .collect()
    }
}

/// **The pairs of poses the mates make one, each held by the part one of
/// `row`'s two cells is on**. A pose is asked for by each mate of the two
/// copies the cells are read in, and the other cell's is any that the
/// mates make one with it ([`Mates::class`]).
pub(super) fn of(
    doc: &ProfileDoc,
    stated: &dyn Mates,
    row: &Decided,
    walked: &Walked,
    tol: Tol,
) -> Vec<Mated> {
    let ([Ok(a), Ok(b)], [ca, cb]) = (walked.as_slice(), row.cells.as_slice()) else {
        return Vec::new();
    };
    let cells = [(ca, a), (cb, b)];
    let mut found: Vec<Mated> = Vec::new();
    for (i, (_, at)) in cells.iter().enumerate() {
        let Some(copy) = holder(at).flatten() else {
            continue;
        };
        if holder(cells[1 - i].1).is_none_or(|other| other == Some(copy)) {
            continue;
        }
        for (kind, pose) in held_on(doc, copy, tol) {
            if !matches!(kind, VarKind::Flag | VarKind::Pivot | VarKind::Frame) {
                continue;
            }
            let Some(own) = beside(doc, cells[i], &pose, tol) else {
                continue;
            };
            for (other, turned) in stated.class(&Key::of(kind, pose)) {
                let Some(theirs) = beside(doc, cells[1 - i], &other, tol) else {
                    continue;
                };
                let cells = if i == 0 {
                    [own.clone(), theirs]
                } else {
                    [theirs, own.clone()]
                };
                let mated = Mated { cells, turned };
                if !found.contains(&mated) {
                    found.push(mated);
                }
            }
        }
    }
    found
}

/// **The copy whose motion carries `at`**, its outermost map: `None`
/// within for a cell or a pose that stands where it was built, and
/// without for one another map carries first.
fn holder(at: &Construction) -> Option<Option<RecipeNodeId>> {
    match at.maps.first() {
        Some(Map::World(copy)) => Some(Some(*copy)),
        Some(Map::Member(..) | Map::Mirror(_) | Map::Drafted(_)) => {
            let placed = at.maps.iter().any(|map| matches!(map, Map::World(_)));
            (!placed).then_some(None)
        }
        None => Some(None),
    }
}

/// **`cell` beside the pose whose construction is `pose`**, where one
/// copy holds the two or both stand where they were built, each read
/// where neither has been moved from the other: in the copy itself for a
/// pose read off that, in the copy's source for one read before the
/// placement. `None` for a pose that is a cell's construction, which the
/// first rung reads, and for a cell in one member of a family, which its
/// name alone does not name.
fn beside(
    doc: &ProfileDoc,
    (cell, at): (&NamedCell, &Construction),
    pose: &Construction,
    tol: Tol,
) -> Option<Beside> {
    let (Origin::Pose(read, None), NamedCell::Entity { input, name }) = (&pose.origin, cell) else {
        return None;
    };
    if holder(at)? != holder(pose)? {
        return None;
    }
    let Some(copy) = holder(at)? else {
        return Some(Beside {
            body: *input,
            name: name.clone(),
            pose: *read,
        });
    };
    let mut copied = None;
    super::walk(doc, *input, name, tol, &mut copied).ok()?;
    let (copied, name) = copied?;
    let off = pose_at(doc, RoleRead::plain(*read), tol)?.body;
    let body = if off.is_some_and(|off| doc.operation_of(off) == Some(copy)) {
        copied
    } else {
        // A piece of a copy is named in the piece, and not in what is
        // copied.
        let Some(Node::Place { source, .. }) = doc.node(copy) else {
            return None;
        };
        let source = doc.through_sources(source.read).read;
        let whole = doc.pick(copied).is_none() && doc.yielding(source).is_none();
        whole.then_some(source)?
    };
    Some(Beside {
        body,
        name,
        pose: *read,
    })
}

/// **What the replay reads of a row's two cells against the pose the
/// mates make one** ([`against`]), with the Zeros it stands on.
#[derive(Clone, Copy, Debug)]
pub(super) enum Against {
    /// The two faces are one plane, in the sense the row decided.
    Plane(Rests),
    /// The two faces are cylinders about the pose's axis.
    Axis(Rests),
}

/// **`row`'s two faces read against each of `mated`'s pairs of poses**:
/// the first that shows them one plane, or two cylinders of one axis, by
/// identities in the symbols. Angles are levered at `reach`. `None` where
/// none does.
pub(super) fn against(
    ev: &ReadEvaluation<Lane>,
    doc: &ProfileDoc,
    row: &Decided,
    mated: &[Mated],
    (reach, band): (geom_core::Lever<f64>, Band),
    tol: Tol,
) -> Option<Against> {
    let same = match row.relation {
        topo::Relation::SameOriented => true,
        topo::Relation::SameOpposite => false,
        _ => return None,
    };
    let env = crate::analysis::var_env_symbolic::<Lane, _>(doc).ok()?;
    mated.iter().find_map(|mated| {
        let [a, b] = (mated.cells.each_ref()).map(|cell| seen(ev, (doc, &env), cell, tol));
        let ((a, x), (b, y)) = (a?, b?);
        match (a, b) {
            (CarrierDesc::Plane(a), CarrierDesc::Plane(b)) => {
                let a = plane((a.origin, a.normal), &x)?;
                let b = plane((b.origin, b.normal), &y)?;
                let mut zeros: Vec<Zero> = a.across.into_iter().chain(b.across).collect();
                let one = |a: Lane, b: Lane, over: bool| if over == same { a + b } else { a - b };
                zeros.extend(
                    (a.leans.into_iter().zip(b.leans))
                        .map(|((a, turns), (b, _))| Zero::Angle(one(a, b, mated.turned && turns))),
                );
                zeros.push(Zero::Length(one(a.off, b.off, false)));
                Some(Against::Plane(proven(zeros, reach, band)?))
            }
            (
                CarrierDesc::Cylinder {
                    origin: oa,
                    axis: da,
                    ..
                },
                CarrierDesc::Cylinder {
                    origin: ob,
                    axis: db,
                    ..
                },
            ) => {
                let mut zeros = about((oa, da.get()), &x)?;
                zeros.extend(about((ob, db.get()), &y)?);
                Some(Against::Axis(proven(zeros, reach, band)?))
            }
            _ => None,
        }
    })
}

/// `cell`'s carrier, and its pose in the coordinates of the body the cell
/// is in.
fn seen(
    ev: &ReadEvaluation<Lane>,
    of: (&ProfileDoc, &crate::expr::VarEnv<Lane>),
    cell: &Beside,
    tol: Tol,
) -> Option<(CarrierDesc<Lane>, PoseValue<Lane>)> {
    let Some(Entry::Unique(EntityRef {
        body,
        key: EntityKey::Face(face),
    })) = ev.table(cell.body)?.lookup(&cell.name)
    else {
        return None;
    };
    let framed: &Framed<Lane> = ev.read_body(cell.body, *body).ok()?.ok()?;
    let carrier = topo::face_normal::face_carrier_desc(framed.body(), *face)?;
    Some((carrier, ev.pose_beside(of, cell.pose, framed, tol)?))
}

/// A form that is zero where two carriers are one.
enum Zero {
    /// A length.
    Length(Lane),
    /// The sine or the cosine of an angle.
    Angle(Lane),
}

/// The Zeros `zeros` stand on, each decided Zero and shown identically so.
fn proven(zeros: Vec<Zero>, reach: geom_core::Lever<f64>, band: Band) -> Option<Rests> {
    let name = ReplayRead::AgainstAMatedPose;
    zeros.into_iter().try_fold(Rests::NONE, |rests, zero| {
        let margin = match zero {
            Zero::Length(length) => {
                let read = geom_core::Margin::of(length);
                geom_core::k_stats::decide_reported(name, read, band)
                    .ok()?
                    .margin
            }
            Zero::Angle(angle) => {
                let read = geom_core::Margin::levered_at(angle, reach);
                geom_core::k_stats::decide_reported(name, read, band)
                    .ok()?
                    .margin
            }
        };
        deferred::discharge(margin).then(|| rests.and(Rests::on(margin)))
    })
}

/// **A plane as a pose sees it**, by what no motion that keeps the pose
/// changes.
struct Plane {
    /// What is zero where every such motion keeps the plane.
    across: Vec<Zero>,
    /// Its normal along each direction of the pose, and whether turning
    /// the pose over reverses that direction.
    leans: Vec<(Lane, bool)>,
    /// How far it stands off the pose's line, point or origin, along its
    /// own normal.
    off: Lane,
}

/// The plane through `origin` whose normal is `normal`, as `pose` sees
/// it. A flag is kept by every slide along its line, so a plane it sees
/// holds that direction; a pivot by every spin, so one it sees is across
/// its axis; a frame by nothing else. `None` for a pose of any other kind.
fn plane((origin, normal): (Point3<Lane>, Vec3<Lane>), pose: &PoseValue<Lane>) -> Option<Plane> {
    let off = |from: Point3<Lane>| normal.dot(origin - from);
    Some(match pose {
        PoseValue::Flag(flag) => {
            let at = flag.frame();
            Plane {
                across: vec![Zero::Angle(normal.dot(at.u().get()))],
                leans: vec![
                    (normal.dot(at.v().get()), false),
                    (normal.dot(at.w().get()), true),
                ],
                off: off(at.origin()),
            }
        }
        PoseValue::Pivot { point, dir } => Plane {
            across: sines(normal, dir.get()).into(),
            leans: vec![(normal.dot(dir.get()), true)],
            off: off(*point),
        },
        PoseValue::Frame(at) => Plane {
            across: Vec::new(),
            leans: vec![
                (normal.dot(at.u().get()), false),
                (normal.dot(at.v().get()), true),
                (normal.dot(at.w().get()), true),
            ],
            off: off(at.origin()),
        },
        PoseValue::Point { .. }
        | PoseValue::Direction { .. }
        | PoseValue::Axis(_)
        | PoseValue::Plane { .. } => return None,
    })
}

/// What is zero where the line through `origin` along `dir` is `pose`'s
/// axis; `None` for a pose that is no pivot.
fn about((origin, dir): (Point3<Lane>, Vec3<Lane>), pose: &PoseValue<Lane>) -> Option<Vec<Zero>> {
    let PoseValue::Pivot { point, dir: axis } = pose else {
        return None;
    };
    let off = (origin - *point).cross(axis.get());
    let mut zeros: Vec<Zero> = sines(dir, axis.get()).into();
    zeros.extend([off.x, off.y, off.z].map(Zero::Length));
    Some(zeros)
}

/// The components of `a × b`, two unit vectors'.
fn sines(a: Vec3<Lane>, b: Vec3<Lane>) -> [Zero; 3] {
    let across = a.cross(b);
    [across.x, across.y, across.z].map(Zero::Angle)
}
