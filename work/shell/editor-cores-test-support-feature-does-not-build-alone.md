---
id: editor-cores-test-support-feature-does-not-build-alone
kind: issue
title: editor-core's test-support feature does not build alone
status: open
opened: 2026-12-24
---

`crates/editor-core/src/eval/class/witnesses.rs` calls
`topo::NotFinished::for_tests`, which `topo` compiles under its own
`test-support`, and `test-support` in `crates/editor-core/Cargo.toml:49`
forwards `profile`'s, `bvh`'s and `geom-core`'s and not `topo`'s. So
`cargo check -p editor-core --features test-support` fails, and the
feature builds only where some other crate in the build turns `topo`'s
on. The manifest's own comment above the line states the convention that
it breaks.
