# PR 9018 (pole-meter): fix list 2, from the delta read

The delta read (`oneround/review-pole-meter-delta-31580612` @ f6c0425f8e2, `review/PR-9018/delta-1.md`) is MERGEABLE-AFTER: MAJOR 1 is closed, the lifted row is green at three ε, the reader the lead check guarded is still guarded, and no MAJOR or MINOR is new. Read the report whole, then do the following in ONE push to `oneround/pole-meter` (interim commits to `-wip`).

1. **Merge `origin/main`** (it brings the clevis fix 42fc0310e3f) and re-derive any gate counts it touches.
2. **Item 14, into the unit row:** put NOTE 1's figures and the door (`sphere_pole_left` deciding on `plane_side`'s height) in the unit row on your branch, not only in the PR body. The row rides your branch, so it is yours to edit.
3. **The `unreachable!` (NOTE D1).** It replaced a typed refusal, and its invariant (Whole means ρ·gap ≤ zero, so the foot reads Zero and lies in span) spans two decisions that no row poses. Add a row that drives the two decisions to the corner the reviewer probed (gap half-width just under ε/2, insets of a few ε, at 1e-9 and 1e-12) and asserts that the `(whole arc, Clear)` exit is never taken. Say in a comment at the site why it cannot be reached, naming the row. If you find you cannot pose it as a row, restore the typed refusal instead.
4. **The 4π/3 bound** has no row or script that re-takes it. Add a row that samples the sweep, as the reviewer did (it found a maximum of 1.3330π), and asserts it stays at least 2π/3 from the cut.
5. **NOTE D2:** one comment at the `off_axis` decision saying why the `f64` sign of a norm is enough there (a noise foot is harmless).
6. **Text:** the README sentence that still speaks of "a great circle's plane" says what the code now does. The mutant table's `Quarter(1)` becomes `Quarter(0)`. The PR body says whether Style 8 and 9 were taken or left, and why.

Then report the head and the hosted run (each red attributed: the PR's, or main's with its row), and annotate inherited reds in the PR body. I read items 3 and 4 myself and merge on `gate ok`, or on reds that are all main's and annotated. After it lands, retarget PR 9032 to `main` and merge `origin/main` into `oneround/sphere-cusp` once, then idle: 9032's review waits until 2026-12-18.
