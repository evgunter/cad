# Fix pass: PR 10129, every stored meeting keeps its tangent

The review's report is `briefs/report-pr-10129.md`, its rows are on `scalar/review-meeting-tangents` (`7debf4afc`). Verdict: approve with fixes, no MAJOR. 412 shallow crossings, 208 contacts and 336 grazing meetings agree with an independent solve. This is what I make of the findings.

## 1. A question first (from finding 8 and claim 5)

`tangent.rs` reads a crossing's tangent from the closest pair's equations *at the pair that is handed out*. That is the implicit derivative only where the pair solves them. The walk's witnesses (`walk.rs`, `found.offer((a, b), (q, Root::Unread), …)`) are points of one span with their foot on the other: a pair within the band, and not a root. Beside a crossing at a sine `s`, such a pair can stand `z/s` from the root, and the tangent read there is off by about `κ·z/s²` relative: 10% at a sine of 1e-4 and κ = 1, by my estimate.

Take a quadratic spline with a joint 5e-6 along from where it crosses a line at a sine of 1e-4, and the like at 1e-3. Which pair does `meet` hand out, the witness or the polished one? If it is ever the witness, the tangent has to be the crossing's: read it at the root, or have the witness give way to the polished pair where both are offered. If it is never the witness, say what sees to that, on the variant, with a row. Tell me before you build anything larger than that.

## 2. Rows that pin who is marked (findings 1 and 2)

- One row for each site that hands out `Root::Unread` (`pose.rs` about `:1868`, `:1897` and `:2990`, `walk.rs` about `:1192` and the walk's own candidates), through the reading that marks it and not with the root handed in. Each goes red when its site says `Crossing`. The reviewer could not reach the slanted touch's arm in 120 poses, and neither could `meet`: say what you tried, and if no body reaches it, read the mark off the pose alone.
- A row for the meeting point's own tangent.
- `tangent/rows.rs`, about `:283`: `near || !real` passes whenever a slope is not finite. Say in each case which it is to be.
- Take the reviewer's two asserting rows onto your branch. The four that print stay off it.

## 3. One tangent for one meeting (finding 4)

In `face_reading::on_the_trim`, a place that comes from the boundary pass's meetings has its tangent now. It keeps it, and does not go through `stored_at` again. The door is for the other source, `Span::beside`, whose place is a search's own iterate. Say what the door does at a touch from that source, with a row if a body reaches it. If the pass's meeting cannot simply keep its tangent, tell me why.

PR 10148 changes the lines about it in the same function, and is in review. Expect a small conflict on whichever lands second.

## 4. The doc and one term (findings 3, 6 and 7)

- What holds a polished crossing's divisor off zero is the basin, where the move is not proved. Give the reviewer's derivation in a line, after you have checked it.
- `beside_a_point` gains `(q − p)·a″` in its divisor, for the reason that the crossing did: without it the enclosure at `Dual<Interval>` misses the exact slope. Say what holds that divisor off zero.
- "The tangent is then the whole line": say what comes out where only the sine straddles, after running it.
- The module's text is 58 lines over about 100 of code. Shorten it as you go.

## 5. Small things

- `Root::Own | Root::Crossing` at `:103`: `Own` has returned already. Shape the match so that the arm does not exist.
- `Meeting`'s doc says that every meeting carries the model's tangent. Say what `Own` and an end on an end carry.
- In the body: the dual's log no longer holds `curve_face_lift_slope` where a spline face is pierced. The pre-pass vertex that keeps the edge's equation, and the contact that the walk finds, each get a row of the tracker, or are settled here if that is as short.
- `every_withdrawn_tolerance_stays_withdrawn` is main's red, filed. Nothing to do.

## Runs

Your prepared fix for the constants at the other two ε, and the five rows for the slow set, go in the same push. Merge main first: 10142 has mended its doc links. Then the list for the merge at the three ε, and the four checks outside a touched crate. Send me the head, and what ran on it. If section 1 finds nothing and the rest is as above, I read the fix myself and merge.
