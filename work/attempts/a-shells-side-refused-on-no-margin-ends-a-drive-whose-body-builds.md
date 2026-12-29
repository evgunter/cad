---
id: a-shells-side-refused-on-no-margin-ends-a-drive-whose-body-builds
kind: issue
title: Which side a section loop's regions lie on is refused on no margin where a witness's rays run out, and the drive says that the body does not build
status: open
opened: 2026-12-29
priority: P2
cost: M
---

**A turned tank with a slight taper, cut in half through its axis, builds and passes
tier 3, and a drive of it says that its witness does not build**: "a reading that it
rests on stopped at a limit, with no answer and no margin". Found by PR 12244's lane,
in a search of main for the fault that PR's review found at `link::place`.

**Where.** `crates/topo/src/boolean/shell_witness.rs`, `complex_side`, asked by
`boolean/join.rs`'s role read (`resolve_roles_geometric`). The question
(`ShellWitnessRead::Side`) is refused with no margin, so the reader door writes
`DoorRead::Unanswered`. `complex_side` hands the refusal back as
`Against::Undecided`, the role read goes on to its next reading and answers, and the
word stays on the node. The drive refuses on it at the witness
(`editor_core::drive`, `OpenQuestion::ends_the_drive`). It is one question since
a42ee4ac02 (2026-12-25), and the word is there since that merged.

**The drives**, at ε = 1e-9, on main as merged in 566846f88e with a print at the door.
Each body is turned about `y`, and is met by, or loses, a block with a face through
the axis, whose far side is free by ±1e-9, 1e-6 and 1e-3.

| Body | radius, taper, height | Drives | As main reads them |
|---|---|---|---|
| tank | 10, 1e-4, 10 | 6 | refused before any leaf |
| tube | 1, 1e-5, 10 | 6 | refused before any leaf |
| cone | 1, 0.3, 2 | 6 | one leaf certified |

The first two are `a_slender_cone_halved_through_its_axis`'s bodies.

**With the word left out**, by a switch that is not committed, one leaf allowed:

| Drive | Leaf |
|---|---|
| tube met, ±1e-9 and ±1e-3; tank less ±1e-9 and ±1e-6; tank met ±1e-6 | the witness passes, the leaf is left undecided |

What leaves it open, in the two drives where it was named (tube met ±1e-9, tank less
±1e-6), is `geom_brep::EnvelopeRead::Envelope`, four times: an enclosure from 0 to
2.3e-8 or 2.5e-8, past the band's far edge at 1e-8. The numbers are the same at both
widths, so they are no work of the box. That they come of the apex, 1,000 km off, is a
guess. Drives with up to six leaves were stopped with no result.

**So no certificate is known to be lost.** What is wrong is the answer: the witness
builds. It is P1 if a drive is found that certifies with the word left out.

**What the refusal is.** At the witness and over the box alike, eight witnesses lie on
the other body's boundary, one is in band, and what the ladder keeps is
`PointInSolidError::RayExhausted`: every ray of a point grazed.

**The cure is not only `AttemptEnd::Decided`** (what `link::place` ends on where every
member is refused alike). A box can run out of rays by its width, where a member would
have read by one, and then the word is owed. The site has to say which it was, as
`link`'s `Unsettled::lost_over_a_box` does.

**The rest of that search**, at ε = 1e-9 and over what the drives reach: of 549 drives
of `editor-core`'s suite none has a question that ends on no margin (45 of its tests, all
of the slow list, failed or were cut off at two minutes, and what they would have driven
after that is not in the count). In `sweep`'s fast set two more end so. Two rods, one
turned by 1e-6 or 1e-8 (`two_rods_one_tilted_union`), leave a meeting of two edges
(`geom_brep::curve_pair::meet`) so, and all eight unions are refused in any case.
`OffsetNappeRead::GroupNappe` does in rows that ask for a refusal. By reading alone, three more
sites have a caller that goes past such a refusal: `boolean/overlap.rs` `any_corner_meets`,
`boolean/slit.rs` `pieces_hold` and `stands.rs` `insides_at`. No drive reached one.

**Done** when the drives above are refused, if at all, for what their leaf leaves open.
