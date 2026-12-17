# DELTA review 7: PR 9314 (heldrecords/at-rest-table-reach), 280418bf52 → 506a37eebc

Follow `docs/prompts/reviewer-style-lane.md` and `briefs/common.md`.

Delta review 6 (280418bf52) found:
- **MAJOR-1:** a box's along extent (the chart_box control hull) overreached the step. It covered a gap between two holes where no boundary crosses (D6-P1).
- **Notes:** D6-P3 (an unmatched seam pair read shorter) and D6-P4 (a far-off helix refused through MOST_COPIES).
- **Style** S1 to S7.

The probes are on `heldrecords/review-at-rest-shared-run-d6-probes` (1dadbd2c3). It already holds the d3, d4 and d5 probes. Merge it into the head and run `REVIEW_ASSERT=1 cargo nextest run -p geom-brep -E 'test(/shared_run::/)'`.

This is the FOURTH review to find the same root: cover was granted that no boundary backs. The fix is graded against `briefs/at-rest-shared-run-fix6.md`. Its rule: every test that GRANTS cover uses an INNER bound; tests that can only refuse or widen may use an outer one. Concretely:
- "Wholly on a side" reads the outer box.
- A stretch is covered only between a curve's endpoints' along coordinates (intermediate value theorem).
- lo keeps the outer box.
- Unmatched seam pairs grant no cover.

The lane reports new `ChartStep.ends` / `ChartPiece`, filled from the image's end points in `cover::chart_boundary`, and locality before copies_within. Round 15 is running at the head; do not wait for it.

Check:
1. **Is every grant of cover now an inner bound?** Enumerate EVERY site that adds to a side's covered set, and for each state the bound it reads and why it is inner. Include:
   - how the endpoints are computed. Exact, or bracketed? Bracketed inward or outward? Could f64 rounding widen the stretch past the true crossing?
   - pieces from crossing, and whether a piece's ends are true points on the curve;
   - the on-locus Zero cover;
   - seams; copies; rings / closed loops (a closed curve's ends coincide, so its stretch is a point; is that handled, or does a full loop wrongly cover nothing or everything?);
   - how covered stretches are unioned. Do touching intervals close a gap of zero width correctly, and could an epsilon join two stretches over a real gap?
2. **Is the along coordinate measured in the same frame** as the locus's stretch? Think about copies, the turn, and the run's parameterisation.
3. **lo:** still the outer near distance at every copy, and not raised.
4. **Locality before copies_within:** does skipping a far boundary ever skip one that could bound a side within the quarter turn?
5. **Style**, per reviewer-style-lane.md, and the PR body (fix6 item 5).

Lead with a verdict: MERGEABLE, or NOT MERGEABLE with MAJORs. A MAJOR must come with a probe that reads a definite too-narrow result, or a precise argument for one. Push probes to `heldrecords/review-at-rest-shared-run-d7-probes`, not to the PR branch. Report to session_01BJC3B4hMz7j6aCEF4MEnj2 by send_message.
