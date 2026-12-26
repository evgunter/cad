**Handoff: the pipe and elbow, `lever/side-over-the-face` @ `27a6ff2a2f1`. No PR is open. The code of this head has not been built or tested.** It is my work merged with `lever/corner-side-2-fix` @ `8942e62d46c`. All results below are from the same work merged with the older `664a38318a0`. Nothing of mine is running.

**The problem.** A hollow pipe united with its elbow was refused where main builds it. An edge of the elbow leaves the pipe's rim past the pipe's open end and dips under the pipe's cylinder by an amount in the band, at a place where the pipe has no wall.

**What is done**
- **The rule** (`membership` in `resolve_edge_edge`, `crates/topo/src/boolean/recl.rs`): a face gives up its say on its own side if the edge is shown to be off it. The other faces decide. The face still counts as crossed. If every face gives up its say, the original refusal stands.
- **Two conditions beyond the accepted design**, both of which only narrow it:
  - The edge must stay outside the corner over the whole stretch that the in-band number was read on (`keeps_outside`, `claim/corner.rs`). Leaving outside is not enough, since an arc can bend back over the face.
  - The edge must be outside the face's whole half-plane about the common line, and not only its corner. Otherwise an unsettled side could give a wrong answer.
- **Limit for the reviewers:** the gate reads only the face's two edges at the corner, and no other edge of that face.
- **Rows**, in `recl.rs`: the three refusals with their deep twins, one beside the half-plane, two green poses, one whose way crosses the face that gives up its say, and one where every face does.
- **The gate was tested by removing its parts one at a time**, on the head before the corner merges. The half-plane check, the crossing and the all-give-up refusal each turned a row red. Without the bend check the bends-over pose reads outside; that row has not been run against it as now committed. Without `corner_holds` no `topo` row goes red, only the `geom-brep` row covers it, and that was not tried.
- **(10):** the middle of the stretch is read in both orders, so its pin moved.
- **(11) is not needed:** the corner fix's divider rule cures the donut. I kept only my row `a_wide_corner_crossed_at_its_divider`, which goes red with that rule off. On your question about a divider read definitely but wrongly: from the code, between two neighbours on opposite sides, In or Out still gives one crossing. I did not build such a pose.

**The two elbow rows at 1.37e-12 are not this branch's.** They are `an_edge_ending_near_a_neutral_point…` and `an_elbow_whose_neutral_point_sits_in_band_of_a_station…`.
- They refuse with `CurvedSectorSideUnsupported` when the elbow's seam is 30ε, 0.1√ε or 0.3√ε off the neutral point. `664a38318a0` and `8942e62d46c` both refuse the same poses without my change.
- `35ae273702b` built the 30ε pose; the other two were not run there. Which commit between brought it is not bisected.
- Item: `work/lever/an-elbow-near-its-neutral-point-refuses-at-the-least-eps.md`. I have not sent the poses to `session_013mPGJ3LPReqzZmVa47RCKE`.

**What ran, on my work merged with `664a38318a0`**
- `geom-brep` `claim::` and `curve_face::`: 630 pass. `topo` `recl::tests`, `sectors`, `vtxfac` and `link::`: 362 pass. Both at 1e-9 only.
- The elbow file: all 13 rows at 1e-9 and 1e-6; 11 of 13 at 1.37e-12.
- 34 elbow poses with volumes:
  - 1e-9: 32 build at the closed form. The other two, ε and 10ε off, refuse as on main.
  - 1.37e-12: every pose from 0.7√ε up builds.
  - 1e-6: from 4√ε to 7√ε it refuses `JunctionEndUnread`. I have not compared that with main.
- `sweep` at 1e-9: `near_misses…`, the pin of (10), the wide corner and the three shaft rows pass.

**Left before the two reviews**
1. Merge the corner lane's final head (`457f9b0a047` as I write), then build. On the merge with `8942e62d46c` I took that lane's side of two test conflicts, in `on_faces.rs` and `wall_rows.rs`.
2. Run the full `topo`, `geom-brep`, `sweep` and `editor-core` sets at 1e-9, 1e-6 and 1.37e-12. None has run in full.
3. Run clippy, the gates and the doc gate. None has run on this branch.
4. Settle the two least-ε rows with the corner lane, and compare the 1e-6 refusals with main.
5. Name any slow new rows in `.config/nextest.toml`. The wide corner is likely one; I did not time it.
6. Write the PR into `oneround/ev-definite-sign`, stacked on PR 10741: H, dual review. Close `work/lever/an-edges-side-of-a-carrier-is-refused-where-the-edge-is-off-the-face.md`, which has the current state.

PR 11302 is merged and needs nothing more from me.
