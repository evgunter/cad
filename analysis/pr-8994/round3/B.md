# PR 8994 confirming re-review 3 (head 9bd3450a7d)

## Verdict: NOT-MERGEABLE

Every "Review fix pass 3" claim I tested holds. The block is one new MAJOR that pass 3 did not introduce: the cap fuse refuses defect-class on any second-side cap that carries a ring (N1). By the union's own standard for MAJOR B (a loud defect-class refusal on ordinary stock, decided by something that is no part of the touch), this is the same class. If the adjudicator takes "typed refusal + filed row" as enough, the rest is MERGEABLE-WITH-NITS.

## Per union item

| Item | Status | Tag | Where |
|---|---|---|---|
| MAJOR A residue | CONFIRMED-FIXED for what it claims | DEMONSTRATED | `crates/sweep/src/blend/open/contact.rs:898-907`, `:1055-1056`, `:1247-1258`; `naming.rs:455-459`; `surgery.rs:1109-1135` |
| MAJOR B residue | CONFIRMED-FIXED | DEMONSTRATED | `open/contact.rs:277-306` (`toward_touch`), `:310-334` (`run_holds`), `:415-452` (touch split), `:548-557`, `:609-618`, `:677-711` |
| MINOR 1 | CONFIRMED-FIXED | DEMONSTRATED | `open/contact.rs:945-952` |
| MINOR 2 | CONFIRMED-FIXED | DEMONSTRATED | `open/contact.rs:466-469`, `:505-512` |
| NOTE a | CONFIRMED-FIXED | BY-INSPECTION | the row text; the pinned `FaceClearance` row passes |
| NOTE b | CONFIRMED-FIXED | BY-INSPECTION | `open/contact.rs:913-925` |
| STYLE | PARTLY | BY-INSPECTION | see below |

**MAJOR A.**
- A substituted record is a meeting the result still has. In the L corner (five seam placements, both orders at r = 0.1) the second fillet builds from the carried record: each step is records −3 and line contacts −1, ΔV is exact, and both orders end at the same volume, face count and 0 records.
- The same holds for a rod between a floor and a ceiling with its seam on both lines (edge–face record carried to face–face, then built), and for the U channel wherever it built.
- No orphaned vertex–vertex record appeared in any build.
- `Held` is not as contained as the PR body and the P1 row say; see N2.

**MAJOR B.**
- `reaches_line` is gone from `crates/sweep/src`.
- The 5×8×4 bore grid and both seam matrices pass.
- New layouts build: a second touch on an already-fused, self-touching cap (the L corner's second fillet), a touch on a seam (vertex–vertex ends), and both crescents' feet on one face.
- The residue on "two touches on one cap" is N1's second site.

**MINOR 1.** No band wore a source key in any of roughly 200 probe builds, nor in the lifted pins.

**MINOR 2.** 16 offsets from 0 to ±1e-7 around a foot, on tube a (both feet), tube b, both tubes at once, and a rod on a plate (80 cells):
- within about 1e-8 it refuses `ContactUnbuilt::Foot`;
- from 2e-8 out it builds to the closed form with records 3→0;
- nothing in between is wrong or defect-class; the switch sits at 1e-8 to 2e-8, and 1e-8 itself refuses on some pieces and builds on others, always correctly.

**STYLE.** Fixed: seeding from the touch vertices, the import position, `CHAIN_SAMPLES`, the length decided before the divide (`:828-839`), and the seam pin's two signs with `consumed()`. Not fixed: one stale sentence in the README (S1).

**Round-1 ruling: holds** (DEMONSTRATED by `p9`, and BY-INSPECTION).
- One link per crescent: `battery.rs:452`, `contacts: Vec<[ContactLink<T>; 2]>`.
- The doors take `M: Into<Meet> + Copy`: `build.rs:159`, `:488`.
- The payload is `Meet::Contact(topo::Contact)`: `chain.rs:25-41`.
- A bare `Contact` and a `Meet` both build two bands; a repeated contact refuses.

**Lifted probes.** All 36 slow contact rows pass (16 + 12 + 8). Every seam set in the two lifted files is equal to or wider than its probe branch's.

## New findings

**N1. MAJOR, DEMONSTRATED (sure). A ring on the dying cap is a defect-class `Op`.**
- `open/contact.rs:594-597` calls `kfmrh_minting(cap0, cap1)` in the contact's cell order. `kfmrh` requires the dying face to be ring-free (`topo/src/euler_kill.rs:1476`). `:659-661` has the same shape for the cap ring.
- The result is `Op { "contact cap kfmrh", FaceHasRings }`, and it depends on union operand order and on holes that are nowhere near the touch:
  - rod in a bore: `union(block, rod)` builds (the pinned form); `union(rod, block)` refuses, at all three seams tried;
  - a hollow pipe on a plate: face–face records refuse as `union(plate, pipe)` and build as `union(pipe, plate)`;
  - a rod on a plate with a pocket 3 units away: refuses in one operand order, or in both with the seam on the line;
  - two hollow pipes kissing: refuse at every seam, since both caps carry a ring;
  - two rods in one bore: the kiss refuses after one bore contact is filleted.
- Second site, `Op { "contact cap ring kfmrh", FaceHasRings }`: a rod in a U channel (floor and both walls). The third fillet refuses in 5 of 18 order-and-seam sequences; the others build to a 0-record body.
- It dates from the first build (blame `59b8faabc6`, 12-11), not pass 3. It is unfiled and unpinned. Every pinned layout has solid pieces or the favourable operand order.

**N2. MINOR, DEMONSTRATED (sure). `Held` can deadlock, and its recourse is then unfollowable.**
- Three rods kissing in a row, seams on the kisses: each kiss refuses `Held` for the other, so nothing builds in either order. Seams at π/2 or 0.3 build both.
- Two rods in one bore with all seams at 0: no contact builds (`Held` for both bore contacts, N3 for the kiss).
- The text "blend that contact first" (`blend/mod.rs:1052-1055`) and the P1 row's "the kiss itself builds, and after it each rod–plate contact builds" hold only for the pinned layout. For that layout I confirmed it: kiss first, then both rod–plate contacts, ending at 0 records.

**N3. MINOR, DEMONSTRATED (sure). False `FaceClearance` at a coplanar cap that surrounds the band.**
- Two kissing rods inside a bore they do not touch, or inside a U bracket, refuse at the housing's z-cap with margin −1.2e-8 (the pad).
- The same kiss bare, or beside a far block of the same height, builds.
- This is not the filed pad-margin row; that one's refusal is right, this one's is not.

**N4. MINOR, DEMONSTRATED (sure). False `FaceClearance` behind a support.**
- A hollow rod (wall 0.3) in a bore at r = 0.05 refuses at its own inner bore, margin −0.085, in both operand orders.
- I take the cause to be the unscreened across half-space the PR body discloses (likely). I found no row for it.

**N5. NOTE, BY-INSPECTION (likely). A carried record can still be consumed silently.**
- An edge substituted by a face never `holds_as`, so the carry treats it as moved whole (`topo/src/boolean/records.rs:985-991`).
- A definite "does not meet" reading on the merged face then consumes the record instead of raising `Stale` (`:1128-1133`).
- Only `Unread` maps to `Held`. I found no layout that hits this.

**N6. NOTE, DEMONSTRATED (sure). Not this PR's.** With a seam 1e-9 to 1e-4 off the touch line, `topo::union` itself refuses, some of them defect-looking (`ClassificationInvariant`, `LineWedges`). So a seam a hair off the touch never reaches the carve. Seams within 1e-10 build.

## Style

- **S1 (sure).** `crates/sweep/README.md:611-612` still says "What reaches the line is read off the carve's own record", the retired `reaches_line`. The PR body's "compound bounds" bullet and carve step 5 describe it too.
- **S2 (sure, Q5).** The README's "where a circle's chart is split changes nothing" (`:604-605`) is broader than the code: `Foot` and `Held` are seam-decided, and N1 is operand-order-decided.
- **S3 (sure, Q1).** Following `merged_into` to its end is written three times (`open/contact.rs:1103`, `:1180`, `:1248`). "Same stored surface and sense" is spelled three ways (`:486-491`, `:915-917`, `:1024-1028`). The split bookkeeping on `piece_of` is copied (`:439-441`, `:513-515`), as is the dead-edge push (`:935`, `:1057`).
- **S4 (likely, Q1).** The touch split (`:430-438`) fails as `BodyNotIntact` or `Op`, where the foot split beside it was just typed `Foot`. This is the defect MINOR 2 closed, minted again one block up. It is unreachable through `union` today (N6).
- **S5 (sure, Q3).** `three_mutual_touches_each_consume_their_own_records` breaks out on any typed refusal without failing, so it cannot go red on N2 or on a new `Held`. `a_rod_in_a_corner_keeps_its_wall_contact` never builds the kept contact.
- **S6 (likely, Q7).** `Held` is found only at the carry, after the whole carve, by matching an `Unread` record's cells against the substitutions (`surgery.rs:1113-1124`).
- **S7 (unsure, Q2).** The comment at `:945-947` does the work of an assertion that sits 30 lines up.

Questions exercised: Q1, Q3, Q4 (the `reaches_line` premise), Q5, Q7, and Q8 (`open/contact.rs` read end to end). Q6 was checked only against the filed rows.

## Probe branch and what ran

- Branch `band/line-contact-rereview3-9d2d7d`, head `0321f0e50335f59a45b1c4703ebbbeca2c560bbc`, pushed. It adds `crates/sweep/tests/rr3_probes.rs` (11 printing rows) and its entry in `tests/all.rs`.
- Run through `with-build-slot.sh`: `cargo test -p sweep --test all -- a_line_contact_ a_blend_names_a_line_contact rr3_probes --nocapture` gave 45 passed (the 36 PR rows plus `p1`–`p9`); then `p10` and `p11`, 2 passed.
- The probes: `p1` L corner, `p2` U channel, `p3` three rods in a row, `p4` kissing rods on a plate in all orders, `p5` seam a hair off the touch, `p6` the foot band, `p7` two rods in one bore, `p8` rod between two plates, `p9` the door, `p10` caps with rings, `p11` a kiss in a housing.
- Not run: the full workspace suite, clippy, the gates, or a comparison against `cc4635bb4c`.
- Logs are in `/root/.local/share/cad-work/band-8994-rr3-blsQ/` (`run1.log`, `run2.log`; grep `RR3`). The worktree is `/root/.local/share/cad-work/band-8994-rr3-blsQ/wt`. I removed my private target directory. Nothing was pushed to the PR branch and nothing was posted on GitHub.