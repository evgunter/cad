---
id: code-citations-of-work-rows-go-stale-when-rows-close-or-move
kind: issue
title: a third of the work/ row citations in code name a row that has closed, moved or gone, and only pin citations are checked
status: open
opened: 2026-10-30
priority: P3
cost: E
---


## What

Found by GREEN while writing `scripts/gates/pin-cites-an-open-row.sh`,
which checks only the citations a pinned or disabled red makes. A survey
of every `work/<program>/<id>` path in `*.rs` under `crates/`, `demos/`,
`tools/`, `interval-transcendentals/` and in `.github/workflows/*.yml`
(main at `7a63a39bcc`, grep `work/[a-z0-9-]+/[A-Za-z0-9_.-]*[A-Za-z0-9]`)
resolved 1114 citations:

- 682 name an open (or otherwise not closed) row at the cited path;
- 177 name a row that is closed;
- 188 name an id that now lives under another program;
- 67 name an id that exists nowhere under `work/`, most of them rows of
  programs whose directories were deleted on close.

Not every one is a defect: a closed row cited as the record of how a
behaviour came to be is history, and history is allowed to cite what is
done. But a citation that tells a reader where an open question lives
(`geom-core/src/k_stats.rs`'s module doc: "`topo`'s contact ladder does
not yet (`work/contacthold/contact-verify-logs-a-second-order-escalation-its-outcome-overruled.md`)",
a closed row) sends them to an answer that is not there, and a moved
row's old path is a dead link however it is read.

## Owed

Decide which citations a check should hold (a pin's owner is held by
the gate above; a "does not yet" or "until … closes" clause is the next
candidate), and re-point or retire the moved and missing ones, which
need no judgement: a moved id's new path is the file of that name
elsewhere under `work/`.

## Merged from `dead-work-citations-from-shipped-code-and-docs` (2026-12-24)

Opened 2026-09-13; its body keeps the per-program lists of dead
citations. What it adds:

- **Two shapes of fix, which compose.** A gate that a cited `work/` path
  resolves; or a convention that shipped prose states the reading (and a
  commit where provenance matters) and not the path. `memories/docs-ledger.md`
  now says the second: permanent docs ideally cite no process doc.
- **A citation dies when its row moves**, not only when its program
  closes, and rows move more often. The new home differs row by row, so no
  pattern rewrites them.
- **`tools/` is outside the workspace**, so a workspace test does not see
  its citations. Thirteen were found there, one inside an assertion string.
- `docs/` cites closed rows too (`docs/DESIGN-FORK-LOG.md` among them), as
  history, which is allowed.

## Left after the 2026-12-26 pass

That pass re-pointed 47 citations of moved rows, in 41 files under
`crates/`, `demos/` and `scripts/`. Five of the 47 name a row that is
closed as well as moved: their path resolves now, and whether they should
cite it was not judged. A count after it, over the `*.rs`, `*.py` and
`*.toml` files of `crates/`, `demos/` and `tools/`, whole paths on one
line only: 1630 name a row that is not closed, 399 a closed row, 88 an id
that is nowhere under `work/`, and 12 a moved row. Still owed:

- **The 12 moved ones.** Eleven are in files that other open branches were
  editing: `m10_4_stackup_interval.rs`, `test_north_star.py`,
  `topo/src/{chord_join,validate}.rs`, `topo/src/injective.rs` (three), and
  `viewer/src/{blend,combine,nodes,session/select}.rs`. The twelfth is
  inside an assertion's message, in `m10_9_r2_probes_interval.rs`. One more
  is in a gate's data, `scripts/gates/unread-carrier-use.counts:9`.
- **The 88 missing and the 399 closed**, which need reading one by one.
- **The decision above**: which citations a check holds. Without one, moved
  paths collect again.
