# The problem: two neighbouring faces that are decided to lie neither on one surface nor on two

Read `docs/prompts/designer.md` in full first; it binds you. You design an
answer; you build nothing and edit nothing in the tree.

**Where to look.** Two trees, neither to be changed:
- `/root/.local/share/cad-work/lever/facets`: PR 7948's branch with main
  merged in (PR 10807). Code questions are about this one.
- `/home/user/cad`: main as of 2026-12-24, with the tracker (`work/`) and
  the current `docs/DESIGN.md` and READMEs, PR 10745's text included. Read
  design text here.

**What is wrong.** A finished body has maximal faces (DESIGN
`[topology.conventions]` and `[topology.tiers]`), so tier 3 asks of every
two faces that share an edge whether a merge would make them one. Where
that is not decided, the body refuses (`MergeUndecidedAtRest`), and so does
the merge that ends an import or an operation. An ordinary round shape
drawn with flat facets meets this: a cone of radius 2 mm with 100 facets, at
ε = 1e-6 m. The measured bodies are in
`/home/user/cad/work/lever/a-body-refuses-where-two-of-its-faces-are-not-decided-to-lie-on-one-surface-or-two.md`;
read it in full. Main builds these because it reads the pair otherwise, in
a way that PR 7948 (approved, not yet on main) says proves nothing: read
that PR's body, and `crates/geom-core/README.md` "Float rounding" and
"Levers and extents" on its branch.

**What needs deciding.**
1. What the kernel should hold of two neighbouring faces whose surfaces are
   not decided to be one or two, and what becomes of the body: at rest, at
   the end of an operation, and at import.
2. What then happens at everything that acts on the answer. List the
   readers yourself: the merge, the boolean's glue of two bodies' faces,
   the contact records, the edge join, the census, the naming of faces and
   the persistence of names, a re-import of an export, and any other.
   Where they differ in what they need, say how and why.
3. What the author or the importer of such a body sees, and what a later
   operation on it does, including one that trims a face so that the answer
   changes.
4. Which ratified text your answer keeps, contradicts or shows to disagree
   with itself, and the text you would write in its place.

**Bounds that Ev has already set.** Nothing at `f64` holds, combines or
decides a rounding bound (PR 8299). A class of valid bodies that newly
refuses goes to Ev if someone would write such geometry naturally
(PR 8299). Zero over an extent and definite over an extent are claims, each
held with what proves it (PR 7948). No merge moves geometry past a Zero
verdict. All of it is open to challenge under section 2 of `designer.md`.

Check the numbers that you lean on. Small programs of your own outside both
trees are fine; a build of the kernel is slow, and is not expected.

**Report** as `designer.md` section 5 asks, at most 150 lines, as your
final message. Do not name your model anywhere in it. Work through three
bodies at least: the cone of 100 facets, the needle 2.6ε wide of
`topo/props.rs`, and a body of your own where your answer is least
comfortable. Do not read any branch under `analysis/`, nor
`docs/DESIGN-FORK-LOG.md`.
