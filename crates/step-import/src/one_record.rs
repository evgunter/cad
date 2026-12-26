//! **Two records of one surface become one** (`[import]`, D7;
//! `crates/topo/README.md` `[topo.one-record]`): an interpretation act.
//!
//! A file may state one locus as several surface records, as a boolean
//! union's re-tiled flat side arrives as coplanar `PLANE`s of different
//! origins. Records of one solid that read as one locus at the file's band
//! are made one before anything is built, in two steps.
//!
//! **Sets first.** Two records are linked where they have faces facing one
//! way and those faces read Zero, each on the other's record, or where they
//! read in band and two of those faces share an edge ([`linked`]). A set is
//! what the links connect. It is of whole records: a record worn both ways
//! brings every face it has.
//!
//! **Then the kept record** (`[topo.one-record.kept]`,
//! [`topo::first_that_holds`]): the earliest of the set in the DATA section
//! that every face of the others, whichever way it faces, reads Zero on
//! ([`held`]). A set no record holds stays as the file states it, every
//! record of it (`[topology.conventions]`). Every set is read before any
//! face moves, and what a move does is what that reading proved ([`Join`]).
//! Each joined record is reported ([`NormalizationKind::OneRecord`]).
//!
//! **An edge inside a set that stays is built like any other**, from its two
//! surfaces. Where they have no curve of their own, being one surface as far
//! as the file's band reads, the file refuses on that reading
//! ([`unshown`]).
//!
//! **A face's facing is its record's normal composed with its sense**: a
//! writer states opposite sides of a box on planes of one normal with
//! opposite senses, and one side on either normal. Faces facing opposite
//! ways on one locus (a stepped prism's two, material on opposite sides)
//! link nothing. A round locus fixes its normal, so faces on two round
//! records face one way exactly where their senses agree.
//!
//! **The locus is read at the faces, never at stored origins** ([`gap`]),
//! over the region each occupies ([`crate::reach::Reach`]). A face with no
//! region reads nothing, so it links nothing, and a set it would move in
//! refuses.
//!
//! Faces of different solids are never asked: they stay two records, with
//! the contact rows the at-rest gate records. `topo`'s own act
//! (`Body::one_record`) reads a built body's cells, and this one runs
//! before any body exists: the two share the order a kept record is chosen
//! in, and each takes its own reading of what a record holds.

use std::collections::{BTreeMap, BTreeSet};

use geom::Surface;
use geom_core::interval::max_bound;
use geom_core::{Point3, Vec3};

use crate::classes::class_roots;
use crate::entities::SolidSpec;
use crate::error::StepImportError;
use crate::interpret::Reading;
use crate::interpret::{FileBand, Read};
use crate::reach::Reach;
use crate::{FaceCensus, NormalizationKind, StructureNormalization};

/// A face, and the region it occupies.
struct Placed {
    face: usize,
    region: Option<Reach>,
}

/// A plane or round record of the shell, and the faces that wear it.
struct Worn {
    record: u64,
    faces: Vec<Placed>,
}

/// Two of the records linked, by their places in the file's order, and how
/// far the farther of them stands off the other.
type Link = ((usize, usize), f64);

/// **A record's faces, each read Zero on the record they move onto**.
struct Join<'a> {
    joined: &'a Worn,
    /// Whether the two records' normals point one way.
    agree: bool,
    /// The farthest a face lies from the record it moves onto, in metres.
    moved_by: f64,
}

/// Makes each set of `solid`'s records that read as one locus one record
/// (module docs).
pub(crate) fn one_record(
    solid: &mut SolidSpec,
    file: FileBand,
    sink: &mut Vec<StructureNormalization>,
) {
    let worn = worn(solid);
    let (_, sets) = sets(solid, &worn, file);
    let mut moves: Vec<(u64, Vec<Join>)> = Vec::new();
    for set in sets.iter().filter(|set| set.len() > 1) {
        // A set no record holds stays: nothing in it moves.
        moves.extend(whole(solid, &worn, set, file));
    }
    for (kept, joins) in moves {
        for join in joins {
            for placed in &join.joined.faces {
                let face = &mut solid.faces[placed.face];
                // The material side is unchanged.
                face.sense = face.sense == join.agree;
                face.record = kept;
            }
            sink.push(StructureNormalization {
                face: solid.faces[join.joined.faces[0].face].id,
                kind: NormalizationKind::OneRecord {
                    kept,
                    joined: join.joined.record,
                    moved_by: join.moved_by,
                },
                file_census: FaceCensus::EMPTY,
                kernel_census: FaceCensus::EMPTY,
            });
        }
    }
}

/// The record of `set` kept, and what moves onto it; `None` where none
/// holds the set.
fn whole<'a>(
    solid: &SolidSpec,
    worn: &'a [Worn],
    set: &'a [usize],
    file: FileBand,
) -> Option<(u64, Vec<Join<'a>>)> {
    let read = |k: &usize| {
        let kept = worn[*k].record;
        held(solid, others(worn, set, *k), kept, file)
            .map(|joins| (kept, joins))
            .ok_or(())
    };
    topo::first_that_holds(&set[0], &set[1..], read).ok()
}

/// The links between `solid`'s records `worn`, and the sets they connect,
/// each in the file's order.
fn sets(solid: &SolidSpec, worn: &[Worn], file: FileBand) -> (Vec<Link>, Vec<Vec<usize>>) {
    let touching = touching(solid);
    let mut links: Vec<Link> = Vec::new();
    for (i, a) in worn.iter().enumerate() {
        for (j, b) in worn.iter().enumerate().skip(i + 1) {
            links.extend(linked(solid, (a, b), &touching, file).map(|apart| ((i, j), apart)));
        }
    }
    let mut sets: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, root) in class_roots(worn.len(), links.iter().map(|l| l.0))
        .into_iter()
        .enumerate()
    {
        sets.entry(root).or_default().push(i);
    }
    (links, sets.into_values().collect())
}

/// A record and the sense a face wears it with.
type Side = (u64, bool);

/// Every two sides worn by two faces that share an edge, in both orders.
fn touching(solid: &SolidSpec) -> BTreeSet<(Side, Side)> {
    let mut by: BTreeMap<u64, Vec<Side>> = BTreeMap::new();
    for face in &solid.faces {
        for used in face.loops.iter().flat_map(|l| &l.uses) {
            by.entry(used.edge)
                .or_default()
                .push((face.record, face.sense));
        }
    }
    by.values()
        .flat_map(|sides| {
            sides
                .iter()
                .flat_map(move |&a| sides.iter().map(move |&b| (a, b)))
        })
        .collect()
}

/// The records of `set` but its record `kept`.
fn others<'a>(worn: &'a [Worn], set: &'a [usize], kept: usize) -> impl Iterator<Item = &'a Worn> {
    set.iter().filter(move |&&i| i != kept).map(|&i| &worn[i])
}

/// The plane and round records `solid`'s faces wear, in the file's order.
fn worn(solid: &SolidSpec) -> Vec<Worn> {
    let mut by: BTreeMap<(usize, u64), Vec<Placed>> = BTreeMap::new();
    for (fi, face) in solid.faces.iter().enumerate() {
        let surface = solid.surface_of(face);
        if joinable(surface) {
            by.entry(solid.order(face.record))
                .or_default()
                .push(Placed {
                    face: fi,
                    region: Reach::of(solid, [fi]),
                });
        }
    }
    by.into_iter()
        .map(|((_, record), faces)| Worn { record, faces })
        .collect()
}

/// Whether records `a` and `b` have normals pointing one way, so that
/// faces on them face one way where their senses agree. `None` for two
/// kinds, and for two planes whose normals' sign the least band cannot
/// read (orthogonal within an ulp).
fn charts_agree(solid: &SolidSpec, a: u64, b: u64) -> Option<bool> {
    let (a, b) = (&solid.surfaces[&a].surface, &solid.surfaces[&b].surface);
    if let (&Surface::Plane { frame: a }, &Surface::Plane { frame: b }) = (a, b) {
        let cosine = geom_core::Margin::of(a.axis().dot(b.axis()));
        let sign = geom_core::k_stats::prove(Reading::OneRecordFacing, cosine).ok()?;
        return (!sign.is_zero()).then(|| sign.is_positive());
    }
    (a.kind() == b.kind()).then_some(true)
}

/// Whether `a` and `b` are linked: some of their faces face one way, and
/// those read Zero at the file's band, each on the other's record, or read
/// in band where two of them share an edge (`touching`). Records in band
/// whose faces only stand near each other are no neighbours and link
/// nothing. How far apart they read there, in metres; `None` for no link.
fn linked(
    solid: &SolidSpec,
    (a, b): (&Worn, &Worn),
    touching: &BTreeSet<(Side, Side)>,
    file: FileBand,
) -> Option<f64> {
    let agree = charts_agree(solid, a.record, b.record)?;
    [true, false]
        .into_iter()
        .filter_map(|sense| {
            let off = |w: &Worn, sense: bool, on: u64| {
                let facing = |p: &&Placed| solid.faces[p.face].sense == sense;
                farthest(solid, w.faces.iter().filter(facing), on)
            };
            let apart = max_bound(off(a, sense, b.record)?, off(b, sense == agree, a.record)?);
            let one = match file.read(Reading::OneRecord, apart) {
                Read::Zero => true,
                Read::InBand => touching.contains(&((a.record, sense), (b.record, sense == agree))),
                Read::Apart => false,
            };
            one.then_some(apart)
        })
        .reduce(f64::min)
}

/// The farthest any of `faces` lies from `record` ([`gap`]); `None` for no
/// faces, and where one reads nothing.
fn farthest<'a>(
    solid: &SolidSpec,
    faces: impl IntoIterator<Item = &'a Placed>,
    record: u64,
) -> Option<f64> {
    faces
        .into_iter()
        .try_fold(None, |far: Option<f64>, placed| {
            let apart = gap(solid, placed, record)?;
            Some(Some(far.map_or(apart, |far| max_bound(far, apart))))
        })
        .flatten()
}

/// **What moves where record `kept` holds `joining`**: each of those
/// records, every face of it read Zero on `kept`; `None` where one is not.
fn held<'a>(
    solid: &SolidSpec,
    joining: impl Iterator<Item = &'a Worn>,
    kept: u64,
    file: FileBand,
) -> Option<Vec<Join<'a>>> {
    joining
        .map(|joined| {
            let agree = charts_agree(solid, joined.record, kept)?;
            let moved_by = farthest(solid, &joined.faces, kept)?;
            (file.read(Reading::OneRecord, moved_by) == Read::Zero).then_some(Join {
                joined,
                agree,
                moved_by,
            })
        })
        .collect()
}

/// **The refusal of an edge between two faces not shown to be one locus nor
/// two**, where the build finds no curve: faces `plus` and `minus` facing
/// one way. The farther of them off the other's record in the file's band is
/// that ambiguity; reading Zero, the two are one locus in a set no record
/// holds, and the set is what refuses. `None` for any other pair, whose
/// refusal is the build's own.
pub(crate) fn unshown(
    solid: &SolidSpec,
    (plus, minus): (usize, usize),
    file: FileBand,
) -> Option<StepImportError> {
    let (a, b) = (&solid.faces[plus], &solid.faces[minus]);
    let agree = charts_agree(solid, a.record, b.record)?;
    if (a.sense == b.sense) != agree {
        return None;
    }
    let off = |face: usize, record: u64| {
        let region = Reach::of(solid, [face]);
        gap(solid, &Placed { face, region }, record)
    };
    let apart = max_bound(off(plus, b.record)?, off(minus, a.record)?);
    let later = std::cmp::max_by_key(a.record, b.record, |&r| solid.order(r));
    match file.read(Reading::OneRecord, apart) {
        Read::Zero => {
            let worn = worn(solid);
            let (links, sets) = sets(solid, &worn, file);
            let holds = |set: &[usize], record| set.iter().any(|&i| worn[i].record == record);
            let set = sets
                .iter()
                .find(|set| holds(set, a.record) && holds(set, b.record))?;
            whole(solid, &worn, set, file)
                .is_none()
                .then(|| refusal(solid, &worn, (set[0], set), &links, file))
        }
        Read::InBand => Some(file.refused(later, file.ambiguous(Reading::OneRecord, apart))),
        Read::Apart => None,
    }
}

/// The refusal of `set`, which no record of it holds, by the face farthest
/// off `first`, the first stated.
fn refusal(
    solid: &SolidSpec,
    worn: &[Worn],
    (first, set): (usize, &[usize]),
    links: &[Link],
    file: FileBand,
) -> StepImportError {
    let on = worn[first].record;
    let size = |off: Option<f64>| off.unwrap_or(f64::INFINITY);
    let (mut from, mut face, mut worst) = (first, worn[first].faces[0].face, Some(0.0));
    for &i in set.iter().filter(|&&i| i != first) {
        for placed in &worn[i].faces {
            let off = gap(solid, placed, on);
            if size(off) > size(worst) {
                (from, face, worst) = (i, placed.face, off);
            }
        }
    }
    let topology = |what| StepImportError::Topology {
        id: solid.faces[face].id,
        what,
    };
    match worst {
        None => topology(
            "a face whose surface record is one with another's, and which has no region to read \
             against that other",
        ),
        Some(apart) if file.read(Reading::OneRecord, apart) == Read::Zero => topology(
            "a face in a set of surface records each one with the next, two of them square to \
             each other, so which way a face on one faces on the other is unread",
        ),
        Some(apart) => {
            // The least step at which links no wider still connect the two.
            let mut steps: Vec<f64> = links.iter().map(|l| l.1).collect();
            steps.sort_by(f64::total_cmp);
            let connects = |step: f64| {
                let within = links.iter().filter(|l| l.1 <= step).map(|l| l.0);
                let roots = class_roots(worn.len(), within);
                roots[first] == roots[from]
            };
            let step = steps[..].partition_point(|&step| !connects(step));
            let step = steps.get(step).copied().unwrap_or(apart);
            file.refused(
                worn[from].record,
                file.unheld(Reading::OneRecord, apart, step),
            )
        }
    }
}

/// **How far a face lies from `record`**, in metres, over the region it
/// occupies: where it is, and what its own record says of it there. On
/// planes both are affine, and read at the region's ends ([`plane_gap`]);
/// two round records are read against each other ([`round_gap`]). `None`
/// where the face has no region, or the two records are of two kinds.
fn gap(solid: &SolidSpec, placed: &Placed, record: u64) -> Option<f64> {
    let region = placed.region.as_ref()?;
    let (own, to) = (solid.surface(placed.face), &solid.surfaces[&record].surface);
    let apart = match (own, to) {
        (&Surface::Plane { frame: own }, &Surface::Plane { frame: to }) => {
            plane_gap(own, to, region)
        }
        _ => round_gap(to, own, region)?,
    };
    apart.is_finite().then_some(apart)
}

/// The farthest the region of a face on plane `own`, and `own` itself over
/// that region, lies from plane `to`: the height of a point `p` over `to`,
/// and of its foot on `own`, are both affine in `p`.
fn plane_gap(own: geom::Frame<f64>, to: geom::Frame<f64>, region: &Reach) -> f64 {
    let off = |at: Point3<f64>, dir: Vec3<f64>, height: f64| {
        let (lo, hi) = region.along(at, dir);
        max_bound((lo + height).abs(), (hi + height).abs())
    };
    let (n, m) = (own.axis(), to.axis());
    let across = m - n * n.dot(m);
    max_bound(
        off(to.origin(), m, 0.0),
        off(own.origin(), across, m.dot(own.origin() - to.origin())),
    )
}

/// Whether the pass reads records of `surface`'s kind: a plane, or a round
/// one.
fn joinable(surface: &Surface<f64>) -> bool {
    matches!(
        surface,
        Surface::Plane { .. }
            | Surface::Cylinder { .. }
            | Surface::Cone { .. }
            | Surface::Sphere { .. }
            | Surface::Torus { .. }
    )
}

/// **How far two round records of one kind are from one locus**, in
/// metres, read over the region `reach` a face occupies: two axes'
/// separation there ([`Reach::axes_apart`]), a centre's or
/// an apex's offset with an axis's tilt levered at the faces' reach from
/// it, and the difference of their radii, a cone's half-angles levered at
/// the faces' reach from its apex. It bounds the farthest a
/// point of either record lies from the other over that region. `None` for two kinds,
/// or two cones whose axes point opposite ways (two nappes, never one
/// locus).
fn round_gap(a: &Surface<f64>, b: &Surface<f64>, reach: &Reach) -> Option<f64> {
    let (la, lb) = (a.axis_line()?, b.axis_line()?);
    let Datums {
        radii,
        on_axis,
        turns,
        half_angles,
    } = datums(a, b)?;
    if !on_axis && la.dir.get().dot(lb.dir.get()) <= 0.0 && half_angles.is_some() {
        return None;
    }
    let tilt = la.dir.get().cross(lb.dir.get()).norm();
    let apart = if on_axis {
        reach.axes_apart(la, lb)
    } else {
        (lb.origin - la.origin).norm()
            + if turns {
                tilt * reach.from(la.origin)
            } else {
                0.0
            }
    };
    Some(apart + radii + half_angles.map_or(0.0, |h| h * reach.from(la.origin)))
}

/// What two round records of one kind state beside their axes: whether
/// the axis line is the datum (a cylinder's, whose stored point is
/// arbitrary) or a point on it is (an apex, a centre), whether the axis
/// turns the surface (not a sphere's, whose stored axis is only its
/// chart's), the difference of their radii, and of two cones'
/// half-angles.
struct Datums {
    radii: f64,
    on_axis: bool,
    turns: bool,
    half_angles: Option<f64>,
}

/// [`Datums`] of `a` and `b`; `None` for two kinds.
fn datums(a: &Surface<f64>, b: &Surface<f64>) -> Option<Datums> {
    let point = |radii: f64, turns: bool| Datums {
        radii,
        on_axis: false,
        turns,
        half_angles: None,
    };
    Some(match (a, b) {
        (&Surface::Cylinder { radius: r1, .. }, &Surface::Cylinder { radius: r2, .. }) => Datums {
            radii: (r1.get() - r2.get()).abs(),
            on_axis: true,
            turns: true,
            half_angles: None,
        },
        (&Surface::Cone { half_angle: h1, .. }, &Surface::Cone { half_angle: h2, .. }) => Datums {
            radii: 0.0,
            on_axis: false,
            turns: true,
            half_angles: Some((h1.get() - h2.get()).abs()),
        },
        (&Surface::Sphere { radius: r1, .. }, &Surface::Sphere { radius: r2, .. }) => {
            point((r1.get() - r2.get()).abs(), false)
        }
        (&Surface::Torus { ring: a, .. }, &Surface::Torus { ring: b, .. }) => point(
            (a.major_radius() - b.major_radius()).abs()
                + (a.minor_radius() - b.minor_radius()).abs(),
            true,
        ),
        _ => return None,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// Two faces on one cylinder of radius 1 about `y` (`y` from 0 to 1
    /// and from 1 to 2), each its own record, with senses `senses`.
    fn two_walls(senses: [bool; 2]) -> SolidSpec {
        let y = Vec3::new(0.0, 1.0, 0.0);
        let x = Vec3::new(1.0, 0.0, 0.0);
        let rim = |at: f64| crate::entities::EdgeSpec {
            start: 1,
            end: 1,
            carrier: geom::Curve3::circle(
                Point3::new(0.0, at, 0.0),
                y,
                geom_core::Size::fixture(1.0),
                x,
            ),
            t0: 0.0,
            t1: std::f64::consts::TAU,
            reversed: false,
            curve: None,
        };
        let surface = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), y, x),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let face = |id: u64, record: u64, sense: bool, edges: [u64; 2]| crate::entities::FaceSpec {
            id,
            record,
            sense,
            loops: edges
                .into_iter()
                .map(|edge| crate::entities::LoopSpec {
                    role: crate::entities::BoundRole::Outer,
                    uses: vec![crate::entities::EdgeUse {
                        edge,
                        forward: true,
                    }],
                })
                .collect(),
        };
        let record = |position| crate::entities::SurfaceRecord {
            surface: surface.clone(),
            position,
        };
        SolidSpec {
            id: 1,
            faces: vec![
                face(2, 20, senses[0], [10, 11]),
                face(3, 21, senses[1], [11, 12]),
            ],
            edges: [(10, rim(0.0)), (11, rim(1.0)), (12, rim(2.0))]
                .into_iter()
                .collect(),
            vertices: [(1, Point3::new(1.0, 0.0, 0.0))].into_iter().collect(),
            surfaces: [(20, record(1)), (21, record(2))].into_iter().collect(),
            band_seams: std::collections::BTreeSet::new(),
        }
    }

    /// Faces each a unit square at `x`, on the record and with the sense
    /// given, over records `(id, tilt)` in the file's order: the plane
    /// through the `y` axis's parallel at `x = 2.5` whose height rises by
    /// `tilt` per metre of `x`, its normal up.
    fn squares(records: &[(u64, f64)], faces: &[(f64, u64, bool)]) -> SolidSpec {
        let height = |record: u64, x: f64| {
            let (_, tilt) = records.iter().find(|r| r.0 == record).unwrap();
            tilt * (x - 2.5)
        };
        let mut solid = SolidSpec {
            id: 1,
            faces: Vec::new(),
            edges: std::collections::BTreeMap::new(),
            vertices: std::collections::BTreeMap::new(),
            surfaces: crate::entities::records_of(records.iter().map(|&(id, tilt)| {
                let long = tilt.hypot(1.0);
                let frame = geom::Frame::new(
                    Point3::new(2.5, 0.0, 0.0),
                    Vec3::new(-tilt / long, 0.0, 1.0 / long),
                    Vec3::new(1.0 / long, 0.0, tilt / long),
                );
                (id, Surface::Plane { frame })
            })),
            band_seams: std::collections::BTreeSet::new(),
        };
        for (k, &(at, record, sense)) in faces.iter().enumerate() {
            let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
                .map(|(a, b)| Point3::new(at + a, b, height(record, at + a)));
            let (e, v) = (100 + 10 * k as u64, 200 + 10 * k as u64);
            let mut uses = Vec::new();
            for i in 0..4u64 {
                let (a, b) = (corners[i as usize], corners[(i as usize + 1) % 4]);
                solid.vertices.insert(v + i, a);
                solid.edges.insert(
                    e + i,
                    crate::entities::EdgeSpec {
                        start: v + i,
                        end: v + (i + 1) % 4,
                        carrier: geom::Curve3::Line(geom::Line::chord(a, b).0),
                        t0: 0.0,
                        t1: (b - a).norm(),
                        reversed: false,
                        curve: None,
                    },
                );
                uses.push(crate::entities::EdgeUse {
                    edge: e + i,
                    forward: sense,
                });
            }
            solid.faces.push(crate::entities::FaceSpec {
                id: 2 + k as u64,
                record,
                sense,
                loops: vec![crate::entities::LoopSpec {
                    role: crate::entities::BoundRole::Outer,
                    uses,
                }],
            });
        }
        solid
    }

    /// What each face wears, its record and sense, and the joins as
    /// `(joined, kept)`.
    type Outcome = (Vec<(u64, bool)>, Vec<(u64, u64)>);

    /// [`one_record`] of `solid` at a zero of 1 µm and an escalation of
    /// 10 µm.
    fn run(mut solid: SolidSpec) -> Outcome {
        let mut sink = Vec::new();
        one_record(
            &mut solid,
            crate::interpret::FileBand::test(1e-6),
            &mut sink,
        );
        let worn = solid.faces.iter().map(|f| (f.record, f.sense)).collect();
        let joins = sink
            .iter()
            .map(|n| match n.kind {
                NormalizationKind::OneRecord { kept, joined, .. } => (joined, kept),
                ref other => panic!("a join: {other:?}"),
            })
            .collect();
        (worn, joins)
    }

    /// **A record worn both ways brings every face it has.** Record `21`
    /// is worn by a face facing up and one facing down, `20` by one facing
    /// up and `22` by one facing down, all on one plane: `21` links the
    /// other two, whichever stands first in the file, and all four faces
    /// end on that first one, each facing its own way.
    #[test]
    fn a_record_worn_both_ways_is_one_set_with_the_records_either_side() {
        for order in topo::test_support::meeting::orders(3) {
            let order = [0, 1, 2].map(|i| 20 + order[i] as u64);
            let faces = [
                (0.0, 20, true),
                (2.0, 21, true),
                (4.0, 21, false),
                (6.0, 22, false),
            ];
            let (worn, joins) = run(squares(&order.map(|r| (r, 0.0)), &faces));
            let kept = order[0];
            assert_eq!(
                worn,
                [(kept, true), (kept, true), (kept, false), (kept, false)],
                "{order:?}"
            );
            assert_eq!(joins, [(order[1], kept), (order[2], kept)], "{order:?}");
        }
    }

    /// **A joined record's other-facing face is read before it moves.**
    /// Record `21` rises 0.2 µm a metre from `x = 2.5`, so its face there
    /// facing up reads Zero on `20`, and its face 10 m on facing down
    /// stands 2.1 µm off `20`, in the band. `20` does not hold it, and
    /// `21`, on which `20`'s near face reads Zero, is kept though it is
    /// later. Given a far face of its own facing down, `20` is held by
    /// `21` no more than it holds it, and both stay, in either order.
    #[test]
    fn an_other_facing_face_moves_only_onto_a_record_it_reads_zero_against() {
        let tilts = [(20, 0.0), (21, 2e-7)];
        let near = [(0.0, 20, true), (2.0, 21, true), (12.0, 21, false)];
        for flip in [false, true] {
            let mut records = tilts;
            if flip {
                records.reverse();
            }
            let (worn, joins) = run(squares(&records, &near));
            assert_eq!(worn, [(21, true), (21, true), (21, false)], "{records:?}");
            assert_eq!(joins, [(20, 21)], "{records:?}");

            let far: Vec<_> = near.into_iter().chain([(12.0, 20, false)]).collect();
            let (worn, joins) = run(squares(&records, &far));
            let stated: Vec<_> = far.iter().map(|&(_, record, up)| (record, up)).collect();
            assert_eq!((worn, joins), (stated, vec![]), "{records:?}");
        }
    }

    /// Unit squares side by side along `x`, each on a level record of its
    /// own at `heights` in µm, the first stated in the file as `20`. The
    /// two of each neighbouring pair share an edge where `shared`.
    fn strip(heights: &[f64], shared: bool) -> SolidSpec {
        let records: Vec<(u64, f64)> = (0..heights.len()).map(|k| (20 + k as u64, 0.0)).collect();
        let faces: Vec<(f64, u64, bool)> = records
            .iter()
            .enumerate()
            .map(|(k, r)| (k as f64, r.0, true))
            .collect();
        let mut solid = squares(&records, &faces);
        for (&(record, _), height) in records.iter().zip(heights) {
            let Surface::Plane { frame } = &mut solid.surfaces.get_mut(&record).unwrap().surface
            else {
                panic!("a plane")
            };
            let at = Point3::new(0.0, 0.0, height * 1e-6);
            *frame = geom::Frame::new(at, frame.axis(), frame.u_ref());
        }
        if shared {
            for k in 1..heights.len() {
                let edge = solid.faces[k - 1].loops[0].uses[1].edge;
                solid.faces[k].loops[0].uses[3] = crate::entities::EdgeUse {
                    edge,
                    forward: false,
                };
            }
        }
        solid
    }

    /// **Two records in the band are one set where their faces share an
    /// edge, and not where they only stand near.** Of three squares at 0,
    /// 0.5 and 5 µm the first two read Zero and join, unless the third,
    /// in the band of both, is their neighbour: then the three are one set,
    /// which no record holds, and all stay.
    #[test]
    fn a_neighbour_in_the_band_keeps_its_set_whole_and_a_near_face_does_not() {
        let heights = [0.0, 0.5, 5.0];
        let (_, joins) = run(strip(&heights, false));
        assert_eq!(joins, [(21, 20)]);
        let (worn, joins) = run(strip(&heights, true));
        assert_eq!(worn, [(20, true), (21, true), (22, true)]);
        assert!(joins.is_empty(), "{joins:?}");
    }

    /// **An edge with no curve inside a set that stays refuses on the
    /// set.** Four neighbours 0.6 µm apart, their edges midway, each read Zero with
    /// the next at 0.9 µm, an edge's distance off an outer plane, and the
    /// last stands 1.8 µm off the first. The refusal of any two names that
    /// distance and the step, and both ways out.
    #[test]
    fn a_curveless_edge_in_a_set_that_stays_names_the_set() {
        let file = crate::interpret::FileBand::test(1e-6);
        let solid = strip(&[-0.9, -0.3, 0.3, 0.9], true);
        for pair in [(0, 1), (1, 2), (2, 3)] {
            let refused = unshown(&solid, pair, file).expect("one locus on two records");
            let StepImportError::Interpretation {
                id,
                refusal:
                    crate::interpret::Refusal::Unheld {
                        reading, gap, step, ..
                    },
                ..
            } = refused
            else {
                panic!("{pair:?}: a set no record holds: {refused:?}")
            };
            assert_eq!((id, reading), (23, Reading::OneRecord), "{pair:?}");
            assert!((gap - 1.8e-6).abs() < 1e-9, "{pair:?}: {gap:e}");
            assert!((step - 0.9e-6).abs() < 1e-9, "{pair:?}: {step:e}");
            let said = refused.render();
            assert!(
                said.contains("ε_in below") && said.contains("import with ε_in ≥"),
                "{said}"
            );
            assert!(!said.contains("re-export the file"), "{said}");
        }
    }

    /// **Two records link only where each one's faces read Zero on the
    /// other.** Record `21` rises 0.2 µm a metre from `x = 2.5`: its face
    /// there reads Zero on `20`, but `20`'s face 10 m on stands 2.1 µm off
    /// `21`, in the band. Nothing joins, whichever is stated first.
    #[test]
    fn a_pair_reads_one_locus_only_both_ways() {
        let faces = [(12.0, 20, true), (2.0, 21, true)];
        for records in [[(20, 0.0), (21, 2e-7)], [(21, 2e-7), (20, 0.0)]] {
            let (worn, joins) = run(squares(&records, &faces));
            assert_eq!(worn, [(20, true), (21, true)], "{records:?}");
            assert!(joins.is_empty(), "{records:?}: {joins:?}");
        }
    }

    /// **Two faces are undecided as one locus only where they face one
    /// way.** Two squares 5 µm apart in height, each on its own record:
    /// facing one way the pair is undecided, and facing opposite ways it is
    /// no question of one locus, whatever the distance.
    #[test]
    fn a_pair_facing_opposite_ways_is_never_undecided_as_one() {
        let file = crate::interpret::FileBand::test(1e-6);
        for (senses, asked) in [
            ([true, true], true),
            ([false, false], true),
            ([true, false], false),
            ([false, true], false),
        ] {
            let faces = [(0.0, 20, senses[0]), (2.0, 21, senses[1])];
            let mut solid = squares(&[(20, 0.0), (21, 0.0)], &faces);
            let Surface::Plane { frame } = &mut solid.surfaces.get_mut(&21).unwrap().surface else {
                panic!("a plane")
            };
            *frame = geom::Frame::new(Point3::new(0.0, 0.0, 5e-6), frame.axis(), frame.u_ref());
            assert_eq!(unshown(&solid, (0, 1), file).is_some(), asked, "{senses:?}");
        }
    }

    /// **A face's own description is read, and not its boundary alone.**
    /// Two faces' boundaries stand midway between their records' planes,
    /// 1.6 µm apart: each boundary reads Zero on the other plane and
    /// neither plane reads one with the other over the faces, so nothing
    /// joins.
    #[test]
    fn two_planes_apart_are_not_one_for_boundaries_between_them() {
        let faces = [(0.0, 20, true), (2.0, 21, true)];
        let mut solid = squares(&[(20, 0.0), (21, 0.0)], &faces);
        for (record, z) in [(20, 0.8e-6), (21, -0.8e-6)] {
            let Surface::Plane { frame } = &mut solid.surfaces.get_mut(&record).unwrap().surface
            else {
                panic!("a plane")
            };
            *frame = geom::Frame::new(Point3::new(0.0, 0.0, z), frame.axis(), frame.u_ref());
        }
        let (worn, joins) = run(solid);
        assert_eq!(worn, [(20, true), (21, true)]);
        assert!(joins.is_empty(), "{joins:?}");
    }

    /// **Two records of one round surface are asked only of faces facing
    /// one way.** Two faces on one cylinder, each its own record: facing
    /// one way they become one record; facing opposite ways (their senses
    /// differing) they are never asked.
    #[test]
    fn round_records_join_only_facing_one_way() {
        let file = crate::interpret::FileBand::test(1e-6);
        for (senses, joined) in [([true, true], 1), ([true, false], 0)] {
            let mut solid = two_walls(senses);
            let mut sink = Vec::new();
            one_record(&mut solid, file, &mut sink);
            let joins = sink
                .iter()
                .filter(|n| matches!(n.kind, NormalizationKind::OneRecord { .. }))
                .count();
            assert_eq!(joins, joined, "senses {senses:?}");
            let worn = (solid.faces[0].record, solid.faces[1].record);
            assert_eq!(
                worn.0 == worn.1,
                joined == 1,
                "senses {senses:?}: a join makes the faces wear one record, and only a join"
            );
        }
    }
}
