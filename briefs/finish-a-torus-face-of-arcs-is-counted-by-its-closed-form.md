# Finish PR 11343 (P1): a bend refused at `Sym` over a micron

Branch `scalar/a-torus-face-of-arcs-is-counted-by-its-closed-form`, head
`1ba9d8716bb`. A review of that head runs beside you; its fixes come to this session.

1. Merge main (no textual conflict). Push once it compiles.
2. Run what the body lists as not run: `topo`'s slow set and the rest of `sweep`'s. On
   `02e2b622d81` `topo`'s had ten known reds, named in the log's last two entries, and GREEN
   has mended some since: compare with main's own result before you call a red yours.
   `viewer`'s tests are left out if the machine cannot build them; say so.
3. Clippy of the workspace, the gates and the doc gate on the merged head.
4. Add a line for PR 11092 under "Later escapes, single reviews" in
   `docs/OPUS-FIRST-LOG.md`, in the form of its neighbours. It covers two reds: this one
   and the torus that a groove only touches (PR 11325). Its slow rows had not
   been run before it merged.
