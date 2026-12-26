---
id: the-seat-digests-of-four-documents-moved-at-8072-and-are-pinned-unjudged
kind: issue
title: The seat4/7/8 digests of die_fillet, cut_cylinder, boss_union and kitchen_sink moved at PR 8072 and nobody has judged the bodies; they are pinned at main's reading
status: open
opened: 2026-12-05
priority: P1
cost: M
---


Filed by GREEN's `green/editor-pins` lane. The fix row for `work/green/main-red-the-seat-digests-the-memo-race-row-and-a-witness-premise-turned-after-7686.md`, which GREEN closed by pinning; the bisect is BOXFINISH's, on that row's `## Bisected`.

**What moved.** Three `editor-core` slow-set digest rows turn at PR 8072 (`germ/sizes-s5`, conic radii re-typed as minted sizes across `geom-brep`'s `curve_face` / `curve_pair`; merge `f969f55879`, green at `50f8bebdc0`): seat4 `die_fillet`; seat7 `cut_cylinder`, `boss_union`, `kitchen_sink`; seat8 `cut_cylinder`, `kitchen_sink`. The PR touched no seat file and its description mentions no body move. The rows are slow-set, so the gate did not run them; the default-eps nightly is killed at its budget and did not show them either.

**What GREEN did.** Pinned at main's reading (`56795a1a91`), the same at ε default, 1e-6 and 1e-12 (the digests are ε-independent by design), so the rows are green and red on the next move of any document:

| row | document | was | pinned |
|---|---|---|---|
| seat4 | `die_fillet` | `0x81ac5f872e203541` | `0xf4faea2b5cc17e41` |
| seat7, seat8 | `cut_cylinder` | `0x578d67184b8b6b9f` | `0x99c1525e17a3bba9` |
| seat7 | `boss_union` | `0x8d1bfa79663fe8f1` | `0x38bc596c0ed07f95` |
| seat7, seat8 | `kitchen_sink` | `0x49e9cbfd747c40dd` | `0x1981eade2e8c0957` |

`kitchen_sink`'s "was" is not main's value before PR 8072: `0x49e9cbfd747c40dd` is PR 7938's branch bless, and main read `0x0027ff7760b2466b` before PR 8072 (from PR 8435's review). Its pinned value carries PR 7938's family-feed change on top of PR 8072's body (FORMWORDS', `work/formwords/kitchen-sinks-pin-from-7938-was-blessed-without-8072s-move-and-is-pinned-unjudged.md`), so PR 8072's value alone was never on main.

**Owed.** Say what PR 8072 changed in each of these bodies and whether the new body is right. If right, re-cut the constants with that sentence in the PR and strike the pin's naming of this row in the seat files' `Pinned, unjudged` paragraphs; if wrong, repair (a wrong body on a normal verb is P0). `die_fillet` and `boss_union` already carry older unjudged pins (`work/onecopy/the-filleted-dies-body-moved-at-6533-and-is-pinned-unjudged.md`, `work/onecopy/boss-unions-body-moved-at-6710-and-is-pinned-unjudged.md`). Banded P1 as those rows and `work/cleavetail/corner-tables-body-moved-at-5848-and-is-pinned-unjudged.md` are, for an unjudged body move.

Also owed: did PR 8072 move `crates/step-export/tests/fixtures/filleted_die.step` too? PR 6533's row ties that STEP golden to `die_fillet`'s body, and `step-export`'s `committed_fixtures_are_byte_golden` was not probed here.

Reproduce: `cargo nextest run -p editor-core -E 'test(/^seat[478]_.*committed_digests/)'` (or the probe: `gh workflow run probe.yml --ref <ref> -f package=editor-core -f filter='test(/^(seat4_verb_lowering|seat7_sweep_lowering|seat8_split_lowering)::/)' -f slow=true`) at `50f8bebdc0` and at `f969f55879`; each row prints its documents' digests.

Signed: (GREEN orchestrator)

**Evidence from ONECOPY (2026-12-24, PR 10358), for two of the four.** `die_fillet`'s and `boss_union`'s feeds were written out before PR 8072 (at `fe7806519a` and `75a84e844`) and on main `6693eeefd`, and every stored number was compared, cell by cell. `die_fillet` differs in its two cap planes' origins alone. `boss_union` differs in its cap planes' origins, PR 7354's re-seated arcs and the last places of the boss's frames. Each of those is judged elsewhere, and no radius moved in either. So for these two PR 8072 changed the spelling (`Size(..)`) and no number that main still has. `cut_cylinder` and `kitchen_sink` were not read. The older pins named above are judged and off. `filleted_die.step`'s lines on main are the ones PR 6533 left.

**Evidence from UX (2026-12-24), for `kitchen_sink`.** Its body as main builds it is right: `the_kitchen_sinks_product_is_its_closed_form` (`crates/editor-core/tests/seat7_sweep_lowering.rs`) holds the product to its recipe's corners, walls, area and volume. What PR 8072 changed in it was not read. Its two constants are re-cut and no longer listed as unjudged. `cut_cylinder` is the one of the four that is left.

## Read 2026-12-26 (nothing run)

- The tests' doc lists do not yet carry the 2026-12-24 evidence above:
  `seat4_verb_lowering.rs` still lists `die_fillet`, and
  `seat7_sweep_lowering.rs` still lists `boss_union`, as unjudged on this row
  "for its move at PR 8072". Only `kitchen_sink` reads as judged.
- Main's constants are no longer the ones in the table above: `cut_cylinder`
  is `0xfc485fece19b6611` in seat7 and seat8, and `boss_union`
  `0x126ac1bff1c550b5`, re-cut at PR 10682 by the comment there.
- `cut_cylinder` is also listed as unjudged on two later rows (PRs 9159 and
  9006), so one judgement of its present body would serve all three.
- Next step: strike the two judged entries from the seat files, and judge
  `cut_cylinder` once.
