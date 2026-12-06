# Design question — over what extent does the at-rest census read a recorded face–face tangency whose faces outrun their shared region?

Read `docs/prompts/designer.md` IN FULL first; it binds you. Then:
- `CLAUDE.md`, `docs/DESIGN.md` (`[topology.records]`, `[coincidence]`, D1);
- `crates/topo/README.md`: tier 3 / 3′, and the "Where the code stands" paragraph with its "reads each record it is handed where it lies" (written by PR 8222, `git log -S` 241a8aecd);
- **Ev's merged `[ev]` PR 4951**, title "a record is read where it is minted and carried by lineage; the census reads point touches". Read its body and the doc text it changed (`git show 0c28d7f4c6e --stat`, then the diff).
- The row `work/heldrecords/a-recorded-tangency-past-the-certifiers-set-is-held-on-its-citation.md` on `origin/heldrecords/held-tangency`, with its dated sections.

**The situation.** A face–face tangency record (plane × cylinder along a ruling) is minted by a Boolean door. The door reads the pair over the ball enclosing both faces (`pair_extent`). The union fold then merges faces until one is about 298 long (editor-core `union_fold_face_face_touch`). The at-rest census confirms each record (`census.rs` `confirm_face_pair` → `boolean::tangent_pair_at_rest`). Over the long face's enclosing ball, the lever is so long that the axis-parallel datum reads in band, so no line derives, and main holds that TRUE record unread at tier 3.

PR 8476 (`origin/heldrecords/held-tangency`, head 2ca5ebca3) retries over the ball of the two faces' covers' **meet** (`Cover::meet`, cover.rs:1477: the smaller part ball, narrowed by the boxes' meet). It keeps the retry only if it decides. The record then confirms at tier 3′.

The PR's review (`heldrecords/review-held-tangency-2ca5eb`) found:
- **Band-sound:** the meet ball is never larger than either face's, every point the faces share lies in it, and no FALSE confirm could be built.
- **Not either of the row's two options:** "read over the extent the op decided at, carried by lineage", and "a certifier whose set holds the tangency over the long face".
- **Confirms where the door would not:** the census now confirms at a lever shorter than the minting door's own. It can confirm a `Built::recording` record that the door itself would read as definitely tilted.

**What needs deciding:** for a recorded contact, which extent the census reads it over, and so what "confirmed at tier 3′" asserts. The candidates:
- (a) the faces' shared region (the cover meet, as built);
- (b) the extent the minting op decided at, carried with the record by lineage (PR 4951's wording; say what carrying would cost: a field on the record, the rows that already carry it);
- (c) a certifier whose set holds a band-tangency over the whole long face;
- (d) anything better.

Say whether each is consistent with PR 4951's ruling and the README's tier 3′ text, or would change them (and so needs Ev). Measure where you can. The probe branch has a merged-face lean sweep (`review_probe_merged_face_lean_sweep`).

Work in a scratch clone of your own; push nothing. Report ≤150 lines, with `## For Ev` and `## For the orchestrator` as `designer.md` says, by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, then stop. No model names; no email or personal identifier anywhere.
