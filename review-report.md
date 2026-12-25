# Delta review of PR 11052 at 117f8cc573

**Verdict: APPROVE-WITH-FIXES.** M1, m1 to m5, n1 and n2 are mended, and S1 with
them. No bracket of the new reading misses the true value. Two new MINORs. Line
numbers are 117f8cc573's. The first review follows below.

## Findings

**d1, MINOR, sure. A face's image under a motion is served the rims of the
face before it moved.** `KeptSign::moved` (`topo/src/props.rs:3266`) moves each
run's reference and keeps its state, so `HeldArea::rims` (`run.rs:237`) goes
with it. The moved body's stored points are rounded anew, and the held sum is
some 1e-13 wide. In `review_moved.rs`, a face held at home and resumed on its
image:

| moved by | image read afresh | with the held rims | |
|---|---|---|---|
| 1e2 | 0.33568584343391367 | ...391528 | meet |
| 1e4 | 0.33568584343379820, 3.3e-14 wide | ...391528, 3.1e-14 wide | DISJOINT |
| 1e6 | 0.33568584344932750, 3.2e-14 wide | ...391528, 3.1e-14 wide | DISJOINT |

Main keeps the enclosures already read across a move too, by design. What is new
is that a later round on the moved body, and `rederive_faces` (2573, held handed
on at 2618), which is documented to enclose the stored geometry, read the rims
of another geometry, where main reads the moved net. On a body the images'
remainder will usually hide it: I showed it at the lane's door, not on a body.

Otherwise the held sum stays its own: it sits in the face's run, is read about
the run's own point, does not depend on the resolution, and is formed in
intervals at every scalar (by reading).

**d2, MINOR, likely. A short chord is read to a whole rim's rounding.**
`strip_rows` (`trimmed.rs:2225`) cuts the wall's rows to the chord
(`rows_along_u`, `net.rs:692`) and `triple` (2268) differences the cut rows, so
the rounding does not shrink with the chord. By reading, differencing before the
cut would cure it. On a (2, 3) wall of size 1, a chord 1e-5 long: 1.8e-14 wide
against 9.4e-20 in 8 pieces. As mean displacement of that face alone, by `ask5.py`:

| face | main's best | branch, `Floor` at round 0 |
|---|---|---|
| (2, 3), strip 1e-5 wide | 7.6e-15 | 1.7e-9 |
| (2, 3), strip 1e-3 wide, 100 sizes off its reference | 3.6e-10 | 2.7e-7 |
| (4, 2), the same | 2.9e-10 | 1.3e-5 |

So at the door an ask of 1e-9 (the first two) or 1.024e-6 (the third) that main
meets is unmet. I rank it MINOR because a body's resolution is read over its
whole surface (`whole_width_len`), where this width is some 1e-14 of a size
cubed, and because `topo` reads a face about a point of its own shell. That is
an argument and not a run. The body text "as narrow as any ask the rounds could
meet" is false there. RED row: `review-11052/a-short-chord-red-row.patch`.

## The questions

1. **Oracle.** 3421 nets, degrees 1 to 11 along `u` and 1 to 4 along `v`, 1 to
   6 spans, weights to 1e3 and to 1e6 either way within a span, far, tiny and
   huge nets, chords inside a span: **5937 chords read, 0 misses.** Nearest to an
   end 5.0 % of the width, first percentile 37 %, median 50 %. 207 left to the
   old rule, all but 3 of them (degree 11) at the widest weights. 2048 on the
   lowest `v`, zero. 25 nets had no chart (the lane refuses them).
2. **`rational_rim.rs` does not move.** 380 random rational rims, degrees 1 to
   32, at 1, 4 and 32 pieces: main and the branch agree in every bit. Against
   the exact oracle 3210 components are held and none missed, nearest 2.4 %. 210
   have no enclosure, on both sides alike.
3. **Asks.** Degrees 2, 3, 4, 5, 7 and 9, four walls each, size 100: main's best
   within 8 M of work, asked of the branch: 24 of 24 met, each at less work. A
   window a round at a time never spent more than was admitted. The held sum: d1.
4. **The 30/60/30 pocket.** Yes, it stops sooner. Reproduced on
   87617f7639 merged with this head, with the rims' reading on and off:

   | asked | off | on |
   |---|---|---|
   | 1.024e-6 | 8.437515907729 +- 5.00e-6 (displacement 1.9e-7) | 8.437509559448 +- 1.17e-5 (4.5e-7) |
   | 3e-7 | +- 6.50e-7 | +- 2.96e-6 |
   | 1e-7 | +- 6.50e-7 | +- 8.19e-7 |
   | 1e-8 | +- 8.79e-8 | +- 5.14e-8 |
   | 1e-9 | 8.437516040944 +- 1.28e-8 | 8.437516040952 +- 3.49e-9 |

   Without the rims' remainder an earlier round already meets the ask, and what
   is left is the images' width at that coarser round. Every ask was `Met`, down
   to the finest that ε allows, where the branch is the narrower. All brackets
   hold 8.43751604095. So a caller who asks for less gets it.
5. **Faults.** 23 planted (`delta-hook-and-faults.patch`): the first review's,
   and new ones in the shared engine (slope factor, hull of one coefficient, the
   last moment halved, the remainder off one order down, the reach on one side),
   the row's mean, the held sum and its charge. All are red but
   one: `still_1e-13`, which is sound, being charged. `one_end_lowest` is red
   in the older `trimmed::tests::q*` rows and not in `iso_rows`.

## Style

- d-S1, sure. `HeldArea` now holds a flux; its name, its doc ("A face's area as
  its lane holds it") and `FaceRun::held`'s say area. d1 is what a reader of
  that name misses.
- d-S2, likely. `rational_rim.rs` keeps its power form up to degree 11 beside
  `TaylorRows`, though the PR says "one engine": two forms by degree remain.
- d-S3, unsure. `strip_rows` walks the column's nodes as `column_integrals` does,
  a second copy of that loop.

## Not run

Full suites (the hosted gate on this head is green: kernel tests, slow set, lint,
tools; `closure` was still running), `Dual`, `Sym`, the PR's timings, a moved body
end to end, a thin strip in a body.

---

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
