# Review of PR 11362 at fa0ec2df42a (base 13ba55f33c4)

**Verdict: NOT-MERGEABLE-AS-IS.** The PR mends its row, and I found no turned face that it newly passes. But it refuses sound bodies that the merge base builds, and the PR body does not say so. The likely mend is small: finding 1 gives one that I ran.

Branch: `scalar/review-an-edge-on-both-sides-bounds-nothing`. `8482e5514fe` holds the rows only. `1766d11f52a` holds the probe and the mutants, and is not for merge.

## Findings

**1. MAJOR, DEMONSTRATED (sure). The PR refuses bodies that main builds today.**
- **Shape:** a ball less a round hole *opposite* its seam, less a 30° notch at a pole (azimuth 30, above 0.6), united with a 30° wedge at that pole (azimuth 150).
- **Merge base:** builds. **PR:** refuses with `CurvedSideUnread { BothPoles }`.
- **Same split:** two corners at each pole, made by notching both poles and adding a wedge at both, or by a wedge cut over both poles with one added at each. In both the hole is opposite the seam.
- **Measured on a real build of 13ba55f33c4**, not only on my emulation. Row `a_ball_drilled_clear_of_its_seam_with_two_corners_at_a_pole_builds` is green there: volumes add up, and check 6 names every turned sphere face. At the frozen head it is red; it is `#[ignore]`d on the branch.
- **Cause:** the hole is a loop of its own, so the base had two loops, read them, and held them to `one_outline`. `PolePasses::untold` (`spline_trim.rs:1587`) now refuses wherever the poles' turns are equal and more than one.
- **Why it was missed:** the PR compares with the parent of 11204, not with main. Its new P1 row describes only the hole *on* the seam.
- **A mend that I ran (mutant 15):** let `untold` refuse only `times == [[1; 2]]`, and let `one_bit` skip `one_outline` where the poles are passed more than once each.
  - Every still-refused scene then builds, the P1 row's shape included. Each turned one is refused by `NoClosedLift` or `NoOneRegion`.
  - The 113 rows of `spline_trim`, `surface_boundary`, `pcurves::lift` and `pole_slit` stay green. In 261 random results it named the same turned faces as the PR.
  - Why it works: with k ≥ 2 turns at each pole, the wrong bit winds round the face k−1 times and round its complement k times. The point reader refuses that. Only k = 1 closes on two good regions.
  - So the P1 row's "that is a reading of an angle" looks unneeded. The reader's agreement is evidence and not a certificate, but the PR already relies on it (finding 2).

**2. MINOR, DEMONSTRATED (sure). The counts do not tell the bit where a tie stands at a passed pole.**
- `turns` and `one_bit` (`spline_trim.rs:1522-1552`) say that the other bit moves the winding "one for each pass". By hand it is one for each *corner*, and a tie splits a pass into two corners.
- **Commonest case:** a ball drilled on its seam and notched at one pole. The pole inside gives 2. The notch gives 1 by the PR's count and 2 in fact. So the counts say "told", and `wound == owed` holds under both bits.
- **Mutant 12** (the point reader's agreement test off): 8 of 26 turned faces on the fixed ball scenes pass check 6 in silence, against 1 without it. That one is named by the `Pcurve` finding.
- **Mutant 14** (corners counted, agreement test off): only that one is left. But counting corners with today's `untold` refuses sound bodies, so do not make that change alone.
- **Unmutated, all are refused**, by the reader's `NoOneRegion`. So this is a false statement in the docs and in the PR body ("Those counts tell the face's bit wherever…"), and no wrong answer. Row: `a_drilled_ball_notched_at_a_pole_is_told_from_its_turn`.

**3. MINOR, DEMONSTRATED (sure). "One shape" is a class.** It is any face whose turns are equal and above one. The P1 row says that no user's body with two corners at each pole is known, "since the second notch at a pole refuses in the join". A notch and then a *union* at each pole makes one, with no hole at all: ball −up −low +up +low.

**4. MINOR, DEMONSTRATED (sure). Three guards are unpinned.** Each mutant leaves the 113 topo rows and the PR's sweep row green:
- 7: `wound != owed` off
- 9: the loop check for both poles inside off
- 5: a pole inside ignored

**5. NOTE, DEMONSTRATED (likely unreachable). `untold` and `one_bit` do not read `told`.** A corner counted at a pole can make 1/1 into 2/1, which skips `one_outline`; the base always asked it. On a hand-built lune whose hole has a corner 0.5ε from the pole, turned, `chart_side` gives `Ok(Negative)` where the base refused. The closed form still names the face, and `RingMeetsOuter` and `LaminaWedge` refuse the body.

**6. NOTE, DEMONSTRATED, on base and head alike. A turned lune can pass the whole of `validate_geometric`.**
- Ball ∪ a 90° wedge, the lune turned: volume 24.4086, exactly the wedge less the ball. That is a valid solid, so the face really encodes no side.
- "ballup" less two leaning cuts, plus a wedge (`random 2`, scene 48), the lune turned: volume 24.3366. By my arithmetic the wedge less the ball is 24.4086, so a removed chunk of 0.072 counts as negative. That is no solid, and it passes.
- `check-7s-negative-volume-at-the-walk-is-pinned-by-no-row` has only the case that `NegativeVolume` catches. This one is owed a line there.

## Claims

1. **Held.** 424 random results plus the fixed scenes, every sphere and cone face turned, PR against the base's reading in one binary. The numbers silent in check 6 are equal in every set. They are of three kinds:
   - lunes through each pole once (finding 6)
   - faces whose turned rows do not mint, named by `Pcurve`; mostly cones with a tie at the apex
   - one sphere face, named by `ChartSingularityNotAVertex` and `CycleOffFaceSide`

   None is a hole that the PR opens. Lemon and apple are covered only by the hand-built rows: every Boolean that I tried on them refuses.
2. **Falsified** with a tie at a passed pole (finding 2). It holds for several holes, for a pole inside and for a tie between two holes. With a tree at an inside pole the cycles never enter the pole, so the count stays two.
3. **Held** on a ball, by hand. The both-sides edges form a tree there, since a closed one would split the face, and the two halves of an edge always run opposite ways. A horn's one-point cusp breaks that argument: not settled.
4. **Held, by inspection.** `ring_decks`, `loops_bound_a_region`, `Trim::of`, `drawn` and `chain_wound` all take a whole loop that was read. No open run and no `Lift::decided` reaches them. A skipped placeholder's joints are the identity.
5. **Falsified** (findings 1 and 3). Everything else that I built, builds here.
6. **Held for Booleans.** Tool edges 1.01ε to 11ε off the axis refuse as undecided. By hand the edge near the pole does not certify at those distances. An edge that passes a pole without a vertex *is* counted as nought in `PolePasses`; the chart-singularity arm refuses it (by inspection). Finding 5 is the remainder.
7. **Held**, by inspection and by the PR's own row, green here. `TrimChart::revolved` has no spheroid and `unbuilt_kind` refuses first.
8. **Held.** `one_each` asks for one cycle, once at each pole, each told. Mutant 10 (`told` ignored) is green, so that word is unpinned.

## Mutants of the brief

| Mutant | Topo rows | PR's sweep row |
|---|---|---|
| One pole's count dropped (2, 3) | red, 4 rows each for the one I could read in full | green |
| Seam pieces counted (4) | **green** | **green**; red in mine |
| Pole inside ignored (5) | **green** | **green** |
| Winding without the joints (6) | **green** | red |
| `one_outline` off (8) | red, 2 rows | green |

`a_hole_tied_to_a_pole_is_a_hole` says that it breaks if passes are counted on the loops. Mutant 4 does that and it stays green, because the closed form or `one_outline` still answers.

## Style (Q1 to Q8 exercised)

- **Matters most, sure (Q5):** `BothPoles`' sentence is false for the P1 shape. It says that the boundary "passes both poles … as often as each other", but there it passes one twice and never reaches the other.
- **Matters most, sure (Q2):** the long argument on `one_bit` states a rule that is wrong (finding 2). It is longer than the code that it defends.
- **Sure (Q3):** see `a_hole_tied_to_a_pole_is_a_hole`, above.
- **Sure (Q4):** `work/splinewall/a-closed-collapsed-side-has-no-turn-or-side-reading.md:66` still builds on `passes_both_poles`, which is gone.
- **Likely (Q4):** `check-6-passes-an-analytic-curved-face-whose-side-it-does-not-read.md` still says that a ball's lune less a petal is read by no reader. This PR reads it.
- **Likely (Q6):** the table's "400 random: balls, lemons, apples, cones" reads as Boolean evidence on lemons and apples. None of mine built.
- **Sure (Q1):** `SurfaceWalk::cycle` and `members` carry the same doc line. `entered` is `pub(crate)` beside a private `members`.
- **Likely (Q7):** `untold`, `one_each`, `turns` and the tail of `one_bit` are four separate tests on one small table of cases. Finding 1 sits between two of them. One `match` that names the cases would show it.
- **Unsure (Q7):** in `read_surface_cycle` the closure `turned` means "turned through", in a file where "turned" means the bit flipped.
- **Unsure (Q8):** check 6 builds `PolePasses` twice for a face that reaches the point reader, with a linear search of the walks for each half-edge.

## Deviations

- The P1 row is disclosed and scheduled, but it describes too small a class and calls it older than this PR. For holes off the seam it is this PR's own regression, so it should not be left to that row.
- No other silent deviation found.

## Executed, and not

- **Ran:** 19 fixed scenes on two balls, and random seeds 1, 2 and 5; near-pole poses; mutants 1 to 12, 14 and 15; the 113 topo rows under each but 12 and 14; the PR's sweep row under 0 to 10; my rows on the head and on a real base build.
- **One volume sum in 379 random ones** missed by 1.4e-6 (`random 5`, scene 41). I did not trace it.
- **Not run:** the full `topo` and `sweep` suites, the interval lane, other ε, clippy, the gates, and a build of `3feec25154`. My rows were compiled through an example, not through `tests/all.rs`.
- **Machine:** I used the express slot for small builds. At uptime 3501 s, near 17:48 UTC, the kernel killed a 7.3 GB `rustc` that was not mine; two of that size were running. My small compile was waiting for memory about then, so the implementer's lane may want to check that build.
- **Cleanup:** both my target directories and the base worktree are deleted. The review worktree is on the pushed review branch.
