# Patterns and mirror (MIRROR-DESIGN P1–P6)

Ratified (Ev, PR 909). What a mirror and a pattern are in a document is
DESIGN `[repetition]`. This page is the kernel's side: how a reflected
body is represented, and what has to be checked. The door is
`topo::mirror_body`, and `crates/topo/src/mirror.rs` holds the
composition, the audit and its residuals.

**P1 — A reflected chart reverses u.** An analytic surface computes its
second reference direction as `axis × u_ref`, right-handed by
construction and never stored. So a reflection cannot be absorbed into
the frame, and the stored surface is the image reparameterized, either
`u ↦ −u` (map the frame forward) or `v ↦ −v` (negate the axis).

Both name the same points, and nothing a user reads is a chart value, so
one convention suffices whatever the mirror plane. It is **`u ↦ −u`**:
`v` carries meaning that invariants consult (a cone's nappe, a
hemisphere, a height's sign), while `u` is periodic, and what its
reversal touches (seams, loop windings) a mirror rewrites in any case.
It is applied uniformly. Should a door ever evaluate at a user's
`(u, v)`, the convention becomes documented behaviour there.

**P2 — Mirror has its own door, and `transform_rigid` stays rigid.** The
rigid door's contract, its witness and its proof that no `sense` changes
all rest on determinant +1. A reflection breaks each: it turns every
loop's winding over, so the image of the boundary bounds the complement
until it is reversed. The tier-3 `+V` invariant is the acceptance test,
since a reflection without that reversal has negative volume.

**P3 — Equivariance is audited at every site a mirrored body's data
traverses**, never assumed (DESIGN `[determinism.equivariance]`). A
residual is allowed, documented, where a symmetry that swaps the
candidates makes equivariance impossible. A mandate with no residuals
would have no end.

**P4 — There is one instancing semantics, the binder** (DESIGN
`[repetition]`). A copy pattern is a placement inside one, and a feature
pattern a construction inside one; neither lowers to the other. A
mirror is a construction because a reflection is not a pose.

**P5 — Interchange.** Import refuses a reflecting placement, and export
follows P1: `advanced_face.same_sense` is `Face::sense`.

**P6 — Hole features are sugar over patterns.** A counterbore is a
stepped cutter, placed and subtracted. What remains unbuilt is
`docs/KERNEL-VERBS.md`'s hole-features row.
