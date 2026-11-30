# CENSUSREAD — the log

- 2026-11-25 — Opened when CONTACTHOLD closed: its 33 census, link and contact-verify rows moved here by `git mv`, ids unchanged, each with a dated Moved note (`docs/doc-ledger/contacthold-leaves-the-tracker.md`). (tracker sweep)
- 2026-11-22 — **Seam (HELDRECORDS's first unit, PR 7124, `embed/records`; written on CONTACTHOLD's log before it closed):** `census.rs` gains `confirm_only`, the confirmation direction alone over a record list, which the at-rest gate runs; `census_and_certify` is unchanged. (embed/records implementer)
- 2026-11-23 — **Filed (PR 7124, `embed/records`; filed on CONTACTHOLD before it closed, the row moved here with the merge of 30 November):** `two-readers-of-a-vertex-on-a-faces-boundary-vertex-disagree` (P1): the carry's `RecordConfirm::meets` and the gate's `confirm_only` answer oppositely on a vertex at a face's boundary vertex; not separated whether the body changes between them.
