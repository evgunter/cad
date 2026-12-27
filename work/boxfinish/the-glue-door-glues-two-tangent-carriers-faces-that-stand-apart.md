---
id: the-glue-door-glues-two-tangent-carriers-faces-that-stand-apart
kind: issue
title: The glue door glues two faces on tangent carriers that stand apart, so a box parts and some f64 unions refuse
status: closed
opened: 2026-12-27
priority: P1
cost: M
closed: 2026-12-27
---

`glue::distinct` glues a pair of faces whose carriers touch along a line (`verify_distinct`). It asks whether the two
faces' extents ALONG the line meet, and not whether the line lies on both faces. So two faces that stand apart are
glued wherever their axis boxes meet. The same was mended for two faces on ONE carrier by asking whether they meet
(`census::one_carrier::stand`, PR 10725, `work/attempts/two-bodies-on-one-plane-that-never-touch-refuse-a-leaf-as-a-turn-where-only-its-boxes-meet.md`).

**Over a box, a document refused** (`editor_core::drive`, ε 1e-9). A rod of radius 0.25 about (1.25, 1.75), united
with a prism over (1, 0.5), (2, 0.5), (1, 1.5 + v). They are 0.1 apart at every member, and their boxes come to meet
at v = 0. Nominal v = -5e-4, box from -9e-4 to 1e-4: refused whole as `FlipCrossing`, `bool_glue_pairs` `[4, 4]` from
`Clear` to `Stands`, with no split. Nothing turned, so the reason given is wrong too.

**At `f64`, unions refused.** A rod inside a thicker one, touching its wall along one line, refuses
`CurvedPierceUnsupported`: quarter walls that stand apart are glued as well as the two that touch. Radius 0.25 about
(0.75, 0.75) and 0.75 about (0.75, 1.25); radius 0.25 about (1, 1.25) and 0.5 about (1, 1.5), each of four quarters.

**No output was found to hold the false glue**: no row, no contact, no glue verdict (`touched` keeps a row only
where the faces meet).

**Drawn** (`crates/sweep/probes/touching.rs` at 10024a4c109, on PR 11821's branch; taken out in the next commit): two
bodies on a half-unit lattice, 5,881 scenes, three members each. 1,133 of 6,023 tangent glues are of faces that
`census::faces_apart` shows apart. The lattice favours tangency, so that is no rate for documents.

**The cure tried there:** where a glue was found, `faces_apart` is asked, and shown apart is `CandidateRead::Clear`
with no glue. Of 960 members with such a pair, 956 keep their body, rows and contacts, 4 are refused before and
build, and none builds before and refuses. Both poses' records are equal at every member. Holding the fact and only
reading `Clear`, as the one-carrier pair does, does not cure it: the leaf then holds 290 verdicts where a member
whose boxes miss holds 2.

**`stand` does not answer for two carriers**: a vertex off the other carrier leaves it unsettled, and its argument by
the boundaries needs one surface.

**Left by that cure:** two faces that no direction parts, and whose tangent line is not on both. A touch along an
edge is a meeting and stays glued.

**Built** as `census::one_carrier::stand_along`, asked wherever the glue door finds a tangency along a curve. What it
leaves is `work/boxfinish/two-tangent-faces-that-no-direction-parts-are-glued-though-the-touch-lies-on-neither.md`.

**The false glue also gave the crossing layer a one-sided cover**, by which an edge of one face was read off the
other's carrier. Without it that edge is read off the face by its walk (`boolean::carrier_touch::off_face`), whose
last pieces beside a tangency always read in band. They stayed on the record beside the answer, so nominals that had
left nothing open left four to eight readings (`CarrierTouchRead::PieceClear`). A window shown off the face now
leaves nothing of its walk: which pieces decided and which read in band differs from member to member.

**Closes when** the document above certifies, the rod in a rod unites, and each is held by a row.
