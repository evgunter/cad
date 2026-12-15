# EMBEDCHART land: a straight corner one line only to a rounding (S3, general)

Row: `work/embedchart/a-straight-corner-of-two-stored-lines-one-only-to-a-rounding-is-read-as-two-pieces.md` (P1, blocks 3 of EMBEDGATE's witnesses). Read it whole. Then read designer 1's report, `git show origin/embedchart/design-straight-rounding-1:notes/design-straight-rounding-1.md`. Designer 2 converged on it.

Read `docs/prompts/implementer.md` (it binds you), `CLAUDE.md` and `work/embedchart/program.md`.

## The reading (decided; no [ev])
S3 general, notch_apart's rule made general, in `first_order` (`crates/topo/src/injective.rs`):
- keep a corner's two pieces whatever its angle;
- part the on-edge piece against the partner's own presentation (`pieces_parted`), as today;
- part the off-edge piece (zero Point(V)) from every piece of the partner re-presented against {V}, by a plane through V alone (`planes_through(x, y, &alone, ..)` → `wedges_apart`).
Nothing is conceded, no angle is asked, and no ratified text changes. If you find a ratified clause this would change, stop and report.

The probe is `embedchart/design-straight-rounding-1-probe` @5089103ba6, which adds S3 behind `TMP_S3` on the gate merge. Start from its code, but land it on a branch from main with no TMP switch: `embedchart/straight-rounding`.

## Steps
1. **Rule and rows**, on main. The 3 witnesses need EMBEDGATE's cusp (PR 9341). If 9341 has not merged, measure them on a merge with it, as the probe did. Rows:
   - designer 1's probe row legs, plus the ±1e-12° legs, the 1 mm parallel Pair and the 1e-6° deep-sliver negative (a partner in a sliver deeper than ε must refuse);
   - an overlap negative: a partner's far rim in the reflex sliver, never parted;
   - mutants M1–M5 from designer 1's report, plus "wedge plane built on the unshared edge". Each must go red.
2. **Census.** Run PR 9317's census set with the rule against without it: topo at the TMP_GATE door, union_pinch_member_order, three_solids_on_one_line, sweep, editor-core. Also run the tour. No Crosses or Refused may move to Embedded except the named witnesses. Report every moved verdict.
3. **Retire PR 9317's straight arm** (`present_plane`'s `straight`, ~7997–8094, and its doc ~7271–7294) only if a re-measure with it disabled loses nothing. Otherwise keep it and report what it alone certifies. This is EMBEDCORNER's code, so state the coupling in the PR body.
4. **The sibling defect**, the `planes_through` chain arm admitted by `one_line`: file it as a P2 row with designer 1's fix (line_alike + chained, non-exact rims Banded). Don't land it here unless it is a C-cost change that one of the witnesses needs.

## Ownership
`first_order` is EMBEDSMOOTH's separators code; `present_plane` is EMBEDCORNER's. Say so in the PR body under "territory". Update the row, close it with `pr:`, and add log lines to work/embedchart/log.md only. Do not write work/embedgate/. Send EMBEDGATE (session_01BJC3B5VnVPNBUnubXXnFfw) the witness results directly.

Open a PR, wait for `gate ok`, and report to @parent. Don't merge.
