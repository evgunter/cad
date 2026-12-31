---
id: the-guides-selecting-examples-do-not-compile-since-select-can-refuse
kind: issue
title: main red: three examples of docs/guide/selecting.md do not compile, since select answers a Result
status: closed
opened: 2026-12-29
closed: 2026-12-31
pr: 12294
priority: P1
cost: E
---

`pncad`'s doc tests of `docs/guide/selecting.md` (`crates/pncad/src/guide.rs - guide::selecting`, at lines 89, 212 and 395 of the
included text) fail to compile in `closure.yml`, outside `gate ok`. Seen on two unrelated branches with main merged:
[PR 12237's run](https://github.com/evgunter/cad/actions/runs/52603114281) and
[attempts/curved-edge-sign's](https://github.com/evgunter/cad/actions/runs/52605704464).

    error[E0599]: no method named `len` found for enum `Result<T, E>`       (257:18, 434:18)
    error[E0608]: cannot index into a value of type `Result<Vec<StableName>, SelectRefusal>`   (437:40)

also `windows` at 260:15, and an `[_; 1]: TryFrom<Result<..>>` in the third example. `editor_core::names::select` answers
`Result<Vec<StableName>, SelectRefusal>` (`crates/editor-core/src/names/select.rs`), and the guide still reads the list off it.

By reading only: `cbdda2e685c` (2026-12-29, "one question for a name without one") is among the last to change that file. Not
bisected.

**Done when** the examples compile and say what a reader does with the refusal.

## Settled (2026-12-31, GREEN lane A)

SHELL's PR 12294 (`d8770b895d0`, "The guide's selections read a Result"), merged after this
row was filed, mends `docs/guide/selecting.md`. On main `591c24ea531` all six of
`guide::selecting`'s doc tests compile and pass (`cargo test -p pncad --doc -- guide::selecting`).

