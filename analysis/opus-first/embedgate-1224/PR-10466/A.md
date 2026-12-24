## Review report, PR 10466

Head `7901fd53cc`. **Verdict: APPROVE-WITH-FIXES.** I found no unsound reading and no crossing pair certified. The fixes are to tests and comments.

### Findings

**MINOR 1. No row guards the derivative being enclosed over the whole stretch.** `wall_row.rs:100-103`; sure; demonstrated.
- This is the mean value form's central step. I replaced the enclosure with the jet and chart rate at the stretch's middle, which is not a bound, and all 8 rows stayed green.
- Halving the step (`(iv(piece) − at(m))/2`) also stays green, because the 1.02 ε rows are too coarse to see it.
- The body's table does not list either break.
- Neither my oracle nor my reading gave a body that the middle-only version wrongly accepts, so this is a missing guard and not a live fault.
- A row whose image bends inside one stretch by about ε would show it.

**MINOR 2. "Red for each condition dropped" is not true.** `wall_row/rows.rs`, doc of `only_a_plane_along_the_edge_itself_is_read`; sure; demonstrated.
- Dropping `c.along.vertex.is_some()` (`wall_row.rs:52`) turns nothing red.
- Two more breaks survive all rows:
  - Not dividing by `|∇ψ|` (`:104`). Every fixture plane has a normal within rounding of unit length.
  - `may_read` (`:66`) without its test that the face is a spline wall in its own chart. The exemption then goes to any face met along a row, and only "any carrier" is tested. That condition is what limits who loses the refusal at the root (claim 5).

**NOTE 1. The body test does not guard the exemption at the default ε.** Sure; demonstrated.
- With the exemption dropped, the four asks give identical receipts at 1e-9 and identical verdicts and splits at 1e-6 (55, 157, 55, 155).
- It is needed at 1e-12. There the second ask is refused `Departure` after 24 splits.
- So the exemption earns its place, but at default ε only the unit row holds it. The body should say so.

**NOTE 2. "The bound closes with the square" holds only where the wall and the curve are smooth.** `wall_row.rs:23-28`; likely; by inspection, consistent with a run.
- At a kink inside a stretch, `du`, `dv` and the chart rates are hulled separately. Their product no longer encloses a value near zero, so the bound closes linearly.
- On walls and edges with uneven degree-1 knots, 194 of 363 short cells well within ε were read. I did not separate the kinked cells from the rest.
- This only refuses, and nothing wrong was accepted. The sentence wants its premise stated.

**NOTE 3. What the exemption costs when nothing signs the pair.** Likely; by inspection.
- A plane part stuck at a vertex, beside a wall met along a row, was refused at once. It now runs to the depth floor or the pair budget.
- The body says this. It also changes the refusal's name for that kind of pair, which the body leaves to inference.

### The claims

1. **Bound: holds.**
   - `cuts_of` covers `c.t` exactly, its last cut being the end itself.
   - `c.t` is the curve over the rectangle's columns. A spline row is not read past its span, and `past`, `run` and vertex zeros are refused.
   - A chart curve off the patch gives no window and is refused. No such case was accepted.
   - Reversed curves and uneven knots passed.
   - A not-a-number cannot slip through `f64::max`, because `ends()?` refuses it first.
2. **Two distances: holds.**
   - The sum of the two maxima is at least the maximum of the sums.
   - Curves parametrised apart read as a large gap, so they refuse.
   - The plane face's own slip is inside the sum: the stored edge's distance from the plane is at most the two together.
   - The worst accepted sum was 0.998 ε.
3. **Region: holds.** Each column holds one curve point within `c.t`, and `ψ`'s rate across has one sign over the whole rectangle. A degenerate chart gives a leaving direction whose norm holds zero, so it is unsigned.
4. **Crossings: none certified** (oracle below).
5. **Exemption: sound.** It only removes a refusal, and certification still needs an arm. The lens's pencil is lost to these pairs, but it reads cylinder walls only, so nothing that was certified is lost.
6. **Who is asked: right.** `sign_on` answers `None` for every row in the carrier arm, so the new reading only fills that gap. One theoretical change: a pair now signed here can be refused `TurnContradicted` before the later arms are tried. That needs a body whose recorded turn is wrong.
7. **Rows:** see the mutant table below.
8. **Docs, tracker, slow list.**
   - Tracker lint passes.
   - The body's split counts at 1e-9 and 1e-12 are exact.
   - The reflex-corner issue filed as P1 is real. The two walls along `x` refused at each of the four other placements I finished, and one of them at a fifth.

### What I ran

**Oracle on `departs`.**
- *Walls:* random bicubic, leaning in the plane.
- *Edges:* quadratic, reversed and not.
- *Cells:* both axes and both sides.
- *Planes:* lifted and tilted, with unit and non-unit normals.
- *Errors:* 0 to beyond 2 ε.
- *Sizes and frames:* 1e-3 to 1e3, frames out to 1e5.

| ε | Cases | Read | Crossing walls | Bad |
|---|---|---|---|---|
| 1e-6 | 3,591 | 609 | 219 | 0 |
| 1e-9 | 9,855 | 744 | 752 | 0 |
| 1e-12 | 4,508 | 60 | 329 | 0 |

Broken to take the larger distance instead of the sum, the oracle went red in 19 of 107 readings. It did not catch the plane or image rate being dropped; the PR's own rows do.

**Pairs through `first_order`, both orders.** 105, 70 and 68 pairs at 1e-9, 1e-6 and 1e-12; 57 certified, 16 of them where the new reading answers; the order never mattered; none bad. Only one truly meeting pair arose at each ε, so this run is weak evidence. The table above is the real check.

**Body row.** Passes at the three ε. With the new arm off it is refused at the first ask, after 580 splits. With the block's face at 0.8, 1.1 and 1.25, and at two other sways, all ten asks of the swaying walls hold in 51 to 191 splits.

**Mutants on the PR's rows.**

| Result | Broken |
|---|---|
| Red | plane rate; image rate; larger for sum; image ignored; plane ignored; first or last stretch dropped; one stretch; either chart rate; rate across; `past`; `run`; another edge; exemption dropped or given to all |
| Green | middle-only derivative; half step; no `\|∇ψ\|`; vertex condition; exemption for any face |

### Ratings

- **Idiom and structure: 4.** Small module with one job; `leaves_by` is a clean extraction. `departs` and `may_read` spell overlapping conditions separately.
- **Test quality: 3.** Sharp ε boundaries, both poses, honest controls; five of my mutants survive.
- **Honesty of docs and comments: 4.** The body's numbers and limits are accurate; one "Red for each" is false and one rate claim lacks its premise.

## Style

- **Two spellings of "what this reads" (matters most).** `wall_row.rs:52-57`, `:66-70`, `:77-83`; likely. `departs`, `may_read` and `held` each match the plane, chart, spline and row conditions. `may_read` leaves out `past`, `vertex` and the single edge, so it can exempt a side that `departs` never reads. Nothing keeps them in step.
- **Visibility wider than its use.** `quadric/rows.rs`: `bent`, `patch` and `net` became `pub(in crate::injective)`, but `wall_row/rows.rs` imports only `Height`, `poses`, `wall` and `with`. Sure.
- **Fixtures borrowed across sibling test modules.** `quadric.rs:404`; likely. `wall_row`'s rows now depend on `quadric`'s. Shared wall fixtures want a home of their own.
- **Work thrown away.** `wall_row.rs:100-101`; likely. `spline_jet` reads second partials that are never used, and builds its boxes afresh 32 times a cell.
- **A hard comment.** `injective.rs`, carrier arm in `first_order`: "a plane's is read by the image's own bound" reads as if a plane had the image. Sure.
- **Unwrapped lines** in two row docs, e.g. `wall_row/rows.rs:165`. Sure.

**Questions exercised:** Q1, Q2, Q3, Q4, Q5, Q7, Q8; Q6 for the filed follow-up only.

### Not checked

- The two sweep tests still pending, topo's whole fast set, clippy and the gates.
- Rational walls and closed spline edges.
- The 11% cost figure. My timings came from a shared, unoptimised box and compare with nothing.
- Bodies at sizes 0.05 and 20: that run hit its time limit first.
- Main was not built. "Without the change" means the new arm switched off at this head.

My notes are in `/scratch/r10466-*`. The target directory is deleted and the tracked files are restored.
