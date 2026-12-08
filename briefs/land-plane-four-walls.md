# Land: the plane's beside-wall leave reading, parked at embedchart/plane-four-walls @ fee65f4046 (P2, cost H)

Row: `work/embedchart/a-planes-four-walls-at-one-vertex-are-read-by-no-presentation.md`. Read it whole, including its "reading, not landed" section, which lists what is owed. Discipline: `briefs/trace-then-fix-common.md`.

The reading at fee65f4046:
- `leaving_edge`;
- `beside_leave` (a straight wall beside the read curve, ending at V, told by leaving onto the face side);
- `beside_wall`'s 3-or-4-wall arm;
- `unread_corners`' beside_read.
It turns nothing alone. With PR 8747 (the cylinder both-shared run) it turns wall+cap at Interval to 10/10 Hold (review B re-demonstrated this on `embedchart/periodic-both-shared-measure-pfw-after`).

## Steps
1. **Build the branch.** Make `embedchart/plane-four-walls-land` from origin/main, and merge `origin/embedchart/plane-four-walls` (fee65f4046) into it.
   - PR 8747 is in review fixes. Until it merges, also merge `origin/embedchart/periodic-both-shared` to measure.
   - Once 8747 is on main, merge origin/main; the PR must be against main with only this change's diff.
   - No rebase and no cherry-pick of 8747.
2. **Owed checks:**
   - topo's injective presentation suite (if the dev build OOMs, run it with `-j1` or by filter);
   - the tour walk, before and after;
   - the mutants: drop the leave test; drop the column-advance side check. Each must go red;
   - body rows: wall+cap re-pinned to Hold at Interval in every pose, with its doc updated;
   - a crossing body that must never hold, which must provably reach `beside_leave` (a stamp hit or a reddening mutant, not just a refusal);
   - the witnesses' 71→124 s cost, re-measured. If a row exceeds per-PR CI's bar, put it in the slow set and say in the PR body what per-PR coverage remains.
3. **Couplings:** `beside_wall`, `unread_corners` and `graph_read`'s walls-beside are EMBEDCORNER's reach code. The change is additive. Name it in the PR body, and add a dated line on `work/embedcorner/log.md`.
4. **Row:** close it in the PR (status closed, closed date, pr), or re-title it to a residue if one remains. Unpark it first.

Open the PR against main when gate ok. Report the number and head via send_message to "@parent". Don't merge. It gets a dual Opus review.
