## Verdict: MERGEABLE-WITH-NITS

The N1 fix holds under every layout I could build. No row in any probe file (round-3 or mine) returns a defect-class refusal or panics. One new MINOR, which is not fix pass 4's code but contradicts its sentence "neither operand order ... decides the build": a contact refuses `ContactUnbuilt::Caps` by union association.

Probe branch: `band/line-contact-rereview4-a134de`, head `544331a5cd2ac7e188e5bd8e9f529ba3088de839` (pushed, off `e7e480d64c`, no trailer). Scratch and logs: `/root/.local/share/cad-work/band-8994-rr4-2LlE` (`run1.log` to `run7.log`).

## Claimed items

**MAJOR N1: a ring on the dying cap was a defect-class `Op`. CONFIRMED, DEMONSTRATED.** `crates/sweep/src/blend/open/contact.rs:316` (`fuse`), `:676-688` (keep choice), `:752` (cap-ring site).
- **Round-3 repros.** `p10_caps_with_rings` builds every row in both orders at three seams: plate+pipe, two pipes, pipe+rod, holed plate+rod, rod+bore. The hollow rod in a bore refuses typed `FaceClearance`, as filed. Refusal census over both rr3 files and mine: only `Foot`, `Held`, `Shared`, `Caps`, `FaceClearance`.
- **Several rings on the dying cap, rings on both caps.** Rod with 3 lumens on a plate with 4 pockets (L1) and pipes with 3 lumens each (L2) build in both orders to the closed form. The key-free topology signature is identical across orders, and every ring sits at its source centroid.
- **Bridge chord crossing another ring, the touch or the other cap.** L1's chords cross other pockets; L2's lumens are collinear with the rim's seam vertices; L3 is a non-convex U channel whose chords cross its void and the rod's cap. All build, with no leftover.
- **Ring near the touch.** A lumen and a pocket 0.2 down to 1e-3 from the touch (L7) build in both orders. A lumen 1e-2 to 1e-8 inside the rim's seam vertex (L10) builds for two pipes; on a plate, where the lumen sits in the ball's path, it refuses typed `FaceClearance` from 1e-4 down.
- **Keep is structural.** In the pin's rod-in-bore row the block's cap stays in all 12 fuses. A touch on a ring that an earlier fuse carried across also works (L9: rod inside a pipe on a plate, either contact first, same final signature).
- **Both `kfmrh` sites.** A temporary, uncommitted print in `fuse` showed the cap-ring site receiving a dying face with 1 to 5 rings in 54 fuses (L5 bridged pipes, L6 channel corners). Each would have been `FaceHasRings` before. All build, in four union associations, with the void becoming one ring.
- **Shared caps and chains.** Lumened rod in a pocketed channel, all six orders in both union orders; two lumened rods in one pocketed bore; three mutual touches with rings everywhere (L11, 81 builds, every first pick). All build, and finals are identical across orders.
- **Topology and lineage left behind.** No edge appears twice in a loop, no vertex repeats in a loop, and no edge is under 1e-6, in any built result. Each dead source cap has a `Divided` fate whose one piece is the live fused cap on its plane, never a band. Each build consumes exactly its three records.
- **Non-planar or multi-loop die.** Not reachable: the plan requires both caps on one stored plane (`crates/sweep/src/blend/contact.rs:245-250`). BY-INSPECTION.
- **Scale.** L1 at 1e-4 builds in both orders; at 1e3 my fixture did not construct, so that is untested.

**MINOR Held: text, row, pin. CONFIRMED.**
- Text at `crates/sweep/src/blend/mod.rs:1027-1033` and `:1054-1058`. BY-INSPECTION.
- The P1 row names both deadlocking layouts. BY-INSPECTION.
- `three_tubes_in_a_row_with_every_seam_on_a_touch_refuse_held` (pin file `:759`) and the widened `three_mutual_touches…` pass. DEMONSTRATED.

**MINOR two false `FaceClearance`: filed. CONFIRMED.**
- Both rows exist and `work.py lint` is ok. The hollow-rod refusal reproduces (margin −0.143 at lumen 0.3), and the kiss refusal is pinned and passes. DEMONSTRATED.
- Extra data for the hollow-rod row: small lumens far from the touch build (two of r 0.08, one of r 0.05 at centre), so it is a margin, not "any hollow rod".

**Notes.**
- Carried-record row on HELDRECORDS' slate: CONFIRMED, BY-INSPECTION.
- `Foot` reach about 1e-8: PARTLY. The row says it, and rr3 `p1` agrees (1e-8 builds or refuses by side, 1e-7 builds). The PR body's pass-3 section still says "Within 1e-9 of the foot it refuses".
- `Foot` text and touch split through `split_rim`: CONFIRMED, BY-INSPECTION (`contact.rs:287-303`, `:528-531`).

**Style items. CONFIRMED, BY-INSPECTION**, with data greps finding one site each: `follow` `:1368`, `sheet_of` `:279`, `split_rim` `:287`, `retire` `:1360`; `faces_of_vertex` misses `:445`, `:772`; step-5 refusals `:1024`, `:1045`; surgery check `surgery.rs:1060-1076`; README and module doc step 4.

**Nothing else regressed. CONFIRMED, DEMONSTRATED.** The 42 line-contact rows (8 + 12 + 16 + 6 new) pass, plus 11 `recourse_roster` rows, its probe row and 2 blend lib rows: 56 of 56, uninstrumented, dev profile.

## New findings

**MINOR (sure, DEMONSTRATED): a line contact refuses `ContactUnbuilt::Caps` by union association.**
- Three plain rods in a row, r = 0.05: when a two-piece body is the second union operand, the contact between its two pieces refuses in 4 of 9 associations (`c+(a+b)`, `c+(b+a)`, `a+(b+c)`, `a+(c+b)`). The other five build both contacts.
- Cause: the union leaves one piece's z-caps on their own `SurfaceKey` (the probe prints 6v1 and 1v3 against 4v1 and 2v1), and the plan demands key identity (`blend/contact.rs:246-250`).
- The refusal text, "does not end in one plane face on each side, both on one plane square to the line", is false here: the caps are coplanar.
- It also hits the pipe-on-plate and rod-in-pipe contacts of L9. It is independent of rings and of `fuse`, the gate is unchanged in this delta, and I found no row filing it. Rows: `rr4_l8_row_union_orders_and_caps` (left red on purpose), and L6's `c+(b+a)` row.

**NOTE (sure): the pins never put more than one ring on a dying cap.** The print, run over the pin file, shows 0 or 1 ring only, so the bridge loop's second pass is unpinned. The pins assert ΔV, solids and records, not ring placement or leftover edges. My rows cover both and pass.

**NOTE (likely): the touch split's miss is now typed `Foot`.** At `contact.rs:528-530` it was a defect-class "end touch lies inside its record's rim edge". A record that genuinely disagrees with the rim would now tell the user to move a seam.

**NOTE (unsure, outside this delta):** round-3 row `rr3_p8_corner_ball_against_the_wall` still builds at r = 0.175 and 0.2, where the ball overlaps the corner's wall; it refuses `FaceClearance` only from 0.3. I could not find round 3's ruling on it.

## Style

Exercised: Q1 (prose and data greps over `open/contact.rs` and the test files), Q2, Q3 (census of what the pins reach), Q4 (ring-free premise sweep, citation check), Q5, Q6, Q7. Q8 partly: I read the pin file whole and `open/contact.rs` from `:270` to the end, not its first 270 lines.

- `crates/sweep/tests/a_line_contact_fuses_its_caps_whatever_rings_they_hold.rs:1-474`: a fourth copy of the line-contact helper block (`tube_horn`, `rod_horn`, `line_contacts`, `fillet`, `check`, …), which already sits in three sibling files. It was taken from the reviewers' probe file with its `RR` and `RR3-FINDING` print prefixes, under `#![allow(dead_code)]`. Sure.
- Same file: `try_subtract` (`:61`), `contact_between` (`:98`) and the printing `chain` (`:409`) are unused. `chain` and `every_step_builds` (`:598`) are two versions of one walk. An orphaned doc line about "a matrix of seam placements" is glued onto `where_is` (`:307-309`). Sure.
- `contact.rs:330-345`: `fuse` reads both anchor points and builds `line_between` by hand, where `mekr_chord` is that sugar. Likely.
- `contact.rs:305-315`: the doc justifies the bridge by "a ring cannot move between shells", but two of the three uses are same-shell (each contact's second end, and the cap-ring site), where `ring_move` would do. One path for all is defensible; the doc does not say so. Unsure.
- `contact.rs:311`: the chord is "in the plane between a vertex of each"; it is whichever vertex each loop is entered at, and it does cross other loops and the other cap. That it is harmless rests on nothing between `mekr` and `kemr` reading its interior, which nothing enforces. Unsure.
- `contact.rs:684-688`: both touches on rings falls silently to keeping `cap0`. I believe it cannot happen for interior-disjoint pieces, but nothing checks. Likely.
- Stale citations in filed rows: `a-kiss-inside-a-housing…` cites the pin at `:703` (it is `:694`); `a-seam-at-a-contacts-foot-refuses.md` cites `foot_refused` at `:506` and `:510` (defined `:506`, used `:529` and `:591`). Sure.
- The same shape likely recurs in the three sibling line-contact test files (copied helpers, dead ones); I did not sweep them for dead code.

## What I executed

- `cargo nextest run -p sweep --test all --ignore-default-filter`, wrapped in the build slot, private target, dev profile: both round-3 probe files (as `rr3a_probes.rs`, `rr3b_probes.rs`) and `rr4_probes.rs` (L1 to L11).
- The pin file once with the temporary print in `fuse`, reverted before the final runs.
- The 56-row regression set above.
- `python3 scripts/work.py lint`.

Reds in my probe files, none a product defect beyond the MINOR:
- `rr3b` p5, p7 and p9 fail their own string match on "BUILT solids=2" and on `Held`; p8 is the note above.
- `rr4_l8` and `rr4_l6` are red on the `Caps` finding.

A broad run matching `/ring/` pulled in unrelated slow rows; I stopped it by pid.