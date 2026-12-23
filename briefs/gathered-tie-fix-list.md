# PR 10017: the fix list, from its review

The review is `review/PR-10017/report.md` at `0ed38b2d48` (`oneround/review-gathered-tie-ebb5f8bf`), on the frozen head `fd55b6dd67`. Read it in full. APPROVE-WITH-FIXES: one MAJOR, three MINOR. For planar corners the charge stands: 278,816 decided classes, none wrong. Numbers below are the report's.

**MAJOR 1, taken as a row, evidence and an honest body; the charge stays.** With a curved edge, or a curved partner face, a first-order side is the tangent's and not the edge's. Main reads the same false side when the two vertices coincide and past the window, so the old charge hid part of the fault and answered none of it, and keeping twice the distance for curved corners would only move where it begins. The fix is the bound-side reading's own (LEVER's `the-bound-side-reading-takes-the-departure-record`). What this PR owes:

- The report's row in `vtxfac::tests`, at today's outcome, its doc saying in plain words that the answer is false and which item turns it. Give it the two poses side by side: the vertices apart (this unit's window) and coincident (main's), both reading `In` where the truth is `Out`. The arc against a plane face too, if it is cheap.
- Dated evidence on that LEVER row: the three tables' content in a few lines, that this unit widens the window by `g`, that both `K·zero` ends are main's, and that ten pyramid-on-cylinder Booleans refuse `CurvedPierceUnsupported` first. One line pointing there from `a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray`.
- Every sentence that claims more than straight edges on flat faces says so: "Why it is sound", "No verdict flipped" and "What it newly refuses" in the body, `Reading::apart`'s "is the sign where both run", and any other you find. The body gets a short section on this window, and lists it among what moves.

**NOTE 1 and style 1, taken together: a cone's reading cannot be decided on before it is given a distance.** A type of its own, which only `over(gap)` turns into a `Reading`, in place of the flag and its `debug_assert!`. If `Picture`'s generic signatures make that a second copy of anything, tell me what the copy would be before you settle for less; the least is that a release build refuses where the distance was never given, and does not decide on a slack of zero. **Style 3** goes with it.

**MINOR 2, 5 of the style list, style 2, taken.** The docs say what holds at an enclosure: one vertex known to a box is charged up to the box's width there, on the safe side, and `Leaves::Corner` is one face's corner, so two faces of one vertex count as two points. If the offset can have one home (the plane-side charge asking the `Leaves` that the turns ask) and that removes more than it adds, do it and the doc gets shorter. Otherwise leave the code.

**MINOR 1, taken:** a row for each unguarded arm of the common line (B's edge as the line; the fallback's `line_of`), each red under its mutant. If no pose reaches an arm with a different answer, say why and what guards it.

**NOTE 4 and the fifth survivor, taken:** a row for `ahead`'s charge, and one through `cone_classes` with two partners at different distances, red when every sector is handed the first one's distance. `side_along` is read by a debug assertion alone: say so where it is written, no row.

**MINOR 3, NOTE 2, taken:** the K-REPORT addendum names the predicates that exist, and the two effects it leaves out (the common line's shorter reach; an exact extent once widened is sampled twice, coincident vertices included). If a zero distance can keep an extent exact for one line of code, do that and drop the sentence.

**NOTE 5: look, once.** Does `recl::charge_clears` refuse in the same window where first order used to tie? If yes, one sentence in the body's "newly refuses".

**Style 4, 6, 8, 9, taken; 4 as a sweep** for "the tie's slack", "the cone's reading" and twice the tie, in whatever words. **7:** one helper if both sites read better, else leave. **11:** the doc says only what the row asserts.

**No change:** NOTE 3, NOTE 6 (GREEN's open row), style 10.

**Verification.** The suites that ran whole with their slow sets did so on an earlier merge, and the call-by-call comparison before the last merges. This unit changes a reader that `topo`, `sweep` and `editor-core` share, so:

- On the head you push: `topo` and `geom-brep` fast sets at the default ε, your modules at 1e-6 and 1e-12, clippy over the workspace, rustdoc on the two crates, fmt, `run-gates.sh`, `work.py lint`.
- If the only executable lines that change are the type (or the release refusal) and the extent's one line, the earlier slow runs stand, and the body says at which head they ran. If anything a decision reads changes, `topo`'s and `sweep`'s slow sets run again, every red named.
- The `topo`, `geom-brep` and `sweep` slow reds "matched by message alone": give each its open row by id in the body, or run it on a build of main. PR 9825 may name several of them for you.
- Merge main only if the PR conflicts.

Keep it a draft. Report mutants that survive your new rows. Push once and send me the head and at most 25 lines. I read the delta myself.
