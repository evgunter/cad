---
id: main-red-the-doc-gate-refuses-a-published-font-readers-link
kind: issue
title: main red: the doc gate refuses a link in a published font reader's source
status: open
opened: 2026-12-24
priority: P3
cost: E
---

## Finding

`scripts/doc-gate.sh` exits 1 on two cargo roots,
`font-readers/harfrust-0.16.2` and `font-readers/harfrust-0.12.0`, for one
line that both read: the doc comment of `Line` in
`font-readers/harfrust-0.16.2/src/answer.rs` links `line`, which rustdoc
finds ambiguous ("`line` is both a function and a macro",
`rustdoc::broken-intra-doc-links`). Seen by ONECOPY on 2026-12-24 at
`12e7ea3df2c`, whose `font-readers` tree is main's. No other root is
named. `nightly.yml`'s `rustdoc-roots` job runs the same gate, so it is
red there for as long as the line stands, and the PR gate does not see it
(`--workspace-pass`).

## The fix, and the rule in its way

The link wants `[`line()`]` or `[`fn@line`]`. But `font-readers/README.md`
says that a published reader's source stays as it was built. A doc comment
should leave the built bytes as they are, and `font-readers/check.sh`
settles that, on an x86-64 Linux host: if the hash holds, the edit keeps
what the rule is there for. If it does not, the gate has to leave
published readers out.

## The link is mended (2027-01-02, GREEN lane A)

`font-readers/harfrust-0.16.2/src/answer.rs:7` now links [`line()`], the function, as
rustdoc's own help says. A doc comment is not in the built reader, so the published bytes
should hold; `font-readers/check.sh` in the PR's `font readers` job is what shows it, since
this machine has no `wasm32-unknown-unknown` target for the readers' pinned 1.97.0. Close
this row once the Jan 3 nightly's `rustdoc (gate, every root)` job passes on it.

