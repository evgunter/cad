---
id: a-boss-traced-off-a-wall-onto-the-bottom-cap-refuses-departure-at-rest
kind: issue
title: The Python facade's boss traced off a wall onto the bottom cap's chart refuses Uncertified Departure at rest (depth 0.5)
status: closed
opened: 2026-12-20
priority: P1
cost: E
pr: 9689
closed: 2026-12-20
---

## Finding

`crates/pncad-py/tests/test_traced_profile.py`'s
`TracedProfileTest.test_a_boss_traced_off_the_wall_on_the_bottom_caps_chart_stands_outward`
(subtest `depth=0.5`, its assert at `:130`) errors in PR 9561's CI on head `a666bdfbe3` (run 50244822523), `python suite`
job 154966697838. "Union 6b1c6861ca88 failed: the Boolean op refused: the
Boolean's result is not a finished body … no local certificate discharged
two touching faces (Departure arm)".

It is gate-carried. The same error is on PR 9542's run (`fc62a61863`,
before main's merge), and the refusal kind exists only on the gate.

It is P1: a valid body built through the public facade, refused at the
default ε.

## Named (2026-12-20)

The Python boss is the body of the Rust mirror,
`editor-core::all intent_s6_e_traced_on_a_face::a_boss_on_the_bottom_cap_stands_outward_and_its_pocket_runs_up_the_wall`
(`crates/editor-core/tests/intent_s6_e_traced_on_a_face.rs:200`), which
is red on `embedgate/gate` `65d2688e73` at the union its `tangency`
helper builds (`crates/editor-core/tests/intent_s6_d_tangency.rs:130`),
in 13 s. A probe that was measurement only read the union's finding:
`EmbeddingUncertified { Uncertified { a: 4v1, b: 11v1, shared:
Edge(11v3), arm: Departure }, width: Cell }`, the cylinder's wall
against the plane across the bottom rim circle.

The body is valid. The boss hangs below the base, sharing the plane
`z = 0` with the cap, and its long side, the line at `y = −r`, leaves
the rim circle tangent at one point: a horn on the exposed plane face,
against the wall across the rim, a concave crease. Main builds it, and
both tests pass there.

It is EMBEDCORNER's
`a-concave-crease-between-a-cylinder-and-a-plane-beside-a-seams-vertex-refuses-departure`,
whose Finding lists this pair (`4v1 × 11v1` across `11v3`) among the
editor-core readings, and whose traced witness is this shape. Both
tests are attached there as witnesses; whether the cell exits at
`line_onward` as that witness's does is untraced. This row is parked on
that one, so the gate's landing tracks the Python test.

## Cleared on the merge (2026-12-20, PR 9689)

The concave-crease row closed on main (EMBEDCORNER's PR 9516,
`crates/topo/src/injective.rs`), and the gate takes it in PR 9689's
merge of main. On that merge, at the default ε, both witnesses pass:
- the Rust mirror,
  `intent_s6_e_traced_on_a_face::a_boss_on_the_bottom_cap_stands_outward_and_its_pocket_runs_up_the_wall`,
  in 30 s, at `9b4696de52`;
- the Python boss (`test_traced_profile`, both subtests), on a wheel
  built at `747993f5b9`, in 8.4 s.
