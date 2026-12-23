Report A

**Verdict: APPROVE-WITH-FIXES.** The fix does what it says and I found no regression and no wrong certificate while `R·chart_slack` stays under ε. But the PR widens what reaches the fixed-angle concession, and the filed row and PR body say it does not. Fix: either gate the short-joint band end on `R·slack` against ε (the row's own "Owed"; `R` is at hand in `clearance::one_sphere`), or correct the row and body and accept the wider reach knowingly.

Baseline is the merge-base `2c673e2a6d` (origin/main has moved 346 commits; base..head is exactly the PR's 4 files). Probes were test modules added to both trees, working-tree only, now removed.

## Findings

**MAJOR 1. The concession is newly reachable by configurations main refuses; "concedes no more" is true of the bound, not of the reach.** `injective.rs:5397-5405`, `5681-5700`; row file line 15; PR body "A limit that main already has". *Likely; demonstrated at reader level, not at body level.*
- Main's band moved only by a box *past* the pole, which a lift produces by a few floats (plus the cell's own 1-ulp overhang). Head moves it for any box up to one full slack (about 50 floats) *short*, which a real vertex near the pole produces.
- Run, `one_sphere_meets_on_shared`: two coincident polar caps `v ≤ −π/2 + k·slack`, each bounded by its own latitude edge through one shared vertex, every station on both faces. Head certifies 225/225 cell pairs at k = 0.9, 0.5, 0.05; baseline 20/225 (the 20 are pairs with disjoint `u`). At k = 1.5 both give 20/225. Truth by hand: the faces coincide on the cap, and its pole is `R·k·slack` from the only thing shared, which is 1.0e-11 at R = 1000, ten ε at 1e-12.
- Baseline certifies 225/225 only when the same boxes lie 0.9 slack *past* the pole, so "main could" holds in principle.
- Body level, run: lunes whose chart axis is tilted 5e-15 or 1e-14 (vertices that far off the chart poles) read `Embedded` with 0 splits on head and `Refused(Budget Pairs)` on baseline, at every ε and at R = 1e-6, 1, 45, 100. At R = 100, ε = 1e-12 the vertex is 1.0 ε off the chart pole. These bodies are valid, so this is reach, not a wrong certificate.
- I could not build a wrong certificate on a body: at R ≥ 300, ε = 1e-12 the tilted fixture fails in `mint_pcurves` (`NoGeneralLane … Pose/Azimuth`), on both trees. A cap with a latitude edge inside the slack was not tried.
- Answer to claim 4: not at a smaller radius (same angle); yes by bodies main refuses.

**MINOR 2. The row and PR body misstate this.** Row line 15 ("predates that PR, which concedes no more") and line 46 ("no body … whose joints or rows stand near the whole slack"): the tilt bodies above stand at 0.45 to 0.9 slack and are certified only with this PR. *Sure; run.* The 45 / 90 / 1.12e-14 arithmetic is right.

**MINOR 3. `pole_band`'s "the key adds nothing" holds only while `R·slack < ε`.** `injective.rs:5376-5380`. On a large sphere the slack concedes more than the key's ε would, and a vertex tier 3 reads as *not* at the pole is read as at it. The stated reason (a key alone would concede ε) is true. *Sure; inspection plus finding 1.*

**NOTE 4. README says the opposite of the code.** `crates/topo/README.md:679-680`: "a tied vertex, a pole: the question reads them from the verdict". Step 2 decides "at the pole" by chart slack (as main did, by rounding), and `pole_band`'s doc now argues against the verdict's reading. No *Not yet* beside the rule. *Likely.*

**NOTE 5. Claims 2 and 3 hold.** *Sure by inspection; edge cases run.* Every reader only loses by a narrower band: the sliver's rectangle grows, `places_off` places fewer stations, step 4 skips only marks wholly at or below `south`, and step 2 gates every pair in which both cells reach `south`. A strip cell against a cell strictly above the strip is certified without a shared vertex, correctly (latitudes disjoint); touching or straddling cells are refused. A row box inside the slack that is no joint ends the band too, but the concession still needs a shared joint, so it stays inside the same cap.

**NOTE 6. Claim 6 holds on what I ran.** 43 lunes at each of default ε, 1e-6 and 1e-12 (R 1e-6 to 1e3, moved, chart axis ±z and tilted 1e-3, 0.4, 5e-15 to 1e-11, two `u` ranges): no head verdict worse than baseline, no split count higher; all 21 differences are head `Embedded`/0 splits against baseline `Budget(Pairs)`/4093. 26 overlapping lunes on head: all refused, none `Embedded`. Tilts of 1e-3 and 0.4 refuse `Uncertified` on both.

**NOTE 7. Mutants (claim 7), 18 run by env switch on the head, 189 pole and sphere tests each.** Killed: short joints left in the band (south, north, both); slack ×4; slack = ε; box by nearer end; band at nearer side; shared vertex not asked; either face's vertex; sliver stopped at the pole; stations not asked; cells counted as boundary (killed only by an older row). The two clearance rows do reach their readers: both go red with short joints left in the band.
Survivors:
- slack halved: nothing pins a joint between 0.5 and 1 slack as at the pole;
- `<` for `<=` at the slack: the boundary is unpinned;
- "first box at a pole" for "farthest": no row has two boxes at different short distances beyond the cell's own fold;
- a joint taken by its nearer end in step 2 (pre-existing condition): every joint mark in the rows is a point;
- `POLE_REACH_SLACKS` halved: cost only, as documented.

## Ratings

- **Idiom and structure: 4.** One function changed, three call sites; `pole_band(boundary, cells)` takes two same-typed positional iterators, and swapping them compiles.
- **Test quality: 3.** Rows are red without the fix and name their mutants, but the slack is pinned only from above at 2×, and "two copies of one face are not read" is asserted only for faces that leave the strip.
- **Honesty of docs and comments: 3.** Careful and mostly exact; findings 1 to 3 are the places where the text reassures more than the code supports.

## Style

- **(marks most) The strip contract is prose.** `injective.rs:5369-5374`: "each reader accounts for it" names three readers; nothing makes a fourth account for the strip. *Likely.*
- **(marks most) `chart_slack` now carries two meanings**: rounding of a lift, and "how near a vertex is the pole". The second is a geometric tolerance with no R or ε in it. `5390`, `5400`, `5404`. *Sure.*
- `on_sheet` returning the slack (`6453-6459`) couples the sheet test's tolerance to `pole_band`'s. The value is always `few_ulps(TURN)`: a knob that never varies, and the test asks for it as `chart_slack(&[])`. *Likely.*
- "n floats from x" is spelled four times: `injective.rs:74041`, `74511`, `clearance.rs:16058`, `16097`. *Sure.*
- `pole_band`'s doc is about 37 lines for 20 of code, and its south and north halves are mirrored by hand. *Sure.*
- Stale wording: `clearance.rs:7438` "the face's part of the cell is then at most that pole" is now the sliver out to the slack. *Likely.*
- Sweep: `chart_regular` (`injective.rs:11781`) compares a rectangle with the pole's latitude strictly, one-sidedly, and uses `pole_latitude`, the body's own search name; the body reports no other hit. Probably safe by its vertex check; I could not tell. *Unsure.*
- `a_shared_vertex_near_the_pole_is_not_at_it` (`74106`): all three samples are at or beyond 2 slacks, so its "*Breaks if* … a slack wider than the sheet's" holds only from 2× up. *Sure.*

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6 (the large-sphere limit is scheduled as a P1 row), Q7, Q8.

## Not checked

- topo's whole fast set, clippy, fmt, doc gates, `run-gates` (only `work.py lint`: clean).
- The `seam_siblings` tests and anything in `sweep`, including the row's ball measurements at R = 1 to 1000.
- Bodies at `Interval`, spindle sheets, a body with both a short and a past joint at one pole.
- ε = 1e-9 was run only as the default.
- Probe logs are in my scratchpad as `scratch`.
