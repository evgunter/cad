---
id: no-pull-request-run-reads-a-doc-link-in-the-viewer
kind: issue
title: No PR run reads a broken doc link in crates/viewer: the lint job always skips the pass that would
status: open
opened: 2026-12-24
priority: P3
cost: E
---


`scripts/doc-gate.sh` allows broken links on its viewer pass under
`--skip-viewer-toolkit` (`RUSTDOC_LINTS_INERT`), since the half of the
viewer that needs no renderer may link into the half that does. Its
comment there says that a really broken link is caught by the viewer's
`--all-features` pass, "the arm any change filter seeding `viewer` takes,
so the author of such a link still reds".

Nothing takes that arm on a PR. `.github/workflows/ci.yml` runs
`scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit` whatever the
filter says, and `RUN_VIEWER_TOOLKIT`, which the script's comment says
picks the flag, does not reach that step. So a broken link in the viewer is first seen
by the nightly's `rustdoc-roots` job.

**Seen** on PR 10594: `crates/viewer/src/display.rs` linked to
`SpokenSpace` after the PR took its import out. The gate passed, locally
with the hosted flags. This reds on it:

    RUSTDOCFLAGS="-D warnings -A rustdoc::private_intra_doc_links" \
      cargo doc -p viewer --all-features --no-deps --document-private-items

**What would close it.** Leave the flag out where the filter's
`RUN_VIEWER_TOOLKIT` is true. That documents one crate more, over
dependencies that the app's clippy has checked. Otherwise the script's
comment says what is lost.
