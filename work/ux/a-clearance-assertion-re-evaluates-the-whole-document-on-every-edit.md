---
id: a-clearance-assertion-re-evaluates-the-whole-document-on-every-edit
kind: issue
title: a document holding one clearance assertion is evaluated whole again in interval arithmetic after every edit, which stalls the browser build and makes one viewer test take 16 minutes
status: dispatched
opened: 2026-12-22
priority: P2
cost: M
branch: ux/certify-cone
---

## Finding

Found on 2026-12-22 by timing the steps of the viewer test
`node_labels::every_creation_labelled_is_one_undo_whatever_door_commits_it`
(`crates/viewer/tests/node_labels.rs`), which takes 986 s in the nightly's
viewer job and held up four sessions that day.

After a landing, a document that holds a clearance assertion is handed to the
certify job (`run_certify`, `crates/viewer/src/evalseam.rs`), which answers it
through `clearances_at_nominal` (`crates/pncad/src/analysis.rs`). That calls
`evaluate(doc, None, ..)` at `Interval`: every node of the document, whether
or not the assertion reads it, and with no earlier evaluation to reuse.

In the test the assertion reads one block. With the libraries at opt level 1,
each step took this long to settle:

| Document after | Settles in |
|---|---|
| 20 nodes or so, before the assertion | up to 1.2 s |
| the assertion and a fillet the assertion does not read | 7 s |
| the assertion, that fillet, a chamfer and a shell | 8 to 10 s, on every later edit |

An undo costs the same. Eleven stack samples taken during the last steps put
the time in the interval evaluation of the blends.

**What a person meets.** On the desktop the job has its own thread
(`ThreadCertifier`) and an edit cancels it, so the clearance row reads
"certifying" for longer than it needs to. In the browser build it runs on the
page's one thread (`InlineCertifier`), so after every edit the page stops
until the whole document is done.

## Fix

Evaluate only what the clearance assertions read, and hand the evaluation the
last certified one to reuse, as the ordinary run does. Either alone would
settle this test; the first also helps the first run after opening a file.

The test itself can be cheaper before that: take the clearance sample last, or
on a scene of its own, since no other creation needs it in the document.
