---
id: a-mould-claims-body-and-faces-are-re-picked
kind: issue
title: A claim about a mould has its body and its faces re-picked in the viewer
status: open
opened: 2027-01-02
priority: P2
---

A release's body (`OperandSlot::Released`) and a least draft's faces
(`OperandSlot::Leaning`) have no re-pick in the viewer: `Repicking::of`
answers `None` for both (`crates/viewer/src/combine.rs`). The pull of
either claim has one. So a claim made of the wrong face is deleted and
made again, and whatever read its row is lost with it. Python rewrites
both slots already (`DocEdit.set_param`).

## Owed

- A least draft's faces re-pick as a draft's walls do, in the list of
  faces that the assertion tool holds.
- A release's body re-picks as a split's target does, with one member of a
  pattern picked as that member.
- The claim is asked again in one write, as a re-picked pull is.
