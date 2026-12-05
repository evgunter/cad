# Problem for a designer: a rounding bound after it leaves its home

You are a DESIGNER lane for the ONEROUND program of this repository (a B-rep CAD kernel in Rust). Read `docs/prompts/designer.md` in full before anything else: it is binding, and it says what your report is (two sections, `## For Ev` and `## For the orchestrator`, 150 lines at most, unsigned: name neither yourself nor any model nor any other lane). The options are yours to find. What follows is the problem and where to look; it is a hypothesis about the tree, so check it.

## The tree to read

`/root/.local/share/cad-work/oneround-forks/rbs/tree` is a checkout of `origin/main` at `1dc615c7b9`. READ ONLY: edit nothing there, commit nothing, run no cargo build or test (the container is shared with other work). `git log`, `git grep`, `git show` and `gh api` REST reads are fine (`gh api repos/evgunter/cad/pulls/8247 --jq .body`; `gh pr` does not work here). Write your report to the path your dispatch names and nowhere else.

## What stands

- **The contract.** `crates/geom-core/README.md`, the section "Float rounding": f64 rounding has one statement and one home. Read the whole section, its "Open" list included; the bullets on what a rounding charge is, where it is charged, and the tree gate on "`running`'s charge doors (its `pub` items, and every call of a `with_…` method that adds a charge to a `Rounded`'s bound) outside this crate" are the ones this question sits under.
- **The home.** `crates/geom-core/src/running.rs`: `Rounded<T>` is a value with a first-order bound on its accumulated rounding (`pub value`, `pub error`); its arithmetic (`Add`, `Mul`, `quotient`, `sqrt`, `hypot`, `dot`, `cross`, …) carries the bound; `Tracked<T>` carries the same on an `f64` shadow. Its module docs say of the doors that read several bounds as one (`summed_bound`, `widest_bound`, `weighted_bound`, `box_drift`, `euclidean`, `Tracked::net_drift`): "each hands back the bound as a bare scalar, which its caller then combines". The per-value doors `magnitude()`, `room()`, `lower_end()`, `upper_end()`, `toward_zero()` hand back a `T` as well.
- **Where a bound is spent.** A bound exists to be held against something: a `Margin`'s reading and band (`crates/geom-core/src/predicate.rs`), a root's stand-off, a floor, an enclosure's ends. Find the doors at which that happens today, and what each takes.
- **The unit that just landed.** `oneround/rounded-fields` (PR 8247, merged 2026-12-05) moved every hand combination of a `Rounded`'s `.error` it found into doors of `running`, and added the gate `scripts/gates/rounded-bound-reads.sh`, which registers every production exit of a bound from the home outside `geom-core`, per file and kind, each `door` exit with a note of what combines it next. Read the gate's header, its "WHAT IT CANNOT SEE" included, and its register.

## What the review of that unit found

`work/oneround/a-rounding-bound-leaves-its-home-as-a-bare-scalar.md` (the row; its evidence, not its remedy, is the input here):

- The doors that read several bounds at once hand back a bare `T` or `f64`, and the caller combines it by hand one step later. The row lists five such sites (`curve_face::circle_roots::harmonic_roots_as`, `pcurve_cache::incidence::anchored`, `pcurve_cache::spline_incidence`, `curve_face::pose::harmonic_constant_as`, `topo::boolean::slit`), with the arithmetic each does.
- The per-value scalar doors have, by that review's count, 16 `magnitude()`, 7 `room()`, 7 `toward_zero()` and 7 `upper_end()` production calls outside `geom-core`, most followed by hand arithmetic (`piece.rs`, `half_angle.rs`, `pair_section/gap.rs`, `intersect.rs`).
- `Rounded`'s fields are public: 34 `Rounded {` construction lines outside `geom-core` (tests included) state a bound formed elsewhere.
- The gate's door list is kept by hand and nothing checks it complete; exits through a turbofish, an alias, a fn pointer or a destructuring are not counted.

The counts are the review's, at its head; take your own where your argument rests on one.

The row's closing paragraph, and one phrase in the gate's header, name a shape of remedy. That is the reviewer's hypothesis and no part of the question: weigh it as you would any other answer, or not at all.

## What needs deciding

What the code should be so that this is right, as a final state. The finding is evidence about some part of the code; say which part. In weighing it you will need to know, from the tree and not from this page: what a rounding bound means once it is outside the expression that produced it, and what each kind of site does with it (holds it against a reading, adds it to another bound, scales it, takes it as a size, states one it formed itself); which of those are one act written many times and which are different acts; what the contract in "Float rounding" promises about them, to whom, and whether that text says enough; what a reader of a decision site can and cannot check today about the rounding it charged; what `Interval` (the enclosure lane, where a `Rounded`'s bound "rides along as a second one") makes of each final state you weigh; and what the gates over this ground (`rounded-bound-reads.sh`, the bare-rounding gate) are for under it.

Ratified text is evidence, not a wall (`docs/prompts/designer.md` §2): "Float rounding", the home's module docs and the gates' premises are all open to a recommendation, with provenance checked.

Other work on this ground, so that you know of it and not as a constraint: `oneround/system-libm` (PR 8258, open) takes kernel library calls off the system libm; the rows `site-rounding-charges-owed-a-re-posing` and `two-rounded-reads-have-no-pinning-fixture` under `work/oneround/`.
