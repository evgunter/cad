# Unit: a cap decides whether there is an answer, never which: measured, and mended where it is not so

Row (P1): `work/scalar/a-reached-cap-has-no-typed-refusal-of-its-own.md`, **units 2 and 3** of its list ("The design (2026-12-23)"; read the row on the branch `scalar/a-reached-cap-is-a-class-of-its-own`, where unit 1's findings are added). Text: `docs/DESIGN.md` `[failure]`, "A cap decides whether there is an answer, never which" (Ev, PR 10010: read that PR's body and all its comments). Common brief: `briefs/implementer-common.md`. Branch `scalar/no-cap-picks-an-answer` from `origin/main`.

**The rule.** Raising a cap can turn a refusal into an answer or narrow an enclosure, and can do nothing else. A bound whose spending picks a value, a route or a construction is part of the construction and is no cap: its docs say so, and nobody scales it.

## 1. The list

Every constant that bounds a counted loop, a subdivision, a search or a worklist in `geom-core`, `geom`, `geom-brep`, `topo`, `profile`, `sweep`, `mesh` and `editor-core`. For each: its site, its unit, and **what the code does when it is spent**:

- it refuses (which class, by name);
- it goes on to another construction, route or representative;
- it returns what it had reached;
- it cannot be spent (say what proves it);
- it is no cap: a count that a construction is made with (a grid, a chord count, a number of samples).

The row guesses about 150 constants. The list goes on the row as a dated section, since units 4 to 6 work from it. Search by shape as well as by name: `0..N`, `take(N)`, `for _ in`, a counter compared with a constant, a `Budget` or a `Work`. Say what your search cannot see.

## 2. The runs

Run the suites with every *cap* of the list at half and at twice its size, and compare the bits of whatever answers at both. The switch is scratch: it stays out of the PR's diff, on a branch of its own that the PR names, so that unit 6 can run it again.

**How is yours to choose; here is my lean.** A test's pass or fail sees too little. So record at a few doors that every construction goes through (the section between two faces, a certified fit, a crossing's root, a carrier's image, a Boolean's result, an evaluated node), for each call, a digest of the inputs' bits and one of the outcome's. Then compare the three runs by input digest: both answer and the bits differ is a **hit**; one refuses and the other answers is what a cap is for, and is only counted. A difference downstream of a hit is one hit and not many: look for the first door that parts.

- The caps change together in the first runs. Where something parts, halve one constant at a time until the culprit is named.
- Keep for each cap how close any question came to it (the largest share spent). Unit 8 weighs one shared pool by that.
- Run the fast sets of the crates above, and the slow rows of the sections and the fits. Leave out a slow row that costs more than it can show, and say which.
- Check first that two runs with nothing changed agree bit for bit. If they do not, that is a finding of its own (`[determinism]`), and comes first.

## 3. The sites

Four are read in the code and not run (the row's unit 3): `carrier_image`'s second build with breaks where the path lands on a side; limb 2's `HullStop::Work`, which `ssi/refine.rs` answers with a refit and `ssi/ends.rs::branches` with the march; limb 3's cover, whose spent bound passes on to a narrower tube; `spline_implicit`'s `Declined::Budget`, which hands over to the whole reading. The row says what is meant to become of each. Do that, or show by the runs that the site is something else. Every new hit from section 2 gets one of three ends:

- the choice is made before the work is spent, so the cap no longer picks (best);
- the bound is part of the construction: a constant of its own, and docs that say so;
- the spent bound refuses.

A change of the first or third kind can move an answer or lose one. Count over the suites what moves, and look at each. **An input that builds today and refuses after your change is a stop: tell me first.**

## Not in it

The class and the factor (unit 1, PR 10241, in review: it moves `descent` and its counter to `geom-core` and changes the offset fit, so leave those files alone and say in your PR where you meet), the bounds that mix a stall with a cap (unit 4), a floor for the walks that have none (unit 5), the gate (unit 6). File nothing for them: the list is what they need.

## Done when

- the list is on the row, with what each constant does when it is spent;
- the runs are on record: what was compared, how many calls answered at both sizes, every hit with its input;
- no hit is left that is neither mended nor said to be construction, and each mended site has a row that reddens when the old choice is put back;
- DESIGN's *Not yet* on that clause says only what is left.

If sections 1 and 2 show that the rule is broken in many more places than four, report after section 2 and wait for my answer. Letter M, tier SINGLE.
