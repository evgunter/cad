---
id: four-ball-and-cylinder-unions-stop-uncertified-on-the-gate-so-the-seam-region-door-rows-go-red
kind: issue
title: Four ball and cylinder unions stop EmbeddingUncertified on the gate, so four seam-region door tests go red there
status: open
opened: 2026-12-23
priority: P1
cost: M
refs: [two-curved-faces-stuck-together-at-a-junction-of-their-section-are-refused-at-the-root-with-no-lens, two-lunes-of-one-balls-sphere-sharing-meridians-and-a-pole-spend-the-pair-budget]
---

## Finding

On `embedgate/gate` (`9053a00a6d`) at default ε, four tests of
`crates/sweep/tests/the_door_reads_seam_regions_as_tier_3_does.rs` are
red (run 51162980992), and stay red with PR 9479 and the record key of
PR 9774 on top (run 51168168544). Neither change reaches them. They
block the gate's landing.

Each fails its pin of where the ball × cylinder booleans stop (line
505): a union that main finishes now stops at `ResultInvalid`,
`NotFinished`, `EmbeddingUncertified`, refusal `Uncertified`.

| test, `the_door_names_the_flipped_face_tier_3_names_…` | union | pair | shared edge |
|---|---|---|---|
| `against_the_rod` | `unit u rod` | `2v1`/`3v3` | `9v1` |
| `against_the_stub` | `unit u stub` | `2v1`/`4v3` | `9v1` |
| `the_unit_ball_against_the_turned_rod` | `unit u rodx` | `2v1`/`4v3` | `7v1` |
| `the_tilted_ball_against_the_turned_rod` | `tilt u rodx` | `2v1`/`3v3` | `3v5` |

The test's message cuts the refusal off before its arm, so which reading
declines is not known.

## A lead, not traced

`two-curved-faces-stuck-together-at-a-junction-…` (EMBED, closed by PR
9827 on 2026-12-23, after the gate branch above) reads a sphere against a
*revolved* rod. It notes that an *extruded* rod does not reach that case:
its wall is two faces, each sharing one half of the section, so its pairs
refuse at the one-shared straight angle. These pairs share one edge too.

## Asked

Re-read the four on a gate branch that holds PR 9827. For those still
red, print the whole refusal and name the reading that declines. EMBED
works on section edges, so agree with it whose the fix is.
