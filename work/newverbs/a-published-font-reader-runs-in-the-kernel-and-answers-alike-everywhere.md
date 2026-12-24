---
id: a-published-font-reader-runs-in-the-kernel-and-answers-alike-everywhere
kind: unit
title: A published font reader, named by its hash, turns a font and a string into outlines, the same on every machine
status: closed
opened: 2026-12-24
priority: P0
cost: H
parent: a-word-cannot-be-engraved-or-embossed
branch: newverbs/font-reader
closed: 2026-12-24
pr: 10295
---

The design is `docs/DESIGN.md` `[variables.text]`, whose *today's means*
is a font reader. This unit builds the reader and the crate that runs it.
It adds no kind of variable and no door: those are
`a-sketch-holds-text-in-a-font-that-the-document-carries`.

**Two parts, and one is apart from the kernel's workspace.**

- **The readers' workspace** (`font-readers/`, excluded from the
  workspace as `interval-transcendentals` is): `harfrust` and `skrifa`
  behind the call, built for `wasm32-unknown-unknown`. Neither library
  enters the kernel's dependency graph.
- **The host** (a new crate in `crates/`): the readers as files, the list
  of the hashes that it runs, `wasmi`, and one function from a reader's
  hash, a font's bytes and a string to an outline for each glyph with
  its place, or a typed refusal.

**The call is permanent**, since every reader ever published has to work
with every later kernel. So it is versioned and takes one tagged record
that can grow (font and text now; direction, language, features and a
variable font's axes later). It returns integers alone: an outline's
numbers fell on whole or half font units in all of 554,000 coordinates
tried, so it answers in a stated fraction of a unit and refuses what does
not fit. It returns, for each glyph, the characters that it came from,
and the font's units to an em and its capital height.

**What a reader is allowed.** No imports, no threads, no SIMD, and a fresh
instance for each string. The caps on steps and on memory are far above
any real font, and reaching one is a refusal that says so. `wasmi` runs
with `portable-dispatch` and `deterministic`: without them it overflowed
the stack when it ran as WebAssembly itself. Only a listed hash runs.

**Refusals, each typed:** a reader that is not listed; bytes that are no
font; a character that the font does not have, naming it; a glyph that
the reader cannot outline (the experiment's reader dropped these
silently); a line break; mixed directions; a cap reached; a trap.

## Check first

Any of these stops the unit and comes back to the orchestrator:

1. **Another machine gives the same answer**: x86-64, ARM, and a real
   browser. Neither of the last two has been tried.
2. **A reader can be rebuilt to the same hash** from its source with a
   pinned toolchain, in another directory and under another home. Two
   builds on one machine agreed, and the file held paths under the home
   directory.

## Done when

- A string in a font gives its outlines through the host, and they are
  what `harfrust` and `skrifa` give natively, over a set of open fonts
  with kerning, joined letters and a script whose letters change shape.
- Two readers of different versions run side by side.
- CI rebuilds a reader when its source changes and compares the hash.
- The crate table and "Crate landscape" of `docs/DESIGN.md` have the new
  crate, the workspace and `wasmi`, and the readers' licence notices ship
  beside them.
- A damaged font never panics and never gives fewer letters than it was
  asked for without saying so.

**Review: dual; letter H.** The call can never change once a reader is
published. The experiment is `analysis/font-reader/` on the branch
`analysis/newverbs-figures`.

## Closed

PR 10295. The host is `crates/text-outlines/README.md`, and the call that a
reader answers is `font-readers/CALL.md`, which says what a reader cannot see.
