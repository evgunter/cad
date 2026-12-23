# PR 9825: the delta read

Frozen head `5242103978`. Your review was on `9752c4817d`. Read the lane's commits since: `b906976722` (your M1) and `40e83e3c57` (the fix pass); the other two are merges of main, to be checked only where they touch the PR's files. The fix list is `briefs/main-reds-fix-list.md` on `oneround/briefs`; the PR body is current. Ev's comments on the PR, if any, count; read the thread.

Claims to falsify:

1. **No answer is lost by reading a level at a time.** The walk stops before a level the budget cannot hold whole. No run that certified `On` before now fails to, and no run found `Off` before is now `Uncertified`. The lane measured the second and argued neither: try to build one of each, near the budget's edge.
2. **The run reads alike from either end, its diagnosis included.** The doc says so of the reading. Check the quoted diagnosis too, where two pieces stand at one distance from the run's middle.
3. **The budget is one budget**, and the `unreachable!` on `Exhausted` cannot be reached at any scalar, a run of zero length and a NaN span included.
4. **A middle with no distance no longer ends the walk.** Say what that changes, and that nothing reads `On` past such a middle.
5. **C5's new sentence** (README) says only what the code does and what PR 9733 decided, and the body's continuity argument is right.
6. **The re-pins** (the s2 tail, `cut_cylinder`'s sum, the mesh notes) each say truly what moved them.
7. **The five filed or edited items** say what was measured, and the PR 9446 item's "not a wrong answer" holds.
8. The style items the list took are done, and the fix brought no new instance of what it fixes.

Out of scope: the slow sets (the lane is running them now), SPLICE's PR 9793, and the two findings the list left alone.

Report as before: verdict, findings with severity and DEMONSTRATED or BY-INSPECTION, and what you executed. Commit it beside your first report as `delta-1.md`, push, and send me the summary in at most 25 lines. Name no model.
