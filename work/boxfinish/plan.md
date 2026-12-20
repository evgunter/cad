# BOXFINISH: the plan

An orchestrator holds the track. Live state is the tail of `work/boxfinish/log.md` and the item files beside this plan.

The branch prefix is **`boxfinish/`**. The away-channel tag is `(BOXFINISH orchestrator)`.

## Charter

The box scalars' tier-3 readers can read a sweep leaf over a box, at a cost a replay can bear, and the switch is deleted.

## Posture (2026-12-20)

**No P0.** The reader door (PR 8457), the line pair (PR 9083) and the read door (PR 8459) have landed, and the track split along their seams (log, 2026-12-20). Its successors, each `ready`:
- **READREACH** (`work/readreach/`): the read door's reach. Validity, a selection's arm and a measure's range read through the door, bracket reads outside the decision door, and what was built for wide reads.
- **ATTEMPTS** (`work/attempts/`): the reader door's tail. Readings tried in turn, and the escalations an answering attempt or a search leaves on a leaf's record.
- **DUALFINISH** (`work/dualfinish/`): what a dual finish leaves once the replay-finish switch lands.

### In flight

- **The replay-finish switch** (PR 9610, `a-replay-finish-admits-a-body-the-builds-own-finish-refuses`). DUALFINISH's three P1 rows are parked on it, and 9610's branch edits rows that moved there. `a-move-at-a-dual-asks-the-session-box-where-the-dual-finish-asks-none-of-tier-3` rides with it and stays here.
- **Two-doors** (PR 9104, `a-scalar-crossing-has-three-spellings-and-method-syntax-picks-the-one-that-carries`). Its coupling notes with approx-slot are in the log (2026-12-13 22:15Z). Its branch edits `tier-3s-lanes-lift-a-box-value-to-plain-interval-before-reading-it`, so that row, with `an-incidence-certificate-lifts-an-edges-residual-to-plain-interval-over-a-box` and `chart-windows-are-bounded-by-box-values-read-operation-by-operation`, stays here until 9104 lands and then moves to READREACH.

### The P1 slate (load 27 of 30)

Nine open rows, each `M`: the aimed face's advance, the wall's aim, the moving face, the two-parameter plate's volume, the tilted moving cap's embedding census, the ordinary documents at a box 1e-6 wide, the shell whose rays read nothing (check 10), the line edge's description lerps, and the fillet, side and centre arcs' directions.

Then, in order:
1. **`delete-the-box-scalar-sweep-leaf-switch`**, parked on the aimed face, the wall's aim, the moving face and the plate.
2. **The moved gather leaf** (`a-moved-gather-leaf-is-finished-again-at-f64-without-its-census-so-the-lanes-part-at-its-taker`), parked on the deletion.

### Tail

The P2–P4 rows are open in `work/boxfinish/`; a lane picks them when it is idle. `a-leaf-refused-whole-speaks-through-its-first-node` adds a `DriveRefusal` arm, which is a design question, not a tail.

## The probe

`boxfinish/probe-switch-off` turns the switch's box arm off. It has env-gated traces (`BOXFINISH_TRACE=1`) and hand substitutions (`BOXFINISH_AIM`, `BOXFINISH_PLANE`), and holds M1's report (`probe/M1-REPORT.md`). It is never merged.
