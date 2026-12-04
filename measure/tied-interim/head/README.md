# The census door at PR 8153's head `1ebad3427d`, against main's walk in one binary (MEASUREMENT ONLY)

**The binary.** This branch at `281acac32` (the head merged in), `sweep::all`, release.

**The runs.** Both run on the 155 tests holding a tied body (`../tied-tests.txt`). They differ only in the environment:
- `TMP_GATE=1 TMP_NO_TIE=1`: main's walk, with the exit off. Output: `main-walk.gate`.
- `TMP_GATE=1`: the head. Output: `head-walk.gate`, which also holds `TMPREFUSE` sites and depths.

**The summaries:**
- `head-vs-main.txt`: walks by (main, head, unchanged). 2895 walks; 810 s with main's walk, 21 s at the head.
- `embedded-moves.txt`: the 8 boss walks.
- `crosses-moves.txt`: the 231 pre-empted crossings.

The head makes 2357 refusals: 2356 at depth 0, of which 2214 name a tied vertex `SecondOrder`, and 1 at `CUSP_DEPTH`. None is at the depth floor.
