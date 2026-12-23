---
id: the-web-build-has-one-thread
kind: issue
title: The web build has one thread, so a rebuild freezes the tab
status: open
opened: 2026-12-23
priority: P3
cost: H
refs: [the-wasm-viewer-runs-the-door-inside-the-landing-pump]
---

## What

GUI-5 (`crates/viewer/README.md:240`). The pinned stable toolchain
builds without threads, so evaluation runs on the page's own thread.
`the-wasm-viewer-runs-the-door-inside-the-landing-pump` is one cost of
it.

Nobody is known to need it yet, which is why this ranks below P1.

## Done when

The published build evaluates off the page's thread.
