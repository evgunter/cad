---
id: rule-gs-magnitude-door-never-asks-rule-c
kind: issue
title: rule G's magnitude door never asks rule C: manifest::magnitude never declines, so the certified fold and the atom door after it are unreachable
status: closed
opened: 2026-09-25
closed: 2026-12-24
priority: P3
refs: [rule-g-is-the-link-and-pads-leaf-cost, DECIDE-7]
---


## What was found (DECIDE-7, by reading)

`crates/geom-core/src/sym/root.rs`'s `magnitude_of_root` asks
`manifest::magnitude` first, and on `Some` returns it. Only on `None`
does it go on to rule C's certified fold (`signed::fold`, under
`signed_root`) and then `magnitude_atom`. But `manifest::magnitude`
has one way to answer `None`: its constant branch's `d.recip()?`,
which refuses only a zero or unrepresentable denominator. The
argument `magnitude_of_root` hands it is
`sign_normalised(Form::poly(r))`, and that denominator is the
constant one, so the refusal cannot happen here. (Forms in general
have polynomial denominators; this one does not.) The three answers
it can give:
- a constant folds to its magnitude;
- a manifestly non-negative form is its own magnitude;
- anything else mints the `Abs` atom over the argument as written.

So the two arms after it do not run. The doc on `magnitude_of_root`
says "Rule C's certified fold is asked only after the value-free step,
which is `combine`'s documented order". As the code stands, rule C is
never asked there.

The atom it mints instead is keyed on the sign-normalised root `R`.
`R` is the square root of a primitive integer polynomial, so its
content is one. The key is therefore `magnitude_key`'s, and the atom
is the one `magnitude_atom` would have minted. Only the certified
fold is lost.

DECIDE-7's profile agrees without proving it. The magnitude door ran
204 times on the pad's dev leaf, and 24 of those folded to `R`
(`RootProfile::parts`). The instrument does not count the arms after
it.

**By execution** (DECIDE-7's review, on `decide/7-review`): a
`panic!` planted after the manifest step never fired. That covers
`geom-core`'s lib tests (382) and the release leaf instrument's 7
scales × 5 ladder variants.

## What to decide

Either:
- let the manifest step decline instead of minting, so that rule C
  and the door are reached; this can change what the pad and the link
  decide, and is a ruling on rule G's order; or
- delete the two unreachable arms and correct the doc.

## Home

`crates/geom-core/src/sym/root.rs` (`magnitude_of_root`),
`crates/geom-core/src/sym/manifest.rs` (`magnitude`).

## Re-checked (2026-10-26, tracker sweep)

Half of the second option has happened. `magnitude_of_root`
(`crates/geom-core/src/sym/root.rs:343`) no longer has a rule C arm:
it asks `manifest::magnitude` and, on `None`, falls to
`magnitude_atom_in`. There is no `signed::fold` call there, and the
doc no longer claims rule C is asked after the value-free step.
`manifest::magnitude` (`manifest.rs:489`) still answers `Some` on
every path but the constant branch's `d.recip()?`, which the
sign-normalised argument cannot reach. So `magnitude_atom_in`'s
fallback is the one arm still unreachable here. What is left is small:
delete that fallback (or make it `unreachable!` with the argument), or
let the manifest step decline. The second still changes what the pad
and the link decide.

## Closed (2026-12-24, tracker clean-up): merged into `rule-g-s-exact-quotient-is-a-no-op-in-lowest-terms`

One change would do both; what this row asks for is carried under its own heading in `rule-g-s-exact-quotient-is-a-no-op-in-lowest-terms`.
