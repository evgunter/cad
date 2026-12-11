---
id: census-engine-items-are-private-to-their-engine
kind: unit
title: topo's engine items are private to their engine, and engine-leaves is deleted
status: open
opened: 2026-12-11
priority: P4
cost: X
points: 12
design: true
refs: [8965]
---

From PR 8965 (Q7e). **Ev did not follow this one and asked for its own `[ev]` PR, unless the designers think it clearly right** — so it gets an `[ev]` PR that explains it. Proposal: topo's `boolean` and `splitting` (`pub mod` today) become modules whose items are `pub(in crate::<engine>)`, with only their doors re-exported at the crate root, so "nothing outside an engine names its insides" (`[topo.homes]`) is a compile error and `scripts/gates/engine-leaves.sh` is deleted. The 1,818 sites the gate pins are the move list. Alternative weighed by one designer: separate crates (stronger, but changes the homes `[topo.homes]` names). Until it lands, engine-leaves compares with the merge base (PR 8966).
