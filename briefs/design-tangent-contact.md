# EMBEDCORNER — design problem: a contact at a vertex that is tangent to rounding

For designer lanes. Read `docs/prompts/designer.md` in full first: it
binds how you work and what your report contains.

## The problem

`crates/topo/src/injective.rs` decides, for a pair of cells of two faces
of one finished body, that the faces are apart there, by presenting each
face's part of the cell and finding a separator that takes opposite
strict signs on the two (see its module docs; `docs/DESIGN.md`'s
`[topology.*]` clauses and the crate README under `crates/topo/` for the
embedding question it answers). Two rows on EMBEDCORNER's slate are
cells holding a vertex where something is tangent, and today both end
the same way: the walk splits every cell holding the vertex to its depth
floor (40) and refuses there, with an exit that names a missing reading
rather than the contact.

1. `work/embedcorner/a-tangent-contact-of-two-boundary-edges-at-a-vertex-is-read-at-no-depth.md`
   (P0, H): two boundary edges of ONE face meet tangent at a vertex — a
   zero-angle corner of two curves, a coordinate line and a curve
   tangent at the vertex, a lens whose two vertices sit at one contact.
   No presentation reads the face's part of a cell holding that vertex.
2. `work/embedcorner/a-plane-cell-holding-an-arc-and-a-line-across-a-thin-face-reads-local.md`
   (P0, M; read its "Traced" section): TWO faces at a vertex they share
   alone, each presented as a corner there, whose two corners' cones
   share a ray (a plane tangent to a hole's wall along the seam ruling
   that ends at the vertex). By Gordan no plane through the vertex parts
   two cones that share a ray; only a separator of second order could.

What needs deciding: what the embedding question should do at a contact
that is tangent to within rounding — read it (at second order: two
curvatures decided apart, a quadric separator, or something else), or
refuse it at once with a refusal that names the contact, or something
else; and whether the two rows are one decision or two. Both rows say
the bodies are valid as built (fillet, boolean and sweep tests build
them as finished results).

Where to look: the two rows and their witnesses; `injective.rs`'s
corner readings (`corner_of`, `reading`, `present_corner`,
`present_vertex_corner`, `leaves_line`, `curve_onward`), its separators
(`planes_through`, `wedges_apart`, `graph_of`, `sign_on`, `parts`) and
its refusal types (`Unpresented`, the `Structural` locus,
`EngineRefusal::Uncertified`); `docs/DESIGN.md` on fail-loud refusals
and on what a finished body certifies; EMBEDCHART's slate
(`work/embedchart/`), whose `unparted-vertex` work reads presented
faces at a vertex alone that no separator parts.

## Mechanics

You run in your own cloud session, read-only: no branch, no PR, no push.
Your report (≤150 lines, the two sections `designer.md` specifies) is
your final message. Do not name your model.
