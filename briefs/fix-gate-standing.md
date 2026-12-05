# EMBEDCORNER: gate-standing (PR 8269) fix pass, the adjudicated union of both reviews

The two reviews of the frozen head `6b33da0ab0` are:
- `review/gate-standing.md` on `origin/embedcorner/review-gate-standing-1` (`5fd6dc38ec`);
- the same file on `origin/embedcorner/review-gate-standing-2` (`54df674176`).

Read both in full. Both say NOT-MERGEABLE-AS-IS, and they agree on the major finding independently. Below, "R1" and "R2" cite them. Each finding is marked TAKEN, ARGUED DOWN, FILE or NO CHANGE.

The discipline is as before: `docs/prompts/implementer-discipline.md`, BY PATH, and both halves of the foreground rule. Bring main in first by merging.

## The one MAJOR (R1 M1 = R2 MAJOR-1, MAJOR-2, MAJOR-3): TAKEN

**The finding.** The table stands in-band and unbuilt findings as `Aborts`, and the guard row cannot see it.
- The witness is `band_apart_partners_on_a_steep_ellipse`. It makes 6 gate refusals whose only finding is an in-band `Pcurve{Certify{Escalated}}`, and each stands `Aborts`.
- About 100 of the 644 samples stand `Aborts` while their own sentence ends `NOT_YET` or in a sized tolerance lever.
- The PR's own premises for `ChartRegion → Aborts` and for "`Uncrossable` has no sample" are false.

**The fix in principle.** Ask the payload. Do not re-derive its standing from its variants.

1. **Delegate to every payload standing that exists**, and write no second table beside it:
   - `IncidenceRead::is_definite`, which reads `AtPose` as in band;
   - `PcurveCertifyError`'s own decision table (`decided` / `RefusedArm`) and the edge certificate's own, for the non-incidence arms;
   - `ChartRegionError::refusal`, `EdgeTangentUnread::refusal` and `MeetUnread::refusal` (they replace the wholesale `Limit` for `ContactLane` / `CurvedEdge` / `Meeting`);
   - `ContainError::refusal` (including `Uncrossable` and `Curved`);
   - `geom_brep::props::PropsError::refusal`. Widen its visibility, and retire `mass_props_refusal` (R1 m2 = R2 MAJOR-2, R2 S14).

   Where a payload's ladder standing is a *control*, the standing at rest follows the finding's own ending instead. Examples are `TouchUnread::{Curved, PendingFace}`, whose `Aborts` is "the one control a caller reads past", and `Kept::of` keeping an invalid margin `Blocked`. Say so at the site, once, as one rule.

2. **Where a payload has no standing, give it one beside its ending**, as `WedgeCheck` has.
   - Make the standing and the ending read **one** decision, not two matches kept in step by hand (R1 S3 = R2 S2). The same applies to `JoinUndecided::refusal` on top of `diag()` (R2 S3) and to `chart_singularity::Undecided::refusal` derived from `Unread::refusal` (R1 S1 = R2 S1).
   - `ValidationError::refusal` then delegates and decides only what is the finding's own (R1 S11, R2 S5, S10).
   - No payload-level catch-all (`_ =>`, or a `{ .. }` fall-through after guarded arms) may route an arm to `Aborts`, so that a new arm cannot compile silently into a fault (R1 m3 = R2 claim 10). Where a catch-all cannot be avoided, the doc says why.

3. **Make `a_finding_that_ends_as_a_defect_aborts` two-way** (R1 M1 = R2 MAJOR-3, S7).
   - A finding whose ending at rest is `NOT_YET` stands typed.
   - A finding whose ending is a sized tolerance lever, or "loosen the tolerance, as a last resort" (`KERNEL_LIMIT_RECOURSE`, which DESIGN calls "not a defect but a precision limit"), stands typed.
   - A finding whose ending is a defect ending stands `Aborts`. Read **both** defect constants (`KERNEL_OR_FILE_DEFECT_ENDING` and `KERNEL_DEFECT_ENDING`).
   - Definite findings whose ending offers a move by design are invalid input under row 1(a), such as `RingMeetsRing`, `UnrecordedContact` and `StaleContactDeclaration`. They are exempt **by name in one list beside the row**, each with its reason.
   - Replace the `defects > 20` floor with assertions that can fail.
   - Run mutant MX (R2: three in-band arms → `Aborts`) and R1's direction mutant; each must red the row.

4. **Samples for the unsampled payload arms**, so the row reads them (R1 claim 1 = R2 claim 1, R2 MINOR-3):
   - `ShellRoleUndecided` (all arms);
   - `OrientationUndecided{Pair, Ray}`;
   - `NoDihedralArm{Negative}`;
   - `MixedDihedral` past first order;
   - `ChartSingularityUndecided`'s and `JoinUndecidedAtRest`'s other arms;
   - span-precision `CensusEscalated`;
   - `MergeCoplanarError`'s arms.

   R2 MINOR-3 is demonstrated: `ShellRoleUndecided{Escalated}` stands `Margin` but ends "loosen … as a last resort". Make standing and ending agree, and say which of the two was wrong.

5. **The "left `Aborts` though not definite" list** (R1 claim 9, R2 NOTE-4 and S12). Once the delegation lands, re-list what is still `Aborts` though not definite. File one P3 row naming each such arm, so it is not "the first reader's" with no home.

**One call made here.** Several payloads offer `Unsettled` ("loosen as a last resort"): the three `Exhausted` arms, and `PinchCornerEscalated/MarginDiag`'s `KERNEL_LIMIT_RECOURSE`. These stand on the payload's own ladder standing, whatever `Refusal` arm that is. Do not invent a new mapping. If no `Refusal` arm fits a payload's `Unsettled`, stop and tell me, with the payload and its ending.

## MINORs

- **The mixed rule depends on the order of the findings** (R1 m1 = R2 MINOR-1, both demonstrated): TAKEN.
  - Make `NotFinished::refusal` order-free.
  - Among in-band margins, keep the binding one, the margin whose lever clears every finding.
  - Choose and argue an order-free rule for a `Margin` beside an `InBand`.
  - Use `Evidence::keep_or_abort` (R2 S4) if the rule fits it; if not, say why.
  - Add rows with distinct margins in both orders, and a `Margin` + `InBand` pair in both orders. Fix `a_gate_refusal_in_band_refuses_typed`'s two identical findings (R2 S8).
  - Correct the doc's "can clear every finding" if any case keeps it false.
- **k = 10 zeros, `d = Kε`** (R1 m4): FILE, P2, on embedcorner.
  - All six cells end `BooleanError::Join` with an in-band escalation ("margin 9.9999999e-9 lies inside the ambiguity band"), standing `Aborts`. That is pre-existing at the Join door, and the rim row's offsets skip it.
  - Run it on main first to confirm it is pre-existing, and put that in the row.
  - The rim row's doc must not claim "none ends in a kernel fault" across offsets it does not read. Either name the gap there, citing the row, or narrow the claim.
- **The band edge `√(2Kε)` answers by operand order** (R2 MINOR-2, demonstrated): FILE, P3.
  - `A ∪ B` builds and `B ∪ A` refuses with 2 findings, exactly at `d²/2 = Kε`. The row's doc says "alike in either operand order"; say that the edge itself is the filed exception.
- **`ShellRoleUndecided` lever mismatch** (R2 MINOR-3): TAKEN, under item 4.
- **The measurement is stale** (R1 claim 7 = R2 MINOR-4): TAKEN.
  - Re-take the table on the fix head with the probe: the sweep's `ResultInvalid` files, `a_lune_on_a_cap_reads_at_its_width.rs` included, and topo.
  - The fix will move more refusals typed, since the M1 witness should now be `Margin`. List every move with its finding and class.
  - The measurement has no guard; say in the body that it is unguarded and why (R2 S13).

## NOTEs and the rest

- **The re-pin pins kind, not class** (R1 S6 = R2 NOTE-1): TAKEN.
  - The rim row asserts each offset's standing: `Limit` (row 2) at the `Narrow(Zero)` offsets and `Margin` (row 1) where `Narrow(InBand)`.
  - Correct its doc: four of five pinned offsets are Zero, row 2, not "in band … the operands' ill-conditioning".
- **`curve_alike` returns true for two lines, and where the larger curvature is not read `Positive`** (R1 claim 3; R2 claim 3, edge).
  - The two-lines half is ARGUED DOWN: `settle` sends lines to the collinear lane before this (R2, `tied_vertex.rs:461-470`). Say so in `CurveAlike`'s doc.
  - The poisoned-curvature half is TAKEN as a check: an invalid curvature must not stand `Limit`. Make it abort, or show it cannot reach here.
- **Two Zeros, two rows** (`NoDihedralArm{Zero}` → `InBand`, `Narrow(Zero)` → `Limit`; R1 S5): TAKEN as one line at the site saying why they differ.
- **An enclosure margin straddling the band edge stays `Margin`** (R1 claim 2, unsure): check it against `ladder::in_band` and the delegated `ContainError` standing. Make them agree.
- **The tie's standing is spelled in three arms of the method** (R2 claim 3; R2 S10): TAKEN. Give `TieRefused` a `refusal()` beside the type, and delegate to it.
- **The invalid-margin post-pass overrides every arm silently** (R2 S6): TAKEN.
  - Fold it into the delegation, or state it once at the method's head.
  - Correct `JoinUndecided::refusal`'s "at a door and at rest alike".
- **`offer_key` decides "is this a fault?" by text** (R1 S2): TAKEN. Read `refusal()`. If the key must stay textual for a reason, say why and use the same constant as the agreement row.
- **`gate_standing_rows.rs` beside `standing_rows.rs`** (R1 S8): TAKEN. Make `ResultInvalid` a row in the existing class table, and move what else is needed beside it.
- **Stale docs** (R1 S10, R2 S9): TAKEN. `BooleanError::refusal`'s "a variant raised only after the reduction … reaches none", its `# Errors` "not split by cause", and the variant doc's list of classes, which needs row 2.
- **Design A against B** (R1 claim 5): TAKEN. The PR body says it chose designer B's one variant with a derived standing over A's kind-level split, and why.
- **The Python and kind surfaces cannot see the split** (R2 NOTE-3): NO CHANGE here. Say in the body that it is not exposed.
- **The split door's `SplitFinishError::ResultInvalid`** (R2 S11): FILE, P2.
  - It holds the same findings in a possibly empty `Vec` with no standing, and an in-band `Pcurve` witness fails there (`an_aimed_ray…`).
- **`Limit` spells row 2 against DESIGN's words** (R2 NOTE-2): NO CHANGE. It is filed on onecopy; cite it at the rule.
- **`StaleContactDeclaration`** (R1 claim 9): NO CHANGE. It is consistent; it goes in item 3's exemption list.
- **`rod` re-declared in `a_lune_on_a_cap_reads_at_its_width.rs`** (R2 S15): NO CHANGE. It is not this unit's.
- **`unreachable!` beside `NotFinished::new`'s assert** (R2 S16): NO CHANGE.

## When done

- Push.
- Fill a "Review response" section in the PR 8269 body: each finding above, with what was done and the commit.
- Report to the orchestrator with the head.

One of the reviewers will re-review the fix-pass head.
