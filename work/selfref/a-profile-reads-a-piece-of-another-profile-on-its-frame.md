---
id: a-profile-reads-a-piece-of-another-profile-on-its-frame
kind: issue
title: A profile reads the centre, start or heading of a piece of another profile drawn on the same frame
status: parked
opened: 2026-12-26
priority: P2
cost: M
blocked_on: [a-profile-point-reads-an-earlier-pieces-centre-or-vertex]
---

DESIGN `[variables.poses]` lets a 2-D pose be read by "a profile drawn on the same frame". So a second sketch on one frame may be centred on an arc of the first, with nothing written twice. No unit of the self-reference build holds it.

It is an ordinary dependency of one node on another, so it needs no order rule. What is missing is the value: `ProfileValue` publishes only the lines of its straight pieces (`crates/editor-core/src/eval/anchor.rs::PieceLines`), and not where a piece starts or an arc's centre.
