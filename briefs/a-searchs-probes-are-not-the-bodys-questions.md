# Unit: a stretch's probes are not questions of the body (main is red)

Row: `work/splice/main-red-a-near-surface-search-leaves-its-probes-on-the-log-so-the-tilted-cut-certifies-nothing.md` (P1, M), filed by BOXFINISH on SPLICE's board and taken by SCALAR, whose PR 9799 made it. Read BOXFINISH's note too: `work/scalar/log.md` on main, heading `2026-12-23 13:10Z`. Common brief: `briefs/implementer-common.md`. Branch `scalar/a-searchs-probes-are-not-the-bodys-questions`, from main once PR 10097 is on it, or from 10097's branch until then.

**What is wrong.** `near_surface` looks for the place where a span has left a surface, by `reach_toward`'s probes. Each probe goes through `k_stats::decide`, so each stands on the node as a question of the body: a definite one in the verdict log, an undecided one as an escalation. The search goes toward the band's edge, so over a box some probe nearly always lands in band, and the driver refuses the leaf by it. No answer rests on that probe. Four rows of `editor-core`'s `a_tilted_cut_is_read_through_the_door_interval` (slow set) are red for it: a cut that certified whole at ±0.025 certifies no leaf.

**The rule that governs it** is ERROR-DESIGN E6: a reader that tries several readings owns its attempts, they leave nothing on the node, and the reader records its answer once. `k_stats`' docs hold the contracts (`read_in_turn`, `detached`, `splice_superseded`, `trial`), and `run_within_reading` beside this code is a reader that follows it.

**Decide first, and tell me in a few lines before you build:**

1. What each caller's answer rests on. For `near_surface`: is the far end's one reading ("past twice the escalation") a question of the body, or only a proof that a window is wide enough? The witness and a leaf may well stop at different ends, and one of them at the end of the span, where nothing is asked. If the reading is recorded then, the two records part, and a leaf is refused over a window that both proved. If it is not recorded, say why no answer is then taken from an unrecorded reading.
2. The same for `stretch`, the older caller. Its `within` and `reach` go into verdicts: follow them to `stretch_reading`, and say which of its probes an answer rests on.
3. The order comparisons in the loop (`curve_face_stretch_order`): are they the search's too?

**What must hold.**

- The four rows are green, and so are the parity rows that PR 10097 turned green.
- **Nothing is certified that was not before 9799 for a reason you cannot give.** A leaf that certifies because an escalation was dropped, where an answer did rest on it, is a silent wrong claim. This is the unit's risk, and it is where the review will look. Put a row beside the code for it: a box over which the search's outcome does matter still refuses or escalates.
- The margins still reach the K statistics, or the body says why these do not belong there (the last paragraphs of E6).
- The row's second group, `a_gather_carries_its_finished_members::at_the_pair_…`, is traced. If it is this cause, it goes green here. If not, it gets a row of its own, with the trace.
- Look for the shape elsewhere in `curve_face` and `curve_pair`: a search whose probes are recorded as the body's. You filed two loops in PR 10097 (`end_root`, `line_patch`) that log their proofs. If this rule cures them cheaply, take them in and close that row. If not, say on the row that this is their rule.

**Runs beyond the common list:** `editor-core`'s slow set for `drive`, the tilted cut, the gather rows and the parity rows, with CI's stack size.

Letter M: one full review after your PR, by a reviewer who is not me. Leave the rows open: I close them.
