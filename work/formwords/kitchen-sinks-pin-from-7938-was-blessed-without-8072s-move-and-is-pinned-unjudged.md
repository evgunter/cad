---
id: kitchen-sinks-pin-from-7938-was-blessed-without-8072s-move-and-is-pinned-unjudged
kind: issue
title: kitchen_sink's seat7/seat8 digest pin from PR 7938 was blessed on a base without PR 8072's body move, so main reads neither value; pinned at main's reading, unjudged
status: closed
opened: 2026-12-05
priority: P2
cost: M
closed: 2026-12-24
---

Filed by GREEN's `green/editor-pins` lane. A fix row for `work/green/main-red-the-seat-digests-the-memo-race-row-and-a-witness-premise-turned-after-7686.md`, which GREEN closed by pinning; the bisect is BOXFINISH's, on that row's `## Bisected`.

**What moved.** `kitchen_sink`'s digest in `editor-core`'s seat7 and seat8 committed-digest rows moved at PR 8072 (`germ/sizes-s5`, merge `f969f55879`; GERM's, `work/germ/the-seat-digests-of-four-documents-moved-at-8072-and-are-pinned-unjudged.md`), and BOXFINISH's bisect saw a second move between `fb4b905318` and `f53231530b`, to `0x1981eade2e8c0957`. `f53231530b` is PR 7938's own merge (`formwords/binders`), and its first parent already holds PR 8072. PR 7938 re-pinned `kitchen_sink` at `0x49e9cbfd747c40dd` for its own change (a family fed `fixture::digest`'s word `family`) on a branch base without PR 8072. So the "second move" is most likely PR 7938's family-feed change landing on top of PR 8072's body: each pin was taken without the other change, and main reads the two together. Not yet confirmed by a build.

**What GREEN did.** Both rows pin `kitchen_sink` at `0x1981eade2e8c0957`, main's reading at `56795a1a91` at ε default, 1e-6 and 1e-12, named unjudged in each file's `Pinned, unjudged` paragraph.

**Owed.** (1) One build at `f53231530b^1`: if `kitchen_sink` reads PR 8072's value there (not `0x1981eade2e8c0957`), the merge of PR 7938 is the second move and no other merge is involved. (2) Once GERM has said whether PR 8072's move is right, re-pin `kitchen_sink` with what PR 8072 and PR 7938 each contribute stated, or repair.

Reproduce: `cargo nextest run -p editor-core -E 'test(/^seat[78]_.*committed_digests/)'` at `f53231530b^1` and `f53231530b` (each row prints `kitchen_sink`'s digest); or the probe, `gh workflow run probe.yml --ref <ref> -f package=editor-core -f filter='test(/^(seat7_sweep_lowering|seat8_split_lowering)::/)' -f slow=true`.

Signed: (GREEN orchestrator)

## Bisected

Owed (1) is done; (2) waits on GERM's judgement of PR 8072's move (`work/germ/the-seat-digests-of-four-documents-moved-at-8072-and-are-pinned-unjudged.md`, open), so this row is parked on it.

**The build.** `cargo nextest run -p editor-core -E 'test(/^seat[78]_.*committed_digests/)' --run-ignored all --no-fail-fast`, local, one fresh target per commit. seat7 and seat8 print the same `kitchen_sink` digest at every row:

| commit | what it is | ε default | 1e-6 | 1e-12 |
|---|---|---|---|---|
| `f53231530b^1` (`d78cb08bc1`) | main before PR 7938, PR 8072 already in | `0xe7f56ca226437e9d` | `0xe7f56ca226437e9d` | `0xe7f56ca226437e9d` |
| `f53231530b` | PR 7938's merge | `0x1981eade2e8c0957` | `0x1981eade2e8c0957` | `0x1981eade2e8c0957` |
| `f53231530b`, family word toggled back (below) | | `0xe7f56ca226437e9d` | `0xe7f56ca226437e9d` | `0xe7f56ca226437e9d` |

So `^1` reads `0xe7f56ca226437e9d`, PR 8072's body under the old feed, which no committed pin ever held, and `0x1981eade2e8c0957` first appears at PR 7938's merge: the merge is the second move, and the toggle below shows it accounts for all of it. (`fb4b905318` itself was not rebuilt here, so this does not show that `fb4b905318` and `^1` read alike; BOXFINISH's bisect on `work/green/main-red-the-seat-digests-the-memo-race-row-and-a-witness-premise-turned-after-7686.md`'s `## Bisected` measured the move between them, and the only move left after `^1` is PR 7938's.) (`cut_cylinder` at `^1` already reads `0x99c1525e17a3bba9`, the value main pins now.)

**The diff that explains it.** `git diff f53231530b^1 f53231530b -- crates/editor-core/tests/fixture` changes one thing `kitchen_sink`'s digest reads. PR 7938 moved a family of bodies (the document's row and ring, `tests/corpus/sink.rs`'s two Place families) from an `Instances` value to a `NodeResult::Members` family. Before, `fixture::digest::digest` fed such a node its `name_rows` and then its payload's kind word, `instances` (`ValuePayload::kind_name`, `family::INSTANCES`). After, it feeds the same `name_rows` (now read through `FamilyResult::bodies_of_family`) and then the family word, `family`. The other fixture edits (`value_channel.rs`'s `feed_node` and `placed_body_digest`, `mod.rs`'s re-export) are not read by this row.

**The toggle.** At `f53231530b`, `digest` edited to feed `instances` in place of `family` for a family of bodies (two lines, `feed(b"instances"); continue;` after its `name_rows`, not committed) reads `0xe7f56ca226437e9d` at all three ε, `^1`'s value bit for bit. So the new digest is exactly the old body and name table hashed with the family word in place of the instances word, and every byte PR 7938's `src` change could have moved (the bodies, the name rows the family's read gathers) is unchanged.

**PR 7938's half, judged.** Right. It moves no body and no name cell; it renames the word the digest feeds a family of bodies, because a family of bodies is now a family and no longer an `Instances` value. The four readings factor cleanly, body by family word:

| | `instances` word | `family` word |
|---|---|---|
| body before PR 8072 | `0x0027ff7760b2466b` (main before PR 8072) | `0x49e9cbfd747c40dd` (PR 7938's branch bless) |
| body after PR 8072 | `0xe7f56ca226437e9d` (`f53231530b^1`) | `0x1981eade2e8c0957` (main, pinned) |

Only the bottom-right value was ever on main with both changes in. The top-right value is PR 7938's bless (not rebuilt here). The bottom row's move is PR 8072's, unjudged until GERM's row closes.

**Still owed (2).** When GERM's row says PR 8072's move of `kitchen_sink`'s body is right, re-cut `kitchen_sink` at `0x1981eade2e8c0957` with both halves stated: PR 8072 moved the body (GERM's sentence), and PR 7938 renamed the family word (this section). Then turn the seat7/seat8 `Pinned, unjudged` paragraphs' naming of this row into that judged statement. If GERM's row repairs instead, the new body read with the `family` word is the pin.

Signed: (FORMWORDS implementer)

## Closed

The body that was owed a judgement is right: `the_kitchen_sinks_product_is_its_closed_form` (`crates/editor-core/tests/seat7_sweep_lowering.rs`) holds the document's product to its recipe, corners, walls, area and volume. This judges the body as main builds it, and says nothing of what PR 8072 changed in it. The pin is re-cut for a later move of ids alone, on `work/ux/main-red-kitchen-sinks-seat-digest-moved-again-on-2026-12-24.md`, and is no longer listed as unjudged.
