---
id: a-moves-end-that-shortens-a-bend-is-read-in-the-band-at-the-next-gate
kind: issue
title: A move that shortens a bend's edge builds a body whose two walls the next gate reads in the band
status: open
opened: 2027-01-02
priority: P3
cost: E
---

Two walls of a slight bend are told apart over the length of the edge that they
share (`MergeUndecidedAtRest`, `PlaneEqRead::Parallel`). `replace_face_offset`
(`crates/topo/src/replace_face.rs`) can shorten that edge, and what told them
apart over the old length may read in the band over the new one. The door
answers the body, and the at-rest gate refuses it.

**Measured** by PR 11955's two reviews, on pyramids with a side bent by less than
30 ε over its length: 14 in 20,469 moves build and fail the gate. The margins
traced were 9.7e-9 and 9.9e-9 against a band of 1e-9 to 1e-8. The geometry is
right, so this is a late refusal and no wrong body. Without that PR's corners the
door refuses these moves itself: most by `CornerGraze`, the rest by the
corner's places, apart (`VertexDisagreement`) or in the band
(`VertexAgreement`). Most were refused in the band of `Transversality` before
near-parallel planes' lines were read to their sine; that this is why they build
now was not traced.

**The cure, not tried:** the door asks the moved faces' pairs what the gate will
ask, over their new edges, and refuses by that name.

Done when such a move is refused by the door that makes it, or the pair reads
decided, and no body it answers fails the at-rest gate.
