---
id: the-symbolic-session-keeps-every-node-and-form-until-the-evaluation-ends
kind: issue
title: The symbolic session keeps every node and form until the evaluation ends, about 160,000 nodes and 40 MB of forms for each hole of a plate cut over a box
status: open
opened: 2026-12-25
priority: P2
cost: H
design: true
refs: [a-plate-of-196-holes-cut-over-a-box-runs-out-of-14-gb, a-drives-node-store-holds-every-result-to-the-drives-end]
---

`geom_core::sym::Session` holds an entry in `nodes` for every distinct expression that an evaluation at the
symbolic scalar forms, and in `forms` the normal form of each one that it reads. Nothing leaves either
before the session ends. Under a drive, `DriveMemo` holds the nodes and the plain forms of every leaf as
well, to the drive's end.

## Measured

A square plate with n round holes, one of them sliding over ±1e-3, extruded and cut in half by a slab. One
evaluation at `Sym<Interval>`, no drive, at `opt-level` 1 on main at `c1fc8c4d345`. The nodes are in units
of 4,096, by the call stack at every 4,096th new one:

| holes | 4 | 9 | 16 | 25 | 36 |
|---|---|---|---|---|---|
| all | 196 | 428 | 831 | 1452 | 2348 |
| two readings that grow as n² | 16 | 66 | 194 | 458 | 929 |
| the rest | 180 | 362 | 637 | 994 | 1419 |

- The two that grow as `n²` are defects of their own, in
  `a-plate-of-196-holes-cut-over-a-box-runs-out-of-14-gb`.
- **The rest fits `39.5 n`**, within 2% from 9 holes up: about 160,000 nodes a hole. The largest parts at 36
  holes are the uncut plate (337), the finish (241) and the cut's own readings (841). Across
  all three, the largest single reader is the check of an edge's description
  (`geom_brep::certify::run_checks`, 347).
- An entry of `nodes` is 81 bytes and the table doubles as it fills. The forms and what is read of them are
  about 40 MB a hole.
- **The peak may be the doubling itself**, which holds the old table and the new one at once: with fewer
  nodes and the same memory at its end, a cut of 36 or 64 holes peaked higher. A hypothesis, which nobody
  has checked.
- **So at 196 holes this part alone comes to about 13 GB, with the table's doubling** (an estimate, from
  the fit). It is what stays when both `n²` readings are cured.

## What a design would have to answer

1. **Who holds a node's id past the evaluation of the document's node that formed it.** A `Sym` value is its
   number and the id of its node, so every coordinate stored on a body that a later node reads does, and so
   do the registered identities and the records a node hands on (`NodeRecord`). Most nodes are the inside
   of a decision, and no value outlives it that names them. The count of each is not measured.
2. **What can be let go, and when**: at the end of a decision, of an operation, or of a document node's
   scope (`NodeState`, which forgets its own forms already). A node that is let go and formed again has the
   same id, as the id is its content's digest. A node that something kept still names, and that is gone,
   reads as an unknown and loses its cancellations with no refusal that says so.
3. **What it does to the counts.** A form built again can freeze again, so the `frozen` columns would
   depend on what was let go.
4. **What it costs in time**, since a node let go too early is formed and walked again.

**Done** when the memory of an evaluation over a box is bounded by what its bodies and its largest
operation hold, and not by all that it ever read, with the same verdicts and records.
