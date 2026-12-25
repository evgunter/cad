---
id: a-sector-direction-read-off-a-needles-short-run-carries-its-rounding-over-1-w
kind: issue
title: A needle channel turned off the axes refuses the reduction's sector question at ε 1e-9, its direction 4.7e-9 rad off its edge, from a source not yet located
status: closed
opened: 2026-10-25
closed: 2026-12-25
priority: P2
cost: M
---


Found by FLUSH's needle-cavity lane (`flush/needle-cavity-section-loop`,
2026-10-25) while pinning
`a-needle-cavity-refuses-at-the-joins-section-loop-before-any-read`.

**What happens.** The needle channel of
`shell_role_reader::a_needle_cavity_builds_at_every_definite_width_and_holds_it_as_a_void`:
the brick `(−1,2)³ ∖ slab (0,1)×(0.5,0.8)×(0.5,0.5+w)`, then `∪` the
fill `(0,1)×(0.5+w,0.8)×(0.5,0.5+w)`, and the bar alone (`slab ∖ fill`,
`slab ∩ (brick ∖ fill)`). Turned about `(1, 2, 3)` by 1.1 rad, at
ε 1e-9, every one of the three refuses `Escalated` on
`Coincidence(Sectors, _)` from w = 12ε up (12, 15, 21, 30ε). The
predicate is `bool_sector_within` (`boolean/sectors.rs`
`within_signs`), and `bool_sector_coplanar` at 12ε. The same
operands build axis-aligned at every width, and turned at ε 1e-6.
The union also refuses the same way at 10.5–21ε when its axis-aligned
operands are moved by `transform_rigid` rather than built with their
corners turned (it builds at 30ε). So fitting the planes from corners
is not the cause.

**Measured** (15ε, turned, the `within_signs` call that refuses).
The sector is the fill's floor at its corner: `start` is −x, `end` is
+y and `normal` is −z, all turned and exact to rounding, with
`arm = 0.3 − w`. The direction read against it lies within
4.7e-9 rad of −y rather than within rounding of it: `c2 = 4.7e-9`,
levered to 1.41e-9 at the arm. Across the widths the margins are 1.4,
1.7, −1.0 and −1.4e-9 (moved pose, 10.5–21ε). They do not follow `1/w`
across the widths. They are absent where the coordinates are exact,
and they fall away at ε 1e-6, where w is 1000× wider. Their size,
about `u·|p|/w ≈ 7e-9` rad held at a 0.3 arm, is that of a direction
read off a run w long, but that is a hypothesis. This
lane did not locate where that direction is minted (`insert::germ_dir`'s
`n_a × n_b` reads two face normals, which are exact here; a pierce or
section direction off two points w apart is the likelier source).

**Why it is owed.** The pair this reads is not in band: the direction
is along the fill's own edge, and the axis-aligned pose builds. If the
direction is read off a run w long, [verdicts] makes it a defect: "a
formula whose error is amplified by a vanishing quantity … is a
defect, re-posed or certified, never covered by K".

**What is owed.** Find the direction's source. Re-pose it, either read
off the long run it lies along or levered at the reach it was read
over. Then flip the turned ε 1e-9 rows of the pin above from refusing
to building.

## Moved by PR 6053 (2026-10-30)

PR 6053 reads a direction's side of a bound at the shorter of the two's
own reaches rather than at the sector's arm. On its head,
`crates/topo/tests/shell_role_reader.rs`
`a_needle_cavity_builds_at_every_definite_width_and_holds_it_as_a_void`
at ε 1e-9 builds every run but the turned 12ε channel's five, which
still refuse `bool_sector_coplanar`. On main, the turned channel from
12ε up and the moved channel below 30ε refused `bool_sector_within` or
`bool_sector_coplanar`. The turned leaning channel
(`a_needle_channel_whose_fill_face_leans_reads_its_side_off_its_seam`)
builds at ε 1e-9 too. Every run that builds is held to the rows'
checks (tier 3′, volume, corners).

Moved from GERMCERT to GERM on 2026-11-02, by `git mv`, when GERMCERT merged into GERM: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so GERM, GERMCERT, ROOTS and APEX came in under one budget.

## `bool_sector_coplanar` retired (SEAL PR 6693, 2026-11-10)

SEAL's `a-corner-reads-only-its-own-sectors` deletes `bool_sector_coplanar`. A flat sector of a pair the glue door did not glue refuses on its steeper bound's tie (`Coincide::CornerBound`). The turned 12ε rows that refused on it would now refuse there or on `bool_sector_within`, and the pin's expected arm says so (`shell_role_reader.rs` `channel_rows`). On that head the turned 12ε union meets FLUSH's main red first (`Containment` at `bool_contact_vertex`), so which of the two it reaches is not observed.

## The turned 12ε channel's unglued end faces (FLUSH, `flush/needle-12eps`, 2026-11-10)

Measured at `067bb6e8` with the FLUSH red fixed
(`work/flush/main-red-a-needle-cavity-12eps-channel-escalates-at-bool-contact-vertex.md`).
- **Every run of the pin builds at ε 1e-9 but the turned 12ε channel's five.** That includes the moved channel below 30ε. Nothing here refuses `bool_sector_within` any more.
- **The five refuse at their corner.** Each refuses `Coincidence(CornerCrossing)` at `bool_faces_parallel`, a Zero rejected (`9.48e-17` levered at the corner's arm).
- **Why that pair is unglued.** The glue door reads the slab's and the fill's end faces (`x = 1`, 0.3 × w) on the carrier ladder's parallel rung, `bool_plane_parallel`. That read is in band, at `1.19e-9` and `1.06e-9` against zero `1e-9`, so the door leaves the pair unglued, and the corner refuses it as SEAL's corner suite does.
- **Rounding decides it.** At 10.5 and 15ε turned, and in every aligned and moved pose, the same pair reads Zero and glues. Both carriers are fitted from corners `w` apart in one direction, so their normals carry rounding near `u·|p|/w`, about `1e-8` rad. That is this row's hypothesis, on the carriers rather than a sector direction.
- **The moved pose now builds at every width.** This row's "fitting the planes from corners is not the cause" was read while the moved channel still refused. On this head, the one refusal left is in the fitted pose.

## Closed (2026-12-25): the last refusal builds

The one refusal left was the turned 12ε channel's five runs at ε 1e-9, their
end faces left unglued because the carriers' parallel rung read their
normals' rounding, about `u·|p|/w`, in band. The face-pair door now asks how
far each face stands from the other's carrier over the face itself
(`topo::boolean::seated_pair_decided`), and over a face `w` across that
rounding moves nothing by more than about `u·|p|`. So the source this row
asks for is the carriers fitted from corners `w` apart, which this door no
longer reads past the faces' own reach.

Every run of the pin builds at ε 1e-9: five operations at five widths (10.5,
12, 15, 21 and 30ε) in three poses, each held to tier 3′, its volume and its
corners. Each built body was also cut in half across the channel, once, off
the suite: the 75 results pass tiers 3 and 3′, their volumes within 1% of the
half channel's.
