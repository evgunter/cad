---
id: the-cone-fuzz-draws-a-cone-bounding-no-one-material-at-a-seed
kind: issue
title: cone_fuzz draws cones that its own check says bound no one material, on many seeds at every ε
status: open
opened: 2026-11-02
priority: P2
cost: C
---

Found by SPLITDOOR on `splitdoor/section-line-components` (PR 6310),
from a changed-path run. Replayed on a clean `origin/main` worktree at
`0b4711875`: red there too, identically, so it is main's and not 6310's.

## What

`topo` `link::cone_fuzz::the_consumers_paths_never_contradict_the_exact_oracle`,
replayed with
`CAD_TOLERANCE_EPS=1e-9 CAD_FUZZ_SEED=0xb33c662ce7b49b24 CAD_FUZZ_EFFORT=1`:

```
ε 1e-9, cone 21, split: the drawn cone bounds no one material (a fixture defect)
```

The fuzzer's own guard (`cone_fuzz.rs`, the `one_material` check
before the split's probes) reports that the cone it drew for this seed
is no fixture: its faces do not bound one material. That is a defect
of the draw, not a contradiction of the oracle, but it fails the row.

A second seed, `0xc104fc1eeda44d90` (`CAD_FUZZ_EFFORT=1`, any
`CAD_TOLERANCE_EPS`), fails the same way at its ε-1e-6 draw:
`ε 1e-6, cone 25, split: the drawn cone bounds no one material`.
Found on `splitdoor/cone-apex-vertex-pairs`, and red identically at
that branch's earlier head `656e9bd920`. The failing check is fixture code only
(`drawn`, `cone_oracle`, `one_material`). A third,
`0xbdef491a30087e7a`, fails it at its ε-1e-9 draw (`cone 30, split`).
A fourth, `0xea18fcee647dcd12`, at its ε-1e-12 draw (`cone 15,
split`). A fifth, `0x6c4c058888f82e3b`, at the default ε: "the drawn
cone bounds no one material", found by RESTREAD's verifier on PR 6415
and red at that PR's merge base too. The fuzz draws a fresh seed per
run, so a replay needs the seed given.

## Done when

The draw cannot produce such a cone (or skips it loudly, by
`loud_skip_marker!`, rather than failing), and this seed is pinned as
an ordinary row beside the fix.

**A second seed** (RESTREAD, `restread/self-touch-second-order`, whose
diff does not reach the fuzz's draw or its oracle): seed
`0xa194f9d0b0758284` at the default ε, effort 1, reports
`ε 1e-6, cone 18, split` and `ε 1e-6, cone 18, conic`, the same
message.

**A third seed from the same lane** (found by PR 6422's review):
seed `0x5a8a9d9e82406bc6` at ε 1e-12 reports `cone 31, split`, the
same message, and is red at that branch's merge base `dc4e9b279e` too.

**A fourth seed** (SEAL's lane, a full local `topo` run, 2026-11-09):
seed `0xec7d0a99c56b41cc` (`CAD_FUZZ_EFFORT=1`) at ε 1e-9 reports
`cone 2, split` and `cone 2, conic`, the same message. The lane's diff
touches no file under `crates/topo/src/link/`.

**Another, from ONECOPY's `onecopy/length-rule`**: seed
`0x85b149a16ec6139e` with `CAD_FUZZ_EFFORT=30` reports `ε 1e-12,
cone 806, split`, the same message, and is red identically with the
branch's whole diff stashed (main `2fee45b9`).

**Two more, from PR 6637's delta review (ONECOPY, 2026-11-09)**, both red identically on that PR's base:
- `0x18045dcd4522ddd8` at ε 1e-12 reports `cone 29, split`, the same message;
- `0xce1d0edd5fbb1372` at ε 1e-9 reports `cone 22, split` and `cone 22, conic`, the same message.

The reviewer measured about 10% of random seeds red at `CAD_FUZZ_EFFORT=1`. The fuzzer is not fixed there.

**One more (2026-11-09, reported to ONECOPY's orchestrator; recorded by `onecopy/main-reds-triage`)**: seed `0xb699506f073b8f0f` reports `cone 21`, `split` and `conic`, the same message, at ε 1e-6 and at the default ε (reproduced by PR 6691's review).

**A further seed** (ONECOPY, `onecopy/topo-forwarders`, PR 6686, whose renames do not reach the fuzz's draw or its oracle): seed `0x1b29dd259aa2977b` at `CAD_TOLERANCE_EPS=1e-12`, `CAD_FUZZ_EFFORT=1`, cone 29, reports "the drawn cone bounds no one material (a fixture defect)" for both the `split` and `conic` readings. Replayed on a clean `origin/main` worktree at `3eea1540`, it is red there too, identically. Found by a slow-set run of `link::cone_fuzz::the_consumers_paths_never_contradict_the_exact_oracle` (1 in 7 runs).

(LATHE, 2026-11-23) Another seed of the same reading: `CAD_FUZZ_SEED=0x1b8581440f2a68bb`
fails at ε `1e-6`, cone 31, split and conic ("the drawn cone bounds no one material (a fixture
defect)"), on `lathe/full-revolve-one-band` at `03e5b2264` and on `lathe/mesh-budget-one-band`
alike; not replayed on main.
- 2026-11-23 — **another seed** (EMBED, lane strip, `embed/strip` at `fb97c19836`, topo's slow set under `--profile ci`): `CAD_FUZZ_SEED=0x4374899374838d3a CAD_FUZZ_EFFORT=1` reads "ε 1e-12, cone 18, split: the drawn cone bounds no one material (a fixture defect)" at `crates/topo/src/link/cone_fuzz.rs:2377`.


## The fuzz draw changed under this row's seeds (2026-12-05)

From ONEROUND's system-libm unit (PR 8258). `test_utils::fuzz::Rng::log_uniform`
reads `libm::pow(10, range(libm::log10(lo), libm::log10(hi)))` from that PR
on, where it read std's `powf`/`log10` (the system libm); about one draw in
ten changes in its last bit, so a recorded seed can draw another input than
it did. Each seed this row records was replayed with the row's test on main
at `f7619cccd` (before) and on PR 8258's fix head (after), at the default ε,
1e-6 and 1e-12 (a test that sets its own band reads it at every row), on
glibc 2.39; red/green before → after, and whether the output is the same:

- `the_consumers_paths_never_contradict_the_exact_oracle`, `CAD_FUZZ_SEED=0xb33c662ce7b49b24` (effort 1): default: green → green, 1e-6: green → green, 1e-12: green → green.
- `the_consumers_paths_never_contradict_the_exact_oracle`, `CAD_FUZZ_SEED=0xc104fc1eeda44d90` (effort 1): default: green → green, 1e-6: green → green, 1e-12: green → green.
- `the_consumers_paths_never_contradict_the_exact_oracle`, `CAD_FUZZ_SEED=0xbdef491a30087e7a` (effort 1): default: green → green, 1e-6: green → green, 1e-12: green → green.
- `the_consumers_paths_never_contradict_the_exact_oracle`, `CAD_FUZZ_SEED=0xea18fcee647dcd12` (effort 1): default: green → green, 1e-6: green → green, 1e-12: green → green.
- `the_consumers_paths_never_contradict_the_exact_oracle`, `CAD_FUZZ_SEED=0x6c4c058888f82e3b` (effort 1): default: green → green, 1e-6: green → green, 1e-12: green → green.
- `the_consumers_paths_never_contradict_the_exact_oracle`, `CAD_FUZZ_SEED=0xa194f9d0b0758284` (effort 1): default: green → green, 1e-6: green → green, 1e-12: green → green.
- `the_consumers_paths_never_contradict_the_exact_oracle`, `CAD_FUZZ_SEED=0x5a8a9d9e82406bc6` (effort 1): default: green → green, 1e-6: green → green, 1e-12: green → green.
- `the_consumers_paths_never_contradict_the_exact_oracle`, `CAD_FUZZ_SEED=0xec7d0a99c56b41cc` (effort 1): default: green → green, 1e-6: green → green, 1e-12: green → green.
- `the_consumers_paths_never_contradict_the_exact_oracle`, `CAD_FUZZ_SEED=0x85b149a16ec6139e` (effort 30): default: green → green, 1e-6: green → green, 1e-12: green → green.
- `the_consumers_paths_never_contradict_the_exact_oracle`, `CAD_FUZZ_SEED=0x18045dcd4522ddd8` (effort 1): default: green → green, 1e-6: green → green, 1e-12: green → green.
- `the_consumers_paths_never_contradict_the_exact_oracle`, `CAD_FUZZ_SEED=0xce1d0edd5fbb1372` (effort 1): default: red → red, 1e-6: red → red, 1e-12: red → red.
- `the_consumers_paths_never_contradict_the_exact_oracle`, `CAD_FUZZ_SEED=0xb699506f073b8f0f` (effort 1): default: red → red, 1e-6: red → red, 1e-12: red → red.
- `the_consumers_paths_never_contradict_the_exact_oracle`, `CAD_FUZZ_SEED=0x1b29dd259aa2977b` (effort 1): default: green → green, 1e-6: green → green, 1e-12: green → green.
- `the_consumers_paths_never_contradict_the_exact_oracle`, `CAD_FUZZ_SEED=0x1b8581440f2a68bb` (effort 1): default: red → red, 1e-6: red → red, 1e-12: red → red.
- `the_consumers_paths_never_contradict_the_exact_oracle`, `CAD_FUZZ_SEED=0x4374899374838d3a` (effort 1): default: red → red, 1e-6: red → red, 1e-12: red → red.
- `the_consumers_paths_never_contradict_the_exact_oracle`, `CAD_FUZZ_SEED=0x76915e181378191b` (effort 1): default: red → red (hosted base run 47858097817, `ε 1e-12, cone 39`; replayed on PR 8724's head).

No seed of this row draws a different input that is red: every red above has the same text on both sides, so its recorded input stands as written.

## 2026-12-16 — another seed (HELDRECORDS, PR 9314's round 11)

`link::cone_fuzz::the_consumers_paths_never_contradict_the_exact_oracle`
failed on PR 9314's hosted slow-set probe (run 49888896398) with
`CAD_FUZZ_SEED=0xbabd2f0ed9117af1 CAD_FUZZ_EFFORT=1`:
- `ε 1e-6, cone 3, split: the drawn cone bounds no one material (a fixture defect)`;
- `ε 1e-6, cone 3, conic: the drawn cone bounds no one material (a fixture defect)`.

The same seed fails the same two lines locally at PR 9314's head
`90c93e3db4` and at its merge base `fa80041d69`, so it is the seed's draw,
not the PR.

**Seen again (2026-12-17, PR 9507's slow set, run 50058119627):**
`CAD_FUZZ_SEED=0x40c13cbd00ed9fa4` (effort 1), `ε 1e-9, cone 24`,
split and conic: "the drawn cone bounds no one material (a fixture
defect)". The PR touches no cone code (plane × torus on the section
value).

**Another seed** (2026-12-19, the Boolean's cones unit's slow-set run): `CAD_FUZZ_SEED=0xbbac013dff93fc1d CAD_FUZZ_EFFORT=1` fails `boolean::cone_fuzz::the_consumers_paths_never_contradict_the_exact_oracle` with "ε 1e-9, cone 11, split: the drawn cone bounds no one material (a fixture defect)", on that unit's head and the same on its merge base `ce93c607b`.

**Seen again (2026-12-19, a local `cargo test -p topo --lib` on
`restfront/planar-loop-simple`):** `CAD_FUZZ_SEED=0x7b1e4b2ce7eb5552`
(effort 1), `ε 1e-6, cone 28`, split and conic: "the drawn cone bounds
no one material (a fixture defect)". (That branch's check 9 arm was later withdrawn; the cone fuzz's oracle
did not read it.)

## Merged from `cone-fuzz-draws-a-cone-that-bounds-no-material-at-1e-12` (2026-12-24, tracker clean-up)

`CAD_FUZZ_SEED=0x7239bed625dfd034`: `ε 1e-12, cone 8`, split and conic (hosted run 48648109931, 2026-12-10). Not replayed on main.

## Merged from `the-cone-fuzz-calls-a-drawn-cone-a-fixture-defect-at-seed-0x951e080a1758fb21` (2026-12-24, tracker clean-up)

`CAD_FUZZ_SEED=0x951e080a1758fb21 CAD_FUZZ_EFFORT=1`: `ε 1e-6, cone 0`, split and conic (hosted run 49897011967, 2026-12-16). Not replayed on main.

The fuzz is now `crates/topo/src/boolean/cone_fuzz.rs`. PR 9326 made `one_material` re-read at a tenth of its step, down to `MATERIAL_FLOOR`, and pinned its seed `0x91772ce9534bf9d6` there. This row's seeds from 2026-12-16 on were red after that. So replay every seed first: the older ones may pass, and what is left says whether the draw or the check is at fault.

**Two more (2026-12-25)**, effort 1, local runs on `attempts/a-tie-is-read-at-the-corners-reach`, the same message: `0x6674c1b2f1818542` (`ε 1e-6, cone 37`, split and conic) and `0xa9c67737e7d87291` (`ε 1e-12, cone 27`, split). Not replayed on main.

**Another seed** (2026-12-25, SCALAR's `scalar/four-rows-red-on-main`, whose
diff in `topo` is two rows of other files): `CAD_FUZZ_SEED=0x995fc7e10dc6fc5b
CAD_FUZZ_EFFORT=1` in a run at the default ε, `ε 1e-6, cone 35`, split and
conic: "the drawn cone bounds no one material (a fixture defect)".

**Another** (2026-12-26, from the duplicate row, not replayed):
`CAD_FUZZ_SEED=0x0996eecca802a43e CAD_FUZZ_EFFORT=1`, "ε 1e-6, cone 1",
split and conic. It was filed in `work/onehome/` as
`main-red-at-random-the-cone-fuzz-calls-a-cone-of-seed-0996-a-fixture-defect`.

**Another** (2026-12-26, a local run on `attempts/a-tie-is-read-at-the-corners-reach` with
`main` of that day): `CAD_FUZZ_SEED=0xa2c924e99d2c9026 CAD_FUZZ_EFFORT=1`, `ε 1e-9,
cone 0`, split and conic, the same message. Not replayed on main.

**Two more, from hosted runs, the same message, split and conic**:
`CAD_FUZZ_SEED=0x93fbdf5e08f6a96c CAD_FUZZ_EFFORT=1`, `ε 1e-6, cone 9` (the
12-28 nightly, main `2d867c8eb8`), and `CAD_FUZZ_SEED=0xbb83014fd746a1fa
CAD_FUZZ_EFFORT=1`, `ε 1e-6, cone 4` (PR 11922's slow-set job). Not replayed.

**Another, replayed on main** (2027-01-02, `f563aab9b16`, the same two lines as on PR 11980's branch):
`CAD_FUZZ_SEED=0x29f126defa3dce4b CAD_FUZZ_EFFORT=1`, `ε 1e-6, cone 5`, split and conic.

## 2027-01-02, at the least ε (IMPORTGATE)

`CAD_FUZZ_SEED=0xb544c23f2e68947e CAD_FUZZ_EFFORT=1`: `ε 1e-9, cone 31`, conic. Red at the
three ε of the run (1e-9, 1e-6, 1.37e-12) on main `00023a7daf5` and on `f4e1aa9ab2c`, the main before PR 12424.
