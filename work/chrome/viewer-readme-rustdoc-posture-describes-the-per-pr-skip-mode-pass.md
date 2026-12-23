---
id: viewer-readme-rustdoc-posture-describes-the-per-pr-skip-mode-pass
kind: issue
title: crates/viewer/README.md's Rustdoc posture bullet argues a per-PR skip-mode rustdoc pass that no PR runs since the latency cut
status: closed
opened: 2026-09-28
priority: P4
cost: E
closed: 2026-12-23
---


Found by the 2026-09-28 tracker sweep that closed MIRROR
(`docs/doc-ledger/mirror-and-blind-leave-the-tracker.md`).

`crates/viewer/README.md` §*Rustdoc posture* (from `:2022`) argues which
rustdoc pass reads the renderer-free half on a PR — the skip mode keyed
on `run_viewer_toolkit` / `VIEWER_TOOLKIT_SEEDS` against a closure-keyed
scope, and the open hole for `Refusal::NoSuchVariable`'s link into
`editor_core`. Since the CI-latency cut (`work/ciw/latency-cut.md`) no PR
runs rustdoc at all: `nightly.yml`'s `rustdoc (gate, every root)` runs
`scripts/doc-gate.sh` without skip mode, so the all-features pass reads
the whole crate with the link lint live once a day. The sweep re-pointed
the bullet's dangling citation only; the argument around it still
describes the per-PR pass as live.

Re-word the bullet to the nightly reading (a clause re-worded because the
CI it describes moved, not a new decision), keeping the sweep rule and the
"what the rule cannot match" paragraph, which are still true.

Moved from VDOC to CHROME on 2026-11-20, by `git mv`, when VDOC merged into CHROME: VDOC held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one CHROME carries.

## Closed

2026-12-23. The section now says what runs: links are checked by the nightly's
all-features pass, and a pull request documents this crate with default
features only, where the link lint is off. This row's own premise, that no
pull request runs rustdoc, has gone stale since (`ci.yml`, "rustdoc (the doc
gate's workspace pass)").
