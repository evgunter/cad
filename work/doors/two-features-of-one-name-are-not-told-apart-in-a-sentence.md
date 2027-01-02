---
id: two-features-of-one-name-are-not-told-apart-in-a-sentence
kind: issue
title: Two features of one name are not told apart in a sentence
status: open
opened: 2026-12-29
priority: P2
cost: M
---

A box has two shells, each a feature with no label. The add of the pattern that a group lists says: "member 0 of the pattern is now Shell or Shell: add the one that is meant" (`Refusal::WhichVersion`, `crates/viewer/src/session/refuse.rs`). The words do not say which is which, and the graph names both boxes "Shell" too.

What there is: a node drawn in a sentence says its kind and its tag on hover, "which tell two nodes of one name apart" (`node_hover`, `crates/viewer/src/nodes.rs`, G4), and the graph's box says the same. A tag is never in plain words (G4), so a button and a plain sentence cannot use it. A label that a person gives a feature does tell them apart.

**Done when** a sentence that offers a choice between two things of one name lets a person see which is which without a hover, and a row reads one.
