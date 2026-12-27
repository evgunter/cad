# Design fork: what a limit on work counts (SCALAR)

- Statement: `briefs/fork-cap-unit/statement.md` on `scalar/briefs` at `8363bfbd554`.
- Dispatched 2026-12-27, about 07:00Z.
- Draws from `/dev/urandom`: arm byte 41 (below 86, so three designers); label byte 151
  (mod 3 = 1, so Fable is B).
- Mapping: A = Opus, B = Fable, C = Opus. Exact versions as the harness reports them, with
  each designer's token count, follow with the reports.
- First reports in by 07:05Z, in `reports/round-1-*.md`, copied to `briefs/fork-cap-unit/`
  on `scalar/briefs`. None saw another's.

| | A | B | C |
|---|---|---|---|
| Recommends | one amount an operation, in arithmetic; the caps it replaces go | one meter; allowances nest; an operation has one, few questions their own | one unit; one equal cap for each question an operation asks; no total |
| PR 11000's question 1 | no, share | no, share | yes, each its own |
| Confidence | likely | likely on the unit, unsure how many keep their own | likely |
| Rejected the framing | in part: many caps are tries, and belong to no question | in part: with one unit, own or shared is one mechanism | in part: many caps are tries or constructions |
| Changes ratified text | yes, `[failure]`, `[tolerance.measure]` | yes, the same two | yes, the same two |
| Tokens, first report | 243,357 | see below | 208,742 |
