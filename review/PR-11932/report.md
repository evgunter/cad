# Review of PR 11932: five small import rows

Head reviewed in full: `d92a27fa5df`, against its base on main, `966fc56cd3a`.
The branch has since moved to `5af99ddf2c4`: two commits, tests and tracker
only. I read those and ran the changed tests. No `src` file differs between
the two heads.

**Verdict: APPROVE-WITH-FIXES.** All five claims hold. No inside-out wall came
in and nothing that main takes was lost. One comment is now false, and the
walls it is about get a refusal that names the wrong cause (finding 1).

## Findings

### 1. MINOR: a notched cone wall stated inside out is refused as a wrap-edge fault

*Confidence: sure (ran).* `normalize_shell` says
(`crates/step-import/src/normalize.rs:154`):

> an inverted cone wall holds its apex on the side its bit claims, and is
> refused as inverted, not cut.

That is no longer so for a cone wall with any edge in its outer loop that is
neither a rim nor a line. `wall_inversion` leaves it, `singularity_vertices`
finds the apex inside the face, starts to cut it, and refuses:

> entity #120: a wrap edge ends at a vertex the face's loop passes more than
> once; where the loop walks it out and back has no one reading

Main says that entity #120 is ORIENTATION-INVERTED, which is the truth.

- **How to get one:** a frustum with flat ends, a whole turn, with a slanted
  notch or a crossing hole that joins its outer loop; turn the wall's
  `same_sense`. Of 230 inside-out variants of 44 such cones, 10 changed from
  the first message to the second, at 1e-9 and at 1e-6 alike. 31 more say
  "wrap edge" on main too, so the fault is older and this PR widens it.
- **It is only the message.** All 230 are refused at both tolerances.
- **Fix:** at the least, make the comment say what is so. Better, have the
  apex cut refuse as `inverted` (`normalize/singularity.rs:335`) where the
  wall's own loop puts the apex outside. A tracker row would do for that.

### 2. NOTE: the at-rest gate does not say which face is inside out

*Confidence: sure (ran).* The early check names the entity. The gate says "a
curved face is inside-out" with no entity and no place. Of the 137 variants
in the five sets below that main refused early and the head does not, 69 now
get that sentence, 61 get "a solid encloses negative volume" (the whole solid
turned), and 7 are finding 1. That belongs with the gate, not here.

### 3. NOTE: two guards that no test holds

*Confidence: sure (ran the mutants), with the suite's scope as stated below.*

- `ru_a == ru_b` in `wall_inversion` (`normalize.rs:788`): dropped, every test
  passes. With generators alone beside them the two rims always run opposite
  ways, so I think it cannot matter for a loop that closes. The doc's
  "with opposite `u`-directions" could go with it.
- The last loop of `first_hit` (`singularity.rs:747`), which offers the
  landings of the second reads: dropped, every test passes. Not this PR's
  code, but a landing lost there would now be blamed on the file.

## The claims

### 1. No inside-out wall comes in: holds

Sound walls were built by the kernel's own booleans and exported. Then one
curved wall, all curved walls, or every face was turned, by `same_sense`, by
the bound's flag, or by both.

Walls: rod, ring, frustum, cone near its apex, slanted ring; a whole turn, part
of one, nearly a whole one. Cuts: a slot from the side (0.1 to 0.95 of the
turn), a crossing hole (spline edges), slanted and end notches. Ends flat or oblique.

| ε | inside-out files | imported, head | imported, main |
|---|---|---|---|
| 1e-9 | 929 + 1364 | 0 | 0 |
| 1e-6 | 1164 + 1412 | 0 | 0 |
| 1.37e-12 | 372 + 430 | 0 | 0 |
| 1e-9 and 1e-6 | 230 whole-turn cones | 0 | 0 |

So none is "read as the right body with the turn reported" either. A turned
bound is refused before any wall is read: an edge is not used once each way.

With `wall_inversion` switched off, 166 sampled one-wall flips at 1e-9 were all
still refused: the gate holds this claim, and the early check words it better.

### 2. Nothing main takes is lost: holds

3,334 readings of sound files, some with their numbers rounded to 5 to 8
digits: main imports 2,594, the head 2,879. **0 lost, 285 gained**, and all
285 were refused by main as ORIENTATION-INVERTED. Every imported body has the
native one's counts and its volume to 1e-5 relative (1e-4 where the file's
numbers were rounded hardest). Where both import, the results are the same.
The head refuses no sound file as ORIENTATION-INVERTED, at any of the three ε.

### 3. `PolygonOrientation` changes no answer: holds

By reading: `interior_is_on(b)` is `b == same_sense`, so each of the three
sites (`mint_band`, `wall_inversion`, `up_is_below`) is the same boolean as
the expression it replaces. Turning each site over turns tests red (14, 53 and
26 of them). The fourth spelling, `outside_the_ring`, is filed.

### 4. The report is keyed by record and kind: holds

I extended the new test's file to five parts that share one plate, reading its
two bowed curves at 1 nm, 1 nm, 2 mm, 2 mm and 3 mm. The head reports four
records: each curve once as a circle and once as a line, no duplicates, in the
ledger too. Main reports two. Keying by curve alone turns the new test red;
matching the built edge by curve alone turns
`a_promotion_stands_where_an_edge_carries_it` red.

### 5. The probes can go red, and the deleted ones are covered: holds

- With `planted` made to plant nothing, 14 probes go red at 1e-9 and at
  1.37e-12, and 13 at 1e-6. `a5_nearly_coincident_planes_refuse` stays green at 1e-6, as it
  should: there the moved file and the unmoved one read alike.
- `p6` is in C7, `r2b_c6_diagnostic` in C6 and D1, `d6b` and `d6c` in D7, and
  D2 walks `d2b`'s grid loop for loop. All five and `r2b2` only printed.
- `a3_sweep_all_tiers` went at the new head. Each of its 13 files is a `Pass`
  row in `tier_gate`, which now goes through every file.

## Mutants

At 1e-9: `step-import`'s lib in full (245) and 249 of the 584 in `all`, by name.

| Mutant | Red |
|---|---|
| `wall_inversion` never runs | 2 |
| other edges skipped, as on main | 1, the new slotted wall test |
| lower rim swapped for the upper | 54 |
| `ru_a == ru_b` guard dropped | **0** (finding 3) |
| `mint_band`'s side turned | 14 |
| `up_is_below` turned | 26 |
| report keyed by curve alone | 1 |
| `promotion_carried` ignores the kind | 1 |
| `first_hit`: second reads' landings dropped | **0** (finding 3) |
| `first_hit`: second reads on the whole ray | 2 |
| `first_hit`: farthest landing, not nearest | 9 |

## Test runs

- `d92a27fa5df`: the lib at 1e-9 and the 249 at 1e-9, 1e-6 and 1.37e-12 all
  pass. I did not run the other 335, except as follows.
- `5af99ddf2c4`: `tier_gate` and `probe_review` pass at 1e-9. At 1e-6 the
  corpus row reports two files, `clear_by_30nm_oval.stp` and
  `clear_by_30nm_round.stp`, and at 1.37e-12 the oval alone, as the body says.
  Main refuses the round one at 1e-6 too, so the change uncovers it and does
  not cause it.
- The PR is a draft, so CI has skipped its test and lint jobs on both heads. I
  ran neither clippy nor the format check.

## Style

- `normalize.rs:702` and `:714` run past the comment's width. Rewrap them.
- `:714`, "A winding that is its sense's", is hard to read. "A winding that
  agrees with the sense" says the same.

## Second look: `bd9e0bdc29f`, the new inverted-cone refusal

**No sound file that `d92a27fa5df` read is refused.** Finding 1 is fixed.

- **Cone tips that hold their apex:** 6,835 readings at the three ε. Both heads
  import the same 1,405, with the same counts and volumes. Bases flat, stepped,
  slanted and spline-cut; holes beside the apex; flat cuts through the apex and
  near it; bounds labelled hole as outer, none or both. The new refusal fired
  on none of the 6,835.
- **The first look's sound files:** 3,334 readings, the same 2,879 import.
- **The 230 turned cones:** all refused at the three ε. 74 now get the new
  message, among them all 41 that said "wrap edge". 2,141 readings of turned
  tips are all refused too.
- **Thin spots:** both heads refuse the other 5,430 tip readings, for older
  reasons, so those say nothing of the new check. Only 113 of the 1,367 files
  at 7 digits import. Near the apex, 16 readings of cuts within 300 ε import,
  and 153 of cuts and holes 1e-7 to 1e-3 from it, nearly all at 1e-9.

**Correction, after the merge.** The tips above never reached the new check
with the apex inside the face: our export always states a strut edge to the
apex, so the apex is a vertex there. I took the struts out, as other writers
do, and ran again: 1,135 readings at 1e-9 and 1e-6, the same 456 import on both
heads, **none lost**. (1.37e-12 was not run on these.) But 67 of them, all with
a hole labelled as the outer bound beside a cut near the apex, now read
`ORIENTATION-INVERTED`. `d92a27fa5df` refused them too, for the ring beside the
apex. The wall is not inside out there; the label is wrong. I had told you that
no hole reaches the check as the outer bound, and that is not so.

Why sound cones are refused at all: `sound-cones.md`, beside this.
