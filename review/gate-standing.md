# Review: gate-standing (PR 8269), dual FULL

Frozen head reviewed: `6b33da0ab0c0792e822bbad20f66d3af6463bcde`
(`embedcorner/gate-standing`), base `dffcb194b5` (merge-base with main).
Brief: `briefs/review-gate-standing.md` at `f2210ef472`; style lane per
`docs/prompts/reviewer-style-lane.md`.

## Verdict: NOT-MERGEABLE-AS-IS

The shape is right: `ResultInvalid` takes its standing from its findings,
one variant, as designer B's final recommends. The mixed-list rule is
sound, and the rim row's re-pin holds at the band edge, which is sharp
at `√(2Kε)`. But the table the unit exists to write stands a measured
**in-band boolean gate refusal as a kernel fault**:
`band_apart_partners_on_a_steep_ellipse` refuses 6 times at the gate on
`Pcurve{Certify{Escalated{ParamSpan, 3.39e-9 ∈ (1e-9, 1e-8)}}}`, and
every one stands `Aborts`. That is the bug this unit exists to fix.

Its guard row checks agreement in one direction only. It never asks
whether an `Aborts` finding's ending offers a move or says "not yet".
Run in that direction, **~100 of the 644 samples disagree**. These
include re-classes the PR made on a false premise. The fix is bounded
(see M1), but it changes the standing of about a hundred sample shapes,
so it needs a re-read rather than a fix-pass rubber stamp.

## How I worked

- Private worktree at the frozen head, private `CARGO_TARGET_DIR`,
  dev profile.
- Probes were added locally and not committed:
  - a sample sweep printing every `validation_error_samples()` entry's
    standing beside its at-rest ending;
  - a one-cap rim probe over `k`;
  - an order probe on `NotFinished::refusal`;
  - the PR's own measure probe (`c9a3107f0`'s `gate_probe`, applied with
    `git apply --3way`, extended to log each finding's ending and
    `Debug`), run over the 22 sweep files that name `ResultInvalid`.
- Rows run on the head:
  - topo `finish::standing_tests::*` (4), `boolean::gate_standing_rows`,
    `boolean::standing_rows::*` (5): **10/10 pass**.
  - Sweep `bisector_nodes::*` and
    `a_touch_on_a_glued_tangent_line_reads_the_glues_decision::*`:
    32 pass, 1 fail. The fail is
    `the_near_node_poses_at_the_witness_band`, the pre-existing red the
    PR names, with the same Euler `RebasedCarrier` message.
  - The 22 `ResultInvalid` sweep files (without the ignored/slow set):
    99 tests, 2 fail. Both are the PR's named pre-existing reds:
    `an_aimed_ray…::the_seam_split_census_reads_no_side_inside_out` and
    `the_near_node_poses_at_the_witness_band`.

## Correctness lane

### MAJOR

**M1. In-band and unbuilt findings stand `Aborts`. One is measured at a
boolean gate.** DEMONSTRATED (measured wrong value), sure.

- **The witness.**
  - The test is
    `band_apart_partners_on_a_steep_ellipse::band_apart_partners_on_a_steep_ellipse_build_or_stop_where_expected`.
  - It makes 6 boolean gate refusals whose finding is
    `Pcurve { finding: Certify { error: Escalated { check: ParamSpan, cause: Indeterminate { margin: Value(3.394e-9), band: (1e-9, 1e-8), predicate: "pcurve_interval_forward" } } } }`.
  - The finding's own words at rest are "…is undecided. Recourse: move
    the geometry so this edge runs forward over a clear length, or, if
    this length is intended, tighten the tolerance below 3.394e-10 m".
  - `NotFinished::refusal` returns `Err(Aborts)` for every one.
  - The row passes because it never reads the standing.
- **The cause.**
  - `crates/topo/src/finish.rs:1826-1834` routes `EdgeCertification` and
    `Pcurve` through `incidence_read()` only, and sends everything else
    to `_ => Err(Aborts)`.
  - `PcurveCertifyError` already classifies `Escalated` as
    `RefusedArm::Undecided(cause)` in its decision table
    (`crates/geom-brep/src/pcurve_cache.rs:2906-2911`), and the
    standing ignores it.
- **The same route at the edge certificate.** The sample sweep shows
  `EdgeCertification/{Escalated, NotTransverse, ArmCollapsed,
  TubeNotSeparated, IntervalNotForward, Row, PlaneNurbs/Escalated,
  PlaneNurbs/TransversalityEscalated, PlaneNurbs/TubeStraddles,
  AnalyticRung3/Escalated}`.
  - Each ends "…or, if this … is intended, tighten the tolerance below
    5e-10 m", and each stands `Aborts`.
  - `EdgeCertification/{Unimplemented, NoGeneralLane,
    TangentCertificateUnsupported, PlaneNurbs/Unsupported, …}` end
    "the kernel cannot yet check an edge of this kind. There is no way
    through yet" (row 2), and also stand `Aborts`.
- **Claim 1's second half is false.** It says "none aborts while its
  sentence offers a move". Counted over the 644 samples:
  - **84** stand `Aborts` while ending in `NOT_YET_ENDING` (row 2);
  - **19** stand `Aborts` while ending in a sized "tighten the
    tolerance below …" lever (row 1(b)).

  The families:

  | family | samples that abort with a row-1/row-2 ending |
  |---|---|
  | `EdgeCertification` (non-incidence arms) | 17 not-yet, 13 sized |
  | `Pcurve` (non-incidence arms) | 12 not-yet, plus the witness above |
  | `RingNestingUndecided{Uncrossable, Curved(…)}` | 10 not-yet, 1 sized |
  | `CensusUnsupported{Containment(Uncrossable / Curved…), ChartRegion(NonPlanarTrim, ChartDivergence)}` | 12 not-yet, 1 sized |
  | `CensusUndecidable{MayOverlap}` | 19 "no way through yet for a designed resting contact; otherwise move them…" |
  | `*Undecided{TouchUnread::Curved(…)}` | 9 not-yet |
  | `VolumeUncomputable{Face{Escalated, NotOneChartBranch, QuadratureUnsupported, NappeSpanning}, Undecided, Poisoned}` | 5 not-yet, 1 sized |
  | `ApproxCertification/Meter` | 3 sized |

- **Two of the PR's own re-classes rest on a false premise.**
  - The PR's table re-classes `RingNestingUndecided{Uncrossable,
    Curved(_)}` to `Aborts` because "the curved arms end so (see
    `CensusUnsupported/Containment/Curved/*`)". They do not.
    `…/Curved/KindUnsupported` ends "a spline (NURBS) surface, which it
    has no way yet to cross. There is no way through yet".
    `…/Curved/Partial{Sphere,Cone,Torus,Spline}Face` ends "a curved
    face's trim is one the check cannot yet read. There is no way
    through yet". `…/Curved/Loop/Escalated` ends in a sized
    tighten-below lever.
  - The PR says "`ContainError::Uncrossable`'s `Aborts` is pinned by no
    sample". There **is** a sample, `RingNestingUndecided/Uncrossable`.
    Its ending is "cutting the edge into pieces ran out … There is no
    way through yet": a budget limit, not a defect. The row skips it
    only because the row reads one direction.
- **What to change.**
  - Delegate the non-incidence arms to the payloads' own classifiers.
    `PcurveCertifyError::decided`, the certificate's own decision table,
    `geom_brep::props::PropsError::refusal` (M2) and
    `ContainError::refusal` for `Curved` already exist.
  - Make `a_finding_that_ends_as_a_defect_aborts` two-way: a finding
    that does *not* end in a defect ending must not abort unless it is
    listed by name as row 1(a) / mixed.

The brief's tier note names exactly this failure: "calls the caller's
input a kernel fault". Main already stood these `Aborts`, so nothing
regresses. But the PR's stated contract ("a finding in band is the
operands' ill-conditioning … typed") is false at a measured gate
refusal, and every program adding a finding inherits this table and its
one-way guard.

### MINOR

**m1. The answer depends on the order of the findings, and the sized
lever can fail to clear the list.** DEMONSTRATED (order probe), sure.

- Through `NotFinished::refusal` (`finish.rs:1315`):
  - `[tie 5e-9, SeamRegionCoverUnresolved]` → `Margin(5e-9)` →
    "Recourse: move the geometry, or, if this size is intended, tighten
    the tolerance below 5e-10 m";
  - `[SeamRegionCoverUnresolved, tie 5e-9]` → `InBand` → "Recourse:
    move the geometry".
- `[tie 8e-9, tie 2e-9]` → "tighten … below 8e-10 m". At ε = 8e-10 the
  band is (8e-10, 8e-9), so the 2e-9 finding stays in band.
- So the doc's "so the recourse offered is one that can clear every
  finding" is false for two in-band findings.
- `Evidence` keeps the *first* in-band reading. That is right for a
  ladder's rungs of one query, which is what `Evidence` was written for
  (`ladder.rs:997-1011`). It is not right for independent findings,
  where the binding margin is the smallest.
- The class (Margin / InBand / Limit / Aborts) is order-independent
  apart from the Margin/InBand split above.
- `a_definite_finding_beside_in_band_ones_aborts` covers 3 orders.
  "Definite anywhere aborts" holds in every order, by inspection: the
  loop returns on the first `Err`.
- The empty list cannot happen: `NotFinished::new` asserts it is
  non-empty, so `Ranked::Neither => unreachable!` is sound.
- **Latent:** nothing renders a `ResultInvalid`'s `Refusal::recourse`
  today, because the message is per finding.

**m2. `mass_props_refusal` is a hand copy of `PropsError::refusal`, and
it drifted at birth.** DEMONSTRATED (sample sweep), sure.

- `finish.rs:2001-2013` maps `Face{Unimplemented | NotIsoRectangle}`
  and `RingOnCurvedFace` → `Limit`, and everything else → `Aborts` with
  a catch-all `_`.
- `geom_brep::props::PropsError::refusal`
  (`crates/geom-brep/src/props/mod.rs:731`) states `Escalated` →
  `Margin`, and `NotOneChartBranch` and `QuadratureUnsupported` →
  `Limit`.
- The samples `VolumeUncomputable/Face/{NotOneChartBranch,
  QuadratureUnsupported}` end "the kernel cannot yet measure a face of
  this kind. There is no way through yet", and stand `Aborts`.
- The copy exists because the original is `pub(crate)` in geom-brep.

**m3. The payload arms have catch-alls, so "exhaustive with no
catch-all" holds only at variant level.** BY-INSPECTION, sure.

- The catch-alls:
  - `TiedVertexUnread { .. }` in the definite list (`finish.rs:1893`);
  - `MergeUndecidedAtRest`'s `_ => Err(Aborts)` (`:1793`);
  - the incidence route's `_` (`:1833`);
  - `mass_props_refusal`'s `_` (`:2013`);
  - `MixedDihedral { .. }` / `NoDihedralArm { .. }` as fall-throughs.
- A new `TieRefused`, `MergeCoplanarError`, `MassPropsError`,
  `PcurveCertifyError` or `CertifyError` arm compiles straight into
  `Aborts`, which is exactly how M1's arms got there.
- Claim 10's "every new variant has to state a standing before it
  compiles" holds for `ValidationError` variants only.
- The PR says the 8281 merge was "red at the build". That is because
  `HigherOrder` was *removed*. An *added* cause would not have been red.

**m4. The rim row samples past an in-band kernel fault between its
offsets.** DEMONSTRATED (rim probe), sure. Not this PR's code; it
concerns what the re-pinned row claims.

- At `k = 10` zeros (`d = Kε` exactly), **all six cells** end in
  `BooleanError::Join`: "an Euler operation refused: the minted edge's
  description does not certify: the width the faces' angle is measured
  across at sample 1 escalated: margin 9.9999999e-9 lies inside the
  ambiguity band". `refusal()` is `Err(Aborts)`.
- The row's doc says "none ends in a kernel fault", and its offsets
  (…7, 15…) skip `k = 10`.
- At k = 8, 9, 11–14 there is no fault.
- I did not run main. By inspection it is pre-existing, since the Join
  door's standing is untouched here. It belongs as a filed row.

### Claim verdicts

1. **The standing never contradicts the ending: FALSIFIED** (M1), sure.
   - Direction "typed ⇒ not a defect ending" HOLDS over all 644 samples
     (0 disagreements).
   - Direction "aborts ⇒ no move offered" is false for ~103 samples.
   - The agreement row reads only variants that have a sample. Every
     one of the 115 variants has at least one.
   - **Payload arms with no sample** (none of these is read by the row):
     - `ShellRoleUndecided{Escalated, RayInBand, ZeroVolume,
       SignUnresolved, Props, Corner, Ray, Band}`; only `Straddles` is
       sampled;
     - `OrientationUndecided{Pair, Ray}`; only `Volume` is sampled;
     - `NoDihedralArm{Negative}`;
     - `MixedDihedral` not first order;
     - `ChartSingularityUndecided{Side(Straddle), SplineSide}`;
     - `CensusEscalated` with `is_span_precision`.
   - By inspection their arms agree in shape with their docs (unsure
     for the ShellRole arms, whose at-rest endings I did not render).
   - `ContainError::Uncrossable` is *not* unsampled. See M1.
2. **Every typed standing is truly in band or unbuilt: HOLDS for what is
   typed, with notes**, likely.
   - No typed sample ends in a defect ending.
   - `NoDihedralArm{Refused::Zero}` → `InBand`. Its own doc reads
     "band-decided: a smaller tolerance may decide a positive margin".
     It is consistent, but it is a Zero stood row 1 while the tie's
     Zero stands row 2. See style S5.
   - `MixedDihedral` first order → `InBand` (Move). Plausible: tightening
     cannot clear a real transverse-to-smooth transition, but moving
     can.
   - `CensusUnsupported{CurvedEdge/Meeting(…Exhausted)}` and
     `PinchCornerEscalated/MarginDiag` end in `KERNEL_LIMIT_RECOURSE`
     ("loosen the tolerance, as a last resort"), while their standing
     is `Limit`, whose `recourse()` is `NotYet`. That is the ladder's
     `Unsettled` ending. NOTE, likely.
   - An enclosure margin straddling the band's edge stays `Margin`.
     `ladder::in_band` calls it not in band, and `ContainError`'s own
     `…/Straddle` samples abort. Inconsistent. NOTE, unsure.
3. **The tie's causes: HOLDS**, likely.
   - `Narrow(InBand)` → `Margin`, and `Narrow(Zero)` / `CurveAlike` →
     `Limit`, as the PR says.
   - From the finals: designer A's says the gate's "Zero with no act
     built" is the operands' ill-conditioning or unbuilt, never a
     defect. Designer B's says "A Zero on a door's result is an act not
     built yet (row 2)".
   - `[tolerance]`'s structural act says "Zero acts and is recorded".
     There is no act that collapses a sub-ε lune: the construction reads
     two crossings decided apart, and the run between them is never
     read (option R, declined). So a lune whose width reads Zero at the
     gate is an act not built, not a construction that certified wrong.
   - The rim probe confirms it: 15, 40, 100, 1000, 3000 and 30000 zeros
     read `Narrow(Zero)` (lune `d²/2 < ε`). 50000 zeros and up to
     1.414213e-4 read `Narrow(InBand)`. 1.414214e-4 builds all six.
   - `CurveAlike` on row 2 is defensible for curved pairs. But
     `curve_alike` returns `true` for **two straight edges**
     (`tied_vertex.rs:187`). Two lines leaving one vertex along one ray
     overlap: a Zero coincidence the boolean's glue did not act on. That
     is closer to a construction fault than "a lane not built". It also
     returns `true` where the curvature's sign is *undecided*
     (`:191-199`), so an in-band curvature reads `CurveAlike` → `Limit`,
     not `Margin`. NOTE, likely. No witness reaches either at a gate.
   - The cause's data is enough for the standing, and there is no
     second spelling in the tie itself.
4. **The mixed-findings rule: HOLDS for the class, FALSIFIED for the
   value** (m1).
   - Definite anywhere aborts, in every order.
   - Limit before InBand is right for the recourse: an unbuilt finding
     blocks whatever is tightened.
   - The empty list is unreachable. A list of one finding is that
     finding's standing.
5. **One variant with a derived standing: HOLDS**, likely.
   - The `[unrepresentable]` argument is sound, and it is designer B's
     recommendation. Designer A's final wanted the in-band refusal
     raised as `Escalated` and `ResultInvalid` kept for faults. The PR
     body should say it chose B over A.
   - Readers:
     - `kind()` is unchanged.
     - pncad-py `tags.rs:1708` is the word `result_invalid`, unchanged.
     - editor-core reads no standing.
     - `topo::test_support::offer_key` (`lib.rs:1351-1389`) *does* tell
       a fault apart. It does so by text
       (`render(..).contains(KERNEL_DEFECT_ENDING)`), not by `refusal()`.
       For the M1 witness it reports `defect = false` while `refusal()`
       says `Aborts`. Style S2.
6. **No caller's behaviour moved silently: HOLDS**, sure.
   - Every production reader of `BooleanError::refusal` is a ladder in
     the reduction: `vtxfac.rs:443/2931/2960`, `slit.rs:1643`,
     `overlap.rs`, `sectors`.
   - `ResultInvalid` is raised only after it: `ops.rs:6772/6806`,
     `material.rs:81`, `nary.rs:1386`.
   - `ToolFuseRefusal::Step` is returned, not ranked. `nary.rs` reads no
     `refusal()`.
   - Nothing in editor-core, verbs, pncad or pncad-py reads `Aborts`.
   - The standing is observable only in tests.
7. **The measurement: HOLDS in class, stale in count**, sure.
   - Re-run on the final head: 97 boolean gate refusals over 99 tests,
     **30 `Aborts`, 35 `Limit`, 32 `Margin`**, in 7 tests, not 5:
     - the rim row: 12 Limit, 3 Margin;
     - `an_edge_near_a_node…`: 12 Limit;
     - `a_single_cap_just_past_the_band…`: 12 Margin;
     - `a_lune_on_a_cap_reads_at_its_width::*`: 9 Limit, 9 Margin;
     - `the_near_node_poses…`: 2 Limit;
     - the glued-tangent rows: 8 Margin.
   - Every typed one is `TiedVertexUnread(Narrow)` or `CensusEscalated`.
     The PR says its measure predates 8281's merge; its table should be
     re-taken on the head.
   - The probe covers all four gate sites: `ops` ×2, `material`, `nary`.
   - Of the 30 `Aborts`, 6 are the M1 witness.
   - The five "red on main" rows: I confirmed `the_near_node_poses…`
     (same message) and `an_aimed_ray…` red on the head. I did not run
     them on main.
8. **The rim row's re-pin: HOLDS**, sure.
   - At `√(2Kε)` and either side (1.3e-4, 1.41e-4, 1.414213e-4 refuse
     `[lune, lune, Built, Built, Built, lune]`; 1.414214e-4, 1.42e-4 and
     1.6e-4 build all six), and at 15, 30000 and 50000 zeros, all six
     cells match the pin.
   - The helpers cannot pass vacuously:
     - `Answer::of` reads the kind;
     - the fault check is `refusal().is_err()` on every cell
       (`bisector_nodes.rs:750`);
     - `lunes == 5` proves the five offsets were read.
   - The row pins the *kind* only. `Narrow(Zero)` → `Limit` vs
     `Narrow(InBand)` → `Margin` is not asserted there. Style S6.
   - `an_edge_near_a_node_crosses_through_the_bisector_planes` asserts
     `narrow(&r, true)`, every finding `Narrow(Zero)` in the cells that
     keep the lune. That is true and is the design's answer, not a pinned
     red.
   - The gap at k = 10 is m4.
9. **The "left `Aborts` though not definite" list: incomplete**, sure.
   - The list omits the non-incidence `EdgeCertification` and `Pcurve`
     arms, `CensusUndecidable{MayOverlap}`'s typed-ending members and
     the ContainError curved arms (M1). One of these has a witness at a
     boolean gate (M1).
   - The listed ones are `MergeUndecidedAtRest` but `Escalated`,
     `OrientationUndecided{Volume}`, `VolumeUncomputable` but two arms,
     `NoDihedralArm{Negative}`, `ApproxCertification` and
     `SessionBoxUncovered` but `Edge`. Of these, `VolumeUncomputable`
     and `ApproxCertification/Meter` have in-band / not-yet endings, but
     no witness at a gate (NOTE).
   - `StaleContactDeclaration` reaches a gate with caller-handed records
     (`a_carried_record_no_reading_covers`, `contained_flush_cylinder`)
     and stands `Aborts` while offering "remove that declaration, or
     move the geometry". That is row 1(a) invalid input, which the
     ladder's own doc aborts, so it is consistent. But the row's "a
     kernel fault" wording (`Aborts` ⇒ fault) is not the ladder's.
     NOTE, likely.
10. **The seam for future variants: PARTLY HOLDS**, sure.
    - At variant level it is exhaustive. At payload level it is not
      (m3).
    - The doc (`finish.rs:1728-1755`) is usable by a stranger, but it
      says nothing of the two-way agreement with the ending. M1 shows
      that is the mistake a stranger will make.
    - The row-2 spelling (`Refusal::Limit` until `Unbuilt`, citing
      `work/onecopy/row-2-is-a-typed-standing-in-code.md`) is stated once
      in that doc and is findable.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. **Q8 was not
exercised**: I did not read `finish.rs` (2249 lines) or
`boolean/mod.rs` end to end.

- **S1 (Q1). A fresh hand copy: `chart_singularity::Undecided::refusal`
  restates `Unread::refusal`'s table.** Sure.
  - `crates/geom-brep/src/chart_singularity.rs:432-439` copies
    `:388-402` for the shared arms. Its doc says "its reading's standing
    (`Unread::refusal`)", and the PR table says "mirrors". Nothing
    derives one from the other.
  - This is the brief's trap: the unit retires the
    `BooleanError::JoinUndecided` copy and mints this one.
  - Sweep for the same shape at `WedgeCheck::refusal` (S3) and
    `mass_props_refusal` (m2).
- **S2 (Q1, Q4). `offer_key` keeps a second, textual spelling of "is
  this refusal a kernel fault?".** Likely.
  - `crates/topo/src/lib.rs:1381-1388` decides `defect` by
    `render(Build).contains(KERNEL_DEFECT_ENDING)`.
  - The agreement row reads a different constant,
    `KERNEL_OR_FILE_DEFECT_ENDING`.
  - `refusal()` is now a third answer, and the three disagree on the M1
    witness.
  - Its `ResultInvalid` key comment ("an in-band reading … and a
    definite one … are two decisions") keys by variant name, which
    cannot split `TiedVertexUnread` by cause.
- **S3 (Q2). `WedgeCheck::refusal` and `WedgeCheck::ending` are two
  tables kept in step by hand.** Likely.
  - `crates/topo/src/validate.rs:3102-3112` and `:3115-3135` share one
    `Sign | MaterialSide` ⇒ defect split. The doc says "as its ending
    reads it", and nothing makes the one read the other.
  - The sample row guards today's samples only.
- **S4 (Q5). `contain_refusal`'s doc promises what its code does not
  do.** Sure.
  - The doc says "a curved face's refusal as the solid door states it"
    (`finish.rs:1977-1980`).
  - The code sends `ContainError::Curved(_)` to `Err(Aborts)`
    (`:1991`), and `ContainError::refusal` already delegates `Curved`.
- **S5 (Q7). Two Zeros, two rows.** Unsure.
  - `NoDihedralArm{Refused::Zero}` → row 1 `InBand` (Move), but
    `TiedVertexUnread{Narrow(Zero)}` → row 2 `Limit` (NotYet).
  - `Refusal::of_crease` says "one decided zero is a limit no tolerance
    moves". Both may be right, but nothing at the site says why they
    differ.
- **S6 (Q3). The re-pin cannot go red if row 1 and row 2 swap.**
  Likely. The rim row asserts `Refused(ResultInvalid)` and
  `refusal().is_ok()`. A mutant standing `Narrow(Zero)` as `Margin` or
  `Narrow(InBand)` as `Limit` passes it. Only `standing_tests`, on
  hand-built fixtures, pins the class.
- **S7 (Q3). The agreement row is monotone in the forgiving
  direction.** Sure. Adding `Err(Aborts)` to any arm can never red it.
  That is M1's mechanism, and it is listed here because the shape (a
  one-way guard) recurs.
- **S8 (Q1). `gate_standing_rows.rs` sits beside `standing_rows.rs`,
  whose header is "each variant's class, one variant per class".**
  Likely. `ResultInvalid` gets a second file and is not a row in the
  existing table (`crates/topo/src/boolean/standing_rows.rs:1-4`).
- **S9 (Q6). The measurement owes a guard or a register.** Likely. The
  PR's "24 moved, every one in band or Zero-unbuilt" already reads
  differently on its own final head (67 across 7 tests). Nothing
  re-takes it.
- **S10 (Q4). The variant's doc still says "a defect in what the door
  built … or a reading in band its family's lever reaches".**
  Unsure. `boolean/mod.rs:4779-4783` lists the classes but not row 2
  (unbuilt), which the new paragraph introduces two lines below.
- **S11 (Q7). `ValidationError::refusal` is a 190-line hand table**
  (`finish.rs:1757-1950`) in which about a quarter of the arms re-derive
  a payload's standing that the payload's crate already states or
  could state. Unsure. Pushing standings down to the payloads, with
  each payload's `refusal()` and `ending` sharing one decision, would
  have made M1 and m2 hard to write.
