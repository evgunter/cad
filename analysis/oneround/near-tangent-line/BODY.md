A line near-tangent to a cylinder, trimmed a few millimetres past its touch, now gets the meeting its end is owed. It used to refuse on the budget of a bisection.

**No Boolean's result is known to move.** The item said that a drafted edge refuses for this reason. It refuses for another: the curved lane takes no touch that a curved face holds with no declared cover, wherever the edge is trimmed (`work/reachhold/an-uncovered-edge-tangent-to-a-fillet-at-the-curved-operands-vertex-refuses`). The change shows at `curve_face::pose` and `cross`. The item is corrected, and closed by this PR.

## What changed

- **One rule, posed once** (`curve_face::carrier_distance::ConvexLine`). The signed distance from a plane, a cylinder or a sphere is convex along a line. So over a run it is greatest at an end, and least at the run's nearest point to the axis or the centre. `ConvexLine::of` is the only list of these surfaces, `run_on_plane` builds the same value for its plane, and `run_reading`, `run_on` and `between` read a line through it.
- **Two exceptions.** A root enclosed about the nearest point is settled by which side of the approach the root and the end stand on (`curve_face_end_run_nearest`, a new predicate, which matters at `Interval` alone). A line parallel to a cylinder's axis is read at its end plus its drift across the axis.
- **`run_reading` reads only the asked end of a line's run**, since the reader holds the root on the surface. `run_on` reads both. `between` reads both, as PR 9825 has it, and a held root counts there only where it is decided off.
- `cross` calls `run_reading` for every carrier, and `line_run_from_a_root` is gone.
- No line on these three surfaces reaches the piece walk (`RUN_BUDGET`). The walk stays for conics, splines, and lines on a torus or a cone.

## What it moves

- **Line/cylinder touches: 6,048 spans at ε 1e-9 and 1e-8** (radii 1 cm, 1 m, 100 m; slopes 1e-3 to 0.7). 5,760 answer, each by the closed form. The other 288 refuse: radius 1 cm at slope 1e-3, where the touch's own curvature is in the band's gap. The probe is not in the tree; the row that is walks 1,176 spans and fails if it looks at fewer than three quarters of them.
- **Line/sphere:** all 864 spans answer by the closed form.
- **Some answers become refusals, or move off an end.** A crossing just inside one end, on a span that hugs the wall within ε to its other end, is now joined to both ends, and C5 gives such a root to neither. Of the review's 15,897 spans ending at a crossing (ε 1e-9), 46 move from the end's meeting to `Inside`, and 8 to a refusal, its chord to the end being in the band's gap. Both shapes are pinned and given to SPLICE's item on an end in the gap.
- **Other crossings.** Of 17,481 general draws, 78 readings change beside the budget refusals. A crossing just past an end that stands within ε becomes that end's meeting (24), an inside crossing becomes an end's (52), and two are of the shape above.
- **Bodies.** In the review's 131 pairs (786 ops) no op moves between built and refused. 16 pairs refuse with another variant: mostly `CurvedPierceUnsupported` becomes `CurvedPierceEscalated`, `CurvedSectorSideUnsupported` or `Escalated`. On my own 208 pairs the printed answers are identical.

## Rounding at `f64`

No bound, charge, pad or slack is added. The largest error found was 4.73e-13 m at an end and 3.65e-13 m at the nearest point, in about 2.3 million sampled poses in the ±1000 m box. That is 0.35 of the smallest ε there, 1.37e-12 m; the band's gap runs from ε to 10 ε. This is a sampled figure, not a proved bound.

## What it leaves

- **A cut that ends `ResultInvalid`, on main too.** `cylinder ∖ block`, a re-entrant edge 11 ε inside the wall: the sliver's volume sign is not resolved. It looks like a refusal of a sound result. Added to `work/tally/a-threshold-straddling-in-band-shell-is-typed-the-kernels`.
- **A cone.** A line's run on a cone is not read, and an end joined to a touch gets no meeting and no refusal: 167 of 168 lines probed. Filed as `work/oneround/a-line-beside-its-touch-on-a-cone-reads-no-meeting-at-the-end`.
- **A torus.** 54 lines hugging the tube: 3 join their end, 51 refuse at the root search, none drops a meeting.

## With PR 9793

Either can land first. The one place where a gap end makes an uncertified run read off is in `ends_then`, and PR 9793 deletes that fold. One pin moves once both are in: in its `gap_end_rows::an_inside_root_whose_run_to_a_gap_end_is_undecided_refuses`, the line on a plane escalates over `curve_face_end_run_off`, not `curve_face_end_run_at`.

## Tests

- `curve_face::line_run_rows` (new): touches beside an end, dips, parallel lines, and roots enclosed widely at `Interval`.
- `a_near_tangent_line_trimmed_beside_its_touch_…` now asserts the meeting where it pinned the refusal.
- `sweep`'s `a_drafted_edge_trimmed_past_its_touch` (new) pins today's refusal of a touch on the wall. It is REACHHOLD's row, green without this change too, and says so.
- `a_run_off_at_either_end_alone_is_off` no longer failed for what it names, and does again.
- `a_higher_order_contact_escalates_on_kappa` no longer expects the budget's meter.

**Mutants** (at ε 1e-9 and 1e-12, over the line-run, end-rule, pose, slack-end and span rows), each red:

| Mutant | Rows red |
|---|---|
| a line read by the piece walk | 9 |
| nearest point not read | 4 |
| nearest point within ε reads on whatever the end reads | 3 |
| nearest approach inside the run still reads as the ends | 2 |
| the side never settles a gap | 1 |
| `run_reading` reads the root too | 3 |
| `run_reading` reads the end alone for every carrier | 1 |
| the root read in place of the end | 4 |
| `run_on` reads the end alone | 1 |
| `run_on_plane` reads the end alone | 1 |
| `between` takes its first parameter as the end | 1 |
| `between` drops the end's gap | 2 |
| `between` does not read a held root decided off | 1 |
| parallel line reads neither | 1 |
| its drift not read | 1 |
| the third reading of the least distance dropped | 1, at ε 1e-12 only |

## What ran

- **On `f7e0a9ec8d`, at ε 1e-6, 1e-9 and 1e-12:** the 94 line-run, end-rule, pose, slack-end and span rows of geom-brep pass.
- **On the same text, before the last test-only edits:** the mutants above, and sweep's touch row at the three ε.
- **On `f7e0a9ec8d`:** every gate, with `GATE_BASE` at the merge base `111c03afe`; the workspace doc pass; `work.py lint`; clippy with all targets and features on geom-brep.
- **On `f7e0a9ec8d`:** clippy with `-D warnings`: geom-brep `--lib`, and topo and sweep with all targets and features. Clean.
- **On `f7e0a9ec8d`, ε 1e-9:** the 16 rows of editor-core's `revalue_corpus`. 11 pass and 5 are red, each as recorded on main, which has since closed both rows. `boss_union` and `plate_param` (two rows each) count 18 and 36 escalated decisions (`main-red-a-near-surface-search-leaves-its-probes-on-the-log-…`), and `cut_cylinder` compares 3,094 decisions for 3,093 (`main-red-revalue-cut-cylinder-compares-one-decision-more-than-its-pin`). They are run again once main is merged.
- **To fill:** the slow sets of geom-brep, topo and sweep.

## Deviations from the item

- The item asked for the line door to decide. The sweep body the brief asked for cannot show the fix, for the reason at the top.
- The body rows the brief asked for came to one, a frontier's row and not this change's.
- The parallel-line reading and the third reading of the least distance are not in the item. `Interval` needed them to keep what the exact root decides.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01EdpJs4rQs38RtdfaieDGSP
