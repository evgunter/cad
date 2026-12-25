---
id: the-way-along-the-carrier-costs-a-sixth-of-the-certificate
kind: issue
title: Reading a carrier's way along the section costs a sixth of the certificate's time
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Limb 3 reads which way a carrier runs along the section
(`crates/geom-brep/src/ssi/onward.rs`), so that one that doubles back is
refused. Over the sweep suite at ε = 1e-9 the reading takes 308.5 s of the
certificate's 1954.4 s, 15.8 %, in 19,258 readings (single-threaded process
time, optimization level 1). Over topo's it is 13.3 s of 36.9 s, most of it
one row's loop of 6331 spans.

What already keeps it down: a stretch is read along its whole box first and
its spans only where that fails, a step whose control polygon runs forward
along the chord needs no more than its sum, and the fine crossing is read
only where it is asked.

**To try.** The heading of a stretch reads both surfaces' gradients over a
box that limb 3's tube has already enclosed. Handing that enclosure on
would save the second reading.
