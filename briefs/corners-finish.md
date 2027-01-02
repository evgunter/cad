# Corners, finished; then pipes and elbows

Read `briefs/lane-rules-2027-01.md` on `lever/briefs` first.

**Your branches:** `lever/corner-side-2-fix` (@ `4a19fccebb`), then
`lever/side-over-the-face` (@ `27a6ff2a2f1`), stacked on it. Base:
`oneround/ev-definite-sign`. Main comes into that branch on a lane of its
own (`lever/main-merge-2`), so do not merge main here.

**Read:** PR 10741, whose comments of 2026-12-26 are its author's handoff
and the regression below; `reviews/PR-10741-*.md` and
`briefs/fixes-PR-10741.md` on `lever/briefs`; `briefs/handoff-pipe-elbow.md`
there; and the item
`work/lever/a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray.md`.

**In this order**

1. **Two elbow rows newly refuse at ε = 1.37e-12**, with
   `CurvedSectorSideUnsupported`: `an_edge_ending_near_a_neutral_point…`
   and `an_elbow_whose_neutral_point_sits_in_band_of_a_station…`. Run them
   on `4a19fccebb` first, since nobody has. `35ae273702b` built the 30ε
   pose, and `664a38318a0` refused it. Find the commit between and the
   reading that gives up, and cure it there. A row that built at the
   least ε has to go on building. Report the cause before you write a
   large cure.
2. **Merge the base** (PR 11302 came in since), then run what has never
   run on this head: the fast sets at the three ε, clippy, the gates, the
   slow corner rows with the handoff's 22 first, here and on the base.
   Compare times too: a row slower by more than a quarter is a finding.
3. **Two shapes that no reviewer covered:** two edges at a wide angle, one
   of them very short; and corners that slide with a parameter, at
   `Interval`. Write the rows.
4. **ATREST's rows** in `topo/src/census/arc_interiors/arc_end_rows.rs` and
   `topo/src/ray_order.rs` are on main, not here. Put their poses to your
   reader (`edge_side`) as a probe. A different answer is a finding.
5. Rewrite the PR's body to the head (the handoff's last section says
   what changes), and bring `lever/corner-side-2` up to it. Tell the
   orchestrator, who sends the whole change to review again.
6. While that is read: merge the corners into `lever/side-over-the-face`,
   build it, and go through "Left before the two reviews" in its handoff.
   Open its PR, in draft, stacked on PR 10741. Its tier is set: H, two
   reviews, which the orchestrator dispatches.

`lever/corner-side-3` comes after both, and is not yours to start.
