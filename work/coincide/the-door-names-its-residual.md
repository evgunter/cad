---
id: the-door-names-its-residual
kind: issue
title: The coincidence door's recourse names the residual: two free variables of one kind and equal value read as one (the two-placed-poses half is filed apart)
status: closed
closed: 2026-12-21
opened: 2026-10-11
priority: P1
cost: M
branch: coincide/door-names-its-residual
pr: 9714
---

Ratified scope, deferred rather than new: the "recourse (Q3)" paragraph
of `carriers-compare-in-canonical-form`, whose design Ev approved in PR
4322 (FORK-S4F, fork log row 93). The orchestrator left it out of that
unit: the unit replays a document at `Sym`
with every variable a symbol and proves rows by two rungs, but an
unproven row still says only `Recourse::OneConstruction`.

The item asks for more. A residual `v − w`, over two free variables of
one kind and equal value, recourses "make the slot reading `v` read
`w`" (the GUI's offer, `typing-a-value-mints-or-offers-a-variable`). A
residual in two placed poses recourses "place one relative to the
other".

What it needs:
- the deciding margin's DAG node on the reading. A deferred Zero
  already keeps it on the session's list (`geom_core::sym::deferred`),
  so a door over that list reaches the node without growing
  `MarginDiag`;
- a reader of the residual's normal form that recognises `c·(s₁ − s₂)`
  in two parameter symbols, mapped back to their `VarId`s through
  `ParamSymbol::new(var.digest())`;
- for poses, a way to tell which opaque atoms came from which solve
  (one per solve until stage 3).

Done when an unproven row over two separately typed equal values
reports the read-one-variable recourse naming both, pinned beside
`two_variables_typed_equal_are_one_constant_to_the_analysis_lane_and_two_symbols_to_the_door`.

## Evidence (2026-10-23, INTENT's mirror-seam designer pair)

A `Numeric` replay on a pair the document never relates recourses `Budget`. Two examples: the seam of a C-shape's second prong, which is coplanar with a mirror plane by value only, and today any mirror seam. That is the wrong lever: raising the budget cannot prove a coincidence the document does not state. The recourse for that row class should name the statement the user could write: read the plane off a face both prongs are built from, or state the collinearity in the profile. See `work/intent/a-symmetric-parts-seam-is-not-walked-as-one-construction.md`.

## Closed (2026-12-21, cross-program sitting)

Only the two-variable half landed, on `coincide/door-names-its-residual`;
the poses half is filed apart (below).
A row the replay leaves `Numeric`, with no cylinder component left,
whose deciding margin's open Zeros are each `c·(s₁ − s₂)` over one
pair of parameter symbols, or the absolute value of one (a plane
pair's offset reads `|h₀ − h₁|`), and whose two symbols are free
variables of one kind, recourses `Recourse::OneVariable { from, to,
to_named }`: the slot reading `from` reads `to`. `to` is the named one
where exactly one of the two is named, so no naming step is needed
(the ratified paragraph leaves the direction open), else the one the
document declared first; where `to` has no name the words name it first
(two slots read an anonymous variable only once it is named, VR2, which
the edit door enforces: `SharedVarNeedsName`). Whether `to` is named is
read from the document when the row is proved and carried on the
variant, since a finding's `Display` speaks with no document. Their
values are equal by the form: each binds its value plus its own symbol,
so the two values cancelled. The reader is
`geom_core::sym::deferred::difference_of_two_symbols` over the session's
list; the symbols map back to `VarId`s through
`editor_core::analysis::symbol_in` (the one spelling
`var_env_symbolic` binds them by), and the door reads it in
`coincide::replay::one_variable`. At-rest rows are not read: their
census is not re-run, so the replay holds no deciding margin for them.

A row with a cylinder component left is not offered the one-slot edit.
On a revolved wall the deciding margin reads only the high ends'
radii (`a-revolves-wall-classification-is-no-door-row`), so the edit
would prove the row only through that hole, while the component's own
words already give the whole edit ("read one Length for both radii, at
both ends of each wall").

Pinned by `coincidence_door::two_heights_typed_equal_name_the_edit_that_reads_one_for_both`
(the tops of `blocks_on_one_floor`, three cases: neither height named,
the first named, the second named alone; the finding's words with the
document's names; and the edit it names proves the row), the moved pins
of `two_blocks_resting_on_one_floor_are_one_plane_at_their_bases` and
`g_ring_closure_measure::flush_tops_sharing_one_long_span_are_proven_at_every_length`,
and geom-core's `sym_deferred_rows::a_difference_of_two_symbols_names_both`
(named cases, each guard of the form reader pinned by one). Two shapes
with no single slot to edit (a named `from` read by several slots, and
one read only through a definition) are recorded on
`an-unproven-finding-names-the-variable-edit-that-would-construct-it`.

The poses half needs a choice the ratified text leaves open (a solved
pose is no opaque atom since stage 3), filed with its options as
`a-residual-in-two-placed-poses-names-no-solve` (`design: true`). The
mirror-seam evidence above is a residual over unrelated values, which
this half does not change.

Sweep: every site that sets a door recourse from a discharge verdict
(`Recourse::` in `crates/editor-core/src/coincide.rs` and
`coincide/replay.rs`): `prove_row`'s deciding margin (fixed);
`numeric` for the carrier verdict's margin and `one_cylinder`'s
components (not this unit: an at-rest row has no deciding margin in
the replay, and a carrier verdict's or a cylinder component's margin
is not the row's deciding one; a radius component's `r₁ − r₂` keeps
its own words, "read one Length for both radii", in `checks.rs`, and
`prove_row` leaves such a row's recourse as it is);
`swept_along` (a heading, no residual of slots). The blind spot of
that grep, a recourse set outside the two files, was checked by
grepping `Recourse::OneConstruction` over the tree: only tests and
the Python binding's hand-built finding construct it.
