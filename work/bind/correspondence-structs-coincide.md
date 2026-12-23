---
id: correspondence-structs-coincide
kind: unit
title: BlendVerb and ShellVerb coincide field for field: the generic correspondence waits for its third instance
status: closed
closed: 2026-12-06
opened: 2026-09-08
priority: P1
cost: M
---

`crates/editor-core/src/verbs/blend.rs`'s `BlendVerb<T>` and
`crates/editor-core/src/verbs/shell.rs`'s `ShellVerb<T>` coincide
field for field — `build: fn(Vec<Key>, T) -> Verb<T>`, `emitter`,
`record: fn(VerbRecord<T>) -> Option<Rec>`, `slots: SlotJoin`,
`foreign_record` — differing only in the key type (`EdgeKey` /
`FaceKey`), the record type (`Option<BlendNaming>` / `ShellNaming`)
and the blends' `selection_label`/`no_records`. LIB-G17's fix pass
shared the small half (one `SlotJoin` type, one `feed_scalar_join`)
and deliberately did NOT write `Correspondence<T, Key, Rec>`: the spec
kept `blend.rs` closed for a reason (its module docs record the cost
of a shared match), two instances is where a generic is speculation,
and the third one-body-in verb is what would pay for it. When it
lands, the generic's fields are the five above, the per-verb
differences are the type parameters and two literals, and `wire_blend`
/ `wire_shell` become one lowering over it. Recorded from R1's S1/S2
and R2's Q1 on PR 2150.

- 2026-12-05 — re-priced from legacy D to M, `design: true`. The third one-body-in verb is here (`SplitVerb`, `verbs/split.rs`), and it does not coincide field for field: it has a tool pose and no size slot. All five correspondences (`BlendVerb`, `ShellVerb`, `SplitVerb`, `PairVerb`, `ProfileVerb`) share `build`/`emitter`/`record`/`foreign_record`. Whether one generic now pays is weighed by two Opus designers before a lane builds it. (BIND orchestrator, held by the PYDOOR orchestrator)

## Decided (2026-12-05): typed records at the kernel doors, no generic

Two Opus designers, weighing independently, agreed. The coincidence is boilerplate around a type erasure one layer down. Each kernel door (`Blend::run`, `Shell::run_shell`, `Split::run_split`, `Boolean::run_pair`, `Sweep::run_profile`) knows its record family statically, yet wraps it in the closed `VerbRecord`, which every consumer unwraps again through an exhaustive projection and an unreachable "foreign record" refusal. `wire_blend` and `wire_shell` cannot become one lowering: they differ in meaning (edge order, rim, certifying door, coincidences).

The unit:
1. Each door returns its own family's record type (`VerbOut<T, R>` or the door's own out type). `VerbRecord`, `read_record`, the six projections, every `record` and `foreign_record` field and their census tests go. The sweeps get per-family typed results.
2. `ShellVerb`, `SplitVerb` and `PairVerb` go (one instance each), and their lowerings call door and emitter directly. `SlotJoin` consts stay, because the content key reads them. `split.rs`'s stale `tool_expected` (now only a panic message; the slot-kind door refuses) and its census exception go with it.
3. `BlendVerb` becomes `{ build, slots }`. The `emitter` field and the `name_fillet`/`name_chamfer` forwarders go; `wire_blend` calls `name_blend`.
4. `ProfileVerb` becomes `{ build, read }` over typed bundles.
5. `BlendNaming` gets no public empty constructor, so `Blended::naming` stops being an `Option` and `no_records` goes, as `ShellNaming` already works.
6. `crates/verbs/README.md` V1/V3 and the `verbs/*.rs` module docs are re-written to the present state. Provenance: the closed channel is agent text from implementation commit 4cd115eaf6, and V3's wording is from the agent rot pass, PR 3989, which Ev did not comment on. No ratification by Ev was found, so this proceeds under CLAUDE.md's check.

It closes DOCTAIL's `a-verb-door-hands-back-any-familys-record-and-the-reader-refuses-the-foreign-one` too.

**Tier.** Single FULL review on Opus 5.5. The change is type-driven, so the compiler catches most of it, and it reverses mechanically; its correctness risk is a lost refusal or a lost record field.

- 2026-12-06 — closed by PR 8486: every verb door returns its own typed record; `VerbRecord`, `read_record` and the single-instance correspondences (`PairVerb`, `SplitVerb`, `ShellVerb`) are gone. `BlendVerb`/`ProfileVerb { build, run, read }` remain where one lowering serves two verbs. Ev approved the V3 re-wording (his #1388 ratification) on the PR. Full Opus review; fix pass taken. (BIND orchestrator)
