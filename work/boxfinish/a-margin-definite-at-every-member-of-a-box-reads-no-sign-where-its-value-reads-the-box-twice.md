---
id: a-margin-definite-at-every-member-of-a-box-reads-no-sign-where-its-value-reads-the-box-twice
kind: issue
title: Over a box a read encloses the value's expression: the read door, signs first, with its cost measured as part of what it shows
status: closed
opened: 2026-11-28
priority: P1
cost: H
refs: [real-margin-dependency-widening, a-margin-whose-form-is-a-nonzero-constant-escalates-over-a-box]
pr: 8459
branch: boxfinish/read-door
closed: 2026-12-20
---


Found by M15 (the probe lane, 2026-11-28; `probe/M15-REPORT.md` on
`boxfinish/probe-side-reading` at `e77112350a`), tracing
`the-embedding-census-is-undecided-on-a-tilted-moving-cap`.

**The fact.** On a brick whose moving cap is tilted, over a box of
± 0.05 in the cap's height, at `Sym<Interval>`:

- `pm_census_ef_residual` (`census::pair_edge_face`) reads a cap
  vertex against the cap's plane: `normal · (p − origin)`, where `p`'s
  height is `top` and the origin's is `top + 0.2`. The value channel
  reads the height twice and encloses ± 0.094 (the normal's `z` times
  the box's width). The margin's expression holds the height as one
  symbol, which cancels: its plain form is a constant with no
  parameter in it, 6.58e-19, the rounding of a normal given as three
  `f64` numbers. At five members of the box the `f64` margin is
  ± 5e-17 and the census has no finding. At a box of no width the
  margin reads zero in the band.
- The tier is asked and answers nothing: it proves the zero form and
  this form is not zero. No budget stop, no missing identity.
- `bool_contact_vertex` (`contain::one_vertex_at`) is undecided only
  downstream of that: the undecided residual takes the pierce branch
  and builds a pierce point from it.
- The three kinds that appear on wider boxes are the same:
  `curve_carrier_gap` encloses `[0, 2.66]` where its form is
  `0.912·|top|`, definite over the box; `pm_census_ee_parallel`
  encloses `[0, 0.95]` where its form is the constant 0.41;
  `pm_census_ef_pierce_lever` encloses `[0, 1.04]` where its form's
  only zero is outside the box.
- On the square brick the same pair reads the same ± 0.1 on the value
  channel; its form is zero and the tier proves it. The whole
  difference between the two bodies is `0.94072087 · 0.2` against
  `0.18814417`: equal to 6.6e-19 and not exactly.

**What it is evidence of.** E12 (`docs/ERROR-DESIGN.md`) gives the
expression one use at a decision: proving a margin zero as an
identity. "Everything else decides numerically as today", on a value
channel that cannot see two occurrences of one parameter as one
number, which is the defect E12 was opened on. So a margin whose
expression is definite, or constant and inside the zero band, over
the whole box is undecided wherever its stored operands each carry
the parameter. This program has so far met that one reading at a time
(the side reader's ray, the wall's roots, the one-plane reading) and
re-spelled each so that the parameter enters once.

Rows of the same shape, each found at its own site:
`a-point-built-on-a-frame-of-normalized-directions-does-not-fold-onto-its-wall`,
`the-census-reads-an-edges-direction-off-its-two-ends`,
`a-holes-finish-climbs-the-ladder-on-eight-pose-disc-decisions-that-end-indeterminate`
(closing in PR 7724), and the margins PR 7712's refuter leaves
undecided after refuting them.

A design question; designers weigh it before a lane builds anything.
(BOXFINISH orchestrator)

## Weighed (2026-11-28): nothing goes to Ev unless a document's leaf moves

Two designers, seven rounds, five counts (M16, M16b with its addendum,
M17; the briefs, replies and summaries are on `boxfinish/briefs` under
`probe/briefs/fork-definite-margin/`; the reports on
`boxfinish/probe-side-reading`). They end agreed.

**The framing above was wrong for the drive this program exists for.**
"The expression knows the parameter cancels" is true of the hand-built
fixtures and of simple bodies. On the tour's first drive the margins
are loose in the form too, no reading changes a leaf (211 certified,
301 refused, 511 splits under every reading tried), and all 301
refused leaves stop on `assert_bound`, a document assertion's measured
value against its bound, whose range really crosses inside the leaf:
they are correct refusals. Half of that drive's undecided asks
(35,044) are invalid margins, a domain violation over the box, that
reach no reading at all.

**What the designers agree.**
- **The form reading** (a decision reads the intersection of its
  margin's value enclosure and the enclosure of its normal form over
  the box's brackets, each atom enclosed from its own arguments) is
  sound as measured and cheap (19 to 46 µs an ask), and changes
  findings on the tilted fixtures, the extrude door's slab at wide
  boxes and a Boolean-built tilted body at ± 0.05. Those were builds
  and census findings from calling the verbs directly, not certified
  leaves of a drive.
- **A centred (mean-value) reading is dropped**: plain, it is loose by
  the same dependency; tightened, it decides less than the form off
  the tour and is no proof through a straddling `select`. The dual
  rulings are not reopened.
- **Nothing is put to Ev now.** E12's "Everything else decides
  numerically as today" stands. A certified leaf is what E6 prices, so
  the evidence that counts is a leaf: a document made through the
  kernel's verbs and doors, driven over a box, with a leaf refused or
  stopped at the budget today and certified with the form reading on,
  and that leaf replayed at `f64` at its corners and interior members
  with the witness's decision log. M19 takes that differential. If a
  leaf moves, the form reading goes to Ev with the text kept below. If
  none does, this row closes as "E12 stands" and its measurements move
  to `work/tier/real-margin-dependency-widening`.
- **Site work is released**; it was held only to wait for a general
  reading. The invalid margins are owed work at the value that feeds
  them (DESIGN `[simple.conditioned]`: a quantity that can vanish is a
  pose decided before anything takes its root), and the hull at the
  centre of `period_near_mark` and `curve_pair_span_end_side` at what
  mints it. Their row is filed from M18's trace.

**One point left open between them, live only if M19 shows it:** a
result with no verdict moved but fewer splits or less leaf time. One
designer would put that to Ev as a cost case; the other would record
it and not move ratified text for it.

**Kept for a reopened question.**
- E12, in place of "Everything else decides numerically as today":
  "Every other margin decides on the intersection of its value's
  enclosure and its normal form's enclosure over the box's brackets,
  each atom enclosed from its own arguments; where the form cannot be
  enclosed, on the value's." The enclosure enters trig, `select` and
  hull atoms; frozen ring nodes stay closed. Entering a hull needs the
  hull minted as an atom that carries its children (today nothing
  leads from the indeterminate back to them): check content keys and
  determinism first.
- E6: "Every decision of a certified leaf holds of its margin's real
  value at every member, and the leaf takes the decisions the witness
  took."
- The one choice Ev would be given with it: a certified leaf speaks
  for the real geometry at every member plus the `f64` build at the
  witness (both designers' recommendation, and what E6, E12 and
  `[simple.conditioned]` already say), or also for the `f64` build at
  each member (a hold-back rule; counted, it holds back 24 asks, all
  least-band comparisons on fixtures, but it rests on one sampled
  member and can refuse a box whose sub-box certifies).
- Sampling a box's diagonal hid a real crossing once (M16b's "members
  agree" on `assert_bound`): member samples take the corners.
(BOXFINISH orchestrator)

## The differential (M18, M19, M19a; 2026-11-29) and what the designers end on

The threshold above is met. Over verb-built documents run through the
driver, with the box arm off (`probe/M19-REPORT.md` on
`boxfinish/probe-side-reading`; measured):

- **190 leaves certify with the form reading on that do not today**:
  47 on a tilted cut made through verbs only, 142 across
  `editor-core`'s 312 drives, one on the tour (the cut plate's whole
  box, refused at the budget today). Each rebuilt at `f64` at its
  corners and interior members: 6,612 builds, no certifying vector
  differing from the witness's. No empty intersection in any run.
- **No certified leaf of the corpus becomes anything else.** Same-box
  changes: bisect to certified 53; bisect to a NAMED flip 39 (planted,
  real flips reached at larger boxes; one bit-exact golden,
  `the_margin_thin_accounting_is_goldened_bit_exact`, is re-cut for
  it).
- **The tour's first drive does not move, and should not** (M18): all
  511 splits and all 301 refusals are the document assertion's own
  boundary.
- **The least band:** on no driven document does the reading decide an
  ask at the least band; the 24 asks the hold-back question turned on
  exist only on the hand-built fixtures.
- **Leaf time** is flat (tour 657 to 673 s, corpus 783 to 782 s).
- **One regression, which is not the reading's** (M19a): on the tilted
  cut a box that certifies whole today is refused with the reading on.
  With an earlier ask decided the leaf completes, an unlogged check in
  the side reader comes back undecided and drops the leaf's first ray,
  and the leaf's record parts from the witness's with nothing turned.
  It is latent on main behind one undecided margin and has its own
  row: `an-undecided-unlogged-check-sets-a-ray-aside-and-leaves-nothing-on-the-leafs-log`.
  The side reader's fixed ray removes it on this document.

**Both designers:** the form reading is E12's rule for every margin
that is not an identity, with the sentences this row keeps; a
certified leaf speaks for the real geometry at every member and the
witness's `f64` build, and nothing is built for the other meaning
unless Ev chooses it (its mechanism is then a rule on the band: the
form gives no sign at an exact comparison); no sampled hold-back.

**What the unit does not ship without:**
- the side reader's fixed ray landed, or the unlogged-check row
  repaired, and a row that the tilted cut certifies whole at ± 0.05
  and ± 0.1 with the reading on;
- certified and refused mass, reading off against on, per population.
  Measured (M21, `probe/M21-REPORT.md` at `87d12fef5b`): the corpus's
  certified mass is unchanged (235.71 of its root boxes both ways; the
  same set in 604 leaves where it took 694) and the refused mass
  around each real flip is the same union; the tour gains one drive's
  whole box (2.95 to 3.95 of 4); the tilted cut falls 2.83 to 0.71 of
  4, all of it the parted leaves, none with a turned decision. The
  gate that remains is the tilted cut's;
- the corpus differential holding "certified to anything else: none"
  on the same box, as a gate;
- the planted-flip golden re-cut with its reason, not repaired;
- the hull minted as an atom that carries its children, checked for
  content keys and determinism (D9);
- a test-only instrument that compares the form's answer with a
  one-member rounded reading, with a row asserting it asked.
(BOXFINISH orchestrator)

## Re-weighed with the fixed place, as one question (2026-12-05)

Ev answered decision 1 "yes, assuming that there's not a better way to
do the information flow there", and asked on PR 7835 whether the fixed
place was a one-case fix for a general issue. Three fresh designers
weighed both as one question
(`work/boxfinish/an-interval-over-a-box-covers-far-more-than-the-configurations-a-document-reaches.md`)
and agreed after one round: the dependence stays in the expression and
is read at every place a value is consulted (a margin's sign, a
value's validity, a selection's arm), on any certified enclosure of
the expression, the ratified sentence naming no method. No scalar that
carries its dependence is built; no site is re-spelled for the box's
sake. The normal form is the first method behind that door; a
first-order enclosure computed from the same expression is measured
(M22) as a second.

## Measured 2026-12-05 (M22a.2, M22b, M22c arm 4): the gate on building is passed; notes for the build

The record is `work/boxfinish/log.md` of this date; `[ev]` PR 7852's
body carries the summary. For the unit, once Ev answers:

- **The method is the first-order enclosure** computed from the
  expressions the box scalar carries, answering undecided AND invalid
  asks (the prototype's arm A3; switches on
  `boxfinish/probe-switch-off`, inert without the M17 sink). The normal
  form stays a method behind the same door, not a fallback on every
  ask: as a fallback it costs 43 s a leaf on the tour.
- **The value travels with the node.** The prototype keeps its values
  in a side table and
  `two_drives_are_the_same_on_one_thread_or_many_and_with_the_table_or_without`
  goes red under it; that is the prototype's defect and the unit's
  requirement.
- **Rows that move under it** (32 fail under A3 on the prototype; the
  standing 30 less three that pass, plus five): pass
  `the_two_parameter_drive_certifies_after_bisection_and_accounts_for_all_of_it`,
  `a_band_parameter_certifies_normally_and_prices_nothing`,
  `the_certification_width_is_no_longer_bounded_by_epsilon`; re-baseline
  or re-cut `the_margin_thin_accounting_is_goldened_bit_exact`,
  `m10_10_the_plate_needs_no_door`,
  `m10_9_the_rim_registrant_discharges_the_plates_endpoint_identity`,
  `the_directed_search_proves_ground_on_the_plate_the_level_drive_cannot`.
- **Where it declines and the form decides:** 60 invalid
  `side_at_infinity_denom` asks on the plate (the value channel's
  operands are infinite, `sqrt` of `[0, ∞]`); 77 undecided asks over the
  tour, the corpus and the cut. Where an `atan2` operand box truly holds
  its cut (20 windings on the plate, 5 on the cut's reader) nothing
  decides, rightly.
- **What it does not touch:** an assertion's bound crossing (every
  split on the tour's first drive), a value found by iteration, the
  turned decisions of real flips, least-band ties.
- **Soundness evidence to keep as rows:** the tilted cut's certified set
  ends 1e-6 to 3e-6 short of the real change at offset 0.399575; the
  member rebuild at each certified leaf's ends is the regression.

## Decided (Ev, 2026-12-06, PR 7852): the read door

Ev took both decisions: over a parameter box a value is its
expression and every read encloses it ("standardizing on this sounds
good"), and `Interval` keeps three roles and loses the box ("it seems
like it *can* work, and can work in a unified, comprehensive way,
while intervals could not"). ERROR-DESIGN E1, E6 and E12 and DESIGN
`[scalars]` carry the text.

**This row is the first unit: the read door**, for signs.
- One door at the pair's decision: a sign over a box is read on the
  intersection of the value's enclosure and a certified enclosure of
  the value's expression over the box's brackets. The first method
  behind it is the first-order enclosure; the normal form is a method
  behind the same door. The notes under "Measured 2026-12-05" are the
  build's.
- **Order.** The value's own interval settles 56.5 % of the tour's
  first drive's 4.37 million reads and an exact symbolic zero 41.9 %
  (M26 part 1); asking the expression before those cost 1.9 million
  asks of about 60 µs for nothing. The door asks the expression only
  where the cheap paths leave a read unsettled.
- **Its cost is part of what it shows** (Ev, 2026-12-06: "i worry that
  for some of these the compute time might be prohibitive, and it'd be
  good to learn that and think about how to mitigate it early"): leaf
  time and total time on the tour's drives and the tilted cut against
  main, in the PR body, with M28's growth law (cost per read against
  expression size, document size and parameter count). If M28 shows
  growth that a larger document cannot pay, the mitigation is weighed
  by the designers before the units below are cut.
- With it: the gate that holds the line
  (`nothing-stops-a-new-reader-from-consulting-a-box-values-bracket-outside-the-read-door`)
  and the re-wording of text its change makes false
  (`code-docs-and-design-pages-off-pr-7852s-diff-still-say-a-box-is-read-at-its-interval`).
- Tier at dispatch: dual (H: every certified leaf reads through it).

**What waits on it** (each parked on this row):
`a-validity-check-an-arm-choice-and-an-off-log-check-stop-at-the-values-non-answer`,
`a-reported-measures-range-over-a-box-is-its-values-bracket`,
`sites-re-spelled-for-a-boxs-sake-are-not-re-judged-once-a-read-encloses-the-expression`
and the rows it lists,
`compensators-built-for-wide-reads-are-not-re-measured-once-a-read-encloses-the-expression`,
and the rows parked here before.
**Beside it, not waiting:**
`a-document-can-still-be-built-over-a-parameter-box-at-plain-interval`
(the expression-off lane goes, after its differential).

**Dispatched 2026-12-06 00:58 UTC**: an Opus 5.5 implementer on
`boxfinish/read-door` (brief `probe/briefs/read-door.md` on
`boxfinish/briefs`). Letter H. Tier: dual review (every certified leaf
reads through this door, and a wrong enclosure certifies a wrong
leaf).

## Built (PR 8459, `boxfinish/read-door`, 2026-12-06)

The read door (`crates/geom-core/src/sym/read.rs`) behind
`Sym::decide_sign`, asked only where the value's own answer is `Err`
(undecided or invalid) and the identity test proves nothing, open only
for a node whose expression reaches a parameter of real width
(`SymRules::read` on): the first-order enclosure, then the plain form's
enclosure on a climbed ask; an opaque value (an iterate or proposal)
and a free variable decline, a hull reads its operands' enclosures. The
gate (`scripts/gates/read-door.sh`) and the clippy census of
`Sym::value` ride with it. The PR body carries the cost tables, the
rows, the differential and what moved.

**What the merge waits on (this row's gate):** the tilted cut at
± 0.05 certifies whole on main in 8 leaves and parts at its root on the
head (an empty turn), the latent parting
`an-undecided-unlogged-check-sets-a-ray-aside-and-leaves-nothing-on-the-leafs-log`
holds; ± 0.025 certifies whole in one leaf.
