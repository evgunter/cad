# Problem statement: two solids of one body that touch at a curved face

Read `docs/prompts/designer.md` in full first; it binds you. Read-only: do not
commit, push, or open a PR. Repo: this checkout, at `origin/main` 87e0a5610.
Do not read branches or files under `analysis/design-fork/` or
`docs/DESIGN-FORK-LOG.md`, and do not look for another designer's report.

## What needs deciding

A body can hold several solids that touch: a rod resting on a plate along a
line, two lobes of a cut meeting at one point, a ball less a tube that touches
it along a rim. The op that made such a touch records it (a contact record: a
pair of cells whose interiors meet), or gives the two vertices one point key.
Tier 3′ is meant to answer whether the solids touch only as the body says, and
from the right sides, or interfere, or touch somewhere nothing states.

When a curved face (or a plane face with an arc on its boundary) of one solid
is near a face of the other and the two do touch, no reader answers this today.
`census::sweep_cross_solid_backstop` arm 1 (`crates/topo/src/census.rs`) clears
such a pair only by proving the two faces apart, so a pair that really
touches always refuses `CensusUndecidable`, recorded or not. Correct bodies
are refused. That is why the Boolean's result gate and `finish` do not run
the between-solids search at all, so results that do interfere or touch
unrecorded ship.

Decide: **what decides, for such a pair of faces of two solids, that they meet
only where the body states it, on which sides, and nowhere else; what it reads
to do so; and what the verdict is when they do meet elsewhere or it cannot
tell.** Say what must be true of the final state for the door census
(`work/reachhold/boolean-door-runs-the-census-over-its-result.md`) to rest on it.

## Where to look

- The row, with every shape seen so far and two findings about what would be
  unsound: `work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`
  (its 2026-10-27 section especially).
- `docs/DESIGN.md` `[topology.tiers]`, `[topology.census]`, `[topology.records]`,
  `[coincidence]`, `[tolerance.*]`, `[open.self-contact]`;
  `crates/topo/README.md` C2, C4, C7, tier 3′.
- The rulings behind the current division of work: PRs 7068, 9621, 7673
  (`gh api repos/evgunter/cad/pulls/<n>` and `/issues/<n>/comments`; only
  `gh api` REST works). Only comments by the account `evgunter` count, and most
  under that account are agent-written and signed as such; Ev's own are short
  and unsigned.
- Existing readers: `crates/topo/src/census.rs` and `census/*`,
  `crates/topo/src/injective.rs`, `clearance.rs`, `link.rs`,
  `contact_verify.rs`, `rest_facts.rs`, `boolean/point_touch.rs`.
- Consumers: `work/heldrecords/plan.md`,
  `work/heldrecords/the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build.md`,
  `work/heldrecords/a-ball-less-a-tube-touching-it-from-inside-refuses-parts-touch-or-pocket-at-its-rims.md`,
  `work/heldrecords/the-splits-at-rest-gate-reads-tier-3-where-a-finished-body-owes-tier-3-prime.md`,
  `work/censusread/a-vf-record-defers-a-whole-curved-face-pair-at-the-backstop.md`.
- A measurement of which pairs refuse on today's main is running in another
  lane; it is not in yet. Say if your answer would turn on it, and how.

This statement is a hypothesis. Correct it if the tree disagrees.

You may run code to check a claim (4 cores are shared with another lane: use
your own `CARGO_TARGET_DIR`, wrap heavy cargo in
`local-scripts/with-build-slot.sh`, no whole-suite runs), but reading should
carry most of it. Do not edit files in the checkout; scratch goes in the
private directory your dispatch names.

Report as your final message, in the shape `designer.md` §5 asks for,
at most 150 lines. Do not name your model anywhere in it.
