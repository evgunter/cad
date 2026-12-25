//! **Two cells read against the pose their mates make one**
//! (`[coincidence.structural]`: "a wall each part builds through the edge
//! of a mated flag, at one angle to it by construction, is one
//! construction read over both").
//!
//! That wall is one case. What is proven of two planes about a flag is that
//! both run along its line, lean one way from its face, and stand one
//! distance off the line, which is nothing for a wall through the edge: the
//! backs of two like blocks are one too. About a pivot, two planes across
//! the axis at one height off the point, and two cylinders about the axis.
//!
//! The first rung says that two poses are one ([`mod@super::stated`]): a flag
//! read in one copy and a flag read in another. What each part builds
//! about its own pose, that rung does not say, since only the operations
//! that built the cells do. So it is read off the replay ([`against`]):
//! each cell's carrier in the coordinates of its own part's pose, by what
//! no motion that keeps the pose changes. Where the two readings are one
//! as polynomials in the symbols, every placement that seats one pose on
//! the other lays the two carriers on each other, whatever its values.
//!
//! Cells about a flag or a pivot are read so. A frame leaves no freedom,
//! and the fold of its mate is read as it stands; no cell about a pose of
//! another kind is read against it.
//!
//! Each cell and its pose are read in one space, so the motion that placed
//! them there cancels out of the two readings: what a value slides or spins
//! a copy by says nothing of whether they are one, and neither does where
//! the parts stand.

use geom_brep::CarrierDesc;
use geom_core::linalg::{Point3, Vec3};
use geom_core::sym::resting::Rests;
use geom_core::{Band, Tol};

use super::replay::{Lane, ReplayRead, identically_zero};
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
            if !matches!(kind, VarKind::Flag | VarKind::Pivot) {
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
/// first rung reads.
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
        // A copy holds its source's cells by their names. A piece of a copy
        // is named in the piece, which no cell of the `⊔` copied is, so a
        // cell read in one is not found there and is not read.
        let Some(Node::Place { source, .. }) = doc.node(copy) else {
            return None;
        };
        doc.through_sources(source.read).read
    };
    Some(Beside {
        body,
        name,
        pose: *read,
    })
}

/// **What the replay shows of a row's two cells against the pose the
/// mates make one** ([`against`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Against {
    /// The two faces are one plane, in the sense the row decided.
    Plane,
    /// The two faces are cylinders about the pose's axis.
    Axis,
}

/// **`row`'s two faces read against each of `mated`'s pairs of poses**:
/// the first that shows them one plane, or two cylinders of one axis, by
/// identities in the symbols that rest on Zeros `settles` answers for.
/// Angles are levered at `reach`. `None` where none does.
pub(super) fn against(
    ev: &ReadEvaluation<Lane>,
    doc: &ProfileDoc,
    row: &Decided,
    mated: &[Mated],
    (reach, band): (geom_core::Lever<f64>, Band),
    settles: impl Fn(Rests) -> bool,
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
        let (shown, zeros) = match (a, b) {
            (CarrierDesc::Plane(a), CarrierDesc::Plane(b)) => {
                let faces = [(a.origin, a.normal), (b.origin, b.normal)];
                let senses = Senses {
                    turned: mated.turned,
                    same,
                };
                (Against::Plane, one_plane(faces, [&x, &y], senses)?)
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
                (Against::Axis, zeros)
            }
            _ => return None,
        };
        let rests = proven(zeros, reach, band)?;
        (super::stated::fault("settle") || settles(rests)).then_some(shown)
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
        let zero = match zero {
            Zero::Length(length) => identically_zero(name, geom_core::Margin::of(length), band),
            Zero::Angle(angle) => {
                identically_zero(name, geom_core::Margin::levered_at(angle, reach), band)
            }
        };
        Some(rests.and(zero?))
    })
}

/// How the two poses, and the two faces, lie to each other.
#[derive(Clone, Copy)]
struct Senses {
    /// Whether one pose is turned over against the other.
    turned: bool,
    /// Whether the two faces face one way.
    same: bool,
}

/// **What is zero where two planes are one**, each given by a point of it
/// and its normal beside the pose of its own part, once the two poses are
/// laid on each other as `senses` says. Each plane is read by what no
/// motion that keeps the pose changes:
///
/// - a flag is kept by every slide along its line, so such a plane runs
///   along that line, and what is left of it is its normal along the flag's
///   side and along the flag's normal, and how far it stands off the line;
/// - a pivot is kept by every spin about its axis, so such a plane is across
///   the axis, and what is left of it is which way it faces and how far it
///   stands off the point.
///
/// Turning a flag over keeps its side and reverses its normal; turning a
/// pivot over reverses its axis. The distances are along each plane's own
/// normal. `None` for poses of any other kind, or of two.
fn one_plane(
    [(oa, na), (ob, nb)]: [(Point3<Lane>, Vec3<Lane>); 2],
    poses: [&PoseValue<Lane>; 2],
    Senses { turned, same }: Senses,
) -> Option<Vec<Zero>> {
    // The second reading is the first's own, or its opposite.
    let one = |a: Lane, b: Lane, opposite: bool| if opposite { a + b } else { a - b };
    let off = |from: [Point3<Lane>; 2]| {
        let [a, b] = from;
        Zero::Length(one(na.dot(oa - a), nb.dot(ob - b), !same))
    };
    // That the second plane runs along the line, or across the axis, follows
    // from the first's doing so and from the two leans' being one, for normals
    // of length one. It is asked too, so that no proof stands on that length.
    // Which way a plane across an axis faces along it is one at every value,
    // so its lean only holds the row's sense to the pose's.
    Some(match poses {
        [PoseValue::Flag(f), PoseValue::Flag(g)] => {
            let (f, g) = (f.frame(), g.frame());
            let side = one(na.dot(f.v().get()), nb.dot(g.v().get()), !same);
            let normal = one(na.dot(f.w().get()), nb.dot(g.w().get()), turned == same);
            vec![
                Zero::Angle(na.dot(f.u().get())),
                Zero::Angle(nb.dot(g.u().get())),
                Zero::Angle(side),
                Zero::Angle(normal),
                off([f.origin(), g.origin()]),
            ]
        }
        [
            PoseValue::Pivot { point: p, dir: f },
            PoseValue::Pivot { point: q, dir: g },
        ] => {
            let (f, g) = (f.get(), g.get());
            let mut zeros: Vec<Zero> = sines(na, f).into();
            zeros.extend(sines(nb, g));
            zeros.push(Zero::Angle(one(na.dot(f), nb.dot(g), turned == same)));
            if !super::stated::fault("height") { zeros.push(off([*p, *q])); }
            zeros
        }
        _ => return None,
    })
}

/// What is zero where the line through `origin` along `dir` is `pose`'s
/// axis; `None` for a pose that is no pivot.
fn about((origin, dir): (Point3<Lane>, Vec3<Lane>), pose: &PoseValue<Lane>) -> Option<Vec<Zero>> {
    let PoseValue::Pivot { point, dir: axis } = pose else {
        return None;
    };
    let off = (origin - *point).cross(axis.get());
    let mut zeros: Vec<Zero> = if super::stated::fault("tilt") { Vec::new() } else { sines(dir, axis.get()).into() };
    zeros.extend([off.x, off.y, off.z].map(Zero::Length));
    Some(zeros)
}

/// The components of `a × b`, two unit vectors'.
fn sines(a: Vec3<Lane>, b: Vec3<Lane>) -> [Zero; 3] {
    let across = a.cross(b);
    [across.x, across.y, across.z].map(Zero::Angle)
}
