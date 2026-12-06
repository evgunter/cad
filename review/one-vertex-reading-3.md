# Review b, third round: the same-side delta (PR 8191, frozen head `ecb3abda32`, delta from `0d8f3fc5cd`)

**Verdict: APPROVE-WITH-FIXES.** The bridge holds, term by term and by execution. With the guard
dropped (`mnoguard`), 12,066 random same-side pairs read, and none crossed. The search has teeth:
`mnoguard,mS` and `mnoguard,mfold` each read crossings it finds. No MAJOR. The fixes are rows and
texts (MINOR-1 to MINOR-4).

Probes: `mod crease_rows::review_probe_3b` (end of `injective.rs`). Evidence is in
`review/one-vertex-reading-3-b/`: the lane's patch, the mutant singles and pairs, the random search,
the fuzz replays, and the alone row on main. Run a mutant by applying the patch to the head's file,
inserting the module, and setting `TMP_MUT`. Line numbers are the head's. Band: zero `1e-9`,
escalation `1e-8`.

## Claims

1. **The bridge without the guard: HOLDS (sure, by derivation and execution).**
   - **Derivation** (`:1736-1785`):
     - **The ratio.** It is exact: `h = (h·â)â + (h·n̂)n̂` because `â ⊥ r̂`, and `tied_vertex.rs:175-178`
       projects the parting square to the ray. Over the leans, `cot` rises at `1/sin³ ≥ 1`.
     - **The slice shift.** `|s−s₀| ≤ ∫|v·r̂| ≤ ηL`, and `|z| ≥ σL`, so the two tied points lie at most
       `(ηₓ/σₓ+η_y/σ_y)|z|` apart.
     - **`s*`.** If `0` lies between the tied points, `s* = 0`. Otherwise `s*` is the nearer point, which lies in
       `[0, farther] ⊂` the other side's range.
     - **The split.** Each segment to `s*` lies in its own side's range, and since `s*` lies between the two
       points, `steepₓ|Δₓ| + steep_y|Δ_y| ≤ max·|Δ|`. Steps 3-4 cover `s*` with the arm pair that holds `[0, s*]`.
   - **The fold's form** (`:1879-1881`):
     - `steep = max`. `shift = |off|/sine`, where `off` is `f·r/(|f||r|)` (`η`) and `sine` is `departing`'s
       `|f·n̂|/|f|` (`:1410`, a magnitude).
     - The two shifts are summed, and the decide is strict: `Positive` at the enclosure, then `parts`.
   - **Executed under `mnoguard`:**
     - B's arm-end crossing refuses (the row). The arm-end family over `k ∈ [1e-9, 1.4]` at four arms
       reads up to `k ≈ 3.5e-4`, and none of those cross (`probe_b3_arm_end_family_over_k`). P1 and the
       skewed crossing refuse: `mnoguard` reds only the `k=10` control and the long-reach row.
     - **The random search** (`probe_b3_random_…`, 2×20,000 draws, seeds 11/22). The faces are corners
       along `±x̂` and conic arcs (corner or through, `1e-6…3` m, ruled with lean `±0.9`). Their skew is
       `1e-9…5` along the ray (the "large `|off|`" half goes to `k ≥ 1e-3`). The sides range from `1e-7` to
       `3` m (one much shorter), the lines from `1e-3` to `10` m, the arm from `1e-7` to `1`, and both
       `toward`s are tried.
     - Every reader is checked by Newton for a common point off the vertex, on the true ruled faces
       `γ(t) + l·(k x̂ + h)`. The result is **12,066 read, 0 cross**. The oracle finds B's crossing at
       `k = 0.9e-3` and none at `k = 0` (`probe_b3_the_crossing_check_…`).
     - **Teeth:** `mnoguard,mS` reads 1 crossing in 2,000 draws, and `mnoguard,mfold` reads 5. The `mS`
       one is a new witness: a `±1e-4` rad arc of radius `1.8e-4`, skewed `−0.74`, against an ellipse.
2. **`steep`: HOLDS, with a text error (sure).**
   - `steep` is the hull over every arm (`:2069-2072`): a corner's whole side, a through side's two
     arms, and a curve's `c.t` on both arms. `sine`, `off` and `lean` are each taken over the whole
     rectangle through `p.leaving`.
   - **An unbounded `steep` refuses, but not as `:1782` says.** `probe_b3_unbounded_steep_…` uses a circle
     over `(−0.1, 2.0)` with `off` exactly `[0,0]`:
     - `steep = [0, ∞]` (Trv), and under IEEE 1788 `[0,∞]·[0,0] = [0,0]`, so the fold is zero, not
       "unbounded below".
     - `opening` is still `None`, but only through the Trv decoration. The bend `[−∞, ∞]` refuses as well.
     - No row pins this (MINOR-3).
3. **The guard at reach: HOLDS (sure).**
   - `width` follows `s.axis()`, the same axis `leaving(s)` differentiates (`:2063-2066`, `:2963`). So
     `|f|·width` bounds every line's length, and `off·reach` bounds its run along the ray.
   - **The `k=10` control** pins only the narrowing: its bridge fold is about `0.1` against an excess
     of `0.3`, so it is sound to read.
   - **The long-reach row** reds under `mreach` and `mnoguard` alone, at its use site. `mreach` also reds
     the bridge row's "past the bridge" assertion.
   - **A's corollary** (`η < excess/K`) held only at the arm: with reach it becomes
     `η < excess·arm/(K·reach)`, which binds nothing when the reach is under the arm. Nothing cites it
     (grep).
4. **`mraw`'s algebra: HOLDS to leading order (likely).**
   - The gap is `|lean|·(1−√(1−η²))`, which is **at least** `|lean|η²/2` and at most `η²`. "At most `η²/2`"
     (`:2093`) is true only as the leading term (NOTE-1). With `η²` the cell bound loses a factor `√2`.
   - **Reachable?** The cells are: `Depth 40` subdivides a metre face to micrometres. But under the
     guard every line's slice shift is at most `zero`, so a crossing inside such a cell lies within
     `steep·zero` of the ordered places: the conceded first-order band. **Not built.**
5. **Mutants: HOLDS; the rows' census is miscounted (sure, run).**
   - **Singles.** All 21 ran over all 475 `injective::` rows. Each reds exactly the rows in the body's table.
   - **Pairs.** All 210 ran over the union of the singles' 25 red rows, and every pair reds at least
     one (`mutants-pairs.txt`).
   - **The `mS` question.**
     - Under the guard a line runs past its side by `η·L ≤ zero`, so per-face steep errs by at
       most `steep·zero`: band-sized.
     - `mS` alone in the random search: 88 read, 0 cross.
     - So no input crosses beyond the band where the guard admits and per-face steep is wrong. The
       bridge row is the strongest kind of row available here, and the `mnoguard,mS` witness above
       could be a second.
   - **The join row.** Its three assertions are independent. Each input breaks one premise: ends `[3,3]`,
     a direct `join_smooth` on opposed tangents, a line carrier. Each also holds the others, as the
     control shows.
   - **MINOR-2.** "Every guard rests on two rows or more except `mends`, `mopp`, `mjconic`" is false:
     `mS`, `msag`, `mpsi`, `mplace` and `mconic` each red exactly one row.
6. **ε rows: HOLDS for the 475; the arm-end row is weakened at CI's ε (DEMONSTRATED, MINOR-1).**
   - All 475 pass at `1e-6`, `1e-9` and `1e-12` (`CAD_TOLERANCE_EPS`), and the crossing refuses at all three.
   - The control's gate `escalate < 0.006·1e-6` (`:46442`) is **false at `1e-9`**, yet `arm_end(0.0)` reads
     there (`probe_b3_arm_end_control_at_this_eps`: gated only at `1e-10` and below). So CI, at `1e-9`,
     asserts only the refusal, which an everything-refuses regression keeps green.
   - The doc ("`ε` under about `1e-9`", `:46438`) and the body ("asserted only where the band passes")
     do not match the gate. The right gate is the excess: `escalate/1e-6 < 0.012`.
7. **Nothing certifies that should not: HOLDS (sure).**
   - `fe1584b839..ecb3abda32` adds doc lines to `lean` and `crease_rows` test code; no code changes.
   - **Re-tally of the lane's files.** The base and `final2-census-head` are 3159 asks each:
     2926 Embedded, 97 Crosses, 136 Refused (2 Budget, 70 Vertex, 64 Edge). They are sorted-identical,
     with the Crosses byte-identical.
   - **The alone row on the head:** PASS (16 Embedded). `mnoguard` is green and `mnocurve` red. CI also
     ran it: PASS (5/9 of the slow set).
   - **Main certifies none of the 16.** I ported the row to `origin/main` `0de5e9be8`, printing instead
     of asserting: 8 `Budget{Depth 40}` and 8 `Uncertified{4v1 …}`, with 16 asked.
   - The rest of the door was not re-run (the delta is code-free).
8. **The texts: HOLD in substance (likely).**
   - **`tied_parted`'s bridge doc** is right except for `:1782` (claim 2).
   - **`lean`'s doc:** NOTE-1.
   - **The module concession** names the crease, but conditions it on the guard ("only for faces…",
     `:184`), which the doc calls not a premise (MINOR-4).
   - **The P3 re-scope** is accurate, and its citations are right (`:1868`, `:1812`, `:2044`).
   - **The body's round-2 account and "P1 attempted, not reachable"** match the three constructions as
     described. I did not re-try them.
9. **CI: HOLDS (sure).**
   - Run 47656614099. Kernel is red only on the plate row (slow set, 1/9 failed). App, corrupt input,
     lint and mesh budget are green.
   - **The seed `0x2d05bfe7eae550c3`** replays red identically on head and base (release, effort 1):
     `split_reduce` → `pcurves/site.rs:407`, "HalfEdgeKey(3v1) is a member of its own loop". The row is
     main's open P2, `work/charttail/a-split-reduce-on-a-torn-body-panics-at-pcurves-unreachable-own-loop.md`.

## Findings

- **MINOR-1 (DEMONSTRATED):** B's arm-end row asserts no control at CI's ε (claim 6).
- **MINOR-2 (DEMONSTRATED):** the body miscounts the single-row mutants (claim 5).
- **MINOR-3 (DEMONSTRATED):** `:1782`'s account of the unbounded `steep` is wrong when `off = [0,0]`.
  The refusal rides on the decoration and the bend, and no row pins it.
- **MINOR-4 (likely):** the module concession (`:184`) scopes the crease's concession to the guard. When the
  P3 drops the guard, that sentence must change, and the P3 does not name it.
- **NOTE-1 (sure):** `lean`'s "less by at most `η²/2`" is the leading term. The exact bound is `η²`.
- **NOTE-2 (brief premise):** I found no `work/embedcorner/log.md` entries from 09:48Z on 2026-12-06,
  on the PR branch, `embedcorner/briefs` or `embedcorner/orchestrator`: the last entry is 01:28Z. The
  log claim is unread.

## Style

Questions exercised: Q1, Q2, Q3, Q4 and Q6. Q5 and Q7 were in passing. Q8: I read `tied_parted`
through `lean` whole, and the delta's rows, not the file.

- **Q4, `:46246` (sure).** The skewed row's doc says "Red if … (`mfr` with `mraw`)". `mfr` no longer
  exists; `mside` and `mnoguard` red it.
- **Q3 (sure).** The guard is a narrowing that two rows pin, but no row pins it as unneeded:
  `mnoguard`'s crossings-free claim has no row. A deterministic slice of the random search (a few
  hundred draws, under a test-only switch) would be the bridge's witness past the guard, which the P3
  asks for.
- **Q2, `:1786-1799` (likely).** "A narrowing, not a premise" is argued at length, while the module
  concession treats the guard as a premise (MINOR-4). Two homes give two stories.
- **Q1, `:2069-2081` (likely, carried).** There is still one quantity in two spellings: `slope`
  (`c1·a/c1·r`, unnormalised) against `steep` (normalised by `|r|/|a|`). `off` divides by `|r|`, while
  `lean` and the fold assume a unit frame.
- **Q6 (likely).** The arm-end gate (MINOR-1) is this round's version of the round-2 pattern: a
  condition written in one quantity (`0.006`, the lean) for a claim about another (`0.012`, the excess).
