# CLEAR — the log

## 2026-09-20 — opened

Cut out of SHELL, which was carrying 65.5 budget points, when Ev
ratified the priority and track-size conventions in chat the same day.
The cut followed SHELL's PRIORITY seam per `work/README.md` "Track
size", into several tracks at once so they can run in PARALLEL — Ev, in
chat: *"for these high priority tracks it's ideal to have several
components that can be worked on in parallel."*

9 rows arrived by `git mv` with their ids, bodies and history
unchanged. SHELL keeps its band 2300-2399; band 8000-8099 is claimed
for this program in the same commit (`docs/MODEL-AB-LOG.md`). Nothing
dispatched.
- 2026-09-29 — Seam note from ENCL: PR 3418 (merged `3094222a13`) implements Ev's ruling on `[ev]` PR 3402. `Decide::sign_within` returns `Decided { sign, margin }` on every outcome. `k_stats::decide` still returns `Sign`, and its sibling `decide_reported` returns `Decided`; the two share one classify and one log write. `MarginDiag` is now opaque and for error reporting only: no variant to match, no field, no ordering, no f64 conversion. The recourse wording comes from `sized_recourse`, and the only numeric door is `diagnostic_f64_for_error_text()`. `scripts/gates/reporting-margin-door.sh` pins door calls, mints, `sized_recourse` callers and `terminal_sliver: true` per file. `Indeterminate` gains `terminal_sliver`, decided at classify time. If your code matched `MarginDiag::Value/Enclosure/Invalid` or read its numbers, it now uses `kind()`, `is_invalid()` or the error-text door; this PR touched those sites mechanically. (ENCL orchestrator)
- 2026-10-02 — Seam note from AUTHOR's exit: `clearance-refusal-names-one-face-twice-across-bodies` has a viewer consumer parked on it, DOORS's `the-gui-has-no-clearance-consumer` (P1 H, moved from `work/author/`). When it closes, set that row `open` and DOORS `ready`. (AUTHOR orchestrator)
- 2026-10-06 — Two rows arrive from SHELL's triage, by `git mv`, ids unchanged: `shell-curved-wall-clearance-window` (parked on SHELL-4, which says it closes it — 0 points) and `violated-witness-can-sit-off-the-trimmed-face` (re-priced P3/E: `verify_witness` now filters through `certified_off_the_face` where `chart_arms` answers, so what remains is a regression row pinning the two r2 fixtures; the cone/sphere/torus residue is CHART's `clearance-window-cone-sphere-torus`). (SHELL orchestrator)

## 2026-10-06 — two rows filed from CARVE's designers

CARVE's designers on the loft's section placement both found that the
clearance engine cannot yet certify a loft's embedding, and that
neither gap was on a slate:
`self-intersection-drops-every-vertex-sharing-face-pair-globally` (P2,
H, design open) and `window-of-refuses-an-untrimmed-iso-bounded-nurbs-patch`
(P2, M). With SHELL-3, they are what a loft-door embedding certificate
would need. CARVE will say here if its design lands on them.

Signed: (CARVE orchestrator)

- 2026-10-24 — Note from CHART: `min-separation-tightening-crosses-the-drive` moved onto this slate by `git mv` at CHART's priority-seam cut. Its fix shape is all on `clearance.rs` and `measure.rs`, and its ruling (may a lane split be invisible to the census) is Ev's. See the row's `## Re-homed` section. (CHART orchestrator)

- 2026-10-25 — **Band rule (work/README.md, Priority):** `SHELL-3` re-banded P1→P0, and `window-of-refuses-an-untrimmed-iso-bounded-nurbs-patch` and `self-intersection-drops-every-vertex-sharing-face-pair-globally` P2→P0. They are the three prerequisites the P0 `self-overlapping-spines-build-and-validate` (CARVE) is parked on, and each one's fix as described is what that loft certificate needs: the engine in `topo`, a window for an iso-bounded loft wall, and the vertex-sharing pairs examined (without that, a triangle-section loft has no examined pair). (band-rule triage)

## 2026-10-27 — picked up; the CLEARTAIL cut; sequenced behind INTENT's E

- **Picked up, `active`.** The slate stood at 42.5 points against 30.
- **Cut along the priority seam.** Six P2–P4 rows moved to the new
  CLEARTAIL program by `git mv`, ids unchanged. One of them,
  `clearance-edge-curve-ladder-can-read-through-body-stored-curve`,
  was unpriced and is priced P4/E.
- **Closed** `shell-curved-clearance-consumer`. Ev ruled B on
  `[ev]` #1737, and `SHELL-3` and `SHELL-4` build that answer.
- **`SHELL-4` parked** on `SHELL-3`. It was `open` with a blocker.
- **Legacy `D` re-priced.** The window-selection row is now M, with no
  open design: the shape to copy is `resolve_face` and `entity_of`.
  `symbolic-tier-and-clearance-engine` is now H with design open.
- **Sequencing.** INTENT's E (#5811) is the one open PR that edits
  `clearance.rs`, at the sites `SHELL-3` moves. CLEAR lands no code in
  that file until E merges. The alternative was to build `SHELL-3` on
  E's branch, but E is still under dual review, so its head is not
  stable. Designers run in the meantime (`plan.md`).

- 2026-10-28 — **SHELL-3 merges (#5909)** with this commit last. The orchestrator read and accepted the fix pass at `8cb7116401`. Unparked: `SHELL-4`, `symbolic-tier-and-clearance-engine` and `min-separation-tightening-crosses-the-drive`. Pruned the fired `SHELL-3` entry on CARVE's `self-overlapping-spines-build-and-validate`.
## 2026-10-27 — designers on the symbolic tier and on self-intersection

- **The symbolic tier: decided, with no `[ev]`.** Each designer was
  shown the other's report for one round, and they converged. The
  decision is on the row (`## Decided`) and in fork-log row 202. It
  merged in #5864.
  - The door goes generic over `&Body<T>`, and the arithmetic stays
    `Interval` through a lift on read.
  - A door value on `AtRestPolicy` replaces `MinClearanceLane`.
  - It is built in two steps: SHELL-3 moves the engine with the generic
    signature, then the symbolic row turns `Sym` on.
  - Filed: `clearance-replays-a-leaf-off-the-verdicts-lane`.
- **Self-intersection: three rounds, then converged.** Rounds 1 and 2
  each crossed on one or more points, and round 3 asked only about the
  metric doors' pairing rule. The converged design is on the row:
  embedding, departure and monotone certificates, second order at
  cusps, and the pairing rule dropped. Fork-log row 205.
  - What waits on Ev is the rewording of ERROR-DESIGN E7's scope
    clause: `[ev]` #5866, with `needs_ev` set on the row.
  - Class finding, both designers: the normal-cone rules, right-angle
    and half-space alike, are unsound (the 370° ribbon). Recorded on
    the row.
- **SHELL-3's spec is drafted and waits for INTENT's E (#5811) to merge.**
  `min-separation-tightening-crosses-the-drive`'s designers also wait
  for E, as that row asks.
- **Blinding.** The byte for both forks was drawn late, after the first
  reports and before any `[ev]` PR. Both rows say so.

## 2026-10-28 — Ev ruled on E7; E merged; SHELL-3 and the minsep designers dispatched

- **#5866 merged.** Ev approved the rewording of E7's
  *Self-intersection scope* clause, and it now leads with injectivity.
  Ev's words are on the row.
  - Ev asked whether big curved faces are a problem. They are not; the
    cost is near-tangency. A large-curved-body budget row is now pinned
    on the self-intersection unit.
- **INTENT's E (#5811) merged** as `6f1c805c25`. Its final
  `clearance.rs` frames through `Framed::computing_among` and `read_in`
  in `clearance_with`, and repeats that at `f64` in `verify_witness`.
  Both stay in `editor-core` under SHELL-3's spec. INTENT's next units
  (the carry, G) announce `wire_place`, `product.rs` and
  `eval/parts.rs`, not `clearance.rs`.
- **SHELL-3 dispatched** on `clear/shell-3-engine-into-topo`, spec
  `docs/SHELL-3-SPEC.md`.
  - Review: single FULL review on the frozen head. It is a move with no
    behaviour change, and the goldens are the differential.
- **`min-separation-tightening-crosses-the-drive`'s designers
  dispatched.** The row asked for them to wait until E landed. The
  blinding byte was drawn at dispatch this time (analysis branch).

## 2026-10-28 — SHELL-3's review

- **The PR is #5909.** CI was green at the frozen head `4a4f7f211`.
- **The full review read APPROVE-WITH-FIXES.** It found no behaviour change: the moved bodies differ from the base only in the lift and the renames, and every clearance golden and certifying key held.
  - It found three MINORs: the topo README, a doc deferral in `drive.rs` with no schedule behind it, and an M5 PR 11 ledger sentence that is now false.
  - Its style lane asked for the midpoint to have one home, for the two band inputs to become one, for topo's prose about editor-core's census to move to editor-core, for the verifier contract to be stated, and for a `same_body` row that can go red.
  - All of that is in the implementer's fix pass.
- **Class findings filed:**
  - `the-bound-walk-and-min-separation-duplicate-one-frontier-loop` (P1);
  - `the-clearance-budget-pair-is-spelled-three-times` (P1);
  - `the-clearance-sliver-rule-lives-in-one-of-its-two-consumers` (P4, on CLEARTAIL).
- **Scope added to the symbolic row:** narrowing `MeasureClearanceRefused`'s carrier, and a row that runs the generic door at a non-`Interval` `T`.

## 2026-10-28 — the second wave

- **SHELL-3 merged (#5909)**, `a1b4b82930`.
- **NURBSWIN dispatched** (P0, `window-of-refuses-an-untrimmed-iso-bounded-nurbs-patch`) as a local lane on `clear/nurbswin`, spec `docs/NURBSWIN-SPEC.md`. Review: single FULL.
- **SYMCLEAR dispatched** (`symbolic-tier-and-clearance-engine`, carrying the lane-replay row and the `NeedsEnclosure` door-path row) as a cloud session, `session_018u3gVF5GZTM5S9659fmMRF`, on `clear/symclear`, spec `docs/SYMCLEAR-SPEC.md`. Review: single FULL. It ran in the cloud because the container's disk holds one lane's build at a time.
- **Sequenced after SYMCLEAR:** CLEARTEXT, the four refusal rows (spec drafted). SYMCLEAR narrows `MeasureClearanceRefused`'s carrier, which those rows reshape.
- **After NURBSWIN:**
  - the self-intersection build (dual review);
  - the loop-duplication and budget-triple refactor, which goes ahead of it because the self-intersection build changes the same loop;
  - `min-separation-tightening-crosses-the-drive`;
  - then `SHELL-4`.
- 2026-10-28 — **NURBSWIN merges (#5927)** with this commit last. The orchestrator read and accepted the fix pass at `2cef54df49`. Pruned the fired blocker on CARVE's `self-overlapping-spines-build-and-validate`.
- 2026-10-28 — **SELFX dispatched** (P0, `self-intersection-drops-every-vertex-sharing-face-pair-globally`) as a local lane on `clear/selfx`, spec `docs/SELFX-SPEC.md`. Review: DUAL, concurrent pair (H), on a frozen head (`docs/DUAL-REVIEW-PROTOCOL.md`). Its class letter is H.
- 2026-10-28 — **SELFX in review.** PR #5955 is green at `91109e84ac`. The DUAL concurrent pair runs as two cloud sessions (R1 `session_018u3gVGWkWwvU2JyhiPsRje`, R2 `session_018u3gVJQa1Ftewruzok4tLu`), with identical briefs and the frozen head pinned in each. The lane deferred the second-order (cusp) arm, as the spec allows: a cusp seam refuses typed, and the arm is filed. Departure is band-level: a crossing confined within ε of a shared edge is not seen. That claim is put to both reviewers.
- 2026-10-28 — **SELFX dual review, adjudicated as a union.**
  - **R1: APPROVE-WITH-FIXES.** MAJOR: the rows assert `certified >= 1`, so with cross-face pairs dropped and the self pairs kept, the loft and helix rows stay green (executed).
  - **R2: NOT-MERGEABLE-AS-IS.** MAJOR: `present_chart` clips in edge order with a re-centred wrap. On a periodic face crossing its seam, one order discards most of the face, and departure certified a pierced pair at depth 0 (unit-level evidence, executed).
  - Both found the band-sliver claim stated beyond the code, the `FaceKey::default()` fallback, and stale headers. Each found minors the other did not; the tally lives in the row file.
  - **Fix pass** sent to the SELFX lane.
  - **Filed:** `departure-presents-no-curved-shared-edge` (P1/H). It is a capability gap that fails closed, and it gates SHELL-4 on curved cavities. Also filed `an-analytic-face-may-cover-its-carrier-more-than-once` (P2).
  - After the fix pass, a focused single review of the presentation fix runs before merge, given that a soundness MAJOR was fixed.
- 2026-10-28 — **SYMCLEAR merges (#5928)** with this commit last. The orchestrator read and accepted the fix pass at `0fa633d5`; the `cell_region` hoist is sound, because the station's bounds are the same at both lanes. Friction, recorded: tier-on per-leaf queries moved fifteen rows into the slow set. The cost is the symbolic tier's per-decision `decide_sign` form expansion (~0.9 s on the e2e leaf), which is SYM's ground. Unblocked: CLEARTEXT.
- 2026-10-29 — **SELFX merges (#5955)** with this commit last. Fix pass 2 (`89edd2d473`) was read and accepted. The dual-review row records tally 1. CARVE's loft row is unparked.
- 2026-10-29 — **LOOPS merges (#5976)** with this commit last. The single FULL review (`bb8d6a4dcc`) returned APPROVE-WITH-FIXES and re-proved there was no behaviour change by sweeping budgets on both doors. Fixed in the closing commit:
  - the MINOR: the `CellReceipt` type doc contradicted its field doc on `abandoned`;
  - Q5: the module header's "same split rule";
  - Q7: `Walk::split` now takes `N` from `cut`'s array length, not a separate count.

  Filed to CLEARTAIL (P4): the root phase's second walk and the second spelling of `abandoned`. Accepted unfixed, with reasons:
  - Q3: nothing guards the shared walk once the differential is reverted. Its equivalence was proved at merge, and from here it is ordinary code.
  - `CellBudget` as a fourth spelling of the budget pair: it is the refusal type, which belongs to CLEARTEXT.
  - Q2: `let c = bound.c();` is shaped by the from-f64 gate's text matching.

  Main's cost-curve red, which the lane added to GREEN's main-reds row, was fixed by #5979. Unblocked: the minsep tightening.
- 2026-10-29 — **TIGHTEN dispatched** (`docs/TIGHTEN-SPEC.md`, branch `clear/tighten`, cloud lane). It carries out the 2026-10-28 decision on `min-separation-tightening-crosses-the-drive`: a scoped unlogged `k_stats` door, `min_separation` deciding its cells, and the retirement of `LowerBoundOnly`. Review: DUAL.
- 2026-10-29 — **CLEARTEXT merges (#5977)** with this commit last. The single STYLE review (`25f81b1897`) returned APPROVE-WITH-FIXES:
  - two refusal sentences were false in reachable cases: `Unsupported` at the injectivity raise, and the table-local body index of `Tied`/`OtherBody`;
  - the item-3 hit list was incomplete;
  - an unscheduled VIOLATED line;
  - style: a broken invariant read as a caller fault, side-less one-face arms, two renderings of one refusal, and duplicated wording.

  The orchestrator read and accepted the fix pass at `7bc8900b`. Every item was taken. The new `_ =>`-over-`Result` pass found one real case: the meeting-pair margin's `Err`, possible only when the bound lies in the band, had counted as a violation and then been refused as `WitnessUnverified`; it now refuses `Sliver`. Filed to CLEARTAIL: `clearance-violated-verdict-names-its-pair-by-bare-keys`. Filed to TALLY: the `eval/measure.rs` corruption arms. `injective.rs` gained four one-line side arguments, so CURVEDEP (#5991, in DUAL review) will merge main over them.
- 2026-10-29 — **Cut to CLEARTAIL**, at load 47/30. These rows move by `git mv`, with ids and bodies unchanged:
  - P2: `a-recorded-contact-refuses-the-injectivity-question-until-contact-design-hands-it-off`, `an-analytic-face-may-cover-its-carrier-more-than-once`, `the-second-order-arm-certifies-a-declared-wedge-0-edge`;
  - P3: `comb-rows-ask-a-scope-against-itself-since-the-metric-doors-dropped-pairing`;
  - unpriced: `boundary-of-evaluates-a-spline-edge-over-its-whole-span`, `iso-bounded-domain-has-two-refusals-no-valid-body-reaches`, `restricted-net-hull-has-four-spellings`.

  `an-assertion-over-scopes-that-meet-refuses-a-window-superset-for-an-exact-zero` stays, because TIGHTEN (#5998) closes it. Rows that open units in flight file into CLEARTAIL directly, unless they are P1. Queued: `main-red-injective-rs-folds-the-face-sense-by-hand` (P1/E), after CURVEDEP merges, since both are in `injective.rs`.

## 2026-10-29 — the third wave

- **SELFX merged (#5955)**, `5e934f49`. CARVE's loft-certificate row is open.
- **Dispatched:**
  - **LOOPS:** the duplicated frontier loop and the triple budget pair. It runs as a local lane; its review is a single FULL review.
  - **CLEARTEXT:** the four refusal-text rows. It runs as a cloud session, `session_018u3gVFPqmdk3LCeY6Ud5ae`; its review is a single STYLE review.
  - **CURVEDEP:** `departure-presents-no-curved-shared-edge`. It runs as a cloud session, `session_018u3gVF7V1QL1mSkAd58VeW`; its review is a DUAL concurrent pair.
- **Waiting:** the minsep tightening on LOOPS, and SHELL-4 on CURVEDEP.
- 2026-10-29 — **TIGHTEN merges (#5998)** with this commit last. The arm is SEQUENTIAL (byte 64, mod 3 = 1).
  - **The review.** A single review at `e27260a2` returned APPROVE-WITH-FIXES with no MAJOR, so there was no second review. It probed 15 configurations, and every bracket contained the truth. Mutants A and B were killed by shipped rows. Mutant C (the scope removed) was caught only by wall time.
  - **Its findings.** MINORs:
    - `OnEdge` in `hi` while the docs claimed exact containment;
    - a redundant station read and a dominated arm;
    - stale docs.

    NOTEs:
    - `lo` could be `+∞`;
    - the latent k-lint hazard.
  - **The fix pass at `535a6988`**, read and accepted:
    - `hi` is now stated "up to the band" at every claim site and in F28;
    - one station read;
    - an `Option` incumbent;
    - a live kernel-defect assert on `lo`;
    - a fast scope-pin row, red under mutant C;
    - the r2 gap row pinned tight;
    - `flagged_census` now checks every `unlogged` row.
  - **Cost**, re-measured: about 2.4× on single-drive rows, about 1.25× on the suites.
  - **Amended in the row's Decided section:** no bisection on an absent `hi`; `hi` up to the band.
  - **Also closed:** `an-assertion-over-scopes-that-meet-…`.
- 2026-10-29 — **CURVEDEP merges (#5991)** with this commit last. Departure now certifies across a closed curved shared edge (pipe, mitre, drum). The arm is concurrent (letter H).
  - **The DUAL pair at `b7394bd758`.** R1 returned APPROVE-WITH-FIXES and R2 NOT-MERGEABLE-AS-IS. Coded blind with byte 162 (A = R1): tally 0. R2's MAJOR, that lax soundness guards go red on no row, is bilateral with R1's MINOR. Sensitivity: R2's partial-side mutants F/G, split out, would have scored 1. R1 alone found that kernel-built oblique cuts still refuse.
  - **Fix pass 1 (`716862ab`):**
    - a red row per mutant;
    - a lamina (curved wedge-0) row;
    - the oblique cut pinned refusing;
    - `Run::graph` split per step;
    - `Zero::Curve`/`Zero::Past` in the types.
  - **The focused review**, `session_018u3gVJ4e`: APPROVE-WITH-FIXES. Six of its own mutants survived, plus a dangling citation and an `f64::min` that ignored NaN.
  - **Fix pass 2 (`3470ea3b`), read and accepted:**
    - red rows for the Past guard's `analytic` and `zero_on`, and the whole-turn `rb`;
    - arguments at the guard for step 1's per-piece monotone check, "passes both ends" and `apart`'s ±1 copies. The orchestrator spot-checked two: a sinusoid over less than a turn crosses a level at most twice; a run ending inside the columns ends at a vertex, which `alone` refuses;
    - a fail-closed `rb`;
    - an order-independent lamina pin.
  - **Moved to CLEARTAIL:** its two P2 filings, `curved-presentation-reads-plane-and-cylinder-images-only` and `a-coordinate-line-on-a-face-of-unknown-extent-is-unplaced`.
  - **Stays P1 in CLEAR:** `departure-reads-no-curved-corner`, which SHELL-4 waits on.
- 2026-10-29 — **SENSEFOLD dispatched** (`docs/SENSEFOLD-SPEC.md`, branch `clear/sensefold`, cloud lane) for `main-red-injective-rs-folds-the-face-sense-by-hand`, after CURVEDEP. Review: the orchestrator's read.
- 2026-10-29 — **SENSEFOLD merges (#6028)** with this commit last. The orchestrator read the diff and accepted it: one hit goes through the sense door, and two chart-space signs are sanctioned with their reasons. Receipts are unchanged. The slow-set row stays red on TESS's `trimmed.rs` sibling only.
- 2026-10-29 — **CORNER dispatched** (`docs/CORNER-SPEC.md`, branch `clear/corner`, cloud lane) for `departure-reads-no-curved-corner` (P1/H). Review: DUAL, a concurrent pair. **SHELL-4 is parked on it.** Its vessel fixture's cavity meets disc and cylinder along open semicircles, so shipping the gate now would refuse a valid vessel. The tube has none, and the curved twin isn't built. The curved-corner row's SHELL-4 paragraph is corrected to match.
- 2026-10-29 — **A main red from SENSEFOLD (#6028), fixed by #6055.** SENSEFOLD's `from_chart` call in `injective.rs` turned the slow-set row `face_normal::tests::the_planar_sense_flip_lives_in_one_place` red. A CORNER reviewer noticed. #6055 adds the by-value door `face_normal::chart_outward_normal`, which is bit-identical. **Class, recorded:** the orchestrator's read of a change made to satisfy one slow-set guard row did not run that row's sibling guard rows in the same test module, and the PR gate selects neither. When a unit edits code to satisfy a guard row, its read runs every guard row in that module, slow set included.
- 2026-10-29 — **CORNER (#6045): DUAL concurrent pair at `45cf1e4507`.** R1 and R2 both returned NOT-MERGEABLE-AS-IS. Coded blind with byte 137 (A = R2): tally 0, because the one MAJOR is bilateral. Neither found a code defect.
  - **The MAJOR:** step (3)'s "stays on the face side inside R" is pinned by no row in either reading. Executed mutants: the curve read at V's tangent only; the line read at V's piece only.
  - **Unilateral:** the whole-turn extent check fires on non-periodic axes (a completeness loss, executed); the N5 `sign τ_a` drop; an undisclosed ε at the vertex.
  - **Class, recorded:** a second soundness arm in a row (after CURVEDEP) shipped guards that its own `mutant → row` table missed. The lane's table covered the guards it thought of, and both reviewers found the "stays" guard by asking what the proof's steps need, not what the code checks. Future soundness-arm specs ask for the table per PROOF STEP, not per guard.
  - The fix pass went to the lane.
- 2026-10-30 — **CORNER merges (#6045)** with this commit last. Departure now certifies across a convex curved corner.
  - **Rounds:**
    - Fix pass 1 (`5356815d`): "stays" pinned in both readings, both line guards load-bearing, the whole-turn check limited to periodic axes, two unit folds, `on_vertex` as the 6th ε, the torus out of `reading`.
    - A focused review (`session_018u3gVHR1`) returned APPROVE-WITH-FIXES: the audit row was missing, and `on_vertex`'s rows were blind to the `v` axis and to an in-band gap.
    - Fix pass 2 (`c140ecc3`), read and accepted: the audit row; `v` and in-band rows; the hang-prone rows bounded by a nextest timeout; N3 as an explicit refusal; `graph_read`'s whole-turn check gated by `periodic`, with every `whole_turn` caller swept.
  - **Moved to CLEARTAIL:** its P2 and P3 filings.
  - **SHELL-4 is unparked.** Its parking note was wrong: the vessel already held, via the carrier arm. SHELL-4 is CLEAR's last P1.
- 2026-10-30 — **SHELL-4 dispatched** (`docs/SHELL4-SPEC.md`, branch `clear/shell4`, cloud lane). This is CLEAR's last P1. Review: a single FULL review, not DUAL. The design was ruled by Ev on #1737, and the unit wires the reviewed injectivity certificate into one verb, so the risk is placement, typing and cost, which one reviewer with claims to falsify covers.
- 2026-10-30 — **SHELL-4's lane stopped; RIMSCALAR dispatched** (`docs/RIMSCALAR-SPEC.md`, branch `clear/rimscalar`). The vessel holds at `Body<f64>` but refuses `Departure` at `Body<Interval>`. **Class, recorded:** every self-intersection row runs `Body<f64>` only, so the certifying scalar is untested. CORNER's reviews and SHELL-4's unpark note both read `f64`. New P1 `injectivity-refuses-at-interval-what-it-certifies-at-f64`; SHELL-4 re-parked on it, with its WIP kept at `623daf636b`. Filed on OFFSET (P2): `offset-corner-on-surface-escalates-at-interval-on-an-arc-necked-extrude`. The curved-residue row is updated with the box-with-void's current behaviour. Review for RIMSCALAR: a single FULL review with mutation, since the fix aligns the `Interval` reading with the reviewed `f64` one.
- 2026-10-30 — **RIMSCALAR merges (#6090)** with this commit last.
  - **The cause:** `harmonic_of` read an angle rate as `w·τ/τ`, a few ulps wide at `Interval`, so the corner presentation's exact ±1 test failed.
  - **The fix:** read it off the integer winding. Every self-intersection and pipe row now runs at both scalars, with matching verdict classes.
  - **The review:** a single FULL review at `534e7b8f39` returned NOT-MERGEABLE-AS-IS. Its MAJOR was that the lane's first fix added "the strip", an `iso_of` slack that is a new ε loosening with no funnel or audit row. Reverting the strip alone left every verdict unchanged, so it bought a receipt count, not a verdict. It also widened the touch concession about 4× past its bound.
  - **The fix pass (`c1481be9`)** removed the strip and pinned the vessel by verdict at both scalars. The orchestrator read it and accepted it.
  - **Class, recorded:** a fix that adds a concession must show a verdict that needs it. The reviewer's test, reverting the concession alone and diffing verdicts, goes into future briefs for any unit that adds an ε.
  - **Filed:** the drum divergence (CLEARTAIL, P2); the home of `angle_rate` (PCERT, P3).
  - **SHELL-4 is unparked.**
- 2026-10-30 — **SHELL-4 parked again; CAVITYDIAG dispatched** (`docs/CAVITYDIAG-SPEC.md`, branch `clear/cavitydiag`, diagnosis first). SHELL-4's lane finished its rows (`7d97070458`), but the gate over-refuses three valid bodies: the corpus pot at Interval (sphere/cylinder vertex), and the cavities of the klein elbow (Departure) and the cone frustum (budget). Filed as `shell-cavity-gate-over-refuses-three-valid-bodies` (P1). Over-refusing legitimate shells is ruled out, so the gate cannot ship until these are fixed or the design question is put.
- 2026-10-31 — **CAVITYDIAG merges (#6105)** with this commit last.
  - **The pot is fixed at the source.** `pcurve_cache`'s cylinder arm decides a rim's axial terms `Zero` at `pcurve_cylinder_chart_axial`, the cone arm's twin.
  - **The review.** A single FULL review at `685ab423a5` returned APPROVE-WITH-FIXES. It probed the source fix and found it reproduces the lane's topo concession bit for bit, so the orchestrator chose the source fix. CLEAR crosses into PCERT's file `pcurve_cache.rs` for this (announced). PCERT's row is closed.
  - **Disclosed:** a route split on tilted cylinders. f64 reads a curve where Interval reads the line, and verdicts match.
  - **The orchestrator's read** also fixed a doc comment that the insertion had moved onto the new function.
  - **Filed (P1):** the frustum (`cone-window-reaches-the-apex-past-a-frustums-face`, decided shape) and the elbow (`injectivity-reads-no-spiric-edge-on-a-torus`, a new arm). SHELL-4 is parked on both.
  - **Class, recorded:** a fix at the reader that copies a producer's decision should first be tried at the producer. This is the second time in two units that the review found the source fix both smaller and concession-free.
- 2026-10-31 — **The FRUSTUM review is in; EPSROWS and SPIRIC are dispatched.**
  - **FRUSTUM (#6114).** A single FULL review at `16e62919fb` returned APPROVE-WITH-FIXES, with no MAJOR. The window holds as a superset and nothing else moved. A fix pass went to the lane:
    - pin the two unsound mutants that survive (*noslant*, *skipmissing*);
    - tighten the wall row's near end;
    - reword `misses_apex` to say "composed total";
    - file the sibling `splitting/rules.rs` `cone_axial_window`, which decides "holds the apex" by a ¾-turn rule.
  - **Class, recorded:** two guards that cover the same case each survive their own mutant (*noreset*, *nonstrict*). A per-step table should mutate overlapping guards together, or name the guard that a step's row actually pins.
  - **Class, recorded:** one fact has four homes. A cone face's axial window and its apex test are computed in `clearance`, `splitting/rules`, `replace_face` and `census/depth_gap`, by two different apex rules.
  - **EPSROWS dispatched.** Branch `clear/epsrows`, single FULL review: the helix half touches the iso-line mint producer. It covers the nightly's ε 1e-12 red on the tee and the long-helix rows, which the FRUSTUM review diagnosed. It is not SPIRIC's code, so it runs as its own unit.
  - **SPIRIC dispatched.** Branch `clear/spiric`, H, a DUAL concurrent pair. It runs before FRUSTUM merges, because its spec already has it merge main as FRUSTUM lands, and SHELL-4 waits on both.
- 2026-10-31 — **FRUSTUM dispatched** (`docs/FRUSTUM-SPEC.md`, branch `clear/frustum`, cloud lane): end a cone face's window at the face when the face does not reach the apex. Single FULL review. SPIRIC follows once FRUSTUM merges, since both touch clearance.rs.
- 2026-10-31 — **FRUSTUM merges (#6114)** with this commit last. A cone face's window ends at its boundary's slant range unless the boundary winds about the axis (`winds_nowhere`). The cavity and the 3/64 operand now hold at both scalars, and nothing else moved.
  - **The fix pass (`6889fd9432`)** removed the slant guard instead of pinning it: it can change no window, because where `0` is in the slant, widening to `0` is a no-op. The argument now sits at `window_of`. It pinned a cap missing a joint (*skipmissing*) and tightened the wall row's ends. The orchestrator read it and accepted it.
  - **Filed:** splitdoor's `cone-axial-window-widens-a-seamed-frustum-to-its-apex` (P2), the second apex rule.
  - **SHELL-4** is still parked, now on SPIRIC alone.
- 2026-10-31 — **Seam (CARVE):** CARVE's embedding-certificate measurement filed four rows on your slate: `clearance-refines-reads-only-the-lower-halves` (E), `injectivity-monotone-arm-reads-a-sliver-knot-span-it-cannot-bound` (M), `injectivity-departure-refuses-at-depth-on-loft-cap-corners-and-twisted-seams` (H) and `injectivity-price-on-tour-lofts-exceeds-the-pair-budget` (H). All four are now P0: CARVE's P0 `self-overlapping-spines-build-and-validate` (the loft and sweep door's embedding certificate) is parked on them. Today the injectivity sweep certifies 5 of the tour's 16 loft and sweep bodies, at 0.1–9 s against builds of 1–20 ms. The measurement scratch and logs are on `carve/embedding-certificate` (`crates/sweep/tests/carve_embed_scratch.rs`, `demos/tour/tests/carve_embed_scratch.rs`), and the env-gated `refines` experiment there is the first row's fix as measured. (CARVE orchestrator)
- 2026-10-31 — **EPSROWS merges (#6160)** with this commit last. **Tier moved from FULL to the orchestrator's read:** the net diff has no source change. The helix's cause (Interval lane frames against f64-skin walls) was already removed on main by #6138's single f64 carry. The lane's producer fix moved no verdict once reverted alone, so it came out. What is left is one test pin: the tee's Interval union now pins "refuses typed, no defect flag" at every ε, instead of one ε's arm.
  - All 21 self-intersection rows pass at default, 1e-6 and 1e-12.
  - **The class grep:** 1590 rows at 1e-12. 5 red, all already filed; 18 ran past 300 s and were appended to the sectrung fine-band row.
  - **Filed:** a fresh 1e-6 main red on QUAD (`lofted-concave-prism-pad-pin-moved-at-1e-6`, P1). It is not CLEAR's code.
- 2026-10-31 — **SPIRIC merges (#6159)** with its dual row last. Departure now certifies a plane cap against a torus across a spiric edge. The torus face is presented by the edge's own wall pcurve, read as a graph over the minor angle (σ = ±1 exactly). The cap's plane is the separator. Torus corners are read through **parallels only**. The klein elbow's cavity and an off-axis torus cut hold at both scalars. A grafted fold reads `Violated` off its spiric edges. Every existing self-intersection receipt is byte-identical.
  - **The dual (H, concurrent, frozen at `b65b2fe19d`).** Both reviews returned APPROVE-WITH-FIXES with no MAJOR, so the blind coding (byte 92) tallies 0. A single fix pass (`080781ffab`) covered the 11-item union. Each item has a mutant that reds its own row. The orchestrator read it and accepted it.
  - **Class, recorded:** the mutant table mutated each step only at the + signs and at canonical representatives (σ = κ = +1, a parallel, a ψ nearly constant along the curve). That is why `rising`, κ, the `u`-rate and a ψ read at one point all survived. A per-step table should mutate each step at every sign and representative its guard admits.
  - **Class, recorded:** `reading` admitted a shape (meridian corners) beyond the one argued, and only reviewers asking what each step NEEDS found it. This is the third arm in a row (CURVEDEP, CORNER, SPIRIC) where an admission outran its argument.
  - **Filed:** `one-face-torus-cut-refuses-across-its-meridian` (P3).
  - **SHELL-4 is unparked** (`blocked_on: []`).
- 2026-10-31 — **SHELL-4 parked again; POTDOC dispatched.** On resume, all of SHELL-4's gate rows are green except one. Editor-core's corpus pot (`vessel::document()`) shells into `CavityUncertified` at Interval: Departure across the mouth rim, between the mouth plane and the sphere belly band. The same pot built in sweep (`corpus_pot`) shells Ok. The refusal therefore follows how the document builds the pot, not its surfaces. Filed as `document-pot-cavity-refuses-departure-at-its-mouth-rim-at-interval` (P1). It is dispatched as POTDOC (`clear/potdoc`, M, single FULL review, diagnosis first, fix at the producer). Over-refusing a valid shell is ruled out, so the gate waits. Editor-core's `m10_3_driver_interval` and `m10_9_pins_interval` reds are GREEN's, not SHELL-4's; they are already filed.
- 2026-11-01 — **POTDOC merges (#6172)** with this commit last. The document pot and sweep's pot are the same B-rep. The document's belly sphere is exact, so at the corner where the seam meets the mouth rim, two enclosures of one vertex, computed by different routes, differ by 2.3e-15. `few_ulps` is 1.8e-15, so `present_chart`'s cover test refused at every depth. The fix is in the reader: `run_on` carries a clip side past a corner it shares with the other axis's line. It sits behind `sides_are_the_faces`, together with that line's coverage and `convex`. It is exact, adds no ε and changes no receipt. The review agreed that a producer fix would have to couple two edges' mints and would not be smaller, so this time the reader was the right home.
  - **The review.** A single FULL review at `1ee245d704` returned APPROVE-WITH-FIXES. Two guards were unpinned: the other-axis filter, and the low arm of the whole-enclosure check. `convex` was unpinned through `present_chart`. The fix pass (`21aeef58`) added all 8 cut corners on two sheets and a T-junction row for `convex`, and removed a check that could never fire. The orchestrator read it and accepted it.
  - **Class, recorded:** for the third unit running (SPIRIC, POTDOC, and FRUSTUM's near end), the negative rows covered only one orientation, all high-side. Mutate both arms and both axes at spec time; the briefs already ask for this.
  - **Filed:** `vacuous-reads-a-cell-at-a-corner-local-at-every-depth` (P3, over-refusal, predates this unit).
  - **SHELL-4 is unparked** and resumed.
- 2026-11-01 — **SHELL-4 merges (#6183)** with this commit last, closing `shell-curved-wall-clearance-window`. At `Interval` and `Sym<Interval>`, `shell` and `shell_open` now check the moved cavity clone for injectivity before inserting it.
  - A verified crossing refuses `CavityCrosses`, carrying a witness: two face keys and their chart stations.
  - An engine refusal comes back as `CavityUncertified` with the refusal verbatim.
  - The planar gates stay at every scalar and run first (item 2).
  - At `f64`, `Probe` and `Dual` nothing changes, and the window stays open there.
  - Every valid body shells Ok at both certifying scalars: the tube, the vessel, the corpus pot (sweep and document) and the frustum. So does the klein elbow. Getting there took five upstream units: RIMSCALAR, CAVITYDIAG, FRUSTUM, SPIRIC and POTDOC.
  - **The review.** A single FULL review at `efa24d2906` returned APPROVE-WITH-FIXES and found no path to Ok on an uncertified cavity. The fix pass (`b8e52882ef`) added a `CavityUncertified` row from a real body (the one-face torus cut), and the refusal→Ok mutant reds it. It also named the planar gate's over-refusal of a valid wedge at Interval. The orchestrator read it and accepted it.
  - **Filed:**
    - `the-planar-wall-clearance-gate-refuses-valid-wedges-at-interval-that-the-cavity-gate-certifies` (P2);
    - CLEARTAIL's `one-home-for-the-clearance-witness-verifier` (P3).
  - **The spec's curved twin and box rows** are pinned to their typed upstream refusals: OFFSET's arc-necked extrude row, and `shell_moved_walls_overlap`.
  - **Not a handback.** CARVE filed four CLEAR rows at P0 on 2026-10-31 (`6d2622ba97`), parking its embedding certificate on them. CLEAR still has dispatchable P0 work, so the sitting goes on.
- 2026-11-01 — **SEAMDIAG merges (#6224)** with this commit last. It is a diagnosis unit; the orchestrator read it and accepted it. The parent row is parked on the two causes it found, each filed P0 with a fix shape:
  - **Twisted seams.** `graph_of` subtracts heading perpendiculars normalised before the along-edge part is dropped. So for two cells offset along a seam, the farther face weighs less, and at a dihedral cosine above `|hy⊥|/|hx⊥|` both faces read one side. The fix is the bisector, two lines, measured by SEAMDIAG: all four seams hold in about 0.2 s. HEADING is dispatched.
  - **Cap corners.** No reading presents a plane cap at a corner of two arcs. The carrier arm would certify it, but it reads the wall's zero side through the centred form over a rational spline net. That is second order in the cell, so it decides only at depth 51–73. ZEROSIDE is dispatched to read the side off its own control points.
  - **`m8_14`'s half-turn helix** no longer reproduces on main; it is pinned as holding.
  - **Rows pinned** at both scalars (the tour rows at f64). HEADING and ZEROSIDE flip them.
- 2026-11-01 — **CARVE's four P0 rows taken up; REFINES, SLIVER and SEAMDIAG dispatched.** CARVE filed four CLEAR rows on 2026-10-31 (`6d2622ba97`) and parked its `self-overlapping-spines-build-and-validate` on them, so CLEAR's sitting continues past SHELL-4.
  - **REFINES** (`clear/refines`, E, single FULL). The orchestrator decided the shape: an axis refines when EITHER half narrows it. This is CARVE's experiment, and it is sound because the door is admission only.
  - **SLIVER** (`clear/sliver`, M, single FULL, diagnosis first). The fix shape (drop or bound the sliver span in `rect_jet`, or snap the split to the knot) is the lane's to weigh.
  - **SEAMDIAG** (`clear/seamdiag`, a diagnosis unit like CAVITYDIAG). It prints the cap-corner and twisted-seam loci and returns a fix shape for each.
  - **The price row** (`injectivity-price-on-tour-lofts-exceeds-the-pair-budget`) is a design fork: a coarser arm or a per-body budget. It waits on SLIVER's and SEAMDIAG's data before the two designers weigh it.
- 2026-11-01 — **REFINES merges (#6206)** with this commit last. `refines` admits an axis when either half narrows the window's box. A box with any non-finite bound narrows nothing (`narrows`).
  - **Now decided rather than turned away at the door:** the arc spine past a full turn, CONTACTHOLD's closed spine and CARVETAIL's loft read `Violated`, all real crossings checked by hand. The long helix holds again. Receipts for faces already admitted are unchanged.
  - **The review.** A single FULL review at `ae2561ad94` returned APPROVE-WITH-FIXES. M5b (min-side only) and M6 (a poison half narrows) survived. The fix pass (`4dfb0439`) added max-side ribbons and the `narrows` finiteness rule with its row, built the real x = 1 bow-tie wall, and made `arc_spine_places` one shared fixture. The orchestrator read it and accepted it.
  - **Main red during the unit:** #6200's blend rewording, filed under CHROME as P0 (#6222) and fixed by #6227.
- 2026-11-01 — **SLIVER merges (#6229)** with this commit last.
  - **The cause.** `restricted_jet` divided by a cell's few-ulp overlap with the next knot span, so rounding became slope at every depth.
  - **The fix.** `SpanRow::restrict_derivative` (geom-core) takes the derivative across the span's own knots, then restricts. `rect_jet` and `span_deriv` read through it. It decides nothing and adds no ε.
  - **Rows.** The curl walls hold, and REFINES's short-of-a-turn row now holds at the default budget.
  - **The review.** A single FULL review at `80e5fcc1eb` returned **APPROVE**. It ran 1.4M exact-oracle checks with 0 misses, and every mutant was killed. A cleanup pass (`905cfeb4`) widened the fuzzer to cells and knots a few ulps off, which now catches lax shape (a); un-skipped wall 4v1; and filed the follow-ups. The orchestrator read it and accepted it.
  - **Filed:**
    - `restrict-derivative-widens-on-a-few-ulp-knot-span` (P3);
    - CLEARTAIL's `derivative-bernstein-row-over-a-sub-interval-has-three-homes` (P3);
    - **`rect-jet-reads-no-point-meet-at-a-cell-end-on-a-knot` (P2).** It was found by the widened fuzzer and is pre-existing. At a knot of multiplicity ≥ the degree, a cell ending on the knot drops the one-point meet, so its jet misses the derivative `ders` reads from the next span. It awaits a ruling on `a <= b`, which would widen jets at every p-fold knot.
- 2026-11-01 — **The price row weighed; JETFRAME dispatched.** The fork drew three designers (byte 42): one Fable and two Opus, labelled A, B and C. The bytes and the mapping are on `analysis/design-fork/injectivity-price`.
  - **All three, independently, rejected the premise.** Tour lofts are expensive mostly because `rect_jet` builds a rational net's derivative in world coordinates, so its width carries the body's distance from the origin and never shrinks with the cell. It is not the geometry, and not the pricing.
  - **They converged on:** fix the enclosure, add an oriented distance test, and keep one fixed pair budget per question (Ev's PR 6102 shape for measurement). They rejected a per-body budget and a coarser arm.
  - **Not an `[ev]` PR,** since there is no split. The one open question is whether loft and sweep doors run the check on every rebuild. That is CARVE's door; the designers advise putting it to Ev with numbers after the fixes land.
  - **Filed:**
    - `rect-jet-forms-the-rational-derivative-in-the-absolute-frame` (P0, dispatched as JETFRAME, `clear/jetframe`, single FULL review with an oracle);
    - `distance-test-separates-boxes-not-directions` (P0, since it blocks the P0 price row);
    - `budget-refusal-names-no-pair` (P2);
    - `monotone-halves-retest-the-hull-that-just-failed` (P3).
  - The price row is parked on the first two.
  - **Class, recorded:** CLEAR has four filed rows whose enclosure width grows with translation. One home for a rational derivative over a cell is the fix; JETFRAME sweeps for it.
- 2026-11-01 — **TRV merges (#6233)** with this commit last. The clearance engine refuses what does not certify.
  - **R1, at the lift.** The lift is now a type, `lift::Lift`, minted only by `certified_lift`, and every reader takes it.
  - **`poisoned(sep)`** gates the root, pair, witness and overflow reads. `overflow` now poisons as `pair` does, instead of flooring at 0.
  - **`present_chart`** asks each clip line where it is placed. `present_plane`'s `[e]` arm asks `y`.
  - **Census:** clearance 25/7, injective 70/27.
  - **The review.** A single FULL review at `5caee7bf7e` returned APPROVE-WITH-FIXES. Six of its 19 mutants survived, all sub-asks or unpinned gates. It also found that the touch read came before the merge's ask. The fix pass (`838c6136de`) pinned every one; 18 of 18 are now killed. On the way it found that the census lane's reading of the `[e]` arm was right, and withdrew the "row is wrong" claim. The orchestrator read it and accepted it.
  - **Class, recorded:** for the fourth unit running, the mutant table pinned one coordinate, one end or one site per class. This time it was the sub-asks inside a site.
  - **Filed:** `injective-reads-past-the-trv-census-decide-on-clamped-enclosures` (P2). SPLICE's census drift was filed separately (#6236).
- 2026-11-01 — **HEADING merges (#6235)** with this commit last. `bisector` gives the graph separator in `graph_of` and in `plane_through`'s `[d]` case. The twisted-loft seams hold at both scalars, and the tour's `twisted_loft` holds in 3.9 s where it used to refuse after 43 s.
  - **Tier moved from a single review to the orchestrator's read.** `bisector` only chooses the separator, and `sign_on` still decides both signs, so a wrong separator can only refuse, never certify. The diff is two lines plus rows, and the mutants red as stated (a reverted `graph_of`, an added rather than subtracted perpendicular).
  - **Filed:** `plane-through-line-edge-case-has-no-row-that-tells-the-bisector-from-the-weighted-normal` (P3). It was reached 1707 times across the suites, and the two separators disagree only at the wedge-0 kiss.
  - **The nightly at ε 1e-6** reds SEAMDIAG's lens-cap row, because the pair now holds there. ZEROSIDE flips that row to holding.
  - **The parent departure row** now waits on ZEROSIDE alone.
- 2026-11-01 — **ZEROSIDE merges (#6234)** with this commit last, closing the parent `injectivity-departure-refuses-at-depth-on-loft-cap-corners-and-twisted-seams`. For a linear ψ, `on_side` reads a spline side's zero off the hull of ψ at the side's restricted control points (`rect_net`), with every restricted weight `certainly_positive`, and otherwise falls back to the centred form. The cap corners of the lens loft, the lily and the Klein loop hold at depth 40, and `lily_leaf_b`/`c` hold as whole bodies.
  - **The review.** A single FULL review at `336f70ff7a` returned APPROVE-WITH-FIXES. It found 0 misses over 38.4k sides, with weights down to 1e-300. The certification half of the weight guard was unpinned, and a zero or negative weight could be built through `map_scalar`, contrary to the PR body. The fix pass (`0040c865`) pinned the guard at `certainly_positive`, added a row for zero and negative weights, swept the three weight guards to `certainly_positive`, and updated the `self_intersection_on_shared` audit row. The orchestrator read it and accepted it.
  - **CARVE's spines row** now waits on the price row alone.
- 2026-11-01 — **JETFRAME merges (#6250)** with this commit last. A rational net's derivative over a cell is now read about the cell's middle: `geom::net` (`cell_origin`, `homogeneous_about`, `rational_slope`, `rational_mixed`), through which `rect_jet` and `span_deriv` read, so its width no longer depends on where the body sits. Measured:
  - a quarter circle at (3, 3) matches its twin at the origin to 1e-7, and stays within 2.07× of its sampled spread;
  - each lily and Klein wall holds against itself;
  - `lily_leaf_a` **holds** as a whole body (9.6k pairs, 34 s) with ZEROSIDE;
  - the Klein loop still runs out of budget (65.5k pairs, 52 s), which is DIRSUPPORT's case.
  - **The review.** A single FULL review at `14e38c01d5` returned APPROVE-WITH-FIXES. Its exact oracle ran 3.56M coordinates, at translations up to 1e15, with 0 misses. `S_uv` had no deterministic row, the public doc was stale, and non-finite `c` read as 0. The fix pass (`6485ced3`) added a fixed exact `S_uv` row (F, G, H and I red), refusal on a non-finite middle and an uncertified weight, one home for the slope and the mixed term, and per-piece `c` on curves. It re-baselined ZEROSIDE's lily cap-corner pin to `(0, 0)` per pair, the same verdict, now at the root. The orchestrator read it and accepted it.
  - **Mutant J** (no outward rounding) is unobservable by any row, and the rounding is sound by reading; this is noted in the PR body.
  - **The price row** now waits on DIRSUPPORT alone.
- 2026-11-01 — **DIRSUPPORT merges (#6254)** with this commit last. Where the box margin is indeterminate, the distance arm separates two cells along a direction `n`: either each cell's centre normal or the centre-to-centre line, whichever gives the better bound.
  - **Supports.** A spline cell uses its restricted, dehomogenised control net (`rect_net`, weights `certainly_positive`). A plane uses its own jet. Anything else uses the box.
  - **The decision.** `L − c` is decided at `clearance_support_gap` (F29), read through `check_unlogged`. Only `Positive` is logged and discharges.
  - **Measured.** The Klein loop's gap pairs take about 1.1k pairs each, against 12.6k–14.7k for the box. A slab pair costs 96 pairs both upright and turned 45°, where the box needed 4.45× more turned.
  - **The review.** A single FULL review at `de4410d8a3` returned APPROVE-WITH-FIXES: no false discharge, with 324.8k fuzz points inside the support. The division by `|n|` was unpinned, and the support was only exercised at the root. The fix pass (`0114d45e82`) added a row for a gap over a metre, a row at depth, and the single-threshold read with its row. It also renamed `separated_by_support`, routed the plane through `jet`, and found the Klein pairs by topology. The orchestrator read it and accepted it.
  - **Receipts after merging JETFRAME.** The lily cap corner is `(0,0)` (JETFRAME's); the Klein cap corner is `(1,1)×4, (3,3)×4` (the support's).
  - **Filed:** CLEARTAIL's `support-separation-has-two-vocabularies-for-faces-and-cells` (P2) and `clearance-recomputes-a-cells-net-and-jet-per-pair` (P3).
  - **Base reds seen in editor-core:** `coincidence_door` is GREEN's open row; `seat7_sweep_lowering` is in FIXTURE's `editor-core-raw-twin-planes-unreconciled`. Neither is CLEAR's.
  - **The price row is unparked** for re-measurement on main with JETFRAME, ZEROSIDE, HEADING and DIRSUPPORT all in.
- 2026-11-01 — Seam note from DOORS. Ev ratified on PR 6261 (ERROR-DESIGN E3 and E7, DESIGN `[assertions]`):
  - A clearance is an E10 assertion on `clearance(a, b)`, bounded below, above, or both, and decided by one fused E7 sweep. The minimum is never computed.
  - `min_clearance` leaves the measures. `editor_core::clearance`'s `Selection`-and-`c` doors retire into `drive::assertion_at`, and `min_separation` leaves evaluation.

  DOORS claimed the kernel unit, `work/doors/a-clearance-assertion-is-decided-by-the-sweep.md`, on branch `doors/clearance-assertion`, because it blocks DOORS' P1 GUI consumer. Its ground is yours: `crates/topo/src/clearance.rs` and `crates/editor-core/src/clearance.rs`. Rows of yours this affects:
  - `measure-clearance-refused-states-no-recourse-…` dissolves.
  - `clearance-violated-verdict-names-its-pair-by-bare-keys` and `violated-witness-can-sit-off-the-trimmed-face` become user-facing.
  - `the-clearance-leaf-doors-ask-an-assertions-question-a-second-way` is answered by the unit.
  - `needs-enclosures-recourse-…` dissolves with `MeasureUnavailableAt`.

  (DOORS orchestrator)
- 2026-11-01 — **The price is re-measured (PRICEMEASURE); the price row closes; NETCACHE is next.** On main after JETFRAME, ZEROSIDE, HEADING and DIRSUPPORT, all 14 tour bodies hold within the default pair budget:
  - the lily leaves and sepals: 311–3,410 splits, 2.7–27 s;
  - the Klein loop: 48k splits (73% of the budget), 47 s;
  - the `skinned` lofts: 0.2–5 s;
  - the `m8_14` helices: 3.7–8.4 s.

  Nothing refuses. **The remaining cost is per pair,** 100–6,000× the build. The callgrind profile puts 57% of the time in `nurbs::read_net`, which restricts the net again for every pair; `Interval::between` alone is 47%. So `clearance-recomputes-a-cells-net-and-jet-per-pair` moves from CLEARTAIL to CLEAR, re-banded P0 because CARVE's P0 spines row now waits on it. The door-policy question for CARVE's door (whether loft and sweep run injectivity on every rebuild, at which scalars) goes to Ev with NETCACHE's numbers, as the designers advised.

- 2026-11-02 — **NETCACHE closed (PR 6288).** The walk memoises each cell's restricted net, jet and point reads, keyed by exact bits; receipts bit-identical; 2–12× faster (Klein 32.5 → 10.1 s). One FULL review: APPROVE-WITH-FIXES, no MAJOR; the fix pass added the ulp-apart key rows and a wiring row, and routed every point read through the memo. Remaining lever (not bit-identical): restrict a child from its parent's net. CARVE's spines row re-parked on the ruling `where-the-embedding-certificate-is-paid`, which goes to Ev after three designers (`analysis/design-fork/loft-door-embedding`).

- 2026-11-02 — **Door fork `loft-door-embedding` (three designers, bytes 75/43) converged after four rounds; `[ev]` PR opened.** First reports split on where the certificate is paid (A: the door, plus a typed preview value; B: the finished-body gate; C: the door, every build), and agreed that f64 certifies. Round 1: A and C moved to B. Round 2: the memo became required, and discharge by construction was dropped. Rounds 3–4: no cancel token, D5 unchanged, the consumed-loft stall named. Class lesson (logged): a price compared with the build alone overstated the cost. The comparison that decides a door is the gate the body already pays (tier 3 is 0.1–4 s on these bodies), and all three designers corrected the brief on it.
- 2026-11-02 — **Sitting ends; the track is handed back (`ready`).** No P0 or P1 row is dispatchable. CARVE's P0 waits on the ruling `where-the-embedding-certificate-is-paid`, which went to Ev as `[ev]` PR 6301. Whoever holds the track when Ev answers updates that PR in place: the fork log's second commit, then the ruling closes. The ruling's unit then goes to CLEAR. It covers the lane split, the gate's certificate, recorded-pair exclusion and the per-node verdict memo, and needs the planar and boolean-chain price measured first. What remains is P2/P3 tail. `min-separation-floors-by-boxes-not-directions` is banded P3: it is a looseness in a bracket, not unsoundness.

- 2026-11-02 — **Ev ruled at PR 6301: embedding is part of what a finished body promises, and f64 certifies.** Ev first asked why self-interference is banned when two bodies may interfere. The answer was that a self-crossing boundary has no inside the parity readers agree on. Ev: "3 is fine indefinitely". The ruling closed. Unit `the-at-rest-gate-certifies-embedding` filed (P0/H), with three measurements before its spec. CARVE's spines row is re-parked on it. CLEAR stays `ready`: the unit is a successor's sitting.
- 2026-11-02 — **Seam (BOXES):** claimed into this slate by `git mv`: `signed-penetration-depth` (P1, H), which BOXES carried from the REACH cut though it is a clearance-engine row on `clearance.rs`. See its Re-homed note. (BOXES orchestrator)
- 2026-11-02 — **CLEARTAIL folds back into CLEAR.** The track budget now counts only dispatchable P0, P1 and unbanded rows (`work/README.md`, Track size), so the priority-seam cut of 2026-10-27 no longer buys anything: CLEAR measured 11 and CLEARTAIL 9 against 30. All 35 of CLEARTAIL's rows moved back by `git mv`, ids and bodies unchanged bar a dated move line; `program.md` and `plan.md` carry the tail's charter and order, and CLEARTAIL's directory left the tracker (`docs/doc-ledger/cleartail-leaves-the-tracker.md`). Load after the fold: 20/30. Nothing dispatched.
- 2026-11-11 — **Track picked up** by the SEAL/REFS session's orchestrator. Ev's opening instruction was to pick up programs with one or two open P0/P1 rows, serially; FLUSH, MEASUREDOOR and TINT were handed back before this. CLEAR's P0 `clearance-cell-enclosures-are-typed-as-the-interval-scalar` is a design fork, Ev's question from PR 6308. It blocks the P0 unit `the-at-rest-gate-certifies-embedding`. Two designers, A and B, were dispatched under the fork protocol; the draw is on `analysis/design-fork/clear-enclosure`. The P1 `signed-penetration-depth` (H) waits behind it. (CLEAR orchestrator)
- 2026-11-11 — Filed `the-shells-cavity-sweep-logs-its-cell-readings` (P2, E). Both designers on fork `clear-enclosure` found it independently. `topo::shell::cavity_embedded` runs the clearance sweep outside the `k_stats::unlogged` scope that `wire_clearance` keeps (F30), so a shell node at `Interval` would log cell readings as its own. (CLEAR orchestrator)
- 2026-11-11 — Fork `clear-enclosure` converged after two reconciliation rounds (two designers). It goes to Ev as `[ev]` PR 6821, since it is Ev's question and it rewords `[topology.tiers]`: the band decides at every scalar, and a stored value enters as the reals it stands for. The row carries the converged answer; the fork log has row 260. (CLEAR orchestrator)
- 2026-11-12 — **Ev decided fork `clear-enclosure`** (PR 6821): approved the converged answer. The engine's door owns the unlogged scope (decision 3, not `CellBound`). `[topology.tiers]` now reads "an exact value `x` enters the question as `[x, x]`; a stored bracket enters as itself". Closed `clearance-cell-enclosures-are-typed-as-the-interval-scalar` and unparked `the-at-rest-gate-certifies-embedding` (P0), whose spec now carries changes 1–4. (CLEAR orchestrator)
- 2026-11-12 — **Closed `the-certificate-refuses-a-plane-cap-on-a-torus-or-cone-wall-at-their-circle` (P0).** Lane clear-planecap traced `tube_along_arc`. The cap cell at each vertex where its two semicircles meet is unpresented, so the carrier arm decides the pair. That arm read the cap's plane along the wall's meridian side by the centred form, whose error falls only with the side's length squared, and the pair ran to the depth floor. `on_side` now reads such a side off the circle's closed form (`Trig::psi`). All seven bodies certify in 0.06–0.70 s, the tour walk holds 66 of 85 (was 59), and no other body moved. The candidate row `departure-reads-no-curved-corner-off-its-shared-edge` stays open, with the trace added to it. (CLEAR, lane clear-planecap)
- 2026-11-12 — **The at-rest gate's measuring lane is in (PR 6880).** Every planar and boolean-chain body holds at 4–25× tier 3; 26 of the tour's 85 finished bodies do not certify (23 engine refusals, 3 recorded-contact assemblies). The orchestrator corrected the count (24 → 26) and pointed the tour-walk row's teapot half at SECTARMS' row. Ev lifted the serial limit (usage reset), so three lanes now run beside one another:
  - lane A of the spec (`clear/verdict-door`): the verdict door, one crossing, the engine's own unlogged scope;
  - `the-certificate-refuses-a-plane-cap-on-a-torus-or-cone-wall-at-their-circle` (`clear/plane-cap-circle`): trace first, then the reading;
  - REFS' main red, in `pncad-py`.
  Lane B waits on the plane-cap lane, since both work in `injective.rs`. The out-of-pairs row waits for disk. (CLEAR orchestrator)
- 2026-11-12 — **Lane clear-pairs on `the-certificate-runs-out-of-pairs-on-eight-finished-tour-bodies` (P0).** Six of the eight certify. The snowman's and the pipped dice's frontier was a sphere's pole: two half-bands of one ball, every polar strip against every other, since `present_chart` read the pole as a loose vertex. It now reads a sphere's pole as a collapsed side of its chart, as it reads a cone's apex, and `plane_through` takes a conic's plane where every near shared edge is a planar conic. The tour walk holds 76 of 85 (66 before); `diefillet` and the three heatsinks certify too. The two that remain have their own P0 rows: `diecomposed` (a plane tangent to a torus band at each pip rim, `the-certificate-has-no-separator-across-a-plane-tangent-to-a-torus-band-so-the-composed-die-runs-out-of-pairs`) and `klein_bulb` (parallel analytic walls read by their boxes, `the-support-test-reads-an-analytic-cell-by-its-box-so-the-klein-bulbs-walls-run-out-of-pairs`). The sweep filed `a-revolved-spline-walls-pole-may-read-as-a-loose-vertex-in-the-departure-arm` (P2, E, unmeasured), and the trace filed `a-half-sphere-reads-vacuous-in-its-own-window-so-a-departure-pair-certifies-on-a-zero-width-rectangle` (P1, M): a single ball's two half-bands certify at the root because one is read vacuous in its own window. (CLEAR, lane clear-pairs)
- 2026-11-12 — **Lane A of the at-rest gate (PR 6885).**
  - The verdict door is `topo::clearance::embedded`, bounded on certification rights, with the witness verifier inside it.
  - The shell's cavity gate asks it where the measure door answers (Interval, `Sym<Interval>`); the f64 switch moved out (next entry).
  - The engine's two entry points own the unlogged scope (F41). F28–F30 are gone, and `the-shells-cavity-sweep-logs-its-cell-readings` is closed.
  - Found: the curved dumbbell had never bowed its neck. The evidence is on SHELL's offset-door row, and the fixture is fixed.
  - Lane C uses the same door. (CLEAR lane A)
- 2026-11-12 — **Lane A's f64 switch moved out (PR 6885).** Asked at f64, the shell's cavity gate refused 32 valid shell rows (22 out of pairs, 8 on the departure arm, 2 at a window). On the orchestrator's ruling, the spec's ordering covers that switch: the shell asks the verdict door only where the measure door answers, through `CavityGate`. The switch, its two f64 pins and its mutant are now `the-f64-cavity-gate-refuses-thirty-two-valid-shells` (P0), which waits on the out-of-pairs, plane-cap and departure rows. (CLEAR lane A)
- 2026-11-13 — **Closed `the-support-test-reads-an-analytic-cell-by-its-box-so-the-klein-bulbs-walls-run-out-of-pairs` (P0).** The support test read a cone, torus, cylinder or sphere cell by its box. It now reads such a cell by its mean-value form about the cell's centre, with each partial enclosed over the cell, so along the cell's normal the support is second order in the cell. The plane arm is that form's affine case, so it merged into the same arm. `klein_bulb` holds in 23,531 splits; it refused at 65,493 before. The tour walk holds 77 of 85 (76 before), with no other body moved, and the certificates total 69.7 s (90.8 s before). What still refuses: `diecomposed` (its own P0 row), the chute and three lily buds (uncertified at a plane–plane line), and the three recorded-contact benches. (CLEAR, lane clear-support)
- 2026-11-13 — **The corner row's eight tour bodies hold.** Traced first: `chute` and the lily's buds lacked a reading of a plane's line edge through its corner with an arc, and `diefillet` and the heatsinks lacked a reading of a sphere's pole. Both readings landed in `injective.rs`. One pole reading remains: this lane's, through `chart_singularity`, replacing PR 6892's. On the merge with 6892 the whole walk holds 80 of 85, up from 76. The tee now refuses 8 root pairs, down from 9. `departure-reads-no-curved-corner-off-its-shared-edge` stays open on its first two bullets: the tee, and five of the f64 cavity row's departure rows. (CLEAR, lane clear-corner)
- 2026-11-13 — **Lane B measured and stopped before building.** Its sites need tier 3's marks and apex vertices handed to the sweep, and no sweep caller holds a tier-3 verdict. The shell asks before its body is finished. Editor-core's box-scalar leaf is tier 2 alone. The tests hand bare bodies. The spec names no shape for the hand-over, so the question went to the orchestrator. Measured on the way:
  - The box at `w = 0.1` runs out of pairs in `present_plane` at the family's width, not at a Zero site.
  - No family was found where tier 3 passes and a Zero site refuses.
  - A cone over a box has no door to build it.
  - `plane_through`'s rounded normal is not "by construction" over a family whose edge turns.
  The numbers are in the row's lane B. (CLEAR lane B)
- 2026-11-13 — **Lane B stopped; its hand-over is a design fork (fork row 264, `[ev]` PR).** Two designers agreed on the final state: tier 3's verdict is the strict injectivity question's input, and the engine re-decides nothing tier 3 or its own construction holds. Sequencing taken by the orchestrator: lane B builds the engine's own separators now (they need no tier 3), and the input type, the facts tier 3 keeps, and the apex and cusp sites land with lane C. The alternative (tier 3 keeps its facts now) was not taken, because a kept value nothing reads is dead code until C. (CLEAR orchestrator)
- 2026-11-13 — **PR 6892 merged (out of pairs):** the snowman bodies, `diepips` and `diechamfer` certify, as do `diefillet` and the three heatsinks, through a sphere-pole reading and a conic plane across several near edges; the tour walk holds 76 of 85. `diecomposed` and `klein_bulb` remain, filed as two P0 rows. The half-sphere vacuous reading it found is re-banded P1 → P0: a vacuous face certifies any pair it is in, so it is a hole in the gate's soundness. The curved-corner lane also reads the pole; it keeps one reading when it merges. (CLEAR orchestrator)
- 2026-11-13 — **Ev approved PR 6893 (fork row 264):** the strict injectivity question reads tier 3's verdict as its input, broadened on Ev's question to the finished type as the one bundle of body and verdict (DESIGN.md's finished-type clause). Lane B builds the engine's own separators once the curved-corner lane lands in `injective.rs`; the input, the kept facts and the apex and cusp sites land with lane C. (CLEAR orchestrator)
- 2026-11-13 — **The curved-corner row's second lane (clear-corner2):** a lens reads as a corner at the one end the cell holds, and a plane's line–arc corner at a vertex shared alone reads as a quadrant (`Zero::Point`). Both one-arc lune shell rows now shell at f64 with the gate asking, and the drums' vertex-alone pairs certify. On main the f64 cavity gate still refuses 17 of its 32 rows; with this change it refuses 15. Left on the row: two arcs of one conic at a corner (the drums' disc, the two-arc lune, the tee's ellipse pairs), which needs a rule for a zero past the shared cell in `sign_on` (lane B's ground); a cylinder's corner at a vertex alone (a torus belly); and the tee's vertex-alone pairs, which are second order. (CLEAR lane clear-corner2)
- 2026-11-13 — **Lane B (now) built: the engine's own separators (PR 6905).** The forced harness found no kill: with every `is_zero` read forced true, the carvetail fold and the folded cut stay `Violated`, and so do the other folded rows. Each is found by distance before any `Zero` site, so the reading change needed no stop. `planes_through` builds `n` and `q` from the shared edge's stored carrier at the lane scalar, and tries each near conic's own plane in turn. Each separator lists the cells it vanishes on, and `sign_on` asks membership. The one band reading kept under a plane is a corner side that the plane does not list: the two-ball union's two meridians lie in stored planes `1.2e-16` rad apart, and without it the union refuses. The tour walk holds 81 of 85, against main's 80; `diecomposed` now holds. (CLEAR lane B)

- 2026-11-13 — **PR 6894 merged (curved corner, part 1):** a plane's line edge read through its corner with an arc, and the sphere pole read where check 6 places it (one reading, replacing 6892's band reading). `chute` and the three buds certify; the tour walk holds 80 of 85. The row stays open on two shapes; a second lane (`clear/curved-corner-2`) takes them, and first re-measures the 32 f64 shell rows. **PR 6901 merged:** the half-sphere vacuous row waits on ONEDOOR's no-reset lift (Ev, PR 6851; PR 6900), and the sliver concession is filed against DESIGN's band clause (P1, design). **PR 6902 merged (analytic support):** `klein_bulb` certifies, and the walk holds 81 of 85 with the certificate's summed time 90.8 s → 69.7 s. The out-of-pairs umbrella row closes: its last body, `diecomposed`, has its own row and waits on lane B's separators. (CLEAR orchestrator)
- 2026-11-13 — **PR 6905 merged (lane B, the engine's own separators):**
  - Separators are built per member from the edge's stored carrier. Each carries the cells it vanishes on, and `sign_on` reads membership.
  - The forced harness showed the folded rows find their witness by distance, before any Zero site.
  - The tour walk holds 81 of 85 on its base, and `diecomposed` now holds (its row closes).
  - One band reading stays, at a corner the plane does not list. It is filed P0 as `revolve-stores-a-balls-two-seam-meridians-in-two-planes-so-a-corner-keeps-a-band-reading`, a by-construction fix in the revolve door.
  - A possible graph-separator gap is filed P1 as `the-graph-separator-accepts-a-side-past-its-edges-piece-by-membership`, to probe first. (CLEAR orchestrator)
- 2026-11-13 — **Closed `revolve-stores-a-balls-two-seam-meridians-in-two-planes-so-a-corner-keeps-a-band-reading` (P0, PR 6908).** The revolve placed a ball's angle-π meridian through its turned placement, and `sin π` left its axis `1.2e-16` rad off the angle-0 one's. It now stores the angle-π copy with the angle-0 copy's centre and its axis turned over. A conic's plane lists every near conic whose stored frame is the same value, and the corner's band reading is gone, so `sign_on` reads membership only. Lane B's part of change 2 has no band reading left. The snowman holds at `f64`. At `Interval` its small ball's centre is a bracket, which is not one value, so its pole refuses; filed P2 as `a-balls-seam-meridians-in-one-bracket-are-not-one-plane-so-its-pole-refuses-at-interval`. The tour walk holds 82 of 85, as on main. No body moved, and the three benches are `Violated` at their recorded contacts. (CLEAR, lane clear-seam)
- 2026-11-14 — **EMBED cut from CLEAR** (Ev, in chat: CLEAR at 41/30). Twenty rows moved to `work/embed/` by `git mv`, with ids unchanged: the at-rest gate unit, its f64 cavity switch, the injectivity certificate's reading rows, and its soundness rows. CLEAR keeps the clearance engine's metric side: the assertion, its witness and refusals, and `signed-penetration-depth`'s successor once `[ev]` PR 6922 is answered. Both programs are handed back `ready`. (CLEAR orchestrator)
- 2026-11-14 — **`signed-penetration-depth` (P1) weighed as a design fork, row 267, `[ev]` PR.** Both designers recommend no depth from the engine. They converged in one round on E3 reading a body reference as its material, so a buried body violates a clearance instead of holding. The row closes, and `a-body-buried-in-another-bodys-material-passes-a-clearance-bound` (P1) takes the real gap. (CLEAR orchestrator)
- 2026-11-14 — **Ev approved PR 6922 (fork row 267).** A clearance carries no penetration depth. A body reference selects its material, so a buried body violates `≥ c` and proves `≤ c` (E3). `signed-penetration-depth` is closed, and `a-body-buried-in-another-bodys-material-passes-a-clearance-bound` (P1) can be dispatched; its first step is to pin the buried-block test. (CLEAR orchestrator)
- 2026-11-17 — **Note from EMBED:** `injective-folds-a-faces-in-chart-normal-through-a-sign-four-ways` is a duplicate of EMBED's `injective-spells-the-chart-winding-rule-by-hand`, which PR 7071 closes: every fold it lists now reads `geom_brep::PolygonOrientation` (`to_interior`, `interior_is_on`), and its census entries are gone because the folds are. The row carries a dated section saying so; closing it is CLEAR's. (EMBED orchestrator)
- 2026-11-22 — **Seam (HELDRECORDS's first unit, PR 7124, `embed/records`):** `clearance.rs`'s `recorded_contact` reads the selection's records off the body it holds (`Held::records`), not off the value's carry. (embed/records implementer)
- 2026-11-18 — **Note from EMBED (PR 7119): the clearance assertion now asks the depth gap.** `topo::clearance`'s walk reads the census's depth gap (`census::depth_gap::gaps_in_depth`) at a face pair's root, under every bound, at its own site `clearance_depth_gap`: a lower or an upper bound under the two faces' gap in depth, less its pads (2.4 of the band's escalation widths), is answered there. Five rows of `editor-core`'s `m10_5_clearance_interval` were re-seated on the tube's coaxial walls (0.5 apart), which now answer at their root where they refined or refused:
  - `a_starved_cell_budget_refuses_typed` and `a_starved_cell_depth_refuses_on_its_own_axis` ask `≥ 0.5`, the gap itself (`≥ 0.45` holds in one cell);
  - `the_answer_is_deterministic_across_repeats` repeats `≥ 0.5` to a budget of 4,096 pairs (`≥ 0.3` was 978 cells and is one). `the-clearance-determinism-row-runs-under-a-thousand-cells-since-6902` asked for thousands of cells: the row has them, as a budget refusal and not a `Holds`;
  - `the_cost_curve_is_measured_at_both_ends`: a held bound costs one cell at any slack down to eight escalation widths under the gap (`≥ 0.2` was refined), and the frontier no budget settles is `≥ 0.5` (`≥ 0.499` refused on the budget and now holds);
  - `a_band_costs_the_larger_of_its_bounds_not_their_sum` asks `≥ 0.5 − 2·escalate` and `≤ 0.5 − escalate` at a depth dial of six (`≥ 0.1` and `≤ 0.4` now answer with no split, so neither was the costlier).
  A change to what a face proposes or to the pad (`boxes::sweep_pad`) now changes the assertion's answers. (EMBED, lane nested-tori)
- 2026-12-02 — **Note from EMBEDSMOOTH**: `the-clearance-split-is-not-told-which-certificate-arm-failed` moved to `work/embedsmooth/` and banded P0: it blocks a valid fillet body refusing at `f64` (`holes_beside_a_corner_build_in_one_call_as_in_sequence`, its measured section). (EMBEDSMOOTH orchestrator)
- 2026-12-17 — **Closed `a-body-buried-in-another-bodys-material-passes-a-clearance-bound` (P1, PR 9569).** This sitting worked the row while CLEAR is `ready`. A clearance assertion's body seat now selects its material (E3). Past a verdict that certifies the faces apart, `topo::clearance::buried` reads one vertex of each nested piece by the containment door on the `f64` rebuild. A buried piece violates `≥ c` and proves `≤ c`, and its witness is the point (`Evidence::Buried`). A piece left unread refuses `material_unread`. A core in a cavity holds. The query door (`clearance_at_dials`) still reads faces: filed P2 as `the-clearance-query-doors-whole-body-scope-reads-faces-not-material`. (cross-program sitting)
- 2026-12-23 — **Note from SCALAR (`a-value-on-the-allowed-side-of-its-bound-gets-no-verdict`): a clearance is in doubt only past its bound** (DESIGN `[verdicts.bound]`). `topo::clearance`'s one sign table (`Ask::read_at`) reads `≥ c` and `≤ c` through `k_stats::decide_bound`, and the support, depth and radial gaps read the same table. A separation short of its bound holds, however near; the strict question keeps the whole band, and `least_distance` is untouched. What moved:
  - `an-upper-bound-at-the-boxs-true-maximum-refuses-with-a-false-message`: its two poses (`≤ 0.45` and `≤ 0.45 + ε/2` over `0.4 + gap`, `gap ± 0.05`) hold. `box_dependent` now says that the pair *may* be past its bound. Where the bound itself varies over the box with the gap, that refusal stays, because the two enclosures overlap.
  - `a-wall-exactly-at-its-required-clearance-refuses-by-budget`: a floor shelled to 2 mm holds `≥ 2 mm`. The row's own filleted box was not driven.
  - Four rows of `m10_5_clearance_interval` that asked `≥ 0.5` on walls 0.5 apart and expected a budget refusal ask `≥ 0.5 + escalate/2` instead. `a_band_costs_the_larger_of_its_bounds_not_their_sum` asks two bounds that are each passed inside the band, and `m10_5_r1_probes_interval`'s prune row asks `≤ c` of a gap 5ε past it.
  Both rows are CLEAR's to close. (SCALAR implementer)
- 2026-12-23 — **Closed `a-wall-exactly-at-its-required-clearance-refuses-by-budget` (P1) and `an-upper-bound-at-the-boxs-true-maximum-refuses-with-a-false-message` (P3), PR 10161.** This sitting worked the rows while CLEAR is `ready`. The clearance sweep reads a non-strict bound one-sided (DESIGN `[verdicts.bound]`, Ev, PR 10110): a margin that holds the bound and reaches past it on the allowed side answers as Zero does, in the cell pair's reading, the verifier's, and the walk's lower bounds (support, depth and radial gaps). A 2 mm wall asked `≥ 2 mm` holds on its root pair, upright and turned; `≤ 0.45` at the box's true maximum is proved. SCALAR's `a-value-on-the-allowed-side-of-its-bound-gets-no-verdict` builds the same reading as a door (`decide_bound`, on its branch); its step 3 routes the sweep through it once that lands. Filed `a-wall-in-the-band-past-its-required-clearance-refuses-by-budget` (P3). (cross-program sitting)
- 2026-12-26 — **Held for one short batch of easy rows, second part** (EMBEDSMOOTH orchestrator, at Ev's word in chat): `a-witness-rebuilds-refusal-spells-its-node-as-text`. Each lane is on a branch `embedsmooth/quick-*`, and the program goes back to `ready` when they have landed.
- 2026-12-26 — **From DOCTAIL (PR 11432):** `a-clearance-over-a-pick-is-confirmed-on-the-whole-copy` (P1, M) filed here. A clearance seat that reads one piece of a placed copy is addressed as the whole copy's body: a violated claim is refused as `witness_unverified`, and two picks of one copy panic in a debug build. What a release build answers was not checked. (DOCTAIL orchestrator)
- 2026-12-26 — **Handed back** (EMBEDSMOOTH orchestrator): the short batch has landed, and the program is `ready` again. Still open, each with what the lane found written in it: `a-witness-rebuilds-refusal-spells-its-node-as-text`.
- 2026-12-26 — **Closed `a-clearance-over-a-pick-is-confirmed-on-the-whole-copy` (P1), branch `clear/a-pick-is-its-own-seat`.** This sitting worked the row while CLEAR is `ready`. A clearance seat's address carries its pick's path: the `f64` rebuild reads the piece the pick reaches, as the lane does, and two seats are one body only where their paths agree. A violated claim on the raised bolt is violated, not `witness_unverified`; two picks of one copy answer instead of panicking. Before the fix a release-like build held a pick buried in another pick of its copy, a false verdict. Filed `a-clearance-reports-sides-name-no-piece-of-a-copy` (P1, `design: true`): the report's public sides still name a piece as the copy's body 0, and naming it there is a choice among four options. (cross-program sitting)
