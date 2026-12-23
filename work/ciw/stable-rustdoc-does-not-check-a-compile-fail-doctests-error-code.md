---
id: stable-rustdoc-does-not-check-a-compile-fail-doctests-error-code
kind: issue
title: Stable rustdoc passes a compile_fail doctest on any error, so its declared code is unchecked
status: open
opened: 2026-12-23
priority: P3
cost: E
---

A doctest tagged `compile_fail,E0308` reads as "this does not compile, and E0308 is why". Stable rustdoc runs it as `compile_fail` alone: the code is checked only where unstable features are on, so any error passes, a renamed import's included. About 260 fences in `crates/` declare a code (`grep -rnE '```compile_fail,E[0-9]+' crates --include=*.rs`).

**How to enforce the codes** without rebuilding a crate: a `rustdoc` wrapper that turns the unstable check on for rustdoc alone.

```sh
printf '#!/bin/bash\nexport RUSTC_BOOTSTRAP=1\nexec rustdoc "$@"\n' > rustdoc-codes.sh
chmod +x rustdoc-codes.sh
RUSTDOC=$PWD/rustdoc-codes.sh cargo test --doc --no-fail-fast -p geom-core -p geom-brep
```

A wrong code fails as `Some expected error codes were not found: ["E0423"]`.

**What it found** at `54c961ad88` (geom-core and geom-brep only; no other crate was run):
- `crates/geom-core/src/period.rs:49` declares E0423 and fails with E0603 (`Extent`'s constructor is private). The refusal is the one the doc means; the code is wrong.
- `Pcurve`'s moved-net doctest (`crates/geom-brep/src/pcurve_cache.rs`) declared E0308 and fails with E0271. Corrected in PR 9245.

Asks: run the doc-tests that way in the job that runs them, correct the codes it reds in every crate, `period.rs:49` first.
