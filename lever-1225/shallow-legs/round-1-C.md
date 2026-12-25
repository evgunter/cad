# Designer report: a drawn leg that meets a line at a shallow angle

## Recommendation (likely)

**At `f64` a shallow corner is asked nothing about rounding. It is built where the stored numbers put it, and three things are fixed so that this is true.** The `Shallow` refusal of PR 11210's first head goes. What the stored numbers leave open is asked only of an enclosure, at `Interval`, by the step itself.

The reason is a measurement. The "misplaced" legs in the issue are not caused by the shallow angle. They are caused by the lowering of `line_to(at_y)` to `Step::Line(len)`, which throws away the written coordinate.

- I replayed the reviewer's `spike` rows outside the tree (`/tmp/claude-0/s/270476446790/scratchpad/shallow/C/chk.py`: f64 against a 400-bit reference on the same written numbers).
- With the end re-derived as `pen + len·heading`, as main does, the worst leg is 23.6ε off at slope 1e-6 and 47.3ε at 5e-7. These are the issue's own figures.
- With the end's `y` stored as the written number, the same rows are 1e-4 ε off at every slope.

Terms used below:
- **Stored numbers**: what a step reads — the pen and heading as the steps before left them, the coordinate as written, the carrier as stored.
- **Document-real corner**: the corner that exact arithmetic on the whole sketch's written numbers gives.
- **Headroom**: `(K−1)·ε`, 9e-9 m today.
- **R**: the run's rounding reach, 2.53e6 m at ε = 1e-9, K = 10.

## Premise check

1. **"Rounding in the pen comes out multiplied by one over the rate" is true only of a pen coordinate that is itself a rounded result.** A gap between two written numbers is one subtraction, exact to relative `u`. That is why main builds the canals exactly: 3e-5 ε for 1:5000 over 900 m in my replay. (sure)
2. **No length read at `f64` says how much rounding entered the gap.** It is zero for written numbers and `u × (the longest piece in the pen's history)` otherwise. So any arm for a reach rule is either unsound or refuses canals:
   - the present coordinates (the PR's arm) build the 47ε case;
   - the session box, the only sound arm, refuses every slope under about 1.4e-3 at ε = 1e-9.
   The issue asks which rule should pick the arm. The arm is the wrong thing to want. (sure)
3. **The reach rule is itself a rounding bound decided at `f64`.** `lever/sine > R` is algebraically `32u·lever/sine > (K−1)ε`. PR 8299 ("nothing at `f64` holds, combines or decides a rounding bound") came after the sentence that introduced it (fork 270, commit f8cc36edf54, 2026-11-14). On PR 8299 the orchestrator told Ev that this sentence was unaudited and "the nearest thing in the text to a pad". (sure of the algebra and the dates)
4. **`at_x` and `at_y` read no face, yet `editor-core`'s `trace` lowers them.** The profile owns the pen but has no target for them (`profile::Target` is `Point`, `Start`, `StartArriving`). The responsibility is one level too high, and the lowering is where the written number is lost. (sure)

## 1. What a document promises, and what the step does

**The rule.** A corner stands where the numbers its step reads put it, to `f64`'s own spacing. A place that a step writes is stored as written.

**The principle.** `[simple.conditioned]`: `f64` values are treated as real numbers. `[verdicts]`: "a formula whose error a vanishing quantity amplifies is re-posed, never covered by K". Ev's own answers on PR 8299 accepted the same reading for a plane stated from 175 m: its offset over the sine is what the stored numbers state, not an error.

Three fixes make the rule true:

- **A piece run to a written coordinate ends on it.** `AtX`/`AtY` become profile targets, resolved in the replay where the pen is. The end vertex is `(pen.x + gap·hx/hy, c)` with `c` the written number. A leg run onto a trace ends at the crossing's point, as `arc_to` already does (`Target::Point(point)`), not at a length along the heading.
- **The gap and the rate are read without cancelling.** `at_x`/`at_y` already do this. `ray_to` does not: with pen and face both stated exactly, the review's flat-trace row is 114ε off the stored-number corner at slope 1e-6. That can only be formula loss. I did not find the line.
- **The pose is decided as PR 11210 already decides it.** The heading's tilt over the leg it is used over is the gap itself, so "transverse" is "the pen is off the line" (`OffCoordinate`), plus ahead of the pen and inside the box. The rate is no verdict of its own. That part of the PR is right and stays.

**Refusals at `f64`:**
- on the coordinate, or in its band: `OnCoordinate` / undecided;
- behind the pen, or past the box: `Unreached`, said only where shown.

Nothing is said about shallowness.

## 2. What it is a case of, and who else is under it

It is a case of **a quotient that places points**. The README answers it today in two ways that disagree (section 4). Readers, by inspection unless marked:

| Crate | Site | State |
|---|---|---|
| editor-core | `trace::reach` | re-derives the end from a length; the PR adds the reach |
| editor-core | `trace::ray_to` | formula loss; end from a length |
| editor-core | `trace::arc_to` | ends at the crossing's point already; near tangency is a root of a small difference (unsure) |
| editor-core | `mate::value::past_rounding_reach` | reach rule through `least_turn` |
| profile | `path.rs` `resolve_taken` | fillet corner by `Line2::meet`, gated by sine × anchor separation (an `Unsourced lever`); asks nothing of the place |
| profile | `sugar.rs` fillet half turn | reach rule with arm = the session box |
| profile | `path/arc_fillet.rs` centres | quotients by a centre distance (unsure) |
| profile | `.turn(δ)` | leaves the heading with absolute, not relative, rounding in its small component |
| geom-core | `Line2::meet_transversal` | two cancelling 2×2 determinants; relative loss about `u/sine` for generic directions |
| geom-core | `RigidMotion::least_turn` | reach rule |
| topo | `offset_together::cramer` (three-plane corner), `chord_join` (two-plane line over `det`), `offset_derive::line_crossing`, `replace_face` moved corners, `chart_region` and `boxes` callers of `Line2::meet` | not audited |
| sweep | `blend/seam.rs` closed-form centre; extrude | extrude inherits the profile's vertices |

Under the recommendation each of these owes one thing: its small quantities read without cancelling, and its end stored as what defines it. None owes a rounding verdict.

## 3. `f64` and `Interval`

- **`f64`**: builds, as above.
- **`Interval`**: the same pose decisions on enclosures. The enclosure is the bound, so the step also asks whether its corner's enclosure fits what the body's certification will hold. It refuses there, in the author's words: "the steps before this leg fix its end only to within W; write the leg's start or its end as a point". Today the refusal comes from a later extrude, as a kernel defect.
- **How they may differ**: `Interval` may refuse a document that `f64` builds, never the reverse. That is `[simple.conditioned]`'s own split.
- The stored-as-written fix helps `Interval` as much as `f64`: a written coordinate is a point interval.
- Not checked: how a parameter box (`Sym<Interval>`) separates rounding width from parameter width at this step. I assume the subdivision driver handles it as it does any band. (unsure)

## 4. Ratified text

**Disagrees with itself** — `crates/geom-core/README.md`, "Re-posing, never charging" against "No site holds a rounding bound":
- "There the pose's band also reaches as far as the quotient's lever passes the rounding reach `R`…"
- "Where the lever moves the body's own points… no re-posing removes it and the reach applies."

By the second, a sketch corner is under the reach, since later pieces are built from it. By PR 8299 nothing at `f64` decides that. I recommend changing the earlier one. I was barred from the fork log, so I do not know whether the pole band has a reason beyond rounding. If it has, the text should state it.

Replacement text:

> **A divisor that can vanish** is a pose decided first, over the extent the quotient is used over, and the formula divides only where it is definite. **What is divided and what divides are read from the stored numbers without cancelling**: today as one difference of two stored numbers, or by the exact products (`geom_core::exact`) where every form cancels. The quotient then stands where the stored numbers put it, however shallow the pose. How sharply those numbers fix the place is not asked at `f64`; at `Interval` it is the enclosure's width.
>
> **A place that a step writes is stored as written.** A piece run to a written coordinate ends on that coordinate, and one run to a crossing ends at the crossing's point. Neither is re-derived from a length.

The least turn, the fillet half turn and the mate would be marked *Not yet* under it, each with a row.

**Kept:**
- "Stored lengths": `R` as the admission of stored extents.
- "Levers and extents": "a length that is itself the reading is the margin" is exactly why the gap, not `rate × gap`, is the pose.
- `[simple.conditioned]`, `[verdicts]`.

**Changed in wording:** `crates/profile/README.md`, "A step that reads a face is lowered…". It still holds for `on_trace`, but `at_x`/`at_y` leave `trace`, and the lowering lands on a point.

## The cases

Offsets are from the document-real corner, in my replay unless marked.

| Case | Main | PR first head | Recommended |
|---|---|---|---|
| 0.1 m rising 10 µm | refused, falsely | builds | builds, 3e-9 ε |
| Canal 1:5000 over 900 m, written pen | builds | refused | builds, 3e-5 ε |
| The same, pen from two 900 m lengths | builds | refused | builds, 1.2ε; `Interval` may refuse at the step (not measured) |
| 1 m at slope 1e-6, pen back from 900 m to a written height | 23.6ε, silent | 23.6ε, silent | builds, 1e-4 ε |
| Onto a traced flat face at y = 600, slope 1e-6 | 114ε (review) | 114ε | as the `at_y` leg once re-posed: 0 in my replay of that leg |
| Onto a drawn line (fillet corner), slope 1e-6, generic directions | about `t·1e-10` loss (estimate) | same | exact determinants; nothing asked |
| **Least comfortable**: pen's height from two written 900 m lengths, slope 1e-5 | 30ε, silent | builds or refuses by present coordinates | 30ε, silent at `f64`; refused at `Interval` |

On the least comfortable case: a document that also writes that corner elsewhere gets a definite 30 nm gap. I accept it because:
- it is what the stored numbers state, and it is the reading Ev accepted for the far-stated plane on PR 8299;
- the slope and scale are not ones drawn naturally;
- the remedy, writing a point, is what the `Interval` refusal offers.

## Alternatives, as final states

- **A. `f64` also asks the enclosure** (replay the loop at `Interval` beside the `f64` value; refuse past the headroom).
  - Makes true: the lanes agree exactly; the 30ε case is loud.
  - Costs: every `f64` sketch carries an `Interval` replay. Enclosure pessimism would likely refuse a canal drawn by lengths (1.2ε true). An `f64` run decides on a rounding bound, against PR 8299's letter.
  - Defensible if Ev wants `f64` loud. Reversible. It is the second choice.
- **B. The reach rule with an arm** (the PR's head, or the session box).
  - Present coordinates are unsound. The box refuses all canals. The chain's extent refuses 1:5000 at elevation 600 m, which is exact.
  - It is the rounding charge PR 8299 removed. Lost.
- **C. Replay sketches in double-double.**
  - Removes the class at `f64`.
  - Costs: a second arithmetic with transcendentals, and `Interval` would still refuse, so the lanes diverge further. Lost.
- **D. Mark pen coordinates written or computed.** A one-bit rounding bound; wrong for short computed pens. Lost.

## What the orchestrator needs

- **For Ev, one question**: does anything at `f64` ask a shallow corner's place (no; the enclosure, A; the reach, B)? The README change needs sign-off. No class newly refuses under the recommendation.
- **Not checked**:
  - no kernel build was run;
  - where `ray_to` loses its digits;
  - `Interval`'s pessimism on long chains;
  - that a profile line is stored as its two vertices (assumed, from the v1 form);
  - the topo and sweep rows.
- **Barred from reading**: the fork log and PR 11210's comments. GitHub GraphQL was unavailable; I read PR 8299 by REST.
- **Defects off the question**, to file under `work/lever` or `work/oneround`:
  1. `at_x`/`at_y` lowering drops the written coordinate (the cause of the 23.6ε and 47ε rows).
  2. `ray_to` formula loss, 114ε with exact inputs.
  3. `Line2::meet_transversal`'s determinants cancel.
  4. `resolve_chain` replays the whole prefix for every pen-run step.
- **Brief error**: the issue's "builds what is misplaced" bullet blames the pen's history. The history enters only through the dropped coordinate.
- **Memory**: nothing from memory was used; nothing new worth saving.
