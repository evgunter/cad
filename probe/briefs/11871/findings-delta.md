# Second look at PR 11871, head 9e4109797105ea48578e210e8067180a45fea2f3

**None of my probes ran on this head.** My build waited over an hour for `/tmp/cad-build.lock`. When it got the lock, the first attempt failed on 4 compile errors in my new probe file, and I stopped there as you asked. Everything below comes from reading the diff against main (d2adb327020). The only numbers are from my first look, at dd45fa431a1.

**Verdict: APPROVE-WITH-FIXES, with N1 settled before merge.** N1 is new in this fix pass and could let a box certify wrongly.

## MAJOR

**N1. The cone fix drops the cover's verdicts for a reader that its argument does not cover.** BY-INSPECTION, likely. Not demonstrated.

- **The argument:** `WedgeReach::cover_read` now builds the cover inside a `step(…, |_| true)`. The reason given is "a definite sign is taken at the bound from below, and a looser cover turns a Zero into a straddle".
- **The reader that breaks it:** `disc_loop` in `crates/topo/src/boolean/slit.rs`. It calls `crate::wedge_reach(body, [face, face], …).bounds().above(band)`, levers `left·axis` at that bound alone, and takes the definite sign as `disc_side` (`SlitRead::ClosedDisc`). It never reads the bound from below. Its match accepts `Surface::Cone`, and it goes through this same reader.
- **How it goes wrong:**
  - A box that leaves the cone's lift open keeps the apex, silently, and so gets a longer lever.
  - At that lever the tilt can read definite. At a member that leaves the apex out, the shorter lever can put the same tilt in band, which refuses.
  - The witness can still read the same definite sign as the box, so the two records agree.
- **Worse than before the fix:** the witness used to keep the lift's verdicts, so the leaf came out `Parted` and was refused. Now nothing on the record tells the two covers apart.
- **How far the levers can differ:** the PR's own row `a_cones_cover_that_keeps_the_apex_never_answers_otherwise` asserts under 5 against over 50 on one band.
- **How likely in practice:** rare. It needs a closed conic inside a cone face whose plane is nearly tangent to that face, so that the tilt is about ε over the reach, and also a box that leaves the lift open. I know of no document that does this.
- **What to fix:**
  - Take the sign in `disc_loop` at the bound from below, or decide it at both bounds. Otherwise keep the cover's verdicts for that reader.
  - The new tracker row says five readers lever a sign at the cover itself. This is a sixth, and it is the one inside the step. The comment in `cover_read` needs correcting too.

## My earlier findings

| finding | state on this head | basis |
|---|---|---|
| M1, a cone's cover parts records | **Fixed for `decide_at_reach`**, but the same change causes N1. Five other readers are filed, not fixed | by inspection, sure for the fix |
| M2, the residual speaks for a window | **Fixed.** `Built::on` is `None` for a sphere's or torus's window. A frustum is built over the stored points, which should cover the apex case | by inspection: window sure, apex likely |
| m1, an open point silent at the mint | **Fixed** by `a_minted_faces_open_point_stands` | by inspection; you report the mutant red |
| m2, no fast row for `FoldBinds` | **Fixed** by `a_folds_arm_is_weighed_off_the_record` | by inspection; you report both mutants red |
| m3, `TurnReach` escalates unused | **Fixed.** `HeldBound::apart` leaves nothing where it is read, and a turn that uses the bound records it. A row checks both ways | by inspection, sure |
| m4, "cancellation and scheduling" | **Not fixed** in the PR body as I read it | read, sure |
| n1, a cone vertex well off its surface | Unchanged and disclosed, in the doc and in the closed row | read, sure |
| n2, `Undecided` drops `Unread` | Unchanged | read, unsure |
| n3, the ATTEMPTS row | **Fixed** | read, sure |

## MINOR

**N2. The PR body still describes the old head**, as I read it at the start of this pass. BY-INSPECTION, sure. Check whether it has been edited since.
- It says "What the residual reads as held, the cover never reads as definitely off", which M2 showed false.
- It still calls the type `Kept` and says "The match lists every kind". That match is gone.
- It does not mention the cone's cover, `Built` or `TurnReach`.
- It keeps the scheduling explanation. On the first head, two of those three rows gave the same frame count in all 43 runs.

**N3. The step in `cover_read` also drops anything the cover build left open.** BY-INSPECTION, unsure.
- It wraps `face_cover_built` whole, inside `HeldBound::of`, so `undecided_in` never sees an escalation from the build.
- `constraint` splices a lift that answers together with any escalation standing beside the answer. If a lift can answer "apex off" over something undecided, the shorter cover is used and nothing says so.
- I did not find a lift that does this.
- Settling the step on "left nothing open", in place of `|_| true`, would close it.

## `HeldBound` and `TurnReach`: a bound used without its undecided answer

By reading only:
- **`HeldBound`:** its fields are private. `first()` is called only by the reading that made the bound, and its escalations are on that record. Every later reader goes through `read()`, which records them again.
- **`TurnReach`:** `above` is read only in `Nearer::above`, through `read()`. `turn_at_reach` reaches it only on a Zero. A definite turn and the two `half_turn_off` gates use the bound from below.
- **`Farther`** reads both operands through `EdgeReach::above`, so it carries them.
- **N3 is the only gap I found.** It sits before `HeldBound`, not in it.

## Style

- **Sure:** `wedge_reach::HeldBound` now shares its name with `geom_core::predicate::HeldBound`, an unrelated type. The rename from `Kept` traded one clash for another.
- **Better, likely:** `Built` puts the question where the cover is built, which answers my Q1 finding on `part_of`.
- **Unsure:** `cover_read` rests on a claim about every caller of the bound from above, and nothing enforces it. N1 is the first caller to break it. `seam_face_reading` in `dihedral.rs` also reads the bound from above alone; its longer lever looks stricter to me, but I did not trace it.

## Not run on this head

1. **The 870 wedges**, and every probe behind M1, M2 and m1 to m4.
2. **The new cone hunt.** It is written but does not compile yet: apex inside, just outside and near the cover's end, box against five members, whole records, half-widths 1e-9 to 0.2. It has produced no result either way.
3. **A probe for N1** (`rv2_direct_lever`), which levers the bound from above alone, box against members. This is the one worth running first.
4. **A fuzz** that a frustum holds its stored points on either nappe.
5. **My mutants**, the PR's own rows and the document drives. The red mutants cited above are your report, not mine.
6. **A trial merge** with today's main.

The probes are in `/home/user/rv-11871/crates/topo/src/rv11871_rows.rs`. That worktree is at this head with my instrumentation uncommitted. Nothing was pushed or posted. If you want N1 demonstrated, the build needs about 6 minutes of the lock once the 4 errors are fixed.

# Decisions of the orchestrator

- **N1 TAKEN.** `disc_loop` asks the three-way door (`decide_at_reach`) and acts on its definite sign; or, if the door does not fit, takes
  the sign at the bound from below. The callers of the bound from above are traced and listed, and it is made private if the door alone is
  left. A row that is red on 9e410979710, or the body says that no pose was found in 45 min. The orchestrator's own read had missed it.
- **N2**: the PR's body was replaced at 18:11Z.
- **N3 TAKEN**: the step settles only on a build that left nothing open.
- **m4**: in the new body.
- **n2, and the fuzz of a frustum**: no change asked.
- **Style**: `HeldBound` is renamed.
- The same reviewer runs its probe for N1 and the cone hunt on the new head, ahead of the lane's own runs.

## 18:36Z: N1's form changed

The sign at the bound from below loses a right answer: a small circle on a large ball (its tilt is r/R), about 30 to 100 µm at R = 1 m
and ε = 1e-9, and about 2 mm at 1e-6. Not accepted. `disc_loop` reads which way round the ring runs, `a·((p − c) × h)`, a length never
under the conic's lesser half axis, turned by the face's sense bit. It reads no cover and no reach. The derivation is the orchestrator's
and is for the reviewer to try to break, with the cone hunt; the lever probe is moot.

## 18:38Z: the same reviewer, on wedges, cones and the derivation (at 4f2f9ee3e9a)

No MAJOR. 870 wedges: 248 boxes part from a member under the old rule, 0 now; 86 newly certify, 15 newly open (12 seen: vertices 1.4 ε to
8.8 ε off their wall). Cone hunt: 573 draws, 0 boxes closed with a member that differs; with the cover's verdicts put back, 26 of the first
150 part. The derivation of `disc_side` holds: a proof (`w = h × a` is the conic's normal in its plane) and 600,000 draws, 0 disagreements.
N1 on 9e410979710 is a NOTE: the argument was wrong, and no pose was found where it bites. Left: `turn_over` takes a Zero with no bound at
all (before this PR; a row); the new `disc_loop` is still to be driven once its sha is known. The proof needs the conic to be a section of
that surface, so a torus and a spline face stay refused.

---

# The last step: the new `disc_loop`, 2026-12-27 19:48Z

Decision: nothing blocks. The row stays as it is, and the body says what it cannot see and that no nearly flat cone was gained.

# PR 11871, last step: the new `disc_loop` at 48fa9d85114

**It never gave another answer than main's, never refused where main answers, and never parted a box from a member. No finding blocks the merge.** This took longer than your 30 minutes, mostly waiting for the lock.

I compiled a copy of main's `disc_loop` (df451704e1a) into the same test build, so both forms read the same bodies. Bands came from `seamless_round_band_in`. Each was read four ways: both senses, and either rim as the ring. Everything ran at the default ε of 1e-9.

## Against main, at `f64`

DEMONSTRATED, sure.

| | bodies built | readings | same answer | both refuse | any difference |
|---|---|---|---|---|---|
| cone, opening nappe | 840 of 1000 | 3360 | 2484 | 876 | **0** |
| cone, mirror nappe | 861 of 1000 | 3444 | 2588 | 856 | **0** |
| sphere | 929 of 1000 | 3716 | 3716 | 0 | **0** |
| cylinder | 1000 of 1000 | 4000 | 4000 | 0 | **0** |
| ellipses, `cone_band_cut_askew` | 839 of 1500 | 3356 | 2476 | 880 | **0** |

The draws include cone slopes from 1e-3 to 1e9 (1e-2 to 1e7 for the ellipses), specks and near-great circles on a sphere, rims a relative 1e-6 apart, and the surface's frame turned over.

**A correction to my last report.** I expected the new form to answer on nearly flat cones where main refuses. That did not happen once: wherever the new form answered, main did too.

## Box against members

DEMONSTRATED, sure. 235 symbolic boxes with relative half-widths from 1e-9 to 0.2, varying the size or either rim's height. Each was held against five `f64` members (both ends, the middle, two drawn), which gives 4700 comparisons for each form.

| | alike | box open | parts |
|---|---|---|---|
| new form | 4560 | 140 | **0** |
| main's form | 4190 | 510 | **0** |

- The new form leaves fewer boxes open, all of the gain on cones.
- "Alike" means the answer plus every verdict's name and sign and every escalation's name, in order. I did not compare marks or roles. The same holds for my earlier hunts.

## Your claim about the bound from below

**Supported, not proven** (likely). I levered main's reading at the bound from below on the same 17,876 readings. It never refused where main answered. The bodies that would test it hardest do not build: 71 of 1000 sphere bands and 661 of 1500 ellipses were refused by the fixture. I did not sort those refusals by cause, so I cannot confirm that `WedgeRead` or transversality is always the reason.

## What your rows leave out

- **Box widths** (MINOR, sure). `a_box_reads_a_closed_rims_side_as_its_members` uses a half-width of 0.05ε, at plain `Interval`. That is the size where a box and its members can hardly differ. Wide boxes need a `Sym` session. Mine go to 0.2 and pass, so this is a gap in the row and not in the code.
- **Kinds** (NOTE, sure). The box row has no mirror nappe, no cylinder, and only one rim as the ring. The 8,000 drawn conics do cover both nappes and the cylinder, but not on built bodies.
- Your three rows pass here. I read the new doc on `disc_loop`: its argument is the one I checked, and it says why a torus and a spline stay refused.

## Not run

- Ellipses on a built cylinder, on a mirror-nappe body, or in a box.
- The plane arm of `disc_loop`. By reading, its new product equals the old one (sure).
- Bodies moved off the z axis, document drives, and any other ε.

Nothing was pushed or posted. The probe is `/home/user/rv-11871/crates/topo/src/rv11871_disc.rs`, uncommitted, beside small test hooks in `slit.rs`, `boolean/mod.rs`, `lib.rs` and `reach.rs`.
