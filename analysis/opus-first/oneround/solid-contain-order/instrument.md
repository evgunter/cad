# The instrument: rules 6 and 7 of `docs/DUAL-REVIEW-PROTOCOL.md`

6. **Pre-registered adjudication instrument (v6 item 3, fixed before
   any data here exists).** Every finding of both reviews is coded as
   BILATERAL (both reviewers raised it, at any severity — record
   severity divergence), or UNILATERAL (one raised it, the other never
   mentioned it at any severity). A finding enters the **tally** iff
   ALL of:
   (a) UNILATERAL, and raised as MAJOR;
   (b) DEFECT CLASS code / test-gap / contract-API — doc- or
       claim-only findings are recorded but excluded;
   (c) DEDUP — findings tracing to one underlying defect count ONCE,
       however many ways it is described;
   (d) DEMONSTRATED BY EXECUTION — a red probe, a surviving mutant gone
       red, a compile-fail pin, a red CI row, or a measured wrong
       value; accepted-by-inspection findings are recorded but do not
       count;
   (e) FAIR PAIR — pairs where either review was interrupted or
       truncated (outage, kill, lost session), or which fail item 4,
       are excluded though still recorded; unrecoverable counts are
       missing data, never zeros.
   **A tallied finding is the measurement**: a real, demonstrated,
   blocking defect that one competent review would have let through.
   Unilateral MINORs are recorded both directions — they are the
   plentiful signal on review variance.
7. **Blinded adjudication (v6 item 4).** The correspondence coding
   and the item-6 adjudication run ATTRIBUTION-STRIPPED: the coder
   sees reviewer A/B with the A/B-to-R1/R2 mapping re-randomized per
   pair by a recorded `/dev/urandom` byte. At merge the orchestrator
   records a CORRESPONDENCE PRE-NOTE (bilateral headline, unilateral
   findings each direction, tally candidates); the tally itself is
   what the blinded coding confirms.
