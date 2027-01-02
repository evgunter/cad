---
id: a-region-path-holds-a-crossing-reading-whole-and-not-each-windows-own-part
kind: issue
title: A region path holds a crossing reading whole, and not each window's own part
status: open
opened: 2026-12-26
priority: P2
cost: M
---

**A region path holds a crossing reading whole, so it cannot rest on one window of the
reading and pass over another.** `PathMet::held` (`crates/topo/src/region.rs`) holds the
record of a reading that refused over windows, and `settled` lets go of all of it or keeps
all of it. By then the parts can no longer be told apart: `Unrested::rests`
(`crates/geom-brep/src/curve_face/cross.rs`) has put each window's part on the record, in
one run, as the refusal leaves `geom-brep`.

The drive goes by the first escalation of a node (`log_read`,
`crates/editor-core/src/drive.rs`). A terminal sliver there refuses the leaf for good, and
any other escalation splits it. So what the path keeps decides what happens to the leaf.
Two poses, both read off the code and neither seen in a document:

- **The path answers.** One window's method recorded a terminal sliver, and the same
  reading left the ring of an open end outside its windows (`MeetRefusal::Windows` with
  `open_end`). `held` then holds none of the reading. The path passes the window, and the
  window's sliver stays ahead of the end's ring. The leaf is refused as a sliver, where a
  smaller box could have closed the ring.
- **The path refuses.** It passed over a window that a smaller box could settle, and stops
  on another whose record is a terminal sliver. All of the record stays, and the passed
  window's escalation comes first. The drive splits to its budget, where it should refuse
  at once.

Neither gives a wrong answer: each refuses, or costs splits.

**Done when** a document or a row shows one of the two and the path holds each window's own
part (the refusal hands them out unrested, as `Unrested::past` has them inside
`geom-brep`); or a proof here says that neither pose can arise. Until one is shown, no code.
