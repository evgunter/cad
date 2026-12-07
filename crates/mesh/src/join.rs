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
//!   used past twice per chord carrying it, and where its face and the
//!   face across both lay a triangle all of whose corners are points they
//!   share. A face whose boundary chord carries the side keeps it. Nothing
//!   is meshed again, no patch is chosen and nothing reads storage order.
//! - **The split is the face's** ([`split`]): at the foot on its own
//!   surface of the side's straight midpoint, a pure function of the face,
//!   δ and the side; at the apex of one of the side's triangles where
//!   the foot is that apex to f64 ([`landing`]), so it mints no second
//!   copy of a point the patch has. Every piece it makes is held as a triangle of
//!   its face is: on the face's own certificate and, on an analytic face,
//!   its fold, typed as the lane's own refusal; and to the winding read
//!   where the face joins the mesh (`[mesh.winding]`).

use std::collections::HashMap;

use geom_core::Point3;
use topo::{Body, FaceKey};

use crate::cert;
use crate::chart_table::ChartRow;
use crate::nurbs_cert::FaceBounds;
use crate::sizing::Eps;
use crate::tessellate::PatchVertex;
use crate::types::TessellateError;
use crate::walk::edge_key;

/// A side between two shared mesh ids, the lesser first
/// ([`crate::walk::edge_key`]).
pub(crate) type Side = (u32, u32);

/// **A triangle's sides between two shared corners**, each once: the one
/// spelling of that walk, for the census and for the notes. A corner is
/// its shared id, or `None` where it is the patch's own point.
pub(crate) fn shared_sides(t: [Option<u32>; 3]) -> impl Iterator<Item = Side> {
    (0..3).filter_map(move |q| Some(edge_key(t[q]?, t[(q + 1) % 3]?)))
}

/// **Whether a side is used past what its chords allow**: two triangle
/// uses per chord carrying it, two where none does. The one spelling of
/// that rule, for the census and for `tessellate::joined`'s check after
/// the split.
pub(crate) const fn overused(uses: usize, chords: usize) -> bool {
    uses > 2 * if chords == 0 { 1 } else { chords }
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
        let sides = |tri: u32| shared_sides(ids[tri as usize].map(PatchVertex::shared));
        let mut uses: HashMap<Side, usize> = HashMap::new();
        for n in &self.noted {
            for s in sides(n.tri) {
                *uses.entry(s).or_default() += 1;
            }
        }
        self.noted.retain(|n| sides(n.tri).any(|s| uses[&s] >= 2));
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
/// - **the side is overused** ([`overused`]): some patches use it past
///   twice per chord carrying it, which joined is an edge of four
///   triangles; or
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
/// [`TessellateError::Triangulation`] for a face that uses a side between
/// two shared ids more than twice. One chart edge is used at most twice:
/// inside, one triangle on each side of it; on its boundary, once per
/// traversal of the edge whose chord carries it, and a face traverses an
/// edge at most twice (a seam). But the census counts id pairs, and one id
/// pair can be two chart edges where both ends have two chart copies, a
/// seam's: a triangulation that lays a side between two seam points' far
/// copies uses that pair past twice with no fold of its own. Nothing here
/// shows a valid body cannot reach that, so the face refuses, typed, as
/// one whose triangulation cannot be joined, rather than reaching
/// `tessellate::joined`'s check, which reports a lane's own bug.
pub(crate) fn census(
    faces: &[(FaceKey, Vec<[Option<u32>; 3]>)],
    chords: &[(Side, [FaceKey; 2])],
) -> Result<HashMap<FaceKey, Vec<Side>>, TessellateError> {
    let mut carried: HashMap<Side, (usize, Vec<FaceKey>)> = HashMap::new();
    // Each shared id's faces across: the pairs (F, G), F ≠ G, of every
    // chord segment it is an end of.
    let mut across: HashMap<u32, Vec<(FaceKey, FaceKey)>> = HashMap::new();
    for &(s, [f, g]) in chords {
        let c = carried.entry(s).or_default();
        c.0 += 1;
        c.1.extend([f, g]);
        if f != g {
            for id in [s.0, s.1] {
                let pairs = across.entry(id).or_default();
                for pair in [(f, g), (g, f)] {
                    if !pairs.contains(&pair) {
                        pairs.push(pair);
                    }
                }
            }
        }
    }
    let held = |s: &Side, fk: FaceKey| carried.get(s).is_some_and(|c| c.1.contains(&fk));
    // Each face's uses of each side, and the pair trigger's triangles: per
    // (F, G), F's triangles whose corners are all F–G chord points.
    let mut own: HashMap<FaceKey, HashMap<Side, usize>> = HashMap::new();
    let mut paired: HashMap<(FaceKey, FaceKey), Vec<[u32; 3]>> = HashMap::new();
    for (fk, triangles) in faces {
        let uses = own.entry(*fk).or_default();
        for &t in triangles {
            for s in shared_sides(t) {
                *uses.entry(s).or_default() += 1;
            }
            let [Some(a), Some(b), Some(c)] = t else {
                continue;
            };
            for &(f, g) in across.get(&a).map_or(&[][..], Vec::as_slice) {
                let toward = |id: u32| across.get(&id).is_some_and(|p| p.contains(&(f, g)));
                if f == *fk && toward(b) && toward(c) {
                    paired.entry((f, g)).or_default().push([a, b, c]);
                }
            }
        }
    }
    for (fk, uses) in &own {
        if uses.values().any(|&n| n > 2) {
            return Err(TessellateError::Triangulation { face: *fk });
        }
    }
    #[cfg(test)]
    if tests::FORCED.with(core::cell::Cell::get) {
        // Rows through `split` on every lane: every side every face has
        // inside is split, as if every face across made it.
        let mut split: HashMap<FaceKey, Vec<Side>> = HashMap::new();
        for (fk, uses) in &own {
            for (s, &n) in uses {
                if n == 2 && !held(s, *fk) {
                    split.entry(*fk).or_default().push(*s);
                }
            }
        }
        for sides in split.values_mut() {
            sides.sort_unstable();
        }
        return Ok(split);
    }
    let inside =
        |fk: FaceKey, s: &Side| own.get(&fk).and_then(|u| u.get(s)) == Some(&2) && !held(s, fk);
    let mut split: HashMap<FaceKey, Vec<Side>> = HashMap::new();
    let mut users: HashMap<Side, (usize, Vec<FaceKey>)> = HashMap::new();
    for (fk, uses) in &own {
        for (s, &n) in uses {
            let u = users.entry(*s).or_default();
            u.0 += n;
            u.1.push(*fk);
        }
    }
    for (s, (total, faces_on)) in &users {
        if overused(*total, carried.get(s).map_or(0, |c| c.0)) {
            for &fk in faces_on {
                if inside(fk, s) {
                    split.entry(fk).or_default().push(*s);
                }
            }
        }
    }
    for ((f, g), triangles) in &paired {
        if !paired.contains_key(&(*g, *f)) {
            continue;
        }
        for &t in triangles {
            for s in shared_sides(t.map(Some)) {
                if inside(*f, &s) {
                    split.entry(*f).or_default().push(s);
                }
            }
        }
    }
    // In mesh-id order, which the ids' minting order makes a function of
    // the body and δ (D9), not of storage: a triangle with two sides split
    // takes its diagonal from this order.
    for sides in split.values_mut() {
        sides.sort_unstable();
        sides.dedup();
    }
    Ok(split)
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
/// cell tables, δ and the run's ε (the certificate's verdict).
pub(crate) struct Run<'a> {
    pub(crate) body: &'a Body<f64>,
    pub(crate) bounds: &'a FaceBounds,
    pub(crate) delta: f64,
    pub(crate) eps: Eps,
}

/// **Splits `sides` in a placed patch**, in order: each at the point of
/// the face's surface [`point_at`] names, appended to `positions`, and each
/// of the two triangles on it made two, wound as it was. A triangle with
/// two sides split is split twice. Then every piece is held as a triangle
/// of its face is ([`held`]).
///
/// Where that point is a vertex the patch already holds ([`landing`]), the
/// split is at that vertex and appends nothing ([`flip`]).
///
/// On a plane the foot of a side's straight midpoint is that midpoint, and
/// a piece lies in its triangle's plane, inside it: it can neither fold
/// nor leave a surface it has no certificate against, so nothing is read.
///
/// # Errors
///
/// [`TessellateError::Triangulation`] where the split point is a held
/// vertex in a way no split can join ([`landing`]); the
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
        crate::tessellate::face_surface(run.body, face),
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
    // One side: split at its apex where it lands on one (`landing`), else,
    // unless `landing_only`, at its point. Answers whether it was split; in
    // `landing_only` a side that does not land, or whose landing refuses,
    // is left for later.
    let mut step = |(a, b): Side, landing_only: bool| -> Result<bool, TessellateError> {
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
        // carry (the rectangle lane keeps the apex as one chart vertex per
        // column); any other end is one chart point in both triangles. Two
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
        let point = surface.eval(m[0], m[1]);
        let landed = match landing(face, (a, b), positions, triangles, point) {
            Ok(landed) => landed,
            Err(_) if landing_only => None,
            Err(e) => return Err(e),
        };
        if let Some(apex) = landed {
            let [(i, q), (j, r)] = flip(face, (a, b), apex, triangles);
            let (Some(c), Some(d)) = (charts[i], charts[j]) else {
                unreachable!(
                    "face {face:?}: both triangles on side {:?} are noted, read above",
                    (a, b)
                );
            };
            // The apex triangle's corner at the apex, with its chart point
            // and flag; the other triangle's corners as it holds them.
            let h = c[(q + 2) % 3];
            let (x, y, z) = (d[r], d[(r + 1) % 3], d[(r + 2) % 3]);
            charts[j] = Some([x, h, z]);
            charts[i] = Some([h, y, z]);
            pieces[i] = true;
            pieces[j] = true;
            return Ok(true);
        }
        if landing_only {
            return Ok(false);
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
        Ok(true)
    };
    // Every side that lands on an apex first, until none does, then the
    // rest in order: a cut moves the apex of the triangles it cuts to its
    // own point, so a side cut before one that lands could take that
    // side's apex away (and leave it a held vertex that is no corner), and
    // a flip mints nothing and moves no side's point. A flip does change
    // the triangles on four other sides, so which sides land is read
    // again after each.
    let mut rest = sides.to_vec();
    while let Some(k) = {
        let mut landed = None;
        for (k, &side) in rest.iter().enumerate() {
            if step(side, true)? {
                landed = Some(k);
                break;
            }
        }
        landed
    } {
        rest.remove(k);
    }
    for &side in &rest {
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
    // A piece is not a lattice triangle, so the rectangle lane's reason to
    // read no fold on its own does not reach it: every analytic face's
    // pieces are fold-read. A spline face's are held to its certificate
    // alone, as the spline arm holds its own triangles: that arm reads no
    // fold either (its winding census is the analytic arms'), so a split
    // piece there is held to what every other triangle of its face is.
    let outward = |p| match &row {
        ChartRow::Analytic(analytic) => Some(analytic.outward(sense, p).vec()),
        ChartRow::Spline { .. } => None,
    };
    held(face, made, &row, &outward, run)
}

/// **The pieces of a split, read as their face's lane reads a triangle**:
/// each on the face's certificate (`row`), and, where `outward` answers,
/// wound with the face.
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
    outward: &dyn Fn(Point3<f64>) -> Option<geom_core::Vec3<f64>>,
    run: &Run<'_>,
) -> Result<(), TessellateError> {
    let mut verdict = cert::FaceVerdict::new();
    let mut folded = false;
    for piece in pieces {
        let (tri, uv, singular) = (piece.map(|c| c.0), piece.map(|c| c.1), piece.map(|c| c.2));
        #[cfg(test)]
        tests::HELD.with(|n| n.set(n.get() + 1));
        let (bound, scale) = row.cert(tri, uv, singular);
        verdict.read(bound, run.delta, scale, run.eps);
        let normal = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
        folded |= outward(crate::validate::centroid(tri))
            .is_some_and(|n| crate::validate::wound_against(normal, n));
    }
    if folded {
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
///   wider than a quarter turn (`sizing::MAX_ANGULAR_STEP` caps every
///   chord and lattice step), but the trimmed lane's triangulation is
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
        | Surface::Cone { .. }
        | Surface::Sphere { .. }
        | Surface::Torus { .. } => surface.foot(mid),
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
        Surface::Cylinder { .. } => [copy(Real::atan2(y, x), chart[0]), h],
        Surface::Cone { .. } => {
            // The mirror nappe (`v < 0`) runs along −radial(u).
            let nappe = if h < 0.0 { -1.0 } else { 1.0 };
            [
                copy(Real::atan2(nappe * y, nappe * x), chart[0]),
                nappe * Real::sqrt(rho.powi(2) + h.powi(2)),
            ]
        }
        Surface::Sphere { .. } => [copy(Real::atan2(y, x), chart[0]), Real::atan2(h, rho)],
        Surface::Torus { ring, .. } => {
            let v = copy(Real::atan2(h, rho - ring.major_radius()), chart[1]);
            let quarter = 0.25 * turn;
            if (a[1] - b[1]).abs() >= half
                || (v - a[1]).abs() >= quarter
                || (v - b[1]).abs() >= quarter
            {
                return chart;
            }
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

/// **The vertex the patch holds that a side's split point lands on**:
/// the apex of one of the side's two triangles where a half of that
/// triangle on `point` is one whose winding f64 cannot read
/// (`validate::resolved_normal`, the read the face joins the mesh by):
/// `point` is then that apex to the rounding of its coordinates, and a
/// second copy of it would be a piece on two copies of one point. `None`
/// where every half the split makes can be wound.
///
/// That read takes no ε, so whether a side is split at its apex is a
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
/// into it is the split's own: a side cut first takes an apex that a
/// later side's point lands on out of that side's triangles, which
/// [`split`] forestalls by taking every side that lands first.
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
                <= cert::rounding_allowance(cert::coordinate_scale([at(h), point, point]))
    });
    match apexes[..] {
        _ if stray => Err(TessellateError::Triangulation { face }),
        [] => Ok(None),
        [z] => Ok(Some(z)),
        _ => Err(TessellateError::Triangulation { face }),
    }
}

/// **Splits side `(a, b)` at `apex`**, the third corner of one of its two
/// triangles: that triangle's two halves would hold the apex twice and
/// are no triangles, so the other triangle's two halves take their places,
/// both wound as it was, and nothing is appended. The side is then a side
/// of no triangle of the patch, as after [`cut`]. Answers the apex
/// triangle's index and the side's first corner in it, then the other's,
/// before the split; the apex triangle's index holds the half on the
/// side's second end, the other's the half on its first.
fn flip(face: FaceKey, (a, b): Side, apex: u32, triangles: &mut [[u32; 3]]) -> [(usize, usize); 2] {
    let on = on_side(triangles, (a, b));
    let [one, two] = on[..] else {
        unreachable!(
            "face {face:?}: the census splits side {:?}, which two of its triangles have, and {} have it",
            (a, b),
            on.len()
        );
    };
    let [(i, q), (j, r)] = if triangles[one.0][(one.1 + 2) % 3] == apex {
        [one, two]
    } else {
        [two, one]
    };
    let t = triangles[j];
    let (x, y, z) = (t[r], t[(r + 1) % 3], t[(r + 2) % 3]);
    triangles[j] = [x, apex, z];
    triangles[i] = [apex, y, z];
    [(i, q), (j, r)]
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
    use crate::chart_table::ChartRow;
    use crate::nurbs_cert::FaceBounds;
    use crate::sizing::Eps;
    use crate::types::TessellateError;
    use crate::walk::edge_key as side;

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
    /// cones of half-angle 0.1 to 1.2 on either nappe, a sphere and a ring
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
            surfaces.push(Surface::Cone {
                frame: frame(),
                half_angle: geom::HalfAngle::fixture(half_angle),
            });
        }
        for surface in &surfaces {
            let nappes: &[f64] = if matches!(surface, Surface::Cone { .. }) {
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
                Surface::Cone { .. } => ([7.0, 0.0], [0.5, 2.0]),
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
        let outward = |p| Some(analytic.outward(sense, p).vec());
        let none = |_| None;
        let uv = [[0.0, 0.5], [0.3, 0.5], [0.0, 1.5]];
        let tri = uv.map(|[u, v]| surface.eval(u, v));
        let reversed = [tri[0], tri[2], tri[1]];
        let ruv = [uv[0], uv[2], uv[1]];
        let run = |delta| Run {
            body: &body,
            bounds: &bounds,
            delta,
            eps: Eps::at(Tol::witness()),
        };
        // Which winding is outward is the face's sense: read it.
        let wound = |t: [Point3<f64>; 3]| {
            let n = (t[1] - t[0]).cross(t[2] - t[0]);
            n.dot(analytic.outward(sense, crate::validate::centroid(t)).vec()) > 0.0
        };
        let ((good, guv), (bad, buv)) = if wound(tri) {
            ((tri, uv), (reversed, ruv))
        } else {
            ((reversed, ruv), (tri, uv))
        };
        let piece = |t: [Point3<f64>; 3], uv: [[f64; 2]; 3]| {
            std::iter::once(core::array::from_fn(|q| (t[q], uv[q], false)))
        };
        assert!(
            held(face, piece(good, guv), &row, &outward, &run(0.1)).is_ok(),
            "within δ: held"
        );
        assert!(
            matches!(
                held(face, piece(good, guv), &row, &outward, &run(1e-6)),
                Err(TessellateError::CertificateExceeded { .. })
            ),
            "past δ: the certificate refuses"
        );
        assert!(
            matches!(
                held(face, piece(bad, buv), &row, &outward, &run(0.1)),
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
    /// and not a split list.
    #[test]
    fn the_census_refuses_a_face_using_a_side_three_times() {
        let body = sweep::test_support::cube::<f64>(1.0, Tol::witness());
        let keys: Vec<_> = body.faces().map(|(k, _)| k).collect();
        let (f, g) = (keys[0], keys[1]);
        let on = |a: u32, b: u32| [Some(a), Some(b), None];
        let faces = vec![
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
    }

    /// The pieces `held` reads while `body` meshes at δ with every side
    /// every face has inside split (`FORCED`), and the mesh.
    fn forced(body: &topo::Body<f64>, delta: f64) -> (usize, crate::Mesh) {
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
    fn revolved(profile: Vec<((f64, f64), f64)>) -> topo::Body<f64> {
        sweep::test_support::revolved_about_y(
            profile
                .into_iter()
                .map(|((x, y), b)| (geom_core::Point2::new(x, y), b))
                .collect(),
            sweep::Revolution::Full,
            Tol::witness(),
        )
    }

    /// `body` less the box `x ≥ 0.5`, which trims each of its curved faces.
    fn less_box(body: topo::Body<f64>) -> topo::Body<f64> {
        use sweep::test_support::{brick, finished};
        let tol = Tol::witness();
        let x = finished(
            "the box",
            brick::<f64>((0.5, 2.0), (-2.0, 2.0), (-2.0, 2.0), tol),
            tol,
        );
        let out = topo::boolean::subtract(&finished("the body", body, tol), &x, tol).unwrap();
        topo::Body::clone(&out.body().expect("a body is left").body)
    }

    /// **Every lane reads the pieces of its split, through `split`.** With
    /// every side every face has inside split (`FORCED`), each body
    /// meshes, is a closed manifold, and `held` reads pieces: on the walk
    /// and the rectangle lane (the 1.05 ball bored at radius 1, its bore
    /// walked and its torus wall a rectangle), on the trimmed lane's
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
                "the bored ball: the walk and the rectangle lane",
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

    /// **A side from a cone's apex splits on the rectangle lane** (the fix
    /// list's item 4). The rectangle lane holds the apex as one chart
    /// vertex per column, so the two triangles on an apex-to-rim side hold
    /// the apex at different `u`; it is one end all the same. A cone about
    /// `y` (apex at `(0, −1, 0)`) with every inside side split meshes, is
    /// a closed manifold, and the apex's triangles take split points.
    #[test]
    fn a_side_from_a_cones_apex_splits_on_the_rectangle_lane() {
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
    /// face, two triangles on a side across most of its tube, both wound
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
            [0.858_62, 1.002_137_28],
            [0.185_864, 3.764_659_04],
            [0.845_368, 0.873_177_48],
            [0.769_88, 3.882_559_76],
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
            eps: Eps::at(Tol::witness()),
        };
        let sense = body.get_face(face).unwrap().sense;
        let row = ChartRow::of(&body, face, surface, &bounds).unwrap();
        let ChartRow::Analytic(analytic) = &row else {
            panic!("a torus's row is analytic");
        };
        for t in &triangles {
            let p = t.map(|i: u32| positions[i as usize]);
            let n = (p[1] - p[0]).cross(p[2] - p[0]);
            assert!(
                !crate::validate::wound_against(
                    n,
                    analytic.outward(sense, crate::validate::centroid(p)).vec()
                ),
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
            eps: Eps::at(Tol::witness()),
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

    /// **A side whose foot is a vertex the patch holds splits there, and
    /// mints no second copy of it.** On the unit ball's sphere, the side
    /// (0, 1) between two points at latitude 1.31 just under half a turn
    /// apart passes through the pole axis, and the foot of its midpoint is the pole, the
    /// apex 2 of the side's first triangle; then the same at a regular
    /// vertex, two points at latitude 0.3 either side of `u` 1 with the
    /// apex at the foot of their midpoint. Each time the split appends no
    /// point and leaves two triangles, both on the apex, neither on the
    /// side, each wound f64 can read; minting the foot instead leaves a
    /// piece on two copies of the apex.
    #[test]
    fn a_split_at_a_held_vertex_mints_no_second_copy() {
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
                got.is_ok(),
                "{what}: the split holds its pieces, got {got:?}"
            );
            assert_eq!(positions.len(), 5, "{what}: no point is appended");
            assert_eq!(triangles.len(), 2, "{what}: two triangles, the side's");
            for t in &triangles {
                assert!(
                    t.contains(&2) && !(t.contains(&0) && t.contains(&1)),
                    "{what}: {t:?} is on the apex and not on the side"
                );
            }
            assert_eq!(
                crate::validate::first_unresolved(&positions, &triangles).map(|(t, _)| t),
                None,
                "{what}: every triangle's winding resolves"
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
    /// across it (1, 2) both split. In id order the pole side was cut
    /// first, which took the pole out of the across side's triangles, and
    /// the across side's point then landed on the pole as a vertex that
    /// is no corner: `Triangulation`; reversed, it meshed. Now both orders
    /// split the across side at the pole first: one point appended, the
    /// same triangles, every one wound.
    ///
    /// *Breaks if* the sides are split in the order given whatever lands.
    #[test]
    fn a_split_lands_its_sides_on_their_apexes_before_it_mints() {
        let (body, face, _) = the_ball_sphere();
        let bounds = FaceBounds::new();
        let run = Run {
            body: &body,
            bounds: &bounds,
            delta: 0.1,
            eps: Eps::at(Tol::witness()),
        };
        let mut got = Vec::new();
        for order in [[side(0, 1), side(1, 2)], [side(1, 2), side(0, 1)]] {
            let (mut positions, mut triangles, splits) = across_the_pole();
            super::split(face, &order, &splits, &run, &mut positions, &mut triangles)
                .unwrap_or_else(|e| panic!("{order:?}: the patch splits, got {e:?}"));
            assert_eq!(positions.len(), 6, "{order:?}: one point appended");
            assert_eq!(
                crate::validate::first_unresolved(&positions, &triangles),
                None,
                "{order:?}: every triangle wound"
            );
            got.push(as_set(&triangles));
        }
        assert_eq!(got[0], got[1], "both orders make the same triangles");
    }

    /// **`landing`'s refusing arms and its second half, read directly.**
    /// - *A stray vertex*, in the shape the split made before it took the
    ///   sides that land first: the reviewer's patch with the pole side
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
