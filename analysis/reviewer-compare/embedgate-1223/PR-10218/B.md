# Review report, PR 10218

**Verdict: APPROVE-WITH-FIXES.** Head 4748971355, base ac6cd8c0a6. I found no false certificate and no wrong tie. The fixes are one missing test assertion and some prose.

## Claims

1. **Each way's parting: holds (run).** I compared `read_meeting` / `self_ties` with curves sampled numerically (sign, κ·s²/2, ray, `from_start`, arm).
   - Line on arc: 5 spans, reversed edges included, arms down to 1e-3.
   - Two arcs bending apart: radii 0.05 to 3, rim vertices turned.
   - Two arcs bending alike: radius difference 1 down to 1e-10.
   - One line tangent to two and to three rims (several cuts in one edge): every tie right, `Embedded`.
   - Splines never reach this code: `cuttable` admits lines and circles only.
2. **In band refuses: holds (run).** Arcs alike to 5e-9 or less refuse (`EdgeMeetingUnread` or `EdgeCurve`). Two unit rims with a rim vertex 9.6e-5 from the touch refuse `EdgeMeetingTangent`.
3. **Gap: holds.** Dropping it turns `a_tangency_undecided_one_way…` red. In 25 poses with the line turned by up to 2e-8, the sine at the tied point was at most 1.1e-16, so no tilt escaped the count.
4. **The question: no false certificate (run).** My oracle was the greatest depth common to the drum and the wedge, found by nested search.
   - About 570 random near-critical poses, plus 72 pushed in by 0.5 to 8 ε. About 230 of the 570 had their tie built by hand, past the census, to press the question alone.
   - None with depth past ε was certified. In the 72, the deepest certified was 0.47 ε.
   - I ran small pair budgets (250 to 500), so many refusals are `Budget`. That does not weaken "none certified", but it says little about good poses near ε.
5. **Other records: holds.** The refactored `leaving` gives the same values as before (inspection). In topo's fast set (ci profile, 1e-9), the base has 12 red of 5,935 and the head 12 of 5,938, the same twelve by name.
6. **Transforms: holds (run).** In 12 random turns and mirrors, the carried tie equals one read afresh on the image to 1e-15, sides and `from_start` included. The body is right that the vectors-only mirror mutant is no defect. The two real mirror defects I tried (parting negated without the swap; nothing carried) do go red, after 45 to 68 s. I found no scale door for bodies, so scale is untested.
7. **Rows.** 17 mutants run. All went red or ran past my 80 s limit, except the harmless mirror one and the one in NOTE 2. Reading the arm at one bound only is caught by older `tied_vertex` rows.
8. **Prose:** see below.

## Findings

**MINOR 1. No test asserts `EdgeMeetingTangent` any more** (sure; by grep over all `.rs` files). Both rows that named it were replaced. `record_ties.rs:3752` cites it in its doc, but line 3770 checks only that `unread` is not empty, and the doc says the census mostly refuses first. So `census/ties.rs:383` could answer another kind and stay green. A pose that reaches it: two unit drums side by side, rims tangent, one rim's vertex 9.6e-5 rad from the touch.

**MINOR 2. Every arc–arc pair I asked of the question is tied and then refused** (sure, run). Two drums side by side (r = 0.3, 3) and a bored plate on the drum (r = 1.3, 1.05, 1.001, 1.00001) are valid. Tier 3′ passes them with no side refused, and the question answers `Uncertified`, `Departure`, on the two coplanar faces. They refused before too, so this is no regression. The plate case is on `two-faces-tangent-to-a-plane-through-their-vertex-have-no-separator` ("bending one way"). The side-by-side case bends apart and is not on that row. The body and README:698–714 read as if tangent edges in general now pass.

**NOTE 1. `tied_vertex.rs:453` claims too much** (sure, inspection). "A kept tie's second side is past the band … with the offset counted" ignores a tilt: a sine left undecided also gets here, and its displacement at the arm is not counted. The sines I saw were about 1e-16, so this is wording.

**NOTE 2. The undecided-sine branch has no row** (sure, run). Refusing when `crosses_at_first_order` is `None` leaves all 62 rows I ran green. It may be unreachable at `f64` for a line and an arc.

**NOTE 3. The arm is not what the prose says** (sure). README:706 and `validate.rs:3131` say "to the nearer of the two edges' ends". The code takes the lesser of the two pieces' extents, from below. On a nearly closed rim the far way's end is beside the touch, while the arm is close to the diameter. The code is right.

**NOTE 4. A tie could be dropped silently** (likely harmless). `clearance.rs:7430` flattens a `None` from `Tie::crossed`, so a way whose arm does not cross is lost without a word. The pair then refuses, so it is safe but not loud.

**NOTE 5. Stale text** (sure). `rest_facts.rs:582` and `clearance.rs:6849` still say "Two **line** edges" for meetings, and `validate.rs:3136` says it for `EdgeMeetingOnTiedEdge`. `the-question-cuts-no-circle-rim…md:55` still says the line–arc touch refuses `EdgeMeetingTangent`, though line 58 was updated.

**NOTE 6. The body says three slow rows; `nextest.toml:2470` excludes four**, the transform row among them. So the rows that assert `Embedded` over a tie as read are outside the fast set.

The README edit changes no ratified decision that I can see. It does replace "A tangent meeting of a curved edge refuses", and the body could say so in one line.

## Ratings

- **Idiom and structure: 4.** `MeetingPart` makes an unread tangency impossible to state, and no reader of ties changed.
- **Test quality: 4.** The content and pieces rows kill nearly every mutant. The typed refusal is unasserted.
- **Honesty of docs and comments: 4.** Limits are disclosed well (the 15 tests, what was not run). Points off for NOTES 1, 3 and 5.

## Style

Marked * where it matters most.

- *`rest_facts.rs:100`, `:203`, `:606` (sure): `TiedVertex::from_start` now has two meanings, "leaves at its edge's start" and, for a meeting, "goes along the parameter". The public accessor's doc states only the first. A reader who takes a meeting's tie for a vertex's would look at the edge's end.
- *`injective.rs:1253`, `:23630`, `:23639` (sure): `Tie` and the `Fact` readers are still documented as what "tier 3 kept", though a record now brings some. Probably one of a class: look at every "tier 3 kept" near `held_to_facts`.
- `tied_vertex.rs:99` (likely): `leaving_from` writes out again the walk's sign rule that `EdgeCurve::walk_tangents` and `walk_departure_deriv2` hold.
- `rest_facts.rs`, `moved` and `turned` (likely): the same two loops over meetings and ties, side by side. A third kind of kept tie has to be added to both.
- `injective.rs:1605` (sure): the test helper `tied_ends` returns an unnamed `(f64, f64, f64)`, reads the ray's x alone, and shares its name with the unrelated `Rim::tied_ends`.

**Questions exercised:** Q1 (by reading, no systematic copy search), Q2, Q3, Q4, Q5, Q7, Q8. Q6 only for what the body discloses.

## Not checked

- 1e-6 and 1e-12; `Interval`, beyond the one new union row
- sweep, step-import and editor-core
- the body's table of 15 tests, its timings, and the two new tracker findings beyond reading them
- the slow set beyond this PR's rows
- two rims in two different planes
