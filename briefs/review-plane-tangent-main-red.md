# Review: plane-tangent main-red (PR 8469)

PR https://github.com/evgunter/cad/pull/8469. Review the frozen head `97e934b83`; tier: dual.
Discipline: `briefs/review-common.md` on this branch binds.
Row: `work/embedchart/a-plane-tangent-to-a-hole-refuses-departure-at-its-plate-and-cutter-vertex-on-main.md`, now on main. PR 8424 merged.
Measure branch: `embedchart/plane-tangent-main-red-measure` (`TMP_PT`).

## What it claims

- **Culprit:** PR 8129 (`embedchart/both-shared`). `unsigned_against` typed a vertex stuck for any `OnShared::Both` corner without a Conic reading, which includes two collinear straight lines.
  - The pair 1v1 (plate top, z=1, a line running tangent into a hole's arc, Structural) × 2v3 (cutter wall x=1, two collinear shared lines, Local) then refused at depth 0: `both_stuck_no_lens`.
- **Fix:** a `Both` corner counts only if `is_curved` holds for `read` or `other`. This is the same boundary `curved_walls` uses.
- **Soundness claim:** `unsigned_against` only refuses early, so narrowing it cannot make anything Embedded that the arms would not certify on their own.
  - After the fix the pair splits, and at depth 7–8 y presents `Of` with the zero `Side(YLo)` along the shared line, signed by x's carrier `z − 1` (the creased arm).
  - The receipt is: refused 0, splits 190, certified 82.
- **The earlier certificate (before 8129) is sound,** because y lies in z ≥ 1 and meets z = 1 only along the shared line.

## Probe hard

1. **Is "only refuses early" literally true?** Read every reader of `unsigned_against` and of the both-stuck test in `departure`.
   - Does any path treat "not stuck" as a premise for certifying, rather than as "try further"?
   - Could a face now be read as presented or Local where before it was stuck, and then let a separator arm certify it?
2. **The departure/creased arm's certificate at depth 7–8.** Check it independently of the PR's argument.
   - Is y's side zero along 26v3 (or 25v3) exactly the shared line, or the shared line within a band?
   - The cell meets the other line only at 11v1. Is the crease's turn really held there?
   - Try mirrored and turned poses, and a plane tilted by 1 ulp off z=1.
3. **What the guard still covers.** A Both corner with one curved and one straight wall. A corner of two lines that are *not* collinear (a reflex or convex angle): is it right that those also go untyped? 8129's argument may have covered the non-straight two-line case too. Check 8129's PR body and row.
4. **Cost.** The PR concedes that two collinear shared lines against an unpresented partner now walk to depth. Is there a tour or sweep body where that walk is expensive or diverges? Check the whole `sweep::all` and the tour walk numbers once the implementer posts them.
5. **Mutants.** Re-run both listed mutants. Find one the rows miss.
6. **The sweep (§5) and its blind spot:** the second pass over 27 `Unpresented::Structural(Stuck::…)` sites. Spot-check at least five.
7. **Docs, style, territory.** The `unsigned_against` doc, the 8129 row's text, and `injective.rs` co-claimants.

Probe on `embedchart/plane-tangent-main-red-review-<A|B>`. Do not push to the PR branch, merge, or comment on GitHub. Report via send_message to "@parent" with findings ranked BLOCKER / MAJOR / MINOR / NOTE.
