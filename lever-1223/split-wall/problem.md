# The problem: what the split reads of a curved face at a vertex

Read `docs/prompts/designer.md` in full first; it binds you. You design an
answer; you build nothing and edit nothing in the tree.

**Where to look.** The tree is `/root/.local/share/cad-work/lever/defsign`,
a checkout of `oneround/ev-definite-sign` (PR 7948's branch, which holds
main as of 2026-12-22 and the claim types). Do not change it. The code is
`crates/topo/src/splitting/`: `rules.rs` (`apply_rule_a`, `apply_rule_b`,
`apex_reading`, `wall_graze`, `Graze`, `WallReading`), `parallel_face.rs`,
`join.rs`, `neighborhood.rs`.

**The setting.** The split cuts a body by a plane. At a body vertex on the
plane it sorts the faces and edges there to the two sides. Rule (a) asks
how each face at the vertex stands to the plane; rule (b) settles the edges
that lie on it. `crates/geom-core/README.md`, "Levers and extents" (read it
in full), says a verdict over an extent is one of three claims
(`AllZero`, `AllNonzero`, `SomeNonzero`), each held with what proves it, and
where none is proved the reading is refused. PR 9598 made rule (a)'s answer
for a PLANE face such a claim.

**What is wrong.** For a CURVED face rule (a) compares the plane with the
wall's tangent plane at the vertex. What it decides is a fact about that
tangent plane. No page says over which extent the reading is used, or what
it claims of the wall. Beside it stand a bend reading levered through
`Margin::sagitta`, whose number bounds the sagitta from below, so its Zero
proves nothing about every point; and the cone's apex reading. The record is
`work/lever/parallel-face-is-one-type-for-a-plane-face-in-the-plane-and-a-curved-wall-tangent-at-a-vertex.md`
in `/home/user/cad`, and the paragraphs on U2b in
`git show origin/oneround/dsu-rescope:scoping/definite-sign-2026-12-18.md`.
Both are older than the tree; check what you lean on. Eight poses of a long
grazed cylinder are in
`crates/sweep/tests/a_long_cylinder_grazed_about_its_seam_ends_on_the_joins_invariant.rs`.

**What needs deciding.**
1. What the split needs to know of a curved face at a vertex on the plane,
   and over which extent.
2. What a wall's tangency at that vertex claims, what proves it, and what
   each reader may act on it for (the tangent contact, the bend, rule (b)'s
   side, the apex, the join's pairing).
3. Where that is written down: the split has no page of its own.

**Bounds on the answer that Ev has already set.** Nothing at `f64` holds,
combines or decides a rounding bound (PR 8299). A class of valid bodies
that newly refuses goes to Ev only if someone would write such geometry
naturally (PR 8299). PR 9594: an arm read as where geometry stands is a
claim; one that only lets a formula divide is a licence. PR 9596: a point
decided to lie in a face is known on it. All of it is open to challenge
under section 2 of `designer.md`.

**Report** as `designer.md` section 5 asks, at most 150 lines, as your
final message. Do not name your model anywhere in it. Give the outcome of
your answer on: a plane tangent to a cylinder along a ruling, a plane
tangent to a sphere at a vertex, a plane through a cone's apex, a cylinder
long enough that a tilt inside the band at the vertex leaves it at the far
end, and a small curved patch.
