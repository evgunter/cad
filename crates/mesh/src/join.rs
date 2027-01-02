//! **Where the patches join**: a side that more than one patch has as an
//! inside edge, and its split.
//!
//! What the split is for is the mesh's shape where two patches meet, not
//! its volume. Two faces that share two boundary chains can each make, as
//! an inside edge of its own triangulation, the same straight side between
//! a point of one chain and a point of the other; the joined mesh then has
//! an edge of four triangles. And two faces closer than δ can each lay
//! nothing but the points they share over one region (a cap thinner than
//! δ, a sliver), so that the two patches cover it with the same points and
//! the mesh encloses nothing there. No lane can see either alone, and no
//! lane reads anything about the faces across its edges, so both are
//! answered here, the one place every patch is in hand. A split puts a
//! point of each face's own surface into the patch; it promises no volume
//! (the class it reaches and what it measured are in the unit's own item,
//! `work/tesslane/the-mesh-cures-a-side-two-faces-can-both-make-three-ways.md`).
//!
//! - **The patch keeps its chart corners.** A lane notes, for each of
//!   its triangles with two shared corners, the chart point of every
//!   corner and which are a singular point ([`Book::push`]). A patch is a
//!   function of its face and δ, these included.
//! - **The census is the join's** ([`census`]): on shared ids, before any
//!   patch is placed. A face splits a side it has inside where the side is
//!   used past twice, and where its face and the
//!   face across both lay a triangle all of whose corners are points they
//!   share. A face whose boundary chord carries the side keeps it. Nothing
//!   is meshed again, no patch is chosen and nothing reads storage order.
//! - **The split is the face's** ([`split`]): at the foot on its own
//!   surface of the side's straight midpoint, a pure function of the face,
//!   δ and the side. A foot that is a vertex the patch already holds to
//!   f64 ([`landing`]) is refused, typed, before any side is cut: a
//!   second copy of it would be a piece on two copies of one point.
//!   Every piece it makes is held as a triangle of its face is: on the face's own certificate and, on an analytic face,
//!   its fold, typed as the lane's own refusal; and to the winding read
//!   where the face joins the mesh (`[mesh.winding]`).

use std::collections::{HashMap, HashSet};

use geom_core::Point3;
use topo::{Body, FaceKey};

use crate::boundary::{by_side, edge_key};
use crate::cert;
use crate::chart_table::ChartRow;
use crate::nurbs_cert::FaceBounds;
use crate::tessellate::PatchVertex;
use crate::types::TessellateError;

/// A side between two shared mesh ids, the lesser first
/// ([`crate::boundary::edge_key`]).
pub(crate) type Side = (u32, u32);

/// **A triangle's sides between two shared corners**, each once: the one
/// spelling of that walk, for the census and for the notes. A corner is
/// its shared id, or `None` where it is the patch's own point.
pub(crate) fn shared_sides(t: [Option<u32>; 3]) -> impl Iterator<Item = Side> {
    (0..3).filter_map(move |q| Some(edge_key(t[q]?, t[(q + 1) % 3]?)))
}

/// **A patch's chart corners**, as its splits read them: those of its
/// triangles with two shared corners on a side two of its triangles have.
/// A planar patch holds none (its split reads no chart).
#[derive(Clone, Debug, Default)]
pub(crate) struct Splits {
    noted: Vec<Noted>,
}

impl Splits {
    /// The heap the notes take.
    pub(crate) fn bytes(&self) -> usize {
        self.noted.len() * core::mem::size_of::<Noted>()
    }
}

/// One noted triangle: its index in the patch, its corners' chart points
/// and which are a singular point, in the patch's winding.
#[derive(Clone, Copy, Debug)]
struct Noted {
    tri: u32,
    uv: [[f64; 2]; 3],
    singular: [bool; 3],
}

/// What a lane notes while it emits.
#[derive(Default)]
pub(crate) struct Book {
    noted: Vec<Noted>,
}

impl Book {
    /// **Pushes a triangle onto the patch's `triangles`**, as the patch
    /// holds it, and notes its chart corners if two of its corners are
    /// shared: the note's index is the push's, so the two cannot drift.
    pub(crate) fn push(
        &mut self,
        triangles: &mut Vec<[PatchVertex; 3]>,
        ids: [PatchVertex; 3],
        uv: [[f64; 2]; 3],
        singular: [bool; 3],
    ) {
        if ids.iter().filter(|v| v.shared().is_some()).count() >= 2 {
            #[allow(clippy::cast_possible_truncation)]
            self.noted.push(Noted {
                tri: triangles.len() as u32,
                uv,
                singular,
            });
        }
        triangles.push(ids);
    }

    /// The patch's splits. Only a triangle on a side between two shared
    /// ids that two of the patch's triangles have can be split (a side one
    /// triangle has is a chord of the face's own boundary), so only those
    /// are kept.
    pub(crate) fn splits(mut self, ids: &[[PatchVertex; 3]]) -> Splits {
        let mut uses: Vec<(Side, usize)> = Vec::with_capacity(2 * self.noted.len());
        for (i, n) in self.noted.iter().enumerate() {
            let t = ids[n.tri as usize].map(PatchVertex::shared);
            uses.extend(shared_sides(t).map(|s| (s, i)));
        }
        uses.sort_unstable_by_key(|&(side, _)| side);
        let mut inside = vec![false; self.noted.len()];
        for of_side in uses.chunk_by(|a, b| a.0 == b.0) {
            if of_side.len() >= 2 {
                for &(_, i) in of_side {
                    inside[i] = true;
                }
            }
        }
        let mut inside = inside.into_iter();
        self.noted.retain(|_| inside.next() == Some(true));
        self.noted.shrink_to_fit();
        Splits { noted: self.noted }
    }
}

/// **The census** on shared ids, before any patch is placed: per face, the
/// sides it has inside (two of its triangles on the side, and no chord of
/// its own boundary along it) that it splits, in order. A face holding a
/// chord that carries a side keeps it. A face splits a side it has inside
/// where either:
///
/// - **the side is overused**: the patches use it past twice, which
///   joined is an edge of four triangles; or
/// - **the pair trigger**: the side is a side of one of the face's
///   triangles all of whose corners are chord points the face F shares
///   with one face G (an end of a chord segment of an edge whose two faces
///   are F and G), and G has such a triangle toward F. Then F and G both
///   lay, over some region, only points they share, and their patches
///   can cover it with the same points (a cap thinner than δ against its
///   plane). It reads nothing of G but shared ids and the corners of its
///   patch's triangles, and no ε.
///
/// `faces` are the patches' faces with each triangle's corners as shared
/// ids (`None` for a point of the patch's own); `chords` each chord
/// segment's side with the two faces of the edge carrying it.
///
/// # Errors
///
/// [`TessellateError::Triangulation`] for the first face in `faces` that
/// uses a side between two shared ids more than twice. One chart edge is
/// used at most twice: inside, one triangle on each side of it; on its
/// boundary, once per traversal of the edge whose chord carries it, and a
/// face traverses an edge at most twice (a seam). But the census counts id
/// pairs, and one id pair can be two chart edges where both ends have two
/// chart copies, a seam's: a triangulation that lays a side between two
/// seam points' far copies uses that pair past twice with no fold of its
/// own. Nothing here shows a valid body cannot reach that, so the face
/// refuses, typed, as one whose triangulation cannot be joined, rather
/// than reaching `tessellate::joined`'s check, which reports a lane's own
/// bug.
pub(crate) fn census(
    faces: &[(FaceKey, Vec<[Option<u32>; 3]>)],
    chords: &[(Side, [FaceKey; 2])],
) -> Result<HashMap<FaceKey, Vec<Side>>, TessellateError> {
    // Every use of a side between two shared ids, by its face's place in
    // `faces`: in side order, a side's uses together and a face's within
    // them.
    let mut uses: Vec<(Side, usize)> = Vec::new();
    for (i, (_, triangles)) in faces.iter().enumerate() {
        for &t in triangles {
            uses.extend(shared_sides(t).map(|s| (s, i)));
        }
    }
    let uses = by_side(uses);
    let past = uses
        .chunk_by(|a, b| a == b)
        .filter(|of_one_face| of_one_face.len() > 2)
        .map(|of_one_face| of_one_face[0].1)
        .min();
    if let Some(i) = past {
        return Err(TessellateError::Triangulation { face: faces[i].0 });
    }
    // The sides to split, each beside its face: every side a face uses
    // twice that a rule below names, a side its own chord carries among
    // them until the end.
    let mut wanted: Vec<(usize, Side)> = Vec::new();
    // Wants each side of a stretch of `uses` that a face uses exactly twice.
    let mut want_used_twice = |stretch: &[(Side, usize)]| {
        for of_one_face in stretch.chunk_by(|a, b| a == b) {
            if let [(s, i), _] = *of_one_face {
                wanted.push((i, s));
            }
        }
    };
    for of_side in uses.chunk_by(|a, b| a.0 == b.0) {
        if crate::validate::EdgeUses::past(of_side.len()) {
            want_used_twice(of_side);
        }
    }
    for (i, t) in paired(faces, chords) {
        for s in shared_sides(t.map(Some)) {
            let from = uses.partition_point(|&u| u < (s, i));
            let to = from + uses[from..].partition_point(|&u| u == (s, i));
            want_used_twice(&uses[from..to]);
        }
    }
    #[cfg(test)]
    if tests::FORCED.with(core::cell::Cell::get) {
        // Rows through `split` on every lane: every side every face has
        // inside is split, as if every face across made it.
        want_used_twice(&uses);
    }
    let mut split: HashMap<FaceKey, Vec<Side>> = HashMap::new();
    if wanted.is_empty() {
        return Ok(split);
    }
    // In mesh-id order, which the ids' minting order makes a function of
    // the body and δ (D9), not of storage: a triangle with two sides split
    // takes its diagonal from this order.
    wanted.sort_unstable();
    wanted.dedup();
    let carried: HashSet<(Side, FaceKey)> = chords
        .iter()
        .flat_map(|&(s, holders)| holders.map(|f| (s, f)))
        .collect();
    for (i, s) in wanted {
        let face = faces[i].0;
        if !carried.contains(&(s, face)) {
            split.entry(face).or_default().push(s);
        }
    }
    Ok(split)
}

/// **The pair trigger's triangles** ([`census`]), each beside its face's
/// place in `faces`: face F's triangles all of whose corners are chord
/// points F shares with one face G, where G has such a triangle toward F.
/// A pair of faces' triangles stand together, in no order past that.
fn paired(
    faces: &[(FaceKey, Vec<[Option<u32>; 3]>)],
    chords: &[(Side, [FaceKey; 2])],
) -> Vec<(usize, [u32; 3])> {
    // Each shared id's faces across: the two faces, the lesser key first,
    // of every edge of two faces with a chord segment it is an end of.
    let ids = chords.iter().map(|&((_, b), _)| b as usize + 1).max();
    let mut across: Vec<Vec<[FaceKey; 2]>> = vec![Vec::new(); ids.unwrap_or(0)];
    for &((a, b), [f, g]) in chords {
        if f != g {
            let pair = [f.min(g), f.max(g)];
            for id in [a, b] {
                let pairs = &mut across[id as usize];
                if !pairs.contains(&pair) {
                    pairs.push(pair);
                }
            }
        }
    }
    let at = |id: u32| across.get(id as usize).map_or(&[][..], Vec::as_slice);
    let mut toward = Vec::new();
    for (i, (face, triangles)) in faces.iter().enumerate() {
        for &t in triangles {
            let [Some(a), Some(b), Some(c)] = t else {
                continue;
            };
            for pair in at(a) {
                if pair.contains(face) && at(b).contains(pair) && at(c).contains(pair) {
                    toward.push((*pair, i, [a, b, c]));
                }
            }
        }
    }
    toward.sort_unstable_by_key(|&(pair, ..)| pair);
    toward
        .chunk_by(|x, y| x.0 == y.0)
        .filter(|of_pair| of_pair.iter().any(|&(_, i, _)| i != of_pair[0].1))
        .flatten()
        .map(|&(_, i, t)| (i, t))
        .collect()
}

/// One corner of a triangle the split reads: its mesh id, its chart point
/// and whether that is a singular point. A corner is one value, so its
/// chart point cannot be paired with another corner's id or flag; the
/// only order a triangle's three corners have is its winding.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Corner {
    id: u32,
    uv: [f64; 2],
    singular: bool,
}

/// A piece as [`held`] reads it: each corner's point, chart point and
/// singular flag together, in the piece's winding.
type Piece = [(Point3<f64>, [f64; 2], bool); 3];

/// What [`split`] reads of the run: the body, the chord pass's spline
/// cell tables and δ.
pub(crate) struct Run<'a> {
    pub(crate) body: &'a Body<f64>,
    pub(crate) bounds: &'a FaceBounds,
    pub(crate) delta: f64,
}

/// **Splits `sides` in a placed patch**, in order: each at the point of
/// the face's surface [`point_at`] names, appended to `positions`, and each
/// of the two triangles on it made two, wound as it was. A triangle with
/// two sides split is split twice. Then every piece is held as a triangle
/// of its face is ([`held`]).
///
/// Every side's point is read against the vertices the patch holds
/// ([`landing`]) before any side is cut, so the answer does not turn on
/// the order the sides come in. A point that is a held vertex is refused:
/// no face that reads folds on its own triangles reaches it (the triangle
/// that would hold it reads as a fold first, and the fold's cure re-lays
/// the face). No body was found that does: none in a census of 300 cells
/// beside a sphere's pole, and none at a cone's apex, where it was sought
/// (`work/tesslane/a-split-point-on-its-own-triangles-apex-refuses-where-a-cure-is-possible.md`).
///
/// On a plane the foot of a side's straight midpoint is that midpoint, and
/// a piece lies in its triangle's plane, inside it: it can neither fold
/// nor leave a surface it has no certificate against, so nothing is read.
///
/// # Errors
///
/// [`TessellateError::Triangulation`] where a side's split point is a
/// vertex the patch holds ([`landing`]), before any side is cut; the
/// face's refusal where a piece fails: [`TessellateError::FoldedTriangle`],
/// then the certificate's ([`cert::FaceVerdict::refusal`]).
pub(crate) fn split(
    face: FaceKey,
    sides: &[Side],
    splits: &Splits,
    run: &Run<'_>,
    positions: &mut Vec<Point3<f64>>,
    triangles: &mut Vec<[u32; 3]>,
) -> Result<(), TessellateError> {
    let (Ok(surface), Some(sense)) = (
        run.bounds.surface(run.body, face),
        run.body.get_face(face).map(|f| f.sense),
    ) else {
        unreachable!("face {face:?}: its lane meshed it, so the body holds it and its surface");
    };
    if matches!(surface, geom::Surface::Plane { .. }) {
        for &(a, b) in sides {
            let mid = straight_midpoint(positions[a as usize], positions[b as usize]);
            cut(face, (a, b), positions, mid, triangles, |_, _| {});
        }
        return Ok(());
    }
    let Ok(row) = ChartRow::of(run.body, face, surface, run.bounds) else {
        unreachable!("face {face:?}: its lane read this chart row and meshed the face");
    };
    // Each triangle's corners where noted, and whether it is a piece.
    let mut charts: Vec<Option<[Corner; 3]>> = vec![None; triangles.len()];
    for n in &splits.noted {
        let t = triangles[n.tri as usize];
        charts[n.tri as usize] = Some(core::array::from_fn(|q| Corner {
            id: t[q],
            uv: n.uv[q],
            singular: n.singular[q],
        }));
    }
    let mut pieces = vec![false; triangles.len()];
    // One side: with `read_only`, whether its point is a vertex the patch
    // holds (`landing`), refused if it is; else split at its point.
    let mut step = |(a, b): Side, read_only: bool| -> Result<(), TessellateError> {
        // The side's two triangles, as the census counted them: one scan
        // of the patch per side (and `cut` scans it again), so sides times
        // triangles. Measured, not guarded: on the crossing rods at δ 0.1,
        // the fixture the split adds most to, the census and the split
        // together take 1.1 % of the meshing call (an unoptimized build,
        // 512 triangles), so the scan is not indexed.
        let on: Vec<usize> = on_side(triangles, (a, b)).iter().map(|&(i, _)| i).collect();
        let [one, two] = on[..] else {
            unreachable!(
                "face {face:?}: the census splits side {:?}, which two of its triangles have, and {} have it",
                (a, b),
                on.len()
            );
        };
        // The side's ends' chart points, as a triangle on it holds them.
        let ends = |i: usize| {
            let Some(corners) = charts[i] else {
                unreachable!(
                    "face {face:?}: a triangle on split side {:?} has two shared corners on a \
                     side two of its triangles have, and its lane notes every such triangle",
                    (a, b)
                );
            };
            [a, b].map(|id| {
                let Some(c) = corners.iter().find(|c| c.id == id) else {
                    unreachable!(
                        "face {face:?}: a triangle on side {:?} has both its ends",
                        (a, b)
                    );
                };
                (c.uv, c.singular)
            })
        };
        // An end at a singular point is one end whatever `u` its copies
        // carry (the lane holds a pole or an apex once at each side that
        // meets it); any other end is one chart point in both triangles. Two
        // triangles holding a regular end at two chart points would be the
        // two sides of a seam, whose chord is the face's own boundary: the
        // census never splits a side its face's chord carries.
        let same = |(p, sp): ([f64; 2], bool), (q, sq): ([f64; 2], bool)| {
            (sp && sq) || (!sp && !sq && p.map(f64::to_bits) == q.map(f64::to_bits))
        };
        let ([ea, eb], [fa, fb]) = (ends(one), ends(two));
        if !(same(ea, fa) && same(eb, fb)) {
            unreachable!(
                "face {face:?}: its two triangles on side {:?} hold an end at two chart points, \
                 a seam's boundary chord, which a face holding that chord keeps",
                (a, b)
            );
        }
        let m = point_at(
            surface,
            (positions[a as usize], positions[b as usize]),
            ea,
            eb,
        );
        let point = row.point(surface, (m[0], m[1]));
        if read_only {
            return match landing(face, (a, b), positions, triangles, point)? {
                Some(_) => Err(TessellateError::Triangulation { face }),
                None => Ok(()),
            };
        }
        #[allow(clippy::cast_possible_truncation)]
        let mid = Corner {
            id: positions.len() as u32,
            uv: m,
            singular: false,
        };
        cut(face, (a, b), positions, point, triangles, |i, q| {
            let Some(c) = charts[i] else {
                unreachable!(
                    "face {face:?}: a triangle on side {:?} is noted, read above",
                    (a, b)
                );
            };
            let (x, y, z) = (c[q], c[(q + 1) % 3], c[(q + 2) % 3]);
            // `cut` keeps the half on the side's first end at the
            // triangle's index and appends the other, in the order met.
            charts[i] = Some([x, mid, z]);
            pieces[i] = true;
            charts.push(Some([mid, y, z]));
            pieces.push(true);
        });
        Ok(())
    };
    // Every side is read before any is cut, so the answer cannot turn on
    // the order the sides come in: a cut moves the apex of the triangles it
    // cuts to its own point.
    for &side in sides {
        step(side, true)?;
    }
    for &side in sides {
        step(side, false)?;
    }
    let made = triangles
        .iter()
        .enumerate()
        .filter(|&(i, _)| pieces[i])
        .map(|(i, t)| {
            let Some(corners) = charts[i] else {
                unreachable!("face {face:?}: every piece has its chart corners");
            };
            if corners.map(|c| c.id) != *t {
                unreachable!(
                    "face {face:?}: a piece's corners are its triangle's, in its order, as `cut` \
                     makes both"
                );
            }
            #[cfg(test)]
            tests::MADE.with(|n| n.set(n.get() + 1));
            corners.map(|c| (positions[c.id as usize], c.uv, c.singular))
        });
    // Every analytic face's pieces are fold-read. A spline face's are held to its certificate
    // alone, as the spline arm holds its own triangles: that arm reads no
    // fold either (its winding census is the analytic arms'), so a split
    // piece there is held to what every other triangle of its face is.
    let folded = |normal, tri, singular| match &row {
        ChartRow::Analytic(analytic) => analytic.folded(sense, normal, tri, singular),
        ChartRow::Spline { .. } => false,
    };
    held(face, made, &row, &folded, run)
}

/// **The pieces of a split, read as their face's lane reads a triangle**:
/// each on the face's certificate (`row`), and wound with the face where
/// `folded` reads a fold ([`crate::validate::folded`]).
///
/// The certificate reads a piece's corners as a set: a cylinder's or
/// sphere's its three points, a cone's each chart point with its own
/// singular flag (`cert::cert_cone` takes every side once and the
/// orientation term's absolute value), a torus's or spline's their chart
/// box. So the one order a piece has, its corners' winding, is the fold
/// read's, and each corner travels as one value ([`Corner`], [`Piece`]):
/// a chart point cannot be handed over with another corner's flag, and two
/// corners swapped whole are a piece wound against its face.
///
/// # Errors
///
/// The face's refusal: [`TessellateError::FoldedTriangle`], then the
/// certificate's ([`cert::FaceVerdict::refusal`]).
fn held(
    face: FaceKey,
    pieces: impl Iterator<Item = Piece>,
    row: &ChartRow<'_>,
    folded: &dyn Fn(geom_core::Vec3<f64>, [Point3<f64>; 3], [bool; 3]) -> bool,
    run: &Run<'_>,
) -> Result<(), TessellateError> {
    let mut verdict = cert::FaceVerdict::new();
    let mut a_fold = false;
    for piece in pieces {
        let (tri, uv, singular) = (piece.map(|c| c.0), piece.map(|c| c.1), piece.map(|c| c.2));
        #[cfg(test)]
        tests::HELD.with(|n| n.set(n.get() + 1));
        verdict.read(row.cert(tri, uv, singular), run.delta);
        let normal = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
        a_fold |= folded(normal, tri, singular);
    }
    if a_fold {
        return Err(TessellateError::FoldedTriangle { face });
    }
    verdict.refusal(face, run.delta)
}

/// **The chart point a side is split at**: the foot on the face's surface
/// of the side's straight midpoint (`geom::Surface::foot`), read back to
/// the chart on the copy nearest the side's chart midpoint. One rule on
/// every analytic surface the foot has a closed form on: cylinder, cone,
/// sphere, ring torus.
///
/// - **At a singular end** (a cone's apex, a sphere's pole) the side runs
///   along a straight generator or a meridian great circle, and its foot
///   is the point on it at half the other end's slant or latitude: the
///   chart midpoint with the other end's `u` (a singular point has no
///   azimuth, `crate::chart_table`).
/// - **The copy, and the range it needs.** The foot's angles are read
///   modulo a turn, and the copy nearest the chart midpoint is the foot's
///   own while the side spans under half a turn in each angle: the foot of
///   a chord's midpoint then lies, in `u`, between the chord's ends, within
///   half a turn of their mean. The rectangle and walked lanes lay no side
///   wider than a quarter turn (`sizing::MAX_ANGULAR_TURNS` bounds every
///   angular count's pieces), but the chart lane's triangulation is
///   bounded by its certificate and fold reads, not by a width, so the
///   range is a test here, not a premise: a side whose regular ends are
///   half a turn or more apart in `u` (or, on a torus, in `v`) keeps the
///   chart midpoint. On a torus the range in `u` is not enough: wide in
///   `u`, a chord's midpoint can cross the tube's centre circle, and its
///   foot is then on the tube's far side, another point of the surface and
///   not another copy (ends at `v` 0.3 and 0.5, 3 rad apart in `u`, have
///   their foot near `v` 3). So a torus side keeps the chart midpoint where
///   its foot is a quarter turn or more round the tube from either end. The
///   ends of a cone face's side lie on one nappe (a face bounds one nappe,
///   `geom::Surface::Cone`), and so does the foot of their midpoint.
/// - **The face's region.** Nothing places the foot inside the face's
///   region: the side is inside the patch, and the foot is within its
///   sag of the side, but a trim that comes nearer the side than that (a
///   notch beside it) leaves the foot outside. The pieces are then read
///   as every piece is ([`held`]): one wound against the face refuses
///   `FoldedTriangle`, one off the surface past δ the certificate's
///   refusal; a piece that does neither is meshed, over the trim, and no
///   check of the join reads that.
/// - **On a spheroid, the ray's point and not the foot**: the chart reads
///   the surface point on the midpoint's ray from the centre, which is
///   the sphere's foot under the stretch the spheroid is of it. It is not
///   the nearest point, and a stretch keeps no angle, so a piece can wind
///   against a spheroid where the sphere's does not, and its face then
///   refuses `FoldedTriangle`
///   (`work/tesslane/a-forced-split-on-a-long-spheroid-can-refuse-as-folded.md`).
/// - **By surface kind, the chart midpoint**: a spindle sheet and a spline
///   or fitted face have no foot in closed form, and keep it. So does a
///   side whose midpoint has no single foot, on a cylinder's, cone's or
///   torus's axis, at a sphere's centre or on a torus's tube circle:
///   there a whole circle of the surface is the foot alike, and the chart
///   midpoint's point is on it for every kind but the cone.
///
/// Measured over every side the `mesh` suite's patches could split, at
/// the default ε (the unit's item and the filed row on pieces that would
/// fold): the foot folds no piece on a cone or sphere, where the chart
/// midpoint folded 697 and 83; 16 against 46 on a torus; the same 6 on a
/// cylinder, where the two are one point. Measured, not guarded here.
fn point_at(
    surface: &geom::Surface<f64>,
    (pa, pb): (Point3<f64>, Point3<f64>),
    (a, sa): ([f64; 2], bool),
    (b, sb): ([f64; 2], bool),
) -> [f64; 2] {
    use geom::Surface;
    use geom_core::Real;
    let chart = [
        match (sa, sb) {
            (true, false) => b[0],
            (false, true) => a[0],
            _ => 0.5 * (a[0] + b[0]),
        },
        0.5 * (a[1] + b[1]),
    ];
    let mid = straight_midpoint(pa, pb);
    let foot = match surface {
        Surface::Cylinder { .. }
        | Surface::Cone(_)
        | Surface::Sphere { .. }
        | Surface::Torus { .. } => surface.foot(mid),
        // The point its ray from the centre reads, which has none there.
        Surface::Spheroid { frame, .. } => ((mid - frame.origin()).norm() > 0.0).then_some(mid),
        _ => None,
    };
    let (Some(foot), Some(frame)) = (foot, surface.frame()) else {
        return chart;
    };
    let turn = geom_core::period::Period::<f64>::angle().length();
    let copy = |x: f64, to: f64| x + turn * ((to - x) / turn).round();
    let d = foot - frame.origin();
    let (x, y, h) = (
        d.dot(frame.u_ref()),
        d.dot(frame.v_ref()),
        d.dot(frame.axis()),
    );
    let rho = Real::sqrt(x.powi(2) + y.powi(2));
    // The range (above): ends half a turn apart in an angle have no copy
    // of the foot that is theirs.
    let half = 0.5 * turn;
    if !sa && !sb && (a[0] - b[0]).abs() >= half {
        return chart;
    }
    match *surface {
        // atan2: chart — the chart's own closed form
        Surface::Cylinder { .. } => [copy(Real::atan2(y, x), chart[0]), h],
        Surface::Cone(cone) => {
            // The mirror nappe runs along −radial(u).
            let nappe = if cone.radius_at(h) < 0.0 { -1.0 } else { 1.0 };
            let (sin, cos) = cone.slope().sin_cos();
            let v = h * cos + (nappe * rho - cone.radius()) * sin;
            // atan2: chart — the chart's own closed form
            [copy(Real::atan2(nappe * y, nappe * x), chart[0]), v]
        }
        // atan2: chart — the chart's own closed form
        Surface::Sphere { .. } => [copy(Real::atan2(y, x), chart[0]), Real::atan2(h, rho)],
        // atan2: chart — the chart's own closed form
        Surface::Spheroid { radii, .. } => [
            copy(Real::atan2(y, x), chart[0]),
            Real::atan2(h / radii.polar_radius(), rho / radii.equatorial_radius()),
        ],
        Surface::Torus { ring, .. } => {
            // atan2: chart — the chart's own closed form
            let v = copy(Real::atan2(h, rho - ring.major_radius()), chart[1]);
            let quarter = 0.25 * turn;
            if (a[1] - b[1]).abs() >= half
                || (v - a[1]).abs() >= quarter
                || (v - b[1]).abs() >= quarter
            {
                return chart;
            }
            // atan2: chart — the chart's own closed form
            [copy(Real::atan2(y, x), chart[0]), v]
        }
        _ => chart,
    }
}

/// A side's straight midpoint: on a plane its split point, on a curved
/// face the point whose foot is ([`point_at`]).
fn straight_midpoint(pa: Point3<f64>, pb: Point3<f64>) -> Point3<f64> {
    Point3::new(
        0.5 * (pa.x + pb.x),
        0.5 * (pa.y + pb.y),
        0.5 * (pa.z + pb.z),
    )
}

/// **The vertex the patch holds that a side's split point lands on**,
/// which [`split`] refuses: the apex of one of the side's two triangles
/// where a half of that
/// triangle on `point` is one whose winding f64 cannot read
/// (`validate::resolved_normal`, the read the face joins the mesh by):
/// `point` is then that apex to the rounding of its coordinates, and a
/// second copy of it would be a piece on two copies of one point. `None`
/// where every half the split makes can be wound.
///
/// That read takes no ε, so whether a side's point is its apex is a
/// function of the patch alone, as the rest of the split is. Symmetry is
/// what puts an apex at the foot: a side across a sphere's pole whose
/// third corner is the pole; at a regular vertex, a triangle whose apex
/// is the foot, standing across its surface's normal.
///
/// "Is `point` this vertex" is asked two ways. For a corner of the side's
/// triangles it is the winding read on the halves the split would make,
/// the read that would refuse them. Any other held vertex is on no
/// piece, so no winding read reaches it, and it is asked by distance,
/// against the rounding allowance at their scale.
///
/// # Errors
///
/// [`TessellateError::Triangulation`] where halves of both triangles
/// cannot be wound, or where `point` is within the rounding allowance of
/// a vertex the patch holds that is no corner of the side's triangles:
/// the face's triangulation cannot be joined there. The one way known
/// into it is a side cut first taking an apex that a later side's point
/// is out of that side's triangles, which [`split`] forestalls by reading
/// every side before it cuts any.
fn landing(
    face: FaceKey,
    (a, b): Side,
    positions: &[Point3<f64>],
    triangles: &[[u32; 3]],
    point: Point3<f64>,
) -> Result<Option<u32>, TessellateError> {
    let at = |i: u32| positions[i as usize];
    let mut corners = vec![a, b];
    let mut apexes = Vec::new();
    for (i, q) in on_side(triangles, (a, b)) {
        let t = triangles[i];
        let (x, y, z) = (t[q], t[(q + 1) % 3], t[(q + 2) % 3]);
        corners.push(z);
        let unwound = |tri: [Point3<f64>; 3]| crate::validate::resolved_normal(tri).is_err();
        if unwound([at(x), point, at(z)]) || unwound([point, at(y), at(z)]) {
            apexes.push(z);
        }
    }
    let stray = triangles.iter().flatten().any(|&h| {
        !corners.contains(&h)
            && (at(h) - point).norm()
                <= crate::validate::rounding_allowance(crate::validate::coordinate_scale([
                    at(h),
                    point,
                    point,
                ]))
    });
    match apexes[..] {
        _ if stray => Err(TessellateError::Triangulation { face }),
        [] => Ok(None),
        [z] => Ok(Some(z)),
        _ => Err(TessellateError::Triangulation { face }),
    }
}

/// **The triangles on side `(a, b)`**: each one's index and the index in
/// it of the corner the side starts at, in the triangle's winding.
fn on_side(triangles: &[[u32; 3]], (a, b): Side) -> Vec<(usize, usize)> {
    triangles
        .iter()
        .enumerate()
        .filter_map(|(i, t)| {
            Some((
                i,
                (0..3).find(|&q| edge_key(t[q], t[(q + 1) % 3]) == (a, b))?,
            ))
        })
        .collect()
}

/// Appends `point` and makes each of the two triangles on side `(a, b)`
/// two: the half on `a` at the triangle's index, the half on `b` appended,
/// both wound as it was. `each` is told each triangle cut and the index of
/// the side's first corner in it, before the cut.
fn cut(
    face: FaceKey,
    (a, b): Side,
    positions: &mut Vec<Point3<f64>>,
    point: Point3<f64>,
    triangles: &mut Vec<[u32; 3]>,
    mut each: impl FnMut(usize, usize),
) {
    #[allow(clippy::cast_possible_truncation)]
    let m = positions.len() as u32;
    positions.push(point);
    let on = on_side(triangles, (a, b));
    for &(i, q) in &on {
        let t = triangles[i];
        let (x, y, z) = (t[q], t[(q + 1) % 3], t[(q + 2) % 3]);
        each(i, q);
        triangles[i] = [x, m, z];
        triangles.push([m, y, z]);
    }
    let on = on.len();
    if on != 2 {
        unreachable!(
            "face {face:?}: the census splits side {:?}, which two of its triangles have, and {on} have it",
            (a, b)
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom::Surface;
    use geom_core::{Point3, Tol, Vec3};

    use super::{Run, census, held, point_at};
    use crate::boundary::edge_key as side;
    use crate::chart_table::ChartRow;
    use crate::nurbs_cert::FaceBounds;
    use crate::types::TessellateError;

    std::thread_local! {
        /// Whether the census splits every side a face has inside
        /// (the rows through `split` on every lane).
        pub(super) static FORCED: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
        /// The pieces `held` has read on this thread.
        pub(super) static HELD: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
        /// The pieces `split` has made on a curved face, on this thread.
        pub(super) static MADE: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
    }

    fn frame() -> geom::Frame<f64> {
        geom::Frame::new(
            Point3::new(0.2, -0.1, 0.3),
            Vec3::new(0.0, 0.6, 0.8),
            Vec3::new(1.0, 0.0, 0.0),
        )
    }

    /// **A side past `point_at`'s range keeps the chart midpoint.** A
    /// sphere side whose ends are 3.2 rad apart in `u` (half a turn or more:
    /// no copy of the foot is the side's), and a torus side 3 rad wide in
    /// `u` between `v` 0.3 and 0.5, whose midpoint crosses the tube's centre
    /// circle and whose foot is on the tube's far side, near `v` 3, and one
    /// 2 rad wide whose midpoint is inside the hole. The same
    /// torus side 0.5 rad wide takes its foot, between its ends in `v`.
    #[test]
    fn a_side_past_its_range_keeps_the_chart_midpoint() {
        let sphere = Surface::Sphere {
            frame: frame(),
            radius: geom::Radius::fixture(1.5, Tol::witness()),
        };
        let torus = Surface::Torus {
            frame: frame(),
            ring: geom::RingTorus::fixture(2.0, 0.5, Tol::witness()),
        };
        let at = |surface: &Surface<f64>, a: [f64; 2], b: [f64; 2]| {
            let (pa, pb) = (surface.eval(a[0], a[1]), surface.eval(b[0], b[1]));
            point_at(surface, (pa, pb), (a, false), (b, false))
        };
        let chart = |a: [f64; 2], b: [f64; 2]| [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])];
        for (surface, a, b) in [
            (&sphere, [0.0, 0.3], [3.2, 0.3]),
            (&torus, [0.0, 0.3], [3.0, 0.5]),
            (&torus, [1.0, 1.1], [3.0, 0.3]),
        ] {
            let m = at(surface, a, b);
            assert!(
                m.map(f64::to_bits) == chart(a, b).map(f64::to_bits),
                "{surface:?}, {a:?} to {b:?}: past the range, the chart midpoint, got {m:?}"
            );
        }
        let (a, b) = ([0.0, 0.3], [0.5, 0.5]);
        let m = at(&torus, a, b);
        assert!(
            m.map(f64::to_bits) != chart(a, b).map(f64::to_bits) && (0.3..=0.5).contains(&m[1]),
            "within the range the torus side takes its foot, between its ends in v: {m:?}"
        );
    }

    /// **A side splits at the foot of its straight midpoint, read back to
    /// the chart on the copy nearest its chart midpoint.** On a cylinder,
    /// cones of half-angle 0.1 to 1.2 on either nappe and held at the apex
    /// or at a circle, a sphere and a ring
    /// torus, sides up to a third of a turn wide and across the seam
    /// (`u` past a turn): the split point is on the surface, nearer the
    /// straight midpoint than the chart midpoint's point is (or as near),
    /// its `u` between the ends'. From a cone's apex or a sphere's pole:
    /// the other end's `u` at half its slant or latitude, which is that
    /// side's foot. A spindle sheet keeps the chart midpoint.
    #[test]
    fn a_side_splits_at_the_foot_of_its_straight_midpoint() {
        let mut surfaces = vec![
            Surface::Cylinder {
                frame: frame(),
                radius: geom::Radius::fixture(2.0, Tol::witness()),
            },
            Surface::Sphere {
                frame: frame(),
                radius: geom::Radius::fixture(1.5, Tol::witness()),
            },
            Surface::Torus {
                frame: frame(),
                ring: geom::RingTorus::fixture(2.0, 0.5, Tol::witness()),
            },
        ];
        for half_angle in [0.1, 0.5, 1.2] {
            let slope = geom::ConeSlope::fixture_half_angle(half_angle);
            let radius = geom::Radius::fixture(2.0, Tol::witness());
            surfaces.push(Surface::Cone(geom::Cone::at_apex(frame(), slope)));
            surfaces.push(Surface::Cone(geom::Cone::at_circle(frame(), radius, slope)));
        }
        for surface in &surfaces {
            let nappes: &[f64] = if matches!(surface, Surface::Cone(_)) {
                &[1.0, -1.0]
            } else {
                &[1.0]
            };
            for &nappe in nappes {
                for (a, b) in [
                    ([0.1, 0.4], [0.9, 1.0]),
                    ([5.9, 0.4], [6.6, 0.5]),
                    ([1.0, 1.1], [3.0, 0.3]),
                ] {
                    // On this torus a side 2 rad wide in `u` has its
                    // midpoint inside the hole, and its foot on the tube's
                    // far side: past the range, the next row's.
                    if matches!(surface, Surface::Torus { .. }) && b[0] - a[0] > 1.0 {
                        continue;
                    }
                    let (a, b) = ([a[0], nappe * a[1]], [b[0], nappe * b[1]]);
                    let (pa, pb) = (surface.eval(a[0], a[1]), surface.eval(b[0], b[1]));
                    let m = point_at(surface, (pa, pb), (a, false), (b, false));
                    let mid = Point3::new(
                        0.5 * (pa.x + pb.x),
                        0.5 * (pa.y + pb.y),
                        0.5 * (pa.z + pb.z),
                    );
                    let at = surface.eval(m[0], m[1]);
                    let chart = surface.eval(0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1]));
                    let foot = surface.foot(mid).unwrap();
                    assert!(
                        (at - foot).norm() < 1e-12,
                        "{surface:?}, {a:?} to {b:?}: {m:?} is {:e} off the foot",
                        (at - foot).norm()
                    );
                    assert!(
                        (at - mid).norm() <= (chart - mid).norm() + 1e-12,
                        "{surface:?}: the foot is no farther than the chart midpoint's point"
                    );
                    assert!(
                        (a[0].min(b[0])..=a[0].max(b[0])).contains(&m[0]),
                        "{surface:?}: u {} between the ends'",
                        m[0]
                    );
                }
            }
            let (apex, end) = match surface {
                Surface::Cone(cone) => ([7.0, cone.apex_v()], [0.5, 2.0]),
                Surface::Sphere { .. } => ([7.0, core::f64::consts::FRAC_PI_2], [0.5, 0.3]),
                _ => continue,
            };
            let (pa, pb) = (surface.eval(apex[0], apex[1]), surface.eval(end[0], end[1]));
            let m = point_at(surface, (pa, pb), (apex, true), (end, false));
            assert!(
                (m[0] - 0.5).abs() < 1e-12 && (m[1] - 0.5 * (apex[1] + end[1])).abs() < 1e-12,
                "{surface:?}: from the singular point, the other end's u at half its slant or latitude: {m:?}"
            );
        }
        let spindle = Surface::Spindle {
            frame: frame(),
            sheet: geom::SpindleSheet::fixture(0.4, 1.0, Tol::witness()),
        };
        let (a, b) = ([0.1, 0.4], [0.9, 1.0]);
        let ends = (spindle.eval(a[0], a[1]), spindle.eval(b[0], b[1]));
        assert_eq!(
            point_at(&spindle, ends, (a, false), (b, false)),
            [0.5, 0.7],
            "a spindle sheet keeps its chart midpoint"
        );
    }

    /// **A spheroid's side splits where the sphere's does** that it is a
    /// stretch of: between the same two chart points, a pole among them,
    /// prolate and oblate to 10:1.
    #[test]
    fn a_spheroids_side_splits_where_its_spheres_does() {
        let tol = Tol::witness();
        let sphere = Surface::Sphere {
            frame: frame(),
            radius: geom::Radius::fixture(1.0, tol),
        };
        let pole = [7.0, core::f64::consts::FRAC_PI_2];
        for (a, c) in [(1.0, 10.0), (10.0, 1.0), (0.3, 0.3)] {
            let spheroid = Surface::Spheroid {
                frame: frame(),
                radii: geom::SpheroidRadii::fixture(a, c, tol),
            };
            for (from, to, at_pole) in [
                ([0.1, 0.4], [0.9, 1.0], false),
                ([5.9, -0.4], [6.6, 0.5], false),
                ([1.0, 1.1], [3.0, 0.3], false),
                (pole, [0.5, 0.3], true),
            ] {
                let split = |s: &Surface<f64>| {
                    let ends = (s.eval(from[0], from[1]), s.eval(to[0], to[1]));
                    point_at(s, ends, (from, at_pole), (to, false))
                };
                let (got, want) = (split(&spheroid), split(&sphere));
                assert!(
                    (got[0] - want[0]).abs() < 1e-12 && (got[1] - want[1]).abs() < 1e-12,
                    "a {a} c {c}, {from:?} to {to:?}: {got:?} against {want:?}"
                );
            }
        }
    }

    /// **A forced split of a long spheroid's zone refuses as folded**, where
    /// its sphere's meshes: latitudes −0.5 to 0.9 over 2 rad, with every
    /// inside side split ([`FORCED`]), at radii 1:1 and 1:10. No body has
    /// been found that does so unforced
    /// (`work/tesslane/a-forced-split-on-a-long-spheroid-can-refuse-as-folded.md`).
    #[test]
    fn a_forced_split_of_a_long_spheroids_zone_refuses_as_folded() {
        let turn = sweep::Revolution::Partial(2.0);
        let tol = Tol::witness();
        for part in [0.3, 0.1, 0.03] {
            for (ratio, folds) in [(1.0, false), (10.0, true)] {
                let radii = (1.0, ratio);
                let zone = sweep::test_support::spheroid_zone::<f64>(radii, (-0.5, 0.9), turn, tol);
                let body = topo::test_support::finished("the zone", zone, tol);
                FORCED.with(|f| f.set(true));
                let got = crate::tessellate(&body, part, tol);
                FORCED.with(|f| f.set(false));
                match got {
                    Ok(mesh) => {
                        assert!(!folds, "ratio {ratio}, δ {part}: meshes");
                        assert_eq!(crate::validate::check_mesh(&mesh), Ok(()));
                    }
                    Err(e) => assert!(
                        folds && matches!(e, TessellateError::FoldedTriangle { .. }),
                        "ratio {ratio}, δ {part}: {e:?}"
                    ),
                }
            }
        }
    }

    /// **`held` alone, the unit row it is**: a piece handed straight to it
    /// (the rows through `split` are `tests/split_rulings.rs`'s). The rod
    /// sliver's cylinder face (`trimmed::tests::a_rod_sliver`), its chart
    /// row, and one piece spanning a third of a radian of the rod: within δ
    /// 0.1 it passes; at δ 10⁻⁶ it refuses `CertificateExceeded`; wound
    /// against the face it refuses `FoldedTriangle`, and where no outward
    /// normal answers (a spline face's), not.
    #[test]
    fn held_reads_a_piece_on_its_certificate_and_its_fold() {
        let body = crate::trimmed::tests::a_rod_sliver();
        let (face, surface) = body
            .faces()
            .find_map(|(fk, _)| {
                let s = body.face_surface(fk).ok()?;
                matches!(s, Surface::Cylinder { .. }).then_some((fk, s))
            })
            .expect("the sliver has a cylinder face");
        let bounds = FaceBounds::new();
        let row = ChartRow::of(&body, face, surface, &bounds).unwrap();
        let sense = body.get_face(face).unwrap().sense;
        let ChartRow::Analytic(analytic) = &row else {
            panic!("a cylinder's row is analytic");
        };
        let folded = |normal, tri, singular| analytic.folded(sense, normal, tri, singular);
        let none = |_, _, _| false;
        let uv = [[0.0, 0.5], [0.3, 0.5], [0.0, 1.5]];
        let tri = uv.map(|[u, v]| surface.eval(u, v));
        let reversed = [tri[0], tri[2], tri[1]];
        let ruv = [uv[0], uv[2], uv[1]];
        let run = |delta| Run {
            body: &body,
            bounds: &bounds,
            delta,
        };
        // Which winding is outward is the face's sense: read it.
        let n = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
        let ((good, guv), (bad, buv)) = if !analytic.folded(sense, n, tri, [false; 3]) {
            ((tri, uv), (reversed, ruv))
        } else {
            ((reversed, ruv), (tri, uv))
        };
        let piece = |t: [Point3<f64>; 3], uv: [[f64; 2]; 3]| {
            std::iter::once(core::array::from_fn(|q| (t[q], uv[q], false)))
        };
        assert!(
            held(face, piece(good, guv), &row, &folded, &run(0.1)).is_ok(),
            "within δ: held"
        );
        assert!(
            matches!(
                held(face, piece(good, guv), &row, &folded, &run(1e-6)),
                Err(TessellateError::CertificateExceeded { .. })
            ),
            "past δ: the certificate refuses"
        );
        assert!(
            matches!(
                held(face, piece(bad, buv), &row, &folded, &run(0.1)),
                Err(TessellateError::FoldedTriangle { .. })
            ),
            "wound against the face: a fold"
        );
        assert!(
            held(face, piece(bad, buv), &row, &none, &run(0.1)).is_ok(),
            "no outward normal to read"
        );
    }

    /// **The census splits a side in every patch that has it inside, and
    /// a face whose boundary chord carries it keeps it.** Three faces of a
    /// cube for keys: `f` holds both halves of the edge whose chord carries
    /// side `(1, 2)` (a seam, two of its triangles on it, both boundary),
    /// `g` has the side inside, `h` uses it nowhere. Four uses against one
    /// chord's two: `g` splits and `f` does not. A side no chord carries
    /// that `g` and `h` both have inside splits in both; one only `g` has
    /// is no one's to split.
    #[test]
    fn the_census_splits_inside_and_a_boundary_keeps_its_chord() {
        let body = sweep::test_support::cube::<f64>(1.0, Tol::witness());
        let keys: Vec<_> = body.faces().map(|(k, _)| k).collect();
        let (f, g, h) = (keys[0], keys[1], keys[2]);
        // Each triangle as its corners; `None` a point of the patch's own.
        let on = |a: u32, b: u32| [Some(a), Some(b), None];
        let faces = vec![
            (f, vec![on(2, 1), on(1, 2)]),
            (
                g,
                vec![on(1, 2), on(2, 1), on(5, 7), on(7, 5), on(8, 9), on(9, 8)],
            ),
            (h, vec![on(5, 7), on(7, 5)]),
        ];
        let split = census(&faces, &[(side(2, 1), [f, f])]).unwrap();
        assert_eq!(
            split.get(&g),
            Some(&vec![side(1, 2), side(5, 7)]),
            "g splits both"
        );
        assert_eq!(
            split.get(&h),
            Some(&vec![side(5, 7)]),
            "h splits the free side"
        );
        assert_eq!(split.get(&f), None, "f keeps its boundary chord");
    }

    /// **The pair trigger.** Faces `f` and `g` meet along one edge whose
    /// chord runs 0–1–2–3–0 round a loop, the cap's circle, and each lays
    /// two triangles on those four points alone, on different diagonals:
    /// no side is used past its chords, and each splits its own diagonal.
    /// Where `g` lays a point of its own in every triangle, it has no
    /// triangle toward `f`, and neither splits; nor does a face whose
    /// triangle's corners are chord points it shares with two faces.
    #[test]
    fn the_pair_trigger_splits_where_both_faces_lay_only_shared_points() {
        let body = sweep::test_support::cube::<f64>(1.0, Tol::witness());
        let keys: Vec<_> = body.faces().map(|(k, _)| k).collect();
        let (f, g, k) = (keys[0], keys[1], keys[2]);
        let ring = [side(0, 1), side(1, 2), side(2, 3), side(3, 0)];
        let chords: Vec<_> = ring.iter().map(|&s| (s, [f, g])).collect();
        let t = |a, b, c| [Some(a), Some(b), Some(c)];
        let faces = vec![
            (f, vec![t(0, 1, 2), t(0, 2, 3)]),
            (g, vec![t(1, 0, 3), t(1, 3, 2)]),
        ];
        let split = census(&faces, &chords).unwrap();
        assert_eq!(
            split.get(&f),
            Some(&vec![side(0, 2)]),
            "f splits its diagonal"
        );
        assert_eq!(
            split.get(&g),
            Some(&vec![side(1, 3)]),
            "g splits its diagonal"
        );
        let own = |a, b| [Some(a), Some(b), None];
        let faces = vec![
            (f, vec![t(0, 1, 2), t(0, 2, 3)]),
            (g, vec![own(1, 0), own(2, 1), own(3, 2), own(0, 3)]),
        ];
        assert!(
            census(&faces, &chords).unwrap().is_empty(),
            "g lays a point of its own: no trigger"
        );
        // Point 3 shared with `k` only: `f`'s triangles reach two faces.
        let chords = vec![
            (side(0, 1), [f, g]),
            (side(1, 2), [f, g]),
            (side(2, 3), [f, k]),
            (side(3, 0), [f, k]),
        ];
        let faces = vec![(f, vec![t(0, 1, 3), t(1, 2, 3)]), (g, vec![t(1, 0, 2)])];
        assert!(
            census(&faces, &chords).unwrap().is_empty(),
            "corners shared with two faces: no trigger"
        );
    }

    /// **A face using one side more than twice is refused, by name.** `g`
    /// lays three triangles on side `(1, 2)` (no chord carries it, so its
    /// uses are all inside); `f` uses it twice, as an inside side should
    /// be. The census answers the typed refusal naming `g`, not a panic
    /// and not a split list. Where `h` lays three on a lesser side too, the
    /// one named is whichever comes first in the faces' order.
    #[test]
    fn the_census_refuses_a_face_using_a_side_three_times() {
        let body = sweep::test_support::cube::<f64>(1.0, Tol::witness());
        let keys: Vec<_> = body.faces().map(|(k, _)| k).collect();
        let (f, g, h) = (keys[0], keys[1], keys[2]);
        let on = |a: u32, b: u32| [Some(a), Some(b), None];
        let mut faces = vec![
            (f, vec![on(1, 2), on(2, 1)]),
            (g, vec![on(1, 2), on(2, 1), on(1, 2)]),
        ];
        assert!(
            matches!(
                census(&faces, &[]),
                Err(TessellateError::Triangulation { face }) if face == g
            ),
            "g's third use of (1, 2) is refused, naming g"
        );
        faces.push((h, vec![on(0, 1), on(1, 0), on(0, 1)]));
        for first in [g, h] {
            assert!(
                matches!(
                    census(&faces, &[]),
                    Err(TessellateError::Triangulation { face }) if face == first
                ),
                "of two such faces the first in order is named, {first:?}"
            );
            faces.reverse();
        }
    }

    /// The pieces `held` reads while `body` meshes at δ with every side
    /// every face has inside split (`FORCED`), and the mesh.
    fn forced(body: &topo::AtRestBody<f64>, delta: f64) -> (usize, crate::Mesh) {
        FORCED.with(|f| f.set(true));
        HELD.with(|n| n.set(0));
        let mesh = crate::tessellate(body, delta, Tol::witness());
        FORCED.with(|f| f.set(false));
        let mesh = mesh.unwrap_or_else(|e| {
            panic!("δ {delta}: meshes with every inside side split, got {e:?}")
        });
        crate::validate::check_mesh(&mesh)
            .unwrap_or_else(|e| panic!("δ {delta}: closed manifold, got {e:?}"));
        (HELD.with(core::cell::Cell::get), mesh)
    }

    /// **A natural body's split reads every piece it makes.** A cap of the
    /// unit ball thinner than δ, cut by the plane `x = 1 − h` (the thin-cap
    /// class): its sphere patch lays only points it shares with the plane,
    /// so the census splits its sides unforced, and every piece the split
    /// makes on the sphere is held. Red when the split does not read its
    /// pieces. No natural body reaches a refusal from the fold read on a
    /// piece (searched with that read off for pieces: the `mesh` suite,
    /// the thin-cap class and the three-face family, every δ they run, all
    /// alike; measured, not guarded), so the fold read's own red is
    /// `held_reads_a_piece_on_its_certificate_and_its_fold`'s and
    /// `a_split_piece_that_folds_refuses_its_face`'s.
    #[test]
    fn a_natural_body_holds_every_piece_its_split_makes() {
        let tol = Tol::witness();
        let ball = topo::test_support::finished(
            "the ball",
            sweep::test_support::ball_poled_y(1.0, Vec3::new(0.0, 0.0, 0.0), tol),
            tol,
        );
        let slab = topo::test_support::finished(
            "the slab",
            sweep::test_support::brick::<f64>((0.97, 2.0), (-2.0, 2.0), (-2.0, 2.0), tol),
            tol,
        );
        let cap = topo::boolean::intersect(&ball, &slab, tol)
            .expect("the cap builds")
            .body()
            .expect("a cap")
            .body
            .clone();
        for delta in [1e9, 1.0, 0.3] {
            MADE.with(|n| n.set(0));
            HELD.with(|n| n.set(0));
            let mesh = crate::tessellate(&cap, delta, tol)
                .unwrap_or_else(|e| panic!("δ {delta}: the cap meshes, got {e:?}"));
            crate::validate::check_mesh(&mesh)
                .unwrap_or_else(|e| panic!("δ {delta}: closed manifold, got {e:?}"));
            let (made, read) = (
                MADE.with(core::cell::Cell::get),
                HELD.with(core::cell::Cell::get),
            );
            assert!(
                made > 0 && read == made,
                "δ {delta}: the split made {made} pieces on the sphere and held {read}"
            );
        }
    }

    /// A ball (`r` 1) or a cylinder, cone or torus about `y`, revolved.
    fn revolved(profile: Vec<((f64, f64), f64)>) -> topo::AtRestBody<f64> {
        let body = sweep::test_support::revolved_about_y(
            profile
                .into_iter()
                .map(|((x, y), b)| (geom_core::Point2::new(x, y), b))
                .collect(),
            sweep::Revolution::Full,
            Tol::witness(),
        );
        sweep::test_support::finished("the revolved body", body, Tol::witness())
    }

    /// `body` less the box `x ≥ 0.5`, which trims each of its curved faces.
    fn less_box(body: topo::AtRestBody<f64>) -> topo::AtRestBody<f64> {
        use sweep::test_support::{brick, finished};
        let tol = Tol::witness();
        let x = finished(
            "the box",
            brick::<f64>((0.5, 2.0), (-2.0, 2.0), (-2.0, 2.0), tol),
            tol,
        );
        let out = topo::boolean::subtract(&body, &x, tol).unwrap();
        out.body().expect("a body is left").body.clone()
    }

    /// **Every lane reads the pieces of its split, through `split`.** With
    /// every side every face has inside split (`FORCED`), each body
    /// meshes, is a closed manifold, and `held` reads pieces: on the walk
    /// and the lattice (the 1.05 ball bored at radius 1, its bore walked
    /// and its torus wall on the lattice), on the chart lane's
    /// cylinder, sphere and torus arms (the rod sliver; a ball and a torus
    /// less a box), and from a memo hit (the rod sliver again, through
    /// the memo). With the pieces unread, each reads none. And each face's
    /// pieces are read on its own row: the bored ball meshes at δ 0.02,
    /// where its bore's pieces, read on the ball's row (a sphere of 1.05
    /// round points 1 to 1.05 from its centre), would be inside it past δ.
    #[test]
    fn every_lane_reads_the_pieces_of_its_split() {
        let h = (1.05_f64.powi(2) - 1.0).sqrt();
        let bulge = (h.atan2(1.0) / 2.0).tan();
        let ball = vec![((0.0, -1.0), 1.0), ((0.0, 1.0), 0.0)];
        let torus = vec![((1.0, -0.25), 1.0), ((1.0, 0.25), 1.0)];
        for (what, body) in [
            (
                "the bored ball: the walk and the lattice",
                revolved(vec![((1.0, -h), 0.0), ((1.0, h), bulge)]),
            ),
            (
                "the rod sliver: the trimmed cylinder arm",
                crate::trimmed::tests::a_rod_sliver(),
            ),
            (
                "a ball less a box: the trimmed sphere arm",
                less_box(revolved(ball)),
            ),
            (
                "a torus less a box: the trimmed torus arm",
                less_box(revolved(torus)),
            ),
        ] {
            // Since a closed ball keeps its own chart (PR 7602), the
            // trimmed sphere arm has no inside side with two shared ends at
            // δ 0.3, so nothing splits there (measured on the merge).
            let deltas: &[f64] = if what.contains("sphere") {
                &[1e9, 1.0]
            } else {
                &[1e9, 0.3]
            };
            for &delta in deltas {
                let (held, _) = forced(&body, delta);
                assert!(held > 0, "{what}, δ {delta}: the split's pieces are read");
            }
        }
        let bored = revolved(vec![((1.0, -h), 0.0), ((1.0, h), bulge)]);
        let (held, _) = forced(&bored, 0.02);
        assert!(
            held > 0,
            "the bored ball, δ 0.02: the split's pieces are read"
        );
        let sliver = crate::trimmed::tests::a_rod_sliver();
        let mut memo = crate::PatchMemo::default();
        FORCED.with(|f| f.set(true));
        crate::tessellate_with(&sliver, 0.3, Tol::witness(), &mut memo).unwrap();
        HELD.with(|n| n.set(0));
        crate::tessellate_with(&sliver, 0.3, Tol::witness(), &mut memo).unwrap();
        FORCED.with(|f| f.set(false));
        assert!(memo.hits() > 0, "the second run is answered by the memo");
        assert!(
            HELD.with(core::cell::Cell::get) > 0,
            "a memo hit's split pieces are read"
        );
    }

    /// **A thread's sides split on the thread.** Its walls are laid on a
    /// chart that leans, so a split point is put back on the wall's own:
    /// every corner of the mesh with all the sides inside a wall split is
    /// within the fit of the wall. A V of thirty degrees, one turn.
    #[test]
    fn a_threads_split_points_are_on_the_thread() {
        let (r, depth, climb) = (3.0e-3, 0.5e-3, 1.0e-3);
        let p = geom_core::Point2::new;
        let tol = Tol::witness();
        let outline = profile::start(p(r, 0.0))
            .line_to(p(r - depth, 0.5 * climb), tol)
            .and_then(|o| o.line_to(p(r, climb), tol))
            .unwrap()
            .end(tol)
            .unwrap()
            .chain;
        let section = sweep::ScrewSection::Around {
            outline: &outline,
            plane: profile::SketchPlane::zx(),
            axis: sweep::RevolveAxis {
                origin: p(0.0, 0.0),
                dir: geom_core::Vec2::new(0.0, 1.0),
            },
        };
        let rod = sweep::screw_sweep(section, climb, sweep::ScrewExtent::Turns(1.0), tol).unwrap();
        MADE.with(|n| n.set(0));
        let (_, mesh) = forced(&rod.body, 1.0e-4);
        assert!(MADE.with(core::cell::Cell::get) > 0, "a wall's side splits");
        let walls: Vec<_> = rod.walls.iter().flatten().flatten().collect();
        for patch in mesh.patches.iter().filter(|p| walls.contains(&&p.face)) {
            for &i in patch.triangles.iter().flatten() {
                // The half-plane that the axis, the world's `x`, and the
                // corner span: the V there is a turn's share up.
                let q = mesh.positions[i as usize];
                let turn = (-q.y).atan2(q.z) / core::f64::consts::TAU;
                let up = (q.x / climb - turn).rem_euclid(1.0);
                let deep = depth * (1.0 - (2.0 * up - 1.0).abs());
                let off = (q.y.hypot(q.z) - (r - deep)).abs();
                assert!(off <= tol.eps(), "{q:?} is {off:e} m off the V");
            }
        }
    }

    /// **A side from a cone's apex splits on the chart lane** (the fix
    /// list's item 4). The walk holds the apex as one chart vertex per
    /// ruling, so the two triangles on an apex-to-rim side hold the apex
    /// at different `u`; it is one end all the same. A cone about
    /// `y` (apex at `(0, −1, 0)`) with every inside side split meshes, is
    /// a closed manifold, and the apex's triangles take split points.
    #[test]
    fn a_side_from_a_cones_apex_splits_on_the_chart_lane() {
        let cone = revolved(vec![
            ((0.0, -1.0), 0.0),
            ((1.0, 0.5), 0.0),
            ((0.0, 0.5), 0.0),
        ]);
        for delta in [1e9, 0.3, 0.05] {
            let unsplit = crate::tessellate(&cone, delta, Tol::witness()).unwrap();
            let (held, mesh) = forced(&cone, delta);
            assert!(held > 0, "δ {delta}: the pieces are read");
            let apex = mesh
                .positions
                .iter()
                .position(|p| (*p - Point3::new(0.0, -1.0, 0.0)).norm() < 1e-12)
                .expect("the apex is a mesh vertex");
            #[allow(clippy::cast_possible_truncation)]
            let (apex, minted) = (apex as u32, unsplit.positions.len() as u32);
            let at_apex = mesh
                .patches
                .iter()
                .flat_map(|p| &p.triangles)
                .filter(|t| t.contains(&apex) && t.iter().any(|&v| v >= minted))
                .count();
            assert!(at_apex > 0, "δ {delta}: an apex side was split");
        }
    }

    /// **A piece that folds refuses its face, through `split`.** A torus
    /// face, two triangles on a side across 1.73 rad of its tube, both wound
    /// with the face: the side's foot lies where one piece turns over, and
    /// `split` refuses the face `FoldedTriangle`. With the fold unread, it
    /// would mesh.
    #[test]
    fn a_split_piece_that_folds_refuses_its_face() {
        let body = revolved(vec![((1.0, -0.25), 1.0), ((1.0, 0.25), 1.0)]);
        let (face, surface) = body
            .faces()
            .find_map(|(fk, _)| {
                let s = body.face_surface(fk).ok()?;
                matches!(s, Surface::Torus { .. }).then_some((fk, s))
            })
            .expect("a torus face");
        let uv = [
            [0.838_315, 0.589_42],
            [1.213_745, 2.318_297],
            [0.831_315, 1.576_6],
            [1.464_399, 2.133_537],
        ];
        let mut positions: Vec<Point3<f64>> = uv.iter().map(|&[u, v]| surface.eval(u, v)).collect();
        let mut triangles = vec![[0, 1, 2], [1, 0, 3]];
        let splits = super::Splits {
            noted: vec![
                super::Noted {
                    tri: 0,
                    uv: [uv[0], uv[1], uv[2]],
                    singular: [false; 3],
                },
                super::Noted {
                    tri: 1,
                    uv: [uv[1], uv[0], uv[3]],
                    singular: [false; 3],
                },
            ],
        };
        let bounds = FaceBounds::new();
        let run = Run {
            body: &body,
            bounds: &bounds,
            delta: 1e9,
        };
        let sense = body.get_face(face).unwrap().sense;
        let row = ChartRow::of(&body, face, surface, &bounds).unwrap();
        let ChartRow::Analytic(analytic) = &row else {
            panic!("a torus's row is analytic");
        };
        for noted in &splits.noted {
            let p = triangles[noted.tri as usize].map(|i: u32| positions[i as usize]);
            let n = (p[1] - p[0]).cross(p[2] - p[0]);
            assert!(
                !analytic.folded(sense, n, p, noted.singular),
                "each triangle is wound with the face"
            );
        }
        assert!(
            matches!(
                super::split(
                    face,
                    &[side(0, 1)],
                    &splits,
                    &run,
                    &mut positions,
                    &mut triangles
                ),
                Err(TessellateError::FoldedTriangle { .. })
            ),
            "a folded piece refuses the face"
        );
    }

    /// The sphere face of the unit ball, poled on `y`, and its surface.
    fn the_ball_sphere() -> (topo::Body<f64>, topo::FaceKey, Surface<f64>) {
        let tol = Tol::witness();
        let body = topo::test_support::finished(
            "the ball",
            sweep::test_support::ball_poled_y(1.0, Vec3::new(0.0, 0.0, 0.0), tol),
            tol,
        );
        let body = topo::Body::clone(&body);
        let (face, surface) = body
            .faces()
            .find_map(|(fk, _)| {
                let s = body.face_surface(fk).ok()?;
                matches!(s, Surface::Sphere { .. }).then(|| (fk, s.clone()))
            })
            .expect("a sphere face");
        (body, face, surface)
    }

    /// What [`split_beside`] answers.
    type Beside = (Result<(), TessellateError>, Vec<Point3<f64>>, Vec<[u32; 3]>);

    /// Splits side (0, 1) of the patch `[0, 1, 2]`, `[1, 0, 3]` (and
    /// `more`) on the ball's sphere, its corners at chart points `uv`,
    /// singular where `singular`: the result, the positions and the
    /// triangles after it.
    fn split_beside(uv: [[f64; 2]; 5], singular: [bool; 5], more: &[[u32; 3]]) -> Beside {
        let (body, face, surface) = the_ball_sphere();
        let mut positions: Vec<Point3<f64>> = uv.iter().map(|&[u, v]| surface.eval(u, v)).collect();
        let mut triangles = vec![[0, 1, 2], [1, 0, 3]];
        triangles.extend_from_slice(more);
        let note = |tri: u32, c: [usize; 3]| super::Noted {
            tri,
            uv: c.map(|q| uv[q]),
            singular: c.map(|q| singular[q]),
        };
        let splits = super::Splits {
            noted: vec![note(0, [0, 1, 2]), note(1, [1, 0, 3])],
        };
        let bounds = FaceBounds::new();
        let run = Run {
            body: &body,
            bounds: &bounds,
            delta: 0.1,
        };
        let got = super::split(
            face,
            &[side(0, 1)],
            &splits,
            &run,
            &mut positions,
            &mut triangles,
        );
        (got, positions, triangles)
    }

    /// **A side whose foot is a vertex the patch holds is refused, and
    /// nothing is cut.** On the unit ball's sphere, the side (0, 1)
    /// between two points at latitude 1.31 just under half a turn apart
    /// passes through the pole axis, and the foot of its midpoint is the
    /// pole, the apex 2 of the side's first triangle; then the same at a
    /// regular vertex, two points at latitude 0.3 either side of `u` 1 with
    /// the apex at the foot of their midpoint. Each time the split refuses
    /// `Triangulation` and leaves the patch as it was; minting the foot
    /// instead leaves a piece on two copies of the apex (a fin, or
    /// `FoldedTriangle` where the fold read takes it).
    #[test]
    fn a_split_at_a_held_vertex_is_refused() {
        use core::f64::consts::{FRAC_PI_2, PI};
        let (_, _, surface) = the_ball_sphere();
        let (a, b) = ([1.0 - 0.2, 0.3], [1.0 + 0.2, 0.3]);
        let foot = point_at(
            &surface,
            (surface.eval(a[0], a[1]), surface.eval(b[0], b[1])),
            (a, false),
            (b, false),
        );
        let far = [0.0, 0.0];
        for (what, uv, singular) in [
            (
                "the pole",
                // The chord points of the rod by the pole's section across
                // the axis: 1.2·10⁻¹⁴ short of half a turn apart in `u`.
                [
                    [1.570_796_326_988_963_3, 1.311_874_784_788_655_6],
                    [4.712_388_980_578_744, 1.311_874_784_788_655_8],
                    [PI, FRAC_PI_2],
                    [PI, 0.9],
                    far,
                ],
                [false, false, true, false, false],
            ),
            (
                "a regular vertex",
                [a, b, foot, [1.0, 0.1], far],
                [false; 5],
            ),
        ] {
            let (got, positions, triangles) = split_beside(uv, singular, &[]);
            assert!(
                matches!(got, Err(TessellateError::Triangulation { .. })),
                "{what}: the split refuses Triangulation, got {got:?}"
            );
            assert_eq!(positions.len(), 5, "{what}: no point is appended");
            assert_eq!(
                triangles,
                vec![[0, 1, 2], [1, 0, 3]],
                "{what}: nothing is cut"
            );
        }
    }

    /// The reviewer's patch on the unit ball: the pole (0), two chord
    /// points across its axis (1, 2) and two more (3, 4); triangles
    /// `[1, 2, 0]`, `[2, 1, 3]`, `[1, 0, 4]`, each noted.
    fn across_the_pole() -> (Vec<Point3<f64>>, Vec<[u32; 3]>, super::Splits) {
        use core::f64::consts::{FRAC_PI_2, PI};
        let (_, _, surface) = the_ball_sphere();
        let uv = [
            [PI, FRAC_PI_2],
            [1.570_796_326_988_963_3, 1.311_874_784_788_655_6],
            [4.712_388_980_578_744, 1.311_874_784_788_655_8],
            [PI, 0.9],
            [0.9, 1.25],
        ];
        let singular = [true, false, false, false, false];
        let positions = uv.iter().map(|&[u, v]| surface.eval(u, v)).collect();
        let triangles = vec![[1, 2, 0], [2, 1, 3], [1, 0, 4]];
        let noted = triangles
            .iter()
            .enumerate()
            .map(|(i, t): (usize, &[u32; 3])| super::Noted {
                tri: u32::try_from(i).unwrap(),
                uv: t.map(|q| uv[q as usize]),
                singular: t.map(|q| singular[q as usize]),
            })
            .collect();
        (positions, triangles, super::Splits { noted })
    }

    /// A triangle list as a set: each turned to start at its least id,
    /// sorted.
    fn as_set(triangles: &[[u32; 3]]) -> Vec<[u32; 3]> {
        let mut set: Vec<[u32; 3]> = triangles
            .iter()
            .map(|&t| {
                let q = (0..3).min_by_key(|&q| t[q]).unwrap();
                [t[q], t[(q + 1) % 3], t[(q + 2) % 3]]
            })
            .collect();
        set.sort_unstable();
        set
    }

    /// **The split's answer does not turn on the order of its sides.** The
    /// reviewer's patch, with the side from the pole (0, 1) and the side
    /// across it (1, 2), whose point is the pole, both split. Every side is
    /// read before any is cut, so both orders refuse `Triangulation` with
    /// the patch as it was; cutting the pole side first would take the pole
    /// out of the across side's triangles and leave its point a held
    /// vertex that is no corner. The pole side alone, whose point is no
    /// held vertex, is cut, and its piece on the pole and the across side's
    /// ends reads as a fold: `FoldedTriangle`.
    ///
    /// *Breaks if* a side is cut before every side is read, or either
    /// refusal is answered by the other.
    #[test]
    fn a_split_reads_every_side_before_it_cuts_any() {
        let (body, face, _) = the_ball_sphere();
        let bounds = FaceBounds::new();
        let run = Run {
            body: &body,
            bounds: &bounds,
            delta: 0.1,
        };
        for order in [[side(0, 1), side(1, 2)], [side(1, 2), side(0, 1)]] {
            let (mut positions, mut triangles, splits) = across_the_pole();
            let before = as_set(&triangles);
            let got = super::split(face, &order, &splits, &run, &mut positions, &mut triangles);
            assert!(
                matches!(got, Err(TessellateError::Triangulation { .. })),
                "{order:?}: refuses Triangulation, got {got:?}"
            );
            assert_eq!(positions.len(), 5, "{order:?}: no point appended");
            assert_eq!(as_set(&triangles), before, "{order:?}: nothing cut");
        }
        let (mut positions, mut triangles, splits) = across_the_pole();
        let got = super::split(
            face,
            &[side(0, 1)],
            &splits,
            &run,
            &mut positions,
            &mut triangles,
        );
        assert!(
            matches!(got, Err(TessellateError::FoldedTriangle { .. })),
            "the pole side alone is cut and folds, got {got:?}"
        );
    }

    /// **`landing`'s refusing arms and its second half, read directly.**
    /// - *A stray vertex*, in the shape a split made before it read every
    ///   side first: the reviewer's patch with the pole side
    ///   cut first, so the across side's point lands on the pole, which
    ///   is no corner of that side's triangles any more: `Triangulation`.
    /// - *Two apexes*: a side whose two triangles' apexes are both at its
    ///   point, one ulp apart: `Triangulation`.
    /// - *The second half alone*: an apex triangle whose half on the
    ///   side's second end is collinear (the point on the line through
    ///   that end and the apex) while the half on its first end winds:
    ///   the apex, read on the second half.
    ///
    /// *Breaks if* an arm answers anything else, or only the first half is
    /// read.
    #[test]
    fn landing_refuses_a_stray_vertex_and_two_apexes_and_reads_both_halves() {
        let face = topo::FaceKey::default();
        let (_, _, surface) = the_ball_sphere();
        let (mut positions, mut triangles, splits) = across_the_pole();
        let foot = |positions: &[Point3<f64>], a: usize, b: usize, ea, eb| {
            let m = point_at(&surface, (positions[a], positions[b]), ea, eb);
            surface.eval(m[0], m[1])
        };
        let uv = |i: usize, k: usize| {
            let n = &splits.noted[i];
            (n.uv[k], n.singular[k])
        };
        // Side (0, 1) in triangle [1, 2, 0]: 0 is its corner 2, 1 its corner 0.
        let pole_side = foot(&positions, 0, 1, uv(0, 2), uv(0, 0));
        super::cut(
            face,
            side(0, 1),
            &mut positions,
            pole_side,
            &mut triangles,
            |_, _| {},
        );
        let across = foot(&positions, 1, 2, uv(0, 0), uv(0, 1));
        assert!(
            matches!(
                super::landing(face, side(1, 2), &positions, &triangles, across),
                Err(TessellateError::Triangulation { .. })
            ),
            "a point on a held vertex that is no corner refuses"
        );

        let point = Point3::new(0.0, 0.5, 0.0);
        let twin = Point3::new(0.0, 0.5_f64.next_up(), 0.0);
        let positions = [
            Point3::new(-1.0, 0.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            point,
            twin,
        ];
        assert!(
            matches!(
                super::landing(face, side(0, 1), &positions, &[[0, 1, 2], [1, 0, 3]], point),
                Err(TessellateError::Triangulation { .. })
            ),
            "two apexes at the point refuse"
        );

        let positions = [
            Point3::new(-1.0, 0.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(0.0, 1.0, 0.0),
            Point3::new(0.0, -1.0, 0.0),
        ];
        let on_second = Point3::new(-0.5, 1.5, 0.0);
        assert_eq!(
            super::landing(
                face,
                side(0, 1),
                &positions,
                &[[0, 1, 2], [1, 0, 3]],
                on_second
            )
            .unwrap(),
            Some(2),
            "the second half alone unwound lands on the apex"
        );
    }
}
