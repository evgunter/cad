---
id: main-red-the-impl-census-reds-on-geom-cores-debug-for-escalation
kind: issue
title: main red: hand_written_impl_census reds on geom-core's Debug for Escalation, which reads its fields by name
status: closed
opened: 2026-12-18
priority: P1
cost: E
closed: 2026-12-19
---


Found by CLEAR's `clear/buried-body-violates` (PR 9569, a cross-program sitting), running the slow-set censuses on its merged tree, 2026-12-18: `cargo test -p test-utils --test all -- hand_written_impl_census::` fails `every_hand_written_walk_is_held_to_its_declaration` on `crates/geom-core/src/decision.rs:110`, `impl<D: Decision> fmt::Debug for Escalation<D>`, which writes `.field("decision", &self.decision).field("source", &self.source)` without destructuring `Self`. PR 9569 does not touch the file. The impl arrived with CIW's `census-decided-names-are-a-closed-type` step 1 (2026-12-17). The census is in the slow set, so a PR that does not edit its file never runs it, and CI's per-PR gate did not run it on PR 9569.

The fix is the usual one: `let Self { source, decision } = self;` and print through the bindings. CIW's open PRs 9536 and 9538 both edit `decision.rs` and leave this impl as it is, so whichever lands first can take it.
