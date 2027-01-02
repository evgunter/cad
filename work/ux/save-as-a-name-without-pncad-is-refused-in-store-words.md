---
id: save-as-a-name-without-pncad-is-refused-in-store-words
kind: issue
title: Save As to standoff.cad is refused in store words ('not a save target in this store … a different root is a different store'), with no offer to add .pncad
status: open
opened: 2026-12-24
priority: P2
cost: E
---


Found by the daily UX drive of 2026-12-24 (a hex standoff: 10 mm across flats, 30 mm long, a 3.2 mm bore, a 0.5 mm chamfer on the top edges), driven at 1400 × 900 on main `a7ec4731b` with `crates/viewer/examples/drive.rs`. Every script starts `window 1400 900`, `click "Add"`, `click "New profile"`, `click "m"`, `click "mm"`.

## Finding

With the finished standoff, `save /home/user/uxrun/standoff.cad` (what
**Save As…** ends in once the dialog answers) leaves the document
untitled and says on the strip:

> workspace: `/home/user/uxrun/standoff.cad` is not a save target in this
> store — a stored document is a `*.pncad` file directly in the store's
> root directory, and a different root is a different store

(`crates/pncad/src/workspace.rs:506`). `save /tmp/standoff.pncad`
saves. A person who typed a name with another extension, or none, gets
store and root words for what is a missing `.pncad`; the save could add
the extension, or the refusal could say "save it as standoff.pncad".
Related, not the same: `save-as-over-another-documents-file-is-refused`.

Filed by the daily UX drive.
