---
id: k-lint-eps-coupled-criterion-unwritten
kind: issue
title: What makes a predicate eps-coupled is nowhere written, and a kernel-side vocabulary in k_stats is where it would go
status: closed
opened: 2026-09-07
refs: [2115]
priority: P3
design: true
cost: M
closed: 2026-12-26
---


## What

**`k-lint-predicate-roster-unpinned` asks for a pin, and a pin can only
close half of what that item found.** `tools/k-lint/src/lib.rs:283`
holds `EPS_COUPLED_PREDICATES = ["props_quad_converged"]`, a roster of
the kernel's vocabulary held in a workspace-excluded consumer, and the
item names two silent directions:

- a predicate the kernel **renames** leaves the roster naming nothing;
- a predicate the kernel **adds** to that class is absent from the
  roster and is judged by the wrong rule.

An `include_str!` pin over `crates/geom-brep/src/props/quad/` — the
`D204` shape, whose machinery already exists at
`tools/tess-meter/tests/derivations.rs:239` — closes the first
direction completely: the name is either still minted at the cited site
or the pin reds. **It cannot close the second at all.** Catching an
ADDED ε-coupled predicate needs a statement of what makes a predicate
ε-coupled that a test can evaluate over the kernel's minted names, and
no such statement exists in the tree. `tools/k-lint/src/lib.rs:30` and
`:126` describe the class as one "whose margin is a headroom against
ε", which is a description of the roster's one member rather than a
criterion anything can apply.

## Finding

**The item's own framing hides this, which is why it gets a file.**
`k-lint-predicate-roster-unpinned` says "nothing pins the two together
in either direction" and then reaches for `D204`'s remedy, which was
adequate there because `CHART_TAGS`' producing half is a closed match
on `Chart::tag` — the roster and the vocabulary are the same finite
set, so pinning one pins both directions. `EPS_COUPLED_PREDICATES` is
not that shape: it is a SUBSET selected from an open and growing
vocabulary by a property, and a subset selected by an unwritten
property cannot be checked for completeness.

So the pinning lane should be dispatched knowing it will close one
direction and disclose the other, rather than discovering at review
that its "pinned in one direction" claim is narrower than the item it
cites. Whether writing the criterion is worth a unit is a separate
question and probably reaches `crates/geom-brep/src/props/*` (PROPS'
territory), which is why this is an issue and not a rider.

**Confidence:** sure that no criterion is stated in `tools/k-lint` or
in the `props/quad/` mint sites; unsure whether one exists somewhere
in `docs/` under a name the sweep below could not match.

**Sweep and its blind spot.** Grepped `EPS_COUPLED_PREDICATES` across
the tree and read every hit, and read `tools/k-lint/src/lib.rs`'s
module docs for a definition of the class. The pattern was the
CONSTANT's name and the phrase "ε-coupled"; it cannot match a criterion
written down without either — a rule stated in `docs/K-REPORT.md` about
which margins are headroom, say, in prose that never uses the roster's
spelling.

## Was

Raised by the METER orchestrator's difficulty pass over this program's
slate (2026-09-07), reading `k-lint-predicate-roster-unpinned` against
`tools/k-lint`'s manifest and the `D204` precedent it cites.

## Corrected by the pinning lane (2026-09-07)

The row above dispatched `k-lint-predicate-roster-unpinned` and its two
substantive claims were checked at the code. **One holds, one does not,
and a third direction neither file names is the one that was actually
silent.**

**Holds.** No criterion for ε-coupledness exists that a test can
evaluate over the kernel's minted names, and the "Confidence" line's
open half is now closed: the sweep it could not run was run.
`docs/K-REPORT.md`'s Finding M5-1 (`:935`) is the closest thing in the
tree — *"the first predicate in the project whose margin is ε-coupled
rather than model-scale"* — and it is a description of one family, not a
rule anything can apply to a name. Nothing else in `docs/` states one.
So this item stays open exactly as filed.

**Does not hold, and it is a DIFFERENT file's sentence.**
`k-lint-predicate-roster-unpinned:37` says *"Both directions are
silent"*. Neither is. `tools/k-lint/src/lib.rs:160` states the
allow-list's posture — a NEW ε-coupled predicate is not on the roster,
so it stays under rules (2) and (3) and **flags** —
`tests/review_probes.rs:77` measures it (silent at 1e-6, loud at both
tight rows, which CI always runs), and `docs/K-REPORT.md:645`'s "this
roster is a RECORD, and stays hand-maintained" ruling decides it: *"an
ε-coupled predicate missing from it keeps flagging under the metre
rules until someone rules. A roster omission therefore cannot silently
weaken the gate."* A rename is a roster omission too, so it is loud by
the same mechanism. What both directions cost is not a missed finding
but a **misdirected** one: the gate fires on the family's own margins
with the CLI's recourse pointing at a baseline re-derivation, and the
cause is a name.

**This item's own claim is narrower than that, and survives.** The row
above says a pin cannot close the ADDED direction *at all*, meaning
mechanically, from the k-lint side, over an open vocabulary — and it
concedes two paragraphs earlier that the direction is not a hole in the
gate. That still holds in general; the pin closes a slice of it, below.

**The orchestrator's dispatch brief overstated in the other direction**
and that correction belongs here too. It said *"both the item and the
orchestrator said an unrostered predicate is SILENT"*. This item did
not: `:19-21` says such a predicate is **"judged by the wrong rule"**,
which is the misdirected-diagnosis framing, not silence.
`k-lint-predicate-roster-unpinned` is the file that said silent.

**The direction that WAS silent, and is now pinned.** A predicate that
stays on the roster and stops being ε-coupled — re-meter the quadrature
stopping test against a fixed length instead of `QUAD_TARGET_LEN_FACTOR·ε`
and the name is still minted, the roster still matches, rule (4) still
exempts the family from rules (2) and (3), and a model-scale margin is
judged by a rule that will essentially never fire on it. Nothing flags.
`the_rostered_familys_margin_is_still_eps_scaled_at_its_mint` closes
that, textually and per mint: each rostered mint's margin uses the
WHOLE identifier `target_len`; that identifier is bound exactly once in
the mint's own enclosing `fn`, to `QUAD_TARGET_LEN_FACTOR * eps`; and a
mint whose `target_len` arrives as a PARAMETER is refused rather than
answered, because whose value it is then is the caller's property.

**A slice of the ADDED direction is closed too, and only a slice.**
`every_target_len_mint_is_rostered_or_excused` reds on any mint in
`tools/k-lint/tests/predicate_roster.rs`'s `MINT_SOURCES` whose margin
derives from the ε-scaled `target_len` and is neither on the roster nor
excused by name. That found one:
`k-lint-last-round-is-eps-coupled-but-unrostered`. It is a slice
because `target_len` is this family's SPELLING of ε-coupling, not the
criterion — a family metered against an ε-derived target under any
other name, or minted in a file that table does not list, is still
invisible.

**What that leaves for this item.** The general criterion, and only the
general criterion: the pin above is hand-written against one family's
spelling and does not extend to an entry the kernel has not minted yet.
A unit writing the criterion would need, from PROPS, a statement at the
mint of which `props_*` margins are metered against an ε-derived target
— the thing `QUAD_TARGET_LEN_FACTOR` makes true of this family and
nothing states in general.
`k-lint-roster-wants-a-kernel-side-vocabulary` (merged below) names the shape that
would carry it: a `const` slice exported from `geom_core::k_stats`,
declared beside which of its names are ε-metered, is one PROPS edit
that closes both this item and the parser.

## Moved to INSTR (2026-09-08)

Moved from `work/meter/` to `work/instr/` by `git mv` when METER's exit
walk opened the successor (`docs/METER-EXIT-WALK.md` §4, ratified by Ev on
2026-09-08 at PR #2212). Id, header and body unchanged; the directory is
the claim. This row is one of the twenty on INSTR's opening slate.

## Refs at METER's sweep (2026-09-09)

METER closed and its item files left the tracker (`docs/DOC-LEDGER.md`, sweep 10); `k-lint-predicate-roster-unpinned` is now cited by its closing PR 2115.

## Parked on the kernel-side vocabulary (2026-09-16)

`k-lint-roster-wants-a-kernel-side-vocabulary` moved to `work/props/`
on this date, because both shapes it proposes are edits under
`crates/` and neither is INSTR's to make. This row was parked on it until
the two were merged (below).

**The park is not a re-statement of the fence — it is what this row
always said.** A subset selected from an open vocabulary by an unwritten
property cannot be checked for completeness, and the natural place to
declare *which* names are metered against an ε-derived target is the
same kernel-side declaration of the vocabulary that the moved row asks
for. One PROPS unit lands both; this row then closes on the instrument's
side, where `tools/k-lint/tests/predicate_roster.rs` trades its parser
for an import and the ADDED direction becomes checkable for the first
time.

Until then the parser stays, for the reason the moved row gives: a
textual pin that reds loudly on every spelling change is a worse
instrument than an import and a better one than nothing.

## Merged from k-lint-roster-wants-a-kernel-side-vocabulary

The shape that writes the criterion. `tools/k-lint/tests/predicate_roster.rs`
polices the roster by parsing kernel source: `include_str!` over
`crates/geom-brep/src/props/quad/`, two blanked views, a bracket walk to each
mint, about 200 lines. Two cheaper shapes are edits under `crates/`:

- a `const` slice exported from `geom_core::k_stats`, the vocabulary as data,
  declared beside which of its names are metered against an ε-derived target.
  `k-lint` already dev-depends on that crate. The roster becomes a subset check, the
  ADDED direction becomes checkable, and the parser goes. This is the better one.
- a `#[test]` inside `geom-brep` over the crate's own minted names, which the
  roster then reads. It does not give the criterion.

A slice and `decide`'s `&'static str` signature do not conflict: `k-lint`'s own lists
are matched by string compare already. The two lists that `k-lint` keeps by hand
(`EPS_COUPLED_PREDICATES`, `EPS_COUPLED_UNRULED`) partition this one
kernel property, and the slice would make the partition's domain checkable.

## Re-read (2026-12-24)

`EPS_COUPLED_PREDICATES` and `EPS_COUPLED_UNRULED` are empty today:
`props_quad_converged` is no longer minted, and `ERA_EPS_COUPLED_PREDICATES` keeps it
for the committed eras. The live candidate for the class is `bool_pair_gap`
(`bool-pair-gap-is-eps-coupled-and-flags-74-rows-per-eps-under-k-lint`, P2),
which names this row. The park is gone: what it waited for is in this row now.

## The live lists are gone (2026-12-26)

`EPS_COUPLED_PREDICATES`, `EPS_COUPLED_UNRULED`, the CLI's gate on an
unruled name and the parser of mint sites are deleted: both lists were
empty, so no judgement moves. `ERA_EPS_COUPLED_PREDICATES` stays for the
committed eras. Rule (4) judges no live row, as before. The sections above
that name `predicate_roster.rs` describe the tree before this.

## Survey: what kind of margin each decision has (2026-12-26)

PR 9460's K-stream point 4, which Ev approved, has the probe write a
column saying what kind of margin decided (metres, a lever-arm angle,
sign-only, ε-coupled), declared with the decision, and k-lint gate on it.
This survey asks what each kind means and what each decision would say.

**How it was read, and what it cannot see.** A script over the production
`src` of every crate, `geom-core`'s `decisions!` enums included: 255
enums, 1,920 variants. It reads the first call argument that is a variant
of one of them.

- 1,285 variants are seen at such a call. For 778 the margin's
  constructor is written in the call; the other 507 go through a helper.
- About 635 are never a first argument, so they are not classified.
- Subtracted pads were found by following names inside one function, then
  read by hand. A pad subtracted in a helper is missed.

So every count below is a lower bound.

**A test for each kind that someone adding a decision can apply:**

| kind | test | variants seen |
|---|---|--:|
| sign-only | the band has no ε in it (`Band::least`, `Band::enclosure_sign`) | about 50 |
| lever-arm angle | the margin is a pure number times an arm (`Margin::levered`, `sagitta`) | about 110 |
| ε-coupled | with every geometric term at zero, what is left is a multiple of ε | 12 read by hand |
| metres | none of these; about 46 of them cross from a parameter by a rate | the rest |

**What k-lint does with each today:**

- Sign-only rows are exempt from the ratio rules, by `AMBIENT_BAND_MIN`
  (1e-13) on the band. `MarginSample::reads_sign_only` in `k_stats.rs`
  answers the same question exactly, from the band, per sample.
- An angle is judged as metres. No rule tells the two apart.
- An ε-coupled margin is judged as metres too, since no live name is on a
  list.

**The ε-coupled ones read by hand:**

- `SeparatingRead::Gap` (recorded as `bool_pair_gap` when it was measured)
- `SplitClassifyRead::{GateBoxSide, SideFaceReach}`
- `EdgePairPose::{Parallel, TouchZero}`
- `PairWindowRead::Width`
- `SplineChartRead::Hull`
- `BoundaryRead::ApartReach`
- `SplineKnownRead::StretchInside`
- `SolidPointRead::PastEveryReach`
- `LoopTurnRead::Clearance` and `CurvedSideRead::Clearance`, which are
  also read for sign only

**What does not fit a kind per decision:**

- `SplitClassifyRead::SideFaceReach` is decided with the pad subtracted
  (`reach_clears_on`) and with it added back (`reach_not_across`), both in
  `crates/topo/src/splitting/classify.rs`. `PairWindowRead::Width` in
  `curve_pair/pose/window.rs` is likewise asked with and without ε.
- `EdgePairPose::Clear` in `curve_pair/whole.rs` is decided once for sign
  only and once in metres.
- Five variants are decided both in a length and over a lever:
  `WedgeRead::Arm`, `SectionLimbRead::TubeTransversalityStraddleEnd`,
  `RimRead::Fit`, `TraceRead::Reaches`, `SectorUnaskedRead::DividerSection`.
  `SplineTrimRead::Clear` uses a length and a rate.
- Most of the ε-coupled margins are a geometric term less a pad. The same
  decision is metre-sized when the parts are far apart and exactly the pad
  when they touch. `bool_pair_gap` is 24·ε at contact and next 1.9e-4 m
  (`bool-pair-gap-is-eps-coupled-and-flags-74-rows-per-eps-under-k-lint`).

**What declaring a decision ε-coupled does to its flags, under rule (4)
as it stands (a floor of 150·ε in place of rules 2 and 3):**

- Contact rows still flag, under rule (4): 24·ε is below 150·ε. That was
  541 rows of `bool_pair_gap` at 1e-6 and at 1e-9 (2026-11-10).
- A near miss stops flagging at the tight rows. At ε = 1e-9 a margin of
  1e-5 m flags today, below 4e-5 m, and would not, above 1.5e-7 m.

**What stating a kind costs.** With the kind on the enum and a variant
overriding it, one word on each of 255 enums and the test enums, and
about 60 overrides. An open PR that adds an enum stops compiling until it
says one. Nothing would check that the word is true of the margin.

**Where ε enters a margin.** `Band::escalate_width` and `zero_width`
return a `BandWidth`, and `BandWidth::at` turns one into a bare scalar. In
production `src` there are 46 calls of the first; `zero_width()` and the
raw `band.zero()` are 158 together, and `band.escalate()` 105. Many of
these are not margins.

## Closed (2026-12-26)

No criterion is written, because k-lint needs none. Ev approved
`[verdicts.apart]` on PR 11431: a margin that is mostly ε comes from an
allowance that repeats the band, and that goes at the tests themselves
(`a-separation-test-allows-only-for-its-own-error`). No decision declares a
kind of margin, which replaces point 4 of the K stream on PR 9460.
