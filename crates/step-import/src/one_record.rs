//! **Two records of one surface become one** (`[import]`, D7;
//! `crates/topo/README.md` `[topo.one-record]`): an interpretation act.
//!
//! A file may state one locus as several surface records: a boolean
//! union's re-tiled flat side arrives as coplanar `PLANE` records with
//! different origins. Two records at rest are two surfaces, so records of
//! one solid that the file's statements read as one locus at the file's
//! band are made one before anything is built, in two steps.
//!
//! **Sets first.** Two records are linked where some face of each face
//! one way and those faces read Zero on both records, and a set is what
//! the links connect. A set is of whole records: the faces citing one
//! entity wear one record, so a record worn both ways brings every face
//! it has, and the links of either facing join one set.
//!
//! **Then the kept record** (`[topo.one-record.kept]`,
//! [`topo::first_that_holds`]): the earliest of the set in the DATA
//! section that holds every face moving onto it, which is every face of
//! the set's other records, whichever way it faces, each read against that
//! record (`[coincidence.door]`: a verdict moves a face only onto a
//! description it read that face against). A set no record holds refuses
//! the file (`[topo.one-record.refusal]`), naming the face farthest off
//! the first of them. Every reading is taken before any face moves. Each
//! moved face's sense is restated so its material side is unchanged, and
//! each joined record is reported ([`NormalizationKind::OneRecord`]).
//!
//! **An undecided pair is no link.** Two records in band of each other
//! that no chain of Zeros connects stay two records: over faces that share
//! no edge nothing import builds stands on that reading, and over faces
//! that share one the edge's build reads the two surfaces itself, and
//! refuses on this reading where it finds no edge there ([`undecided`]).
//!
//! **A face's facing is its record's normal composed with its sense**,
//! never the record's normal alone: a writer states opposite sides of a
//! box on planes of one normal with opposite senses, and one side on
//! either normal. Faces facing opposite ways on one locus (a stepped
//! prism's two faces on one plane, material on opposite sides) link
//! nothing: two entities stay two records, as an extrude of the outline
//! leaves them, and one entity the file cites for both stays one record
//! worn both ways, as `topo::union` of the two boxes leaves it. A round
//! locus fixes its normal, so faces on two round records face one way
//! exactly where their senses agree.
//!
//! **Decided at the faces, never at stored origins** ([`gap`]): how far a
//! face lies from a record, over the region the face occupies
//! ([`crate::reach::Reach`]). On a plane it is the farthest the face's
//! boundary, and its own plane over that region, lies from the other
//! plane, each affine and so read at the region's ends. On a round record
//! (a cylinder, cone, sphere or torus) it is how far apart the two axes
//! stand at the ends of the face's extent along them, with a centre's or
//! an apex's offset, a tilt levered at the face's reach, and the
//! difference of the radii ([`round_gap`]). A face with no region reads
//! nothing, so it links nothing, and a set it would move in refuses.
//!
//! Faces of different solids are never asked: they stay two records, with
//! the contact rows the at-rest gate records. `topo`'s own act
//! (`Body::one_record`) takes a built body and a token its deciding
//! reading mints; this act runs on the file's interpreted shell before any
//! body exists, so it shares the rule for which record is kept and takes
//! its own readings.

use geom::Surface;
use geom_core::{Point3, Vec3};

use crate::entities::SolidSpec;
use crate::error::StepImportError;
use crate::interpret::Reading;
use crate::interpret::{FileBand, Read};
use crate::reach::Reach;
use crate::{FaceCensus, NormalizationKind, StructureNormalization};

/// A plane or round record of the shell, and the faces that wear it.
struct Worn {
    record: u64,
    faces: Vec<usize>,
}

/// Why a record does not hold its set: the face farthest off it.
struct Unheld {
    face: usize,
    /// How far, in metres; none where the face reads nothing.
    gap: Option<f64>,
}

/// Makes each set of `solid`'s records that read as one locus one record
/// (module docs).
pub(crate) fn one_record(
    solid: &mut SolidSpec,
    file: FileBand,
    sink: &mut Vec<StructureNormalization>,
) -> Result<(), StepImportError> {
    let worn = worn(solid);
    let regions: Vec<Option<Reach>> = (0..solid.faces.len())
        .map(|fi| Reach::of(solid, [fi]))
        .collect();
    let mut links = Vec::new();
    for (i, a) in worn.iter().enumerate() {
        for (j, b) in worn.iter().enumerate().skip(i + 1) {
            if linked(solid, &regions, a, b, file) {
                links.push((i, j));
            }
        }
    }
    let mut sets: std::collections::BTreeMap<usize, Vec<&Worn>> = std::collections::BTreeMap::new();
    for (i, root) in crate::snap::class_roots(worn.len(), links)
        .into_iter()
        .enumerate()
    {
        sets.entry(root).or_default().push(&worn[i]);
    }
    // Every set is read before any face moves.
    let mut moves: Vec<(u64, &Worn, f64)> = Vec::new();
    for set in sets.values().filter(|set| set.len() > 1) {
        let k = topo::first_that_holds(set.len(), |k| unheld(solid, &regions, set, k, file))
            .map_err(|off| refusal(solid, &off, file))?;
        let kept = set[k].record;
        for joined in set.iter().filter(|w| w.record != kept) {
            let moved_by = farthest(solid, &regions, &joined.faces, kept)
                .unwrap_or_else(|| unreachable!("a record that holds its set read each face"));
            moves.push((kept, joined, moved_by));
        }
    }
    for (kept, joined, moved_by) in moves {
        let agree = charts_agree(solid, joined.record, kept)
            .unwrap_or_else(|| unreachable!("a record that holds its set reads each facing"));
        for &fi in &joined.faces {
            let face = &mut solid.faces[fi];
            face.sense = face.sense == agree;
            face.record = kept;
        }
        sink.push(StructureNormalization {
            face: solid.faces[joined.faces[0]].id,
            kind: NormalizationKind::OneRecord {
                kept,
                joined: joined.record,
                moved_by,
            },
            file_census: FaceCensus::EMPTY,
            kernel_census: FaceCensus::EMPTY,
        });
    }
    Ok(())
}

/// The plane and round records `solid`'s faces wear, in the file's order.
fn worn(solid: &SolidSpec) -> Vec<Worn> {
    let mut by: std::collections::BTreeMap<(usize, u64), Vec<usize>> =
        std::collections::BTreeMap::new();
    for (fi, face) in solid.faces.iter().enumerate() {
        let surface = solid.surface_of(face);
        if matches!(surface, Surface::Plane { .. }) || round(surface) {
            by.entry(solid.order(face.record)).or_default().push(fi);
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

/// Whether faces of `a` and `b` facing one way read as one locus: each
/// Zero on the other's record, at the file's band.
fn linked(
    solid: &SolidSpec,
    regions: &[Option<Reach>],
    a: &Worn,
    b: &Worn,
    file: FileBand,
) -> bool {
    let Some(agree) = charts_agree(solid, a.record, b.record) else {
        return false;
    };
    let facing = |w: &Worn, sense: bool| -> Vec<usize> {
        w.faces
            .iter()
            .copied()
            .filter(|&fi| solid.faces[fi].sense == sense)
            .collect()
    };
    [true, false].into_iter().any(|sense| {
        let (fa, fb) = (facing(a, sense), facing(b, sense == agree));
        if fa.is_empty() || fb.is_empty() {
            return false;
        }
        [(&fa, b.record), (&fb, a.record)]
            .into_iter()
            .all(|(faces, on)| {
                farthest(solid, regions, faces, on)
                    .is_some_and(|gap| file.read(Reading::OneRecord, gap) == Read::Zero)
            })
    })
}

/// The farthest any of `faces` lies from `record` ([`gap`]); `None` where
/// one reads nothing.
fn farthest(
    solid: &SolidSpec,
    regions: &[Option<Reach>],
    faces: &[usize],
    record: u64,
) -> Option<f64> {
    faces.iter().try_fold(0.0_f64, |far, &fi| {
        Some(far.max(gap(solid, regions[fi].as_ref(), fi, record)?))
    })
}

/// **The set read against its `k`th record**: of the faces that would
/// move onto it, the one farthest off it where one does not read Zero;
/// none where the record holds them all.
fn unheld(
    solid: &SolidSpec,
    regions: &[Option<Reach>],
    set: &[&Worn],
    k: usize,
    file: FileBand,
) -> Option<Unheld> {
    let kept = set[k].record;
    let mut worst: Option<Unheld> = None;
    for w in set.iter().filter(|w| w.record != kept) {
        let faces = charts_agree(solid, w.record, kept).is_some();
        for &face in &w.faces {
            let gap = gap(solid, regions[face].as_ref(), face, kept).filter(|_| faces);
            if gap.is_some_and(|gap| file.read(Reading::OneRecord, gap) == Read::Zero) {
                continue;
            }
            // Only the first record's refusal is reported.
            if k > 0 {
                return Some(Unheld { face, gap });
            }
            let size = |gap: Option<f64>| gap.unwrap_or(f64::INFINITY);
            if worst.as_ref().is_none_or(|w| size(gap) > size(w.gap)) {
                worst = Some(Unheld { face, gap });
            }
        }
    }
    worst
}

/// **The refusal of an edge the build cannot describe between two faces
/// undecided as one locus**: faces `plus` and `minus` facing one way,
/// each other's records in the file's band. `None` for any other pair,
/// whose refusal is the build's own.
pub(crate) fn undecided(
    solid: &SolidSpec,
    (plus, minus): (usize, usize),
    file: FileBand,
) -> Option<StepImportError> {
    let (a, b) = (&solid.faces[plus], &solid.faces[minus]);
    let agree = charts_agree(solid, a.record, b.record)?;
    if (a.sense == b.sense) != agree {
        return None;
    }
    let one = |fi: usize, record: u64| gap(solid, Reach::of(solid, [fi]).as_ref(), fi, record);
    let gap = one(plus, b.record)?.max(one(minus, a.record)?);
    let later = std::cmp::max_by_key(a.record, b.record, |&r| solid.order(r));
    (file.read(Reading::OneRecord, gap) == Read::InBand)
        .then(|| file.refused(later, file.ambiguous(Reading::OneRecord, gap)))
}

/// The refusal of a set no record holds: the file states a chain of
/// records each one with the next, and the face of `off` misses the first
/// of them.
fn refusal(solid: &SolidSpec, off: &Unheld, file: FileBand) -> StepImportError {
    let face = &solid.faces[off.face];
    match off.gap.map(|gap| file.agree(Reading::OneRecord, gap)) {
        Some(Err(miss)) => file.refused(face.record, miss),
        Some(Ok(())) => unreachable!("an unheld set's worst face does not read Zero"),
        None => StepImportError::Topology {
            id: face.id,
            what: "a face whose surface record is one with another's, and which has no region \
                   to read against that other",
        },
    }
}

/// **How far face `fi` lies from `record`**, in metres, over the region
/// the face occupies (`region`): where it is, and what its own record says of it
/// there. `None` where the face has no region, or the two records are of
/// two kinds.
fn gap(solid: &SolidSpec, region: Option<&Reach>, fi: usize, record: u64) -> Option<f64> {
    let region = region?;
    let (own, to) = (solid.surface(fi), &solid.surfaces[&record].surface);
    let gap = match (own, to) {
        (&Surface::Plane { frame: own }, &Surface::Plane { frame: to }) => {
            plane_gap(own, to, region)
        }
        _ => round_gap(to, own, region)?,
    };
    gap.is_finite().then_some(gap)
}

/// The farthest the region of a face on plane `own`, and `own` itself over
/// that region, lies from plane `to`: the height of a point `p` over `to`,
/// and of its foot on `own`, are both affine in `p`.
fn plane_gap(own: geom::Frame<f64>, to: geom::Frame<f64>, region: &Reach) -> f64 {
    let height = |f: geom::Frame<f64>| f.axis().dot(f.origin() - Point3::origin());
    let farthest = |dir: Vec3<f64>, level: f64| {
        let (lo, hi) = region.along(dir);
        (lo - level).abs().max((hi - level).abs())
    };
    let (n, m) = (own.axis(), to.axis());
    let cosine = n.dot(m);
    farthest(m, height(to)).max(farthest(m - n * cosine, height(to) - height(own) * cosine))
}

/// A cylinder, cone, sphere or torus.
fn round(surface: &Surface<f64>) -> bool {
    matches!(
        surface,
        Surface::Cylinder { .. }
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
                    outer: true,
                    uses: vec![crate::entities::EdgeUse {
                        edge,
                        forward: true,
                    }],
                })
                .collect(),
            band: false,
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
                loops: vec![crate::entities::LoopSpec { outer: true, uses }],
                band: false,
            });
        }
        solid
    }

    /// What each face wears, its record and sense, and the joins as
    /// `(joined, kept)`.
    type Outcome = (Vec<(u64, bool)>, Vec<(u64, u64)>);

    /// [`one_record`] of `solid` at a zero of 1 µm and an escalation of
    /// 10 µm.
    fn run(mut solid: SolidSpec) -> Result<Outcome, StepImportError> {
        let mut sink = Vec::new();
        one_record(
            &mut solid,
            crate::interpret::FileBand::test(1e-6),
            &mut sink,
        )?;
        let worn = solid.faces.iter().map(|f| (f.record, f.sense)).collect();
        let joins = sink
            .iter()
            .map(|n| match n.kind {
                NormalizationKind::OneRecord { kept, joined, .. } => (joined, kept),
                ref other => panic!("a join: {other:?}"),
            })
            .collect();
        Ok((worn, joins))
    }

    /// **A record worn both ways brings every face it has.** Record `21`
    /// is worn by a face facing up and one facing down, `20` by one facing
    /// up and `22` by one facing down, all on one plane: `21` links the
    /// other two, whichever stands first in the file, and all four faces
    /// end on that first one, each facing its own way.
    #[test]
    fn a_record_worn_both_ways_is_one_set_with_the_records_either_side() {
        for order in [
            [20, 21, 22],
            [20, 22, 21],
            [21, 20, 22],
            [21, 22, 20],
            [22, 20, 21],
            [22, 21, 20],
        ] {
            let faces = [
                (0.0, 20, true),
                (2.0, 21, true),
                (4.0, 21, false),
                (6.0, 22, false),
            ];
            let (worn, joins) = run(squares(&order.map(|r| (r, 0.0)), &faces)).unwrap();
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
    /// `21` no more than it holds it, and the file refuses, in either
    /// order, naming a far face's record and its 2.1 µm.
    #[test]
    fn an_other_facing_face_moves_only_onto_a_record_it_reads_zero_against() {
        let tilts = [(20, 0.0), (21, 2e-7)];
        let near = [(0.0, 20, true), (2.0, 21, true), (12.0, 21, false)];
        for flip in [false, true] {
            let mut records = tilts;
            if flip {
                records.reverse();
            }
            let (worn, joins) = run(squares(&records, &near)).unwrap();
            assert_eq!(worn, [(21, true), (21, true), (21, false)], "{records:?}");
            assert_eq!(joins, [(20, 21)], "{records:?}");

            let far: Vec<_> = near.into_iter().chain([(12.0, 20, false)]).collect();
            match run(squares(&records, &far)).map(|(worn, _)| worn) {
                Err(StepImportError::Interpretation {
                    id,
                    refusal: crate::interpret::Refusal::MissInBand { reading, miss },
                    ..
                }) => {
                    assert_eq!((id, reading), (records[1].0, Reading::OneRecord));
                    assert!((miss - 2.1e-6).abs() < 1e-9, "{records:?}: {miss:e}");
                }
                other => panic!("{records:?}: a set no record holds refuses: {other:?}"),
            }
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
            let (worn, joins) = run(squares(&records, &faces)).unwrap();
            assert_eq!(worn, [(20, true), (21, true)], "{records:?}");
            assert!(joins.is_empty(), "{records:?}: {joins:?}");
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
        let (worn, joins) = run(solid).unwrap();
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
            one_record(&mut solid, file, &mut sink).unwrap();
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
