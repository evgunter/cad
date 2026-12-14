---
id: a-carried-record-on-an-edge-substituted-by-a-face-is-consumed-on-a-definite-miss
kind: issue
title: a record carried onto a face that substituted its edge is consumed on a definite miss rather than raised stale
status: open
opened: 2026-12-14
priority: P3
cost: M
---


Found by the third review of PR 8994 (BAND, `a-blend-names-a-line-contact-as-its-site`). No layout reaches it yet; filed so a later one does not do so silently.

**What.** The line-contact carve carries a record on an edge it merges two faces across onto the merged face, with `Fate::Substituted` (`crates/sweep/src/blend/open/contact.rs`, step 6; `BlendNaming::contact_substitutions`), as `topo::MergedGroup::substitutions` does. In the carry, a cell substituted whole that did not move lands by lineage (`crates/topo/src/boolean/records.rs:985-991`). Where the record is re-read instead, an edge substituted by a face never "holds as" the face. A definite reading that the pair does not meet then takes the `whole || moved_whole` branch (`:1128-1133`) and consumes the record, rather than raising `CarryRefusal::Stale`.

**Why it matters.** A touch the op carried onto a face that does not in fact hold it should refuse loud, as a stale record does elsewhere. Consuming it drops the touch from the result's records with no refusal.

**What it would take.** Keep the consume arm for cells removed whole and moved whole, and treat a substitution by a cell of another dimension as read, not moved: a definite miss there is `Stale`.
