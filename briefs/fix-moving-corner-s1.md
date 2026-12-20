# Fix pass: the corner read on its own edge (PR 9666)

You are the implementer of a fix pass. Read `CLAUDE.md`,
`docs/prompts/implementer-discipline.md` in full, then PR 9666 (body
and comments, via `gh api` REST only) and its two reviews, verbatim on
the branch `analysis/second-reviewer/embed-moving-corner-s1`:
`analysis/second-reviewer/embed/PR-moving-corner-s1/R1-report.md` and
`R2-report.md`. The reviewers' probes are on
`embed/moving-corner-s1-review-96935b` (9beeb56fd3, R1) and
`embed/moving-corner-s1-review-e8c8dc` (07ac418c97, R2): take what you
need from them, do not merge them.

Work on `embed/moving-corner-order-zero` (PR 9666; head 0656133266c,
main merged in). Merge-only, never rewrite history. Commit with no
`Co-Authored-By` trailer and name no model. Do not open a PR. Another
lane builds part 2 stacked on this branch (`embed/moving-corner-anchored`);
keep this branch to the fixes below.

## Taken (all must land)

1. **Pin the read through its production wiring** (R1 M1, R2 MINOR-3).
   Rows that reach `corner_on_its_edge` through `present_plane` →
   `planes_through` → `sign_on`, with `on_plane` set by check 5
   (`read_edge_incidence`) and carried by `Facts::of`, not typed in.
   Start from R1's `review_the_corner_names_the_edge_its_origin_is_the_end_of`
   and `review_the_read_is_reached_through_the_presentation`. Each of
   these mutants must go red on a committed row: `corner_edge(e1)`
   naming `e2` at its three sites; `on_plane` taken true at
   presentation; `on_plane` kept true at check 5 for every arm;
   `Facts::of` dropping `on_plane`; the chain-of-lines arm keeping the
   mint. Where the existing 7 rows type check 5's answer by hand, have
   them call check 5 where a fixture allows it.
2. **Pin the two gate conditions** (R1 m1, R2 MINOR-1, MINOR-2): a
   corner that is not the origin is read by value only; the frame
   slack is read over `|n|`, with a row whose `|n|` is well below 1
   (production's range) so dropping the division under-reads and goes
   red.
3. **Tie the claim to the plane it vouches for** (R2 MINOR-6, R1 N3
   and style). Today `BuiltThrough` rides `On` and `sign_on` takes `ψ`
   and `On` apart, so any pairing compiles. Make the minted plane and
   its claim one value that cannot be split or re-paired (and so that
   `..on` cannot move the claim), so the reader takes the claim only
   from the ψ it reads. Show it: the pairing R2 built in row (b) no
   longer compiles, or reads by value. Part 2 will mint a second kind
   of anchored plane; shape it so that is a second constructor, not a
   second mechanism.
4. **One spelling of the line** (both, style): `line_of` and
   `through_one_line::plane` each form the line's mid-span point and
   direction; have one source, and `about` read it.
5. **`Tier3Facts::on_plane`** (R1 m3, R2 MINOR-5): keep it for line
   edges only (the reader gates on `Curve3::Line`), and make the field
   doc, the accessor, `rest_facts`' module header (a fifth kept fact)
   and validate.rs's comment say the same: decided within ε by check 5.
   Spell the level "within ε" wherever the fact is described (not
   "within the band"). Deduplicate `keep_on_plane` with `keep_singular`
   (one generic keep).
6. **Docs that still say value only** (R1 m2): injective.rs's module
   section (≈225–246) and the arm comment (≈19618), plus the sites
   that cite that section. The read's doc and the rows file's header
   say "three parts" if three are listed.
7. **`corner_edge` only where it can be read** (both, style): set it
   only on pieces whose zero can be a `Zero::Point`, or make the doc
   say what it is on the others; and carry "the map's origin is e1's
   end" by the construction rather than by three literals if that is
   direct. If `Presented.corner` and `corner_edge` read as one thing,
   rename one.
8. **Rows' own claims** (both, style): drop the redundant `1e-15`
   clause or make it the assertion its "Red if" names.
9. **The DESIGN means sentence** (`[topology.tiers]` order zero, the
   sentence this PR extended): state the origin condition, and
   shorten it to the means in principle-first form; no status words.
10. **Filings**: in the budget row, say the harness behind its table
    is not committed (or commit it) and drop the stated cause where
    only the refusing reading was counted; in the `where_it_meets`
    row, mark "2^50" as an estimate and name the body-level Sym row
    owed once it clears (R2 NOTE-2). `absorb`/`grafted_into`: make
    `grafted_into` destructure the facts so a new fact cannot be
    dropped silently.

## Argued down (do not do)

- The frame-slack part guarding a type-orthonormal frame (R1 style):
  part 2's step 0 counts those refusals and decides it there.
- The 100+ `corner_edge: None` / `built: None` literals (both, style):
  if item 3 removes `built` from `On`, most go with it; otherwise leave.
- The work row carrying a fix design (R1 style): rows may.

## Checks before you report

`scripts/run-gates.sh`; clippy `-D warnings` (topo all-targets with all
features, the lib, the lib with all features); the rustdoc step, which
the gates do not run:
`RUSTDOCFLAGS="-D warnings -A rustdoc::private_intra_doc_links" cargo doc --no-deps --document-private-items -p topo --all-features`;
topo's fast set; the slow rows this diff touches; `python3 scripts/work.py lint`.
List each mutant and the row that goes red.

## Report

Push, then send the orchestrator (`session_018u3gVFQSECnnYvnvggrF2a`,
`send_message` of the `claude-code-remote` MCP server) a report whose
first line is `9666 FIX PASS <head>`: per item, what changed and where;
the mutant table; lines changed; checks run with counts; anything not
done and why.
