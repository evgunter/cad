(second look, PR 10479)

Read at `4e88461e06`; `c1f0196ef6` adds one census line and I read that too. **M1, M2, S2 and S4 are fixed; S1 and S3 are fixed but have no running test. The one MAJOR is the one I sent: `test_review_10479.py` still can't be imported at `c1f0196ef6`.** Two should-fix are new.

Tests: `ux/review-as-it-settles-1a-tests-2`, `e2f7d79957`, one commit on `4e88461e06`. It repairs the Python file (its 8 rows then pass) and adds two rows, both red at the head: F1 and F2.

## Findings

**F1, should-fix, `sure`: past the budget, a mate that the document refuses is blamed on the budget.** `viewer/src/session.rs`, `mate_reads`: where the door refuses the mate, it answers every node of the document, so the row is asked for and the run stops.
- A mate onto the placement's own copy: main says "Place would be built from itself…", as head does inside the budget. Past it, head says "this could not be tried… lower a count". Lowering the count doesn't help.
- The same for a mate on another body, or into another space: all four that I tried.
- Test: `a_mate_the_document_refuses_says_why_past_its_budget`.

**F2, should-fix, `sure`: Python's `product` and `product_named` refuse a product that settled.** They go through `whole()`, but read the slot's one body. With the product a plain copy and a later row out of budget, main hands out the body and head raises, naming the row. `subject_body` (`checks.rs:1359`) takes `whole()` for one body too (by reading). `run_checks` does read everything, so its refusal is right. The body discloses this for `product`, but it is not the principle you set.

**F3, nit, `sure`:** `test_a_canceled_run_answers_for_the_doors_it_settled` checks neither thing it names: it never calls `coincidences`, and asks no settled node.

## Your questions

1. **Does every edit that works on main work here?** I ran 53 ops on both builds, inside and past the budget, on copies before the row, after it and of it: draw on a face, own space, linear and circular rows, un-pin, declare into a bundle, seated datums, delete, set product, save.
   - Inside the budget the answers are the same.
   - Past it, head takes everything main takes **except a datum on the face of the row's own copy** (plane, axis, direction). Main made it unseated; head refuses it as untried. I think that is right, but "takes every edit that it takes on main" in the body is then not exact.
   - Head also takes five on the copy after the row that main refused, and seats planes that main left unseated.
   - Python: 14 per-node methods and picks, on ten nodes: settled nodes answer as main. Owed ones now raise `EvaluationError`, where main raised `ReadbackError`, `NodePickError`, `HitTestError` or `ExportError`, or gave an empty list. The body mentions only the lists; a caller that catches the old classes needs telling.
   - **Not compared:** `PlaceAndSetBundle`.
2. **Can a stopped run be read as whole, or a node be called failed when it was not reached?** I found no case.
   - `drafted`, `datum_seated`, `picked_heading`, `sketch_trace` and `stood` ask for what they then read. `tried` and `leaves_clear` need the whole run, and refuse otherwise.
   - `into_evaluation()` hands a part out as an `Evaluation`, guarded by a release `assert!` in `absent()`. So a door that reads one node too many now **panics**, in the app too. Neither the viewer nor the Python comparison hit it. It is the thing to watch in the next PR.
3. **What a person sees:** the sentence is true wherever the row is read. F1 is the exception. "Raise the member budget" is still something nobody can do in the app (as main). The driven app test passes here; I did not look at pictures myself.
4. **The scripts:** no crash. On the converted head both change nothing. On main's old callers (`458085c7a`) they rewrite 203 and 22 files, and a second run changes nothing.
   - **But `whole_run.py` silently leaves 43 of the 246 old files unconverted**, 40 of them because `expect_err` appears anywhere in the file. That is loud at compile, but the author is told nothing. Print "skipped, by hand: <file>".
   - What it does convert is identical to the first script's output. I did not compile that tree.
5. **My tests:** the viewer and editor-core rows hold what I wrote them for. The two `resolve` rows are unchanged but don't run. My `solve_document` row became a better one: it still fails if the call raises, and now also checks each placement.

## Not done

Suites and slow set (the lane's). The merge from main I read only where it had conflicts in `src`; those look right, and `resolve_underway` follows main's new `node_gone`. A part's name in a stopped run is by reading only.
