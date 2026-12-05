# EMBEDCHART — review: extent-meet-disjoint (main red, P0)

Read `briefs/review-common.md` (same branch) first; it binds. **This
review is narrow and fast**: main is red until it lands. Aim to finish
in under an hour.

- **PR**: evgunter/cad 8306, branch `embedchart/extent-meet-disjoint`.
- **Frozen head**: `0cce836500526950e602a393d6a9b63f5aa32b26`.
- **Implementer brief**: `briefs/fix-extent-meet-disjoint.md`.
- **Row**: `work/embedchart/main-red-the-extents-loud-meet-panics-on-the-coaxial-seam-at-interval.md`.
- **Probe branch**: `embedchart/extent-meet-disjoint-review-A`.
- **Review tier: single.**

The claim: on the coaxial seam's `B − A` at `Interval`, row 2 of the
torus face's lift holds V at an enclosure of −π/6, and row 3 is read at
its edge's stored `f64` parameter as a point interval 1.8e-14 past π/6.
The two ends are disjoint, and PR 8266's `Meet::Loud` panicked. The
lift is said not to be unsound: `Lift::joint_point` reads a corner as
the meet of the held values, not from the images' ends.

The fix renames `Meet::Loud` to `Meet::Enclosed`. Overlapping ends are
met as before. A disjoint pair is not met: the mover keeps its own end,
and the extent there is the unmet hull. The argument is that the met
hull is a subset of the unmet one, which is main's reading from before
PR 8266. Rows: a new trace-number row, plus a re-pin of
`…_keeps_its_own_end`. Mutants M1 (restore `meet_readings`) and M2
(meet a disjoint pair to the holder's line) are both red.

## Claims to falsify

1. **A wider extent is the refusing direction.** Trace `Boundary::extent`
   into `face_extent`, `sheets`, `present_chart_in` and
   `unplaced_line`, and the posed path, and confirm that an extent wider
   than PR 8266's can only make a cell meet more of the face (presented,
   not `Missed`) or refuse. Look for any reader where a wider extent
   certifies more: `face_extent`'s line check, the turn and wrap test (a
   wider extent reading as `Wraps`), or `vacuous`.
2. **The trace.** Is "an `f64` stored end as a point interval" the whole
   cause, and is the lift really not unsound here? Check where row 3's
   end is evaluated (its parameter, `pcurve.eval`), and whether the
   edge certificate's end pin guarantees that the true vertex lies within
   some ε of both readings. If a disjoint pair can hide a real gap of
   more than ε, say so.
3. **Is unmet always sound at a disjoint joint?** Find a joint where the
   two ends are disjoint and the mover's own end is the wrong side of the
   true corner, so the unmet hull is short of the face. If none exists,
   argue why (each row's hull holds its own image).
4. **Rows and mutants.** Run M1 and M2 yourself. Is there a row that goes
   red if a disjoint pair silently takes the **holder's** end (the
   narrowing direction)?
5. **The CI note.** Hosted CI's per-PR gate selects only the slow tests
   the diff names or whose files it edits. Confirm that, and say whether
   this PR's gate ran the two coaxial-seam rows. If not, run them
   yourself.

Siblings: `embedchart/grid-on-line` edits `clearance.rs`'s split and
window and the same test module. Test-merge with it if its branch
exists, and note any conflicts.
