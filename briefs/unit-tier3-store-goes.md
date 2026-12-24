# Lane: tier 3 keeps no run for the embedding question

You are an EMBED implementer. Read `CLAUDE.md`, `work/README.md`, `docs/prompts/implementer-discipline.md` and `docs/prompts/ci-and-merging.md` on `origin/main` first; what they say is not repeated here.

**The unit:** `work/embed/tier-3-keeps-no-run-for-the-embedding-question.md`, by its last section, "Re-scoped against check 4 (2026-12-23)". It is the spec; the scope above it is superseded.

**Build now:** the "Can go, once PR 8634 is in" list, which is on main now. That is the store (`Tier3Facts`' `edge_runs` and `vertex_runs`, their keepers, public accessors and two calls), `run_from_vertex`, `run_from_edge_by_covers` with its two meters, `oval_clearance`, and whatever only they call.

**Do not touch** what check 4's meter reads (the "Stays" list), nor `EdgeLocus::of`'s argument. That branch, `restfront/check4-meter` (PR 10099), is held and still moving; read its head before you delete a name, and list any name you delete that it uses.

**Branch:** a new one, `embed/tier3-store-goes`, from `origin/main`. The old `embed/tier3-keeps-no-run` predates everything; take rows or prose from it if they help, and merge nothing.

**The measure:** no verdict and no receipt moves. Show it by the pinned rows, and by the whole tour asked before and after.

**Rows to close with it:** `tier-3-computes-face-runs-no-production-code-reads`, and any other the unit's row names that is still open; the unit's row keeps the doors that wait for check 4, re-titled if that is all that is left.

**Report to me** (send_message, first line exactly `TIER3 STORE GONE <full head>`): what went, by line count; what stayed and its reader; any name of 10099's you deleted; what ran, with counts, and what did not. Push the branch; I open the PR. Review tier: single.
