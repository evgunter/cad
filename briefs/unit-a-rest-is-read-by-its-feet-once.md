# Unit: a part is read by its feet once, and not twice (P1, speed; it holds the rest ask)

The rules are `briefs/_common-1222.md`. **Branch:** `embed/a-part-is-read-by-its-feet-once`, from `origin/embed/a-piece-reads-the-stops-near-it` at c3d069be162 or later (PR 10325). You are its only writer.

**What is asked.** `by_feet` (`crates/topo/src/clearance/part_distance.rs`) reads a part of an edge beside a face by cutting it in pieces. It does so twice: first with the part's own distance to the trim as the only thing that clears a piece (`StopsBy::PartDistance`, up to 2,048 pieces), then with the stops as well (`StopsBy::NearRuns`, up to 256). The first was there because a stop cost a near run for every piece. With PR 10325 a stop that is not beside the piece costs one comparison, so the reason is gone, and the first reading is now what a turned pipe pays for: 2,047 pieces at 0.37 ms, one under its budget, where the second reads the same rest in 31 to 49.

| body, turned, ask on | both readings | the first left out |
|---|---|---|
| A | 1.22 s | 1.05 s |
| B | 6.71 s | 0.84 s |
| C | 6.12 s | 0.35 s |

**The aim.** One reading. A piece is cleared by the part's own distance where that does it, then by the ball, then by a near run, in that order, for each stop: `clears_every_stop` already asks in that order. `StopsBy` and what is there only to tell the two apart go, with the prose that argues for two.

**What to settle.**
1. **Does the one reading clear what either clears?** For a piece that is not a straight stretch beside a plane, it should by construction: the same set, and more ways to clear it. A straight stretch beside a plane reads a different set in each (`near_piece` with `trim_low`, `plane_feet` with nothing known), and the box of feet comes after. Order them so that nothing is lost, by argument.
2. **The budget.** 2,048 pieces of the first and 256 of the second become one number, and `will_fit` hands on earlier or later by it. Count the pieces that the parts of `topo`'s rows and of the tour take today by each reading, those that finish between 257 and 2,048 above all, and choose from that. A part that is cleared today and would be handed on to the cells is a lost clear, unless the cells clear it as fast.
3. **What a long trim costs.** A face with hundreds of stops, far from the part: today a comparison a stop for a piece, then a ball a stop where that does not do. Measure one.

**What it is not.** The loose distance of a piece that lies on the carrier (`a-pieces-farthest-from-its-own-carrier-is-read-loose-in-the-pieces-length`, P2) stays as it is. If you find that it must go first, stop and say so.

**Bars.** Pipes A, B and C turned at 1.2 s, 1 s and 0.5 s or less, all Embedded, and no rest of them over 0.2 s. The drum's union and the two cutaways no slower than with PR 10325. The tour with the ask on within a tenth of its time, and its verdicts the same. `topo`'s slowest twenty rows within a tenth. Verdicts compared part by part, both forms in one build, as you did for PR 10325: a clear that is lost is listed with its reason, and there should be none.

**Rows.** One that goes red if a part like the pipes' is again read by its own distance to the end: count its pieces, or its evaluations, and not its time. The rows that name `StopsBy` or the two budgets are restated. Mutants of your own.

**File the row** in `work/embed/` in your first commit (P1, `cost: M`, `branch:` yours), with the table.

**Checks** as for PR 10325: the common rules, the `ci` profile of `topo` and `sweep`, and the slow rows that bear on a part's reading.

**Review tier: single, full, letter M** (EMBED orchestrator, 2026-12-24, before any draw): a reading that decides whether two faces touch loses one of its two passes, and a clear that it gave must not be lost.

**Report** as `FEET ONCE READY <head>`, in the form of your last one. If the count in 2 shows that one reading cannot hold what the two do, send `FEET ONCE HELD` with the counts, and stop.
