---
id: the-doc-gate-rejects-the-font-readers-ambiguous-line-link
kind: issue
title: scripts/doc-gate.sh fails on the font readers: a doc link to line is ambiguous
status: open
opened: 2026-12-24
priority: P3
cost: C
---

Found on PR 10377's head `b8a0763654`, whose diff does not touch the
readers. `bash scripts/doc-gate.sh` exits 1: rustdoc rejects
`font-readers/harfrust-0.12.0/Cargo.toml` and
`font-readers/harfrust-0.16.2/Cargo.toml`, both on the 0.16.2 reader's
`src/answer.rs:7`.

```
error: `line` is both a function and a macro
7 | /// Its numbers, like every number outside [`line`], count 2^-32 of a font
  |                                              ^^^^ ambiguous link
help: to link to the function, add parentheses
```

`ci.yml`'s lint job runs the gate's workspace pass alone, so a PR stays
green; `nightly.yml`'s `rustdoc-roots` runs it whole.

## The link is mended (2027-01-02, GREEN lane A)

`font-readers/harfrust-0.16.2/src/answer.rs:7` now links [`line()`], the function, as
rustdoc's own help says. A doc comment is not in the built reader, so the published bytes
should hold; `font-readers/check.sh` in the PR's `font readers` job is what shows it, since
this machine has no `wasm32-unknown-unknown` target for the readers' pinned 1.97.0. Close
this row once the Jan 3 nightly's `rustdoc (gate, every root)` job passes on it.

