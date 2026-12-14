# PR 9159, first round: the assembler's correspondence pre-note (unblinded)

Written 2026-12-14 at about 11:10Z by the row assembler, which knows the arm and the R1/R2 labels, BEFORE any blind coding of `A.md` / `B.md` was run or read (no coder had been dispatched when this was committed). Kept as written.

## Bilateral headline (both raised it, at some severity)

1. **The arc-held resolution grows with the part's distance from the world origin** (`readback_length = |P|·speed_hi/speed_lo`): R1 M1 (MAJOR, DEMONSTRATED by a probe table, anchor 0 to 100 m off) / R2 MAJOR-1 (MAJOR, DEMONSTRATED on real `plane_cylinder_section`s, base against head). Both name `far_held` as passing only at the origin, and the module doc "the same wherever the part sits" as false.
2. **`READBACK_ROUNDINGS = 8` is a fitted charge a re-posing would remove**: R1 inside M1 (claim 7(b), likely) and Q6 / R2 MINOR-4 (likely; the tsv disposition misdescribes it) and S7. Severity: folded in a MAJOR / MINOR.
3. **The two rows moved to `BUILDS` are decided on their last bits**: R1 M2 (MAJOR, DEMONSTRATED: a 1e-6 relative change of t flips each verdict; the oracle given is not the decided quantity; the invariance row cannot fail) / R2 MINOR-3 (MINOR, DEMONSTRATED: ±1 ulp flips; mirror −d `SectionUnresolved` at x0 900 / −500) and S4. Severity diverges MAJOR / MINOR.
4. **"Nothing cancels beside the anchor at any phase" is false at the mirror t = −2θ₀**: R1 m1 (MINOR, DEMONSTRATED, 117 u at b/a 1e-3) / R2 MINOR-1 (MINOR, DEMONSTRATED, 372 at b/a 1e-3).
5. **Vertex-anchored `ConicPoly` bounds grow, undisclosed**: R1 m2 (MINOR, DEMONSTRATED, up to 2.14×) / R2 NOTE-1 (NOTE, DEMONSTRATED, up to 2.33×). Severity diverges MINOR / NOTE.
6. **The `Interval` anchor is wide where the hold engages (the step divides by c)**: R1 n2 (NOTE, likely, measured widths) / R2 MINOR-2 (MINOR, DEMONSTRATED), S6 and its brief correction to claim 6.
7. **Reach-dependent anchors give two statements of one locus**: R1 n5 (NOTE, executed: 1,628 of 2,028 not `same_content`, no wrong reading) / R2 NOTE-2 (NOTE, UNTESTED).
8. **The turn by the stored phase is spelled many times, and `Position` re-derives `semi_diameters`**: R1 Q1 (seven) / R2 S1 (five). Style / style.
9. **The transitional doors have no exit and are ungated**: R1 Q6 and n6 / R2 S3 and claim 9. Style / style.
10. **The general-phase readings are not pinned (mutants survive)**: R1 m3 (MINOR; 22 of 34 geom mutants survive, `Position::turned` and `readback_length` among them) / R2's mutant section (`turned` survives all 716 geom rows; readback → 0 survives the resolution rows), S4. MINOR / unlabelled result.

## Unilateral

- **R1 only:** m4 (fixtures that re-seam an arc-held ellipse lost what they varied; MINOR, BY-INSPECTION); n1 (`split_second`'s `rest` about an anchor at 1.6 of its bound, a base defect; NOTE, DEMONSTRATED); n3 (a pivot far past the section; NOTE); n4 (`half_angle_about` at 0.96 of `noise()`; NOTE); Q7 (`ConicPoly`'s general-phase arms dead); Q5 and Q4 (stale docs at about seven sites, `clippy.toml:29`, `join.rs:7252`); Q2; the taste note on `MajorFrame::phase`; `AXIAL` / `AXIAL_PAST` (claim 8); `seamed_near`'s stale doc (claim 4); the area bar's widening cause tested (claim 8).
- **R2 only:** MAJOR-2 (`Position::squared_distance` jets under-cover at general phases, 463 of 322,560 up to 1.54×; DEMONSTRATED by its own 50-digit oracle); NOTE-3 (`FocalImage` exercised only at θ₀ = 0; BY-INSPECTION); S2 (`semi_v − semi_u` twice); the `pose.rs` `frame_gap` re-spelling (in S1); `far_held` not the same arc as `far_centre` (in MAJOR-1); the census re-run (claim 9, OK).

## Contradictions I expect the coder to find

- **C1, the jets.** R1 claim 5 HOLDS (every jet ≤ 0.35 of its bound over 1,408 ellipses, b/a to 1e-3) against R2 MAJOR-2 (misses up to 1.54× at b/a 1e-3). Unblinded, I know the later outcome (not for the coder): exact parsing reads 0 misses; R2's oracle parsed printed doubles as decimals.
- **C2, the mirror branch's cost.** R1 m1 puts the mirror's resolution near the centre form's (59 against 64 u·a); R2 MAJOR-1 shows the mirror branch unresolved on the head at x0 = 0, tilt 1e-4, where the base resolved (the 2τ doubling). Possibly two quantities (miss scale against charge), possibly a real disagreement.
- **C3, claim 2's label.** "HOLDS for values; incomplete" against "PARTLY FALLS" on the same substance.

## Tally candidates (rule 6)

- R1: none. Both its MAJORs are bilateral (M1 with R2 MAJOR-1; M2 with R2 MINOR-3).
- R2: MAJOR-2 on the letter (unilateral, MAJOR, contract class, demonstrated by a measured value): **+0 R1 / +1 R2** on the letter. Judgement calls: it is contradicted by R1's executed oracle (C1), and if the measurement is the oracle's error it is no demonstrated defect: **+0 / +0**.
- Fair pair (6(e)): R1's review was interrupted by the account's weekly-limit outage about a minute in and resumed 9 h later in the same session; R2's start was held by the container cap and the same outage. On method (rule 4) the two were permitted the same; under 6(e)'s letter an outage-interrupted review takes the pair out of the tally. My call: recorded in full, excluded from the tally by 6(e)'s letter.
