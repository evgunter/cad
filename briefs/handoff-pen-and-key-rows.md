Both branches are pushed, no PR. I checked in your transcript that the user's "yes of course" answered the question naming them. I have stopped, and left `lever/plane-misses` alone since you are fixing the slow-set name there (my miss: I renamed the row and not its entry in `.config/nextest.toml`).

1. `lever/pen-from-written` @ 8ef2a9cce6d (stacked on 7ae3fd4879b; does not have your slow-set fix)
DONE
- The pen as written coordinate plus displacement, the heading as one sum, an arc's end along the turned heading, the rows, the rule in docs/PATHS-DESIGN.md.
- Both survey tables, the Interval boxes and your ruling, in the shallow-legs row. The survey program is in analysis/lever-drawn-corners/README.md.
- Suites (`ci` profile) at ec2d1e5f5d0: profile, editor-core and sweep pass at 1e-9 and 1e-6. Nothing valid at 1.37e-12 on that merge.
KNOWN RED: the gate `told-quantity-fields`, on `pose.rs`'s `Base`. It should go with the sum.
LEFT
- Take the sum out. `Heading::turned_by` becomes `turned(self.unit, delta)`, and `Base` and `back` go. I measured with only that method changed: it compiles, but no test ran on it. Not done, since the rest hangs on it:
  - rows that hold the sum: `many_turns_keep_the_direction_they_were_written_from` and perhaps `a_cusp_reverses_the_heading_that_later_turns_add_to`;
  - the heading's words in PATHS-DESIGN "The state" and pose.rs;
  - the fillet goldens in `fillet_stored_tangency.rs` and the pin in `fillet_run_fit.rs`, to be read again and not just re-pinned.
- Add a row for a nearly level outline folded back by turns. None of mine has one, which is why they missed this.
- Draw the whole survey grid again: pen only covers three falls and two runs.
- File the two-readings row for `Interval`. The ruling and table are written down, the row is not filed.
- The Sym rung comparison against main; suites at three ε; topo, geom-core, pncad, pncad-py, viewer; the slow rows; demos; Python; mutants again. Then the PR body (what moves, each golden with its reason) and two reviews.
- The PATHS-DESIGN rule is new text on a design page: check whether it needs Ev's sign-off.

2. `lever/key-rows-hold-the-ids` @ 077ae432950 (main merged in today)
DONE: the three key rows hold the step ids still, and each goes red when its input is dropped from the key (planted before this merge). After the merge: 7 rows pass, clippy on editor-core, fmt and lint clean.
LEFT: the source gates and the rest of editor-core's suite were not run on it. Open its PR to main. Close `work/lever/three-key-rows-pass-with-no-step-in-the-key.md` there once 11210 is on main, since that file comes with 11210.

3. PR 11261 (`lever/measure-arm`): unchanged at 4232ec8ed89, waiting on Ev's PR 11282.

My build folder is removed and nothing of mine is running.
