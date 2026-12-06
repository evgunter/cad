---
id: correspondence-structs-coincide
kind: issue
title: BlendVerb and ShellVerb coincide field for field: the generic correspondence waits for its third instance
status: open
opened: 2026-09-08
priority: P1
cost: M
design: true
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
