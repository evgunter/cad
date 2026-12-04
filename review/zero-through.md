# Review B: zero-through (PR 8190, frozen head `54ad57000c`)

**Verdict: APPROVE-WITH-FIXES.** The code reads each arm of a side through the vertex soundly.
Every probe I built that would certify a real crossing is refused at the head. One guard is
wrongly disclosed (M1): "both arms read" guards **soundness**, not completeness. Its premise,
that a side through the vertex partners only lines and circles, is false: a NURBS corner
partners one and is read. Its row also pins one arm only. Fix the disclosure (code docs and PR
body) and pin both arms with a crossing row.

Probes are on `embedcorner/review-zero-through-b` (never merge): `rb_*` rows in `tied_rows`, and
my mutants `beforeonly`, `hullrim` and `hullwall` beside the lane's `TMP_MUT`.

## Claims

1. **Taylor's argument on each half: HOLDS.** The vertex lies on the separator (`side_on`;
   `place` checks the image is `q` at the band). The slope is read at the vertex's place. Each
   arm's bend is enclosed alone and decided strictly toward the fact, levered at the tie's arm.
   Both terms of `y″` flip sign when an arm runs backward, so it does not depend on direction.
   **Concession:** `rb_direction…` runs the near misses at 2× and ½× the band, on both arms, on
   each arm alone and on the control, across 64 transforms. It reads iff 2× with the fact.
2. **Both halves: HOLDS (code).**
   - An S-curve is not presentable as Through: `zero_of` admits line and circle edges only.
   - Circle against line is the control.
   - "Parts on one half, in-band on the other" is covered by the near misses on each arm alone.
   - Nothing is read wrongly. Two one-arm crossings (M1) are refused at the head.
3. **No hull across the vertex: HOLDS.** Over 576 swept wall/rim cells, `hull` only loses reads
   (90 true→false, 0 false→true): enclosures are inclusion-monotone. The code takes each arm
   alone. Reading every pair *is* the hull of the arms' bend **enclosures**. What is excluded is
   the hull of the parameters (S1).
4. **Direction from the fact: HOLDS.** `rb_direction_is_the_facts_under_every_symmetry`:
   - 64 transforms × 7 cells, 896 assertions;
   - the transforms: mirror across the parting and across ψ, reverse the rim's orientation,
     reverse the ray, flip the parting's sense, swap which face is A;
   - every verdict follows the true side, and none reads against the fact.

   `Tier3Facts::moved` (`rest_facts.rs:276`) is unchanged. A through-side tie is an ordinary
   tie there: its sides and edges swap under a reflection, its parting turns, and `toward`
   follows the edge order.
5. **Pitfalls 3 and 4: HOLDS.** An undecided arm (`[−inf, inf]`, `Trv`, in my wrap probe) makes
   `tied_parted` false, so the pair splits. The function returns a bool and mints no in-band
   refusal.
6. **Guards and mutants: the table HOLDS as run. One disclosure is FALSIFIED (M1).**
   - Singly, each guard reds exactly the rows the table names.
   - `place,throughon` reds the off-plane row, so the subsumption beside `on(s)` is true.
   - `onehalf,hull` and `hull,vlever` red only their singles' rows; `anylo,lotoward` reds nothing.
   - Mine: `beforeonly` (the arm before only) reds **nothing**. `hullrim` reds the hull row.
     `hullwall` reds nothing (benign: a line's bend is 0).
   - `anylo` is equivalent by construction, for **any** side. Every arm's enclosure holds the
     bend at the place, so no pair can be decided against while another is decided toward. The
     PR's reason (continuity on a line or circle) is narrower than the truth (S1).
7. **Composition: HOLDS.** `departure`, the `ties[v]` emptiness test and `end_exit` are
   untouched, and the reading neither builds nor filters ties, so 8142's exit keeps its shape
   and stays unreachable. Against `embedcorner/lens-second-order` (`92e9a84a`), `merge-tree`
   shows one conflict, in the module doc's concession bullet, which both branches extend. They
   share no code symbols. Not compiled.
8. **Nothing certifies that should not: HOLDS.**
   - **Witness re-run here, one binary:** `nothrough` gives 1304 E / 96 C / 56 R, and the head
     1360 E / 96 C / 0 R. The 96 `Crosses` are identical line for line. All 56 moves are
     `Uncertified { Vertex, Departure }` → `Embedded`, at the vertices the PR lists (8v1 ×8,
     11v1 and 5v1 among them).
   - Census and tour: I read the lane's logs and did not re-run them.
   - **Near-tangent crossings:** the pairs the head reads with slopes level only at the band do
     cross, on one arm alone. All 60 such crossings lie within 0.006 of the tie's arm, inside the
     concession, and main's corner reading of that arm reads every one of them. Nothing new is
     admitted.
9. **CI: HOLDS.** Run 47316735526: kernel is red only on the cone-legs row at all three ε (red
   identically on `embedcorner/arc-overlap-tie`, 47305949836) and on the timing bar on
   `a_cylinder_resting_on_a_box_top…` (1.019 s). No other red. One `SLOW >60 s` warning passed.

## Findings

**M1. MINOR, must fix: a soundness guard disclosed as completeness. DEMONSTRATED.**
- **The disclosure** says `onehalf`'s negative is "an arm the argument does not cover, not a
  crossing", because "no line or circle crosses a line or circle tangent to it, so no
  presentable pair crosses on one arm alone". It appears at `injective.rs:39086`, at `:39549`,
  in `tied_side`'s doc at `:1653-1659`, and in the PR body.
- **The flaw:** a side through `v` can be partnered by a `Zero::Point` corner on any chart.
  "The NURBS fixture … encloses no jet over an interval" is not general. A degree-2 NURBS corner
  side `y = 2x²/R` encloses its bend as `[3.79, 4.22]` (true value 4), and the head **reads** it
  against a rim through `v` (`rb_a_parabola…`, short cell).
- **The crossing:** with the rim's arm before `v` past 4π/3, that parabola truly crosses the
  rim at `(0.866, 1.5, 0)`, on that arm alone.
  - `onehalf` certifies it at arms 1e-3, 0.1 and 0.5.
  - Mirrored (the arm after wrapping, the parabola along −x), `beforeonly` certifies it.
  - The head refuses both.
- **Coverage:** "both arms read" is a soundness guard, and its one row pins the arm before only.
- **Scope:** both cells are fixtures (`v` at the side's end, the cell over a turn), the same
  status as the lane's own presentation fixtures. The code is right; the record is wrong.

No MAJOR.

## Style

Exercised: Q1, Q2, Q3, Q5, Q6, Q7, and Q8 in part (`tied_*`, `Presented`'s helpers, `zero_of` and
`tied_rows` read whole; the 39.7k-line file not end to end). Q4 is limited to the grep for
`side_twice`.

- **S1** `injective.rs:1617-1626`, `:1639`. *sure.* The all-pairs loop is the hull of the bend
  enclosures, so "never their hull" concerns parameters only. The loop suggests a per-pair
  argument the decision does not have. The same fact makes `anylo` equivalent, which the PR
  explains by continuity instead.
- **S2** `:1653-1659`. *likely.* "The height is even about the vertex" holds only where the ray
  is the side's tangent. The tie's ray need only level the two slopes at the band, so "the arms
  differ only in extent" rests on an unenforced premise.
- **S3** `:2601-2606` (`place`). *likely.* A side whose ends lie on one side of the plane but
  which crosses it inside (a circle past a half turn) takes the nearer end and returns `None`.
  My −4.3 rad rim is never read. The liveness gap is silent and unrecorded.
- **S4** `:39080-39088`, `:39549`. *sure.* `tied_rows`' docs name mutants (`place`, `slopemid`,
  `onehalf`, `throughon`) that exist only on the unmerged measure branch: a hand-written census
  of code the tree does not hold. 8142's list is the same class. Sweep every mutant name in the
  `tied_rows` and `end_rows` docs.
- **S5** `:39573`. *likely.* The hull row pins the guard on the rim's face (the second
  position) only. Nothing pins it on the first face, or on a circle there.
- **S6** `:1629`, `:1639`. *unsure.* `TiedSide` lost `Copy` to a `Vec` of at most two intervals,
  allocated per side on a hot path. A fixed array keeps `Copy`. Taste.
- **S7** `:1678-1686`. *unsure.* `Zero::Through` carries the edge (`Along`), whose parameter at
  `v` is known, yet `place` re-finds `v` by bisection on point images. That is a second
  spelling of "where `v` is on the side".
- **S8** (PR body). *likely.* "Only the witness holds a `Through` tie": one body family exercises
  the reading. Nothing re-measures that exposure or records it at the claim site (Q6).
