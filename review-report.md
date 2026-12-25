# Review of PR 11052 at 784bf26838 (correctness and style)

**Verdict: REQUEST-CHANGES.** No bracket misses the true value. One MAJOR: on
a degree-4 wall the new reading has a floor wider than main's rounds, and the
lane stops there, so an ask that main meets is no longer met.

## The remainder, derived before reading the lane's

On a span the column is `G(u)/w(u)³`. `N = ⟨A, A_u×A_v⟩` has degree
`3p_u − 1` on its face; its top coefficient is `⟨a, p·a×a_v⟩ = 0` at each `v`,
so `3p_u − 2`. On a panel, Taylor with Lagrange's form gives
`q_16(η(s))·s^16`; `s^16 ≥ 0` gives `2/17·q_16(η′)`. `q_16(η)` is coefficient
16 of the quotient of the expansions about `η`, so running the division on
enclosures over all `η ∈ [−1, 1]` encloses it, `w₀` certified positive. This
is what the code does. The division steps, the binomials (exact integers up to
degree 25), the nodes `j/d` as enclosures, the dyadic panels, the rise charged
at `L·rise·sup|f|` a span and the `du` charge all check. Knots are `f64`, so a
break has no strip. No fault found in the enclosure.

## MAJOR

**M1. A finer ask that main meets ends unmet on a degree-4 wall.**
`series.rs` `integral` (accepts a width up to `LOST = 2^-30` of the
integrand's size), `trimmed.rs` `trimmed_rounds` (the reading is not
removable, so `Run::stop` answers `Floor`). The width is not "about its
rounding": relative widths on random nets are about 1e-13, 1e-12, 2e-11, 3e-10
at degrees 1 to 4 (medians), with single ones at 4e-9.
One span, weights 1, chords at v = 0.2 and 0.8, mean displacement:

| wall | asked | main | branch |
|---|---|---|---|
| degree (4, 2), size 100 | 1.4e-9 | 2.48e-10 at round 9, 53.7 M of 64 M work: met | 7.92e-9, `Floor`: unmet |
| degree (4, 2), size 10 | 1.4e-10 | met | 8.57e-10, `Floor`: unmet |

At ε = 1e-9 a public resolution may be asked down to ε, so the first is inside
what a caller may ask. **Reach:** degrees 2 and 3 came out better than main in
my asks at size 100, target 1e-9 (three of five are met only on the branch).
Lofts of today's profiles have degree 2 along `u`, so I did not reach this
through a body, only through `trimmed_patch_face_rounds`, on a stated net.
On nets far from the origin the same floor shows at degree 2 (19 to 23 times
main's width at one net 10 sizes off; `topo` recentres its nets).
Reproduce: `a_reading_is_no_wider_than_the_round_it_replaces` (`iso_rows.rs`,
ignored for its time, RED: 8.1e-11 wide against 1.7e-11 at 2048 pieces), and
`review-11052/ask.py`.

## MINOR

**m1. `next_cost` leaves the rims' reading out, and every window pays it
again.** `trimmed.rs`: `run.charge_entry(… along.pieces)`, then `climb_area`'s
`run.hold(face, 0)` replaces the call's whole entry in `LaneRun::next_cost`
(`run.rs`, `Run::exit`), though `RoundWindow` says it carries the entry. `topo`
asks one round a window, so each round re-reads the rims and spends more than
was admitted. Degree (2, 3), 40 spans, one tilted chord: admitted 72 000,
spent 360 000 (288 000 over); the same 288 000 over in each of nine rounds.
Main: admitted equals spent. Total work was still below main's there from
round 3 on. By arithmetic, not run: near 1000 spans the re-read alone would
use the 64 M in a few windows.

**m2. A reading that is tried and refused is charged nothing.** `trimmed.rs`
`Along::of_trim` counts `pieces` only where `read` is `Some`. A refusal has
read the columns and up to 64 panels a span.

**m3. From degree 5 the reading almost never answers, and the PR does not
say so.** 2 of 126 random chords of degrees 5 to 9 were read, and none on the
plain polynomial wall. Newton's form over `0..=d`, moved to a panel's centre,
loses the digits (`Sampled::about`), by reading and an estimate; halving a
panel does not change that. Those
walls keep main's rule: sound, no gain, plus m2's cost. The PR's own sweep
draws degrees 1 to 3 only.

**m4. The rows do not hold the remainder where the weight is no line.** All
closed forms in `series.rs` have a linear `G` and a linear `w`, so
`over_the_panel` never reads a binomial or a second term. Every arc's weight
is of degree 2. Planted, and green on every row I ran:
- the binomials read as 1;
- `G`'s coefficients taken at the panel's centre alone;
- the remainder cut to a tenth. `a_panels_remainder_holds_the_closed_form`'s
  doc says it is red for exactly this. It is not.

Two rows for it are on this branch: `the_panels_coefficients_hold_every_centres`
(red on the first two) and `a_panels_remainder_holds_a_round_weights_closed_form`
(green on all three; it holds a true case the suite lacked).

**m5. The PR's own verification is not there.** Its "Verified" section is
unfilled and the three-ε line says "result to follow". The PR is a draft, so
the hosted test jobs at 784bf26838 were all skipped; "gate ok" ran no test.

## NOTE

- n1. `OuterRule::along`, the `du` arm: `height` is `top − v_lo` though the
  lower end may lie under `v_lo` for a corner past the chart; the part below
  is not counted. At most `2^-48` of the domain times that depth. By reading.
- n2. More planted faults no row goes red on: a sliver charged on the first
  span only, the `du` bound cut to a tenth, the charge for the reading dropped
  (on the rows I finished; `the_area_pass_climbs…` ran out of time
  under it, and by reading its helper `rational_area_reads` computes its
  expectation from the same `along.pieces`).
- n3. At round 0 a many-span wall is charged more than on main (981 504
  against 549 504 at 40 spans); the wall time was equal.
- n4. The body says the reading is taken "to about its rounding" and that
  the first volume is wider "still within what was asked": the second holds.

## Style (questions exercised: Q1 to Q8)

- **S1, matters most, likely.** `series.rs` is a second Taylor-quotient engine
  beside `props/taylor.rs` (`Jet`, with `mul`, `recip` and a Lagrange
  remainder) and `props/rational_rim.rs`, which integrates a polynomial over
  `w²` a knot span at a time. That file's header explains how it keeps the
  rounding of a high degree down (Bernstein rows, a form about the piece's
  centre), which is what M1 and m3 lack. Neither file names the other.
- S2, sure. `Chord::spans` rewrites `range_spans` (`net.rs`), whose doc calls
  itself "the one home of the span walk the cut lists … all read".
- S3, sure. Docs promise more than holds: "to about its rounding"
  (`OuterRule::along`, `series.rs` header) against `LOST = 2^-30`; and m4's
  "a tenth of the size".
- S4, likely. `Along` is state of the face, like `HeldArea`, held for a call
  only; `HeldArea` already has the shape m1 wants.
- S5, unsure. Exact, uncharged and refused chords are told apart by `read`,
  `left` and `pieces` together with `stands_on` asked in three places.
- S6, unsure. `ROUNDED` serves two rules (an end held to the chart, a
  parameter standing still); a change for one moves the other.

## What was run

- **Oracle** (`review-11052/oracle.py`): exact rational polynomials a span,
  Arb's rigorous integral at 260 bits, nothing of the kernel. 24 147 nets drawn, those
  of degree 1 to 4 along `u` measured (degree 1 to 4 along `v`, the inner
  rule's window; 1 to 6 spans, repeated knots, weights 1e-3 to 1e3, charts of size
  1e-6 to 1e6 and up to 1e4 sizes off the origin, domains to 1e5, chords an ulp
  off a knot, hairline chords, holes, nets with a width): **8417 chords read by
  the new rule, 0 misses**; 6466 on the lowest `v`, all exactly zero; 10 743
  left to the old rule. The true value came no closer to an end than 3.1 % of
  the width, median 50 %.
- The whole door against the oracle, rounds 0 and 3, holes included, degrees
  1 to 9, at 1e-6 and 1.37e-12, some 45 nets a seed over seven seeds: no miss
  by the new rule. Three nets, all on the old rule, ran out of time in the
  oracle and are undecided.
- Main against the branch at rounds 0 and 5, 90 nets: every pair of brackets
  meets, no refusal where main answers, never more work charged; the new one
  is wider in 6 of 180, at most 23 times (M1).
- The lane's `iso_rows`, `series` and `a_chord_along_a_knot` at the three ε:
  green. The three loft rows at 1e-9: green, closed forms held.
- Thirteen planted faults (`review-11052/faults-and-hook.patch`, chosen by
  `RV_FAULT`). Red: `w` at the centre alone, one end on the lowest `v` taken
  for both, weights of any kind, the direction dropped. Green: those in m4 and
  n2, half the remainder, `LOST` at 1e-3, `ROUNDED` at 1e-13 (the last two sound).
- The digits that the PR says move: its table's new values lie inside the old
  brackets, and one is wider, as it says. Read from the table, not re-measured.

**Not run:** the full suites; `Dual` and `Sym`. By reading: `Dual`'s quadrature
lane is `NoLane`, so a derivative is refused and never zero; `Sym` enters the same
lane by its enclosure. An oracle for tilted chords, degrees 5 to 9 along `v`
(the exact inner rule stops at 4), and the PR's timings.

## To run the harness

Apply `review-11052/faults-and-hook.patch` to `crates/geom-brep/src` at
784bf26838, put the two `review_*.rs` in `crates/geom-brep/examples/`, and build
them with `--release --features test-support`. The scripts look beside
themselves for the binaries: `door_new` and `door_main` are `review_door` on
the branch and on 7eee77bcf1; `ask_new` and `ask_main` are `review_along` (on
main without its arm for `last == 99`). They need `python-flint`.
