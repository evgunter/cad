# Unit: a reached cap is a class of its own, with one work factor; the offset fit first

Row (P1): `work/scalar/a-reached-cap-has-no-typed-refusal-of-its-own.md`. Its section "The design (2026-12-23)" is the design, and you build **unit 1** of its list. Text: `docs/DESIGN.md` `[failure]` ("Every traversal is bounded"), with `[loud-failure]`, `[failure.taxonomy]` row 6, `[tolerance.recourse]` and `[tolerance.measure]`, approved by Ev on PR 10010 (2026-12-23). Read that PR's body and all its comments. Common brief: `briefs/implementer-common.md`. Branch `scalar/a-reached-cap-is-a-class-of-its-own` from `origin/main` (at or after `3fdf2224929`).

**The rule in three lines.** "Ran out of allowed work" is said only where refining still narrowed the question when the work ran out. A cap decides whether there is an answer, never which. One factor, 1 by default and stated by the call, multiplies every cap, and the document does not record it.

**In your unit:**

1. **The counter** in `geom_core`: a cap's name, its unit, what was allowed, what was spent. It grows out of what is there (`bisect::Budget`, `descent::Work`); do not add a third beside them. Move those two onto it only if that is small. Otherwise say so, and leave them for unit 6.
2. **The standing `Refusal::Capped`** (`crates/geom-core/src/ladder.rs`), its rank first among a ladder's kept refusals, its `Ending` and its words ("allow more work", with the factor's name). Only a loop that has a floor or a stall rule can make it, and the types should hold that: a loop with neither ends as today, with the token in its payload. Every match on `Refusal` and `Ending` is then a decision: go through them all.
3. **The factor**: a whole number, at least 1, a type of its own, handed down as an argument from the public call to the question that makes the counter. It is one opaque value ("the allowance"), so that a shared pool could take its place later without a new signature (Ev on the PR; the row's unit 8). It is no part of `Band` or `Tol`. It does not reach a budget that a caller states (a measurement's), nor `member_budget`, which admits work and does not refine.
4. **The offset fit** (`crates/geom-brep/src/offset_fit.rs`): `OffsetFitError::WallReached` at the sample cap and at the work bound is a cap reached, and the factor multiplies both constants. Its stall keeps its own arm and its ending. `validate::classify_offset_fit` files `WallReached` as in band today, which no band decided. `SeedOverCap` is refused before the first round: decide by the rule which it is, and say why.
5. **The doors**: Rust and Python alike (the evaluation, and the shell and offset verbs that fit). The refusal names the cap, how far the search got and the factor that was in force, so that a script can raise it and retry on the standing alone.

## What to work out, and tell me if it does not come out

- **A refusal from the cache.** The factor enters no key, since no shape depends on it. But a refusal does. So an evaluation that is run again at a higher factor must ask a capped node again and not be handed its stored refusal, and one run again at a lower factor may keep a stored answer. Find where a node's error is kept, and make it so. If that cannot be had without a key, stop and tell me.
- **Certified again at rest.** A body that needed a factor of 4 is validated by a call at 1. Does the check refit, or read what is stored? By the second line of the rule, a check may refuse for want of work, and may never call the body wrong. Say what happens.
- **Overflow.** A factor times a constant, in the counter's own integer. Saturate or refuse the factor at the door, but never wrap.

## Not in it

The other caps (units 3 to 6), the runs with halved and doubled caps (unit 2), a shared pool (unit 8), and a control in the viewer. If the viewer has no way to state the factor, file a row in the program that owns it, with the sentence that its user would read.

## Done when

- a fit that main refuses at the sample cap refuses as `Capped` at a factor of 1 and answers at a higher one, or keeps refusing at every factor and then as a stall. Find real inputs for both; the constants' docs name one run that stops on the cap;
- a fit that main answers gives the same bits at factors 1, 2 and 8, over the offset rows of `geom-brep` and `sweep`;
- the two questions above have a row each, from the document door;
- the Python stubs and docs say the factor, and a script's retry is a row;
- DESIGN's *Not yet* says only what is left, `crates/geom-core/README.md`'s table and the payload sweep in `scripts/run-gates.sh` agree;
- each new row reddens under a mutant that you name.

Letter M, DUAL: a second reviewer reads the whole unit if the first finds something major. The row stays open for the later units: I keep it. PR 10159 (`scalar/a-claim-on-a-volume-states-its-tolerance`) changes what a volume claim says when its refinement stops first. Leave that text alone, and say in your PR where the two meet.
