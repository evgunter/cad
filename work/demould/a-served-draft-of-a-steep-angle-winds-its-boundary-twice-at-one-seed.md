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

Two more draws are red on main `62b50d7cc50` at ε 1e-9 (2027-01-02), each a
steep draft of planes that is served with "a side runs through a face":

- `CAD_FUZZ_SEED=0xd4944c35b149c825 CAD_FUZZ_EFFORT=1`: part 1, draft 2, of
  `3v1`, `4v1` and `5v1`, by -1.3224118596476482 rad.
- `CAD_FUZZ_SEED=0x9d0df2a5b91423de CAD_FUZZ_EFFORT=1`: part 1, draft 1, of
  `3v1`, `4v1`, `5v1` and `6v1`, by -1.2898957016754315 rad.

## Done when

The drafts at these seeds are refused or served sound, and the seeds are kept as cases the
row replays.

