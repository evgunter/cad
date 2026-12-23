# PR 10148: adjudication (orchestrator, 2026-12-23 18:0xZ)

- **1, a slow-set row red** (MAJOR, demonstrated): taken. The author's claim list had the fast sets; the row is a census of names.
- **2, a new row red at ε 1e-6** (MAJOR, demonstrated): taken.
- **3, no row holds what `until` drops** (MAJOR, demonstrated by a mutant): taken, with the reviewer's row.
- **4, the part's length enters the record** (MINOR, demonstrated): taken. A sentence in F60, a tracker row, and a change asked for: the walk to step from the band (the module's own `reach_toward`), so that the edge's far end does not enter.
- **5, two statements in the body** (MINOR, demonstrated): taken.
- **6, the contact probes are unpinned** (MINOR, demonstrated): taken.
- **7, a search missed by the sweep** (MINOR, by inspection): taken, on the two-searches row.
- **8, a red fuzz seed** (NOTE): main's; added to the GREEN row that PR 10086 files.
- **9, the body's Verification is empty** (NOTE): known; filled in at the end.
- Style: all taken but the `Vec`, which goes with 4.
- The brief's claim 9 said "up to eighty point readings for each crossing"; the reviewer measured the time and found it even with main's.

## 18:1xZ — section 3 of the fix brief measured by the author: the walk stays

- Two forms of a walk from the band were measured on 432 crossings (five widths) and 768 lines near a trim edge. Both make the record at `f64` independent of the edge's far end (88 of 167 line poses depend on it today). Both newly refuse 36 crossings over a box, and the closed form parts on more records (20 against 2 at a 5 % box).
- By the rule in the brief `part_about` stays. The dependence goes to a tracker row with the figures and one untried form (a step held as an `f64` power of two).
- So no re-read: the orchestrator reads the fixes. The reviewer's session is archived, 18:1xZ.
