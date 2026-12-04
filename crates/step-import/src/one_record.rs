//! **Two records of one surface become one** (`[import]`, D7;
//! `crates/topo/README.md` `[topo.one-record]`): an interpretation act.
//!
//! A file may state one locus as several surface records: a boolean
//! union's re-tiled flat side arrives as coplanar `PLANE` records with
//! different origins. Two records at rest are two surfaces, so where the
//! file's statements read faces on two records as one locus at the file's
//! band, facing one way, they are made one record before anything is
//! built: those faces take the record that stands earlier in the DATA
//! section, each sense restated so its material side is unchanged (as
//! `topo`'s act does, `[topo.one-record.act]`), and the move is reported
//! ([`NormalizationKind::OneRecord`]). The join moves every face that
//! wears the joined record, whichever way it faces: the faces citing one
//! entity wear one record, so a join never parts them.
//!
//! **A face's facing is its record's normal composed with its sense**,
//! never the record's normal alone: a writer states opposite sides of a
//! box on planes of one normal with opposite senses, and one side on
//! either normal. Faces facing opposite ways on one locus (a stepped
//! prism's two faces on one plane, material on opposite sides) are never
//! asked: two entities stay two records, as an extrude of the outline
//! leaves them, and one entity the file cites for both stays one record
//! worn both ways, as `topo::union` of the two boxes leaves it.
//!
//! **Decided at the faces, never at stored origins.** A plane record's
//! origin is an arbitrary point of it, so the question is asked of what
//! the faces are: the farthest any boundary carrier of a face of one
//! group lies from the other group's plane, read off each carrier's cover
//! over its span, both ways. A face's region is the convex hull of its
//! boundary's span in its own plane, on which the distance from the other
//! plane is affine, so the bound covers the whole face. Zero is one
//! locus; apart keeps two records; in band refuses as an ambiguity,
//! naming what would decide it. A carrier with no cover keeps the two
//! records.
//!
//! **A round surface** (a cylinder, cone, sphere or torus) stated in two
//! records is asked the same question where its faces are
//! ([`crate::reach::Reach`] of both groups): its normal is fixed by the
//! locus, so two faces face one way exactly where their senses agree, and
//! the gap is how far apart the two axes stand at the ends of the faces'
//! extent along them, never at the records' stored axis points, with a
//! centre's or an apex's offset, a tilt levered at the faces' reach, and
//! the difference of the radii ([`round_gap`]). The faces take the earlier
//! record with their senses as stated: a round locus fixes its normal.
//!
//! Each group is read against the groups kept so far, never through a
//! third (`[verdicts.closeness]`). Faces of different solids are never
//! asked: they stay two records, with the contact rows the at-rest gate
//! records. `topo`'s own act (`Body::one_record`) takes a built body and
//! a token its deciding reading mints; this act runs on the file's
//! interpreted shell before any body exists, so it restates the act's
//! rule rather than calling it.

use geom::Surface;
use geom_core::{Point3, Vec3};

use crate::entities::SolidSpec;
use crate::error::StepImportError;
use crate::interpret::{FileBand, Read};
use crate::{FaceCensus, NormalizationKind, StructureNormalization};

/// Whether two surface records state one locus: the farthest a face on
/// either lies from the other's surface, read at the file's band.
pub(crate) const STEP_ONE_RECORD: &str = "step_one_record";

/// Which way two unit vectors point relative to each other, read for
/// its sign alone: whether two faces on one locus face one way, and
/// whether a face's facing agrees with a record's normal.
pub(crate) const STEP_ONE_RECORD_FACING: &str = "step_one_record_facing";

/// The faces of one record that face one way.
struct Group {
    record: u64,
    /// Their facing: the record's normal composed with their sense.
    facing: Vec3<f64>,
    faces: Vec<usize>,
}

/// Whether `a` and `b` point one way, read for the sign alone. A pair
/// whose sign the least band cannot read (orthogonal within an ulp) is
/// not one way.
fn one_way(a: Vec3<f64>, b: Vec3<f64>) -> bool {
    geom_core::k_stats::prove(STEP_ONE_RECORD_FACING, geom_core::Margin::of(a.dot(b)))
        .is_ok_and(|sign| sign.is_positive())
}

/// The records joined so far, each to the record it joined.
#[derive(Default)]
struct Joined(std::collections::BTreeMap<u64, u64>);

impl Joined {
    /// The record `record`'s faces wear now.
    fn home(&self, mut record: u64) -> u64 {
        while let Some(&to) = self.0.get(&record) {
            record = to;
        }
        record
    }
}

/// The report of record `joined` made one with `kept`, its group's first
/// face standing for it.
fn report(face: u64, kept: u64, joined: u64, moved_by: f64) -> StructureNormalization {
    StructureNormalization {
        face,
        kind: NormalizationKind::OneRecord {
            kept,
            joined,
            moved_by,
        },
        file_census: FaceCensus::EMPTY,
        kernel_census: FaceCensus::EMPTY,
    }
}

/// Makes the faces of `solid` that read as one locus facing one way one
/// record (module docs).
pub(crate) fn one_record(
    solid: &mut SolidSpec,
    file: FileBand,
    sink: &mut Vec<StructureNormalization>,
) -> Result<(), StepImportError> {
    // The plane faces' groups, by record (in DATA order) and by sense.
    let mut by: std::collections::BTreeMap<((usize, u64), bool), Vec<usize>> =
        std::collections::BTreeMap::new();
    for (fi, face) in solid.faces.iter().enumerate() {
        if matches!(solid.surface_of(face), Surface::Plane { .. }) {
            by.entry((solid.order(face.record), !face.sense))
                .or_default()
                .push(fi);
        }
    }
    let groups: Vec<Group> = by
        .into_iter()
        .map(|(((_, record), reversed), faces)| {
            let n = normal(&solid.surfaces[&record].surface);
            Group {
                record,
                facing: if reversed { -n } else { n },
                faces,
            }
        })
        .collect();
    let mut joined = Joined::default();
    let mut kept: Vec<usize> = Vec::new();
    // ORM instrumentation: [zero, apart, inband, nocover] readings taken.
    let mut orm = [0usize; 4];
    orm::enter("plane", solid.id, groups.len(), file);
    orm::all_pairs_plane(solid, file, &groups);
    for (gi, group) in groups.iter().enumerate() {
        // A record an earlier group of it joined has moved, every face.
        if joined.0.contains_key(&group.record) {
            continue;
        }
        let mut found = None;
        for &ki in &kept {
            let keep = &groups[ki];
            if joined.home(keep.record) == group.record || !one_way(keep.facing, group.facing) {
                continue;
            }
            let Some(gap) = locus_gap(solid, &keep.faces, &group.faces) else {
                orm[3] += 1;
                continue;
            };
            orm::read("plane", solid.id, group.record, keep.record, gap, file);
            match file.read(STEP_ONE_RECORD, gap) {
                Read::Apart => orm[1] += 1,
                Read::Zero => {
                    orm[0] += 1;
                    found = Some((ki, gap));
                    break;
                }
                Read::InBand => {
                    orm[2] += 1;
                    orm::plane_inband(solid, file, &groups, &kept, &joined, gi, ki, gap);
                    if orm::keep_both() {
                        continue;
                    }
                    orm::exit("plane", solid.id, orm);
                    return Err(file.refused(group.record, file.ambiguous(STEP_ONE_RECORD, gap)));
                }
            }
        }
        let Some((ki, gap)) = found else {
            kept.push(gi);
            continue;
        };
        let to = joined.home(groups[ki].record);
        let (from_n, to_n) = (
            normal(&solid.surfaces[&group.record].surface),
            normal(&solid.surfaces[&to].surface),
        );
        // Every face of the joined record moves, facing either way, each
        // sense restated so its material side is unchanged: its facing
        // read against the kept record's normal.
        for face in solid.faces.iter_mut().filter(|f| f.record == group.record) {
            let facing = geom_brep::OutwardNormal::from_chart(from_n, face.sense).vec();
            face.sense = one_way(to_n, facing);
            face.record = to;
        }
        joined.0.insert(group.record, to);
        sink.push(report(
            solid.faces[group.faces[0]].id,
            to,
            group.record,
            gap,
        ));
    }
    orm::exit("plane", solid.id, orm);
    one_round_record(solid, file, sink)
}

/// **Two records of one round surface become one**: a cylinder, cone,
/// sphere or torus stated twice. Its normal is fixed by the locus, so two
/// faces on one locus face one way exactly where their senses agree. The
/// question is asked where the faces are ([`crate::reach::Reach`] of both
/// groups): how far apart the two axes stand at the ends of the faces'
/// extent, never at the records' stored axis points, with the difference
/// of their radii ([`round_gap`]).
fn one_round_record(
    solid: &mut SolidSpec,
    file: FileBand,
    sink: &mut Vec<StructureNormalization>,
) -> Result<(), StepImportError> {
    let mut by: std::collections::BTreeMap<((usize, u64), bool), Vec<usize>> =
        std::collections::BTreeMap::new();
    for (fi, face) in solid.faces.iter().enumerate() {
        if round(solid.surface_of(face)) {
            by.entry((solid.order(face.record), face.sense))
                .or_default()
                .push(fi);
        }
    }
    let groups: Vec<(u64, bool, Vec<usize>)> = by
        .into_iter()
        .map(|(((_, record), sense), faces)| (record, sense, faces))
        .collect();
    let mut joined = Joined::default();
    let mut kept: Vec<usize> = Vec::new();
    let mut orm = [0usize; 4];
    orm::enter("round", solid.id, groups.len(), file);
    orm::all_pairs_round(solid, file, &groups);
    for (gi, (record, sense, faces)) in groups.iter().enumerate() {
        if joined.0.contains_key(record) {
            continue;
        }
        let mut found = None;
        for &ki in &kept {
            let (keep, keep_sense, keep_faces) = &groups[ki];
            let keep = joined.home(*keep);
            if keep == *record || keep_sense != sense {
                continue;
            }
            let (a, b) = (
                &solid.surfaces[&keep].surface,
                &solid.surfaces[record].surface,
            );
            let Some(gap) =
                crate::reach::Reach::of(solid, keep_faces.iter().chain(faces.iter()).copied())
                    .and_then(|reach| round_gap(a, b, &reach))
            else {
                orm[3] += 1;
                continue;
            };
            orm::read("round", solid.id, *record, keep, gap, file);
            match file.read(STEP_ONE_RECORD, gap) {
                Read::Apart => orm[1] += 1,
                Read::Zero => {
                    orm[0] += 1;
                    found = Some((keep, gap));
                    break;
                }
                Read::InBand => {
                    orm[2] += 1;
                    orm::round_inband(solid, file, &groups, &kept, &joined, gi, ki, gap);
                    if orm::keep_both() {
                        continue;
                    }
                    orm::exit("round", solid.id, orm);
                    return Err(file.refused(*record, file.ambiguous(STEP_ONE_RECORD, gap)));
                }
            }
        }
        let Some((to, gap)) = found else {
            kept.push(gi);
            continue;
        };
        // Every face of the joined record moves, its sense kept: a round
        // locus fixes its normal.
        for face in solid.faces.iter_mut().filter(|f| f.record == *record) {
            face.record = to;
        }
        joined.0.insert(*record, to);
        sink.push(report(solid.faces[faces[0]].id, to, *record, gap));
    }
    orm::exit("round", solid.id, orm);
    Ok(())
}

/// ORM measurement instrumentation (throwaway; never lands). Every
/// reading here is pure: it goes through `Decide::sign_within` and plain
/// arithmetic, never the recording funnel, and mutates nothing.
#[allow(clippy::print_stderr, clippy::too_many_arguments)]
mod orm {
    use super::{FileBand, Group, Joined, SolidSpec, locus_gap, round_gap};

    pub(super) fn keep_both() -> bool {
        std::env::var_os("ORM_KEEP_BOTH").is_some()
    }

    pub(super) fn enter(kind: &str, solid: u64, groups: usize, file: FileBand) {
        eprintln!(
            "ORM enter kind={kind} solid={solid} groups={groups} eps_in={:e} run_eps={:e} zero={:e} escalate={:e}",
            file.eps_in(),
            file.run_eps(),
            file.band().zero(),
            file.band().escalate()
        );
    }

    pub(super) fn exit(kind: &str, solid: u64, n: [usize; 4]) {
        eprintln!(
            "ORM exit kind={kind} solid={solid} zero={} apart={} inband={} nocover={}",
            n[0], n[1], n[2], n[3]
        );
    }

    /// One reading the loop takes, before it is taken.
    pub(super) fn read(kind: &str, solid: u64, group: u64, keep: u64, gap: f64, file: FileBand) {
        eprintln!(
            "ORM read kind={kind} solid={solid} group_rec={group} keep_rec={keep} gap={gap:e} zero={:e} escalate={:e} arm={}",
            file.band().zero(),
            file.band().escalate(),
            arm(file, Some(gap))
        );
    }

    /// Every pair of groups on two records facing one way, read on the
    /// shell as the stage finds it (before any join): the readings the
    /// loop takes and the ones it skips.
    pub(super) fn all_pairs_plane(solid: &SolidSpec, file: FileBand, groups: &[Group]) {
        let mut n = std::collections::BTreeMap::<&str, usize>::new();
        for (gi, a) in groups.iter().enumerate() {
            for b in &groups[gi + 1..] {
                if a.record == b.record || a.facing.dot(b.facing) <= 0.0 {
                    continue;
                }
                let g = locus_gap(solid, &a.faces, &b.faces);
                let arm = arm(file, g);
                *n.entry(arm).or_default() += 1;
                if arm == "InBand" {
                    let (e, v) = shared(solid, &a.faces, &b.faces);
                    eprintln!(
                        "ORM pair-inband kind=plane solid={} recs={},{} gap={g:?} shared_edges={e} shared_vertices={v}",
                        solid.id, a.record, b.record
                    );
                }
            }
        }
        eprintln!("ORM pairs kind=plane solid={} {n:?}", solid.id);
    }

    /// [`all_pairs_plane`] for the round records.
    pub(super) fn all_pairs_round(
        solid: &SolidSpec,
        file: FileBand,
        groups: &[(u64, bool, Vec<usize>)],
    ) {
        let mut n = std::collections::BTreeMap::<&str, usize>::new();
        for (gi, (ra, sa, fa)) in groups.iter().enumerate() {
            for (rb, sb, fb) in &groups[gi + 1..] {
                if ra == rb || sa != sb {
                    continue;
                }
                let (a, b) = (&solid.surfaces[ra].surface, &solid.surfaces[rb].surface);
                let g = crate::reach::Reach::of(solid, fa.iter().chain(fb.iter()).copied())
                    .and_then(|reach| round_gap(a, b, &reach));
                let arm = arm(file, g);
                *n.entry(arm).or_default() += 1;
                if arm == "InBand" {
                    let (e, v) = shared(solid, fa, fb);
                    eprintln!(
                        "ORM pair-inband kind=round solid={} recs={ra},{rb} gap={g:?} shared_edges={e} shared_vertices={v}",
                        solid.id
                    );
                }
            }
        }
        eprintln!("ORM pairs kind=round solid={} {n:?}", solid.id);
    }

    fn arm(file: FileBand, gap: Option<f64>) -> &'static str {
        let Some(gap) = gap else { return "NoCover" };
        match geom_core::Decide::sign_within(gap.abs(), file.band()) {
            Ok(d) if d.sign.is_zero() => "Zero",
            Ok(_) => "Apart",
            Err(_) => "InBand",
        }
    }

    /// (edges, vertices) the faces `a` and the faces `b` share.
    fn shared(solid: &SolidSpec, a: &[usize], b: &[usize]) -> (usize, usize) {
        let of = |fs: &[usize]| {
            let mut e = std::collections::BTreeSet::new();
            let mut v = std::collections::BTreeSet::new();
            for &fi in fs {
                for lp in &solid.faces[fi].loops {
                    for u in &lp.uses {
                        e.insert(u.edge);
                        if let Some(spec) = solid.edges.get(&u.edge) {
                            v.insert(spec.start);
                            v.insert(spec.end);
                        }
                    }
                }
            }
            (e, v)
        };
        let ((ea, va), (eb, vb)) = (of(a), of(b));
        (ea.intersection(&eb).count(), va.intersection(&vb).count())
    }

    fn wearing(solid: &SolidSpec, record: u64) -> Vec<usize> {
        (0..solid.faces.len())
            .filter(|&fi| solid.faces[fi].record == record)
            .collect()
    }

    fn pos(kept: &[usize], gi: usize, ki: usize, gj: usize, joined: bool) -> &'static str {
        match (kept.iter().position(|&k| k == gj), kept.iter().position(|&k| k == ki)) {
            (Some(j), Some(i)) if j < i => "kept_before",
            (Some(j), Some(i)) if j == i => "the_inband_one",
            (Some(_), _) => "kept_after",
            (None, _) if joined => "joined_earlier",
            (None, _) if gj > gi => "later_group",
            (None, _) => "earlier_unkept",
        }
    }

    pub(super) fn plane_inband(
        solid: &SolidSpec,
        file: FileBand,
        groups: &[Group],
        kept: &[usize],
        joined: &Joined,
        gi: usize,
        ki: usize,
        gap: f64,
    ) {
        let (group, keep) = (&groups[gi], &groups[ki]);
        let home = joined.home(keep.record);
        let (se, sv) = shared(solid, &group.faces, &keep.faces);
        let (re, rv) = shared(solid, &group.faces, &wearing(solid, home));
        eprintln!(
            "ORM inband kind=plane solid={} group_rec={} group_faces={} keep_rec={} keep_home={} keep_faces={} gap={gap:e} shared_edges_group={se} shared_vertices_group={sv} shared_edges_record={re} shared_vertices_record={rv}",
            solid.id,
            group.record,
            group.faces.len(),
            keep.record,
            home,
            keep.faces.len()
        );
        for (gj, other) in groups.iter().enumerate() {
            if gj == gi
                || joined.home(other.record) == group.record
                || other.facing.dot(group.facing) <= 0.0
            {
                continue;
            }
            let g = locus_gap(solid, &other.faces, &group.faces);
            let (ce, cv) = shared(solid, &group.faces, &other.faces);
            eprintln!(
                "ORM cand kind=plane solid={} group_rec={} cand_rec={} cand_home={} pos={} gap={} arm={} shared_edges={ce} shared_vertices={cv}",
                solid.id,
                group.record,
                other.record,
                joined.home(other.record),
                pos(kept, gi, ki, gj, joined.0.contains_key(&other.record)),
                g.map_or("none".to_owned(), |g| format!("{g:e}")),
                arm(file, g)
            );
        }
    }

    pub(super) fn round_inband(
        solid: &SolidSpec,
        file: FileBand,
        groups: &[(u64, bool, Vec<usize>)],
        kept: &[usize],
        joined: &Joined,
        gi: usize,
        ki: usize,
        gap: f64,
    ) {
        let (record, sense, faces) = &groups[gi];
        let (keep, _, keep_faces) = &groups[ki];
        let home = joined.home(*keep);
        let (se, sv) = shared(solid, faces, keep_faces);
        let (re, rv) = shared(solid, faces, &wearing(solid, home));
        eprintln!(
            "ORM inband kind=round solid={} group_rec={record} group_faces={} keep_rec={keep} keep_home={home} keep_faces={} gap={gap:e} shared_edges_group={se} shared_vertices_group={sv} shared_edges_record={re} shared_vertices_record={rv}",
            solid.id,
            faces.len(),
            keep_faces.len()
        );
        for (gj, (other, other_sense, other_faces)) in groups.iter().enumerate() {
            let other_home = joined.home(*other);
            if gj == gi || other_home == *record || other_sense != sense {
                continue;
            }
            let (a, b) = (
                &solid.surfaces[&other_home].surface,
                &solid.surfaces[record].surface,
            );
            let g = crate::reach::Reach::of(solid, other_faces.iter().chain(faces.iter()).copied())
                .and_then(|reach| round_gap(a, b, &reach));
            let (ce, cv) = shared(solid, faces, other_faces);
            eprintln!(
                "ORM cand kind=round solid={} group_rec={record} cand_rec={other} cand_home={other_home} pos={} gap={} arm={} shared_edges={ce} shared_vertices={cv}",
                solid.id,
                pos(kept, gi, ki, gj, joined.0.contains_key(other)),
                g.map_or("none".to_owned(), |g| format!("{g:e}")),
                arm(file, g)
            );
        }
    }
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
/// metres, read over the region `reach` their faces occupy: two axes'
/// separation there ([`crate::reach::Reach::axes_apart`]), a centre's or
/// an apex's offset with an axis's tilt levered at the faces' reach from
/// it, and the difference of their radii, a cone's half-angles levered at
/// the faces' reach from its apex. It bounds the farthest a point of
/// either group's faces lies from the other surface. `None` for two kinds,
/// or two cones whose axes point opposite ways (two nappes, never one
/// locus).
fn round_gap(a: &Surface<f64>, b: &Surface<f64>, reach: &crate::reach::Reach) -> Option<f64> {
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

/// The plane's unit normal.
fn normal(surface: &Surface<f64>) -> Vec3<f64> {
    plane_of(surface).1
}

/// A plane record's origin and unit normal.
fn plane_of(surface: &Surface<f64>) -> (Point3<f64>, Vec3<f64>) {
    match *surface {
        Surface::Plane { frame } => (frame.origin(), frame.axis()),
        _ => unreachable!("only plane records are read"),
    }
}

/// The farthest a face of one group lies from the other group's plane,
/// read both ways. `None` where a carrier has no cover.
fn locus_gap(solid: &SolidSpec, kept: &[usize], faces: &[usize]) -> Option<f64> {
    let reach = |of: &[usize], plane: usize| {
        of.iter()
            .map(|&fi| face_reach(solid, fi, solid.surface(plane)))
            .try_fold(0.0_f64, |m, r| Some(m.max(r?)))
    };
    Some(reach(faces, kept[0])?.max(reach(kept, faces[0])?))
}

/// An upper bound on the farthest face `fi`'s boundary carriers lie from
/// `plane`: each edge's span read off its carrier's cover along the
/// plane's normal ([`geom::Curve3::cover_over`]). `None` where a carrier
/// has no cover.
fn face_reach(solid: &SolidSpec, fi: usize, plane: &Surface<f64>) -> Option<f64> {
    let (origin, normal) = plane_of(plane);
    let level = normal.dot(origin - Point3::origin());
    let mut reach = 0.0_f64;
    let mut any = false;
    for lp in &solid.faces[fi].loops {
        for u in &lp.uses {
            let spec = solid.edges.get(&u.edge)?;
            let cover = spec
                .carrier
                .cover_over(geom::cover::ParamWindow::new(spec.t0, spec.t1))
                .ok()?;
            let (lo, hi) = cover.range_along(normal);
            let r = (lo - level).abs().max((hi - level).abs());
            if !r.is_finite() {
                return None;
            }
            reach = reach.max(r);
            any = true;
        }
    }
    any.then_some(reach)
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

    /// Faces on the plane `z = 0`, each a unit square at `x` with its own
    /// edges, wearing the record and sense given: record `20` (earlier in
    /// the file) and `21`, both of normal `+z`.
    fn squares(faces: &[(f64, u64, bool)]) -> SolidSpec {
        let z = Vec3::new(0.0, 0.0, 1.0);
        let x = Vec3::new(1.0, 0.0, 0.0);
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), z, x),
        };
        let mut solid = SolidSpec {
            id: 1,
            faces: Vec::new(),
            edges: std::collections::BTreeMap::new(),
            vertices: std::collections::BTreeMap::new(),
            surfaces: crate::entities::records_of([(20, plane.clone()), (21, plane)]),
            band_seams: std::collections::BTreeSet::new(),
        };
        for (k, &(at, record, sense)) in faces.iter().enumerate() {
            let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
                .map(|(a, b)| Point3::new(at + a, b, 0.0));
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

    /// **A join moves every face of the joined record, facing either
    /// way.** Record `21` is worn by a face facing up and one facing
    /// down; record `20`, earlier, by one face facing one of those ways.
    /// The group of `21` facing as `20`'s face does joins it, and `21`'s
    /// other face goes with it, its sense restated so it still faces its
    /// own way: one entity's faces never part, in either order the groups
    /// are met.
    #[test]
    fn a_join_moves_every_face_of_the_joined_record() {
        let file = crate::interpret::FileBand::test(1e-6);
        for kept_up in [true, false] {
            let mut solid = squares(&[(0.0, 20, kept_up), (2.0, 21, true), (4.0, 21, false)]);
            let mut sink = Vec::new();
            one_record(&mut solid, file, &mut sink).unwrap();
            let worn: Vec<(u64, bool)> = solid.faces.iter().map(|f| (f.record, f.sense)).collect();
            assert_eq!(
                worn,
                [(20, kept_up), (20, true), (20, false)],
                "kept facing up {kept_up}: every face of 21 joins 20, each facing its own way"
            );
            assert_eq!(
                sink.len(),
                1,
                "kept facing up {kept_up}: one join reported: {sink:?}"
            );
        }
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
