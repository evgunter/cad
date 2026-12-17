---
id: census-cannot-type-a-nested-pattern-binding
kind: issue
title: the prose census types no binding introduced by a nested pattern, a closure parameter or a catch-all arm
status: closed
opened: 2026-09-12
refs: [prose-census-undecided-residue]
priority: P4
cost: E
closed: 2026-12-17
---

Found while re-deriving `prose-census-undecided-residue`'s classes for
`error-census-keyed-on-bare-type-name`. **A fourth class of undecided
site, which that row does not name and seven of its rows were
misattributed to.**

## What the seven rows actually were

`crates/pncad-py/src/prose_census.rs`'s `UNDECIDED` roster carried
seven rows whose stated reason was *"declared at a type this tree does
not declare under that name — an alias, a re-export, or one out of
tree"*. None of them is that. Every one has an EMPTY candidate list:
`census` never resolved the binding to any type at all, so the type
table was never consulted and no name was looked up. The reasons were
corrected in place in the PR that found them; the defect underneath is
this row.

`pattern_bindings` (`crates/pncad-py/src/prose_census.rs:1130-1189`)
reads one level of variant pattern. It requires the alternative to
contain `::` — so it names a variant — and then matches each
comma-separated item of the body against that variant's declared
fields. A binding one level further in is invisible to it, and so is a
pattern that names no variant.

| site | binding | how it is bound |
|---|---|---|
| `crates/editor-core/src/persist/check.rs` | `arg` | `slot: SlotId::Profile { loop_, step, arg }` |
| `crates/profile/src/path/program.rs` | `verb` | `verb: Some(verb)` |
| `crates/topo/src/splitting/mod.rs` | `u`, `v` | `endpoints: (u, v)` |
| `crates/topo/src/replace_face.rs` | `e` | inner arm `Some(e) =>` |
| `crates/sweep/src/blend/mod.rs` | `other` | catch-all arm `other =>` |
| `crates/step-import/src/error.rs` | `e` | closure parameter `.map(\|e\| ..)` |

Seven rows of the roster's twenty-eight, which makes this the second
largest class after the positional `{:?}` one — and unlike that one it
is decidable without editing another program's files.

## The repair

Descend. A field pattern's bound half is itself a pattern, and its
shapes are already in hand: `Some(x)` over `Option<T>` binds `x: T`,
`(u, v)` over a tuple field binds each element, and a nested
`Variant { .. }` is the same walk one level down. A catch-all arm binds
the whole scrutinee, which the census would have to carry to type; a
closure parameter is a different question again and may be worth
leaving undecided with a truthful reason.

**Not `error-census-keyed-on-bare-type-name`'s unit and not a class of
`prose-census-undecided-residue`'s three.** Re-keying the census on the
declaring path does not reach any of these, because none of them ever
reaches a type name.

## Re-homed to CENSUS, 2026-09-20

(FIX orchestrator) Ev, in chat, 2026-09-20: *"can you kick all the design decisions back to
the track they actually belong to, leaving fix design-free?"* FIX is the
program for rows whose fix is already written; a row whose blocking
question is a DESIGN decision belongs to the track that owns the surface
the decision is about.

**The decision this row is blocked on:** whether the census descends into nested patterns, and whether a closure
parameter and a catch-all arm stay undecided with a truthful reason.

**Why CENSUS.** The instrument is `crates/pncad-py/src/prose_census.rs`, which territory says
is **owned by lib** — but the question is what that census can SEE, which is
CENSUS's charter sentence verbatim: *the census or instrument that cannot see
one of the spellings*. Its slate already carries
`prose-census-cannot-see-a-bypassed-prose-renderer`, the same defect one
renderer over.

It arrives with `prose-census-undecided-residue` and
`collapsed-continuation-guard-belongs-in-the-prose-census`. **All three edit
one file**, which is why they move together: two programs dispatching into
`prose_census.rs` in one week is a merge conflict, and one board can order
them.

Nothing about the finding is changed by the move: same id, same
evidence, still `open`, and no part of its question is answered for
you except where this note says Ev answered it.

## Reference note (FIX's sweep, 2026-09-21)

`error-census-keyed-on-bare-type-name` was dropped from this row's `refs` because the row closed with **FIX**, which left the tracker at sweep 18 — `work/fix/` is deleted and `docs/DOC-LEDGER.md` is its done-state of record. The finding is unchanged and still readable: `git show 6f0e04ce1534:work/fix/error-census-keyed-on-bare-type-name.md`.

Moved from CENSUS to BIND on 2026-11-20, by `git mv`, when CENSUS merged into BIND: CENSUS held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one BIND carries.

## Closed

2026-12-17. `crates/pncad-py/src/prose_census.rs` is deleted (PR 9505 point 2, Ev approved): its type resolver, its `UNDECIDED`, `KNOWN_BRACED` and `KNOWN_DEBUG_RAISES` rosters and its four slow-set rows. The rule it approximated is now held whole by `scripts/gates/prose-no-debug.sh`: no renderer formats with `Debug`, so no type has to be resolved and nothing is undecided.
