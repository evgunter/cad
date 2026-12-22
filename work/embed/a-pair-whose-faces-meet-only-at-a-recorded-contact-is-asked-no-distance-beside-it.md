---
id: a-pair-whose-faces-meet-only-at-a-recorded-contact-is-asked-no-distance-beside-it
kind: issue
title: A pair whose faces meet only at a recorded contact is asked no distance beside it: Shared holds keys alone, so the pair reads as sharing nothing and the walk refuses
status: open
opened: 2026-12-20
priority: P2
cost: M
refs: [the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band]
---


Found by the rest-of-an-edge lane's measure-first answer (2026-12-20, on `embed/near-run` `0989f6cd3b`, now main `a2e32723fa`). Not verified against a built body.

- `Shared::of` (`crates/topo/src/injective.rs:1170`) builds what two faces share from edge and vertex keys alone.
- `Keyed::parts_beside` (`crates/topo/src/injective/near_run.rs:96`) reads "what they share" as those keys.
- The three distances are asked only where the pair shares something (`crates/topo/src/clearance.rs:2665`, `!sh.is_empty()`).

So two faces whose only meeting is a recorded contact (`[topology.records]`) read as sharing nothing. They get no part, rest or wholeness ask, only the plain distance walk, and that walk refuses at the contact. But `[topology.tiers]` reads each tie "as it reads a shared edge or vertex, from those facts".

Whether such a pair reaches `clearance::embedded` at all, and what the gate's typed refusal for a tie with no reading already covers, is unmeasured.

**Done when.** A body whose two faces meet only at a recorded contact is built and its verdict read. Then either the contact is read beside the asks as the clause says, or the refusal is shown to be the typed one the clause allows for a tie with no reading yet, with a row.
