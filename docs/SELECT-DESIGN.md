# Geometric selectors (SELECT-DESIGN)

Ratified (Ev, PR 286). How a caller asks for "the straight edges" or
"every face above this one". The structural selector, which matches on
names alone, is `crates/editor-core/src/names/README.md`'s; the code
here is `names/geompred.rs` and `names/select.rs`, over the kernel's own
tests in `topo::query`.

A selection is answered once and kept. A selector runs against one
evaluation and returns names, and the caller stores them: there is no
live query in a recipe (DESIGN `[identity]`). Everything below follows
from that and from the rule that a numeric decision has a margin.

## §1 — Predicates are exact or decided

- **Exact**: a curve's kind, a surface's kind, the pair of kinds across
  an edge. The stored tag is the semantic kind, since analytic geometry
  has one native representation, so reading it is total, needs no margin
  and is given none. Geometry a recipe spelled as a spline is a spline
  to a selector.
- **Decided**: an entity's signed distance from a plane, compared with a
  stated length. It is a `k_stats::decide` site like the kernel's own,
  named `sel_*`, in the K census (GS-Q1), and it reads within, above or
  below: never a float equality. So is which way a face leans against a
  pull direction (below).

**Position is measured from the body's own geometry (GS-Q6)**, a planar
face of the body selected from, never from the world's axes. The rule
then moves with the part, where "z ≈ 1" would not. The stated length is
a formula (§5), so it can be written against a named variable.

**A direction is read from the body too (GS-Q6).** A pull is the way one
of the body's own planar faces faces, its outward normal, and never a
world vector, so a rule about it turns with the part. The opposite pull
is asked for as the opposite lean.

**Which way a face leans** (`FaceLean`, DRAFT-DESIGN DR3) is read from
the normal that points out of the material, against the pull:

- **With** it where the two make less than a right angle: the cap that
  the pull is named by, a boss's wall that narrows the boss toward the
  pull, a pocket's wall that widens the pocket toward it, and the
  pocket's floor. These come free as the part is pulled.
- **Against** it where they make more: the cap at the other end, and an
  undercut, which is a boss's wall that widens toward the pull or a
  pocket's that narrows.
- **Parallel**, a wall that runs along the pull. An undrafted wall is a
  definite answer and never a refusal.
- **Both**, a face that leans each way in different parts, as a rod lying
  across the pull does. No face is left out of all four or in two.

**It is decided on how far the face runs sideways while it leans that
way**, since an angle matters only by what it moves (DESIGN
`[tolerance.epsilon]`). On a plane that is the sine of the normal against
the pull times the wall's extent up its steepest line. On a curved face
the sine falls to zero at the silhouette, so a face that overruns its
silhouette by a small angle runs back only by the square of it: a blend
tangent to a wall leans the one way, though its rim is parallel to the
pull.

**The whole face answers, and only the face**: not the surface past its
edges, and not a sample of it. Each way is bounded from below at points
of the face and from above over a region that holds it, and is decided
where the two agree. Where they do not, or the run is in the band, the
answer is undecided, and it refuses (§2) only where that way would change
it.

**Convexity is reserved, not built (GS-Q2).** An edge's wedge
(`topo::edge_wedge`) is read at stations along it, and one that changes
sign has no single class, so an atom owes a reading of the whole edge
(`work/refs/selector-has-no-sharp-edge-atom-so-a-kind-pair-takes-tangent-seams.md`).

## §2 — Geometry filters what structure selected

The structural pattern matches on the name value alone, which is why it
is usable wherever a name is. A geometric predicate needs the entity, so
it is a second stage, `select_where`, not a field of the pattern: the
pattern narrows the names, and each survivor is resolved and tested
against the conjunction of the atoms. A union is two calls.

A decided atom may have no answer, and neither silence is honest, so
`select_where` can refuse where `select` cannot:

- **A margin in the band refuses, naming the candidate.** Including it
  or dropping it would each be a guess.
- **A face whose lean nothing bounds refuses, naming it.** The atoms are
  asked in the order written and the first that fails settles a
  candidate, so a surface kind put ahead of the lean leaves such faces
  out. *Not yet:* a lean over a spline or a spindle face
  (`work/newverbs/a-spline-or-spindle-faces-lean-is-not-bounded.md`).
- **A tied name is asked of every candidate (GS-Q4).** All match and the
  name is in, still tied; none match and it is out; a mixture refuses.
  Leaving tied names out altogether would shrink the result silently.

No atom orders its candidates, so none ever picks one of several. A
"nearest to X" door would, and would owe an order by intrinsic
quantities, a tie and never a pick where the margin is in band, and a
documented residual (DESIGN `[determinism.equivariance]`).

## §3 — Nothing is detected or declared

A boolean glues every coincidence its margins decide zero and refuses
the undecided band (DESIGN `[coincidence.booleans]`). So no selector
offers a contact to declare, and no refusal does.

## §4 — A selection is one type

A GUI's selection is the value a recipe stores, `Vec<StableName>`, which
already spans entity kinds. From the click onward the GUI is a library
caller: there is no second selection object, no conversion and no second
rule for a name that no longer resolves. What is the GUI's own (picking,
filters on offer, that undo leaves the selection alone) is
`crates/viewer/GUI-DESIGN.md`'s.
