# Delta review: PR 8128 fix pass (`bc112ee3c6` → `1b112a1c4b`, main's merge left out)

**Verdict: APPROVE.** Both MAJORs are fixed, and every claim holds or is argued sound. What remains is one NOTE on the sweep's site count and style.

Line numbers are at `1b112a1c4b`. This branch merges it and adds `presentation_rows::probe_delta_*`, which assert nothing and print `PROBE` lines.

**What I ran** (debug):
- `cargo test -p topo --lib injective::`, and the probes at default eps, 1e-6 and 1e-12 (`CAD_TOLERANCE_EPS`);
- mutants M7–M10, each written at the call site;
- `gh api` on run 47170274753 and its kernel log;
- the measure branch at `ae8416ea85`: its diff, `cmp`, md5 and the counts of its `.tmpstrict` logs.

## Claims

**1. MAJOR-1 fixed: HOLDS.**
- `wall_past` (`:4491`) chooses the bound itself: `lo > line.hi()` above, `hi < line.lo()` below.
- All three sites call it: the line corner at `:8439`, the plane corner (`Side::YLo`, `at(0.0)`), and `beside_line` at `:4423`.
- `beside_line` now reads S's own `placed` line (`:4403`), not R's side.
- My bracket walls at u = 1−5e-13, 1 and 1+5e-13 are now refused in all three cells: the enclosure row asserts it. M8 (`beside_line` on the far bound) reds that row: "across: u = 9.999999999995e-1, in the enclosure" reads `Of`.

**2. MAJOR-2 fixed: HOLDS.**
- `beside_line` asks over `whole = hull(R, cell)` (`:4415`). The touching and crossing arcs in the cell `(0.95,0.99)×(0.7,0.8)` now read `Local` (row asserts).
- M9 (over the cell alone) reds the row at "a cell at it: u = 1.0000000000005e0", which is a wall past the cell inside R.

**3. `wall_within` holds with R poking out: HOLDS (`likely`, by argument plus the row).**
- `W` must be local to the cell. `R` only grows on S's held axis, and its along range is the cell's. So every gap point is on S's face side, short of S's line.
- A wall that runs through the gap without touching S's line is the row's arc reaching u = 0.995. It reads `Of((0.95,1.0),…)`, which is right: `R` is a superset of the face's part of the cell, and its zero is S's line, which is asked over the hull.
- I found no wall that is local to the cell, lies in the gap, and makes a claim of `R` false.

**4. Class sweep complete: HOLDS in substance. The count is wrong (NOTE-1).**
- There are more than four cell sites: `present_wall`'s `let mut cell = (piece.u, piece.v)` (`:6787`) and `graph_read`'s `own` (`:9559`) are spelled differently. Both widen to the vertex before any check, so neither asks over the bare cell.
- Other raw uses of `piece.u`/`piece.v` (`:3478` cone nappe, `:4822` `present_plane`, `:4142`, `:8514`, `:9073`) are not wall checks.
- No reader that asks over the bare cell after `R` is widened was found.

**5. The P3 row fixed by asking S whatever the zero: HOLDS (`likely`).**
- Where S is unshared, `W` meeting S's line in the hull is a self-touch off a vertex, so refusing it is right.
- On adjacent edges at S's ends, `probe_delta_beside_line_wall_from_s_end_vertex`: S runs from V = (1, 0.75), which is in `R` but outside the cell short of S, and `W` leaves V into the face.
  - **Unshared:** S alone is not presented (`Err(Local)`, traced): S does not cover the cell's span, so `beside_line` never reaches its wall test.
  - **Shared:** another arm reads it, `Of`, and `beside_line` is not entered.
  - The same holds with `W` well apart from S.
- So an edge at S's end inside the hull's along range never reaches `wall_past`. An end outside that range lies outside the hull, so its edge is asked only where it enters the hull, strictly. I found no valid refusal.

**6. Bracketed rows: HOLDS.**
- `probe_delta_corner_bracket_width`: at eps 1e-12, the corner with **no wall at all** is `Local` for d ≥ 1e-12 in every cell, and `Of` for d ≤ 1e-13. At default eps and 1e-6 every d up to 1e-10 is `Of`.
- So ±1e-12 meets a limit of the corner reading itself (the line enclosure against the band), not of the wall test. ±1e-14 dodges nothing.
- M7–M10 each red one row:
  - M7 reds "across: a wall in the enclosure";
  - M8 and M9 as in claims 1 and 2;
  - M10 (S asked only where R's zero names it) reds "at it: u = 1, the ruling not shared".
  - Every one matches the table.

**7. Probes are rows with rectangles pinned: HOLDS.**
- The corner, beside-enclosure and plane-rounding rows hold every probe case, with `Of` rectangles asserted.
- The plane δ ladder is trimmed to 0, ±5e-324 and 1e-320. That is enough to pin the rounding claim.

**8. Nothing moved: HOLDS (method and records).**
- `fix/walk-before.txt` and `fix/walk-after.txt` are byte-identical.
- The `fix/census-*` verdicts share md5 `5cb835c3…`, the same as the first pass.
- `fix/walk-*.tmpstrict` holds 55 `line_corner` lines (47 true/true, 8 false/false) and 3 `beside_line` lines (true/true), the same before and after.
- The measure tree's `injective.rs` differs from the head only by the `TMP_*` logging and switch.

**9. CI: HOLDS.**
- Run 47170274753 is on `1b112a1c4b61…`.
- `test (kernel)` is red only on `ruled_region_rows::a_cones_circle_legs_read_no_chart_frame_at_the_escalation`, at default, 1e-6 and 1e-12 (`work/green/`).
- Lint, app, corrupt input and the meter are green.

**10. Style claims: HOLDS.** `Past` is gone. `sigma` is converted once per site with `Side::of(…, sigma > 0.0)` (`:8437`, `:4412`).

## Findings

- **NOTE-1. The sweep's site count under-reports, but nothing is missing.** The "four `let cell` sites" leaves out `present_wall` `:6787` and `graph_read` `:9559` (`own`). Both widen first. The PR body's blind-spot paragraph is right that only reading finds these, and its own count shows it.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q6. Q8 was not done (35.6k lines). I read `beside_line` → `wall_past` and the line corner end to end.
- `injective.rs:4403-4413` against the clip loop `:3348`ff and `face_extent` `:2441`: **a third derivation of "S's line as placed"** (`iso` → `face_side` → `placed`). The clip loop's copy also checks `is_certified` and merges same-side clips into a hull, and `beside_line`'s does neither. They agree today because the alone read refuses an uncertified line first and S is one edge. That is a §1 instance: a fix minting a copy. `likely`
- `injective.rs:4415`, `:8435`: the `hull` closure is written twice, letter for letter. `sure`
- `injective.rs:4355`: `beside_line` grows a seventh argument (`sheet`) and `#[allow(clippy::too_many_arguments)]`, to re-place a line its own callee already placed. Another hint the clip should be handed back, not re-derived. `unsure`
- `injective.rs:4499`: `side.into() > 0.0` turns a `Side` back into a sign to choose a bound, while the callers built that `Side` from `sigma > 0.0`. The vocabulary is one type now, but it is still crossed twice per call. `unsure`
- Q6: "no body row reaches the sites" is now stated as unguarded at the PR, but not at the claim site in code. A scheduled re-measure or a filed row would close it. `likely`
