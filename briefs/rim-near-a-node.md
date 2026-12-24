(ONEROUND orchestrator) You are the IMPLEMENTER of `main-red-a-rim-near-a-node-answers-differently-by-operand-order-since-pr-9446` (`work/oneround/`; read it on `origin/main`). Branch `oneround/rim-near-a-node`, from today's main. Read `briefs/common-implementer.md` on this branch first; it binds you.

**What is wrong.** Two unit rods cross, and `sweep`'s `bisector_nodes::a_rim_near_a_node_answers_alike_in_either_operand_order` caps one of them near the point where the two walls touch. In a few cells one operand order builds a body and the other refuses, or ends in a kernel fault. No body is wrong. PR 9446 changed it.

**What is wanted is the reason, not the row green.** An answer that depends on which operand is named first says that one fact is read twice, by two readings that part near the band's edge. Find which fact and which two readings, for each kind of cell the item lists, before you change anything. Then the decision is taken once and used, or both orders reach the same reading. No tolerance moves, no cell is excluded, and no expected refusal is re-pinned to what the code happens to say.

**Read first, since each may be the same defect:**
- `work/embedcorner/a-cap-ten-zeros-off-a-node-aborts-at-the-join.md`. Its second instance is measured: the reader reads a vertex to node distance as 0.99999997ζ and the join reads it again as 1.00000016ζ. The fault in our item's second bullet has the same check, `EndpointStart`. If one fix cures both, take both: move that item into `work/oneround/` with `git mv` in your PR, keep its id, and put back the cells that the row excludes for it.
- `work/embedcorner/the-lune-at-the-band-edge-answers-by-operand-order.md`, and the row's own doc comment, which names the offsets it does not read.
- PRs 9446 (ours, the cause), 9688 (a joined root is its end's) and 9793, by their bodies.

**First, whether it still stands.** Run the row on today's main at 1e-6, 1e-9 and 1e-12, with its assertions off and every cell printed. The item's cells are of 2026-12-22, and several PRs on that ground have merged since. If a cell the item names now agrees, say what changed it, as far as you can tell cheaply.

**Then stop and send me, in at most 40 lines:** the cells that part today; for each kind, the fact, its two readings with their values, and where each is taken; and the fix you propose, with what else reads what you would change. I answer before you build it. A cell where refusing both ways is the honest answer is a possible outcome: argue it from what the kernel knows there.

**Not yours:** PRs 9580, 9599, 9607, 9031 and `oneround/cone-line-run` are in flight, and the last changes `topo::boolean::{face_reading, stretch_reading}`. Tell me if your fix goes into either file. SPLICE's row `a-joined-runs-boundary-meeting-is-not-read-as-its-event` is a design question of its own.

The slow sets that read this are topo's and sweep's. Run them once, at the end, split by `--partition hash:`.
