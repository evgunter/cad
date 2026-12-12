---
id: a-roles-certificate-has-no-body-that-tells-it-from-the-bare-sum
kind: issue
title: Which reader is right where a well conditioned sum decides a role and its interval re-derivation does not
status: open
opened: 2026-12-11
priority: P3
design: true
cost: E
---


Filed by `oneround/certified-role` (PR 9016). Every role read certifies
through the scalar's interval re-derivation (`topo::props::certify_role`,
`Round::certify`). A mutant that takes the role from the walk's own
`f64` sum whenever that sum's sign decides survives every row the
mutant run held: the role rows, the needle rows (`shell_role_reader`,
`tier3_tests`) and `role_battery_tests`.

## Why nothing tells them apart

The walk reads every face about its shell's own vertex
(`References::of`, `shell_reference`, `corner_of`). It reads each plane
or cylinder at the face itself (`face_anchored`), so no term is levered
by a record's far anchor. `tier3_tests::far_anchored_slab` was the
body that once told them apart, when its sum was taken about its
records' 5 km origins and read −1.2e-12 m³ for +1e-13. It is now
summed exactly. No door reads a world-origin sum on a shipped surface
kind (the `WorldOrigin` arm is reached only by a row that plants it,
`validate`'s `an_open_round_and_an_unresolved_one_stay_apart`).

## What was tried (ε 1e-9 and 1e-12, `f64`)

The closed-form walk's volume sign was held against the certified
role on the battery's bodies, plus these turned off the axes at x 0,
1e3, 1e5 and 1e6, each inside out too:
- a needle 1 × 10.5ε × 10.5ε;
- a slab 1 × 1 × 10.5ε.

All 84 shells (1e-9) and 52 (1e-12) agree. At x 1e6 the needle's sum
reads 1.094e-16 for a true 1.1025e-16. Three further shapes are ones
`mapped_cube` cannot build (a plane fit escalates):
- a needle 1e3 m long;
- a slab 1e3 × 1e3 × 10.5ε;
- a needle 2ε across.

## The body that tells them apart, the other way round

Found by PR 9016's review, pinned by
`role_battery_tests::the_certificate_is_open_where_the_sum_decides`:
at ε 1e-12, a needle cylinder `seamless_drum(r, 1)` with r = 10.5ε (and
30ε), turned about (1, 2, 3) by 0.9 rad. Its `f64` closed-form sum is
π r² h to 12 digits (to the last digit, by the review's reading). Its
interval re-derivation holds zero (±2.6e-18 by the review's reading),
so the certificate refuses a valid body the sum decides. It does so
at the certified door on base too: the certified door did not change.

So the question this row holds is no longer whether a body pins the
certificate against the bare sum. It is which reader is right on a body
where a well conditioned sum (`[simple.conditioned]`: exact at `f64`,
nothing charged) decides and its interval re-derivation does not:
- the certificate, which D10 names ("certified by its enclosure
  alone"), and which refuses here;
- or the sum, which this pose reads exactly, and which no reader can
  tell is exact without a certificate.

It is not answered here.

## What would close it

A ruling on the question above. The bare-sum mutant (the role taken
from the walk's own sum wherever it decides) goes red on the drum row
today, because that row pins the certificate's refusal. A ruling for
the sum would turn the row into the sum's answer. A ruling for the
certificate leaves it as it is, and still owes a body where the sum's
sign is wrong.
