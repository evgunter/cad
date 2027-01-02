---
id: a-served-draft-of-a-steep-angle-winds-its-boundary-twice-at-one-seed
kind: issue
title: At one seed, a draft of 1.32 rad on a fuzzed part is served with a boundary that winds twice about a point, at ε 1e-6
status: open
opened: 2026-12-31
priority: P1
cost: M
---

Found by the 12-31 nightly at ε 1e-6; replayed by GREEN (lane A, round 20).

## What

`crates/sweep/tests/draft_fuzz.rs`, `a_served_draft_is_the_oracles`, is red at one draw:

    CAD_FUZZ_SEED=0x748104bded2e3ebb CAD_FUZZ_EFFORT=1

Part 2, draft 3, of face `5v1`, pulled along +z about a neutral plane at
z = 1.3037536065084683 by 1.3194413075965066 rad (about 75.6°), is served, and the oracle
finds that "the boundary winds 2 times about" the point
(2.9837031479339045, -0.48692220258782637, 0.5973761220880017). The row holds that a
served body has none of the oracle's four faults, and winding twice about a point is one
of them, so the draft serves a body that is not sound. That is a wrong answer, not a
refusal, and it is why this row is P1.

It replays red at all three ε on main `1d75033cb6d` (debug, opt-level 1), and was already
red at the 12-30 nightly's main `e530b1350bc`, so it is no break between those two
nightlies: this nightly drew the seed for the first time. Other draws pass. Since when
was not read further back.

It is a fuzz seed, held here and not pinned.

## Done when

The draft at this seed is refused or served sound, and the seed is kept as a case the row
replays.

