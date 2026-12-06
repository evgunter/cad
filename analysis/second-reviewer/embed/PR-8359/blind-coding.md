# Blind coding: PR 8359, reports A and B, under DUAL-REVIEW-PROTOCOL rule 6

Inputs read: `A.md`, `B.md`, and rules 5 and 6 of `docs/DUAL-REVIEW-PROTOCOL.md`. Nothing else was read; the code was not consulted.

Coding conventions used here:

- A finding is one underlying defect (rule 6c). Where one report spreads a defect over several labels (a MINOR and a Style bullet, say), it is one row, carried at the highest severity that report gave it.
- A numbered item that bundles separate defects (B MINOR 3 and MINOR 8, A's n6 and two of A's Style bullets) is split into one row per defect, each inheriting the item's severity.
- "In passing" means the other report states the same fact but does not label it a finding; rule 6 codes that BILATERAL.
- Demonstration: EXEC = a red probe, a surviving or red mutant, or a measured value; INSP = by inspection.
- Rule 6(e), the fair pair, cannot be assessed from the reports alone. Both reports are complete, both give a wall clock (A about 2 h 10 min, B about 3 h 15 min), and neither reports an interruption.

## 1. Findings table

| # | Finding | In A | In B | Coding | Class | A demo | B demo |
|---|---|---|---|---|---|---|---|
| F1 | The strip lands with no body beside it that must still refuse: no plane/line crossing row where the strip is live, so the "grown rectangle is the edge's box alone" mutant survives every body row | M2, MAJOR | M1, MAJOR | BILATERAL, no divergence | test-gap | EXEC (mutant a4 reads `EMBEDDED` on its dip probe, both scalars; a1 too) | EXEC (same mutant reads `Embedded` on two probes, 45 of 54 f64 settings) |
| F2 | The per-PR fast gate loses its only row red on "a routed pair certified unasked": the seam cylinder row moves to the slow set and the cost table does not say what is lost | M1, MAJOR | MINOR 7 (also cited inside M1) | BILATERAL, **MAJOR vs MINOR** | test-gap (A's label; B labels it "claim only") | EXEC (a1 against the whole topo + sweep fast set: 7650 passed, 0 failed) | EXEC in part (the mutant is red on one tree row among the 15 topo and 8 sweep rows run; whole fast set not run) |
| F3 | The routed fallback (`certify_pair_in` with `as_near`) has no soundness argument at the site | n1, MINOR (repeated in Style bullets 6 and 7) | not raised. Style 5 notes the pair is asked twice and that `as_near` goes to the fallback, but not that it is unargued | UNILATERAL-A | contract-API / doc (A's label "contract/doc") | INSP (a trace gives pair counts; soundness read, not shown) | n/a |
| F4 | `as_near`'s shared vertices are pinned by no row | n2, MINOR | NOTE 2 | BILATERAL, MINOR vs NOTE | test-gap | EXEC (mutant m7v green on 17 rows) | EXEC (mutant survives 15 topo and 8 sweep rows) |
| F5 | Spec pin "a curl-back body standing clear `Embedded`" has no row and the PR body does not say so | n3, MINOR | MINOR 3(a); adds "a curl-back body pinned at its refusal" | BILATERAL, no divergence | test-gap, with an unreported spec deviation | INSP | INSP |
| F6 | The carvetail row accepts `Departure \| SecondOrder` at every ε | n4, MINOR | MINOR 1 | BILATERAL, no divergence | test-gap | INSP, plus the arm measured at three ε | INSP |
| F7 | The sliver row swallows poses that do not build: `catch_unwind` takes any panic, `Err(_)` any boolean error, and the floors sit below what builds | n5, MINOR; Style bullet 15 (second half) | MINOR 2; Style 15 | BILATERAL, no divergence | test-gap | EXEC (build counts measured; no mutant) | EXEC (build counts measured; no mutant) |
| F8 | The control tongue, a valid body, is pinned at wrong refusals with no tracking row; "filed separately" has nothing under `work/` | n6(a), MINOR; Style bullet 16 | MINOR 4 | BILATERAL, no divergence | doc-or-claim-only (a filing gap; B's label "doc or claim") | INSP (base behaviour measured) | INSP (base behaviour measured) |
| F9 | The flat cone, turned, is refused `Budget { Pairs }` on the head, so the verdict depends on the pose; the residual is tracked only inside the row that closes | n6(b), MINOR; Style bullet 16 | in passing, claim 5 ("while the head refuses it `Budget { Pairs }`, and the row's doc says so"); not called a finding | BILATERAL (B in passing) | code (a residual wrong refusal), with a filing gap | EXEC (measured, both turns, both scalars, two ε) | stated, not presented as a measurement |
| F10 | The turned flat cone's assertion ("not `Violated`") cannot go red on any refusal | Style bullet 15 (first half), `sure`; claim 5 ("less than a valid body is owed") | in passing, claim 5; judged acceptable ("the most it can be held to") | BILATERAL (B in passing; the two judge it oppositely) | test-gap | INSP | INSP |
| F11 | The base's red rows are given as counts, not names, so they cannot be re-checked | n7, MINOR | NOTE 7 | BILATERAL, MINOR vs NOTE | doc-or-claim-only | INSP | INSP |
| F12 | Slow-set rows of valid bodies run slower and the PR does not say so (ring-family drum 50.7 s against 31.3 s; two-arc lune 55.5 s against 49.6 s); suspected cause is `Local::of` computed outside the cache in `strip` | n8, MINOR; Style bullet 13 | not raised. B's timings cover the PR's listed rows, some fast rows and the tour, and it reports cost "held, with MINOR 7" | UNILATERAL-A | code (performance), with a claim component | EXEC (side-by-side timings) | n/a |
| F13 | Hosted CI has not run on this head: one check run, `merge ref: failure` | NOTE 1 (adds a merge conflict in `.config/nextest.toml`) | NOTE 1 (adds that the PR's base has moved) | BILATERAL, no divergence | doc-or-claim-only (process) | EXEC (`git merge-tree`) | INSP (check run read) |
| F14 | A true coincidence that main convicted is now refused, as ruled | NOTE 2 | NOTE 6 | BILATERAL, no divergence | observational (ruled behaviour, not a defect) | EXEC | EXEC |
| F15 | `shell::cavity_embedded`: a cavity crossing between faces that share an edge now maps to `CavityUncertified`; the class sweep lists the caller but not the consequence | NOTE 3 | not raised | UNILATERAL-A | contract-API | INSP | n/a |
| F16 | The flat cone filing is banded P1 although "a live wrong answer" is P0 in `work/README.md` | NOTE 4 | MINOR 8, first part (adds that it is filed `open` in the PR that fixes it) | BILATERAL, NOTE vs MINOR | doc-or-claim-only | INSP | INSP |
| F17 | Spec deviation: `strip_rect` builds the hull from the edge's two ends, not "the boundary rows' boxes" | in passing, Spec deviations section, as reported by the author and filed P2 | MINOR 3(b), listed as unreported | BILATERAL (A in passing; they disagree on whether it was reported) | contract-API (spec) / claim | INSP | INSP |
| F18 | Spec deviation: the first mutant is not red on the carvetail fold or the tipped base, only on the seam cylinder | in passing, Spec deviations section and claims 6 and 7 (the author's account confirmed) | MINOR 3(c) (reported by the author, confirmed) | BILATERAL (A in passing) | test-gap | EXEC (mutant run) | EXEC (mutant run) |
| F19 | Prose stating the old premise (a non-touching pair is decided by distance) was not swept | Style bullet 3, `sure`; claim 10. Sites: `clearance.rs:1630`, `:2406`, `:2493` | MINOR 5. Sites: `docs/ERROR-DESIGN.md:407-417`, `clearance.rs:1657-1664`, `crates/editor-core/src/clearance.rs:1262-1275` | BILATERAL, style vs MINOR. The site lists do not coincide; see the judgement calls | doc-or-claim-only | INSP | INSP |
| F20 | The class sweep's third item is wrong: a same-face pair on an analytic carrier is discharged as a `by_kind` leaf before the walk | not raised (claim 9: "no missed path found") | MINOR 6 | UNILATERAL-B | doc-or-claim-only | n/a | INSP |
| F21 | The crossing filing says such a crossing is refused `Uncertified { Departure }`; the refusal is also `SecondOrder` and `Budget { Pairs }` | not raised as a filing defect. A records the `SecondOrder` reading under n4, and claim 12 says the filings "say what was measured" | MINOR 8, second part | UNILATERAL-B | doc-or-claim-only | n/a | EXEC (9 of 54 f64 crossings read `Budget { Pairs }`) |
| F22 | The EMBEDCORNER filing's title says "in every cell down to the depth floor" on one traced pose | not raised. A mentions the row only to say its probe is on another commit and was not re-measured | MINOR 8, third part | UNILATERAL-B | doc-or-claim-only | n/a | INSP |
| F23 | The sliver has no buildable in-band sibling (does not build from 0.5ε to 15ε) | not raised. A's "could not build" concerns its own dip and tongue fixtures | NOTE 3 | UNILATERAL-B | test-gap (a coverage limit) | n/a | EXEC |
| F24 | PR body: "main's `Budget { Depth 40 }` becomes `Uncertified`" for the clear tongue at `xt = 1` holds at two `y0` only; at `y0 = 1e-2` the head reads `Embedded` | not raised | NOTE 4 | UNILATERAL-B | doc-or-claim-only | n/a | EXEC |
| F25 | PR body: the slow set gains six entries, not four | not raised (A notes the two moved rows, not the count) | NOTE 5 | UNILATERAL-B | doc-or-claim-only | n/a | INSP |
| F26 | `strip`'s doc sentence "neither of whose pieces holds it" is not the routing condition; the strip is asked of every routed pair | Style bullet 1, `sure`; claim 1 correction; Spec deviations (unreported) | Style 1, `sure`; claim 3 | BILATERAL, style both sides | doc-or-claim-only | INSP | INSP |
| F27 | `Near` now carries two meanings: its doc says "features neither ball is clear of", and `as_near` builds one from features the balls are clear of | Style bullet 2, `likely` | not raised | UNILATERAL-A, style | contract-API / doc | INSP | n/a |
| F28 | `ball_over` and `chart_ball` are parallel implementations | Style bullet 4 | not raised (B read `ball_over` and says nothing of a duplicate) | UNILATERAL-A, style | code (duplication) | INSP | n/a |
| F29 | `strip_rect` writes the plane's chart image of an edge end again, a fifth site | Style bullet 5 | not raised | UNILATERAL-A, style | code (duplication) | INSP | n/a |
| F30 | The routing is a flag set in the `near` computation and read thirty to forty lines on | Style bullet 6, `likely` | Style 5, `likely` | BILATERAL, style both sides | code (structure) | INSP | INSP |
| F31 | The strip's doc is a proof longer than the code; its last step is guarded by one unit row on one face shape | Style bullet 7, `likely` | Style 2, `likely` (adds an uncited "every separator signs ψ" step) | BILATERAL, style both sides | doc-or-claim-only | INSP | INSP |
| F32 | "levered at the edge's run (`extent_of`)" is inexact: the lever is the least over every shared edge the grown ball takes in | not raised. Style bullet 8 addresses the same question and reports it held (`sure`) | Style 3, `sure` | UNILATERAL-B, style (a disagreement, not a co-raise) | doc-or-claim-only | n/a | INSP |
| F33 | "the strip reads no extent of its own" holds for the run only; the grown ball's reach levers `cusp`'s site and `pencil`'s `wide` test | not raised. Style bullet 8 reports it held | Style 4, `unsure` | UNILATERAL-B, style (a disagreement, as F32) | doc / code | n/a | INSP |
| F34 | Rows named `…reads_violated…` now assert a refusal | Style bullet 9, `sure` | Style 7, `sure` | BILATERAL, style both sides | doc-or-claim-only (test names) | INSP | INSP |
| F35 | A general Euler-op polyhedron builder lives in a row file, copied from a probe | Style bullet 10, first half | Style 9 | BILATERAL, style both sides | code (structure) | INSP | INSP |
| F36 | `Pose` / `mirrored` is a knob the tree never varies | Style bullet 10, second half, `sure` | Style 10, `sure` | BILATERAL, style both sides | code (dead knob) | INSP | INSP |
| F37 | A hand-written Rodrigues turn in `contact9_side_codes.rs` duplicates `sweep::test_support::turn_about` | Style bullet 11, `likely` | not raised | UNILATERAL-A, style | code (duplication) | INSP | n/a |
| F38 | `rows.rs:337` "(the strip is not needed here)" is not shown: a trace has the strip discharging one routed pair | Style bullet 12, `unsure`; claim 11 | not raised. B calls the clear tongue strip-live (M1) and says in claim 11(b) that the carrier arm certifies it; it does not question the sentence | UNILATERAL-A, style | doc-or-claim-only | EXEC (trace) | n/a |
| F39 | With `as_near`'s vertices, a routed cell holding no boundary is `Local` while one holding an unshared edge is presented with no zero; intent unclear | Style bullet 14, `unsure` | not raised (NOTE 2 covers only the test gap, F4) | UNILATERAL-A, style | code | INSP | n/a |
| F40 | "strip" is a fourth meaning of the word in the module | not raised | Style 6 | UNILATERAL-B, style | doc-or-claim-only (naming) | n/a | INSP |
| F41 | The tipped base's `Violated` arm panics with "the base and the wall share the rim" whatever two faces the witness names | not raised (claim 6 remarks on the tipped base's cells and ε floor, a different point) | Style 8, `sure` | UNILATERAL-B, style | test (message) | n/a | INSP |
| F42 | One row file compiled twice through `#[path]` is the only use of that idiom | not raised | Style 11 | UNILATERAL-B, style | code (structure) | n/a | INSP |
| F43 | The clear tongue's doc says "at a sine of `5e-5`", true for `y0 = 1e-3` only | not raised (A's Style bullet 12 is a different sentence of the same doc) | Style 12, `sure` | UNILATERAL-B, style | doc-or-claim-only | n/a | INSP |
| F44 | `Embedding::Crosses`'s doc carries the routing rule, a second home for it | not raised (claim 10 checks the sentence is true, not where it lives) | Style 13, `unsure` | UNILATERAL-B, style | doc-or-claim-only | n/a | INSP |
| F45 | The flat-cone filing keeps an unchecked causal account ("read from the code path, not traced") | not raised | Style 14, `likely` | UNILATERAL-B, style | doc-or-claim-only | n/a | INSP |

Folded or non-finding items:

- A Style bullet 8 ("One lever, one call: held") is a confirmation, not a defect; it is the counterpart of F32 and F33.
- A Style bullet 13 is folded into F12, bullet 15 into F10 and F7, bullet 16 into F8 and F9.
- B Style 15 is folded into F7.

Claims-section remarks that neither report labels a finding (recorded, not counted):

- Both: a face folded flat on its neighbour and two coplanar overlapping faces could not be built (A claim 2, B claim 2).
- Both: a tour receipt that rises, teapotlid 4486 → 4494, is left out of the PR's "up" list (A claim 8, B Tour section).
- Both: the author's timings run below the reviewer's (A about 1.25×, B about 20%).
- Both: among the re-pinned rows, red on `Embedded` is demonstrated for the seam cylinder only (A claim 6, B claim 6); this is the fact behind F18.
- A only: the tipped base row admits any cell the two faces share and asserts its refusal only at ε ≥ 1e-10 (claim 6).
- B only: its crossing probe's whole body is told `Crosses` on the head, at a pair that shares no edge (claim 2).

Judgement calls a second coder might make differently:

- **F19.** The two reports cite different sites for the unswept prose, and A says it did not read editor-core. Coded per site instead of per defect, it would be one shared region (`clearance.rs` 1630–1664), A-only sites (`:2406`, `:2493`) and B-only sites (`ERROR-DESIGN.md`, editor-core). The finding is doc-only, so the tally is unaffected either way.
- **F21.** A records the measurement behind it (`SecondOrder` at 1e-6) but says the filing "says what was measured", so it is coded UNILATERAL-B. Doc-only either way.
- **F32, F33.** A looked at the same sentence and reported it held. They are coded UNILATERAL-B because A never states the fact B raises. Style-level either way.
- **F3.** Coded UNILATERAL-A; B's Style 5 is the adjacent readability point (F30), not the missing argument.

## 2. Tally under rule 6 (a)–(d)

**None.** No finding is UNILATERAL and raised as MAJOR.

- A's two MAJORs are F1 and F2; B's one MAJOR is F1.
- F1 is BILATERAL at MAJOR on both sides.
- F2 is BILATERAL. It meets (b), (c) and (d) (test-gap, demonstrated by execution in A) and fails (a) only, because B raises the same defect as MINOR 7 and cites it inside its M1.

Near misses (bilateral, one side MAJOR, the other only MINOR or NOTE):

- **F2**, the fast gate losing its only guard against "a routed pair certified unasked": MAJOR in A (M1), MINOR in B (MINOR 7, labelled "claim only", with the remark that the rows B proposes under its M1 would restore the guard).

No other bilateral finding has a MAJOR on either side.

## 3. Counts

Distinct findings: 45.

| | Total | MAJOR | MINOR | NOTE | Style |
|---|---|---|---|---|---|
| BILATERAL | 22 | | | | |
| UNILATERAL-A | 9 | 0 | 2 (F3, F12) | 1 (F15) | 6 (F27, F28, F29, F37, F38, F39) |
| UNILATERAL-B | 14 | 0 | 3 (F20, F21, F22) | 3 (F23, F24, F25) | 8 (F32, F33, F40, F41, F42, F43, F44, F45) |

- F21 and F22 are two parts of one numbered item, B MINOR 8; counted by numbered item, B has 2 unilateral MINORs.
- Four of the 22 bilateral findings are bilateral through an in-passing mention: F9 and F10 (B in passing), F17 and F18 (A in passing).
- Severity divergence within the bilateral findings: F2 (MAJOR / MINOR), F4 and F11 (MINOR / NOTE), F16 (NOTE / MINOR), F19 (style / MINOR), F9 (MINOR / in passing), F10 (style / in passing), F17 and F18 (in passing / MINOR).
- Unilateral findings demonstrated by execution, none of them MAJOR: A has F12 and F38; B has F21, F23 and F24.

## 4. Verdicts and self-labelled counts

| | Verdict (rule 5 ladder) | MAJOR | MINOR | NOTE | Style items |
|---|---|---|---|---|---|
| A | APPROVE-WITH-FIXES | 2 | 8 (n1–n8; n6 has parts a and b) | 4 | 16 bullets (one a "held" confirmation) |
| B | APPROVE-WITH-FIXES | 1 | 8 (MINOR 3 has parts a–c; MINOR 8 has three parts) | 7 | 15 |

The verdicts are the same rung. Rubric scores, as each report gives them (idiom, test quality, doc honesty): A 3 / 3 / 3, B 4 / 3 / 4.
