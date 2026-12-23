# What a moved direction holds: round 2, designer A

**The final state stands.** Three things moved. "It buys nothing" goes from my first report (question 2). A typed construction keeps its box at an enclosure scalar, now with a measured reason (question 3). The text is corrected (question 5).

Here `d` is the unit vector a line's direction means, `v` the numbers it stores, `o` its origin, `u = 2⁻⁵³`. An *enclosure scalar* computes with boxes that hold the true value.

## 1. A line's point at `t` is `o + t·d`

Nothing in B's report moved me here, and B's formula is still what `f64` computes. *(Sure of the meaning; the README reading is mine, likely.)*

- **At `f64`** a reader computes `o + t·v`, reading `v` as `d`, and divides by nothing. `Line::at` does not change. A computed image over its length was at most 2.4u off unit (2,000,000 draws), so the point is within about `2.4u·t`: rounding of the same kind as in the sum itself.
- **At an enclosure scalar** a reader computes `o + t·D`, where `D` is the box held for `d`. On crossing from `f64`, `D` encloses `v/|v|`, as it does today. The `f64` point need not lie in the result, just as a circle's computed point need not lie in the enclosure of its frame.
- **The README already answers it.** "A conic is the curve its stored numbers state" forbids replacing a stored centre or arc point by a rounded copy. The two vectors in the conic's position are its frame's axes, and "A stored frame" reads those as the nearest rotation. So the sentence means the stored numbers *read as what they mean*. A line's one direction is the same case.
- **Why `o + t·v` fails as the meaning.** `t` would be arc length only to rounding, and the enclosure lane would certify a different line from the one stated, unless lines got a second crossing of their own.

One reader is out of step: `Line::param` divides by `|v|²`, which inverts `o + t·v`. It agrees to rounding and can stay; its comment says the bits are kept for a reader.

## 2. The repeated turn

**It changes "it buys nothing"; it does not change the recommendation.** The factor does buy something: on a repeated turn it follows the motion's own stretch, which also moves the vertices. It does so only for lines, and only once an image passes a threshold.

| Worst miss after 100 repeats, 1 km line or 500 m circle | units of 1.1e-13 m | metres |
|---|---|---|
| line, today / proposed / proposed with the motion stepped | 22 / 509 / 69 | 2.4e-12 / 5.7e-11 / 7.7e-12 |
| circle, today / with the motion stepped | 185 / 27 | 2.1e-11 / 3.0e-12 |

- **What reads it.** The move asks only the session box again and carries the edge certificates, so it decides nothing from this distance. `carrier_endpoint_start` and `carrier_endpoint_end` do, whenever an edge is certified afresh: by a validator, or by a later operation that changes the edge.
- **Could it move a decision?** At the default ε (1e-9 m), no: the worst row is 6% of ε. At the least ε (1.37e-12 m, definite past 1.37e-11 m), yes. Without the step, the proposed line could land past the definite end; with it, the line falls in the band between, where the decision also refuses. Today circles already land past the definite end, and lines in the band. *(Read from the code and the table; no body was run.)*
- **So "land it with or after the motion step" is a requirement, not a preference.** The step must cover the rotation mints (`rotation`, `rotation_by`, `rotation_about_axis`), which are what these rows measure. B's fresh turns do not show this because their stretches do not add up in one direction.

## 3. The doors

- **A reflection's image is spelled by the reflection**: `Reflection` applied to a direction, stored over its length at a point scalar, as `RigidMotion::turn` does for a motion. `half_turned` is deleted. B's formula is right, but it needs a reflection to store its normal, and the points would still move by the matrix. One matrix for both keeps a line's end with its vertex. `Reflection` must then sit beside `RigidMotion`, and `reflected_by` must take it instead of a bare `Affine3`.
- **An enclosure caller with no typed construction normalizes.** I measured the cost, so Ev need not be asked first (`probe/src/bin/width.rs`, output in `width-output.txt`, 50,000 draws a row): the box grows 2.1 to 2.3 times at the median (3 times for an axis of point numbers), and at most 4.3 times.
- **That is too much to pay by default**, so a caller that can name its construction should. A cone's axis is already a `UnitVec3` and passes as one; a ruling is a frame's axes weighted by a sine and cosine; a frame's third axis is the cross of a square pair. The computed vectors in `pose` and `ssi::certify` are the ones I found that normalize. *(Likely: I read the callers and compiled none of this. What a doubled box does to a verdict is not measured.)*

## 4. DESIGN's at-rest row

**A's edit is right.** The row says "a move carries the rows under a motion, but for a stretched line's net rows, and re-derives at its door the rows it does not carry: those, and every row under a reflection". With no stretch the exception describes nothing. PR 9225 wrote it as the rewording an approved change caused, so removing it also lands with the code and is not a second question.

## 5. The text

> **A stored direction.** A direction means the unit vector along the numbers it stores, as a stored frame means the rotation nearest its axes, and nothing measures how far those numbers stand from unit length. An operation whose rounding can move them off unit length stores its result made unit again (today, over its length); one that rounds nothing stores what it computed, and at an enclosure scalar the box computed for a unit vector is kept. A direction is made by normalizing a vector, or by a construction whose arguments make it unit: no door takes three numbers on a caller's word. A line's point at `t` is its origin plus `t` times that unit vector, so `t` is arc length and moving a line changes no parameter.

What changed: "moves a direction" left out weighted axes and swings; "nearest" claimed more than a rounded division gives; the enclosure clause now covers constructions as well as images; the last sentence states question 1, and claims nothing about other curves.

## 6. The strongest case against

> "Today a kilometre line stays within 22 units of its vertex after a hundred repeats, and you want to delete what does that. You call it the motion's error, but the line is where I would see it, and your own fix leaves it three times worse than now. Why not keep the factor until something replaces it?"

**Answer.** We do keep it until then: this lands with or after the motion step. After that the worst line is at 69 units, and the worst circle goes from 185 to 27, so the worst curve on a body improves from 185 to 69. The factor cannot help a circle, and it costs every line's parameter, chart row and span a second value to carry. What remains is the motion's rounding repeated a hundred times. A caller avoids it by composing the turns and moving the body once.

**Not run:** any kernel test, any whole body, any compile of the proposal.
