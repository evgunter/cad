---
id: a-retrying-drives-ladder-closes-no-decision-on-main
kind: issue
title: The line×line fillet records no radial, so the tier lost 37 decisions a leaf on the bracket at PR 7686 (the retrying key rows are green on another fixture since PR 8382)
status: closed
priority: P1
cost: M
opened: 2026-11-29
branch: boxfinish/fillet-radials
closed: 2026-12-13
pr: 9119
---



## Measured

`crates/editor-core/tests/a_nodes_result_at_the_symbolic_scalar_is_its_keys.rs`
(slow set):

- `one_key_one_result_across_leaves_in_a_drive_that_retries` panics at
  its `assert!(read.retried > 0, "the ladder closed a decision")`,
  printing `retrying: 52 keys, 38 repeats, retried 0, registrations 1116`.
- `two_drives_are_the_same_on_one_thread_or_many_and_with_the_table_or_without`
  panics `the ladder closed a decision in the retrying drive` on the
  same read.

Reproduced alone on a clean `origin/main` worktree at `20dc54cd7`
(2026-11-29, local debug build), so it does not come from the branch
that found it (PR 7865). The latest nightly (run 117, main `2da4980d9`)
cannot show it: its default-eps full suite was killed at budget with no
report.

The fixture, `retrying(tol)`, is
`m10_7_r2_probes_interval::bracket(10·ε)`, documented as "a document
whose replays run the retry ladder". Its replays now close no decision
on the ladder, so the rows' premise no longer holds: either the
fixture stopped reaching a retried decision, or the ladder stopped
counting it. Recent commits on the file: `15c20abc4`, `cd7c91c10`.

## Dispatched (2026-12-05)

Implementer on Opus 5.5, branch `boxfinish/retry-rows`, brief `probe/briefs/retry-rows.md` on `boxfinish/briefs`. Letter M. It diagnoses first (which merge turned the rows; whether the fixture's decisions now close before the ladder, the count is lost, or the ladder stopped running) and reports before changing anything outside the test file.

**Tier:** orchestrator's read if the repair is a fixture re-cut in the test file alone (the rows' floor moved to a document that still retries); a single FULL review on Fable 5.2 if it reaches `src` (a lost count or a regression in the tier is a correctness change).

## Diagnosed (2026-12-05): a tier regression at PR 7686

Measured by the lane (`boxfinish/retry-rows`), CI profile, 4 builds:
green at `80d5f823b8` (PR 7710) and at `39e0a47f54` (the last `src`
change before the merge), red at `4dd7fb8f45`, the merge of PR 7686
(BOXFINISH's signed-radius unit, "arcs store their radius as the
literal their construction decided"). PR 7712's refuter is cleared: on
main, with it switched off, the totals are identical.

On the fixture (`bracket(10ε)`, 9 leaves, every leaf alike), the same
25,821 decisions at both commits:

| | symbolic | numeric | retried | frozen per leaf |
|---|---|---|---|---|
| `39e0a47f54` | 11,961 | 13,860 | 54 | 54 |
| `4dd7fb8f45` | 11,736 | 14,085 | 0 | 373 |

225 decisions moved from symbolic to numeric and none closes earlier.
The ladder's 54 were all `carrier_matches_mapped_source`; at the
merge that predicate is Symbolic 2,835 / NumericZero 162 with or
without the ladder (2,961 / 36 with it before), so the ladder is asked
on every leaf and closes nothing. Also lost: `carrier_endpoint_start`
and `_end` (36 each), `ssi_hull_sup` (18), `carrier_on_surface_1`
and `_2` (9 each); `carrier_line_circle` gains 9.

So neither the fixture nor the count is at fault: the rows caught a
regression in what the symbolic tier closes. PR 7686's body reported
1,310 symbolic / 374 frozen on this bracket at its head and never set
it beside the 54 frozen before it. **Ruling (orchestrator):** the rows
stay as written and red; the floor is not re-based on another
document. The lane traces one decision to the mechanism (a form past
the budget, an identity the reducer no longer matches, or nodes frozen
at mint), says whether any moved decision now carries a sign where it
was an identity, and stops before a fix. It also tests main's other
unrowed `editor-core` reds at the same pair of commits.

## Mechanism (2026-12-05, the retry-rows lane; measured unless marked)

Instrument: `bracket(10ε)`, root leaf, fresh table, at `39e0a47f54`
(PR 7686's parent on `src`) and `4dd7fb8f45` (PR 7686), the shape report
and the cost profile taken together. Both commits ask 2,869 shapes and
1,356 discharges with the same predicate name at every index, so the
two are compared decision by decision.

- **What closed the lost decisions.** Per leaf PR 7686 loses 25
  decisions and gains 1 (nine leaves: the 225). Every one of the 25 was
  answered at `39e0` by the registry's rung of the ladder (the door),
  never by the plain or the early form: `carrier_matches_mapped_source`
  14 (8 at attempt 0, 6 at attempt 1, the ladder's six per leaf),
  `carrier_endpoint_start` 4, `carrier_endpoint_end` 4, `ssi_hull_sup`
  2, `carrier_on_surface_1` and `_2` one each. The gain is one
  `carrier_line_circle`. At `4dd7` the door answers 6 decisions on the
  whole leaf, against 31.
- **One decision traced** (`carrier_matches_mapped_source`, index 181;
  enclosure `[0, 6.24e-12]` at both commits). The margin is
  `sqrt(dx² + dy²)`. The carrier side is the identical node at both
  commits (216 terms). The mapped side is `centre + radius·F` with `F`
  frozen and identical at both; its radius is `abs(0.0005 + p)` at
  `39e0` and `0.0005 + p` at `4dd7`. The square of `dx` freezes on the
  coefficient bound at BOTH commits (the difference under it is 264
  terms against 288, over a 24-term denominator). At `39e0` the plain
  and early forms are frozen as well: the decision closed only because
  the door substituted a registered fact.
- **Which fact** (two runs, each in its own worktree and reverted).
  `39e0` with only the two rim registrations of
  `Arc2::register_endpoints` taken out (`rim(a) = radius`,
  `rim(b) = radius`, which PR 7686 retired as "a theorem of the plain
  form"): exactly the six attempt-1 door closures go numeric, nothing
  else moves, and the leaf's `retried` goes 6 to 0. `4dd7` with that
  pair registered again in the signed spelling: `retried` 14 per leaf
  and 126 over the drive, the red row passes; against `39e0`,
  `carrier_matches_mapped_source` 12 of 14 back, `carrier_endpoint_start`
  4 of 4, `ssi_hull_sup` 2 of 2, the two `on_surface` back, and 8
  `on_surface` decisions that were numeric even at `39e0` close; still
  lost, `carrier_endpoint_end` 4 and `carrier_matches_mapped_source` 2
  (inferred: door closures that rested on another of PR 7686's
  spellings, the carrier's end and landing through `/radius` where it
  was `/rim`; unmeasured).
- **What the rim fact is.** `‖x − c‖ = r` holds a root and holds only
  where `r > 0` was decided. PR 7686's review admitted
  `Arc2::register_radials` as root-free identities true at either sign
  of the radius; the rim pair is neither.
- **The frozen column** (54 to 373 per leaf) is mostly one predicate,
  `pcurve_cylinder_chart_incident`, paying 510 coefficient freezes where
  it paid none; its outcomes are the same at both commits. The lost
  decisions are lost to the door, not to that.
- **Soundness.** No wrong answer: across the nine leaves the definite,
  invalid and indeterminate tallies are identical per predicate; on
  leaf 0 the only moves are 25 symbolic to numeric-zero and 1 the other
  way, and nothing gained a sign. The cost is 225 identities answered
  in band where they were proved.

So PR 7686's premise, "the rim is a theorem of the plain form", holds
only where the plain walk reaches the theorem; on this fixture's
margins the walk freezes on a coefficient bound first. What follows
from that is being weighed by designers (2026-12-05).

## Weighed (2026-12-05): two designers agree at their first reports

Record: `analysis/design-fork/a-retrying-drives-ladder-closes-no-decision-on-main`.
Not put to Ev: no ratified text changes; both keep E12's registrant
sentence ("equal at every parameter value, not only where a decision
came out as it did", approved on PR 7003).

**What the issue is evidence of.** One verb throws away a direction it
knew exactly. The bracket's one parametric arc is a line×line fillet.
The verb builds the centre as `t₂ + σ·r·n̂₂`, so it holds both unit
radials, `−σ·n̂₁` and `−σ·n̂₂`, with no root taken; it records neither
(`fillet_arc` builds a `BuiltArc` with `radials: None`), and validation
mints `(t − c)/‖t − c‖` through a root. With the radius stored as `r`,
"the carrier's end is the vertex" then needs `‖a − c‖ = r`, which holds
only where `r > 0` was decided and is no theorem of any plain form:
`√(r²) = r` is not one. So the Mechanism section's last sentence
understates it. The freeze on the coefficient bound is a symptom and
no budget or rule should change for it. Before PR 7686 two things
bridged the gap: the rim pair (the ladder's six per leaf, measured),
and `Arc2::carrier_end` spelled through `/rim`, so that the registered
"carrier end = b" was the very node the reader built (inferred to be
the nineteen first-attempt closures; PR 7686 respelled it `/radius`,
correctly, and no reader builds that node for a fillet arc now).

**Corrections to the record.** PR 7686's design retired the rim facts
"for arcs that record their directions"; the build retired them for
every arc, and the measurement behind "certifies with no registration"
was the plate's circle, which records its radials. The review's ruling
that the bracket's loss is "a cost of the design's own spelling" was
made without the mechanism: it is an omission in the fillet.

**The final state both recommend.** Every construction that proves
where its arc's ends are records the two radials it proved them by, in
the same value as the proof, so "proved, no radials" does not
typecheck; the fillet's setback is spelled with the literal sign
(`σ·r·tan(φ/2)`, not `r·|tan(φ/2)|`), which is what makes its
registered tangency an identity at every value. Nothing about a sign
is registered; the rim pair stays retired; the tier and E12 do not
change. A minted radial remains only for arcs whose ends hold to a
decision, where an in-band answer is the right one. Rejected by both:
registering the rim again (E12 forbids it and the witness cannot tell);
the tier reading decided signs (its row's trigger is not met: a
sign-free thing exists and is dropped); storing `|r|` again.

**The two red rows (the orchestrator's sequencing; this replaces the
ruling above that they stay red).** Their property is "a node's result
is a function of its key, in a drive where a retry closed something";
`retried > 0` is the guard that keeps it from being vacuous, a premise
about the fixture and not something the tier owes. On the bracket it
was true only through the retired axiom, and under the fillet change it
is expected to stay false for a good reason (the identities close on
the first attempt). So the rows move to a document whose ladder closes
a decision for the reason the ladder exists, now, and main does not
stay red for the fillet unit. What the tier proves on the bracket is
pinned where it already is (`sym11`'s bracket receipt, which the fillet
unit should bring back to at least 1,329 proved and at most 53 frozen).

**In flight:** the lane's probe of the fillet change (branch
`boxfinish/probe-fillet-radials`, no PR), which decides whether it is
the whole answer; then the unit, after PRs 8364 and 8365 (the radials
are that unit's `UnitVec2`).

## The six the trace left unexplained (2026-12-05, measured by knock-out at `39e0`)

Indices 177, 1277, 1339 and 346 (`carrier_endpoint_end`) and 186, 355
(`carrier_matches_mapped_source`) on leaf 0, each closed by the door at
its first attempt. With every registration site behind a switch and one
family knocked out per run:

- all six are lost without `Arc2::register_endpoints`' "the carrier's
  end" (`carrier_end(a) = b`), and all six without the sweep's
  `register_placed_carrier_end` (the placed circle's end against
  `place(arc.carrier_end(start))`); "the landing" also loses 186 and
  355; the rim pair, the radials, rigidity and the tangent lose none of
  them.
- So they were closed by a **chain**: the placed carrier end is the
  sketch carrier end, which is the far vertex. At `39e0` profile and
  the sweep registered the same node, `arc.carrier_end(start)`.
- On main profile registers `on_turned_radial((a−c)/radius)` and the
  sweep registers against `place(arc.on_turned_radial(radial))`, where
  `radial` is the spec's unit radial, recorded or minted
  (`seg::mint_radial`). Two nodes; the chain is cut. Inferred, to be
  checked in the fillet probe: on this fixture the radial is the minted
  one, so the two nodes differ by exactly the rim against `r`.

This is the same loss as the nineteen, by a second route: a fillet that
recorded its radials would give both registrants one node. The fillet
unit therefore owes that the carrier's end is spelled from the recorded
radial at both registrants.

PR 7850's on/off row (`a_drive_is_the_same_with_its_node_store_on_or_off_on_one_thread_or_many`)
at its head: `retried 0`, red at "the ladder closed a decision in the
retrying drive"; with the rim pair re-registered, `retried 42` and
green. It is red for this row's reason and no other.

## Re-cut (2026-12-06): main is green; what is left is the fillet

PR 8382 moved the two key rows to a document whose ladder closes
decisions for the ladder's own reason (the rounded pad with its first
leg as an angle), so main is no longer red here and the row is no
longer P0. What it holds now is the unit the designers agreed: the
line×line fillet records the two radials it proved its ends by (P1:
one verb throws away a direction it knew exactly, and every reader
downstream pays). Parked on PRs 8364 and 8365, which both change
`SegmentKind::Arc` and the radials' type and conflict with each other
while their fix passes run; the retry lane holds the unit and is
briefed when both land.

## M2 (2026-12-06): the ladder, rung by rung (measured; `probe/briefs/retry-M2-report.md` on `boxfinish/briefs`)

Main at `81dc0f23b2` and M1's tree (`boxfinish/probe-fillet-radials`
at `a55fcceacc`); each setting over the root leaf and every half-box
(5 to 9 leaves), a fresh drive table per setting; the count is
decisions closed symbolically against no ladder.

| document | main: G alone | main: A alone | main: shipped | M1: G alone | M1: A alone | M1: shipped |
|---|---|---|---|---|---|---|
| bracket (10ε) | 0 | 0 | 0 | 72 | 0 | 72 |
| pad, first leg by angle (10ε) | 0 | 90 | 90 | 0 | 90 | 90 |
| pad, link, plate, annulus (10ε), the tour's first drive | 0 | 0 | 0 | 0 | 0 | 0 |

- The rule-G mask closes nothing on any document on main. On M1's
  tree it closes the bracket's 72 (`cmms` 54,
  `carrier_on_surface_1/2` 9 and 9), with no rim registration: the
  decisions the fillet's recorded radial restores.
- The rule-A mask (`sqrt(X)² = X` shut) closes only the angle-spelled
  pad's `tangent_gap`, 18 a leaf, on both trees.
- Every decision the ladder closes is `NumericZero` with the ladder
  off and shows FROZEN nodes on its walk: wherever the ladder closes a
  decision it is getting past a freeze.
- The tour's first drive (`real_study: starved()`, 512 leaves) reads
  the same at every setting on both trees: certified 211, refused 301,
  retried 0, frozen 8.
- Corrected by the lane in PR 8382's body: the pad's 18 a leaf are all
  `tangent_gap` (an earlier split by pairing shapes with profile
  records in order was misaligned: 1430 decisions against 1402
  decision-origin records on the bracket's root leaf).

**What the unit owes from this:** a row in which the rule-G rung
closes the bracket's decisions (so the rung has a document on main
that exercises it), and the pad's `sym11` ceiling re-read (63 frozen
against 59 on M1's tree: the four forms named, the pin re-cut once).

## What the unit's head measures (2026-12-13, PR 9119)

On `boxfinish/fillet-radials` with main merged (`0d4a962126`), each
reading the same at ε 1e-6, 1e-9 and 1e-12. The line×line fillet
builds its tangent points from its legs' held unit directors and
records its radials from them, so on the bracket nothing the rung was
to take back freezes any more:

- **Bracket (10ε), whole-box leaf:** 1399 proved, 1557 numeric, 4
  frozen at the drive's default budget; 1397, 1559, 20 at 64 terms. No
  rung closes anything at either budget: no ladder, rule G alone, rule
  A alone and the shipped ladder read the same counts
  (`sym_9_the_brackets_leaf_needs_no_rung`, slow set). M2's 72 were
  fillet margins frozen behind a minted radial; they are theorems now
  with no ladder (`decide_3`: `carrier_matches_mapped_source` `[333, 0]`,
  `carrier_on_surface_1` `[243, 0]` on both columns).
- **Pad (angle-spelled first leg, 10ε), at 64 terms:** the ladder
  retries 5, all through rule G (`arc_span` 1,
  `carrier_matches_mapped_source` 4), each a decision with a FROZEN
  node on its no-ladder walk; rule A closes nothing. At the default
  budget nothing on the pad retries. So the rung's row is the pad at
  64 terms (`sym_9_the_rule_g_rung_closes_the_pads_frozen_decisions`,
  slow set; red with the rule-G mask equal to the shipped rules), and
  the receipt row reads 1542 there.
- **`sym11`:** the bracket proves 1399 and freezes 4, the pad 1572 and
  22 (40 on the unit's base, constructed-loop's tip `a8b282678f`).
- No document in the unit's set retries at the drive's default budget,
  so the ladder has no default-budget row: the bracket's no-rung row
  reads that budget too.

## Closed (2026-12-13, PR 9119)

The line×line fillet records the two radials it proved its ends by,
built from its legs' held directors, and spells its setback with the
corner's decided turn as a literal sign: the final state both designers
recommended. On the bracket the tier proves 1399 and freezes 4 at the
drive's default budget, against this row's target of at least 1,329
proved and at most 53 frozen. The 72 margins M2 measured behind a minted
radial are theorems with no ladder. The rung's row is the pad at 64
terms (`sym_9_the_rule_g_rung_closes_the_pads_frozen_decisions`), and the
bracket's no-rung row reads both budgets. Residue is filed:
`one-end-of-a-mixed-line-arc-fillet-holds-its-radial-and-records-none`,
`fillet-side-and-centre-arcs-and-off-axis-hops-record-no-direction`, and
the angle-spelled leg's director on PROFILE's slate.
