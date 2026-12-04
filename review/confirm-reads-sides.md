# Review: embedcorner/confirm-reads-sides (PR 8222) @ 431c115bf6, single FULL

**Verdict: FIX** (small): **0 MAJOR, 3 MINOR, 6 NOTE**, plus style. The source change is sound: it adds
refusals only, reads with the one wedge test, and the gate and tier 3′ agree on every verdict I could
construct. What needs fixing is the evidence around it. A third of the re-pinned rows cannot go red,
and the PR body states one demonstrated falsehood and one overclaim.

Executed: topo `all` built at the head (private target); 53 rows (every topo row the PR moves, plus
`a_doubled_line_does_not_revert::*`) green at the head; mutant M1 run against them; a probe in
`refuses_the_overlap` run at eps 1e-9 (default), 1e-6 and 1e-12. All else is by reading.

## Claim 1: it adds refusals only. HOLDS (sure)
`confirm_edge_edge` (census.rs:11913–11946): the stale paths are the old ones. Old `interiors_meet == Some(false)` is
`ee_meeting == Some(None)`; old `curved_interiors_meet == Some(false)` is `interiors_meeting == Some(None)`
(the removed fn was `read?; read?; interior_meeting.map(is_some)`, the same as `interiors_meeting`). The two
new arms only `extend` findings in a branch that pushed nothing before. `confirm_only` classes both new
variants `NotConfirmed` (confirm_only.rs `reading`). `meets` and the full census pass `Unread`, so they are unchanged.

## Claim 2: one wedge test, one span. HOLDS for verdicts (likely); findings can differ (NOTE 1)
Records are canonical (`Contact::of` sorts the cells), and `wedges_overlap` probes both wedges each way, so
order and orientation cannot matter. The witness is the same point on either axis. The gate reads
under fewer conditions than pass 5 (census.rs:5428–5442): pass 5 reads the sides only when the overlap is
certified (both bounds backed) and no aligned face pair holds it. **NOTE 1**: a recorded overlap with an
unbacked bound refuses `UnrecordedContact` at 3′ and `CoincidentWedgesOverlap` at the gate. One an
aligned pair holds refuses as interference at 3′ and as wedges at the gate. Both sides refuse in each
case, so no verdict differs, but "the gate refuses alike" holds for the verdict, not the finding. I built no probe.

## Claim 3: `Sides::Unread` is sound where passed. HOLDS (likely)
- Full census: every recorded line overlap reaches `ee_collinear_lane`. `absorb` skips no pair, and
  `recorded` makes it certified unless a bound is unbacked, which refuses. A recorded curved overlap always
  reaches `curved_overlap_sides` (5646–5658). The one skip, an aligned pair holding the touch, is a refusal in
  its own right. So I found no recorded overlap that the census confirms and that neither pass reads.
- `meets`/`faces_touch`: three call sites, all in `boolean/records.rs` (1048–1050, 1091–1109), plus one census test. Each
  decides whether a record lands, and a landed record reaches the result's gate, which reads its sides.
  No door acts on sides through them.

## Claim 4: "Tier3Prime on a body with a recorded wrong-side pair is impossible". MINOR 1, overclaims (sure)
It is true for **line overlaps** only. Exceptions: a recorded crossing at a point, and the vertex,
edge–face and point records (the PR and the row disclose these elsewhere). It is also **not** true for
curved runs in general: `curved_overlap_sides`' own doc (census.rs:6665–6672) says an overlap strictly
between the three read points "is not read here". Separately, `Bar::of_gate` (validate.rs:11105) gives
`Tier3Prime` whenever the record list is non-empty and confirms, so an **unrecorded** wrong-side pair
(the slit keel's shared bounds) beside any benign record finishes `Tier3Prime`. The README sentence is
scoped correctly; the PR's bolded line and the "after this" framing are not.

## Claim 5: the removals are clean. HOLDS (sure)
`rg 'curved_interiors_meet|reads_meet'` over the whole tree (benches, demos, tools, python included) finds only
docs/dual-review-log history rows. The test call sites now read `interiors_meeting`/`interior_meeting`.

## Claim 6: the 21 moves and the ruling. Conditions 1, 2 and 4 HOLD; MINOR 2, DEMONSTRATED
- `LineWedges` stays live on an unrecorded overlap: `subtracting_a_slit_tool_refuses_where_it_keeps_the_slit`
  pins it exactly (a_doubled_line_does_not_revert.rs:176–190) and passes. The pairs are named for all 21 rows. Each
  site has its invariant line, or the helper's doc. CI at step level: `test (kernel)`/`(app)`, default-eps,
  1e-6/1e-12 and the edited slow-set steps are green. The full slow set did not run ("an all-tier run that seeds no crate"), and the
  python and demos jobs were skipped by the change filter (NOTE 5).
- **MINOR 2: `refuses_the_overlap` cannot fail either way** (union_flush_onto_edge_contact.rs:2005). It
  does not choose its expectation from what the result records; it accepts `LineWedges{Overlap}` **or**
  an all-`CoincidentWedgesOverlap` `ResultInvalid`, whatever the body holds. It has **four** sites
  (521, 1118, 1526, 2049), not three. 1118 is the single deterministic `cutter ∖ pinch` row the table pins.
  - **Demonstrated, M1** (`confirm_only` passes `Unread`): 13 of the 53 rows red. **No `union_flush` row reds.**
    The 8 `union_flush` rows the table lists as moved pass with the gate reading no sides.
  - **The PR's "both answers occur across the file's lenses and prisms" is false.** With a probe in
    each arm, at the head, all 57 helper calls take the gate's arm and none takes `LineWedges`,
    identically at eps 1e-9, 1e-6 and 1e-12. The `LineWedges` arm is dead, and so is the doc of
    `lens_against_the_cube` (:2022–2029) that describes it.
  - So 8 of the 21 re-pins are loosened, not re-pinned, and nothing in that file goes red if the gate stops
    reading sides.
- **MINOR 3: the public error move is larger than listed.** `LineWedges` is `Refusal::Limit`, a
  `[failure.taxonomy]` row-2 "not built". Its message says "the re-pairing it needs is not built" and ends
  with `NOT_YET_ENDING` (boolean/mod.rs:6588–6593, 5467). `ResultInvalid` is `Aborts`, documented as "a defect in what
  the door built, a wrong verdict of the validator's own, or a reading in band" (4705–4714), and its
  message is "the Boolean's result is not a finished body". For these 21 bodies a caller loses the
  not-yet recourse and sees a door-defect class. No downstream reader of `BooleanError::refusal` exists
  outside topo (grep of editor-core and pncad-py), so nothing breaks, but the "Public error moves"
  heading lists the tag and not the class or the message.
- The class claim (refusal to refusal, none from finished/`Embedded`) holds: every old assert was a
  `LineWedges` refusal. **`from`/`to` (NOTE 2)**: no structured consumer exists. The only reader was
  `LineWedges`' Display ("on the line from {from} to {to}"), so the user-facing message no longer names
  the span. The rows that checked the span's ends now check its middle and no longer assert its extent.

## Claim 7: M6–M9 survive every gate row. HOLDS as stated; premise narrower than written (NOTE 3, unsure)
I found no door that builds a face turning along a **circle**. A torus meridian and a sphere's small circle
both keep a constant sheet angle in the circle's frame, so a Villarceau circle or a spline is needed, as
the issue says. But `curved.rs` serves "every carrier kind", and an **ellipse** run does turn. Take
cylinder 1 and cylinder 2, radius b, their axes tilted ±θ, which share one plane section (an ellipse). Their sheets are
tangent at the minor vertices and swap between them. So A = (below P, inside cyl 1) and B = (below P,
outside cyl 2) read overlapping about one major vertex and disjoint about the other. A run whose two
ends and meeting lie in the disjoint half passes the three-point read while overlapping between them.
I did not build it, and I do not know whether a door reaches it. The issue file
`work/censusread/no-gate-row-tells-a-curved-runs-meeting-from-its-ends.md` exists and says what was asked,
but its "Why" ("every curved run a suite reaches lies on a circle") should name the ellipse as a candidate row.

## Claim 8: the measurement. Placement HOLDS (sure); meaning weaker than offered (NOTE 4, likely)
The `TMPSIDES` print sits in `confirm_only` after `confirm_records` and before classification, the only
`Sides::Read` path, so every refusal of the new reading prints. But:
- It was measured on `0a36987332`, **before** main was merged in, and that merge is what moved the six
  `union_flush` rows.
- `census.sh` runs `sweep` tests chosen for the embedding gate (`TMP_GATE`): a closed conic, parallel
  cylinders, blends and the like, not coincident-line bodies.
- The print counts findings, not reads, so 0 cannot tell "read and disjoint" from "never read".

"No verdict moved in that set" is true. That 0 "could have been non-zero" is not shown.

## Claim 9: the sweep. HOLDS (likely)
My sweep, shaped differently: every **reader of an edge–edge record**, meaning `ee_recorded(`, `.edge_edge()`
and `ContactKind::EdgeEdge`, rather than `confirm_*`. Extra hits:
- `Declared::at_conventional` (census.rs:1466–1469): a recorded pair backs a vertex touch at a conventional vertex.
- `edge_face` cuts at census.rs:3901/3909: a recorded crossing backs an edge-through-face cut.
- `ee_crossing_lane` (6206): returns on a recorded crossing.

All three are census-side (tier 3′), not the gate, and all read no sides. That is consistent with "a recorded
crossing reads no side", which the row keeps. The PR's pattern could not see them; they belong on the row's crossing bullet.
Blind spot of mine: consumers that read records through `ContactRecords::rows()` generically.

## Claim 10: the README sentence. HOLDS (sure)
It says the gate reads an edge–edge overlap's wedges "as tier 3′ does" and a crossing for its meeting alone.
Nothing more.

## NOTE 6: the 1.05 s row. The attribution holds (sure)
Main's open `work/green/a-box-top-graze-row-runs-at-1-1-s-on-the-pr-gate-and-reds-a-pr-off-its-path.md`
records 1.10 s on 12-01, and 1.245 s / 1.258 s on another PR's head and base, before this PR existed.
The PR's slow-set move resolves that issue but neither cites nor closes it, so a second lane may move it again.

## Style
Questions exercised: Q1 (prose grep over the diff, plus enum and reader parallels), Q2, Q3 (M1, probe), Q4,
Q5, Q7, and Q8 only partially. census.rs is 24 251 lines; I read confirm_only.rs whole and about 1 200
lines of census.rs around every hunk. Q6: no disclosed deviation lacks a schedule.

- **S1, Q4 (sure)**: census/confirm_only.rs:221. `reading`'s comment files `CoincidentWedgesOverlap(Undecided)`
  under "No finding of the confirmation direction today: each is a defect of the body, which tier 3 refuses
  before a record is read". As of this PR both are the confirmation's own findings. The doc rotted; the code is right.
- **S2, Q4 (sure)**: census.rs:11962–11964. `interiors_meet` is still documented as "the question an
  edge-edge record's confirm pass asks", but the confirm now calls `ee_meeting` directly.
- **S3, Q1 (likely)**: census.rs:11951 `enum Sides { Read, Unread }` beside census.rs:11596 `enum Reading
  { Record, Presence }`. Both spell what a confirm caller asks of a record, one for edges and one for faces.
  `RecordConfirm::meets` passes `Sides::Unread` while `faces_touch` passes `Reading::Presence`, and the full
  census passes `Reading::Record` but `Sides::Unread`. confirm_only.rs has a third `Reading`. This is the
  "second spelling of which caller reads sides" the brief asked about.
- **S4, Q1/Q7 (likely)**: boolean/ops.rs:6736 `coincident_wedges_disjoint` (the `LineWedges` read) now runs only
  after the finish gate has read every recorded pair. That leaves two readers of one fault in sequence,
  and the less specific one (no span, no not-yet recourse) wins wherever a record exists. That is MINOR 3's cause.
- **S5, Q7 (unsure)**: census.rs:11916–11917 and 11466. Packing `(a, b)`, `(band, sides)` and `(region, sides)`
  into tuples to stay under clippy's argument count hides the arity rather than reducing it.
- **S6, Q2 (likely)**: census.rs:11956–11959. `Sides::Unread`'s doc says passes 5 and 5′ "read every certified overlap's
  sides". They skip one held by an aligned pair (5435–5441, 5651–5655). The skip is sound because
  interference refuses, but the sentence is the premise `Unread` rests on and it is not literally true.
- **S7, Q3 (likely)**: one class with MINOR 2. Any assertion written as an `or` of the old and new refusal is
  the same shape. A read of the other re-pinned hunks found none (each matches one refusal); I did not mutate them.
- **S8, Q5 (sure, positive)**: the diff moves `confirm_records`' doc off `TRIM_OUTSIDE_THE_CONTAINMENT_DOOR`,
  where it had been stacked onto a const's doc.

## Appendix: delta (fix head 94eaac68df: c858ae16f5 + main)

**Verdict: LAND.** 0 MAJOR, 0 MINOR, 3 NOTE. Every finding above is taken or explicitly left, as ruled.
Executed: topo `all` rebuilt at 94eaac68df, and the 53 rows run there green. M1, M10 and M11 run
singly; the other claims checked by reading and diff.

1. **(b)'s premise HOLDS (likely).** `coincident_wedges_disjoint` reads `&Body` alone. `finish::fed`
   has already run `complete_in_place` on that body (tiers 1–2, then pcurves), and `finish` completes
   the same bits again, so the line read and the finish see one body. **The split is the right one (likely).**
   An undecided read keeps main's order (finish first, then `line?`), so its answer is main's
   exactly. An overlap is the one definite fault, and it is now answered as the limit it is. The lamina
   row's tier-3 `LaminaWedge` is the honest answer: the degenerate wedge is the body's defect, not
   an unread pair, and M11 shows the split is what keeps it. **NOTE A**: relative to main, a body
   that carries both a line overlap and an unrelated tier-3 finding now answers `LineWedges` rather
   than `ResultInvalid`. The line read also now runs after tiers 1–2 only, not 1–3. Its premise
   (`edge_geo` resolving links) needs only tier 1, so I found no panic path, but `census_fault`'s
   message ("gated through tiers 1–3-local") is no longer this caller's premise. No row shows either effect.
2. **Mutants: as reported, run.**
   - M1 (`confirm_only` passes `Record`) reds the 3 topo gate rows (unequal pinch, slit keel, hair-apart)
     and no Boolean row. The 4th gate row, the curved pinch, is in sweep; I did not run it this round.
   - M10 (the overlap waits for finish) reds all 18 topo rows of the 21. The other 3 (sweep `ring_carry`, the two
     editor-core rows) were not run.
   - M11 (every line refusal first) reds `boolean::ops::tests::the_result_gate_refuses_what_only_tier_3_sees`.
3. **HOLDS (sure).** The 7 reverted test files are byte-identical to the merge base with main
   (`4340135ab1`), `refuses_the_overlap` is gone, and pncad-py and editor-core are not in the diff.
   `a_pinch_of_unequal_bricks…` pins main's `LineWedges` again. MINOR 2 and MINOR 3 are closed by removal.
4. **S3: acceptable, a mild new conflation (likely).** `Reading` now carries two axes in three values:
   the class (`Record`/`Presence`) and the edge sides (`Sides`). It is sound today: the face paths
   only test `== Presence` (census.rs:11744) and `confirm_patch` matches `Record | Sides` exhaustively
   (13510). **NOTE B**: the trap is a future `reading == Reading::Record` check, which would silently
   exclude the gate. One spelling beats two parallel enums; I would keep it.
5. **HOLDS (sure).**
   - MINOR 1 is scoped in the PR body (line overlaps only, exceptions named).
   - The `Bar::of_gate` evidence is on `tier-3-hands-a-coincident-tie-to-the-gate.md`.
   - NOTE 3 (the ellipse) is on the M6–M9 row.
   - NOTE 4 is restated in the body.
   - The Claim-9 hits are on the censusread row's crossing bullet.
   - S1: both variants are moved to the confirmation's arm. S2: the stale clause is removed.
     S6: the aligned-pair skip is now said in `Reading::Record`'s doc.
   - **NOTE C**: the PR body's M6–M9 paragraph still reads "on every curved run a suite reaches,
     the faces at the circle are surfaces of revolution". That is true of the suites, but the row now
     names the ellipse and the paragraph does not.
6. **HOLDS (sure).** The box-top graze row's slow-set entry is the one nextest line left in the diff
   against main. The 4 removed entries sit in files no longer edited, so they fall back to the 1 s bar,
   which they meet at 0.25–0.37 s. The `work/green` row is closed, citing the move. CI on 94eaac68df is green.
