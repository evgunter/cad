# Review a: the one vertex reading (PR 8191, frozen head `8f12d1527d`)

**Verdict: NOT-MERGEABLE-AS-IS.** The same-side case certifies a pair of faces that cross
(MAJOR-1, DEMONSTRATED). Everything else holds or is minor.

Probes: `embedcorner/review-one-vertex-reading-a`, `crates/topo/src/injective.rs`, `mod review_probe_a`
(`cargo test -p topo --lib review_probe_a`, dev profile). The branch also carries the lane's 12
mutants (`TMP_MUT`) and `review/probe-geo.py`. Line numbers are at `8f12d1527d`.

## MAJOR-1 (DEMONSTRATED): the crease's slice argument fails on a finite cell when a face leaves its curved tied side with a component along the ray

`tied_parted`'s doc (injective.rs:1625-1638) argues that in the slice square to the ray at `s`, each
face is a ray from its tied side's point at `s`, along "its direction square to the ray". `lean`
(1891-1895) takes that direction to be the leaving direction `f` projected *orthogonally* off the
ray, `f − (f·r̂)r̂`, enclosed over the rectangle.

That premise is false off the vertex. A face's slice direction is its tangent plane cut by `r⊥`,
which is `f − (f·r/γ′·r)·γ′`: a projection along the tied side's tangent `γ′`, not along `r̂`. The two
agree only where `γ′ ∥ r`. Away from the vertex `γ′` turns by the bend, so the slice direction drifts
by about `(f·r)·bend·s`.

There is a second gap. A face's point in the slice at `s` leaves its tied side at
`σ = s − t·(f·r̂)`, not at `s`. The two tied sides are therefore compared at different `σ`, and
`bend·s²/2` is not their separation.

The lean excess is decided only strictly (`opening`, 1703, `Band::enclosure_sign`), and its size is
checked only by `parts` at the arm. So any drift larger than the excess flips the true lean order
inside the cell.

**P1, `p1_an_oblique_crease_that_crosses_is_certified`: `tied_parted` returns `true`.**
- **X:** the cylinder `x² + (y−1)² = 1` below `z = 0`. Its tied side is the unit circle, read through
  the vertex. It leaves along `−z`, lean 0.
- **Y:** the circular cylinder of radius 0.25 about the axis `d = (1, 0.001, −1)/|·|`, cut by `z = 0` in
  an ellipse tangent to `+x` at the origin with curvature 2 toward `+y`. It leaves along `d`: lean
  0.001, further toward `+y`, and its bend is past X's.
- **Every premise holds:** same side of `ψ`, slopes level, sines decided, every enclosure exact.
- **The faces cross transversally** at `(0.00248, 3.08e-6, −0.00106)`: X's angle 0.00248, Y's ruling
  0.0015, inside both cells (`review/probe-geo.py`: X's implicit changes sign along Y's ruling).
- The faces are presentation fixtures, like `crease_rows`, but each input is the true face's own:
  rulings are constant, and the image is the exact cut.
- **Not built at body level.** I did not establish whether tier 3 would refuse such a body before the
  arm. The arm's own argument is false regardless.

The PR's rows cannot see this: every crease fixture leaves square to the ray (`dir(y, z)`, so
`f·r ≡ 0`). That is likely also true of the census walls. No mutant covers it, because there is no
guard to mutate.

**Reach (likely).** The order flips wherever the lean excess is under `|f·r|·Δbend·s` over the cell,
for example a cone's generators. A nearly equal lean suffices.

## Claims

1. **The slice argument: FALSIFIED** (sure), by MAJOR-1. The rest matches the code: the sines are
   read over `p.whole()`, the lean over the rectangle, the lever is `tie.arm` in both `parts` and
   the sagitta, and both `SELF_INTERSECTION_*` checks are strict. On opposite sides `ψ` separates
   globally, so that half holds (likely).
2. **The curve as a tied side: HOLDS** on its own premises (likely).
   - `tied_curve` (1843) checks `c.psi` over `c.t`, the sine over the rectangle, and `Trig::place`
     at `q` to the band (6196).
   - The jets are the `Trig`'s own. Bend and slope are invariant under reversal and any regular
     reparametrisation, and nothing is read from a chart.
   - The per-arm split is held as in 8190. A place at an end of `c.t` reads one whole arm, which is
     sound.
   - The leaving direction (1857) is the chart's across-side derivative, which is MAJOR-1's input.
3. **The tie on the curve's conic: HOLDS** (likely).
   - `one_conic` (8775) compares exact point values. A tangent circle of equal curvature is the same
     circle; an osculating ellipse of other semi-axes, or a radius one band off, is refused.
   - A same-conic arc not adjacent to the tie passes `q` only if it overlaps the tie's edge, and
     `Trig::place` refuses one whose ends miss `q`.
   - The exactness is right for soundness. It refuses the other arc on interval bodies, which costs
     completeness only.
   - `one_curve_overlap` is owed only in the PR body (S-6).
4. **The same-side lean: HOLDS as far as it goes**, with MAJOR-1 beyond it (sure).
   - **P2, `p2_the_projected_lean_refuses_where_the_raw_cosine_would_certify`.** X is skewed to leave
     along `10x̂ + h_x`: projected lean 0.0995, raw 0.0099. Y leans 0.0499. The projected form
     refuses; the raw form would certify a crossing at `t ≈ 10s²`.
   - A bend toward the other side is refused: the PR's row passes and `mside` reds it.
   - A projection in band means `f ∥ r`. `departing` fails first there; otherwise the lean is
     unbounded and refuses (likely).
5. **The join: HOLDS** (likely).
   - A body-level non-G1 join cannot reach `tied_curve`. `through_of`'s join branch (6766) needs
     `whole_turn` and `!stops`, and `tied_curve` needs `Form::Harmonic`, which is periodic and so
     G1 at a whole turn.
   - A `TURN + δ` span with ends `[v, v]` misses `v` by about `δR`. Only the vertex tolerance stops it
     at body level, and `join_smooth` at the unit level. That the tolerance is under `join_smooth`'s
     band is unsure.
6. **Near misses: FALSIFIED** (sure): P1 is a certified crossing near miss. The PR's listed near
   misses pass, and their mutants red them. I did not build new mirrored copies.
7. **Mutants: HOLDS** (sure).
   - Each of the 12 is applied at its use site.
   - Singly, each reds the rows its table names. `mhull` is green, and `mjoin` also reds the G1 unit
     row.
   - All 45 pairs of the 10 lib mutants red at least one row (re-run). Body-level mutants were not
     re-run.
   - **`mhull` cannot be redded by the brief's input.** A run that changes sign at the vertex gives
     `c1·r ∋ 0`, so the slope is unbounded and `level` refuses. More generally, the hull's
     enclosure contains each arm's, so it can only refuse more. It is completeness-only for that
     reason, not the disclosed one (41646; S-5).
8. **Downstream: HOLDS** (likely, by inspection).
   - The join skips `sharing` (6955, `Kind::Alone`), but `join_of` admits only `ends == [v, v]`.
   - `stuck` now refuses a join curve at once instead of splitting it `Local`, which is safe.
   - `sign_on` reads a past curve only through `past_read`.
   - `graph_of` over a closed edge (`edge_piece(…, closed)`) was not traced to the end (unsure).
9. **Through sides: HOLDS** (likely, not built). A curved edge presented as `Zero::Through` is a
   chart side, read on the surface's own jets by 8190's arm, or refused. The P3 row is enough for a
   cold lane.
10. **Nothing certifies that should not: HOLDS on the files** (sure; the census was not re-run).
    - My re-tally:

      | | Embedded | Crosses | Budget | Vertex | Edge |
      |---|---|---|---|---|---|
      | before | 2940 | 97 | 24 | 35 | 72 |
      | after | 2981 | 97 | 2 | 19 | 72 |

    - `Crosses` is identical line for line.
    - The 38 moves are all refused → `Embedded`, on the four bore-rim and tied-solid tests.
    - Nothing moves `Embedded` → refused.
    - The build equals `8195-arm-e2.txt` ask for ask, plus the re-pinned solid row's 3 new asks.
11. **The texts: FALSIFIED in part** (sure).
    - The same-side paragraph (1625-1638) states the false premise. The audit row describes the code
      accurately, so it inherits MAJOR-1.
    - The revert is whole: `git diff 448d85eac 7845dffa9` over `injective.rs`, the audit and the
      lever count is empty, and no `tied_corner`, `tied_for` or `relative_curvature` remains.
12. **CI: HOLDS** (sure). Kernel passes 8150 of 8151, and the one red is the cone-legs row. The slow
    set is skipped (N-1).

## MINOR / NOTE
- **N-1** (likely): the new body row (`…_is_embedded_at_its_touch_in_every_half`) is in the slow set.
  The kernel job at this head does not run it, and the body reds of `mjoin`, `msameoff` and
  `mnocurve` rest on it.
- **N-2** (likely): the census "before" is the head under three mutants, not the base. Only the tour
  walk compares unmutated code.
- **N-3** (sure): the base has moved past the merge base (`194a2967f` merges main; `0dc0e9e`,
  `85de772`). The frozen head's CI is not of the tree that would merge.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5 and Q6. Q8 was partial: `tied_apart` through `lean` was read
end to end, not the whole 41k-line file. Q7 was not exercised separately.

- **S-1** (sure): `tied_curve` (1857-1885) repeats `tied_side`'s tail (1810-1830) line for line: the
  `departing` call, the bend quotient `(g2·a·run − g1·a·g2·r)/run³`, the slope and the `TiedSide`
  literal. A fix (MAJOR-1's) must land twice. Look also at `curving` (1383).
- **S-2** (sure): `Trig::place` (6166-6197) is `Presented::place` (2794-2825) re-typed, as its doc
  admits. It omits the other's "what the nearer end misses" caveat, which a circle shares.
- **S-3** (likely): the projected-versus-raw subtlety lives only in `lean`'s and `TiedSide`'s docs and
  the PR body, and no name says that the needed quantity is the slice direction (P1).
- **S-4** (likely), a Q3 instance: the crease fixtures' surfaces do not hold their zero curves (a
  plane through `x̂` and `h` against a circle in `z = 0`). The rows test arithmetic, not faces, so a
  premise about faces cannot go red there.
- **S-5** (sure): the `mhull` disclosure (41640-41647) gives an empirical reason ("this curve's run
  keeps one sign") for inclusion monotonicity. The PR body repeats it as a cover claim.
- **S-6** (sure): the `one_conic` ↔ `one_curve_overlap` spelling is owed in the PR body only;
  `rg one_curve_overlap work/` is empty. It is unscheduled (Q6).
- **S-7** (unsure): `opening` decides the excess at `Band::enclosure_sign`, then `parts` bands it
  again. That is two strictness vocabularies for one quantity.
- **S-8** (unsure): `tied_side`'s doc (1776-1778) states a census fact in prose ("only the boss over
  a hole reaches a side through a tied vertex") with no guard. It may be stale now that curves past
  the vertex are read.
- **S-9** (likely): `join_smooth` (8234) tests tangents times a chord, never the ends' coincidence.
  Its doc's "continued form is then its start" rests on a vertex tolerance enforced elsewhere (Q2).
