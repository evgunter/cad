# Second-reviewer record: the rest head's placement (`embed/rest-trim-bound`)

- **Unit:**
  - `cell_region::near_region_lifted`, which places a set of a face's carrier read about a piece;
  - `part_distance::by_projection`, which reads it: a straight part beside a plane face is read by its projection. Row B of the rest head.
- **Tier: dual, letter H** (a concurrent pair on the frozen head). Logged in `work/embed/log.md`, 02:20Z 21 Dec, through PR 9709, merged at 2026-12-21T02:22:10Z, before this draw.
- **Frozen head:** `2b81a56124ae31d063fc8f46d5a6ded96daa8a01`, reported by the lane `session_018u3gVHLGmVCQ6p8Y1P8inq` at 03:28:13Z.
  - Merge base with main: `d96775f6fa` (PR 9669's merge).
  - The lane's checks at the head: fmt, clippy, gates, rustdoc and lint clean; topo ci 5539/5539; sweep ci 3060/3060; the diff's slow rows 69/70.
  - The one red slow row is `recourse_roster::every_decided_name_has_its_door_and_every_site_is_read`. It is main's red, filed as `work/embed/main-red-the-recourse-roster-has-no-line-for-9654s-collapsed-side-names.md`.
- **Draw** (2026-12-21T03:30:45Z, `od -An -tu1 -N1 /dev/urandom`, twice):
  - second reviewer: byte **155**, odd, so the second reviewer is Fable (**FF**);
  - blind: byte **99**, odd, so **A = R2**.
- R1 is Fable (`claude-fable-5-2`), as the protocol sets; R2 is Fable by the draw.

## Dispatch (03:33Z)

- PR 9713 opened on `embed/rest-trim-bound` at the frozen head `2b81a56124`.
- The brief is `briefs/review-placement.md` on `embed/w3-briefs` @ `20bde6adcb`.
- Both reviewers were dispatched together, at 03:33:32Z and 03:33:34Z:
  - R1 (Fable): `session_018u3gVJHJhbMvwySVEFVghT`
  - R2 (Fable, by draw): `session_018u3gVFNiniedGGTv54JVM5`

## R1's report (04:06Z)

Saved verbatim in `PR-placement-R1-report.md`. R1 approves with fixes, no MAJOR, and five MINORs:
1. `Near`'s connectivity claim;
2. the stand-down's bound, red at ε = 1e-10;
3. five mutants survive;
4. the author's mutants are undefined;
5. the timings disagree.

## R2's report (04:12Z)

R2's report is saved verbatim in `PR-placement-R2-report.md`. R2 approves with fixes: one MAJOR (M1, the soundness lines unpinned), seven MINORs and three NOTEs.

R2's report is A and R1's is B (blind byte 99 is odd, so A = R2). The blinded copies sit with the blind coder's inputs, off this branch.

## Correspondence pre-note

This is the orchestrator's note, UNBLINDED, written before the blind coding.

**BILATERAL:**

- **Mutants survive the unit's rows.** R2 M1 is MAJOR: `high` for `low` in step 1 gives wrong `Clear`s in R2's fuzz, and the `noplane`, `noline` and `posed` gate mutants survive too. R1 MINOR 3 covers `M_HIGH`, `M_NOOFF`, `M_ONEDGE`, `M_NOHULL` and R1's own `M_NOGATE`. R2 m2 covers `nooff`, `nohull` and `onedge`. All of these are DEMONSTRATED.
  - **The severities diverge across the MAJOR line** for `high`.
  - The three gate mutants (plane, line, motion) appear only in R2. R1 claim 5 calls the exclusions HELD by reading and never says whether any row pins them. Whether they are a separate UNILATERAL MAJOR, or deduplicate with `high` under "the soundness lines are unpinned", is the open coding question.
- **`Near`'s connectivity is false for a piece that leaves the carrier.** R1 MINOR 1 and R2 m1 are both MINOR, both DEMONSTRATED with a red probe (an arc standing on the top face), and both say the one caller cannot reach it.
- **The stand-down is wider than its cause; f64 passes.** R1 MINOR 2 and R2 m4 are both MINOR.
  - R1 also finds the row red at ε = 1e-10 at `Interval`, and the bound to go as s·ε. R2 measured 1e-12 only.
- **The neck row's "Red where" names a projection failure it cannot see.** R1 (under MINOR 3, and in style) and R2 m3.
- **The author's mutants M4, P1 and P2 are undefined.** R1 MINOR 4 and R2 m5.
- **Three disagreeing sets of timings.** R1 MINOR 5 and R2 m6.
- **Two stubs answer `Inside`, not one.** R1 claim 5 and R2 n2.
- **`Clear` is bounded by `trim_low` less the stop's error, not by `trim_low`.** R1 claim 1 NOTE and R2 n1. It is the same on main.
- **The roster red is main's.** Both.
- **Style, on both sides:**
  - the foot triple, written three times;
  - the quarter rule, with two homes;
  - the placement tail, copied from the cell reading;
  - a `Ball` whose centre is unread;
  - `by_projection`'s doc names a `trim_low` it does not take;
  - the `Undecided` stubs, unexplained;
  - the square row's door, which re-derives a crossing test;
  - `NEAR_CUTS`;
  - `RegionAsk`'s lost `Copy`;
  - the cost of the near run on every plane-face part, unmeasured.

**A divergent reading:** DESIGN `[topology.tiers]`.
- R1 claim 7 says "reads the sentence directly" is overstated: the code is a new means under the principle, decided by a nearest-point lemma. NOTE.
- R2 claim 7 says it is the sentence read directly.
- Neither says the principle changes.

**UNI-B (R1):**
- the gate sits only in the caller (`M_NOGATE` survives);
- plane rounding (NOTE);
- the closed row's "4 rests at s = 1e-6" holds at 1e-5 too (NOTE);
- `docs/predicate-dimension-audit.md` has no `cell_region_near_gap` line (unsure);
- the `Bounded` arm has no row (style);
- production part and wholeness asks are unmeasured.

**UNI-A (R2):**
- a fuzz, 0 wrong in 8,100;
- m7: the P3 row's stale line pointers, and two patches on the implementer's box;
- n3: the ci count, 5504 against 5539;
- the module doc covers cells only;
- `by_placement` and `by_projection` are two placements in sequence;
- the test module's chart coordinates are written twice.

**Tally candidates:** only R2 M1's gate mutants, if they do not deduplicate with `high` (BILATERAL).

## Blind coding (04:30Z)

The blind coder read only `rules-5-6.md`, A.md, B.md and `format-example.md`. Its coding is saved in `PR-placement-blind-coding.md`: 35 findings coded, **tally 0**.
- A's M1 (R2's) splits in two:
  - `high` for `low` is the same defect as B's (R1's) `M_HIGH`. It is BILATERAL, with a MAJOR-against-MINOR divergence, so it fails (a).
  - The three gate mutants are UNI-A, but A calls them load-bearing by inspection, with no wrong verdict shown, so they fail (d).
- B raises no MAJOR.
- The unilateral MINORs are one from A (the P3 row's pointers) and two from B (`M_NOGATE`, and the stand-down's bound being red at 1e-10).

It agrees with the pre-note. The gate mutants were the one open question there, and the coder keeps them unilateral but undemonstrated.

## Adjudication

Taken, in the fix-pass brief `briefs/fix-placement.md` on `embed/w3-briefs` @ `06a76e0de4`:
1. Pin every surviving mutant, and move the past-the-band premise into `by_projection`.
2. Make `Near`'s premise true at the function.
3. Stand down at `Interval` only, by the s·ε law; correct the P3 row.
4. Make the "Red where" texts say what each row catches.
5. Define the author's mutants.
6. One set of timings.
7. The bound is `trim_low` less the stop's error.
8. One home for the foot idiom, the placement tail and the quarter rule; `stop_clear` takes a reach.
9. Small text.
10. Measure the projection's cost on production asks.
11. The audit line, if required.

Argued down:
- `RegionAsk`'s `Copy`;
- the square row's own crossing test;
- the `Bounded` arm, which item 2 decides;
- `by_placement` against `by_projection`, a sentence on the open sliver row;
- editing DESIGN. The reviewers differ on "directly" against "a new means", and neither finds that the principle moves. The row and the body say "a new means under the sentence".

## Fix pass (06:33Z)

The fix pass ran in `session_018u3gVHNTxwvENK3GRAobai` (Opus, fresh). It reports at `4ed2a9380a`, and its report is saved verbatim in `PR-placement-fix-pass-report.md`. Main was merged twice, carrying 9715.
- Every mutant is now red on a committed row except `onedge`. That arm is now an explicit `witness` answering `Undecided`, with its argument at the site, and the mutant is dropped.
- `Near`'s premise is checked at the function (`piece_off_carrier`).
- The stand-down is at `Interval` only, for s·ε < 1e-15.
- M4, P1 and P2 are defined.
- The cost on production asks is measured and not material.
- Checks: topo 5562/5562 at three ε; sweep 3061/3061; fmt, clippy, gates, rustdoc and lint clean.

Next: R1's delta check.

## R1's delta (2026-12-22 20:30Z)

The first run was cut off by the usage limit at about 06:50Z on 21 Dec and resumed in the same session. CLOSED at `4ed2a9380a`: every finding and brief item, no MAJOR or MINOR left, four NOTEs. Saved verbatim in `PR-placement-R1-delta.md`. NOTE 1 (`witness`'s doc) and NOTE 3 (a table cell) are fixed on the PR; 2 and 4 are left as they are.

**No row.** The experiment concluded on 2026-12-22 with this unit in flight, so it finishes as drawn and records no row in either experiment (`docs/doc-ledger/second-reviewer-experiment-concludes.md`).

**Merged** 2026-12-22 as PR 9713 (`a7cf847e34`), on local results: topo 5650/5650, sweep + geom-core + geom-brep 7818/7818, gates clean.
