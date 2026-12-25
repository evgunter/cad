---
id: a-release-build-of-the-app-overflows-rustcs-stack-in-editor-core
kind: issue
title: 'A release build of the app dies in rustc: LLVM overflows its stack compiling editor-core'
status: open
priority: P0
cost: M
opened: 2026-12-25
---

The native app cannot be built optimised on main, and no CI job builds it
so, which is how it landed unseen.

```
cargo build --release -j 2 -p viewer --features app --example drive
```

At `8bc90969e`, clean checkout and fresh target directory, rustc dies on
`editor-core` with SIGSEGV: "rustc unexpectedly overflowed its stack", in
LLVM's instruction selection, which calls itself without end (codegen
thread `lto cgu.03`, LLVM offset `+0x9b19696`). rustc 1.97.0, LLVM 22.1.6,
x86_64 Linux.

**What is known**

- **It is new.** The same command built at `395df3c78` and `fd30b97b5a`,
  two heads of PR 10516. The first has main merged as of `d626a2cfc`.
  226 merges lie between that and `8bc90969e`.
- PR 10516's own head `236e3010f`, which has `8bc90969e` merged, dies at
  the same LLVM address, on two machines. The PR is not the cause: plain
  `8bc90969e` has none of it.
- **It depends on the features.** `cargo build --release -p editor-core
  -p topo` with their `test-support` features finished at `8bc90969e`.
- A larger stack is no way round it: it overflows at `RUST_MIN_STACK=67108864`
  too. `--config 'profile.release.package.editor-core.opt-level=1'` is one,
  and gives an app that runs.
- Memory is another failure, and looks alike from afar: with `-j6` on
  15 GB the kernel kills rustc (SIGKILL). Build with `-j1` or `-j2`, and
  count a crate as compiled only when its library is written, since cargo
  starts the next one from metadata before code generation.

**Not known**: whether later main still has it, which function LLVM was in,
and whether the browser build (`pages.yml`, another target) meets it. Its
last run seen, 2026-12-24 06:51 UTC on `d2f6c0e86`, passed.

**Done when** the command above finishes on main, the function and the
merge that brought it are named here, and something red says so the next
time: a scheduled job that builds the native app in release would do, since
a build takes about half an hour.

**64 MB does not help either**: `RUST_MIN_STACK=67108864 cargo build -j 2 --release -p viewer --features app --example drive` ends in the same overflow in LLVM (2026-12-24, on `doors/a-pattern-of-a-pattern` with main of that evening merged in).
