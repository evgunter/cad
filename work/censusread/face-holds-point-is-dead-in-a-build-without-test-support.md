---
id: face-holds-point-is-dead-in-a-build-without-test-support
kind: issue
title: Clippy for wasm fails: topo's face_holds_point has no caller without test-support
status: closed
opened: 2026-12-25
priority: P2
closed: 2026-12-25
pr: 11158
---


On main at d7008c16a7e, clippy with warnings denied fails for the viewer at
`wasm32-unknown-unknown`, in `topo`:

```
error: function `face_holds_point` is never used
     --> crates/topo/src/census.rs:15370:15
```

The command is
`RUSTFLAGS='--cfg getrandom_backend="wasm_js"' cargo clippy -p viewer --features app --target wasm32-unknown-unknown -- -D warnings`.

The one caller is `face_holds` in `crates/topo/src/lib.rs`, which is
test-support code. The function came with d19fcd1b040. The native clippy
builds the test targets, which turn that feature on, so it is clean. Any
build of `topo` without the feature warns.

**To do:** give the function the `cfg` of its caller. The same happened to
`SignReading::ends`
(`topo-warns-on-a-plain-build-since-the-volume-readings-lever-is-read-by-tests-alone`).

Found while linting the merge of main into PR 10950.

## Closed (2026-12-25)

The function has the `cfg` of its caller (PR 11158), and the command above passes.
