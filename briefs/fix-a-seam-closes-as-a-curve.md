# Fixes for PR 11332, from its review

The report is `briefs/reports/review-pr-11332.md`; read it in full. Verdict: approve with
fixes, no MAJOR. This is a P0, so do these and no more, beside what is left of
`finish-a-seam-closes-as-a-curve.md`.

1. **Finding 1: mend.** The share read by ratios, `r_j = b_j / a_j`, so that a side's own
   scale cancels. Hold it by a row at a scale where the products leave `f64`'s range: a
   torn net is open, and a net in exact proportion closes. Say in the doc what an
   overflowing ratio reads as: it has to be "not closed", never "closed".
2. **Finding 2: disclose** on the row that tracks the fold in band
   (`chart-u-period-folds-…`), with the reviewer's numbers and without a cause of your own.
   One line in the PR body.
3. **Finding 3.** First see whether `dihedral_side`'s whole-row fold can call the one
   rule that `spline_net_closes` calls. If it can and its answers stay right, do that and the
   comment goes. If it cannot simply, state the true difference in the comment and file a
   row for the second spelling.
4. **Finding 4: fix the `Display` of `PcurveMintError::LoopDiscontinuity` here**: it has to
   fit a torn surface too. Mind the tests that assert its text.
5. **Finding 5**: the import's sentence says what was found (the two sides do not meet within
   the tolerance) and does not assert that the file is damaged.
6. **The bound's row**: `briefs/reports/review-pr-11332-row-bound.rs` is the reviewer's
   draft and was never compiled. Take it in place of the row's own generator: `test_utils::fuzz`,
   higher degrees, and one reading at an enclosure. The row as it stands goes red with the pairs cut to neighbours (the report's last section), and its
   successor has to as well.
7. **A row for the face split along the seam** (claim 1's table), if it builds fast. The probe
   that made it is in `briefs/reports/review-pr-11332-probe.rs`.
8. The other style findings: the two on names (Q7) at your judgement, with a line each in the
   report; the two on prose, fix.
9. **Run the PR's own rows on the final head**: the reviewer did not.
10. Last commit, once all else is pushed: close
    `a-wall-torn-at-its-seam-by-its-weights-alone-finishes` (`status: closed`, `closed:`, and a
    `## Closed` section in the present tense), and correct its sentence on what the rule compares.

Do not wait for a second review: report the final head and what ran, and the orchestrator
reads the delta and merges.
