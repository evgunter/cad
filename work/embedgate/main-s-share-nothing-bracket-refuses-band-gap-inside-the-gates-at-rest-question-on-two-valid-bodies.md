---
id: main-s-share-nothing-bracket-refuses-band-gap-inside-the-gates-at-rest-question-on-two-valid-bodies
kind: issue
title: One share-nothing bracket, two stall rules: main's callers refuse BandGap at a stall, the at-rest gate and the shell's cavity walk on
status: open
opened: 2026-12-18
priority: P2
cost: M
design: true
---


## What this records

The gate's merge of main `2c4601fa37` (PR 9561) brought in main's
share-nothing bracket (`topo::clearance::least_distance`, refined against
the band). Main and the gate disagree on what a bracket that stalls in the
band means.
- **Main's rule.** `crates/topo/src/share_nothing_rows.rs:1-6` says:
  "wholly in the band, or with its lower end in the band when its
  refinement stalls, it refuses them typed, `EngineRefusal::BandGap`".
- **The gate's rule.** Before the merge, the gate's at-rest and cavity
  questions had no bracket. Their walk split such a pair on, and its own
  proof and budgets decided it.

No ratified text decides the stall. `docs/DESIGN.md`'s `[topology.tiers]`
clause, "A face refuses as within the band only where every point of it
is decided so" (lines 1049-1050), governs two faces that share something.

## What PR 9561 does

It keeps each side's rule in its own questions. It does not merge the two.
- **The policy.** `clearance::AtStall { Refuses, Walks }` sits on `Sweep`.
  `embedded` and `embedded_asking` keep `Refuses` (main's). The new door
  `embedded_at_rest` asks `Walks`, and the at-rest finish
  (`validate.rs`) and the shell's cavity question (`shell.rs`'s
  `cavity_embedded`) ask through it.
- **The distinction.** `Least::AtBand { wholly }` carries it. A bracket
  wholly in the band refuses `BandGap` under either policy.
- **The pin.** `bracket_rows::a_stalled_bracket_refuses_or_walks_by_the_question_and_a_wholly_in_band_one_refuses`.

## Measured

- **The stalls are deep.** On this merge (opt 1, default ε), every one of
  the revolved notch's 0.3-band refusals is a stall, not a bracket wholly
  in the band: lower end `3e-9`, upper ends `1e-3` to `0.3` m. On the merge
  before this policy, the at-rest asks of two valid bodies were refused
  `BandGap` at such stalls, and both passed on the gate before the merge.
  They pass again under `Walks`:
  - `sweep::all band_turn_overrun_fillet::a_fillet_turn_builds_at_the_chamfers_band_and_escalates_in_its_own`,
    at every ε;
  - `sweep::all shell_curved_mouth::a_dome_short_of_tangent_shells_at_its_upper_root`,
    at 1e-6, `separation: (1.62e-6, 0.466)`.

  Measured on the merge under `Walks` (opt 1, `--profile ci`): the fillet
  turn passes in 2.7 s at default ε and 0.8 s at 1e-6, and the dome in
  0.43 s and 0.33 s. Neither walks to the pair budget.
- **The cost.** Under `Walks` a stalled pair costs the walk's price. That
  was the reason main's bracket refuses at the stall: the gate measured
  its notch ask at 1,669 s on the pair budget.

## What the shell's cavity names

`AtStall::WalksAndNames` is the cavity question's now (`embedded_cavity`). It
walks on exactly as the at-rest gate does. Where its walk is then stopped by a
budget, and the pair that spent that budget is one whose bracket stalled, it
refuses `BandGap` with that bracket, as main does, and not the budget. So a
cavity that stands off a face within the band is refused in main's words
(`shell_cavity_embedded::a_cavity_the_engine_cannot_certify_refuses_uncertified`),
after the walk's time and not at once. The at-rest gate still names the budget.

## The question

Should one bracket have one stall rule? If so, which: refuse at the
stall everywhere (fast, but it refuses bodies the walk certifies), or walk
on everywhere (it certifies them, at the walk's price)? That is for a
later design sitting. It needs Ev only if the answer changes a ratified
clause.
