---
id: face-interiors-meet-drops-an-abort-from-the-witness-search
kind: issue
title: census: face_interiors_meet drops a kernel-fault abort from the witness search and lets the arc reading answer
status: open
opened: 2026-12-25
priority: P3
cost: E
---

Found by reading the code, not by a run. Whether any body reaches it is
unverified.

`face_interiors_meet` (`crates/topo/src/census.rs:16713`) tries
`shared_interior_witness` first and, on any refusal, hands the pair to the
arc reading:

```rust
Ok(SharedInterior) => Ok(true),
Err(_) => arc_interiors_meet(body, geo, fa, fb, facing, band),
```

`Err(_)` includes `InteriorsUnread::NormalFault`, whose `refusal()` is
`Err(Aborts)`: its doc says that it "refuses the whole reading at rest"
as the kernel's fault. The witness search does stop on it, and then this
match throws it away.

The arc reading need not find the fault again. The witness search probes
each face's vertices and its edges' midpoints (`meets_at`, which reads
`normal_at`). `arc_interiors_meet` probes only the midpoints of the
pieces between cuts, so it never reads a normal at a vertex. A face whose
normal at a vertex on the other's boundary reads off its surface can
therefore end in `Ok(false)` or `Ok(true)`, with the fault unreported.

The verdict itself is not shown to be wrong. What is lost is the fault.
`Undecided` and `Unbuilt` falling through is the documented design and is
right.

## Repair

Return the refusal where it aborts, before the fall-through:
`Err(why) if why.refusal().is_err() => Err(why)`. Say so in the function's
doc, and pin it with a row whose fault is at a vertex only.

Related: `census-and-validate-normal-readers-blur-an-abort-into-unread`
(closed), which gave `normal_at` its abort.
