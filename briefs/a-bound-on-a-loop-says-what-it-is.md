# A bound on a counted loop says what it is, and a gate asks

**Row:** `work/scalar/a-reached-cap-has-no-typed-refusal-of-its-own.md`, the end of unit 6: "Each bound gets its class there … and then a gate: no counted loop outside the counter." P1, because until it stands every new search brings one more bound that nobody has read. Tier M, single full review. It may run beside PR 10899's fix pass, which goes first when its review is in.

## What there is

- DESIGN `[failure]`, "A cap decides whether there is an answer, never which": a bound whose spending picks a value, a route or a construction is part of the construction, and *its docs say so*.
- `geom_core::work`: `Cap`, `Counted`, `Allowed`, `Counter`, `RanOut`. Caps moved onto it are told apart by type.
- A phrase in prose for the rest: "**Part of the construction, and no cap**", some 58 times in 34 files at main. Nothing checks it, and `CLOSE_DEPTH`, `RAY_STEPS` and `RIM` had neither until a review found them.
- The list of 418 bounds, each with its site, unit and what happens when it is spent, at main `101e25b51`: `capscale/the-list.md` on `scalar/cap-switch-scratch` (`39a4a2d2f`); the row classes what came since. Parts G, S and T (PRs 10833, 10835, 10877) read the sites again, crate by crate.
- `scripts/gates/README.md`: "What Rust can state is a type, and a gate holds only the rest", and the one marker grammar that a census compares the tree with.

## Stop 1, before any site is touched: a page to me

Send it by `send_message`. It says:

1. **What the subject is, in a form that can be found.** Which loops are counted by a bound that can be spent, as against a plain count that always runs in full, or a loop over data. Which spellings hold them in this tree (a constant in a range, `Budget`, `Work`, a depth compared, `take(N)`), with a count of each over the non-test source of `geom-core`, `geom`, `geom-brep`, `topo` and `sweep`, and what no text search can see.
2. **What a type can hold and what is left for a marker.** The cheapest thing that would make the next unread bound fail. It may be that a loop takes its bound from `Cap` or from one other type that means "part of the construction", so that a bare number in a loop is what the gate looks for; or a marker on the constant (`// bound: CLASS — REASON`), in the grammar of the others. Say what each costs in sites touched, and which bounds it would miss. The phrase in prose goes, if something that is checked takes its place.
3. **The classes**, as few as the row's findings need. At least: a cap; part of the construction; a count that always runs in full; a floor. Say where a site is two of them at once (`line_patch`'s `CELL_DEPTH`), since those are what the row calls not settled.
4. **What you would do in one PR**, and what you would leave. Better a gate over two crates that is right than one over five with a list of exceptions.

No value moves, and no site changes class without the reason on it. A site whose class you cannot tell is a finding, and goes on the row's "Not settled" list with what you read.

## Then

I answer the same turn it arrives. `topo`'s files wait for PRs 10877 and 10817, both near their merge.

**Checks:** that no `f64` or refusal moves is held by the diff (types and comments), so the fast sets of the crates touched, once; the gate's own self-test, with a planted case for each way it can red and each spelling that it says it reads.

## Settled at Stop 1 (2026-12-25)

The gate's subject is the **integer constant** in production code and not the loop: of the list's 282 rows that name one, the spellings of a loop show 177. Each says its class at its definition, `// bound: CLASS — REASON`; a repeat loop on a bare literal names its number.

- **No exemption by type**: `UNBROKEN_ROUNDS` is a `Cap` and part of the construction.
- **Five classes, each an answer to "what happens when it is spent?"**: `cap` (refused, or left open), `construction` (another value, route or representative), `floor` (more work would change nothing), `unspendable` (it always runs in full, another bound ends the loop first, or it bounds no loop), `unsettled` (read and not known; the reason names an open row, which the gate checks).
- A constant that is two is split where that moves no value; else `construction`, with the other half in the reason.
- PR 1: the gate, `geom-core`, `geom`, `sweep`. PR 2: `geom-brep`. PR 3: `topo`, after PRs 10877 and 10817.
- The bold phrase in prose goes where a marker takes its place. `SymBudget` and `INVERT_FLOOR` stay in prose.
- The gate's message is written for someone who has never heard of it.
