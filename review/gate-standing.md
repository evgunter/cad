# Review: gate-standing (PR 8269), dual FULL, reviewer 2

**Frozen head:** `embedcorner/gate-standing` at `6b33da0ab0c0792e822bbad20f66d3af6463bcde` (base `main` `dffcb194b`).
**Brief:** `briefs/review-gate-standing.md` on `origin/embedcorner/briefs` (`f2210ef472`), and `docs/prompts/reviewer-style-lane.md`.

## Verdict: NOT-MERGEABLE-AS-IS

The mechanism is sound: one exhaustive method beside the finding, the boolean's standing derived from it, a definite finding aborting the list. The re-pin and the tie's three causes stand as the design says. But the table inside `ValidationError::refusal` is not the one source of truth the PR says it is.

1. In about forty sampled arms the table overrides a standing the payload already states (`IncidenceRead::is_definite`, `ChartRegionError::refusal`, `MeetUnread::refusal`, `EdgeTangentUnread::refusal`, `ContainError::refusal`) or contradicts the finding's own sentence.
2. In at least one live case this is the bug the unit exists to fix. `band_apart_partners_on_a_steep_ellipse` reaches a boolean's gate with a single in-band certificate finding. Its sentence offers "tighten the tolerance below 3.394e-10 m", yet it now stands `Aborts`, a kernel fault (MAJOR-1).
3. The row meant to keep standing and ending in step checks one direction only. A mutant that aborts three in-band arms leaves every guard row green (MAJOR-3).

Each fix is local to `finish.rs`: delegate to the payload's own standing, take `IncidenceRead::is_definite`, and split the two catch-alls. None needs a design question.

## Method and what was run

Private worktree at the frozen head, private `CARGO_TARGET_DIR`, dev profile, default ε. Nothing below is committed except this file.

- **Standing/ending probe** (a `#[cfg(test)]` row in `finish.rs`). For each of the 644 entries of `validation_error_samples()`, it took `refusal()` and the ending of `render(AtRest)`, bucketed as kernel-or-file defect, kernel defect, `NOT_YET` ("There is no way through yet"), `Recourse`, or other. Result:

  | standing | ending | samples |
  |---|---|---|
  | Aborts | defect | 248 |
  | Aborts | `NOT_YET` | **84** |
  | Aborts | Recourse | **217** |
  | Margin | Recourse | 48 |
  | Limit | `NOT_YET` | 22 |
  | Limit | Recourse | 14 |
  | InBand | Recourse | 6 |
  | InBand | `NOT_YET` | 5 |

- **Payload-vs-gate probe.** For every `CensusUnsupported{ChartRegion, CurvedEdge, Meeting}` sample, it compared the gate's standing with the payload's own `refusal()`. 18 of 33 differ.
- **Gate log.** The PR's `gate_probe` was ported onto the frozen head at the same four sites (`ops.rs` ×2, `material.rs`, `nary.rs`; `git grep 'ResultInvalid {'` finds no fifth). Each finding is logged with its own standing and its ending's tail.
  - Ran: the sweep files matching `ResultInvalid`, through the slow set (`--ignore-default-filter --run-ignored all`), and topo's tests. Where each finished is under *Runs*.
- **One-cap offset probe** (an ignored row in `bisector_nodes.rs`). Six cells at 4.5–8, 15, 30 000 and 50 000 zeros, and at 0.99, 0.999, 1, 1.001, 1.01 and 1.1 × `√(2Kε)`.
- **Order probe** (topo): two in-band findings with different margins, in both orders.
- **Mutant MX**: `CensusUndecidable{ThinInBand}` and `NoDihedralArm{Zero}`/`SeamRegionCoverUnresolved` changed to `Err(Aborts)`.

## Findings

### MAJOR-1: in-band certificate and pcurve findings stand `Aborts`, and one reaches a boolean's gate. DEMONSTRATED

- `crates/topo/src/finish.rs:1826-1834` sends the planar, edge-certificate and pcurve findings to `Margin` only where `incidence_read()` is `Undecided`. Everything else takes `_ => Err(Aborts)`. That `_` holds two classes:
  - **every non-incidence certificate refusal**: `Escalated` with a valid margin, `Stalled`, `KernelLimit`, `NoTubeEnclosure`, `CarrierEnclosure`, `ChartWindingUnsupported`;
  - **`IncidenceRead::AtPose`**.
- **Witness.** `sweep band_apart_partners_on_a_steep_ellipse::band_apart_partners_on_a_steep_ellipse_build_or_stop_where_expected` makes **6 boolean gate refusals** (site `ops.rs`'s `fed`). Each holds one finding and nothing beside it: `Pcurve{Certify{Escalated{check: ParamSpan, margin 3.394e-9}}}`, in the band `[1e-9, 1e-8]`.
  - Its sentence at rest ends "…or, if this length is intended, tighten the tolerance below 3.394e-10 m", row 1's own sized lever.
  - Its standing is `Err(Aborts)`, so the boolean calls the operands' ill-conditioning a kernel fault. The PR's "34 still `Aborts`" includes these six, but they were never classified.
- **`AtPose`.** `IncidenceRead::is_definite` is "the one policy every reader of an incidence refusal uses" (`crates/geom-brep/src/pcurve_cache.rs:13109`). It reads `AtPose(m)` as definite only where `m` is invalid: "a read in band, at a pose or undecided, is … never a defect".
  - The samples `EdgeCertification/Incidence` and `Pcurve/Certify/Incidence` end in `INCIDENCE_AT_POSE`'s lever ("move the geometry so the edge sits clear of that pose…") and stand `Aborts`.
  - `ChartRegionError::refusal` already reads the same `AtPose` as `InBand` (`crates/topo/src/chart_region.rs:448`).
- **Endings in the same arm.** `Escalated`, `Stalled` and `KernelLimit` end in `KERNEL_LIMIT_RECOURSE`, which `[failure.taxonomy]` says is "not a defect but a precision limit the model controls" (`docs/DESIGN.md:2319`). `NoTubeEnclosure`, `CarrierEnclosure` and `ChartWindingUnsupported` end `NOT_YET` (row 2). This holds for 17 EdgeCertification and 12 Pcurve samples.
- Not caught: MAJOR-3 explains why.

### MAJOR-2: the table overrides standings its payloads already state, against their endings and DESIGN's row 2. DEMONSTRATED (sample/payload probes), reach BY-INSPECTION

The PR says the method "delegates to a payload's own standing where that payload has one". It does not, in these places:

- **`CensusUnsupported{ChartRegion(_)}` → `Aborts` wholesale** (`finish.rs:1821`). The PR's ground for this is false: it says "every chart-region sample ends in the defect ending, `Escalated` included". Of 22 samples, only 6 do.
  - `TouchingBoundary` ("their edges touch at this tolerance… move the edges clearly apart"), `PeriodFold`, `DegenerateLoop`, `RayExhausted`, `ArmUnbounded`, `SeamBranch`, `CarrierTilt`, `ShortLoop`, `EdgeScale`, both `Witness*CapExceeded`, `PendingFace` and two of three `Escalated` end in a recourse.
  - `NonPlanarTrim` and `ChartDivergence` end `NOT_YET`.
  - `ChartRegionError::refusal` exists (`chart_region.rs:448`) and gives `InBand` / `Margin` / `Limit` for 15 of the 22. The gate disagrees with it on those 15 and agrees on 7.
  - `TouchingBoundary` is the census's ordinary near-touch between two operands. It is the likeliest of these to reach a gate.
- **`CensusUnsupported{ContactLane, CurvedEdge, Meeting}` → `Limit` wholesale** (`finish.rs:1817-1819`).
  - `EdgeTangentUnread::refusal` and `MeetUnread::refusal` exist and differ on 6 of 13 samples. Three `Exhausted` arms are `Unsettled` (their sentence: "loosen the tolerance, as a last resort"). `Unsettled(AtApex)` is `InBand`. `Unsettled(Crease)` is `Aborts` by the payload (its sentence ends `NOT_YET`, so that one payload is itself split).
  - `ContactLane/Escalated` ("whether the faces touch is too close to call. Recourse: move the geometry") is in band, stood `Limit`.
  - This matters to the mixed rule: `Limit` ranks before every in-band finding and renders `NOT_YET`.
- **`mass_props_refusal`'s `_ => Err(Aborts)`** (`finish.rs:2013`). The helper's own doc says "a face … whose measurement lane is not built is unbuilt", but it names two arms.
  - `VolumeUncomputable/Face/{QuadratureUnsupported, NappeSpanning, NotOneChartBranch}` end "the kernel cannot yet measure a face of this kind. There is no way through yet" and stand `Aborts`.
  - So do `Face/Escalated` and `VolumeUncomputable/Undecided` (both `NOT_YET`).
- **`RingNestingUndecided{Uncrossable}`** (`finish.rs:1990`). The PR says this arm has no sample; the sample `RingNestingUndecided/Uncrossable` exists. It ends `NOT_YET` and stands `Aborts`. `ContainError::refusal` gives it `Limit`.
- **`TouchUnread::{Curved(_), PendingFace}`** through `why.refusal()` (`finish.rs:1802`). A ladder's `Aborts` there is a control ("the one control a caller reads past", `link.rs:756`), not a fault. At rest these end `NOT_YET` ("cannot yet read which side of a curved face…"). Eight `*Undecided/Curved(*)` samples and three `PendingFace` samples stand `Aborts`.
- **What DESIGN says.** `docs/DESIGN.md:2319`: "A site whose firing a correct kernel can reach is not a defect but … a case not built yet (row 2 …), and it takes that row's ending."
  - A finding whose own sentence is `NOT_YET` is therefore row 2 by DESIGN, and 84 samples stand `Aborts`. The `CensusUndecidable{MayOverlap}` arms whose ending is `NOT_YET` are part of this (claim 9).
  - No gate witness for this group turned up in the runs listed below. Hence reach is BY-INSPECTION; the disagreement itself is measured.

### MAJOR-3: the agreement row checks one direction, so the guard rows cannot see an over-abort. DEMONSTRATED (mutant MX survives)

- `a_finding_that_ends_as_a_defect_aborts` (`finish.rs:2235`) asserts only defect ending ⇒ `Aborts`. Nothing asserts a recourse or `NOT_YET` ending ⇒ typed. That is why MAJOR-1 and MAJOR-2 pass CI.
- Mutant MX turns three in-band arms (`CensusUndecidable{ThinInBand}`, `NoDihedralArm{Zero}`, `SeamRegionCoverUnresolved`) into `Err(Aborts)`. `standing_tests` and `gate_standing_rows` stay **green, 5/5**.
- Two more holes:
  - It matches `KERNEL_OR_FILE_DEFECT_ENDING` only, not `KERNEL_DEFECT_ENDING` ("this is a kernel defect; report it"); 7 samples end in the latter.
  - Its `defects > 20` floor is a count, not a check of anything.
- Claim 1's own wording, "none aborts while its sentence offers a move", is false on 301 samples. Most of the 217 "Recourse" ones are definite findings whose ending offers a move by design (`RingMeetsRing`, `UnrecordedContact`, …), so a converse row needs an exemption list. But the 84 `NOT_YET` ones need none.

### MINOR-1: the mixed rule's answer depends on the order of the findings. DEMONSTRATED

- `NotFinished::refusal` (`finish.rs:1315`) keeps the *first* in-band finding. Two in-band ties with margins 1.8e-9 and 1.1e-9 give `Margin(1.8e-9)` in one order and `Margin(1.1e-9)` in the other.
- The rendered recourse "tighten the tolerance below 1.8e-10 m" does not clear the 1.1e-9 finding. The method's doc says the opposite: "so the recourse offered is one that can clear every finding".
- A ladder's "first" is its climb order; a gate's is arena order.
- `a_definite_finding_beside_in_band_ones_aborts` checks abort only, which is order-free (early return). It cannot see this.

### MINOR-2: at the band edge itself the union answers by operand order. DEMONSTRATED

- One cap at `d = √(2Kε)` = 1.41421e-4: **`A ∪ B` builds and `B ∪ A` refuses** `ResultInvalid` (2 `Narrow(InBand)` findings, not 4). `B ∖ A` refuses; the other three build.
- At 0.99 and 0.999 × the edge, all three keepers refuse alike. At 1.001, 1.01 and 1.1 × the edge, all six build.
- The re-pin's doc says "each operation answers alike in either operand order". Its offsets jump from `1·√escalate` (1e-4) to `2·√escalate` (2e-4), so the edge is never read.
- It is a boundary point (the lune's `d²/2` is exactly `Kε`). A rounding-level order split there is likely a known class, but it is unrecorded.

### MINOR-3: `ShellRoleUndecided`'s typed arms disagree with their own endings. DEMONSTRATED for `Escalated`, BY-INSPECTION for the rest

- `ShellClassifyError::recourse` (`crates/topo/src/props.rs:6872`) gives the volume arms the defect ending "for the volume, whose sign is certified by its enclosure alone": `Escalated`, `ZeroVolume`, `Props`, `Band`, `Ray`.
- Rendered at rest, `ShellRoleUndecided{Escalated(1.8e-9)}` ends "Recourse: loosen the tolerance, as a last resort; this refusal may indicate a kernel bug" (`Unsettled`'s lever). Its standing is `Margin`, whose recourse is "tighten the tolerance below …", the opposite lever.
- `ZeroVolume` → `InBand` is likewise unsampled. Only `Straddles` has a sample, so the agreement row never reads these seven arms.

### MINOR-4: the measurement is stale at the frozen head, and its sweep list misses a file. DEMONSTRATED

- On the frozen head, the gate log shows typed gate refusals the PR's moves table does not list:
  - `bisector_nodes::a_single_cap_just_past_the_band_builds_as_the_parting_leaves_it`: 12, all `Narrow(InBand)`, `Margin`;
  - `a_lune_on_a_cap_reads_at_its_width`: 18, 9 `Narrow(Zero)` `Limit` and 9 `Narrow(InBand)` `Margin`;
  - `a_rim_near_a_node…`: 15, not 12.
- All are in band or Zero-unbuilt, so **no unlisted class moved**. The table and its "24 refusals, 5 tests" are pre-8281.
- `crates/sweep/tests/a_lune_on_a_cap_reads_at_its_width.rs` matches `ResultInvalid` and is absent from the PR's 42-file sweep list.

### NOTE-1: the re-pin pins kind, not class

- The lune arm (`crates/sweep/tests/bisector_nodes.rs:768-776`) asserts `Refused(ResultInvalid)` per cell. The global no-fault check (`:750`) asserts `refusal().is_ok()`. Neither says whether a refusal is row 1 or row 2.
- A regression that swapped `Margin` and `Limit` stays green.
- The row's doc says the lune is "in band, and the result's gate refuses it typed, as the operands' ill-conditioning". At 4 of its 5 pinned offsets (15 and 40 zeros, 0.03 and 0.3·√escalate) it reads `Narrow(Zero)`: row 2, unbuilt. Only `1·√escalate` reads in band.

### NOTE-2: `Limit` spells row 2 against DESIGN's own words

- `docs/DESIGN.md:2311`: "Row 2 is `Refusal::Unbuilt`; `Limit` is a row-1(b) limit no tolerance moves, ending on its own lever."
- The code's `Refusal::Limit::recourse()` is `NOT_YET`, row 2's ending, and the PR follows the code. That is pre-existing and filed (`work/onecopy/row-2-is-a-typed-standing-in-code.md`).
- But it means the mixed rule cannot tell a row-2 finding from a 1(b) limit, and the brief's "row 2 (and limit) ranks before row 1" ranks two DESIGN rows as one.

### NOTE-3: the Python and kind surfaces cannot see the split

- `pncad-py` exposes only `result_invalid` (`crates/pncad-py/src/tags.rs:1708`). No reader in `editor-core`, `pncad-py` or `viewer` calls `BooleanError::refusal`.
- The PR's typed-versus-fault split is therefore invisible to every caller outside the Rust API. Design final A had "Definite findings stay `ResultInvalid`, a fault", a kind-level split; the brief left the choice to the PR.

### NOTE-4: claim-9 arms with no gate witness

`ApproxCertification/Meter` ends in a sized tolerance lever, as do `MergeUndecidedAtRest` arms other than `Escalated`, `SessionBoxUncovered(not described)` and `CensusUndecidable{MayOverlap}`'s `NOT_YET` arms. They stay `Aborts`. No gate witness was found for any of them (below).

## Claims to falsify

1. **Standing never contradicts ending. FALSIFIED** (sure).
   - The row reads only samples. Every one of the 115 variants has at least one sample (`comm` of the method's arms against the sample names). Payload arms with no sample:
     - `ShellRoleUndecided`: all but `Straddles`, so 8 arms, among them every typed one;
     - `OrientationUndecided{Pair, Ray}`;
     - `ChartSingularityUndecided` and `JoinUndecidedAtRest`: one sample each, so most of `Undecided`'s and `JoinReading`'s arms;
     - `MixedDihedral` past first order; `NoDihedralArm{Negative}`;
     - `CensusEscalated` span-precision;
     - most `MergeCoplanarError` arms.
   - `ContainError::Uncrossable` **has** a sample, contrary to the PR. Its standing and ending disagree (`Aborts` / `NOT_YET`).
   - Typed-with-defect-ending: none among the samples. Among the unsampled arms, see MINOR-3 for a lever mismatch.
   - Aborts-while-offering-a-move: MAJOR-1, MAJOR-2, MAJOR-3.
2. **Every typed standing is truly in band or unbuilt. FALSIFIED in part** (likely).
   - `Limit` holding non-row-2 readings: `ContactLane/Escalated` (in band); the three `Exhausted` arms (`Unsettled`).
   - `Margin` vs `KERNEL_LIMIT`: `ShellRoleUndecided{Escalated}`.
   - The `incidence_read() == Undecided(c)` route itself is right. Its fall-through is the bug (MAJOR-1).
   - Hold on inspection:
     - `CensusEscalated` split by `is_span_precision`;
     - `MixedDihedral` first order → `InBand` (ending "move … clearly creased or clearly smooth");
     - `NoDihedralArm{Zero}` → `InBand`;
     - `SeamRegionCoverUnresolved` → `InBand` ("validate at a finer tolerance").
   - No typed finding found that a lane ran and found wrong.
3. **The tie's causes. HOLDS** (likely).
   - `Narrow(InBand(c))` → `Margin(c)`, `Narrow(Zero)` → `Limit`, `CurveAlike` → `Limit`.
   - Both finals: B: "A Zero on a door's result is an act not built yet (row 2)". A: "`Unbuilt` where the reading is Zero".
   - 5113's clause refuses in band "at the reading or at the result's finished-body gate". A Zero is the band saying the two cannot be told apart. The construction has no act that reads a lune that narrow as one edge, so row 2 is right and `Aborts` would call a built-as-designed result a fault.
   - `CurveAlike` at the gate is two *arcs* along one ray. `tied_vertex.rs:38-43` and `settle` (`:461-470`) send two lines to the census's collinear lane, and say "it has no lane for two overlapping arcs". So it is a lane not built, row 2, not a construction that certified wrongly. Design A's "stays with the coincidence route" is that same missing lane.
   - The cause's data suffices. But the tie's standing is spelled in three arms of the method: `finish.rs` top (`InBand`/`Narrow(InBand)`), middle (`Narrow(Zero)`/`CurveAlike`), and `TieRefused::Unread` through the definite list's `TiedVertexUnread { .. }`. No `TieRefused::refusal` sits beside the type.
   - Edge (unsure): `curve_alike` (`tied_vertex.rs:191-199`) returns `true` where the larger curvature does not read `Positive`, which a poisoned curvature would also do. Such a tie stands `Limit`.
4. **Mixed-findings rule. FALSIFIED on order** (sure; MINOR-1).
   - Abort is order-free; the empty list is unrepresentable (`NotFinished::new` asserts); a list of one is the finding's own standing.
   - Ranking: `Limit` before in band is the ladder's rule. With MAJOR-2's mis-`Limit`ed arms it can hide a margin the caller could act on. Renders `NOT_YET`.
5. **One variant, derived standing. HOLDS** (likely).
   - The `[unrepresentable]` argument is sound: the findings are the cause.
   - Readers of `ResultInvalid`: `kind()` (unchanged); the `pncad-py` tag; the editor-core test files; `boolean/site.rs:411` (a match, no standing); `refused_face_kind` (`ops.rs:6874`).
   - None needs to tell typed from fault today. NOTE-3 for the cost.
6. **No caller moved silently. HOLDS** (likely).
   - `grep '\.refusal()'` over `editor-core`, `pncad-py`, `viewer`, `sweep/src`: no `BooleanError` reader. `nary.rs` reads no standing, so the fold's control flow is unchanged.
   - The readers named in `BooleanError::refusal`'s doc are reduction ladders. I did not trace each to rule out a nested gate.
   - Stale doc: "`Aborts` for … a payload no ladder reads, which is not split by cause" (`boolean/mod.rs:5456`).
7. **The measurement. HOLDS in substance, stale in detail** (MINOR-4).
   - Re-ran every `bisector_nodes` row: 25 pass, 1 red (`the_near_node_poses_at_the_witness_band`, as the PR says).
   - Re-ran `a_touch_on_a_glued_tangent_line…` (7 pass) and topo `standing_tests` + `gate_standing_rows` (5 pass).
   - The probe sees all four gate sites.
   - The three of the PR's five reds I reached fail on placement or kind messages that read no standing, so this unit cannot move them. Not re-run on main.
8. **The re-pin. HOLDS below the edge, FALSIFIED at it** (MINOR-2).
   - 15, 30 000 (`Narrow(Zero)`) and 50 000 zeros (`Narrow(InBand)`): `[refuse, refuse, build, build, build, refuse]`.
   - The count `lunes == 5` does prove the five offsets entered the arm.
   - From 4.5 to 8 zeros all six cells escalate, so the `k > 7.5` guard hides no refusal.
   - The helpers can fail: they compare `Answer` by kind. They cannot fail on class (NOTE-1).
   - `an_edge_near_a_node…` asserts the lune refuses narrower than the zero, which is what the design answers. It passes, with 12 `Narrow(Zero)` gate refusals.
9. **"Left `Aborts` though not definite". One reachable** (MAJOR-1's certificate arm is the same shape and has a witness). The listed six have none (NOTE-4).
10. **The seam. FALSIFIED** (sure).
    - "Exhaustive with no catch-all arm" (`finish.rs:1748`) holds at the variant level only. Payload-level catch-alls compile a new arm to `Aborts` silently:
      - `TiedVertexUnread { .. }`, `MixedDihedral { .. }`, `NoDihedralArm { .. }` in the definite list after guarded arms;
      - `MergeUndecidedAtRest`'s `_` (`:1793`);
      - the incidence `_` (`:1833`);
      - `mass_props_refusal`'s `_` (`:2013`), which has already swallowed three row-2 arms.
    - The row-2 spelling is said once in the method's doc and is findable.
    - The doc does not tell a stranger the one thing that went wrong here: delegate to the payload's own standing where it has one.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 in part: `finish.rs` read from `NotFinished` (`:1239`) to the end. Not the whole 2 250 lines.

- **S1 (Q1). `chart_singularity::Undecided::refusal` is a hand copy of `Unread::refusal`.**
  - `crates/geom-brep/src/chart_singularity.rs:432` against `:388`.
  - Its doc says it is "its reading's standing (`Unread::refusal`)", but it re-spells the arms instead of mapping to `Unread`. `Undecided::cause` (`:455`) is a third spelling of the same grouping.
  - A fresh copy minted by a lane closing duplication. *sure*
- **S2 (Q1). `WedgeCheck::refusal` re-spells the split `WedgeCheck::ending` makes.**
  - `crates/topo/src/validate.rs:3102` against `:3115`: `Sign`/`MaterialSide` against the rest. The doc ("as its ending reads it") is the reconciling comment Q2 describes.
  - Nothing ties the two matches together. *likely*
- **S3 (Q1). `JoinUndecided::refusal` restates the grouping in `JoinUndecided::diag` eighteen lines above.**
  - `crates/topo/src/boolean/edge_join.rs:273` against `:255`.
  - Moving the table out of `BooleanError::refusal` was right, but it landed as a second match rather than on top of `diag()`. *likely*
- **S4 (Q1). `NotFinished::refusal` hand-rolls `Evidence::keep_or_abort`.**
  - `finish.rs:1318-1325` against `crates/geom-core/src/ladder.rs:1070`, which exists for exactly "a refusal that may abort … outside a climb". *sure*
- **S5 (Q1, class). The finding table is a second table beside five payload tables.**
  - `IncidenceRead::is_definite`, `ChartRegionError::refusal`, `EdgeTangentUnread::refusal`, `MeetUnread::refusal`, `ContainError::refusal` (via `contain_refusal`, `finish.rs:1981`, which re-spells which arms delegate).
  - Every one of them disagrees with the gate somewhere (MAJOR-1, MAJOR-2). Where else to look: every `*_refusal` helper and every guarded arm in `ValidationError::refusal`.
  - The class is "a finding's standing re-derived from its payload's variants instead of asked of the payload". *sure*
- **S6 (Q2). The invalid-margin post-pass overrides every arm silently.**
  - `finish.rs:1949` turns any `Margin` with an invalid margin into `Aborts` after the match, including delegated payload standings. A reader of an arm that says `Ok(Refusal::Margin(..))` cannot see it may abort.
  - It also makes `JoinUndecided::refusal`'s doc false: "at a door and at rest alike". At a door `Kept::of` keeps an invalid margin `Blocked`; at rest it aborts. *likely*
- **S7 (Q3). `a_finding_that_ends_as_a_defect_aborts` cannot go red on the failure that matters** (MAJOR-3). Its floor `defects > 20` is a count that cannot fail as the table degrades. *sure*
- **S8 (Q3). `a_gate_refusal_in_band_refuses_typed` (`finish.rs:2188`) uses two identical in-band findings.**
  - The one input shape under which the first-kept order cannot show (MINOR-1). *sure*
- **S9 (Q5). `BooleanError::refusal`'s doc still describes the old world.**
  - "A variant raised only after the reduction (the join's output stage, the finish and the gates) reaches none of them". And `# Errors`: "a payload no ladder reads, which is not split by cause" (`boolean/mod.rs:5444-5456`).
  - `ResultInvalid` is now split by cause, and `ToolFuseRefused::Step` can carry it. *likely*
- **S10 (Q7). The method's correctness depends on arm order.**
  - `TiedVertexUnread` is matched in three places (`finish.rs:1767`, `:1837`, `:1893`), `MixedDihedral` and `NoDihedralArm` in two each. The last of each is an unguarded catch-all in a ~80-line or-pattern.
  - Moving the definite list above the guarded arms compiles and changes every tie's standing. A per-payload `refusal()` would not have that shape. *likely*
- **S11 (Q4). The split door's gate holds the same findings and has no standing.**
  - `SplitFinishError::ResultInvalid { side, errors }` (`crates/topo/src/splitting/mod.rs:1448`, `:1454`) is a `Vec` that can be empty (`splitting/finish.rs:1362` renders `[]` with the defect ending), not a `NotFinished`.
  - Its failing row in this run, `an_aimed_ray_from_far…`, holds an in-band `Pcurve{Certify{Escalated}}`.
  - The PR scoped it out. But the invariant this PR establishes was not swept to the sibling door that shares the findings type. *likely*
- **S12 (Q6). Two deviations disclosed without a schedule.**
  - "Left `Aborts` though not definite … Splitting them is the first reader's" (PR body) has no work item.
  - The sample-less `ContainError::Uncrossable` "guard no row reds" is said in the PR body only, and is in fact wrong (the sample exists).
  - The P2 for item 3 (operand cells) is filed, which is right. *sure*
- **S13 (Q6). The measurement claim has no guard and is already stale** (MINOR-4).
  - "24 moved, none in topo" is a number nothing re-takes. The probe lives on an unmerged branch.
  - A register, or an at-claim "unguardable because …", is owed. *likely*
- **S14 (Q2). `mass_props_refusal`'s doc promises a rule its body does not keep.**
  - "a face … whose measurement lane is not built is unbuilt" (`finish.rs:1997`). The body names two such arms and the `_` takes three more (MAJOR-2). *sure*
- **S15 (Q1, off-target). `a_lune_on_a_cap_reads_at_its_width.rs:27` re-declares `rod(z0, z1)` from `bisector_nodes.rs:194`.** It came with 8281, not this PR. *unsure* that the two are meant to stay one.
- **S16 (Q7). `NotFinished::refusal`'s `Ranked::Neither => unreachable!` duplicates the non-empty invariant `NotFinished::new` already asserts.** Harmless; a type (a non-empty vec) would make both go away. *unsure*

## Runs

- topo lib probes (standing dump, payload compare, order, shell-role): pass, outputs as quoted.
- Mutant MX on topo `standing_tests` + `gate_standing_rows`: 5/5 green (survives).
- sweep, files matching `ResultInvalid`, slow set, frozen head + probe: part 1 ran 91 of 175 tests, 88 pass and 3 red:
  - `an_aimed_ray…::the_seam_split_census_reads_no_side_inside_out`;
  - `bisector_nodes::the_near_node_poses_at_the_witness_band`;
  - `cylinder_sphere_frame::a_ball_across_a_cylinder_wall_r_0_1_across_the_rim`.
  - All three are on the PR's list of main's reds.
  - Gate log: 97 gate refusals, 30 `Aborts`, 35 `Limit`, 32 `Margin`.
  - Part 2 (the other 84) was stopped, time-boxed, after 33 passes and no red. The 51 not run are mostly `cylinder_sphere_frame`'s slow rows, each over 1 000 s in the dev profile on 4 cores. Its gate log: 6 refusals, all `face_face_touch` `ContactContradicted`, `Aborts`, definite.
  - Of the 30 `Aborts` in part 1:
    - 6 are MAJOR-1's in-band `Pcurve{Certify{Escalated}}`;
    - 6 are `band_apart`'s `IntervalNotForward` and 7 are `VolumeUncomputable{SphereLoop | ConeLoop}`, all with defect endings;
    - 11 are contact contradictions or stale declarations, definite.
- topo, `nextest -p topo`, frozen head + probe: stopped, time-boxed, at 3 782 of 5 042 tests. 6 reds, every one on the PR's list of main's reds:
  - `offer_rows::every_offered_tolerance_passes_just_below_it`;
  - `square_search::the_square_wall_arm_agrees_with_the_traced_section`;
  - `euler::…a_fan_mev_rebases…`, `face_normal::…no_source_file_folds_the_bit_by_hand`, `live::…production_reads_an_edges_curve_only_through_the_view`, `lift_agreement_rows::no_file_outside_the_mint_pins_a_chart_branch`.
  - Its gate log: 14 refusals, all `Aborts`, every finding definite with a defect ending (`Pcurve{Unminted | LoopNotClosed | LoopDiscontinuity}`, `ScaffoldAtRest`, `LaminaWedge`, `NegativeVolume`, `JoinableVertexAtRest`, `DescriptionNotAdjacent`/`PlanarFaceResidual`). This agrees with the PR's "0 moved in topo".
- One-cap offset probe: as in MINOR-2 and claim 8.
- Not done: the tour walk, a re-run of the five reds on main, the editor-core files.
