---
id: a-node-failure-is-told-in-metres-whatever-the-notation
kind: issue
title: a failed node's sentence is flattened to metres at the kernel seam, so the status and the profile pane say one refusal in two units
status: closed
opened: 2026-12-10
priority: P1
cost: M
refs: [a-failure-reads-in-kernel-vocabulary]
branch: ux/failure-at-site
closed: 2026-12-14
pr: 9168
---


## Finding

Found by the failure-explanation designers (2026-12-10), driving
`pre_fail.txt` (a 60 mm fillet on a 50 mm-wide plate): the status
reads "0.05 m apart" beside a radius field reading `= 60 mm`.

The geom-core README's "A number told to a person" rule ("a refusal is
said in the notation of whoever reads it… the GUI passes the working
notation") is not met for any node failure:

- `impl Say for NodeErrorKind` (`crates/editor-core/src/eval/mod.rs`)
  writes kernel refusals through their canonical metres telling
  (`error.render(Reading::Build)` for blends, `write!("{error}")` for
  `ProfileReplay`), so the reader's notation never reaches them.
- `editor_core::spoken::Sentence` has only words and mentions, so told
  quantities are flattened at that seam.
- The profile pane tells the same path refusal with `told_in(notation)`
  (`crates/viewer/src/pane/profile.rs`): two surfaces disagree about
  one refusal.
- `BlendError::write` (`crates/sweep/src/blend/mod.rs`) formats `{} m`
  itself through `Measured` rather than a `Told`.

This is a defect against ratified text whatever
`a-failure-reads-in-kernel-vocabulary`'s fork decides about which
unit; that fork decides the unit rule, this row is the plumbing. The
`sweep` half overlaps SCALAR's `patherror-display-renders-float-noise`
(the `told-quantity-fields.uncovered` gate lists `sweep`,
`editor-core`, `viewer`); check its state before dispatch.
