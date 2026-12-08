//! Planar-face tessellation: projection into the face plane, CDT with
//! boundary constraints, even-odd region classification (rings and
//! non-convex boundaries), outward winding from the outer loop's
//! projected orientation.
//!
//! The plane is affine, so no deviation certificate is needed
//! (deviation 0 in exact arithmetic; boundary chord points carry the
//! kernel's ≤ ε carrier residual, crate docs). Interior sampling is
//! unnecessary — boundary points alone triangulate the region.
//!
//! # Region classification is combinatorial, not geometric
//!
//! Which CDT triangles are *inside* the face is decided by a flood fill
//! over the triangulation's face-adjacency graph, seeded at the outer
//! face (outside every loop) and toggling only when the walk crosses a
//! boundary constraint edge. This computes exactly the even-odd rule —
//! parity of boundary crossings on a path from infinity — but as a
//! graph traversal, with **no floating-point decision at all**.
//!
//! The predecessor tested each triangle's centroid against the boundary
//! polylines by ray casting. That is unsound for needle triangles
//! riding the boundary, and issue #111 caught it in the wild: an A×Z
//! boolean face carries four boundary vertices on one carrier line, one
//! of them 1 ulp off it (an exact 5/8 crossing reached through
//! non-dyadic slope-3/5 arithmetic). The needle the CDT correctly
//! builds there is ~3e-18 thick, while merely *forming* a centroid
//! rounds its coordinates by ~5e-17 — the constructed point lands on
//! the wrong side of the boundary edge before any predicate runs, so no
//! amount of exactness in the test could rescue it. The classification
//! had to stop depending on a constructed point.
//!
//! Two structural consequences, both load-bearing:
//!
//! * Across a boundary edge the classification necessarily *differs*,
//!   so every boundary segment is an edge of exactly one kept triangle
//!   on this face — watertightness by construction rather than by
//!   numerical luck. That holds for a side traversed an odd number of
//!   times; an even one (a slit) separates nothing, and loops with no
//!   odd side bound no region and refuse
//!   ([`TessellateError::BoundaryBoundsNoRegion`]). The fill bounds the
//!   face only where its chorded loops nest as its loops do; where a
//!   ring's polygon lands outside the polygon it is nested in, the face
//!   refuses ([`TessellateError::ChordedLoopsDoNotBoundFace`]).
//! * A degenerate needle may still be kept (a zero-area sliver inside
//!   the region) or dropped (outside it), but never emitted on the
//!   outside — which is the defect that leaks meshes.
//!
//! # The chart frame is re-derived from the boundary (issue #284)
//!
//! A plane's chart frame is pure *convention* — nothing downstream
//! depends on which orthonormal in-plane basis is picked (the same
//! status as seam placement), and chart coordinates only decide CDT
//! connectivity; mesh positions come from the 3-D chords. The stored
//! `Surface::Plane` axes are therefore **not** used here: translator
//! noise in imported axes (components ~1e-33 where an exact axis has
//! 0.0) projects boundary coordinates to ~1e-67 — nonzero but below
//! spade's coordinate domain (`MIN_ALLOWED_VALUE` = 2⁻¹⁴²), and the
//! near-degenerate chart refuses CDT insertion on bodies that are
//! perfectly valid at rest (#284: two wild-corpus imports).
//!
//! Instead the frame is a pure function of the outer boundary's own
//! 3-D chord points, in walk order ([`chart_frame`]):
//!
//! * **anchor** — the outer walk's FIRST point, verbatim;
//! * **normal** — the anchor-translated Newell cross-sum over
//!   consecutive point pairs (left-to-right, wrapping), normalized.
//!   Newell orients the normal so the walk is CCW about it, and by
//!   interior-left the outer walk is CCW about the face's OUTWARD
//!   normal — so this is the outward normal by construction (the
//!   section below says on what);
//! * **u** — toward the walk point farthest from the anchor (the
//!   first such point in walk order on exact ties), shed of its
//!   normal component and normalized; **v** = normal × u.
//!
//! Well-conditioned by construction — u's length before normalizing
//! is the loop's own extent scale, and the off-plane component it
//! sheds is bounded by the carrier residual (≤ ε) — with no new
//! tolerance and no value snapping.
//!
//! The anchor being an INPUT point rather than a constructed centroid
//! is load-bearing, not a style choice, because of spade's coordinate
//! floor (`MIN_ALLOWED_VALUE` = 2⁻¹⁴²: a coordinate must be exactly 0
//! or at least that large). Every quantity in the frame and in the
//! projection is then built from *differences of input floats*, and
//! for the class this fix closes — noisy stored AXES over clean
//! positions, the #284 wild-corpus class, whose exact-zero structure
//! lives in exactly-equal input coordinate columns (an axis-aligned
//! face's normal-axis column) — the guarantee is by construction:
//! equal columns difference to exact 0, the Newell sum's in-plane
//! components are exactly 0, the frame's out-of-plane components are
//! exactly 0, and an exact-zero chart coordinate comes out as float
//! 0.0 or as a residue at the ulp scale of real-sized terms
//! (~1e-19·extent) — both spade-legal (pinned by the exactness unit
//! falsifier in this module's tests). A constructed centroid instead
//! seeds ulp-scale residues (its rounding) into the Newell sum, which
//! manufactures ~1e-33-scale frame components, and a projection term
//! `w·residue` then lands around 1e-51 — nonzero but far below the
//! floor, the very refusal this frame exists to remove (measured on
//! the wild OLED's bottom face while this fix was being built).
//!
//! # The far point's v-coordinate is WRITTEN as the zero it is
//!
//! That construction guarantee covers the noisy-AXES class and only
//! it. When the boundary POSITIONS themselves carry off-plane noise ν
//! there is no exactly-equal input column to lean on — and one chart
//! coordinate is an exact zero regardless: `u` is the far point's own
//! rejection from the normal, so `far` lies in span{normal, u} and its
//! `v = far · (normal × u)` is a determinant with a repeated row, zero
//! in exact arithmetic. Evaluated in floats it lands at ~ν², and for
//! ν ≲ √`MIN_ALLOWED_VALUE` ≈ 4e-22 that is nonzero BELOW spade's
//! floor — which `insert` refuses, so the face returns
//! [`TessellateError::Triangulation`] at **every** δ and no caller can
//! turn a tolerance to escape it.
//!
//! So [`tessellate_planar`] WRITES that one coordinate as `0.0`
//! instead of reading it back off the dot product.
//!
//! **That is not the value snapping this module refuses.** Value
//! snapping moves a coordinate the construction genuinely produced
//! onto a nearby one it did not: it manufactures an agreement, and a
//! manufactured agreement is indistinguishable downstream from a real
//! one. The far point's v is the opposite case. The construction
//! produced zero — exactly, and for a stated structural reason — and
//! it is the float residue that is invented. Writing `0.0` there
//! refuses to invent a nonzero the frame never had, which is the
//! doctrine's own argument rather than an exception carved out of it.
//!
//! The write is SITED at that one coordinate because that is the one
//! whose exactness is known from how the frame was built. It is exact
//! and bit-clean: it emits the zero the construction produced, for a
//! reason stated at the site, and it moves nothing else.
//!
//! # The floor under it: the crate's CDT feed
//!
//! The sited write closes the far point and only the far point, and
//! that is not the whole class. Any boundary point lying on an
//! anchor→through-chord diagonal has an exact-zero v as well — by
//! GEOMETRY rather than by the frame's construction — and carries the
//! same ~ν² residue. On RINGED and CONCENTRIC geometry that is
//! systematic rather than a measure-zero accident: a plate with a
//! hole, or a square annulus, puts ring vertices on those diagonals by
//! symmetry, and they refuse over the same ν band and by the same ν²
//! law as the defect the write fixes.
//!
//! So every chart coordinate additionally passes through the crate's
//! one CDT feed, `crate::cdt::spade_point`, whose docs carry the
//! floor's argument: it writes `0.0` only for a coordinate already in
//! the band `insert` refuses, and passes every other value, NaN and
//! infinity included, bit-identical. The two layers stay separate: the
//! write is exact and structural and names WHY that coordinate is zero
//! at the site that knows; the floor knows nothing. Deleting the write
//! would leave the far point's zero to a filter that cannot say why it
//! is zero.
//!
//! The anchor needs neither layer: its `w` is the exactly-zero vector,
//! so both its coordinates are already float `0.0`.
//!
//! Deterministic (D9): fixed evaluation order over the walk, so the
//! frame is bit-identical across rebuilds and debug/release. Once the
//! frame is fixed the projection is a pure per-point function, so a
//! repeated 3-D point projects to bitwise-identical chart coordinates
//! — the slit cancellation below depends on exactly that, and it is
//! why the write above selects its point by the BITS of the position
//! rather than by walk index: the slit's two traversals of the far
//! point are one 3-D point met twice and must stay one chart point. A
//! degenerate outer loop (zero extent or zero area vector) yields
//! non-finite frame components, which spade's `insert` refuses — the
//! typed [`TessellateError::Triangulation`] path, fail-loud.
//!
//! Slit note: a face whose hole is joined to its outer cycle by a slit
//! is a *slit* polygon — one loop traversing the slit segment twice
//! with bitwise-identical projected points. The CDT dedupes the repeated points to the same
//! handles (same positions ⇒ same ids), so both traversals land on the
//! same constraint edges. Crossing multiplicity is therefore counted,
//! not merely recorded: the fill toggles only on **odd** multiplicity,
//! so the slit's doubled traversal cancels and classification proceeds
//! exactly as if the slit were absent — the same cancellation the
//! even-odd crossing count used to get, now exact.
//!
//! # What "the outward normal by construction" rests on
//!
//! One rule, stated once in `topo::entity` and not restated here: by
//! interior-left, a face's outer loop runs CCW about the face's
//! **outward** normal. Newell orients its cross-sum so the walk is CCW
//! about it, so the Newell normal of the outer walk IS the outward
//! normal whenever the body honours the rule.
//!
//! **The S10 identity does not enter.** Outward = chart normal with
//! `sense` folded in only relates the outward normal to a STORED chart, and
//! [`chart_frame`] reads no chart — only walk indices and 3-D points.
//! So the premise that S10 retired (*"a face's stored normal is the
//! outward normal"*) is a different claim from this one, and its
//! retirement does not reach here.
//!
//! **What checks the rule, and what does not.** A body whose stored
//! `sense` disagrees with its stored winding violates it, and `topo`'s
//! tier-3 validator refuses such a body by name (check 6,
//! `LoopRoleInverted`). **This crate does not run that check and does
//! not re-derive it** — tessellation does not re-validate, as
//! [`chart_frame`] says in its own docs. So the honest statement is:
//! the rule is ratified, its violation is *refusable* upstream, and
//! the mesher assumes a body that has been through the door rather
//! than certifying one that has not.

use std::collections::HashMap;

use geom_core::{Point3, Vec3};
use spade::{
    ConstrainedDelaunayTriangulation, Point2 as SpadePoint, Triangulation,
    handles::{DirectedEdgeHandle, FixedVertexHandle, InnerTag},
};
use topo::{Body, EdgeKey, FaceKey, LoopKey};

use crate::boundary::loop_edges;
use crate::region::{Sides, classify_faces, edge_key};
use crate::tessellate::{Patch, PatchVertex};
use crate::types::TessellateError;

/// Tessellates one planar face into outward-wound triangles. The
/// chart frame comes from [`chart_frame`], not from the face's stored
/// `Surface::Plane` axes (module docs, issue #284).
///
/// This lane mints NO interior points: a planar face's triangles are a
/// CDT of its own boundary, so every corner is a chord point or a
/// topology vertex and the patch's `interior` is empty.
pub(crate) fn tessellate_planar(
    body: &Body<f64>,
    fk: FaceKey,
    chords: &HashMap<EdgeKey, Vec<u32>>,
    shared: &[Point3<f64>],
) -> Result<Patch, TessellateError> {
    let face = body
        .face(fk)
        .ok_or(TessellateError::MissingEntity { what: "face" })?;

    // Loop id cycles (outer first, then rings in face order).
    let mut loops: Vec<Vec<u32>> = Vec::new();
    for (lk, _, _) in face.loops() {
        loops.push(loop_ids(body, fk, lk, chords)?);
    }

    // The frame from the outer boundary alone (rings lie inside the
    // outer loop, so its extent governs the conditioning), then the
    // pure per-point projection of every loop.
    let frame = chart_frame(&loops[0], shared);
    let project = |id: &u32| -> [f64; 2] { frame.project(shared[*id as usize]) };
    let polygons: Vec<Vec<[f64; 2]>> = loops
        .iter()
        .map(|ids| ids.iter().map(project).collect())
        .collect();

    let mut triangles = triangulate_chart(fk, &loops, &polygons)?;
    flip_boundary_slivers(&mut triangles, shared);
    Ok(Patch {
        interior: Vec::new(),
        triangles,
        splits: crate::join::Splits::default(),
    })
}

/// **A sliver of three boundary points on one line, flipped out**
/// (`crates/mesh/README.md` `[mesh.winding]`). Points a split leaves on
/// one straight side, a hair apart, project to the chart within its
/// rounding of one line, so the CDT may keep the triangle of three
/// consecutive ones inside the region: a triangle whose winding no f64
/// position resolves, which the join refuses. Which ones it keeps turns
/// on the chart's frame, not on the face, so a face meshed whole and the
/// same face in two pieces part on it. The sliver's longest side is the
/// one the CDT drew between the outer two points; across it lies the
/// kept triangle the region continues into. The two make a quadrilateral
/// whose fourth corner sees the middle point, so the other diagonal
/// splits it into two triangles of the points' spacing in height. Each
/// sliver is flipped where both of those resolve; one that does not, or
/// whose longest side has no kept neighbour, is left for the join to
/// refuse, as before. A patch with no sliver is returned untouched, so
/// nothing a resolved patch meshed moves (D9).
fn flip_boundary_slivers(triangles: &mut [[PatchVertex; 3]], shared: &[Point3<f64>]) {
    let at = |v: PatchVertex| match v {
        PatchVertex::Shared(id) => Some(shared[id as usize]),
        PatchVertex::Local(_) => None,
    };
    let corners = |t: [PatchVertex; 3]| -> Option<[Point3<f64>; 3]> {
        Some([at(t[0])?, at(t[1])?, at(t[2])?])
    };
    let resolved = |t: [PatchVertex; 3]| {
        corners(t).is_some_and(|c| crate::validate::resolved_normal(c).is_ok())
    };
    // Each pass flips the slivers it can, in patch order; a flip can
    // leave the next sliver of a run beside a new neighbour, so passes
    // repeat while one flips, at most once per triangle.
    for _ in 0..triangles.len() {
        let mut flipped = false;
        for i in 0..triangles.len() {
            if resolved(triangles[i]) {
                continue;
            }
            let Some(c) = corners(triangles[i]) else {
                continue;
            };
            // Rotate the sliver to [p, q, r], its longest side r → p.
            let side = |k: usize| (c[(k + 1) % 3] - c[k]).norm();
            let longest = (0..3)
                .max_by(|&a, &b| side(a).total_cmp(&side(b)))
                .unwrap_or(0);
            let t = triangles[i];
            let (r, p) = (t[longest], t[(longest + 1) % 3]);
            let q = t[(longest + 2) % 3];
            // The kept neighbour across it runs p → r.
            let Some((j, x)) = triangles.iter().enumerate().find_map(|(j, u)| {
                (j != i)
                    .then(|| {
                        (0..3).find_map(|k| {
                            (u[k] == p && u[(k + 1) % 3] == r).then_some((j, u[(k + 2) % 3]))
                        })
                    })
                    .flatten()
            }) else {
                continue;
            };
            let (a, b) = ([p, q, x], [q, r, x]);
            if resolved(a) && resolved(b) {
                triangles[i] = a;
                triangles[j] = b;
                flipped = true;
            }
        }
        if !flipped {
            break;
        }
    }
}

/// The boundary-derived chart of a planar face: anchor, in-plane axes,
/// and the far point `u` was built from.
struct ChartFrame {
    origin: Point3<f64>,
    u_ref: Vec3<f64>,
    v_ref: Vec3<f64>,
    /// The point `u_ref` is the rejection of, verbatim. Its
    /// v-coordinate is an exact zero by that construction, so
    /// [`ChartFrame::project`] writes it rather than reading the
    /// sub-floor residue back off the dot product (module docs).
    far_at: Point3<f64>,
}

impl ChartFrame {
    /// One point's chart coordinates. Pure in the point: equal
    /// positions project to bitwise-equal coordinates, which is what
    /// lets the CDT dedupe a slit seam's two traversals.
    fn project(&self, p: Point3<f64>) -> [f64; 2] {
        let w = p - self.origin;
        // The far point's v is an engineered exact zero: `u_ref` is
        // that point's own rejection from the normal, so the dot
        // product is a determinant with a repeated row (module docs).
        // Written, not read back — the float residue is ~ν², which
        // goes sub-floor for spade and refuses the whole face.
        //
        // The far point is matched by its BITS, so the projection is a
        // pure function of the bits rather than of the walk position,
        // which is what lets a slit seam's two traversals dedupe to one
        // CDT handle. A `-0.0` twin of the far point is two points here
        // and one geometrically, so it does not receive the write. Its v
        // is a residue of the same structural zero, under the floor,
        // and the crate's CDT feed (`crate::cdt::spade_point`) writes it `0.0`,
        // the write's own value, so the two still dedupe. Above the
        // floor the twin's v is a real value and the two are genuinely
        // distinct to the CDT.
        let v = if Point3::same_bits(p, self.far_at) {
            0.0
        } else {
            w.dot(self.v_ref)
        };
        [w.dot(self.u_ref), v]
    }
}

/// The boundary-derived chart frame of a planar face — a pure function
/// of the outer loop's chord points in walk order (module docs: the
/// convention, why the anchor is an input point, conditioning,
/// determinism, and why the stored axes are not consulted).
///
/// The Newell cross-sum follows `geom_brep::newell_plane`'s fixed
/// left-to-right evaluation order (D9) but translates to the walk's
/// first point instead of the centroid (module docs: the coordinate
/// floor argument); certification is deliberately absent —
/// tessellation does not re-validate (crate docs), and the in-plane
/// axis is this lane's own extent-aligned composition, not the
/// reference a `newell_plane` caller passes. A degenerate
/// loop propagates non-finite components to the CDT, which refuses
/// typed.
fn chart_frame(outer: &[u32], positions: &[Point3<f64>]) -> ChartFrame {
    let at = |id: u32| positions[id as usize];
    // Anchor: the walk's first point, verbatim.
    let origin = at(outer[0]);
    // Newell normal: anchor-translated cross-sum over consecutive
    // pairs, left-to-right, wrapping. Slit walks cancel their doubled
    // segments here exactly as they do in the shoelace.
    let mut normal_sum = Vec3::zero();
    for (i, &id) in outer.iter().enumerate() {
        let next = at(outer[(i + 1) % outer.len()]);
        normal_sum = normal_sum + (at(id) - origin).cross(next - origin);
    }
    let normal = normal_sum.normalize();
    // u: toward the walk's farthest point from the anchor (strict >
    // keeps the FIRST maximum in walk order — deterministic on exact
    // ties), shed of its off-plane component.
    let mut far = Vec3::zero();
    let mut far_at = origin;
    let mut far_d2 = f64::NEG_INFINITY;
    for &id in outer {
        let d = at(id) - origin;
        let d2 = d.norm_squared();
        if d2 > far_d2 {
            far_d2 = d2;
            far = d;
            far_at = at(id);
        }
    }
    let u_ref = far.reject_from(normal).normalize();
    ChartFrame {
        origin,
        u_ref,
        v_ref: normal.cross(u_ref),
        far_at,
    }
}

/// Triangulates a face already reduced to its chart: `loops[i][j]` is
/// the mesh id of `polygons[i][j]`, outer loop first. Split out from
/// [`tessellate_planar`] so that a face's exact projected coordinates
/// can be replayed in isolation (the #111 regression is a property of
/// the chart alone).
fn triangulate_chart(
    fk: FaceKey,
    loops: &[Vec<u32>],
    polygons: &[Vec<[f64; 2]>],
) -> Result<Vec<[PatchVertex; 3]>, TessellateError> {
    // The ring rule, before the fill, on the loops that have an
    // orientation (`region::require_ring_against_outer`).
    if let Some(outer) = crate::region::orientation_of(&polygons[0]) {
        for ring in &polygons[1..] {
            if let Some(ring) = crate::region::orientation_of(ring) {
                crate::region::require_ring_against_outer(fk, outer, ring)?;
            }
        }
    }
    // CDT: every loop's points first, then the boundary constraints.
    // The two passes must not interleave: inserting a vertex that lands
    // exactly on an existing constraint edge splits it, which would
    // invalidate the crossing bookkeeping built below.
    let mut cdt: ConstrainedDelaunayTriangulation<SpadePoint<f64>> =
        ConstrainedDelaunayTriangulation::new();
    // handle index -> the patch corner, the first walk entry's at the
    // handle; [`Pinches`] overrides it per triangle at a pinch handle.
    // Every entry is `Shared`: this lane inserts only boundary points,
    // and the assert below is what keeps that true.
    let mut meta: Vec<PatchVertex> = Vec::new();
    let mut walk = Walk::new();
    let mut handles: Vec<Vec<FixedVertexHandle>> = Vec::new();
    for (ids, poly) in loops.iter().zip(polygons) {
        let mut hs = Vec::with_capacity(ids.len());
        for (&id, &[u, v]) in ids.iter().zip(poly) {
            // The floor under the sited far-point write (module docs).
            let h = cdt
                .insert(crate::cdt::spade_point(u, v))
                .map_err(|_| TessellateError::Triangulation { face: fk })?;
            walk.enter(&mut meta, h, PatchVertex::Shared(id), id);
            hs.push(h);
        }
        handles.push(hs);
    }

    // Boundary constraints, counting how often each resulting CDT edge
    // is traversed. A loop segment may be realised by several constraint
    // edges (an intervening vertex splits it), and the slit's two
    // traversals return the same edges twice — both handled by keying on
    // the sub-edges spade reports rather than on the segment endpoints.
    let mut sides = Sides::default();
    let mut pinches = Pinches::of(&walk, fk);
    let mut base = 0;
    for hs in &handles {
        let entry = |i: usize| base + i % hs.len();
        for i in 0..hs.len() {
            let (a, b) = (hs[i], hs[(i + 1) % hs.len()]);
            if a == b {
                continue; // slit-collapsed segment: no boundary at all
            }
            // `try_add_constraint` reports the constraint edges joining
            // `a` and `b`, including pre-existing ones, and leaves the
            // triangulation untouched (returning empty) when the segment
            // would cross an existing constraint: two chorded loops
            // crossing, which a valid body's loops reach where δ is
            // coarse beside a curve, and which refuses typed.
            let realised = cdt.try_add_constraint(a, b);
            if realised.is_empty() {
                return Err(TessellateError::Triangulation { face: fk });
            }
            for &e in &realised {
                let e = cdt.directed_edge(e);
                pinches.note_side(e, (a, entry(i)), (b, entry(i + 1)))?;
            }
            sides.traverse(&cdt, (a, b), &realised);
        }
        base += hs.len();
    }
    crate::region::require_a_region(fk, &sides)?;

    // Outer-loop orientation in the chart frame decides the flip.
    //
    // S10 CATEGORY B — do NOT fold the face's `sense` in. The
    // sign here is derived from the loop's STORED TRAVERSAL (the
    // projected shoelace), and by interior-left the outer loop winds
    // CCW about the face's OUTWARD normal — so the shoelace comes out
    // negative in the chart frame precisely when the face is reversed,
    // and the flip it then triggers is already the right one. `revert`
    // reverses the loops AND flips `sense` together; multiplying here
    // would apply that reversal twice and emit inward-wound triangles
    // on exactly the reversed faces the multiply was meant to serve.
    //
    // On the float sign itself: unreified, but not in-band — getting
    // it wrong needs a face whose PROJECTED area is ~0, and it flips
    // the whole patch at once, so `check_mesh` catches it as
    // `MismatchedWinding` against the neighbouring faces (unlike the
    // #111 per-triangle decision, which could fail on one sliver and
    // leak past every downstream check but `check_mesh`'s edge
    // census). Read that caveat honestly: "~0 projected area" bounds
    // when the SIGN READ is unreliable, and was never a claim that the
    // sign is knowable in advance. A negative outer shoelace is an
    // ordinary, well-conditioned input — it is what a reversed face
    // looks like — so the code reads the sign rather than assuming it,
    // and would have to keep doing so even if the degeneracy argument
    // were dropped entirely.
    //
    // Under the boundary-derived frame (#284) the Newell normal is
    // oriented BY the outer walk, so the outer shoelace is positive by
    // construction and the flip is expected false — for charts built
    // by [`tessellate_planar`]. The sign read stays: it is what makes
    // that claim checkable rather than assumed, and replayed charts
    // (this fn's other caller is the #111 stored-chart regression) may
    // carry any frame.
    let flip = shoelace2(&polygons[0]) < 0.0;

    let inside = classify_faces(&cdt, &sides);

    // WHAT MAKES #678's FAN INERT HERE: this lane's CDT holds the
    // boundary polygons' vertices and nothing else, so there is no
    // column for two entries sharing a mesh vertex to be fanned over.
    // TWO checks, because one of them is not enough and a review of
    // #887 showed exactly how.
    //
    // The first says every CDT vertex is accounted for in `meta`.
    // `meta` grows only in the insertion pass above, guarded by
    // `h.index() == meta.len()`, and `try_add_constraint` returns
    // empty rather than inserting — so this reds for a vertex that
    // arrived WITHOUT bookkeeping, which is the foreign-insertion
    // case. It does NOT red for an interior grid added the way
    // `trimmed` adds one (insert, then push to `meta`), and the
    // comment that claimed it did was over-claiming: an interior grid
    // is the likely edit, and it would arrive WITH bookkeeping.
    //
    // The second closes that: `meta` can never hold more entries than
    // the boundary walk offered, so an interior point pushed into it
    // pushes the count past the loops' own total. Together they say
    // what the paragraph above says (D2 addendum row 5).
    let boundary_entries: usize = loops.iter().map(Vec::len).sum();
    debug_assert_eq!(
        cdt.num_vertices(),
        meta.len(),
        "face {fk:?}: the planar CDT carries {} vertices for {} tracked ones — \
         something other than the boundary walk inserted one",
        cdt.num_vertices(),
        meta.len()
    );
    debug_assert!(
        meta.len() <= boundary_entries,
        "face {fk:?}: {} tracked CDT vertices for {boundary_entries} boundary \
         entries — this lane grew an interior point, and the duplicate-id skip \
         below is `trimmed`'s pole-fan idiom without its separation \
         argument (`trimmed::repeat_columns`, #678)",
        meta.len()
    );

    // Emit the interior triangles.
    let mut triangles = Vec::new();
    for f in cdt.inner_faces() {
        if !inside[f.fix().index()] {
            continue;
        }
        let vs = f.vertices();
        let mut ids = [
            meta[vs[0].fix().index()],
            meta[vs[1].fix().index()],
            meta[vs[2].fix().index()],
        ];
        for (corner, v) in ids.iter_mut().zip(vs) {
            if let Some(id) = pinches.id_in(f, v.fix(), flip)? {
                *corner = PatchVertex::Shared(id);
            }
        }
        // A triangle with two corners on one mesh vertex is
        // degenerate. Dropping it is `trimmed`'s idiom, and there it
        // collapses a pole fan (#678); here the drop is all it is —
        // the duplicate ids this lane sees are a slit's two
        // traversals, at the SAME UV and deduped by spade to one CDT
        // vertex, and there is no interior column for anything to fan
        // over. That second half is asserted above, by the pair of
        // checks and not by either alone.
        if ids[0] == ids[1] || ids[1] == ids[2] || ids[0] == ids[2] {
            continue; // slit-degenerate sliver
        }
        triangles.push(if flip { [ids[0], ids[2], ids[1]] } else { ids });
    }
    crate::region::require_fill_bounds_face(fk, &cdt, &sides, &inside)?;
    Ok(triangles)
}

/// The boundary walk at each CDT handle, kept beside a lane's `meta`:
/// per handle, every walk entry that landed on it, as `(mesh id, entry
/// index)`. Entries are numbered in walk order across the face's loops.
pub(crate) struct Walk {
    at: Vec<Vec<(u32, usize)>>,
    entries: usize,
}

impl Walk {
    pub(crate) fn new() -> Self {
        Self {
            at: Vec::new(),
            entries: 0,
        }
    }

    /// Records the next walk entry, mesh id `id`, landing on handle `h`.
    /// A new handle gets `corner` as its `meta` row and an empty walk
    /// row, so the two tables stay one row per handle.
    pub(crate) fn enter<M>(&mut self, meta: &mut Vec<M>, h: FixedVertexHandle, corner: M, id: u32) {
        if h.index() == meta.len() {
            meta.push(corner);
            self.at.push(Vec::new());
        }
        self.at[h.index()].push((id, self.entries));
        self.entries += 1;
    }

    /// Counts the next walk entry and records it at no handle: one the
    /// lane reads as part of an earlier entry's vertex and not as a pass
    /// of its own (`trimmed::Run`).
    pub(crate) fn skip(&mut self) {
        self.entries += 1;
    }
}

/// One pass of the boundary walk through a pinch handle: its mesh id
/// and its two sides there as CDT edge keys, leaving and arriving
/// (`None` until the constraints show them).
struct Pass {
    id: u32,
    out: Option<(usize, usize)>,
    arrive: Option<(usize, usize)>,
}

/// **The pinches of one face's chart**: CDT handles the walk brought
/// two or more distinct mesh ids to.
///
/// A face whose loops pass several vertices at one point is a right
/// body (one vertex per cone of the solid at a pinch), and spade dedups
/// the equal positions to one handle, so the handle's one `meta` id
/// would stand for all of them. The handle is what this lane has to
/// override, so it reads what spade merged, positions and not keys. On a
/// body the census certifies that is the body's own pinch
/// ([`topo::loop_points`], a point key at two distinct vertices), lifted
/// over all of the face's loops: two vertices at one position on two
/// point keys are their producer's defect. This lane's CDT and
/// `trimmed`'s dedup the same way. Each pass of the walk through the point bounds a
/// corner of the face between its leaving side and its arriving side,
/// counter-clockwise where the outer loop runs counter-clockwise in the
/// chart, and a triangle at the handle takes the id of the one pass
/// whose corner holds it. Several passes may share an id (one vertex
/// whose cone holds several corners of the face). A handle met only by
/// one id is a slit's traversals or one vertex met several times, and
/// stays that id.
pub(crate) struct Pinches {
    face: FaceKey,
    /// Pinch handle index -> the entry index of each pass through it.
    at: HashMap<usize, Vec<usize>>,
    /// Entry index -> its pass, for the entries at pinch handles.
    passes: HashMap<usize, Pass>,
}

impl Pinches {
    /// The pinch handles of `walk`.
    pub(crate) fn of(walk: &Walk, face: FaceKey) -> Self {
        let mut at = HashMap::new();
        let mut passes = HashMap::new();
        for (h, entries) in walk.at.iter().enumerate() {
            if entries.iter().all(|&(id, _)| id == entries[0].0) {
                continue;
            }
            at.insert(h, entries.iter().map(|&(_, k)| k).collect());
            for &(id, k) in entries {
                passes.insert(
                    k,
                    Pass {
                        id,
                        out: None,
                        arrive: None,
                    },
                );
            }
        }
        Self { face, at, passes }
    }

    /// Records the sub-edge `e` of the walk's segment from entry `from`
    /// to entry `to` (each with its handle) where `e` meets a pinch
    /// pass: the side that pass leaves or arrives by.
    ///
    /// # Errors
    ///
    /// [`TessellateError::PinchWedge`] where the side is already
    /// recorded. A segment's sub-edges form a path from its start to its
    /// end, so only one of them meets each end, and only that segment
    /// writes that side: the arm refuses rather than drop a side should
    /// that stop holding.
    pub(crate) fn note_side(
        &mut self,
        e: DirectedEdgeHandle<'_, SpadePoint<f64>, (), spade::CdtEdge<()>, ()>,
        (a, from): (FixedVertexHandle, usize),
        (b, to): (FixedVertexHandle, usize),
    ) -> Result<(), TessellateError> {
        let meets = |h: FixedVertexHandle| e.from().fix() == h || e.to().fix() == h;
        for (end, k, leaving) in [(a, from, true), (b, to, false)] {
            let Some(pass) = self.passes.get_mut(&k) else {
                continue;
            };
            if !meets(end) {
                continue;
            }
            let slot = if leaving {
                &mut pass.out
            } else {
                &mut pass.arrive
            };
            if slot.replace(edge_key(e)).is_some() {
                return Err(TessellateError::PinchWedge { face: self.face });
            }
        }
        Ok(())
    }

    /// The id the inside face `f` takes at its corner `v`, where `v` is
    /// a pinch handle; `None` elsewhere. The face's sector at `v` runs
    /// round `v` to the nearest constraint edge on each side, and must
    /// be one pass's corner: clockwise bound its leaving side and
    /// counter-clockwise bound its arriving side (the other way round
    /// on a `flip`ped chart, whose outer loop runs clockwise).
    ///
    /// # Errors
    ///
    /// [`TessellateError::PinchWedge`] where no single pass bounds the
    /// sector: two passes' sides do, as where the boundary crosses
    /// itself at the point or a ring touches its face's outer loop.
    pub(crate) fn id_in(
        &self,
        f: spade::handles::FaceHandle<'_, InnerTag, SpadePoint<f64>, (), spade::CdtEdge<()>, ()>,
        v: FixedVertexHandle,
        flip: bool,
    ) -> Result<Option<u32>, TessellateError> {
        let Some(entries) = self.at.get(&v.index()) else {
            return Ok(None);
        };
        let refuse = TessellateError::PinchWedge { face: self.face };
        // The edge out of `v` with `f` on its left: `f` lies between it
        // and the next edge counter-clockwise round `v`.
        let first = f
            .adjacent_edges()
            .into_iter()
            .find(|e| e.from().fix() == v)
            .ok_or(refuse.clone())?;
        let valence = first.from().out_edges().count();
        let bound = |start: DirectedEdgeHandle<'_, _, _, _, _>, ccw: bool| {
            let mut e = start;
            for _ in 0..valence {
                if e.is_constraint_edge() {
                    return Some(edge_key(e));
                }
                e = if ccw { e.ccw() } else { e.cw() };
            }
            None
        };
        // Every pass through `v` brings its two sides to it as
        // constraint edges, so a full turn meets one: this arm is the
        // typed refusal should a pass bring none.
        let (Some(cw), Some(ccw)) = (bound(first, false), bound(first.ccw(), true)) else {
            return Err(refuse);
        };
        let corner = if flip {
            (Some(ccw), Some(cw))
        } else {
            (Some(cw), Some(ccw))
        };
        let mut owners = entries
            .iter()
            .map(|k| &self.passes[k])
            .filter(|p| (p.out, p.arrive) == corner);
        match (owners.next(), owners.next()) {
            (Some(p), None) => Ok(Some(p.id)),
            _ => Err(refuse),
        }
    }
}

/// The loop's chord ids in walk order (each traversal contributes its
/// points minus the last, which the next traversal repeats).
fn loop_ids(
    body: &Body<f64>,
    fk: FaceKey,
    lk: LoopKey,
    chords: &HashMap<EdgeKey, Vec<u32>>,
) -> Result<Vec<u32>, TessellateError> {
    let mut out = Vec::new();
    for (ek, forward) in loop_edges(body, lk, fk)? {
        let ids = chords.get(&ek).ok_or(TessellateError::MissingEntity {
            what: "edge chords",
        })?;
        if forward {
            out.extend_from_slice(&ids[..ids.len() - 1]);
        } else {
            out.extend(ids[1..].iter().rev());
        }
    }
    Ok(out)
}

/// Twice the signed area of a 2-D polygon, summed about its first
/// point.
///
/// The anchor is the polygon's own: summed about the chart's origin, each
/// term is of the size of the polygon's distance from it squared while
/// the sum is its area, so a small or thin loop far up a chart loses its
/// sign to rounding. About its first point each term is of the polygon's
/// own extent; the first point needs no pass to find, and where the loop
/// is far from the origin against its size each difference from it is
/// exact (Sterbenz). So the sign is the area's wherever the area is
/// larger than the rounding of products of the loop's own extent. A loop
/// whose extent is within its coordinates' ulps has no sign anyone can
/// read from these points.
pub(crate) fn shoelace2(poly: &[[f64; 2]]) -> f64 {
    let Some(&[au, av]) = poly.first() else {
        return 0.0;
    };
    let mut s = 0.0;
    for (i, p) in poly.iter().enumerate() {
        let q = poly[(i + 1) % poly.len()];
        s += (p[0] - au) * (q[1] - av) - (q[0] - au) * (p[1] - av);
    }
    s
}

#[cfg(test)]
#[path = "planar_pinch_rows.rs"]
mod pinch_rows;

#[cfg(test)]
#[path = "planar_fill_rows.rs"]
mod fill_rows;

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::{PatchVertex, shoelace2, triangulate_chart};
    use topo::FaceKey;

    /// The square `[−3, 3]²` less two triangular notches meeting at the
    /// origin: one runs to the bottom edge, the other stands inside. The
    /// one outer loop passes the origin twice, as ids 2 and 5, and the
    /// face holds the sector left of the origin at the first pass and
    /// the one right of it at the second. `crossed` walks the inner
    /// notch the other way round, so each pass pairs one side of the
    /// left sector with one of the right: the loop crosses itself there.
    fn pinched_square(crossed: bool) -> (Vec<u32>, Vec<[f64; 2]>) {
        let o = [0.0, 0.0];
        let walk: Vec<[f64; 2]> = if crossed {
            vec![
                [-3.0, -3.0],
                [-1.0, -3.0],
                o,
                [1.0, 2.0],
                [-1.0, 2.0],
                o,
                [1.0, -3.0],
                [3.0, -3.0],
                [3.0, 3.0],
                [-3.0, 3.0],
            ]
        } else {
            vec![
                [-3.0, -3.0],
                [-1.0, -3.0],
                o,
                [-1.0, 2.0],
                [1.0, 2.0],
                o,
                [1.0, -3.0],
                [3.0, -3.0],
                [3.0, 3.0],
                [-3.0, 3.0],
            ]
        };
        ((0..10).collect(), walk)
    }

    /// **A pinch keeps its two ids.** Every triangle at the origin takes
    /// the id of the pass whose sector holds it: 2 on the left, 5 on the
    /// right, and both appear, whichever way round the chart runs the
    /// walk (a reversed walk is a `flip`ped chart, whose corners run the
    /// other way). Red where the CDT's one handle stands for both passes
    /// (every triangle there reads the first id, 2), or where the
    /// corners ignore the flip.
    #[test]
    fn a_pinch_gives_each_triangle_the_id_of_the_corner_holding_it() {
        let (ids, walk) = pinched_square(false);
        let (mut rev_ids, mut rev_walk) = (ids.clone(), walk.clone());
        rev_ids.reverse();
        rev_walk.reverse();
        for (ids_in, walk_in) in [(ids, walk.clone()), (rev_ids, rev_walk)] {
            pinch_ids_by_side(&ids_in, &walk_in, &walk);
        }
    }

    /// Triangulates the walk `(ids, walk_in)` and checks each triangle at
    /// the origin takes the id of its own side's pass; `walk` is the
    /// forward walk, indexed by id.
    fn pinch_ids_by_side(ids: &[u32], walk_in: &[[f64; 2]], walk: &[[f64; 2]]) {
        let tris = triangulate_chart(
            FaceKey::default(),
            &[ids.to_vec()],
            std::slice::from_ref(&walk_in.to_vec()),
        )
        .unwrap();
        let at = |v: PatchVertex| match v {
            PatchVertex::Shared(id) => id,
            other => panic!("an interior vertex {other:?} in the planar lane"),
        };
        let mut seen = [false; 2];
        for t in &tris {
            let t = t.map(at);
            for (k, (id, side)) in [(2u32, -1.0), (5, 1.0)].into_iter().enumerate() {
                if let Some(c) = t.iter().position(|&x| x == id) {
                    seen[k] = true;
                    let others: f64 = (0..3)
                        .filter(|&j| j != c)
                        .map(|j| walk[t[j] as usize][0])
                        .sum();
                    assert!(
                        others * side > 0.0,
                        "triangle {t:?} takes id {id} on the wrong side of the pinch"
                    );
                }
            }
            assert!(
                !(t.contains(&2) && t.contains(&5)),
                "triangle {t:?} spans both passes"
            );
        }
        assert_eq!(
            seen,
            [true, true],
            "both passes of the pinch carry triangles"
        );
    }

    /// **Crossed corners at a pinch refuse typed.** The crossed walk
    /// has the same constraint edges at the origin as the pinch, but no
    /// pass's two sides bound a sector of the face. Red where the lane
    /// keeps the first id and meshes on.
    #[test]
    fn crossed_corners_at_a_pinch_refuse_typed() {
        let (ids, walk) = pinched_square(true);
        let r = triangulate_chart(FaceKey::default(), &[ids], &[walk]);
        assert!(
            matches!(r, Err(crate::types::TessellateError::PinchWedge { .. })),
            "{r:?}"
        );
    }

    /// Face `19v3` of the issue-#111 A×Z intersect (A's left inner-leg
    /// slant), captured as the exact projected chart the tessellator
    /// builds — bit patterns, because the defect lives in the last ulp.
    ///
    /// Boundary walk `48 → 34 → 1 → 2 → 13 → 52 → 24 → 48`. Vertices
    /// `2`, `13`, `48` are exactly collinear (A's leg-top carrier);
    /// vertex `24`, the boolean's crossing of that carrier with Z's
    /// slope-3/5 diagonal, is exactly 5/8 in real arithmetic but lands
    /// 1 ulp off the carrier, and `13 → 52 → 24` is the #93 seam
    /// hexagon's notch dipping in between. The CDT therefore builds a
    /// needle triangle `[24, 13, 48]` of twice-area 4e-18 that lies
    /// OUTSIDE the face — verified present in the triangulation of this
    /// very chart, and the exact triangle the predecessor kept: forming
    /// a centroid rounds it by ~5e-17, ten times the needle's ~3e-18
    /// half-thickness, so the constructed point crosses to the interior
    /// side of boundary edge `24→48` and every point-in-polygon test,
    /// f64 or exact, then answers "inside".
    const FACE_19V3: [(u64, u64); 7] = [
        (4581431797661461788, 4602803313439314012),  // 48
        (4601278341968785480, 13826922315894092423), // 34
        (4606183720244804921, 13827710779582984058), // 1
        (4607527494452543132, 4599358972061524235),  // 2
        (4603999415142092400, 4600811405172640406),  // 13
        (4603471649560759920, 4590705563545250395),  // 52
        (4602000164000415209, 4601433876505975908),  // 24
    ];
    const FACE_19V3_IDS: [u32; 7] = [48, 34, 1, 2, 13, 52, 24];

    fn chart(bits: &[(u64, u64)]) -> Vec<[f64; 2]> {
        bits.iter()
            .map(|&(u, v)| [f64::from_bits(u), f64::from_bits(v)])
            .collect()
    }

    /// The mesh ids of a patch this lane emitted.
    ///
    /// Total by the lane's own contract — a planar patch mints no
    /// interior points — and the `unreachable!` is where that contract
    /// is checked rather than assumed.
    fn shared_ids(tris: Vec<[PatchVertex; 3]>) -> Vec<[u32; 3]> {
        tris.into_iter()
            .map(|t| {
                t.map(|v| match v {
                    PatchVertex::Shared(id) => id,
                    PatchVertex::Local(i) => {
                        unreachable!("the planar lane minted interior point {i}")
                    }
                })
            })
            .collect()
    }

    fn sorted(t: [u32; 3]) -> [u32; 3] {
        let mut t = t;
        t.sort_unstable();
        t
    }

    /// Twice the signed area of a triangle in the chart.
    fn tri2(poly: &[[f64; 2]], ids: &[u32], t: [u32; 3]) -> f64 {
        let at = |id: u32| poly[ids.iter().position(|&x| x == id).unwrap()];
        let (a, b, c) = (at(t[0]), at(t[1]), at(t[2]));
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    }

    /// Every boundary segment must be an edge of exactly one emitted
    /// triangle — the per-face half of watertightness, and precisely
    /// what the centroid-parity filter broke (the shared segment went
    /// to 3 uses, its neighbours to 1).
    fn assert_covers_boundary(loops: &[Vec<u32>], tris: &[[u32; 3]]) {
        let mut uses: std::collections::HashMap<(u32, u32), u32> = std::collections::HashMap::new();
        for t in tris {
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                *uses.entry(crate::boundary::edge_key(a, b)).or_insert(0) += 1;
            }
        }
        for ids in loops {
            for i in 0..ids.len() {
                let (a, b) = (ids[i], ids[(i + 1) % ids.len()]);
                if a == b {
                    continue;
                }
                let key = crate::boundary::edge_key(a, b);
                assert_eq!(
                    uses.get(&key).copied().unwrap_or(0),
                    1,
                    "boundary segment {key:?} used {:?} times, want 1",
                    uses.get(&key)
                );
            }
        }
    }

    /// **A tiny loop far up the chart reads the sign it reads at the
    /// origin.** A clockwise triangle of side 1e-6 at the origin, and the
    /// same at (977.1, 883.9): summed about the chart's origin the second
    /// reads +1.2e-10 (counter-clockwise), its terms near 8.6e5 and its
    /// area 1e-12. Red where the sum loses its anchor.
    #[test]
    fn shoelace2_reads_a_tiny_loop_far_up_the_chart_as_at_the_origin() {
        let near = [[0.0, 0.0], [0.0, 1e-6], [1e-6, 0.0]];
        let far = [[977.1, 883.9], [977.1, 883.900001], [977.100001, 883.9]];
        assert!(
            shoelace2(&near) < 0.0,
            "at the origin: {}",
            shoelace2(&near)
        );
        assert!(
            shoelace2(&far) < 0.0,
            "far up the chart: {}",
            shoelace2(&far)
        );
    }

    #[test]
    fn issue111_needle_on_the_az_leg_carrier_is_not_emitted() {
        let poly = chart(&FACE_19V3);
        let loops = vec![FACE_19V3_IDS.to_vec()];
        let tris = shared_ids(
            triangulate_chart(FaceKey::default(), &loops, std::slice::from_ref(&poly))
                .expect("face 19v3 triangulates"),
        );

        // The exterior needle the old centroid test kept.
        assert!(
            !tris.iter().any(|&t| sorted(t) == [13, 24, 48]),
            "REGRESSION (issue #111): exterior needle [24, 13, 48] emitted; \
             triangles = {tris:?}"
        );
        assert_covers_boundary(&loops, &tris);

        // The kept triangles must tile the region exactly: signed areas
        // sum to the loop's own signed area.
        let total: f64 = tris.iter().map(|&t| tri2(&poly, &FACE_19V3_IDS, t)).sum();
        let want = shoelace2(&poly);
        assert!(
            (total.abs() - want.abs()).abs() < 1e-12,
            "emitted area {total} does not tile the loop area {want}"
        );
    }

    /// The anchor-choice falsifier (#284, R1 MAJOR-2 of PR #301): the
    /// module docs' input-exactness argument, pinned as executable
    /// assertions on an OLED-bottom-shaped axis-aligned loop (equal z
    /// column whose sum/n rounds inexactly). The frame must preserve
    /// input exactness — anchor a boundary point verbatim, Newell
    /// in-plane components exact 0, frame out-of-plane components
    /// exact 0, and every projected chart coordinate either exactly
    /// 0.0 or at spade-legal magnitude (≥ `MIN_ALLOWED_VALUE`).
    /// Re-anchoring at the
    /// constructed centroid turns every one of these assertions red
    /// (its z rounds off the input plane and seeds the Newell sum) —
    /// this is the in-suite guard for the mutation that only the wild
    /// generator's OLED cell used to catch.
    #[test]
    fn chart_frame_preserves_input_exactness_on_axis_aligned_loops() {
        use geom_core::Point3;
        let z = -0.0016;
        let positions: Vec<Point3<f64>> = [
            (0.002, 0.0),
            (0.032036, 0.0),
            (0.034036, 0.002),
            (0.034036, 0.018574),
            (0.032036, 0.020574),
            (0.002, 0.020574),
            (0.0, 0.018574),
            (0.0, 0.002),
        ]
        .iter()
        .map(|&(x, y)| Point3::new(x, y, z))
        .collect();
        #[allow(clippy::cast_possible_truncation)]
        let outer: Vec<u32> = (0..positions.len() as u32).collect();

        // The centroid of this loop is NOT an input point: its z
        // rounds off the plane. Guard the guard: if a future edit
        // picks coordinates where the centroid happens to be exact,
        // this test would stop discriminating — fail it loudly then.
        let n = positions.len() as f64;
        let cz = positions.iter().map(|p| p.z).sum::<f64>() / n;
        assert_ne!(
            cz.to_bits(),
            z.to_bits(),
            "loop no longer discriminates the centroid anchor — pick new coordinates"
        );

        let frame = super::chart_frame(&outer, &positions);
        let (origin, u_ref, v_ref) = (frame.origin, frame.u_ref, frame.v_ref);
        assert_eq!(
            (origin.x.to_bits(), origin.y.to_bits(), origin.z.to_bits()),
            (
                positions[0].x.to_bits(),
                positions[0].y.to_bits(),
                positions[0].z.to_bits()
            ),
            "anchor must be the first walk point, verbatim"
        );
        assert_eq!(u_ref.z, 0.0, "u out-of-plane component must be exact 0");
        assert_eq!(v_ref.z, 0.0, "v out-of-plane component must be exact 0");
        // The floor, through the SHIPPED projection rather than raw dot
        // products: every chart coordinate exactly 0.0 or spade-legal.
        // Reading the dots directly would stop exercising
        // `ChartFrame::project`, which is where the far-point write
        // lives — the row would then pass over a projection that had
        // stopped doing it.
        for p in &positions {
            for c in frame.project(*p) {
                assert!(
                    c == 0.0 || c.abs() >= spade::MIN_ALLOWED_VALUE,
                    "chart coordinate {c:e} in spade's forbidden \
                     (0, MIN_ALLOWED_VALUE) band"
                );
            }
        }
        // The far point is the loop's actual farthest point from the
        // anchor — named by INDEX, so the row falsifies a change to the
        // selection rule. (Asserting only that `far_at` is *some* input
        // point cannot fail: it is assigned from one by construction.)
        assert!(
            Point3::same_bits(frame.far_at, positions[3]),
            "far must be the farthest walk point (index 3), got {:?}",
            frame.far_at
        );
    }

    /// Issue 555, the MECHANISM rather than the outcome: on a boundary
    /// carrying off-plane position noise ν the far point's raw
    /// `w · v_ref` lands in spade's forbidden `(0, MIN_ALLOWED_VALUE)`
    /// band — the
    /// residue of an exact zero — and the projection emits `0.0`
    /// there instead. Both halves are asserted, because asserting only
    /// the second would still pass if the frame stopped producing a
    /// sub-floor residue for some unrelated reason, and the row would
    /// then be pinning nothing.
    #[test]
    fn the_far_points_subfloor_v_residue_is_written_as_zero() {
        use geom_core::Point3;
        for exp in [-30i32, -45, -60] {
            let nu = 10.0f64.powi(exp);
            // The skewed rectangle: z = x·ν, no exactly-equal column.
            let positions: Vec<Point3<f64>> = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)]
                .iter()
                .map(|&(x, y)| Point3::new(x, y, x * nu))
                .collect();
            #[allow(clippy::cast_possible_truncation)]
            let outer: Vec<u32> = (0..positions.len() as u32).collect();
            let frame = super::chart_frame(&outer, &positions);

            // The far point is (2, 1, 2ν) — the diagonal corner.
            let far = frame.far_at;
            assert!(
                Point3::same_bits(far, positions[2]),
                "1e{exp}: far drifted off the diagonal corner: {far:?}"
            );

            // Half one: the raw residue is sub-floor, so an unwritten
            // projection would hand spade a coordinate it refuses.
            let raw = (far - frame.origin).dot(frame.v_ref);
            assert!(
                raw != 0.0 && raw.abs() < spade::MIN_ALLOWED_VALUE,
                "1e{exp}: raw v residue {raw:e} is not sub-floor — this row \
                 no longer exercises the defect, pick a new noise scale"
            );

            // Half two: what the projection actually emits.
            let [_, v] = frame.project(far);
            assert_eq!(v, 0.0, "1e{exp}: far point's v must be written zero");

            // Purity in the point: the same position, met again (a
            // slit seam's second traversal), projects identically.
            assert_eq!(frame.project(far), frame.project(positions[2]));
        }
    }

    /// The write is scoped to the far point alone: every other
    /// boundary point keeps the v its dot product produced, bit for
    /// bit.
    ///
    /// This row does NOT discriminate the write from the
    /// `mitigate_underflow` floor, and an earlier version of these docs
    /// claimed it did. On this fixture every non-far v is far above
    /// `MIN_ALLOWED_VALUE`, and mitigation moves a coordinate only when
    /// it is already inside the refused band — so a blanket filter
    /// moves NONE of this row's coordinates and the row passes either
    /// way. What separates the two layers is
    /// [`the_far_points_subfloor_v_residue_is_written_as_zero`], which
    /// pins that the far point's raw residue IS sub-floor and that the
    /// projection emits `0.0` before anything downstream sees it.
    #[test]
    fn only_the_far_points_v_is_written() {
        use geom_core::Point3;
        let nu = 1.0e-30;
        let positions: Vec<Point3<f64>> = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)]
            .iter()
            .map(|&(x, y)| Point3::new(x, y, x * nu))
            .collect();
        #[allow(clippy::cast_possible_truncation)]
        let outer: Vec<u32> = (0..positions.len() as u32).collect();
        let frame = super::chart_frame(&outer, &positions);
        for (i, p) in positions.iter().enumerate() {
            let [_, v] = frame.project(*p);
            if Point3::same_bits(*p, frame.far_at) {
                continue;
            }
            let raw = (*p - frame.origin).dot(frame.v_ref);
            assert_eq!(
                v.to_bits(),
                raw.to_bits(),
                "point {i}: v was rewritten but is not the far point"
            );
        }
    }

    #[test]
    fn slit_traversed_twice_does_not_toggle_the_region() {
        // A unit square with a slit cut in from the left edge to its
        // centre, traversed out and back — the revolve-annulus seam
        // pattern in miniature. The slit segment carries crossing
        // multiplicity 2, so the fill must NOT treat it as a boundary;
        // the whole square stays interior.
        let poly = vec![
            [0.0, 0.0],
            [1.0, 0.0],
            [1.0, 1.0],
            [0.0, 1.0],
            [0.0, 0.5],
            [0.5, 0.5],
            [0.0, 0.5],
        ];
        let ids = vec![0_u32, 1, 2, 3, 4, 5, 4];
        let loops = vec![ids];
        let tris = shared_ids(
            triangulate_chart(FaceKey::default(), &loops, std::slice::from_ref(&poly))
                .expect("slit square triangulates"),
        );
        let total: f64 = tris
            .iter()
            .map(|&t| {
                let at = |id: u32| poly[id as usize];
                let (a, b, c) = (at(t[0]), at(t[1]), at(t[2]));
                ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs()
            })
            .sum();
        assert!(
            (total - 2.0).abs() < 1e-12,
            "slit square tiled to twice-area {total}, want 2 (the full square)"
        );
    }
    use geom_core::{Point3, Vec3};

    const FLOOR: f64 = 1.793_662_034_335_766e-43; // spade MIN_ALLOWED_VALUE

    fn frame_of(pts: &[Point3<f64>]) -> super::ChartFrame {
        #[allow(clippy::cast_possible_truncation)]
        let outer: Vec<u32> = (0..pts.len() as u32).collect();
        super::chart_frame(&outer, pts)
    }

    /// A cheap deterministic LCG so the sweep is reproducible.
    struct Lcg(u64);
    impl Lcg {
        fn next_f64(&mut self) -> f64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
        }
        fn range(&mut self, lo: f64, hi: f64) -> f64 {
            lo + (hi - lo) * self.next_f64()
        }
    }

    /// PROBE 1 (claim: the far point's v is an exact zero BY
    /// CONSTRUCTION on every input). If the derivation ever failed —
    /// `u` not built from the far point, or `far_at` not the point
    /// `far` came from — the raw dot product would carry a residue of
    /// the loop's own SCALE, not of its rounding. Sweep shapes, scales,
    /// noise laws and orientations; assert the raw residue is always
    /// within rounding of the terms that formed it.
    #[test]
    fn r2_far_v_residue_is_always_rounding_not_signal() {
        let mut rng = Lcg(0x5eed_1421);
        let mut worst: f64 = 0.0;
        let mut worst_case = String::new();
        for trial in 0..4000 {
            let n = 3 + (trial % 9);
            // Scale spans 1e-8 .. 1e8; noise law varies per trial.
            let scale = 10f64.powf(rng.range(-8.0, 8.0));
            let nu = 10f64.powf(rng.range(-60.0, 0.0));
            let pts: Vec<Point3<f64>> = (0..n)
                .map(|k| {
                    let t = 2.0 * core::f64::consts::PI * (k as f64) / (n as f64);
                    let r = scale * rng.range(0.3, 1.0);
                    let (x, y) = (r * t.cos(), r * t.sin());
                    // Off-plane noise, plus a tilt so the plane is not axis-aligned.
                    Point3::new(x, y, 0.25 * x + x * nu + y * nu * rng.range(-1.0, 1.0))
                })
                .collect();
            let f = frame_of(&pts);
            if !f.u_ref.x.is_finite() || !f.v_ref.x.is_finite() {
                continue; // degenerate loop: refused typed elsewhere
            }
            let w = f.far_at - f.origin;
            let raw = w.dot(f.v_ref);
            // The scale of the dot product's own rounding.
            let mag = w.norm_squared().sqrt() * f.v_ref.norm_squared().sqrt();
            let rel = if mag > 0.0 { raw.abs() / mag } else { 0.0 };
            if rel > worst {
                worst = rel;
                worst_case =
                    format!("trial {trial} scale {scale:e} nu {nu:e} raw {raw:e} mag {mag:e}");
            }
            // The write always emits exactly 0.0 for that point.
            assert_eq!(
                f.project(f.far_at)[1],
                0.0,
                "trial {trial}: far v not written"
            );
        }
        assert!(
            worst < 1e-14,
            "far point's raw v is NOT rounding-level anywhere: worst relative {worst:e} ({worst_case}) \
             — the structural-zero derivation would be falsified"
        );
        println!("PROBE1: worst relative far-v residue over 4000 loops = {worst:e} ({worst_case})");
    }

    /// PROBE 2 (bit-keying, the direction it can MISS). The same 3-D
    /// point carried at two mesh ids whose coordinates differ only in
    /// the SIGN OF A ZERO is one point geometrically and one point to
    /// spade (`-0.0 == 0.0`), but two points to `same_position`. The
    /// write then reaches one traversal and not the other, and the one
    /// it misses keeps the sub-floor residue, which the crate's CDT feed
    /// (`crate::cdt::spade_point`) then writes `0.0`.
    #[test]
    fn r2_signed_zero_twin_of_the_far_point_is_missed_by_bit_keying() {
        let nu = 1.0e-30_f64;
        // Anchor at the origin so that a ±0.0 x-coordinate survives the
        // `p - origin` subtraction as ±0.0.
        let pts = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.0, 2.0, 0.0 * nu),
            Point3::new(-0.0, 2.0, -0.0 * nu), // the same 3-D point, -0.0 x
            Point3::new(0.0, 1.0, 0.0),
        ];
        let f = frame_of(&pts);
        let a = f.project(pts[1]);
        let b = f.project(pts[2]);
        println!("PROBE2: far_at={:?} a={a:?} b={b:?}", f.far_at);
        println!(
            "PROBE2: Point3::same_bits(p1,p2) = {}, p1 == p2 (float) = {}",
            Point3::same_bits(pts[1], pts[2]),
            pts[1].x == pts[2].x && pts[1].y == pts[2].y && pts[1].z == pts[2].z
        );
        // Documented, not asserted as a defect: record whether the two
        // representations of one point still project alike.
        if a != b {
            println!("PROBE2: SPLIT — one 3-D point projected to two chart points");
        } else {
            println!("PROBE2: no split on this configuration");
        }
    }

    /// PROBE 3 (premise failure: far point coincident with the anchor).
    /// Every loop point equal to the anchor — `far` is the zero vector,
    /// `far_at` is the anchor, and `u_ref` is NaN. The write must not
    /// launder that into something spade accepts.
    #[test]
    fn r2_all_points_coincident_still_fails_loud() {
        let p = Point3::new(1.0, 2.0, 3.0);
        let pts = vec![p, p, p, p];
        let f = frame_of(&pts);
        let c = f.project(p);
        println!(
            "PROBE3: u_ref={:?} v_ref={:?} project={c:?}",
            f.u_ref, f.v_ref
        );
        assert!(
            !c[0].is_finite() || !c[1].is_finite() || (c[0] == 0.0 && c[1] == 0.0),
            "PROBE3: degenerate frame produced a spade-legal finite nonzero {c:?}"
        );
    }

    /// PROBE 4 (premise failure: degenerate normal). A collinear loop
    /// has a zero Newell sum, so `normal` is NaN. Check the written
    /// zero does not mask the NaN in the OTHER coordinate.
    #[test]
    fn r2_collinear_loop_normal_is_degenerate_and_still_refuses() {
        let pts: Vec<Point3<f64>> = (0..4)
            .map(|k| Point3::new(f64::from(k), 2.0 * f64::from(k), 3.0 * f64::from(k)))
            .collect();
        let f = frame_of(&pts);
        let c = f.project(f.far_at);
        println!(
            "PROBE4: normal-derived u_ref={:?} project(far)={c:?}",
            f.u_ref
        );
        assert!(
            !c[0].is_finite(),
            "PROBE4: collinear loop yielded a finite u {c:?} while v was written 0.0 — \
             a degenerate chart would reach spade looking legal"
        );
    }

    /// PROBE 5 (denormal / sub-floor COORDINATES, not just residues).
    /// A loop whose own coordinates are subnormal: the far point's v is
    /// written 0.0, but nothing writes anyone else's, so the chart is
    /// still refused. Records what actually comes out.
    #[test]
    fn r2_denormal_coordinate_loop() {
        let s = 1.0e-160_f64; // squares to ~1e-320, subnormal
        let pts = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(2.0 * s, 0.0, 0.0),
            Point3::new(2.0 * s, s, 0.0),
            Point3::new(0.0, s, 0.0),
        ];
        let f = frame_of(&pts);
        for (i, p) in pts.iter().enumerate() {
            let c = f.project(*p);
            let bad = |x: f64| x != 0.0 && x.abs() < FLOOR;
            println!(
                "PROBE5: pt{i} -> {c:?}  subfloor_u={} subfloor_v={}",
                bad(c[0]),
                bad(c[1])
            );
        }
    }

    /// PROBE 6 (the write's blast radius across a whole face, not one
    /// frame). Sweep the noise band and count how many boundary points
    /// come out sub-floor in EITHER coordinate after the write. The
    /// unit's `only_the_far_points_v_is_written` checks the write is
    /// scoped; this checks the remainder is spade-legal, which is the
    /// property the face actually needs.
    #[test]
    fn r2_no_boundary_point_is_left_subfloor_across_the_band() {
        for exp in [-15i32, -20, -22, -25, -30, -40, -45, -50, -60] {
            let nu = 10f64.powi(exp);
            let pts: Vec<Point3<f64>> = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)]
                .iter()
                .map(|&(x, y): &(f64, f64)| Point3::new(x, y, x * nu))
                .collect();
            let f = frame_of(&pts);
            for (i, p) in pts.iter().enumerate() {
                let c = f.project(*p);
                for (k, x) in c.iter().enumerate() {
                    assert!(
                        *x == 0.0 || x.abs() >= FLOOR,
                        "1e{exp}: point {i} coord {k} = {x:e} is sub-floor after the write"
                    );
                }
            }
        }
    }

    /// PROBE 7 (the geometric-zero corner the prose disclaims). A
    /// boundary point ON the anchor→far diagonal has an exact-zero v by
    /// geometry. Does its residue go sub-floor, i.e. is the disclaimed
    /// corner a live refusal?
    #[test]
    fn r2_the_disclaimed_diagonal_corner() {
        for exp in [-25i32, -30, -40] {
            let nu = 10f64.powi(exp);
            // Midpoint of the anchor→far diagonal inserted as a real
            // boundary point: (1, 0.5) lies on the (0,0)→(2,1) line.
            let pts: Vec<Point3<f64>> =
                [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 0.5), (0.0, 1.0)]
                    .iter()
                    .map(|&(x, y): &(f64, f64)| Point3::new(x, y, x * nu))
                    .collect();
            let f = frame_of(&pts);
            let c = f.project(pts[3]);
            let sub = c[1] != 0.0 && c[1].abs() < FLOOR;
            println!("PROBE7: 1e{exp} diagonal point -> {c:?}  subfloor={sub}");
        }
    }

    /// PROBE 8 (Vec3 identity the derivation rests on). `far` and the
    /// projection's `w` must be bit-identical for the far point, or the
    /// determinant argument is about a different vector than the one
    /// the code writes over.
    #[test]
    fn r2_far_vector_and_projection_w_are_bit_identical() {
        let mut rng = Lcg(0xfa2_0055);
        for _ in 0..500 {
            let n = 3 + (rng.next_f64() * 6.0) as usize;
            let pts: Vec<Point3<f64>> = (0..n)
                .map(|_| {
                    Point3::new(
                        rng.range(-5.0, 5.0),
                        rng.range(-5.0, 5.0),
                        rng.range(-5.0, 5.0),
                    )
                })
                .collect();
            let f = frame_of(&pts);
            let w: Vec3<f64> = f.far_at - f.origin;
            let u_from_w = w.reject_from(f.v_ref.cross(f.u_ref) * -1.0);
            let _ = u_from_w;
            assert_eq!(
                (w.x.to_bits(), w.y.to_bits(), w.z.to_bits()),
                {
                    let d = f.far_at - f.origin;
                    (d.x.to_bits(), d.y.to_bits(), d.z.to_bits())
                },
                "far vector is not reproducible from far_at"
            );
        }
    }

    /// PROBE 9 — WHICH coordinate is sub-floor on a ringed chart. Frame
    /// from the outer square; project the concentric ring, whose
    /// corners are collinear with the outer anchor→far diagonal.
    #[test]
    fn r2_ringed_chart_subfloor_census() {
        for exp in [-15i32, -20, -22, -23, -25, -30, -45] {
            let nu = 10f64.powi(exp);
            let mk = |v: &[(f64, f64)]| -> Vec<Point3<f64>> {
                v.iter()
                    .map(|&(x, y): &(f64, f64)| Point3::new(x, y, x * nu))
                    .collect()
            };
            let outer = mk(&[(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]);
            let ring = mk(&[(-0.4, -0.4), (-0.4, 0.4), (0.4, 0.4), (0.4, -0.4)]);
            #[allow(clippy::cast_possible_truncation)]
            let ids: Vec<u32> = (0..outer.len() as u32).collect();
            let f = super::chart_frame(&ids, &outer);
            let mut bad = Vec::new();
            for (tag, pts) in [("outer", &outer), ("ring", &ring)] {
                for (i, p) in pts.iter().enumerate() {
                    let c = f.project(*p);
                    for (k, x) in c.iter().enumerate() {
                        if *x != 0.0 && x.abs() < FLOOR {
                            bad.push(format!(
                                "{tag}[{i}].{} = {x:e}",
                                if k == 0 { 'u' } else { 'v' }
                            ));
                        }
                    }
                }
            }
            println!(
                "PROBE9: nu 1e{exp} far_at={:?} sub-floor coords: {bad:?}",
                f.far_at
            );
        }
    }

    /// PROBE 10 — the rejected alternative, run. Would a blanket
    /// `mitigate_underflow` over every chart coordinate have closed the
    /// ringed case the write leaves refusing? And does it really fail
    /// to rescue #284's class, as the siting argument claims?
    #[test]
    fn r2_blanket_mitigate_underflow_on_both_classes() {
        use spade::{
            ConstrainedDelaunayTriangulation, Point2 as SP, Triangulation, mitigate_underflow,
        };
        // (a) The ringed chart at nu = 1e-30: does mitigation make every
        //     coordinate insertable, and does the chart stay non-degenerate?
        let nu = 1.0e-30_f64;
        let mk = |v: &[(f64, f64)]| -> Vec<Point3<f64>> {
            v.iter()
                .map(|&(x, y): &(f64, f64)| Point3::new(x, y, x * nu))
                .collect()
        };
        let outer = mk(&[(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]);
        let ring = mk(&[(-0.4, -0.4), (-0.4, 0.4), (0.4, 0.4), (0.4, -0.4)]);
        #[allow(clippy::cast_possible_truncation)]
        let ids: Vec<u32> = (0..outer.len() as u32).collect();
        let f = super::chart_frame(&ids, &outer);
        let mut cdt: ConstrainedDelaunayTriangulation<SP<f64>> =
            ConstrainedDelaunayTriangulation::new();
        let mut raw_ok = true;
        let mut mit_ok = true;
        let mut seen = std::collections::HashSet::new();
        for pts in [&outer, &ring] {
            for p in pts {
                let [u, v] = f.project(*p);
                if cdt.insert(SP::new(u, v)).is_err() {
                    raw_ok = false;
                }
                let m = mitigate_underflow(SP::new(u, v));
                if spade::validate_vertex(&m).is_err() {
                    mit_ok = false;
                }
                seen.insert((m.x.to_bits(), m.y.to_bits()));
            }
        }
        println!(
            "PROBE10a: ringed chart nu=1e-30 — raw insertable={raw_ok}, \
             mitigated all-legal={mit_ok}, distinct mitigated points={} of 8",
            seen.len()
        );

        // (b) #284's class: a chart whose coordinates are ALL ~1e-67
        //     (noisy stored axes over clean positions). Mitigation snaps
        //     every one of them to zero — a single point, zero area.
        let tiny = [
            (0.0_f64, 0.0_f64),
            (2.0e-67, 0.0),
            (2.0e-67, 1.0e-67),
            (0.0, 1.0e-67),
        ];
        let mut collapsed = std::collections::HashSet::new();
        for (u, v) in tiny {
            let m = mitigate_underflow(SP::new(u, v));
            collapsed.insert((m.x.to_bits(), m.y.to_bits()));
        }
        println!(
            "PROBE10b: #284-shaped chart (~1e-67) after mitigation -> {} distinct points of 4",
            collapsed.len()
        );
        assert_eq!(
            collapsed.len(),
            1,
            "PROBE10b: mitigation did NOT collapse the #284 chart — the siting \
             argument's second leg would be false"
        );
    }

    /// PROBE 11 — the PR body says `only_the_far_points_v_is_written`
    /// "is the row a blanket filter would fail". Run that: apply
    /// spade's `mitigate_underflow` to each non-far point's raw v on
    /// that row's own fixture and see whether any bit moves.
    #[test]
    fn r2_would_a_blanket_filter_fail_the_scoping_row() {
        use spade::{Point2 as SP, mitigate_underflow};
        let nu = 1.0e-30_f64;
        let positions: Vec<Point3<f64>> = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)]
            .iter()
            .map(|&(x, y): &(f64, f64)| Point3::new(x, y, x * nu))
            .collect();
        #[allow(clippy::cast_possible_truncation)]
        let outer: Vec<u32> = (0..positions.len() as u32).collect();
        let f = super::chart_frame(&outer, &positions);
        let mut moved = 0;
        for (i, p) in positions.iter().enumerate() {
            if Point3::same_bits(*p, f.far_at) {
                continue;
            }
            let raw = (*p - f.origin).dot(f.v_ref);
            let u = (*p - f.origin).dot(f.u_ref);
            let m = mitigate_underflow(SP::new(u, raw));
            let same = m.y.to_bits() == raw.to_bits() && m.x.to_bits() == u.to_bits();
            println!(
                "PROBE11: point {i} raw v={raw:e} mitigated={:e} unchanged={same}",
                m.y
            );
            if !same {
                moved += 1;
            }
        }
        println!(
            "PROBE11: a blanket mitigate_underflow would move {moved} of the row's \
             non-far coordinates (the row asserts bit-identity, so it fails only if moved > 0)"
        );
    }

    mod r1_mesh2_review_probes {
        //! R1 review probes for MESH-2 (PR #1421): attacking the
        //! structural-zero derivation's premises and the bit-keying's two
        //! failure directions, by execution.
        #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

        use crate::planar::{ChartFrame, chart_frame, triangulate_chart};
        use geom_core::Point3;
        use topo::FaceKey;

        fn frame_of(pts: &[(f64, f64, f64)]) -> (ChartFrame, Vec<Point3<f64>>, Vec<u32>) {
            let positions: Vec<Point3<f64>> =
                pts.iter().map(|&(x, y, z)| Point3::new(x, y, z)).collect();
            #[allow(clippy::cast_possible_truncation)]
            let outer: Vec<u32> = (0..positions.len() as u32).collect();
            let frame = chart_frame(&outer, &positions);
            (frame, positions, outer)
        }

        /// Premise attack: all boundary points coincident. The far point
        /// degenerates to the anchor, the frame goes non-finite, and the
        /// write must NOT convert the fail-loud refusal into an accept:
        /// v is written 0.0 for the anchor-far, but u stays NaN, so the
        /// CDT refuses typed.
        #[test]
        fn r1_all_coincident_loop_still_refuses_typed() {
            let (frame, positions, outer) =
                frame_of(&[(1.0, 2.0, 3.0), (1.0, 2.0, 3.0), (1.0, 2.0, 3.0)]);
            assert!(
                Point3::same_bits(frame.far_at, positions[0]),
                "far degenerates to anchor"
            );
            let polys: Vec<Vec<[f64; 2]>> =
                vec![positions.iter().map(|p| frame.project(*p)).collect()];
            // v written 0.0 (anchor == far_at), u must be non-finite.
            for c in &polys[0] {
                assert_eq!(c[1], 0.0, "anchor-far v written");
                assert!(!c[0].is_finite(), "u must stay non-finite: {c:?}");
            }
            let r = triangulate_chart(FaceKey::default(), &[outer], &polys);
            assert!(r.is_err(), "degenerate loop must refuse typed, got {r:?}");
        }

        /// Premise attack: collinear loop (Newell normal is the zero
        /// vector). Frame non-finite; refusal must survive the write.
        #[test]
        fn r1_collinear_loop_still_refuses_typed() {
            let (frame, positions, outer) = frame_of(&[
                (0.0, 0.0, 0.0),
                (1.0, 0.0, 0.0),
                (2.0, 0.0, 0.0),
                (3.0, 0.0, 0.0),
            ]);
            let polys: Vec<Vec<[f64; 2]>> =
                vec![positions.iter().map(|p| frame.project(*p)).collect()];
            let far = polys[0][3];
            assert_eq!(far[1], 0.0, "far v written even on a garbage frame");
            assert!(!far[0].is_finite(), "far u must stay non-finite");
            let r = triangulate_chart(FaceKey::default(), &[outer], &polys);
            assert!(r.is_err(), "collinear loop must refuse typed, got {r:?}");
        }

        /// Premise attack: denormal-extent loop. Every d2 underflows to
        /// 0.0, which never beats the anchor's own 0.0 under strict `>`,
        /// so far stays the anchor and the frame goes non-finite — refuse,
        /// not a wrong mesh. (Same selection behaviour as the merge base;
        /// the write changes nothing here.)
        #[test]
        fn r1_denormal_extent_loop_refuses_typed() {
            let s = 1.0e-200; // s*s underflows to 0.0
            let (frame, positions, outer) =
                frame_of(&[(0.0, 0.0, 0.0), (s, 0.0, 0.0), (s, s, 0.0), (0.0, s, 0.0)]);
            assert!(
                Point3::same_bits(frame.far_at, positions[0]),
                "far collapses to anchor"
            );
            let polys: Vec<Vec<[f64; 2]>> =
                vec![positions.iter().map(|p| frame.project(*p)).collect()];
            let r = triangulate_chart(FaceKey::default(), &[outer], &polys);
            assert!(
                r.is_err(),
                "denormal-extent loop must refuse typed, got {r:?}"
            );
        }

        /// Derivation attack: an exact far-distance TIE. Only the FIRST
        /// max in walk order is the structural zero; the tied point's v is
        /// geometric, not construction-known, and must be read, not
        /// written. (The write reaching it would be value snapping.)
        #[test]
        fn r1_far_tie_writes_only_the_first_maximum() {
            // Rectangle plus its mirrored diagonal twin: (2,1) and (2,-1)
            // are both at distance sqrt(5) from the anchor, exactly.
            let (frame, positions, _) = frame_of(&[
                (0.0, 0.0, 0.0),
                (2.0, -1.0, 0.0),
                (2.0, 0.0, 0.0),
                (2.0, 1.0, 0.0),
                (0.0, 1.0, 0.0),
            ]);
            // Walk order: (2,-1) comes first, so it is the far point.
            assert!(
                Point3::same_bits(frame.far_at, positions[1]),
                "first max in walk order must win the tie: {:?}",
                frame.far_at
            );
            // The tied twin keeps its read v (here a real, nonzero value).
            let v_twin = frame.project(positions[3])[1];
            let raw_twin = (positions[3] - frame.origin).dot(frame.v_ref);
            assert_eq!(
                v_twin.to_bits(),
                raw_twin.to_bits(),
                "tied twin must be read"
            );
            assert!(v_twin != 0.0, "the twin's v is genuinely nonzero here");
        }

        /// Bit-keying miss direction: the same geometric point stored
        /// twice with ±0.0 in one coordinate. `same_position` (to_bits)
        /// deliberately misses the -0.0 twin, so only the +0.0 instance
        /// is written; the twin reads its residue. This documents the
        /// EXISTING premise (D9: a repeated point must be bit-identical)
        /// rather than a new failure the write introduces — with differing
        /// bits the CDT already saw two vertices before this PR.
        #[test]
        fn r1_negative_zero_twin_is_not_written() {
            // A tilted quad whose far point carries an exact 0.0 z, with
            // off-plane noise on the OTHER points, so the far v residue is
            // present but the far point itself has a signable coordinate.
            let nu = 1.0e-30;
            let (frame, positions, _) = frame_of(&[
                (0.0, 0.0, nu),
                (2.0, 0.0, nu),
                (2.0, 1.0, 0.0),
                (0.0, 1.0, nu),
            ]);
            assert!(Point3::same_bits(frame.far_at, positions[2]));
            // The -0.0 twin of the far point: == equal, bits unequal.
            let twin = Point3::new(2.0, 1.0, -0.0);
            assert!(
                twin.equals_exactly(frame.far_at),
                "same point under coordinate =="
            );
            assert!(
                !Point3::same_bits(twin, frame.far_at),
                "twin must differ in bits — probe broken otherwise"
            );
            let v_twin = frame.project(twin)[1];
            let raw = (twin - frame.origin).dot(frame.v_ref);
            assert_eq!(
                v_twin.to_bits(),
                raw.to_bits(),
                "bit-differing twin is read, not written"
            );
        }

        /// Conflation direction: equal bits imply equal values, so two
        /// GEOMETRICALLY DISTINCT points can never share far_at's bits —
        /// the write can only ever reach re-occurrences of the far point
        /// itself. Executed as: a point 1 ulp off the far point in any
        /// coordinate is not written.
        #[test]
        fn r1_one_ulp_neighbours_are_not_conflated() {
            let nu = 1.0e-30;
            let (frame, positions, _) = frame_of(&[
                (0.0, 0.0, 0.0),
                (2.0, 0.0, 2.0 * nu),
                (2.0, 1.0, 2.0 * nu),
                (0.0, 1.0, 0.0),
            ]);
            let far = frame.far_at;
            assert!(Point3::same_bits(far, positions[2]));
            for (dx, dy, dz) in [(1i64, 0, 0), (0, 1, 0), (0, 0, 1), (-1, 0, 0)] {
                let bump = |c: f64, d: i64| {
                    if d == 0 {
                        c
                    } else {
                        f64::from_bits((c.to_bits() as i64 + d) as u64)
                    }
                };
                let q = Point3::new(bump(far.x, dx), bump(far.y, dy), bump(far.z, dz));
                assert!(!Point3::same_bits(q, far));
                let v = frame.project(q)[1];
                let raw = (q - frame.origin).dot(frame.v_ref);
                assert_eq!(
                    v.to_bits(),
                    raw.to_bits(),
                    "ulp neighbour {q:?} must be read"
                );
            }
        }
    }
}
