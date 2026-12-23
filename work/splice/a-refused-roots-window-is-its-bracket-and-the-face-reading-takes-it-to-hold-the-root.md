---
id: a-refused-roots-window-is-its-bracket-and-the-face-reading-takes-it-to-hold-the-root
kind: issue
title: a refused root's window is its f64 bracket widened by the escalation, and the face reading drops it as if it held the true root
status: open
opened: 2026-12-23
priority: P2
cost: E
---

Found by inspection while tracing who reads a crossing's `f64` bracket as an enclosure of its root. No case has been built.

**What the bracket is.** At `f64` a searched crossing's bracket is two adjacent floats. It says which number is stored, not how far the root lies (`crates/geom-core/README.md`, DL5.2). At a shallow crossing the root can stand many ε of arc outside it: 147 ε at one of the fuzz's poses, where the refusal's widening is 10 ε.

**Where it is made a window.** `geom_brep::curve_face::cross::place_past` refuses a root it cannot place over the bracket widened by `escalation_reach`, `refused.push(((lo - reach, hi + reach), why))` (`crates/geom-brep/src/curve_face/cross.rs:2080`). A pair it cannot part is refused over the hull of the two stored numbers with no widening (`cross.rs`, the `'next` loop). The module says the decided meetings "are exact outside its windows" (`cross.rs:9`), so a reader takes the root to be inside.

**Who takes it so.** `topo`'s `boolean::face_reading::face_crossings` drops a refusal when every window is off the face (`window_off_face`, `crates/topo/src/boolean/face_reading.rs:162`). If the root stood outside its window and on the face, the crossing would be lost with no refusal.

**Why it looks narrow.** A root this shallow is in band all the way to a span end near it, so the end rule's run joins it to that end before a refusal is made, and an uncertified run's window already reaches the end. Two roots this shallow and this close are one graze window. The graze fuzz (`curve_face::window_rows`) fails on a root that is neither met nor held by an unwidened window, and showed none at 200 times its default count on 21 seeds.

**What would close it.** Either the argument above, stated at `place_past` as why the window holds the root, or a window over the stretch the carrier is in band about the number, which holds it by DL5.2.

**With it, two sentences that say more than DL5.2 does at `f64`.** `geom_core::solved::Encloses` ("it encloses the model's root", `crates/geom-core/src/solved.rs:302`) and its implementation for a crossing ("A crossing's bracket encloses the model's root", `cross.rs:280`). No code reads the root's place from either.

The other readers that measure from the bracket have rows: the trim side (`a-spline-crossing-on-a-trim-edge-within-its-reach-refuses`), two roots apart (`two-roots-apart-is-read-from-their-stored-places-at-the-doors-other-than-the-composite`), span ends (`a-span-ends-in-band-run-is-read-only-on-the-composites-shallow-path`) and two solved corners (`two-solved-corners-agreeing-is-compared-at-their-stored-places`).
