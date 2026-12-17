# DELTA review 8: PR 9314 (heldrecords/at-rest-table-reach), 506a37eebc → 5328ee2158

Follow `docs/prompts/reviewer-style-lane.md` and `briefs/common.md`.

Delta review 7 (506a37eebc) found:
- **MAJOR-1:** seam_sides matched on the boxes' along extent, and a matched pair skipped near(), so a real boundary left lo (D7-P1).
- **NOTE D7-P2**, rings at a start of 3.7; it only refuses.
- **Style** S1 to S9.

The probes are on `heldrecords/review-at-rest-shared-run-d7-probes` (ac58e69ea8), and they hold d3 to d7. Merge them into the head and run `REVIEW_ASSERT=1 cargo nextest run -p geom-brep -E 'test(/shared_run::/)'`.

This is the FIFTH instance of one root, so fix pass 7 (`briefs/at-rest-shared-run-fix7.md`) was asked to close the CLASS. The rule: every test that grants cover, or removes or skips a boundary from cover or from lo, reads an inner bound. Only tests that can only refuse or widen may read the outer box. The PR body should now hold a table of every such site.

Rounds 15 and 16: round 15 (fix 6) had no built→refused. Round 16 runs at this head, and the orchestrator reads it.

Check:
1. **The class table against the code.** Do not trust the table: grep the module yourself, for every read of `.along`, of any box, of chart_box, and of any outer extent, and every `continue` / skip / filter / retain on boundaries. For each site:
   - Is it in the table?
   - Is the argument for it right?
   - Can using the outer bound there grant cover or remove a boundary? If so, that is a MAJOR, and it needs a probe.
   - Check the seam match especially: is it on stretch(ends), and is only the overlap dropped (or are partial pairs left unmatched)? Does the locality ordering let a far-off partner drop a near step?
2. **The rename (S3):** does every "inner" and "outer" now mean one thing?
3. **One end-assembly rule (S4)**, the pin arm (S2), and the locus_runs no-wrap contract (S6).
4. **Rounding at the ends** (fix7 item 8).
5. **Style**, per reviewer-style-lane.md, and the PR body.

Lead with a verdict: MERGEABLE, or NOT MERGEABLE with MAJORs. A MAJOR must come with a probe that reads a definite too-narrow result, or a precise argument for one. Rank anything else as MINOR, NOTE or style. Push probes to `heldrecords/review-at-rest-shared-run-d8-probes`, not to the PR branch. Report to session_01BJC3B4hMz7j6aCEF4MEnj2 by send_message.
