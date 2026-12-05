# EMBEDCHART: design, the face-box strip past a vertex

Read `docs/prompts/designer.md` first; it binds.

You are designer **B**. Designer A (embedchart/design-square-run-A) already holds a view, summarized below. Weigh the question independently, probe it, and say whether you agree. If you disagree, propose your own answer.

## The question

Row: `work/embedchart/a-cell-past-a-vertex-only-by-the-faces-own-box-reads-the-curve-continued.md`. It is on branch `embedchart/curve-ulp-past-v` (PR 8348); read it there.

- PR 8348 records a stop at V for a curve read alone through a corner (`graph_read`'s `GraphRun::Alone` arm → `Graph::stops` → `Along::stops=[V]`).
- The stop is recorded only where the column end on t's side is EXACTLY V's chart reading.
- Where the cell's column end lies a rounding past V's reading, the curve is read continued past V, and `graph_run` refuses (exit `graph_run:past-v`).
- The open case is where that end is not a cell reaching into the face, but the face's own outward-rounded chart box.
- The question: may that end be read as another reading of V (bridged, as `Along::ending` bridges a side's stop)?
  - The implementer's caution: soundness needs that no face point lies in the strip between V's reading and the box bound. The box alone does not certify this, because it is rounded outward from the same readings.

## Why it matters

The square-run row (`a-run-turning-square-at-its-vertex-is-signed-by-no-separator`, ## Design section) wants `graph_of` to take `t` square to both faces' leaving directions. Designer A measured on PR 8348's head:

| setup | fat corner bar (265) | tie bar |
|---|---|---|
| main t | 185/80 | 7/3 |
| square-to-both | 185/80 | 7/3 |
| square-to-both + present_wall exact stop (TMP_WB) | 185/80 | 7/3 |
| square-to-both + WB + face-box bridged at <1e-14 relative (TMP_UB) | **191/74** | **10/0** |
| WB + UB without square-to-both | 185/80 | 7/3 |

- Probes are on `embedchart/design-square-run-A` from merge 7ad28b120: TMP_WB, TMP_UB, TMP_GR.
- The fat bar has 40,534 corner reads: about 28k exact, about 10.2k past V's reading by under 1e-14, and about 2.3k past it by 1e-5 or more. The last group genuinely holds the curve past V, and it must never be trimmed.
- A's TMP_UB uses a tolerance as a probe value only. A's proposed sound form: "a column end set by the face's own outward-rounded box, not by the cell, is V's reading".
- Earlier any-width trims (TMP_U, TMP_UX) were unsound. The orchestrator ruled them out on 2026-12-05.

## What to answer

1. **Is A's sound form actually sound?**
   - Is the box's bound on that axis exactly the hull of the face's boundary readings, with V's reading the extreme one?
   - If so, can a face point lie strictly between V's reading and the box bound?
   - Argue it from how the face's chart box is built. Find where it is built and cite the code.
   - Consider f64 and Interval, a turned or periodic copy, and a face whose extreme on that axis is reached along an edge rather than at V.
2. **Is the condition decidable without a tolerance?**
   - Can the code know that a column end came from the face's box rather than from a cell split? Is it a provenance fact (which bound set R's side), or an equality test against the box?
   - Propose the exact predicate.
3. **Is there a simpler or more general answer?**
   - For example, clip R to V's reading when the box is the only thing past it.
   - Or snap the face box to its extreme vertex's reading.
   - Or something else.
4. **Probe it.**
   - Implement your predicate without a tolerance, on top of PR 8348 plus square-to-both (A's branch has square-to-both).
   - Report fat bar and tie bar numbers, ask by ask against TMP_UB. Does it reach the same 6 asks and 3 tie asks?
5. **Recommend a unit split.**
   - The face-box bridge and square-to-both `t`: one unit or two? In which order?
   - Say what each needs pinned.

Use your own probe branch, `embedchart/design-face-box-B`. Reply via send_message to "@parent". Keep it brief: verdict per point, with evidence and file:line.
