---
id: an-apex-coaxial-reading-is-raised-as-section-and-worded-as-sectors
kind: issue
title: An undecided apex-coaxial reading is raised as the section's question and worded as the sectors'
status: open
opened: 2026-12-24
---

`GermJoinRead::ApexCoaxial` (`crates/topo/src/boolean/join.rs`, the apex
rulings' `ApartAxes::posed`) is raised as `Coincide::Section`, while
`boolean::decision_words` (`crates/topo/src/boolean/mod.rs`) gives the same
name `Coincide::Sectors`' subject. A refusal and a listing of the reading
therefore say different questions of one margin. Which of the two is meant
was not judged. Found by reading, in the review of PR work on
`census-a-witness-yields-its-own-decision`; no run shows it.

2026-12-24: the words now name the section too, as the raise does, with a
test that reads both. Whether the raise itself should be the sectors' is
still not judged, and is what this row is open for.

Done when the raise and the words name one question, with a test that
reads both. `decision_words` goes at that unit's close, so the raise is the
one to settle.
