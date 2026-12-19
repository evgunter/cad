# PR 9607 (U15, march state): fix pass 2

Both delta reads of `b948bdfd16` are in. Both read APPROVE-WITH-FIXES with no MAJOR. Read both reports whole:
- `review/PR-9607/delta-report.md` on `oneround/review-march-state-6242a908` (@ `b448976e90`);
- `review/PR-9607/delta-report.md` with `probes-delta.patch` on `oneround/review-march-state-fbbc23f7` (@ `d37497391e`).

Both confirm items 1–4, 7 and 9: the rustdoc gate; every planted mutant dying on its intended row at three ε; one settle rule; the wall row at every ε. Nothing newly refuses. Do these on top of the current head `d13de378e8`, in ONE push.

1. **TAKE: item 8's disclosure is false; both reviewers show it.** Each found a plane × wall fixture in the box that certifies re-posed and refuses `TubeNotOneArc` in world coordinates at ε 1.4e-12 and 2e-12:
   - the first report: a plane tilted toward the wall's own normal, (−0.3, 1, 0.1), at 900–990 m (17 of 40 far cases);
   - the second report: plane z = 0.35 across `implicit_chart_section.rs`'s folded strip, both moved by (300.1, −520.7, 700.3), refusing at `plane_nurbs_ssi`, the world `ImplicitSection` and `pair_section`.

   Lift both as rows. Each must PASS unmutated and FAIL under `world-coordinates`, at the admitted ε (1.4e-12 and 2e-12 now, `EPS_MIN` after 9580). Show each red under the mutant. Then correct the body's item 8, the `SEVEN_ROWS` doc, topo's header and the test docs that repeat the claim. The plane × wall re-posing has a measured hazard, so say which.
2. **TAKE: the slab row's "narrows" half cannot fail** (the first report, MINOR 2). Its cliff sits at the first midpoint. Move the cliff off the midpoint (the report's row puts it at 0.3) so that `r-slab-certain-inside` is red. Show it red at three ε.
3. **TAKE: the partner is pinned only on `Anchor::of_net`** (the second report, MINOR 2). A mutant where the five doors hand `of_net` no partner survives every row. Add a row through at least one door with a far partner origin that goes red under that mutant, or one per door if they differ. Show it red at three ε.
4. **Notes:**
   - **The keep row** probes 1.2ε, so `keep-1.1eps` survives. Probe just past ε (for example 1.05ε, or the next representable step the keep can tell apart) and show `keep-1.1eps` red.
   - **Item 11's node width** is half the worst case: 2 ulps, 2.27e-13 at 900 m. Correct the figure.
   - **The plane × wall row that kills `world-coordinates`** runs at 1e-12, below the floor. Move it to the admitted ε.
   - **The unit row's seven-row sentence and the `nextest.toml` timings** predate the ε move. Bring them up to date.
   - **The seven-row list lives in three places.** Give it one home if that is cheap; otherwise say so in the body.
   - **The wall row's doc** says the turn is "at 1e-12". The second report measures the floor refusal up to 1e-10 and the cell budget from 1e-9. Make the doc say that.

Then run:
- the new and edited rows at three ε, with each named mutant shown red;
- the slow rows of every edited file at 1e-9 and 1e-12;
- geom-brep and topo `--profile ci` at 1e-9;
- clippy with the CI flags, fmt, run-gates, the doc gate and work lint.

PATCH the body with a "Fix pass 2" section, push once, and send me the head and the hosted run id. I check this pass against the reports myself. 9607 still merges after 9580, with the main merge that moves the rows to `EPS_MIN`.
