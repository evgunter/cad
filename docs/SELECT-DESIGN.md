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
  below: never a float equality.

**Position is measured from the body's own geometry (GS-Q6)**, a planar
face of the body selected from, never from the world's axes. The rule
then moves with the part, where "z ≈ 1" would not. The stated length is
a formula (§5), so it can be written against a named variable.

**Convexity is reserved, not built (GS-Q2).** An edge's wedge
(`topo::edge_wedge`) is read at stations along it. A finished body has no
edge that changes sign (DESIGN [topology.conventions]), so each has one
class, and an atom owes a reading of the whole edge to say which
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
