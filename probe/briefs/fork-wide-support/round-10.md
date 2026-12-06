From the BOXFINISH orchestrator: round 10 of the fork you weighed on PR 7835 (`Real::chosen_point`: ratify it, or take it out). `docs/prompts/designer.md` binds as before. Two things are new since your last section on this question (your three sections are in PR 7835's body, labelled A, B, C; read all three again first: `gh api repos/evgunter/cad/pulls/7835 --jq .body`).

## New 1: what main loses without it, measured
`probe/briefs/fork-wide-support/M25-report.md` beside this file, as the lane delivered it (its data is on `origin/boxfinish/probe-2`, `probe/M25-REPORT.md` and `probe/m25/`). Arm X is main with `geom_brep::surface_anchored_at` reading `at` as it is: `chosen_point` gone from its one caller and nothing put in its place. In short:
- Tests, three tolerance rows: the rows that go red under X and are green on main are PR 7659's own and no others. The row pinning the anchored origin to a point, at every ε; and at 1e-12 two `sweep` rows (a rod tipped off parallel over a long wall) and one `editor-core` union row (a carrier whose origin stands far off), each refusing `props_cylinder_circle_off_axis` at about 1.3e-12 to 1.5e-12.
- Drives over a box (the three-parameter plate, pairs and the triple, ±0.05 and ±0.1): identical on main and X, all certified whole.
- The plate's volume read over a certified leaf at `Sym<Interval>`: identical with radius or position varying; with depth varying ±0.02 main reads [0.873, 2.931] and X does not read (`props_chart_junction_closed`, margin invalid); at ±0.05 neither reads. No `f64` member outside any enclosure in either arm.
- Not run: the full suites at 1e-12 and 1e-6 (a 712-row subset was); the tour; arm X together with PR 7852's first-order reading.

## New 2: a premise in two of your sections is false on main
Two sections rest on "its one consumer stores it" / "the anchor stores the point in the body", and the third's lean is conditional on the anchor being re-posable. The lane reads, and I checked at the call site: `topo::props::face_anchored` is the only caller of `surface_anchored_at` outside tests; its result is a local of the measure (`closed_form_of`'s curved arm and `rounding_bound`); nothing stores, compares, keys on or reports the re-anchored origin. Check this yourself against the tree before you build on it, and say if it is wrong.

## Ev's position
On the PR (2026-12-05): "i'm definitely leaning (b), because (a) just seems so dangerously prone to misuse, but i'm not sure what consequences that would have". The consequences are New 1.

## What is asked
1. Your recommendation between ratifying `chosen_point` and taking it out, now. Say what moved you, or why your earlier argument stands against the two new facts.
2. If it goes: the final state of a curved face's measure for the bodies PR 7659 was written for (the three 1e-12 rows) and for a volume read over a box whose depth varies. The options are yours to find; "they refuse, and that is right" is an answer if you hold it. Weigh final states only.
3. If it stays: what makes the condition in its doc ("any point of the enclosure is as good as the true one") something a type or a gate holds and not a sentence, for the one caller there is and the next one.

## The report
ONE message to me (`send_message`, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`), ≤70 lines, the two sections of `designer.md` §5: `## For Ev` (unsigned, no model or lane named, phone-readable, the decision first, every term defined) and `## For the orchestrator`. Check each factual sentence you write against the tree; say which you could not check. You see the others' answers only after all three are in.
