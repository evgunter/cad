---
id: a-parted-path-with-no-turn-is-reported-as-an-empty-flip-crossing
kind: issue
title: A leaf whose path parts from its witness with no sign turned is reported as a flip crossing that names no predicate
status: closed
opened: 2026-11-24
priority: P1
cost: M
branch: boxfinish/parted-gate
closed: 2026-12-06
pr: 8455
---


Found by the lane repairing
`a-witness-records-curved-premise-checks-the-interval-replay-skips-so-no-curved-leaf-certifies`
(2026-11-24), measuring why a curved leaf's refusal carried no
evidence.

**What happens.** `editor_core::drive`'s `diff_verdicts` keeps only
turns: `first_turn` answers `Parted` when the leaf and its witness
name different predicates at one index with no sign turned, and
`.flip()` drops it. `classify_replay` then wraps the empty `FlipSet`
as `FlipCrossing`. So a leaf whose path parted is reported as a flip
that names no predicate, and counted as refused mass.

**Three states end in empty evidence today** (the lane's reading of
the code; the second is measured, on the plate):
- the choices part with no turn (`FirstTurn::Parted`);
- the choices agree end to end and the check sequences part (the
  plate, before its repair: fifteen premise checks logged three times
  by the witness and twice by the leaf);
- the choices agree and one check has another definite sign.
`first_turn` reads choices only (`Path::steps` filters
`Role::Choice`), so the third, a decided difference by any reading,
cannot be named either.

**Why it is a design question.** `docs/ERROR-DESIGN.md` E6 enumerates
the drive's refusal reasons and decides this case: "a leaf definite on
a *different* verdict vector is refused mass (`FlipCrossing`, flipped
predicates named)", and only an indeterminate decision bisects. And
`FlipEvidence::is_empty`'s doc states today's behaviour as intended
("an empty evidence set is possible and is honest rather than a
bug"). Whether a parted path is refused mass, or a leaf not proven
that a narrower box may re-align, and what its evidence names, changes
what E6 decides. Designers weigh it before anything is built.

The repair of the plate's row (the rounding lane's lifted pass is
unlogged) removes the one measured cause and leaves this
classification as it is. (BOXFINISH orchestrator)

## Weighed (2026-11-24)

Three designers, seven rounds (the record is on
`analysis/design-fork/a-parted-path-with-no-turn-is-reported-as-an-empty-flip-crossing`;
every report is on `boxfinish/briefs` under
`probe/briefs/fork-parted-path/`). They end agreed.

**E6's comparison stands as ratified:** a leaf certifies when its
whole record of decisions, checks included, equals the `f64`
witness's. Nothing new is compared and no second run is added. What
changes is what a difference is called:

- **A turn is `FlipCrossing`, and names the decision.** One question
  answered with the other definite sign; the evidence is never empty
  by type. It includes a node that fails on a decided answer where the
  witness builds: 27,667 leaves of one drive family decide an
  extrusion's depth `Zero` inside the band, a failure proven definite,
  and are bisected to the budget today.
- **Any other difference is `Parted`:** not proven the same part, not
  proven another, never a flip. It names the node and step and is
  refused at once.
- **The two lanes recording alike at the nominal is a kernel rule**,
  held by a parity test over the driven witnesses. A lane difference
  is repaired at its site (as the plate's premise check was, PR 7716),
  not tolerated by the gate.
- **A certified leaf "takes the nominal build's decisions"**, where E6
  says it "shares the nominal build's topology".

**What the measurements did to the other answers** (M13, its addendum
and M13b, `probe/` on `boxfinish/probe-build-record`):

- *Certify on what is built (named cells and how they meet)*, the
  first agreed answer: every one of 660 named flips builds the
  witness's cells. Cells cannot gate.
- *Compare with the nominal replayed at the leaves' own scalar:* that
  replay equals the witness wherever anything certifies (342 of 347
  driven witnesses; the rest are a loft that fails and the two
  plates), so once the lanes agree it checks nothing, and a parity
  test does its work off the drive.
- *Compare choices only, leaving checks out:* it certifies a notch
  wherever only a finished-body check reads a crease. No such leaf was
  found; the whole record cannot make that mistake.
- *Certify on form (cells plus what the finished body's checks
  read):* 122 flips move the body across its sketch plane through its
  frame, with no cell, sense or check differing. A record of what was
  built has now missed a fact the decisions held three times.
- All of these gates give every one of the 2,307 measured decided
  leaves the same class.

**A parting is refused at once, not bisected.** No decided leaf parts
from a same-lane replay; every parting measured is between the two
lanes and is there at zero width, where no split helps and bisecting
spends the leaf budget to reach the same sentence. E6 bisects only an
indeterminate decision. If a parting that a narrower box removes is
ever measured, that kind gets its own arm.

**Not settled here, and filed:** 318 flips (`segment_gap` 300,
`carrier_line_circle` 18) turn a decision and move only coordinates.
Whether each decision shapes the part or only routes the build is
read at its site
(`a-lane-choice-is-logged-as-a-choice-so-a-turned-one-refuses-a-leaf-the-general-lane-serves`).

**The unit** (after the text is ratified): `FlipEvidence` holds at
least one named decision by type and `is_empty`, `Unproven::FlipUnfounded`
and the unnamed flip go; `classify_replay`'s failure arm reads the
failed node's log; `Parted` with its node and step; the parity test;
a row that plants a parting at zero width and pins what the drive
spends on it. `drive::contained` then reads only named flips
(`containment-reads-a-flip-crossing-that-names-nothing-as-proof`).
(BOXFINISH orchestrator)

## Rounds 8 to 13: what "decided" means, what a record holds, and what `Parted` is (2026-11-25 to 12-05)

Ev asked on PR 7700 where a parting happens (11-25) and whether, being
a kernel defect, it should be a panic (11-29). Measured answers, then
the designers' final position; every round and note is on
`boxfinish/briefs` under `probe/briefs/fork-parted-path/`.

**Where a parting happened (M19, M20).** The tilted Boolean cut: 41
leaves over six half-widths. In each, the side reader (which side of a
body is material) set its first aimed ray aside on a winding undecided
over the box and answered by a later ray, whose own steps were logged
where the witness logged the first ray's. The build is the same (774
member rebuilds equal); the record held the reader's ROUTE.

**The repair, measured (the "answer only" switch).** With the side
reader's casts leaving no step on the node's record and the answer
recorded once: the cut certifies whole at half-widths 0.025 and 0.05,
certified volume 1.7148 → 5.9570 of 6, parted leaves 41 → 0, 300 of
300 members equal. The tour (1,026 leaves) and the corpus (32,914
leaves, 312 drives): not one leaf changes class; the only record
differences left are 630 lines, each one predicate at one step with
its sign turned (the named flips). No decided leaf parts with no
decision turned in any population measured.

**Agreed by all three designers (round 13):**

- A leaf is decided when every question its build asked was answered
  by a reading definite over the leaf. A reader that tries sufficient
  readings in turn owns its attempts; it records its answer once and
  no step or escalation of any attempt reaches the node. An escalation
  on a node's log therefore means a question ended unanswered, and the
  driver's rule (the first escalation is the leaf's reason) stands.
- No door forwards an unlogged outcome to the node (rounds 8 and 9
  proposed it; measured, it ends nearly every tour certificate or
  bisects the clearance drives without end).
- The rule is held by construction: one door in `k_stats` through
  which code may catch an undecided outcome and carry on, and a census
  pinned at zero of catches outside it. `Foot::on_carrier` (a gap's
  escalation left behind where the clearance answers) and the
  Boolean's pair walk (pairs examined and found apart) are readers of
  this kind not yet through it.
- **`Parted` is a kernel defect, and the comparison that finds it is
  load-bearing** in DESIGN `[failure.taxonomy]`'s sense (remove it and
  a leaf certifies on another record): `unreachable!`, in release too,
  naming the node and step. That clause and "rows 4 and 5 split on
  re-derivation, not on cost" were ratified in PR 5411, on Ev's own
  question why typed refusals of kernel bugs should not be panics.
  Two designers first held a debug assertion beside a standing typed
  refusal (a panic loses a whole drive for one leaf); both withdrew it
  as the cost argument PR 5411 ruled out.
- **While a known cause is open the leaf is refused as a typed
  `Parted`** ("no input should lead to a known panic"). The conversion
  to `unreachable!` is its own row, blocked on gates that run: the
  lane-parity row over driven witnesses, with every kind of node a
  document can hold among them; the census of catches outside the door
  at zero, the pair walk converted; the tilted cut, the plates and a
  sliding-body document as rows with no parting; a planted parting
  that pins the refusal now and the panic's message after.

**The units:** (1) the gate as round 7 has it, with the typed
`Parted`; (2) the reader door, the side reader through it, the census;
(3) the remaining readers through it (`Foot::on_carrier`, the
point-in-solid rays, the pair walk); (4) the conversion row.
(BOXFINISH orchestrator)

## Decided (Ev, 2026-12-05, PR 7700)

- **A parted leaf is a kernel defect and panics**: "sure, as long as
  there are open rows at P1 to retire the typed refusal". The row is
  `a-parted-leaf-panics-once-its-known-causes-are-closed` (P1), parked
  on its gates; until it closes the leaf is refused as a typed
  `Parted`.
- **A record holds a reader's answer, not its route**: "i don't yet
  see why this is sound, but if it is then go ahead". It is, on two
  conditions, now in E6's sentence: an attempt answers only from signs
  definite over the leaf (so it is by itself a proof of the answer at
  every member), and the recorded answer is all the reader hands its
  caller (so what the build does next depends on nothing an attempt
  read). The argument: a certificate says every member of the leaf
  builds as the nominal did, and its proof is an induction along the
  build over the values the build's next step depends on. Which
  attempt answered is not such a value; the answer is, and it is
  recorded and compared. Two attempts that both answer cannot
  disagree, since each proves the same fact about the same members;
  if they did, the leaf's answer would differ from the witness's and
  the leaf would be refused as a named flip. What an attempt may leave
  behind (a cache entry, a registered identity) is a true fact, which
  can change whether a later question is decided and never its answer.

**This row is now the first unit: the gate.** `FlipEvidence` holds at
least one named decision by type (`is_empty`,
`Unproven::FlipUnfounded` and the unnamed flip go);
`classify_replay`'s failure arm reads the failed node's log; `Parted`
with its node and step, refused at once; the lane-parity test over
driven witnesses with every kind of node a document can hold among
them; a planted parting at zero width that pins the refusal and what
the drive spends on it. Letter M; single FULL review (the gate of
every certificate: believing it takes more than reading it, and the
change is narrow). The reader door is the second unit
(`an-undecided-unlogged-check-sets-a-ray-aside-and-leaves-nothing-on-the-leafs-log`),
the remaining readers the third, the conversion the fourth.
(BOXFINISH orchestrator)

## A correction to "no decided leaf parts" (M20-pruning, 2026-12-05)

"No decided leaf parts with no decision turned in any population
measured" (above, rounds 8 to 13) was true of the populations then
measured and is not true in general: with the side reader's casts off
the record, a tilted cut with a pocket parts in 69 decided leaves
through the Boolean's pair walk, its point-in-solid cast and
`point_in_loop`'s arms, and in 62 of them the `f64` members' own
records differ from the witness's with no decision turned
(`the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door`,
"Measured"). Each cause is a route on the record of the kind the
decision names and that row carries, so the decision stands as made:
a typed `Parted` while those readers are outside the door, the panic
only once they are in and the gates run. It was reported to Ev in the
session, since PR 7700 was merged on the earlier sentence.
(BOXFINISH orchestrator)

## Closed

`boxfinish/parted-gate` (2026-12-06). A turn is `FlipCrossing` and
names its decision: `FlipEvidence` holds a first `Turn` by type, read
along the whole record (every decision and every candidate handed on)
and then along the choices; a node that fails after answering a
decision otherwise is read along the record it carries
(`NodeError::verdicts`, `NodeError::marks`) and settles the leaf as a
flip. Any other difference is `RefusalReason::Parted { node, step }`,
refused at once. `FlipEvidence::is_empty`, the unnamed flip and
`Unproven::FlipUnfounded` are gone. The third state (a check answered
otherwise) is a named flip, `role: Check`. The lane-parity rule is held
by `the_lanes_record_alike_at_the_nominal_interval` (the corpus, one
test per document, 11 of 38 listed with their rows) and the tour's
`lanes_at_the_nominal`. A parting at zero width is pinned at the leaf
protocol (`drive::tests`); no drive replays a zero-width box, and
`boss_union`, which parts there, bisects at every positive width it
was driven at. A parting through the public door is driven by
`a_tilted_cut_with_a_pocket_parts_and_is_never_a_flip` (the review's
row): 32 of 64 leaves `Parted`, each one replay, `containment false`,
where the merge base said `flip_crossing unnamed` and
`containment true`. The two-tree differential: every leaf certified on main
is certified on the head; two budget-bound drives certify more, on
ground main refused for its budget. (BOXFINISH parted-gate lane)
