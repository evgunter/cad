# Review 3a: the one vertex reading, the same-side delta (PR 8191, frozen head `ecb3abda32`)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. The bridge holds without the guard, by inspection and by a randomized
search with a geometric checker. The search finds crossings under `mnoguard,mfold` and `mnoguard,mS`, and none under
`mnoguard` alone. The fixes are text and rows (MINOR-1 to MINOR-5).

Probes: `embedcorner/review-one-vertex-reading-3-a`, `crease_rows::review_probe_3a` (end of `crease_rows`, on the head
with `final2-mutants.patch` and `final-gate.patch` applied, both inert unless `TMP_MUT`/`TMP_GATE` is set). Raw
outputs are under `review/r3a/`. Line numbers are the head's. ε = 1e-9 unless stated.

## Claims

1. **The bridge, without the guard: HOLDS** (likely by inspection; sure that none was found by search).
   - **Term by term.** The ratio `(f·â)/(f·n̂)` is exact for any `f·r̂`, since `n = r×a` and the tie's parting is
     square to its ray (`rest_facts.rs:133`). `λ ↦ λ/√(1−λ²)` has slope `(1−λ²)^−3/2 ≥ 1` on either side of ψ. The
     slice shift is `|s−s₀| ≤ ηL ≤ (η/σ)|z|`. Both cases of the bridge give `s*` with `[s₀ˣ,s*] ⊂ Iₓ` and `[s*,s₀ʸ] ⊂
     I_y`, because each `I` is an interval holding 0. So `x_Y − x_X ≥ (g_y−g_x)(s*) + (δ − S·Σηᵢ/σᵢ)|z|`, with `S`
     over the two own spans only. The code (`:1879-1881`) is that: `S = max(steepₓ, steep_y)`, the sum of
     `|off|/sine`, and `sine` (not `|h|`) as normaliser. It decides strictly at `Band::enclosure_sign`, then bands at
     the arm in `parts`.
   - **Under `mnoguard`** (`review_probe_3a`). B's arm-end pair, swept over k from 1e-7 to 1e-1 at ε = 1e-9: it reads
     up to k ≈ 5.6e-5. My checker's first crossing is at k ≈ 9e-4, B's own k = 0.9e-3. The checker slides X's lines
     along Y's rulings to Y's plane and bisects Y's implicit. At ε = 1e-12 the pair reads up to 3.2e-4, still under
     the first crossing; in the limit the bridge reads only below η ≈ 3.6e-4 (`0.012/33`).
   - **Search.** `search_for_a_certified_crossing` draws random ruled ellipse pairs with exact rulings, including ones
     leaning hard along the ray, short sides against long ones, corners, curves either way round, and a B-shaped mode.
     Over 80k pairs, with about 3.7k reads past the guard, `mnoguard` alone certifies **0** crossings. Its power:
     `mnoguard,mfold` certifies 262 crossings and `mnoguard,mS` 36. The head, `mS`, `mreach` and `mS,mreach` each give
     0 over 80k. P1 and B's skewed crossing refuse under `mnoguard` (the singles list shows no other red).
2. **`steep`: HOLDS** (sure). `:2069` takes the hull over every arm. A corner's span is `p.span(side)`; a through
   side's two arms cover `p.span`; a curve's arms cover `c.t`, which `present_curved` (step 1) runs past both ends of
   the columns. `sine` and `off` come from `f = p.leaving(s)` over the whole rectangle. **Unbounded `steep` refuses,
   but no row can pin it:** `steep` and the bends divide by one `g1·r`, so step 4 refuses first, and an exact `[0,0]`
   run gives an empty interval rather than an unbounded one (NOTE-1).
3. **The guard at reach: HOLDS** (sure). `reach = |f|·width` (`:2081`) bounds every line's length in the cell (`width`
   is across `s.axis()`, which is the lines' axis). The k=10 control refuses at the head (`off·reach ≈ 0.1`) and is
   red under `mnoguard` only; it is still refused under `mreach` (`off·arm ≈ 1`). The long-reach row is red under both
   `mreach` and `mnoguard`. **A's round-2 corollary** needs `reach ≥ arm`; the fixtures' corners have reach 0.01 at
   arm 1, so it fails at reach. A `git grep` finds nothing that relies on it.
4. **`mraw`'s algebra: HOLDS per face. The cell IS reachable, and I built it** (MINOR-1).
   - The per-face gap is `|λ|·η²/(1+√(1−η²)) ≤ η²/2`, since `|λ| ≤ √(1−η²)`. With both faces skewed the gaps add, so
     the bound is `√(zero·arm/K)`, not `√(zero·arm/2K)`.
5. **Mutants: HOLDS** (sure, run). All 21 singles over the 475 `injective::` rows red their table's rows exactly
   (`review/r3a/singles/`). All 210 pairs red at least one row of the 25-row union (`pairs.txt`; minimum 1, the join
   pairs). At body level, `msameoff`, `mnocurve` and `mjoin` red the alone row, and the other 18 leave it green.
   - `mS` reds only the bridge row, and that row pins the formula, not a crossing. Under the guard, a line escapes its
     side by at most `zero`, so the per-face fold is wrong only within a band-sized slice offset. Neither the 80k-pair
     search nor the argument found an input the guard admits where `mS` certifies a crossing (likely). One row is
     enough to kill the mutant.
   - The join row: `mends`, `mopp` and `mjconic` each fail on their own assertion ("beside the vertex", "opposed", "no
     conic carrier"), and each of those inputs differs from the control in one property, so the three assertions are
     independent.
6. **ε rows: HOLDS** (sure, run). 475/475 pass at 1e-6, 1e-9 and 1e-12. B's crossing refuses at all three, and at all
   three under `mnoguard`. B's control gate is weaker than it needs to be (MINOR-2).
7. **Nothing certifies that should not: HOLDS** (sure).
   - `fe1584b839..ecb3abda32` adds `raw_pair`, its row and doc comments, and nothing else.
   - The lane's files re-tally to 2926/97/2/70/64 both sides, sorted-identical, Crosses byte-identical.
   - I re-ran 78 of the 90 door tests on the head, all but the nine `parallel_cylinder_join` and the three slowest,
     under `TMP_GATE=1`. That is 2377 asks, ask for ask identical to the lane's head file, and it includes all 97
     Crosses. The two reds are the plate and `a_plane_tangent_to_a_hole_answers_every_op`.
   - The 16 alone asks: head 16 `Embedded`. Base `f597ffeaee`, with the assertion turned into a print: 8 `Budget`, 4
     `Vertex(2v1)`, 4 `Vertex(6v3)`. Main certifies none.
8. **The texts: mostly HOLD** (likely). `tied_parted`'s bridge and `opening`'s doc say what the code does. The gaps
   are the module concession (MINOR-3), the skewed row's doc (MINOR-4), `lean`'s doc factor (claim 4) and NOTE-2/3.
   The P3 re-scope is accurate, and its cites (`:1812`, `:1868`, `:2044`) are correct.
9. **CI: HOLDS** (sure). In run 47656614099 the kernel job is red only on the plate row; app, corrupt input, lint and
   mesh budget are green. The seed `0x2d05bfe7eae550c3` replays red on the base `f597ffeaee` and on a clean head alike
   (`CARGO_PROFILE_DEV_DEBUG_ASSERTIONS=false`): the panic is `site.rs:407`, "HalfEdgeKey(3v1) is a member of its own
   loop". The owner is the open P2
   `work/charttail/a-split-reduce-on-a-torn-body-panics-at-pcurves-unreachable-own-loop.md` (MINOR-5).

## Findings

- **MINOR-1 (DEMONSTRATED; likely as to reach): `mraw` certifies a crossing in a 0.5 µm cell, and no row pins that.**
  `review_probe_3a::mraw_in_a_micrometre_cell`, at tie arm 1:
  - X is the fixtures' corner on the ray, lean 0.5, skewed 1e-3, its lines `5e-7` long (guard `5e-10`). Y is a circle
    of radius 1e4 over ±1e-8 rad, lean `0.5−d`.
  - At d = 5e-8, 1e-7 and 2e-7 the head refuses and `mraw` reads. The faces cross: X's lines pass Y's circle by up to
    `1.3e-13` at 5e-7 from the vertex. At d = −1e-7 both read, and there is no crossing.
  - The penetration is below ε, but the crossing runs 500ε from the vertex. Cells this small are what the walk's
    splitting reaches (`Budget { Depth 40 }` in the census).
  - `mnoguard,mraw` also certifies the k=10 crossing ("the crossing, skew 10").
  - So the projection is load-bearing for soundness, in tiny cells and wherever the P3 drops the guard. `lean`'s
    "elsewhere only band-edge reads" is true, but both `mraw` rows are band-edge rows, and the P3 does not say that
    dropping the guard leaves the projection load-bearing.
- **MINOR-2 (sure, run): B's control is under-asserted.** `:46442` gates on `escalate < 0.006·1e-6`, but the k=0
  excess is 0.012. At ε = 1e-9 the control reads (my sweep) and is not asserted, so the default run checks only the
  crossing. The gate holds only at 1e-12, which is CI's ε step. It should be the excess, `0.012·1e-6`; the doc's "ε
  under about 1e-9" agrees with that, not with the code.
- **MINOR-3 (sure): the module concession (`:180-185`) makes the narrowing a premise** ("only for faces whose lines
  run along the ray by no more than the band"), against `:1786`; and it orders places in the point's slice, not at `s*`.
- **MINOR-4 (sure): `a_crossing_on_a_chart_skewed_along_the_ray_is_not_read_apart`'s doc (`:46238-47`)** cites the
  retired `mfr`, and says the skew-10 crossing is refused "by the square case's guard". Under `mnoguard` the projected
  lean order refuses it, and only `mnoguard,mraw` reads it.
- **MINOR-5 (sure): the seed is "owned", not recorded.** The P2 row logs every seed that reached it (seven so far);
  `0x2d05bfe7eae550c3` is in it neither on main nor on the head.
- **NOTE-1 (sure):** `:1782`'s "an unbounded `steep` … refuses" is true but redundant with step 4 (one `g1·r`), and
  cannot be pinned by a row.
- **NOTE-2 (likely):** "a fixed ratio" (`:1751`) varies along a line within `[cot_min, cot_max]`.
- **NOTE-3 (likely):** the body's "P1 … not reachable" overclaims its own "not established": three constructions failed.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8: `tied_parted` through `lean` read whole, the delta's rows, and the module
concession; not the 46k-line file.

- **Q1, `:46606` (likely).** `raw_pair` restates `opening`'s fold, `steep.max(..)·(shift+shift)`, in the test. That is
  a second home for the formula: a change to the code's fold moves the row's threshold only if someone edits both. The
  same shape is possible in `the_fold_reads_…` (`fold = k·tan1.2/σ`, by hand) and in `an_excess_inside_the_bridge…`.
- **Q3, `:46630` (sure).** `a_skewed_faces_lean_at_the_threshold…` returns early when `zero > 1e-8`, so it passes
  vacuously at ε = 1e-6. That is the same class as MINOR-2: an ε gate silently shrinks what the row asserts. Look at
  every `if band()…` gate in `crease_rows`.
- **Q3 (likely).** `mS`'s only row pins the formula on an input that does not cross (Y's slope over the escape is
  about 0.01, against `tan 1.2` folded). No row has a crossing that `mS` admits, because none exists under the guard.
- **Q6 (likely).** The P3's "drop the narrowing once witnessed" should carry MINOR-1: without the guard, `mraw` is a
  crossing mutant at any cell size.
- **Q2, `:2088-2101` (likely).** `lean`'s doc is twelve lines for a two-line function, and it argues about a mutant
  (`mraw`), not the code. It postdates the code (`bd2a8e7c8`).
- **Q1 (likely, carried).** `slope` (`c1·a/c1·r`) and `steep` (`·|r|/|a|`) are one quotient in two scalings (`:2069`,
  `:2076`).
