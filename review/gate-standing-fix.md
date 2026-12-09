# Re-review: gate-standing fix pass (PR 8269)

Head reviewed: `b823bb5eef` (`embedcorner/gate-standing`). That is
`c9ce45221e` plus the further commit that files the concision row.

Read in full: the fix brief `briefs/fix-gate-standing.md`
(`4d5107ffa2`), my R1 (`5fd6dc38ec`), R2 (`54df674176`), the PR body's
"Review response", and `docs/prompts/reviewer-style-lane.md`.

## Verdict: NOT MERGEABLE — one blocker, everything else MINOR or NOTE

The MAJOR is fixed. I measured it at the gate and checked it over every
sample. The agreement row is two-way, and both named mutants red it.

**The blocker.** The editor-core concision row is red on the head, and
the red is this PR's.

- The lane's description of it is accurate. The words pre-date the PR;
  the PR's new samples expose them.
- But the row is green on main, so merging turns main red.
- `docs/prompts/implementer-discipline.md:36-41` says "a red your change
  caused is yours to fix before merging", and
  `memories/orchestration-model.md:188` says "a red in it that is the
  PR's is a red main". Filing a P2 row does not meet either.
- The fix is small: re-word the sentences at their homes, as the filed
  row says, or carve the new samples out of the concision row with that
  row cited.

## How I worked

- Worktree at the head, private target dir, dev profile.
- Probes (local, not committed):
  - every sample's at-rest ending class beside its standing *and* that
    standing's own `recourse()` kind;
  - `NotFinished::refusal` over real samples, in both orders;
  - the PR's `gate_probe`, applied at `BooleanError::result_refused` and
    the `ops.rs` `Fed` site (main moved the sites). That covers
    `ops.rs`, `material.rs` and `nary.rs`, all through
    `result_refused`, plus `ops.rs:7210`. I ran it over the 24 sweep
    files that name `ResultInvalid`, plus
    `a_lune_on_a_cap_reads_at_its_width`.
- Mutants, each at its real site in `validate.rs`:
  - MX;
  - the direction mutant;
  - two class swaps.
- Rows I ran:
  - topo standing, `tied_vertex` and `edge_join` rows: 61/61 pass;
  - the sweep files above: 2 fail, both pre-existing and named;
  - editor-core `refusal_concision_at_rest` on the head;
  - `square_search` at the CI's seed, on the head and on main
    `06ad98a850`.
- Hosted run `48351870963` on the head: `test (kernel)` has 2 reds, and
  closure job `148474350567` has 1 red.

## Findings, ranked

### BLOCKER (process): the concision red is the PR's. DEMONSTRATED, sure

- **On the head**, `editor-core::all
  refusal_concision_at_rest::every_at_rest_finding_renders_to_the_standard`
  fails. It fails on exactly the samples the filed row
  `work/embedcorner/findings-at-rest-whose-words-break-the-concision-standard.md`
  names: `MergeUndecidedAtRest/{Band, GroupNotClosed, InputNotClosed,
  KeptBoundaryMixed, KeptBoundaryOffFace, Pcurve, PeriodClosure,
  PoisonedSurfaceDescription, ResultNotClosed,
  UnsupportedConfiguration}`, `OrientationUndecided/Pair` and
  `ShellRoleUndecided/{RayInBand, Props}`. Nothing else fails.
- **The words are not the PR's.**
  - `merge_faces.rs`, `side_reader.rs` and the `ShellRoleUndecided` /
    `OrientationUndecided` wrappers in `validate.rs` are untouched
    against `06ad98a850`.
  - `ShellClassifyError::recourse` now renders through `End`, but
    `End::Sized` / `End::Unsized` render by the same
    `decision.recourse(arm, at)` as before (`recourse.rs:325-326`).
- **The samples are the PR's.** Main's `test_support_samples.rs` holds
  2 of these shapes (`MergeUndecidedAtRest{Escalated, PairExtentUnread}`,
  both passing); the head holds 7 constructors spanning the 13 failing
  names.
- So the claim "pre-existing words exposed by the new samples" HOLDS.
- The consequence is a new red on main, which the discipline above says
  is fixed before merging.
- Main's row: see the last section.

### MINOR

**m1. The agreement row is blind to row 1 vs row 2.** DEMONSTRATED
(mutant survives), sure.

- `ending_agrees` asks only "typed or `Aborts`" for every way-through
  ending (`finish.rs`, `ending_agrees`: `NotYet | KernelLimit | Sized |
  Lever => standing.is_ok()`).
- **Mutant:** `WrapTipUndecided { .. } => Ok(Refusal::Limit)` and
  `ChartSingularityUndecided { .. } => Ok(Refusal::Limit)`. Both are
  in-band findings whose words end "…or, if this … is intended, tighten
  the tolerance below 5e-10 m". **All 29 standing rows pass.**
- A finding in band can therefore stand "no way through yet" (row 2),
  or a row-2 finding stand `Margin`, and nothing reds.
- The brief's tier note names exactly this cost: "offers the caller a
  recourse that cannot work".
- MX and the direction mutant do red it (3 and 2 disagree), so claim 3
  as posed holds. The row's own doc ("agrees with its ending") promises
  more than it checks.

**m2. Class disagreements the row cannot see, at the head.**
DEMONSTRATED (class probe over 686 samples), sure.

The ending class and the `recourse()` kind of the standing compared,
for typed findings:

- **18 poisoned-margin arms stand `Limit`** (recourse "no way through
  yet") while their words offer a move plus "an unreadable margin may
  indicate a kernel or file defect worth reporting":
  - `SliverDihedral/*/MarginDiag`;
  - `TiedVertexUnread/MarginDiag`;
  - `RingNestingUndecided/Escalated/*/MarginDiag` and
    `CensusUnsupported/Containment/Escalated/*/MarginDiag`.

  This is the post-pass `Ok(Refusal::Margin(c)) if c.margin.is_invalid()
  => Ok(Refusal::Limit)` (`validate.rs`, the end of
  `ValidationError::refusal`). It is the very case the brief named as a
  *control* whose at-rest standing "follows the finding's own ending
  instead" ("`Kept::of` keeping an invalid margin `Blocked`"). The fix
  took the ladder's control instead, and it is still a post-pass over
  every arm, not part of the arm's `End`.
- **`MergeUndecidedAtRest/KeptBoundaryOffFace` stands `Margin`**, so it
  offers "tighten the tolerance below …". Its words offer only a move
  ("…lies clearly on it or clearly off it…"). It is a hand arm
  (`Merge::Escalated { diag, .. } | Merge::KeptBoundaryOffFace { diag,
  .. } => Ok(Refusal::Margin(*diag))`) that reads no `End`.
- **Row-2 lanes whose words name a workaround lever**:
  `ApproxLaneUnsupported`, `SheetApexReached`, `CensusLaneUnsupported`,
  `SessionBoxUnshown`, `Pcurve/Certify/FittedLaneUnsupported`,
  `ChartSingularityUndecided/SplineSide`,
  `CensusUnsupported/ChartRegion/{ArmUnbounded, SeamBranch, *CapExceeded,
  EdgeScale}` and `*Undecided/ChordScale` stand `Limit` ("no way through
  yet") while their words say "Recourse: …". This is defensible for
  row 2; it is listed because nothing pins it either way. NOTE-weight.

**m3. Claim 2 holds only partly: about 61 arms pair a literal ending with
a literal or foreign standing, not one `End`.** BY-INSPECTION
(counted), sure.

- `classify_certify`, `classify_pcurve`, `classify_offset_fit`,
  `classify_contain` and `classify_mass_props` (`validate.rs:3646-4900`)
  return `(why, words, standing)` tuples.
  - 30 arms spell `DEFECT … Err(Aborts)`.
  - 18 spell `NOT_YET_ENDING … Ok(Refusal::Limit)`.
  - 13 in `classify_mass_props` spell `DEFECT` beside
    `source.refusal()`, `PropsError`'s *ladder* table. That is two
    independent sources for one arm: if `PropsError::refusal` re-classes
    `OffSurface`, the words stay `DEFECT`.
- One match is better than two matches kept in step. But the brief's ask
  ("standing and ending read **one** decision") is met only where `End`
  is used, and `End::Defect` / `End::NotYet` exist for exactly these
  arms.
- `classify_mass_props`'s `P::SeamRegionCoverUnresolved` pairs the words
  `TOLERANCE` ("set a smaller tolerance, so that K times it stays
  finite", the *band-forming* recourse) with `Ok(Refusal::InBand)`
  (recourse: move). Neither half fits an in-band half-sphere threshold.
- **No `_ =>` or `{ .. }` fall-through to `Aborts` remains** in
  `ValidationError::refusal` or in the classifiers it reads. That half
  of claim 2 HOLDS.

**m4. `Margin` beside `Unsettled` offers a lever that cannot clear the
`Unsettled` finding.** DEMONSTRATED (order probe), sure.

- `[JoinUndecidedAtRest (Margin 5e-9), ApproxCertification/BoundNotFinite
  (Unsettled)]`, in either order, gives `Margin` → "tighten the
  tolerance below 5e-10 m".
- The second finding's own words are "Recourse: loosen the tolerance, as
  a last resort".
- `NotFinished::refusal`'s rule 3 drops `Unsettled` whenever any finding
  is in band (`finish.rs:1324-1361`). Its doc's "decides every other
  margin too" is true of margins only.
- Everything else in claim 4 HOLDS:
  - distinct margins → the binding one, in both orders;
  - `Margin` + `InBand` → `InBand`, in both orders;
  - `InBand` + `Unsettled` → `InBand`;
  - definite anywhere → `Aborts`.

**m5. The disclosed `Ray` gap misstates one of its two arms.**
BY-INSPECTION, sure.

- The P3 row and the body say `ShellRoleUndecided{Ray}` "stands as
  `ShellClassifyError::end` (`Unsized::Defect` on its arm)". It does not.
  - `ShellClassifyError::arm()` is `None` for `Ray` (`props.rs:6868-6871`),
    so `end()` is `None`.
  - Its words are the solid door's reading at a build (`validate.rs`
    `ShellRoleUndecided` `Display`, the `Some((at, None))` arm).
  - Its standing is `S::Ray { source, .. } => source.refusal()`
    (`validate.rs`, `shell_role_standing`), i.e. `PointInSolidError`'s
    ladder table.
- So it has the same shape as `OrientationUndecided{Ray}`: a ladder
  standing beside at-build words. There are **two** findings whose
  standing is not read off their at-rest words, not "the one finding"
  the row says.
- "Because of `engine-leaves.sh`" is true. But the row's own fix
  ("spelled so the counter does not misread them") shows the gap was
  avoidable in this pass: a constructor outside the samples file would
  have done it.

**m6. Gap 7(c) is disclosed but not scheduled.** BY-INSPECTION, sure.

- Main's `BooleanError::result_refused` sends an all-census gate refusal
  to `Escalated { Census }`, which stands `Margin` and offers a
  tolerance.
- The PR re-classed exactly those findings to `InBand` *because* their
  words offer no tolerance.
- On the head the boolean therefore answers `Margin` where its own
  findings answer `InBand`. I saw the 8 glued-line refusals logged
  `InBand` at `result_refused`, then routed.
- The body says "noted here, not changed", but no `work/` row holds it
  (style-lane Q6: a disclosed deviation owes a schedule).

### NOTE

- **n1. The fuzz red on the head is main's, but its seed is unrecorded.**
  DEMONSTRATED, sure.
  - `test (kernel)`'s second red is
    `square_search::the_square_wall_arm_agrees_with_the_traced_section`
    at `CAD_FUZZ_SEED=0xbaeec5c2c063a1d2`.
  - It fails at `square_search.rs:703` on the head **and on main
    `06ad98a850`**, so it is not this PR's.
  - The seed is in no `work/` row. `c9ce45221e` added a different seed
    to the germ row; this one belongs beside it.
  - The other kernel red, `the_near_node_poses_at_the_witness_band`, is
    the long-named pre-existing one.
- **n2. `offer_key` reads one defect constant; the agreement row reads
  two.** By inspection, sure.
  - `lib.rs:1416` reads `KERNEL_DEFECT_ENDING` only. The row reads that
    and `KERNEL_OR_FILE_DEFECT_ENDING`.
  - The brief asked for "the same constant as the agreement row". The
    doc's reason for staying textual is sound.
- **n3. `NOT_SPLIT`'s `"CensusUndecidable"` pattern exempts the whole
  family**, not just `MayOverlap`.
  - `ThinInBand` is typed anyway, so nothing is hidden today.
  - But a new `Undecidable` reason that aborts beside a lever would pass
    unseen.
  - Likewise `DEFINITE_WITH_A_LEVER`'s bare `"Band"` matches any `/Band`
    segment in every family. Each entry is justified as written; the
    patterns are wider than the justifications.
- **n4. `work.py lint` fails locally on `docs/DUAL-REVIEW-LOG.md`** ("differs
  from its render"). That file is not in this PR's diff against
  `06ad98a850`, and the hosted lint job is green, so it is not this
  PR's.

## Claim verdicts

1. **The MAJOR is fixed: HOLDS**, sure.
   - **Gate measurement:**
     - `band_apart_partners_on_a_steep_ellipse` gives `Pcurve{Certify{Escalated{ParamSpan}}}`
       `Margin` ×6, and its `IntervalNotForward` (defect ending)
       `Aborts` ×6.
     - Every other gate `Aborts` in the sweep run ends in a defect
       ending (`CuspEdgesMissing`, `VolumeUncomputable` sphere/cone
       loops) or is a caller's stale record (`StaleContactDeclaration`,
       in `DEFINITE_WITH_A_LEVER`).
   - **Over all 686 samples:**
     - no defect-ending sample stands typed;
     - every way-through-ending sample that aborts is either a named
       definite/invalid-input arm (`PendingFace`, `Band`, `SingularTurn`,
       `InsideOut`, `WrongLane`, `ResolutionFinerThanEps`, …) or a filed
       `NOT_SPLIT` family (`CensusUndecidable` ×35,
       `MergeUndecidedAtRest/{Pcurve, KeptBoundaryMixed}`, `ShortLoop`).
   - I could not build a counterexample at the typed/`Aborts` line. The
     class-level gaps are m1 and m2.
2. **One decision, no catch-all: PARTLY HOLDS**, sure. There is no
   catch-all to `Aborts`. "One `End` for every payload" does not hold
   (m3, m2's `KeptBoundaryOffFace`, m5).
3. **Two-way row, justified lists, mutants: HOLDS**, sure.
   - MX (`ThinInBand`, `SeamRegionCoverUnresolved`, `NoDihedralArm` →
     `Aborts`) reds the row (3 disagree), and also
     `a_margin_beside_an_unsized_finding_in_band_offers_no_tolerance`.
   - The direction mutant (`NegativeVolume`, `LoopRoleInverted` →
     `InBand`) reds it (2 disagree).
   - Each list entry carries its reason, and an unused entry reds.
   - Caveats: m1 (class-blind) and n3 (wide patterns).
4. **Order-free, binding margin: HOLDS** for order, with m4 for
   `Margin` + `Unsettled`.
5. **The rim row pins class per offset: HOLDS**, sure.
   - It asserts `Limit` at 15 and 40 zeros, `0.03` and `0.3·√escalate`,
     and `Margin` at `√escalate` (`bisector_nodes.rs`, the `one cap` lune
     arm).
   - It counts `lunes == 5`.
   - The doc confines "no kernel fault" to "the offsets read here" and
     names the k = 10 gap and the band-edge exception, each with its
     filed row. It no longer claims anything about offsets it does not
     read.
6. **TAKEN / FILE / ARGUED DOWN: HOLDS, with gaps.**
   - **FILE:** all four rows exist
     (`embedcorner/a-cap-ten-zeros-off-a-node-aborts-at-the-join`,
     `embedcorner/the-lune-at-the-band-edge-answers-by-operand-order`,
     `splitdoor/a-split-sides-tier-2-findings-carry-no-standing`,
     `embedcorner/findings-that-abort-though-not-definite`).
   - **ARGUED DOWN:** `curve_alike`'s two-lines half is argued at its
     doc (`tied_vertex.rs:207`, `Settled::StraightPair`).
   - **TAKEN, done:**
     - `gate_standing_rows.rs` is retired, and its cases are in
       `standing_rows.rs`;
     - `mass_props_refusal` is retired;
     - `PropsError::refusal` is `pub`;
     - `TieRefused::refusal` exists;
     - `chart_singularity::Undecided` has `end()`, and its copied
       `refusal` is gone;
     - `JoinUndecided` reads one `escalation()`;
     - the stale docs are corrected.
   - **TAKEN, short:**
     - item 2's "one decision" (m3);
     - the invalid-margin control (m2);
     - `offer_key`'s constant (n2);
     - item 4's `Ray` arms are disclosed but misdescribed (m5).
7. **Disclosed gaps:**
   - (a) `Ray`: true but misstated (m5).
   - (b) The 9 time-boxed `cylinder_sphere_frame` rows: named in the
     body, with the earlier measurement's "no gate refusal". I did not
     re-run them (each is over 1000 s); unverified.
   - (c) Main's census routing: true as stated, but unscheduled (m6).
8. **The closure red: HOLDS as described, but it is the PR's** (blocker
   above). Nothing else red on the head is this PR's:
   - `square_search` at the CI seed is red on main (n1);
   - `the_near_node_poses…` is pre-existing;
   - `the_seam_split_census_reads_no_side_inside_out` is pre-existing,
     and filed on splitdoor.

## Style

Exercised: Q1, Q2, Q3, Q4, Q6, Q7. **Q5 and Q8 were not exercised**: I
did not read `validate.rs` end to end.

- **S1 (Q3).** The agreement row's ends-classifier `ends()` and the
  ladder's `Refusal::recourse` are two vocabularies for one thing, the
  ending's class. The row compares them only at "typed or not" (m1). The
  data to compare them exactly is in hand (`Ending` vs `Ends`). *sure*
- **S2 (Q1).** `classify_*` tuples carry `DEFECT` / `NOT_YET_ENDING`
  strings beside literal standings, a second spelling of
  `End::Defect` / `End::NotYet` (m3). Look at `classify_census_cause`
  and `classify_chart_region` as well. *likely*
- **S3 (Q2).** `ValidationError::refusal`'s head doc states two rules
  ("one rule over every arm" for poisoned margins, and "the words
  decide"). They point opposite ways on a poisoned margin whose words
  offer a move (m2). The comment reconciles them by assertion. *likely*
- **S4 (Q6).** m6's "noted here, not changed" is a disclosed deviation
  with no schedule. *sure*
- **S5 (Q7).** `NotFinished::refusal` breaks min-margin ties by
  `format!("{a:?}")` (`finish.rs`, in `refusal`'s `min_by`). It is
  order-free, but a Debug string as a tie-break is a fragile key.
  *unsure*

## Main's concision row (for the blocker)

I ran `editor-core::all refusal_concision_at_rest::every_at_rest_finding_renders_to_the_standard`
on main `06ad98a850` (this PR's merge base): **ok, 1 passed**. On the
head it fails on the 13 new sample names above. The red begins with
this PR.
