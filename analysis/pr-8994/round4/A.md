## Re-review 4 of PR 8994 (band/line-contact-site, frozen head e7e480d64c). Scope: the PR's own fix-pass-4 delta, 9bd3450a7d..0d4a1461f1

**Verdict: MERGEABLE-WITH-NITS.** No MAJOR and no MINOR came up. The cap fuse held on every layout I built, and nothing I ran returned a defect-class refusal.

### Claimed items

**MAJOR N1 (a ring on the dying cap gave a defect-class `Op`): CONFIRMED, DEMONSTRATED.** Code at `crates/sweep/src/blend/open/contact.rs:305-358` (`fuse`), `:669-688` (keep choice), `:749-752` (cap-ring site).
- **Round-3 repros.**
  - On `-9d2d7d`, every p10 case now builds to the closed form or refuses typed, whichever piece went into the union first. Only the hollow rod in a bore still refuses (`FaceClearance`), and that is filed.
  - On `-4463ec`, nothing in any row is defect-class and no dV is off (0 `dv_ok=false` over 210 rows).
  - That run reports 4 asserts red (p5, p7, p8, p9). All four come from the probes' own string checks: `"BUILT solids=2"` is not equal to `"BUILT"`, p7 meets the expected `Held`, and p8's guess at the ball's clearance is wrong. None is a defect.
- **Layouts the pin file does not cover.** 126 rows in `rr4_probes.rs`, 0 flagged.
  - Every row either builds to the closed form or refuses typed. A built row also has one solid, exactly 3 records consumed, no orphaned end records, and clean lineage: every Divided piece is alive, no Removed cell is alive, and no band face carries a source face's key.
  - My census found no self-touching loop and no sliver edge (an edge shorter than 1e-7), and the ring counts on the z=0 and z=1 caps came out as expected.
  - Layouts covered:
    - several rings on the dying cap: a rod with 2 holes, on a plain plate and on a plate with 2 pockets, in both union orders;
    - rings on both caps: a holed rod in a U channel with 2 pockets, in both union orders and in all 6 contact orders at 3 seams;
    - a ring near the touch: a pocket 0.05 under the touch, a pipe with a 0.05 wall, and a hole in the rod 0.05 above the touch;
    - a bridge chord that crosses another pocket, one that crosses the ring it bridges (pipe seams opposite), and a chord across the U channel's mouth, through the rod's disk;
    - a ring that holds another contact: a rod resting in a pipe's bore, the pipe on a plate, in 3 union orders, with either contact first;
    - the cap-ring fuse with holes: bridged tubes with a hole in the block, in a tube, or both;
    - caps that are two faces of one shell: tubes bridged by a block taller than they are, plain or holed;
    - a solid rod in a block that has extra holes besides the bore.
  - A non-planar die is refused upstream (`Caps`), by inspection.
- **Mutation runs.** These used a temporary env switch in `contact.rs` and were not committed.
  - With "always keep cap0" (`RR4_MUT=keep0`), `a_rod_in_a_bore_builds_in_either_operand_order` fails with `NotFinished`/`LoopRoleInverted`. So the structural choice of which cap stays is needed and pinned.
  - With "no bridges" (`RR4_MUT=nobridge`), `hollow_pipes`, `pocketed_plate` and `channel` fail with `Op`. So the bridging is needed and pinned.
- **kemr placement.** `kemr` turns `he1`'s side of the loop into a new ring (`crates/topo/src/euler_ring.rs:539`). After `kfmrh`, both sides are rings of `keep`, so which side becomes the new loop only changes a loop key; no face or record moves. BY-INSPECTION.

**Held recourse text and P1 row: CONFIRMED, DEMONSTRATED.** The text is at `crates/sweep/src/blend/mod.rs:1029-1033` and `:1054-1057`. `three_tubes_in_a_row…_refuse_held` passes. The rr3a p7 run with seams 0/0 shows the two-rods-in-a-bore deadlock the row names: both bore contacts refuse `Held`, and the kiss refuses `FaceClearance`.

**`three_mutual_touches` skips a `Held` contact: CONFIRMED, BY-INSPECTION.** At `crates/sweep/tests/a_line_contact_carves_alike_whatever_its_seams.rs:480-522` it goes red if every contact left refuses `Held`, or on any other refusal.

**Filed rows: CONFIRMED that they exist; PARTLY accurate.** `work.py lint` is ok. Two of the rows overstate their case; see NOTEs 1 and 2.

**Foot text and the touch split refusing `Foot` through `split_rim`: CONFIRMED, BY-INSPECTION** (`contact.rs:286-302`, `:525-531`).

**Style items:**
- `follow`, `sheet_of`, `split_rim` and `retire` each have one home now: CONFIRMED, BY-INSPECTION (`contact.rs:279`, `:1357-1373`).
- `faces_of_vertex` misses now refuse: CONFIRMED (`:444-448`, `:772-778`).
- Step 5 refuses a held face or an edge killed whole: CONFIRMED (`:1023-1030`, `:1045-1050`).
- The `unreachable!` guard at `surgery.rs:1060-1076`: PARTLY. The check covers one substitution against another. But `Lineage::with` also panics if an edge is substituted after another fate already stated it. By inspection that cannot happen today: step 6 never merges across a rim, and within one carve an edge is either rehomed or retired, never both. This is "likely" safe.
- "Stale text removed": PARTLY. See style item 3.

**Regressions: none found, DEMONSTRATED.** The four line-contact test files plus the knife-edge file give 56 passed, 0 failed. That includes all 41 line-contact rows in the slow-set filter and all 6 rows of the new pin file. The PR body says "42"; the filter holds 41, which is NOTE 3.

### New findings

**MAJOR / MINOR:** none.

**NOTE 1 (likely).** The "Why" in `work/band/a-hollow-rod-in-a-bore-refuses-at-its-own-inner-bore.md` (unscreened across half-space) does not fit my data.
- On a rod resting on a plate, a pocket 0.05 under the touch builds, and so does a rod hole 0.05 above it (q2).
- A holed rod inside a bore refuses `FaceClearance` even with the hole well clear of the touch (q1 `hrod`, q6).
- A solid rod in a holed block builds (q7).
- So the refusal looks specific to a ring in the inner piece of an internal tangency.

**NOTE 2 (sure).** `work/band/a-kiss-inside-a-housing-refuses-at-the-housings-cap.md` says that inside a bore "the kiss refuses at the housing". That is true only when the kiss is filleted first. In rr3a p7 (seams π/2 and 0.3/0.7), the kiss builds to the closed form after either bore contact has been filleted. The pin `two_rods_in_one_bore…` asserts that known-false `FaceClearance` as expected behaviour.

**NOTE 3 (sure).** The PR body says "the 42 slow line-contact rows". The filter at `.config/nextest.toml:1652` holds 41: 7 + 6 + 12 + 16.

### Style

1. **(sure)** The new pin file ships reviewer probe scaffolding.
   - Dead helpers: `try_subtract`, `contact_between`, and `chain`, which prints `RR3-FINDING` and never fails. A file-wide `#![allow(dead_code)]` hides them.
   - The output uses `RR`/`RR3` prefixes.
   - Leftover doc fragments: `a_line_contact_fuses_its_caps_whatever_rings_they_hold.rs:319-320` ("a matrix of seam placements…") sits on top of `where_is`'s doc.
2. **(sure, Q1 class)** The same helper library now exists in two pinned files, `a_line_contact_carves_alike_whatever_its_seams.rs` and the new pin file, plus the probe files. The duplicated helpers are `variant`, `is_defect`, `fillet`, `check`, `tube_horn`/`rod_horn`/`bore_horn`/`arc_green`, `where_is`, `records_of` and `no_orphaned_ends`. Nothing says they are copies.
3. **(sure, half-fix)** Two stale lines in the module doc:
   - It still says "a chart seam between the line and the foot changes nothing" (`contact.rs:14-15`). The PR removed the same claim from the README as stale.
   - Step 4's last line still names `kfmrh` for the cap-ring step (`contact.rs:32`); that step now goes through `fuse`.
4. **(likely)** `fuse`'s doc (`contact.rs:308-311`) justifies the bridges by "a ring cannot move between shells". But `fuse` also serves same-shell fusions: the cap-ring site, and two caps in one shell (q6). There a plain `ring_move` would do. The bridging is the uniform path, and the doc only states the cross-shell reason.
5. **(unsure)** `minted_from.insert(created.face, cap0)` (`contact.rs:719`) still records the sliver as cut from `cap0` even when `cap0` was the cap that went. It is harmless, because the fates read caps through `is_cap`, but it reads as stale.

Style questions exercised: Q1 (grep for copies), Q2, Q3 (the mutations), Q4, Q5 (module doc against contents), Q6, and Q8 (read the head of `contact.rs` and the full fuse path).

### Probe branch and what I ran

Branch `band/line-contact-rereview4-2bd901`, head `0dd2bb0e6e15f19ebc6f3c8ac3afd594b269d38b`, pushed. It adds `crates/sweep/tests/rr4_probes.rs` (q1–q7), and `rr3a_probes.rs` / `rr3b_probes.rs`, which are the two round-3 probe files under new names, wired into `tests/all.rs`.

Executed, every cargo call through `with-build-slot.sh`, with a private target dir under `~/.local/share/cad-work/band-8994-rr4-bS5W`:
- the rr4 probes;
- the rr3a and rr3b probes;
- the pin file under the two mutations (reverted before the commit);
- the four line-contact files plus the knife-edge file, unmutated (56 passed);
- `scripts/work.py lint`: ok.
