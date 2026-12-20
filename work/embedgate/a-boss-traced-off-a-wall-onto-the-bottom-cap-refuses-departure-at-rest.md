---
id: a-boss-traced-off-a-wall-onto-the-bottom-cap-refuses-departure-at-rest
kind: issue
title: The Python facade's boss traced off a wall onto the bottom cap's chart refuses Uncertified Departure at rest (depth 0.5)
status: open
opened: 2026-12-20
priority: P1
cost: E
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

## Fix

Name the union's touching pair, then attach it to the EMBEDCORNER
departure row that owns that shape, or keep this row.
