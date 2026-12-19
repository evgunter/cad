# Delta read 2 of PR 9017: head `19c101051c94f424ac907c36bb7fdf5c9fadbcfe` ("yes"), its parent `4d192fd97bc7a5c25ca6809d023d4967e67bd93e` ("no")

Base `69ded2eee4cb8dee1eb08a09ea00c45f76585ba3`. Nothing later was read. No
other review was read. The question put to Ev is not weighed.

## VERDICT

- **"yes" state: APPROVE.**
- **"no" state: APPROVE**, as code for that answer. In it a fillet near a
  half turn still gives different verdicts in different frames (104
  designs of battery S and the lens at 1e-12). That is what the "no"
  answer admits, and it is the only difference between the states I
  found.

No MAJOR and no MINOR. Four NOTES.

## The items, as ruled

**MAJOR 1, the clearance's domain: fixed (executed).**
- The rule is in `Leg::fit`: the clearance reads while P_A is no farther
  from P than from P′ (`|P_A − P| − |P_A − P′| ≤ 0`), the distance
  between centres beyond; a decided tangency carries no other crossing
  and reads the distance.
- It follows from fit's principle. Near P the clearance is how far the
  landed arc stands from tangency; nearer P′ the landed fillet is the
  other crossing's and the arc moves by at least `|P_A − P|`. The switch
  is a float's sign with no band, and the two readings differ there; I
  checked that it cannot split a verdict: at the halfway point the
  clearance is the lens's depth, which the crossing decision already
  put past K·ε, and the distance is half the spread, so both sides read
  Positive.
- Battery M at 1e-6, 1e-9, 1e-12: 108 in-window bodies per ε, all build
  the asked fillet with its run, in both states. 0 built → refused.
  (Main refuses 15 of them on its rival's exact fit.)
- Group 2520: one verdict in six frames at all three ε; so its 0.3 µm
  sibling.
- B1 builds as authored, in both states. B2 lands.
- D1 (the upper half back) is red: `a_leg_that_ends_by_the_other_crossing_reads_the_distance_between_the_centres` and `by_the_other_crossing_a_design_reads_one_verdict_in_every_frame` (the second at all three ε).

**MAJOR 2, the ladder rule (a): built as ruled (executed).**
- Body 536 refuses `Escalated(fillet_leg_fit)`, margin −8.087ε, its rival's.
- Body 1097 builds the sliver (three vertices).
- An undecided candidate always answering: red on `behind_a_built_fillet_an_undecided_candidate_decides_nothing` at three ε. An undecided candidate never answering beside a survivor: red on `a_fillet_under_a_quarter_turn_reads_its_run_by_the_sine_of_its_sweep` (and `an_undecided_candidate_the_selection_ranks_first_refuses` at 1e-6).
- **Class 3, counted: the lane's counts are right.** Structured 16 at 1e-6, 0, 0; random 2, 4, 4. With the exact replica of the pass (`battery/allc2.py`, `cls3.py`): in all 19 arc × arc bodies I could attribute, the candidate in band is the one with the least setback sum, the one the ladder ranks first. Six are line-family (not replicated) and one random body at 1e-12 shows no in-band candidate in exact arithmetic (scene rounding; not chased).
- **"Not natural geometry": I agree**, with one correction to the wording. Class 3 is class 1 seen through the ladder: the fillet a call asks for is the one ranked first, and it is that fillet's run that sits inside its window. So it is as unnatural as class 1 and no more. It is not confined to "r = 1e-3 bodies at 1e-6": random body 8975 at 1e-9 has r = 1.

**MINOR 3, the half-turn recourse: fixed (executed).** Battery S at
1e-12, frame A: 400 refusals, all name `AtMost`; followed at the named
radius, 400 of 400 build, and at 0.9 of it 400 of 400. The lens
battery: 54 refusals, 45 `AtMost` and 9 `LargestThatFits`, all 54 build
at the named radius. The sentence now reads "a radius of 0.9741474198 m
or less turns it clear of the half turn"; the lens names 27.348 m
against the asked 30 m.

**MINOR 4: fixed (executed).** A Zero fit on the incoming side keeping
the crossing's centre is red on `a_zero_fit_lands_on_the_incoming_anchor_too`.
`Leg::turned` on the unsigned sweep is red on the lib unit row only.
The lane's equivalence argument holds as far as I can read it: reach
keeps a centre only where the sine of its angle from the corner is not
negative, the signed and unsigned sweeps agree on (0, π), and they
differ at exactly π only (likely).

**Fix list 1, items 1, 2, 5:** done. The split by cause in the PR body
matches mine to the body (below). **NOTE 6:** the README now says the
landed arc is within ε where ρ stands clear of its band and within a
few ε beside it (3.3ε measured). **Style 1 to 9:** read as answered;
eight taken, the ninth in part with a reason I accept (the two
remaining `?` are exact-order reads).

**Downstream.** The nine are main's (my run on `7effffffc7`). I did not
re-run `a_cell_off_a_face…` on `69ded2eee4`; the lane's panic text is
its claim. The unmatched rows are stated as unmatched in the body.

**History.** `b98d73433a` is an ancestor of the head. The head is one
commit on its parent, the half-turn refusal; the parent is a revert.
Merge-only as far as the graph shows.

## The batteries, base against head

Built on main, refused on the head (yes | no where they differ):

| set | ε | class 1 | class 3 | half turn | later doors |
|---|---|---|---|---|---|
| random, 12,000 | 1e-6 | 1,149 | 2 | 0 | 3 |
| random | 1e-9 | 1,118 | 4 | 0 | 2 |
| random | 1e-12 | 652 \| 695 | 4 | 164 \| 0 | 12 |
| structured | 1e-6 | 674 | 16 | 0 | 0 |
| structured | 1e-9 | 599 | 0 | 0 | 0 |
| structured | 1e-12 | 461 | 0 | 0 | 1 |
| M (other crossing) | all | 0 | 0 | 0 | 0 |

These are the PR body's figures. Every one of the 164 is inside
2·asin(box/reach) by exact arithmetic.

- Six frames (6,090 / 6,576 / 6,654 designs): door verdicts differ on 271 (ρ's band), 0, and 8 (half-ε runs at the box edge).
- Battery S (1,560 designs × 6 frames per ε), "yes": 1, 0, 0 designs differ (the one is a sweep of π − 0.001 at 1e-6, as on the last head). "no": 1, 0, 104.
- Fit verdicts against the exact pointwise margin, battery S: 3,840 of 3,840 at 1e-12; 5,406 of 5,514 at 1e-9, the 108 being sweeps of π − 0.001 where head and main agree with each other.
- Landed arcs against the asked loop: 0.83ε worst on the structured battery; 2.8ε, 2.4ε, 3.3ε on the random one, beside ρ's band, as the README now says.
- The lens: `NearHalfTurn` in all 324 at 1e-12 under "yes".
- Profile suite on the head at three ε: 821 of 822, the one red the census that is red on main.
- Hosted run 50412114390 on `19c101051c`: `gate ok`, both test jobs, the slow set, the python suite, lint and the viewer green.

## NOTES

1. **The half-turn refusal is now dropped where another candidate survives** (`sugar.rs`, `arc_fillet_trims`: `half_turn.get_or_insert(..); continue`). An undecided candidate answers when the ladder ranks it first; a candidate near a half turn does not, even if it would rank first, so a lower-ranked fillet could build in its place. No body: across batteries S, R, A and the lens at 1e-12 the two states never build different fillets. By inspection. (unsure)
2. **The pick still ranks on `R·θ`**, and class 3 and body 1097 now turn on it. Filed by the lane; listed because two pinned rows depend on it. (sure)
3. **The PR body's class 3 wording** ("r = 1e-3 bodies at 1e-6") is narrower than the class: see body 8975. (sure)
4. **Sweeps within 0.001 rad of a half turn at 1e-9**, outside the class, read `AnchorOutsideTrimmedExtent` on head and main alike where my oracle expects a build. Unchanged by the passes and not chased. (unsure)

## Style

Questions exercised on this pass's additions: Q1, Q2, Q3 (by mutants), Q7.

- `sugar.rs` `HalfTurnRecourse::of`: nine arguments and three closed forms in one constructor, with `#[allow(clippy::too_many_arguments)]`. It replaced an eight-argument `fit`. (likely)
- `sugar.rs` `HalfTurnRecourse::touching_window`: "a quarter of the band's coincidence threshold" is a fixed fraction with its reason in a doc line; I did not check that a typed-back radius inside it reads as touching. (unsure)
- `fillet_select.rs` `first_in_ladder`: survivors and undecided candidates are concatenated and split again by index. An enum per entry would say it. (likely)

## Rubric

- Idiom and structure: 4. `FitPose` and the `Option` for the other crossing removed what was hard to read.
- Test quality: 4. Every mutant I planted is red, each on a row that names what it pins.
- Doc and comment honesty: 4. The domain rule says it is a decision and why it cannot split a verdict; the README says where the landing claim holds.

## Executed and read

Executed in three trees at three ε: batteries M, structured, random,
six-frame, S and the lens; the half-turn recourse followed on 454
refusals; class 3 attributed by exact replica; five mutants × three ε ×
the profile suite, and the unmutated head (`battery/mutants3.py`,
`mutants3.log`); the hosted run's jobs. Not run: grid A and the
line × arc grid outside the suite's own rows, the `Interval` lane,
any downstream crate on this head.
