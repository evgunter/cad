---
id: an-import-is-built-at-f64-alone
kind: issue
title: An import is built at f64 alone, so an analysis over a document that holds one refuses
status: open
opened: 2026-12-26
priority: P2
cost: H
---

Filed by the import node (`a-document-cannot-hold-an-imported-body`).

A STEP file is decimal text, and `step_import::import_step` reads it at
`f64`. `ProfileLane::import_lane` (`crates/editor-core/src/eval/mod.rs`)
answers a lane for `f64` and `None` for every other scalar, so an `Import`
evaluated at a box or at a dual refuses with
`NodeErrorKind::ImportLaneUnsupported`, and everything that reads its body
refuses behind it. An analysis that replays a document at another scalar
therefore proves nothing of a document that holds an import, although its
other parts may be parameters of the author's: a plate that is fitted to a
bought bracket has sizes to vary, and the bracket does not.

`crates/editor-core/tests/the_lanes_record_alike_at_the_nominal_interval.rs`
lists the difference, on its document `imported_cube`: the `f64` lane
decides `step_import::Frame::LineDirectionUnit` first, and the box lane
records nothing and fails.

**A refusal elsewhere sends a person there.** A clearance that the `f64` lane
cannot certify ends in the recourse "certify it at Sym<Interval>". Over an
import that lane refuses, so the recourse cannot be followed.

## What closing it takes

The importer's decisions at the scalar of the run. Either `import_step` reads
at any scalar, or the finished `f64` body is lifted (its numbers are exact
points, and every one of its decisions has to be recorded alike in both
lanes, which is what the test above asks).

P2 is the band of interval and error propagation. The gap is marked beside
`[import.document]` (`docs/DESIGN.md`), and nobody is yet known to need it.
