---
id: a-coincidence-proof-takes-two-megabytes-of-stack
kind: issue
title: A coincidence proof takes two megabytes of stack, which is all that a worker thread has and twice what the browser page has
status: dispatched
opened: 2026-12-23
priority: P1
cost: M
---

The prover (`editor_core::coincide::prove`) evaluates at `Sym<f64>`, and where a
part holds a boolean the join runs there too. In the dev profile that takes about
1.7 MB of stack in 60 frames, the largest being
`topo::boolean::join::bool_connect::<Sym<f64>>` at 602 kB,
`geom_brep::certify::EdgeCurve::attach` at 160 kB, `ChordJoiner::join` at 153 kB
and `MintedEdge::minted` at 140 kB. The app's workers
(`crates/viewer/src/evalseam.rs`) take the default 2 MiB, and the browser page
has 1 MiB (`test_utils::own_thread::WASM_STACK`) and proves inline. An overflow
ends the app or the page. What the shipped builds take is not measured yet, and
the band follows that.

**Red where a test thread has the default stack.** The hosted job
`viewer app feature` sets no `RUST_MIN_STACK`, and where it runs the slow row
`viewer app::properties_pane_tests::a_fitted_picture_says_every_stand_in_it_shows`,
whose own frame is another 340 kB, the row aborts (first seen on PR 10158, head
`c26e475785a`, which no frame of the overflow belongs to). It passes at 3 MiB.
The other jobs give 8 MiB, and so does a local run by the gate's settings.

**What done is.** The depth in the release builds is known, on the desktop and on
the page, over the documents that come nearest; the frames that hold most of it
are brought down, or the threads are given what is needed; and a row holds that
the deepest of them fits. Branch `ux/stack-room`.

## 2026-12-24: what the shipped builds take, and what brought it down

**No release build overflowed.** The 2 MB above is the dev build's. In the release build on Linux, over 154 small documents, the deepest call was not the proof but the **certified range** (the Ranger), which replays at `Sym<Interval>`, a wider scalar than the proof's `Sym<f64>`.

| deepest call, release build | before | after |
|---|---|---|
| certified range | 724 KiB | 568 KiB |
| coincidence proof | 484 KiB | 424 KiB |
| evaluation at `f64` | 208 KiB | 180 KiB |

(Main at `f6c8ec80d`, and the same main with the fix, by touched stack pages. A worker has 2048 KiB.)

**The cause was one type.** An edge's description and its certified curve held their chart image by value, and an image is 156 scalars since a conic's height channel is a whole `ConicPoly` (`work/conic/a-conic-height-channel-is-held-as-a-whole-polynomial.md`). Every call that mints an edge kept several. The image is now behind a box (`EdgeDescriptionSpec::Chart`, `ChartCurve`).

**What grows with the document** is a chain of poses alone, and it is held by `work/doctail/a-pose-chain-written-deeper-than-the-load-doors-envelope-does-not-load.md`.

**The row that holds it** is `editor-core` `range_over_a_boolean_stack`: a range over a boolean on 640 KiB.

**The viewer row** needs 2092 KiB on main at `05e52453b` in the unoptimised build its job runs, against the 2048 it gets, and 1456 with the change. The two sizes in CI both stay: the 8 MiB jobs run the kernel's harnesses at `opt-level` 0 and test answers, and the viewer job runs the unoptimised app on the stack its workers get.
