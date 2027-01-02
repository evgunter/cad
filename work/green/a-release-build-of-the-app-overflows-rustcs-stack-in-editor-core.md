---
id: a-release-build-of-the-app-overflows-rustcs-stack-in-editor-core
kind: issue
title: A release build of the viewer drive example dies in rustc: LLVM recurses without end on solve_bundled
status: closed
priority: P2
cost: M
opened: 2026-12-25
closed: 2027-01-02
---

**The app itself builds.** `cargo build --release -j 2 -p viewer --features
app --bin viewer` finished on main at `bd882a9654` (clean checkout, default
stack, 52 min). What dies is the `drive` example, which turns on test
features that the app does not have (`geom-core`'s `read-pins-testing`,
`identity-pass-testing`, `sym-profile-testing` and `sym-revalue-testing`
among them). The row was filed as P0 on the app, wrongly, and its id
keeps that name. It is P2 because everyone who drives the viewer builds
`drive`, and because the app compiles the same function, so that an
unrelated change could bring it there. No CI job builds either in release.

```
cargo build --release -j 2 -p viewer --features app --example drive
```

At `8bc90969e`, clean checkout and fresh target directory, rustc dies on
`editor-core` with SIGSEGV: "rustc unexpectedly overflowed its stack"
(codegen thread `lto cgu.03`, LLVM offset `+0x9b19696`). rustc 1.97.0,
LLVM 22.1.6, x86_64 Linux.

**Where it is**: LLVM's pass "Peephole Optimizations", on the function
`editor_core::mate::solve::solve_bundled`. Shown on the module of PR
10516's head `236e3010f`; that main's crash is the same one is inferred
from the same thread and the same address.

**To reproduce it in 14 s**: build with a `RUSTC_WRAPPER` that adds
`-C save-temps` for `editor_core`, and run rustc's own `llc` (component
`llvm-tools`) on the one module:

```
llc -O3 <...cgu.03.rcgu.bc> -filetype=obj
```

It segfaults. With `-disable-peephole` it compiles. With an unlimited
stack it runs until memory is gone, so no stack size helps.

**What is known**

- **It is new.** The same command built at `395df3c78` and `fd30b97b5a`,
  two heads of PR 10516. The first has main merged as of `d626a2cfc`.
  226 merges lie between that and `8bc90969e`.
- PR 10516's own head `236e3010f`, which has `8bc90969e` merged, dies at
  the same LLVM address, on two machines. The PR is not the cause: plain
  `8bc90969e` has none of it.
- **It depends on the features.** `cargo build --release -p editor-core
  -p topo` with their `test-support` features finished at `8bc90969e`.
- A later merge of main has it too: `9b12e7e935`, merged into
  `ux/as-it-settles-picture` at `33805352a4`, dies there with
  `cargo test --release -p viewer --features app --lib --no-run` at
  `RUST_MIN_STACK=8388608`.
- A larger stack is no way round it: it overflows at `RUST_MIN_STACK=67108864`
  too. `--config 'profile.release.package.editor-core.opt-level=1'` is one,
  and gives an app that runs.
- Memory is another failure, and looks alike from afar: with `-j6` on
  15 GB the kernel kills rustc (SIGKILL). Build with `-j1` or `-j2`, and
  count a crate as compiled only when its library is written, since cargo
  starts the next one from metadata before code generation.

**Not known**: whether main later than `8bc90969e` still has it, and which
merge brought it. In the range above `mate/solve.rs` did not change, and
`geom-core/src/linalg/rigid_motion.rs` changed a lot (PR 9031): a first
guess, untested.

**64 MB does not help either**: `RUST_MIN_STACK=67108864 cargo build -j 2 --release -p viewer --features app --example drive` ends in the same overflow in LLVM (2026-12-24, on `doors/a-pattern-of-a-pattern` with main of that evening merged in).

**Done when** the command above finishes on main, and something red says so
the next time for `drive` and for the app: a scheduled job that builds both
in release would do, since a build takes half an hour to an hour.

## Closed (GREEN, lane C, PR 12456)

**It builds on main now.** `cargo build --release -j 2 -p viewer --features app
--example drive` finished on main `d3c6d7da385` (2027-01-02), in a fresh target
directory for the release profile, at the default stack, in 107 minutes on a cloud
session's box. rustc did not overflow. Which merge took the overflow away was not
looked for.

**Something red says so next time**: nightly.yml gains `viewer-release`, which builds
the app's binary and `drive` in release at two jobs (under `scripts/capped-build.sh`,
180 minutes), every night. A return of the overflow fails that job.
