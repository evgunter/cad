---
id: a-face-the-parting-divides-refuses-a-record-the-carry-could-place
kind: issue
title: A face the parting divides refuses any record naming it (EdgeInFaceGap::Recorded) where the one carry over its two pieces would place it
status: open
opened: 2026-12-06
priority: P2
cost: M
---



Found in review of PR 8487 (`heldrecords/zip-stale`, 2026-12-06). In
`boolean::slit::part_riders`, a parting whose two ends lie on one loop
of its face divides the face (`Parted::divided`). Any record still
naming that face afterwards refuses
`EdgeInFace { gap: EdgeInFaceGap::Recorded }` ("a face the parting
divided holds a record's cell on one of its pieces, which nothing here
reads").

Since PR 8487 the parting reads a record on a face it rode in and did
not divide through the one carry (`reread_on_parted`). For a divided
face the lineage would be the same, with two pieces: `Divided { pieces:
[face, divided], minted: the parting's cells }`. `landings` would then
put the record on whichever piece, or parting cell, it meets. That turns
a refusal into a carried record wherever a valid cut divides a face a
record names.

Done when a record on a face the parting divides is read through the
carry with both pieces stated, and `EdgeInFaceGap::Recorded` is retired
or kept only for what the carry refuses, with a row that reaches it.
