---
id: main-red-rustdoc-reads-two-broken-links-in-geom-brep
kind: issue
title: main is red at the rustdoc gate: two broken intra-doc links in geom-brep (circle_roots's Self::Torus since S3b, offset's Margin::value)
status: open
opened: 2026-12-02
priority: P1
cost: E
---

Found by SPLICE's `splice/stretch-reading` (PR 8039), whose gate's doc
pass (`scripts/doc-gate.sh`, the workspace pass at default features)
went red on two links that arrived through its merge of main and that
the PR does not touch. Main's push CI skips the lint job, so main shows
green.

## What

`cargo doc` under the gate's lints (`-D warnings -A
rustdoc::private_intra_doc_links`, `--document-private-items`) stops on
`geom-brep`:

- `crates/geom-brep/src/curve_face/circle_roots.rs:85`, the doc of
  `DoorRefusal`: "refuses its torus with ([`Self::Torus`])". The
  `Torus` variant was retired by `dc958116c` ("S3b WIP: the section
  refusals that only a non-ring torus reached retire").
- `crates/geom-brep/src/offset.rs:227`: "[`Margin::value`] diagnostics
  blessing": no `Margin` in scope there.

Reproduce on `origin/main` (`2099cdeda`):

    RUSTDOCFLAGS="-D warnings -A rustdoc::private_intra_doc_links" \
      cargo doc -p geom-brep --no-deps --document-private-items

## Owed

Each link repointed or unlinked at its site, in the program whose merge
broke it.
