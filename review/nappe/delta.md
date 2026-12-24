# Delta review: the fix pass (frozen head `04b73dbf43`, its own diff `48ab92b7c0..186d715c65`)

## VERDICT: APPROVE

The new bound is never under the distance in anything I ran, and its looseness is what the item says. M-1 is cured. Every clause of the bound now has a row that goes red without it. The two notes below need no further read.

## The bound

- **Never under the distance.** Stands: derived, and executed. By hand, all three bounds on `|a|` hold for every part. `a` is linear, so its corners bound it. `|f| / b` holds wherever `b`'s floor is positive. For `h + √(h² + |f|)`: with `d = −σz sin α`, `b ≥ |a|` where `d ≤ 0`; where `d > 0`, either `a ≥ 2d` and `a(a − 2d) ≤ |f|` gives it, or `a < 2d` does. The deepest `−s` is at the near radius and the low end, where the code reads it. Executed, none under in any:
  - 400,000 boxes on both nappes, and 200,000 segments with `|f|`'s sup over the segment alone;
  - 469 curved carriers beside the apex (none cleared, so this tests the bound and not a verdict);
  - 1,937 lines past the apex: 0 clear past ε, and 0 refused though within ε (round 1: 5; main clears 496 past ε).
- **How far over.** Stands. The `√2` is right by hand: `a` and the foot are each 1-Lipschitz, so each varies by at most the box's diagonal. Over 200,000 boxes the worst was 1.15 diagonals over the box's nearest point, and at most 1.16 times the reading it replaced. Main's reading exceeded the same 1.41 on 50,756 of them.
- **Cost.** 300 / 611 / 2,252 rounds for 300 rulings at the three ε, as in round 1; 1,780 slants into the apex, 0 refused, 18 rounds at most.
- **Nothing else moved.** The 100,000 readings off the nappe hash to `77100b4d73f82f40`, as on main.

## The claims

- **M-1 is cured.** Stands, executed.
  - My 35 poses at the edge's door: none refused, at each of 1e-6, 1e-9 and 1e-12.
  - I did not rerun your 486 rulings. On my own 294, up to 0.9 ε off, the head refuses 42 and main 64, and none that main takes.
  - On 3,691 other lines within ε, leaning up to 0.3 ε and starting short of, at or past the apex, the head refuses 268 and main 372, again none that main takes. 243 of those are the same on both trees: wide cones whose edge's middle is so near the apex's plane that no nappe is decided, so limb 2 gives no reading. Of the rest the head refuses 25 and main 129, and all 25 are 0.88 ε off or more.
- **B, restated, does hold something.** It is red where the corners are not read, and under no other of my mutants. Row C is red there too, so B adds no cover of its own. It says which clause broke without a search, and is worth its lines on that ground only.
- **The 30 ε net ends OFF, and that is true of it.** At the apex's plane it is 28.7 ε from the double cone, and so at least that from either nappe. I swept the shift from 0 to 30 ε over three spans, at `f64` and `Interval`, and over `[-1, 1]` at three ε. It ends OFF at 11.5 ε from the double cone and beyond, and Undecided at 8.6 ε and below, the ruling itself included. There is no false OFF. The open P3 on a ruling through the apex still describes it.
- **n-1's P1 reproduces from its text.** I built the three nets from the item alone: check 4 certifies each at `f64`. Envelopes: 0.902 ε at `h = 100 ε`, 0.156 ε at `h = 10 ε`, and 0.902 ε at half-angle 0.05 with `h = 3 ε`. Limb 2 at the face reads them 100, 10 and 3.06 ε off. I did not run the `Interval` half. See D-1.
- **n-2's P2** says what I read, and says that no body was built. The two closed items' texts match the code. I did not check "9 rounds in 192".

## Mutants of the new bound

Run against `limb_bound_rows`, `analytic_net_rows`, `apex_end_rows` and `one_reader_rows`. All twelve are red. The unmutated head is green there at each of the three ε.

| mutant | red rows of the unit |
|---|---|
| foot at the far radius | row A and 4 more |
| foot at the high end | row A and 5 more |
| corners not read | B, C |
| only the first corner | `a_nappes_reading_is_over_its_parts_distance` |
| only the second corner | 5 |
| first corner at the near radius | 5 |
| depth from the high end | 6 |
| `√f` with no depth | 4, row A among them |
| `h + √(h² + f)` not read | `a_ruling_refused_beside_its_apex_is_told_near_its_distance` |
| `behind` dropped | 7 |
| `max` for the root of squares | 5 |
| lever not read | 10, C among them |

m-2 and m-3 are closed by this.

## Findings

**D-1. NOTE. The P1's case gives the net and not the door.** `work/pcert/check-four-divides-by-a-cones-lever-with-its-foot-behind-the-apex.md`. Confidence: sure. The geometry is complete and the numbers come back. What I had to find elsewhere is how to state the start on the apex: the image comes from `chart_pcurve_over_ends` with `SingularEnds { start: true, end: false }`, and `apex_end_rows.rs` has the helpers. Naming those two would save the next reader the search. The weights (all 1) are not said either.

## Style

Questions exercised: Q1, Q2, Q4, Q5, Q7, on the fix's diff only. S-1, S-2, S-3, S-5, S-6 and S-7 are taken as I meant them. `upright` and `foot_along` each leave one spelling. S-4 and S-8 were unsure when I filed them, and I do not press them.

- **D-2 (Q7).** `analytic_net_rows.rs:670`: the doc line of `beside_the_apex` that ends "is on." is not wrapped as its neighbours are. sure.

## Executed, and only read

Executed on this head: everything above with a number, in a debug build with my mutants switched off by default. Only read: the merge of main (its combined diff is empty), the trackers' texts, and the new P2. Not run: the full fast sets and the slow rows, as you asked.
