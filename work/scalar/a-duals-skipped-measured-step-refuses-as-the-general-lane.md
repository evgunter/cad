---
id: a-duals-skipped-measured-step-refuses-as-the-general-lane
kind: issue
title: A dual's skipped measured step refuses as the general lane, not as the step it skipped
status: open
opened: 2026-12-14
priority: P4
cost: E
---


Residue of `a-certificates-verdict-selects-what-is-built-at-three-sites` (closed by PR 9170), site 3.

At a dual, `Dual`'s `fitted_lane` is `None`, so the iso schedule's measured step (`crates/topo/src/pcurves/mint.rs` `iso_schedule`, `derive_chart_foot`) is skipped. The general lane then answers `PcurveCertifyError::FittedLaneUnsupported`, which is not owed at a scalar with no fitted door (`not_owed`), so the face is carried rowless, not refused. Nothing is built differently by a certificate's verdict there; the row 9170 closed found no construction to change.

What is left is naming: the refusal names the general lane, not the measured step the dual skipped. A reader of a dual's carried face cannot tell from the finding that the schedule's feet were what was missing. The fix is to name the skipped step in the finding (or its diagnostic), if a reader needs to tell the two apart; if none does, close this as not needed.
