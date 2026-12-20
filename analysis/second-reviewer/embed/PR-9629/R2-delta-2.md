9629 DELTA

Delta `f05ff0a342..3dcb562595` against my report: M1 is closed, every MINOR is closed or argued down on a reason I accept, nothing is newly broken. No MAJOR. Two doc MINORs remain in the PR body. Probes re-applied on the fix pass: `embed/share-nothing-review2-03b41e` @ 0d8a3f32f0.

## 1. M1: closed

- **My 5,824-wall scan at 3dcb562595** (`review2_thin_margins_*`, unchanged): `f64` 0 of 5,824 complement walls windowed under a turn, and all 5,824 bounded walls now take their span (5,394 before). Interval 0 of 5,616, and all 5,616 bounded walls decide (2,565 before).
- **Other ε:** at 1e-12 all 20,080 walls build, 0 wrong of 10,040 complements at each scalar. At 1e-6, 0 wrong of 384.
- **The thin-wall row on f05ff0a342's `cover.rs`**, literally (that file under the new rows): `a_thin_wall_far_up_the_axis_lies_in_its_window` is red, with the message the lane quotes ("f64 r 50 u (3.0, 3.00000003) v (100.0, 100.0000001) tilt 0 complement false revert true: the window is the loop's span, not the turn"). The two broad rows pass there.
- **Mutant `f05`** (origin shoelace and no per-piece translation, on the new code) reproduces my first report's numbers exactly: 60 wrong, 5,394 and 2,565 windowed. So the fix is those two changes and nothing else.
- **No cost:** the scan takes 16 s under `f05` and under the head.

## 2. My MINORs and NOTEs

- **m1 (scope claim):** closed in the PR body, with one slip, below.
- **m2 (sense both ways):** closed. `alongtrust` and `againstnone` are both red on the fast thin-wall row; I re-ran both.
- **m3 (slack, box, piece count):** closed or accepted, item 3.
- **m4 (Interval brick row at the bar):** closed by the move to the slow set. I accept it.
- **m5 ("reads no arithmetic"):** gone from the body.
- **NOTE, slack rounding to 0:** closed. My 20,000 far short pieces: 0 past their slack, 0 with slack 0 (1 before). Mutant `notranslate` is red on the slack row.
- **NOTE, `Channel::Along`:** untouched and still unreached. Fine.
- **NOTE, the spindle row's band:** P4 with its reason. Fine.

## 3. The surviving mutants

Rows that go red at 3dcb562595, re-run here (fast rows marked):
- `origin`: thin-wall (fast). `notranslate`: slack (fast). `f05`: both.
- `trust`, `alongtrust`: thin-wall (fast), complement, crossing-walls.
- `straight`, `againstnone`, `cuthi`, `cutlo`: thin-wall (fast), holds. `nosense`: thin-wall (fast), holds, complement.
- `halfslack`, `quarterslack`: slack (fast).
- `pieces2`, `pieces4`: holds only (slow set).
- `noslack`, `alongonly`, `factor1`: none.

- **`endsbox` no longer survives.** NOTE, the lane's table is stale in its own favour. The box is now read in `piece_slack`, which the slack row calls, and the ends' box there is red on the slack row. The lane's reason ("acts inside `step_corners`") describes where the read used to be.
- **`noslack`, `alongonly`, factor 2: the reason holds.** I looked for a fixture and found none. With one curved rim against straight sides, the chord polygon's area keeps the true area's sign in both tilts, so the slack cannot change a side. A sign flip needs two near-coincident curved rims cut at different places, and no builder makes that sheet. The only other pin is a wall asserted to stay undecided, which would pin the bound's looseness, not its soundness. I accept the gap as adjacent.

## 4. Nothing newly broken

- **Topo fast set:** 5417/5419, the two `side_reader::boxed_brick_rows::tilted_cap_rows` reds as before. The count is 5420 plus the thin-wall row less the two rows moved to the slow set.
- **`clearance::|cover::`, slow rows included:** 153/153.
- **The unit's five topo rows** (three window rows, slack, crossing-walls) at ε 1e-6 and 1e-12: 5/5 each.
- **My grids** (walls inside their windows, complements whole, both senses) at default ε, 1e-6 and 1e-12, both scalars: 0 bad.
- **Sweep `band_turn_overrun_fillet_model`:** 8/8 at default ε; the two brick rows and the re-baselined row 3/3 at 1e-6 and 1e-12.
- **Sweep fast set:** 3056/3056.
- **Timings alone:** thin-wall 0.07-0.09 s, slack 0.014-0.020 s. Holds 0.36-0.41 s and complement 0.29-0.30 s, both in the slow set; their docs say about 0.26 s and 0.29 s.
- Not re-run: my 2,304-brick sweep probe (385 s), and nothing at cafff91d7e, the PR's current head, which is one nextest commit past this delta.

## 5. The quad row: faithful

It states the finding as I made it: two readings of one quantity, tier 3's and the window's. I checked its four facts against the tree:
- `cylinder_material_sign` refuses an ellipse rim (`props/curved.rs:636-639`);
- the lane sits behind `AtRestPolicy::quad_lane()` (`props.rs:8839`);
- `rotational_material_sign` refuses the torus (`props/quad/rotational.rs:2150-2154`);
- the bounds on `window_of`, `bounded_chart_window` and `chart_boundary` are as written.

P1 fits `work/README.md`'s "two implementations of one underlying logic". `work.py lint` passes.

## Findings

**MINOR (doc or claim only). The PR body's scope paragraph says the reading "decides cylinder and cone faces with curved rims".** The cone mints curved harmonic images but has no chart channel, and `window_of` gives it the whole turn without asking; the body's own "Not covered" section says so. Only cylinder faces are decided.

**MINOR (doc or claim only). The body still says, twice, that rounding "can only leave it undecided".** That is a theorem at Interval. At `f64` the door decides on rounded values, and what stands behind the sentence now is a measurement: 0 wrong of 5,824, and of 10,040 at ε 1e-12.

**NOTE. The thin-wall row trips first on its bounded half.** On f05ff0a342's `cover.rs` it goes red on a bounded wall kept whole, before it reaches the complement loop. The lane says the complement assert was red before the narrow-window assert was added; I did not re-run that order.

**NOTE. The fast set now holds four walls.** Seam-crossing spans, the near-turn span, the tilted frames and the piece count are pinned only by the two slow-set rows. Every mutant but `pieces2` and `pieces4` is still caught by a fast row.

**NOTE, style, `likely`.** `cover.rs` `step_corners`: the three-way `match (straight, rates, curved)` reads better than the guard it replaced, but `curved` is derived from `rates`, so two of its tuple slots say one thing.

Executed: everything above, in the gate `test` env. Read: the whole delta, the lane's report, the PR body. Wall clock 51 min, about 35 of it builds.

CLOSED
