---
id: a-construction-can-ask-whether-a-value-is-an-identity-only-by-taking-a-sign-reading
kind: issue
title: Whether a decided Zero was proven is asked in three spellings, and two of them do not see a deferred discharge
status: open
opened: 2026-11-15
priority: P3
cost: E
---

The question this row was opened for is answered: `Expression::proves_zero`
(`geom_core`, PR 7488) asks whether a value is an identity of the
parameters, without counting, deferring or reading a value.

What is left is the evidence PR 6990's reviews added. "Was this decided
Zero proven" is asked of a decided margin in three spellings:

- `Discharge::of` in `crates/topo/src/coincidence.rs` reads
  `MarginDiag::proven()` alone, which does not see a deferred Zero's
  discharge. The boolean, the splitter, the blend battery and
  `editor-core`'s `wire.rs` ask through it;
- `Recorded::of` in `crates/geom-brep/src/recorded.rs` reads `proven()`
  by hand for the same question;
- `editor-core`'s `coincide/replay.rs` asks `sym::deferred::discharge`
  or `discharge_or_why`, which sees both kinds.

**Done when** the question has one home that answers the same for a Zero
proven at once and for one a deferring session discharges, or each
reader's doc says why it may read the narrower one.

**2026-12-24 (tracker clean-up):** Trimmed to what remains. P3 and E, from P2 and M: a uniformity repair with no wrong answer shown.
