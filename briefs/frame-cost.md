**Branch:** `ux/frame-cost`. **Row:** `work/ux/a-frame-of-a-few-hundred-nodes-takes-a-tenth-of-a-second.md` (P2), on `origin/ux/requirement-broken` (PR 10094), which lands within the hour: branch from it, and merge main once I say that it has.

A document of 400 nodes takes about 70 ms to draw when nothing is changing, on main as well. Four times the nodes cost over twenty times the frame, so something is asked again for each pair, or for each node by a walk of the whole document. The tool is meant for documents of that size, so a person feels this in every hover, drag and orbit.

- **Measure before you change anything.** Take a profile of a still frame at 100, 200 and 400 nodes in a release build (`app::drive::Driver::step`, as the row did), and say what the time goes to, by function, in the PR. Then say which of it grows faster than the number of nodes. Try more than one shape of document: a chain of features, many bodies, many placements of one part, many variables. The row's own shape is only one.
- **Fix the cause and not the caller.** A table built once for each landed evaluation or each document revision, by the thing that owns the question, is right. A cache beside one pane's loop that somebody must remember to clear is not. If the kernel's own query is the slow one (a walk of all nodes to answer for one), the fix is there. `crates/editor-core` is other programs' ground too: `python3 scripts/work.py territory` says whose, and the PR says what you changed.
- **What was said must still be what is said.** A table that lags the document is worse than a slow frame. Say for each thing you keep what makes it stale, and write the test that goes red if it is not renewed.
- **The callouts' search for free places** (`place_each`) is the row's second part. It is bounded, so do it only if it is cheap after the first.
- Leave something that goes red if this comes back: a count of the calls or steps that a frame makes at two sizes, and never a time. A time is not a gate here (`memories/perf-measurement-lane.md`).
- Orbit, hover and a value's drag are frames too. Say what each costs before and after.

If the cause is one design choice with several good answers, stop and send me the problem.
