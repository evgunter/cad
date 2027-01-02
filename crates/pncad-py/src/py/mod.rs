//! The PyO3 surface. Compiled only under the `python` feature.

mod analysis;
mod assembly;
pub(crate) mod checks;
pub(crate) mod doc;
mod each;
mod expr;
mod mate;
mod measure;
mod mesh;
mod path;
mod pick;
mod place;
mod pose;
mod quantity;
mod range;
mod readback;
mod refactor;
mod resolve;
mod select;
mod step;
mod store;
mod thread;
mod trace;
mod value;

use pyo3::prelude::*;
use pyo3::types::PyDict;

use crate::errors::ErrorClass;

pyo3::create_exception!(
    pncad,
    PncadError,
    pyo3::exceptions::PyException,
    "Base class for every refusal this module raises.\n\n\
     Every subclass carries its refusal as ATTRIBUTES (LIBRARY-DESIGN \
     typed exceptions carrying the structured error, never \
     strings). The message is for humans; the attributes are the \
     contract."
);
pyo3::create_exception!(
    pncad,
    EditError,
    PncadError,
    "The document layer refused an edit (unknown node, cycle, slot \
     dimension mismatch, ...). Carries `variant`, which edit refused, \
     and `inner_variant`, the arm of the refusal that edit carries — \
     `None` where it carries none. `EvaluationError` states why the \
     second word is a second attribute.\n\n\
     The rest is the refusing arm's PAYLOAD, present on every arm and \
     `None` where that arm does not carry it: `node` and `input` (the \
     node the refusal is about, a node it names), `slot`, `param`, `name`, \
     `key`, `expected` and `found` (the dimension the door required \
     and the one it was offered), `kind`, `from_kind`, `to_kind`, \
     `found_kind` and `expected_kind` (the entity kind a selection's \
     name denotes and the one its seat reads), \
     `count`, `first`, `again`, `value`, `offered`, \
     `index` (which of a node's placement frames: a transform's step \
     or an explicit rule's listed placement), `side` (the mate side \
     whose frame offset holds that step), `path`, `value_path` and \
     `pin`.\n\n\
     ONE ATTRIBUTE PER CONCEPT. Where two arms name one concept \
     differently the concept's clearest word wins — `expected`/ \
     `found` carry `declared`/`referenced` and `measured`/`bound` \
     too. Where two arms name two concepts the same they are spelled \
     apart: a short list's `found` is a COUNT and rides `count`, \
     because one attribute carries one type."
);
pyo3::create_exception!(
    pncad,
    EvaluationError,
    PncadError,
    "A node failed to evaluate, or was poisoned by an upstream \
     failure. Carries `node` and, for a poisoning, `through` — plus \
     the two words that say what refused: `kind` and \
     `inner_kind`.\n\n\
     TWO WORDS BECAUSE THERE ARE TWO ENUMS. `kind` is the CARRIER's \
     discriminant — `revolve`, `tube`, `shell` — fixed by the node's \
     kind before any payload is read, and what a caller branching on \
     the op ladder holds. `inner_kind` is the kernel refusal's OWN \
     arm, which exists only once the carrier has said which refusal \
     it holds: `wall_exceeds_radius` under `tube`, `sliver_rim` \
     under `revolve`. Neither is a coarser spelling of the other, so \
     each is projected where it lives; folding them into one \
     vocabulary would move every shipped `kind` value and leave a \
     caller splitting words by prefix.\n\n\
     `inner_kind` is `None` where the refusal has no arms, and where \
     `kind` is already the payload's own word (a mate, part or \
     placement-rule fault reads its discriminant straight through).\n\n\
     `capped` is a `ReachedCap` where the node ran out of the work its \
     run allowed, and `None` where more work is not what it lacks: what \
     a retry at a larger `work_factor=` reads."
);
pyo3::create_exception!(
    pncad,
    ValidationError,
    PncadError,
    "A body failed a topological or geometric validator. From the \
     validate doors it carries `door`, the gate that refused, and \
     `failure_count`, how many refusals it collected; from \
     `mass_properties` it carries `reason` instead.\n\n\
     `Body.validate_geometric_measured` raises through both halves: \
     the gate's shape when tier 3 refuses, and the \
     `mass_properties` shape when the gate passed and the \
     measurement could not be made. That second refusal carries \
     `measure_refusal` beside `reason`: which arm of the measurement \
     refused. A claim on the volume that the model does not determine \
     (`\"undetermined\"`) carries the `volume` it read, the most that a \
     move of the boundary's points by less than ε would `change` it by, the least \
     `tolerance` it would hold with (for `Settle.contains` the `range` \
     it would hold with), and `eps`, a smaller ε that decides it as \
     stated, where one is known."
);
pyo3::create_exception!(
    pncad,
    QuantityOpMismatch,
    PncadError,
    "An operator applied to two QUANTITIES whose dimensions do not \
     admit it — `1 * m + 1 * rad`. Carries `op`, `left`, `right`: \
     the operator and the two dimension tags.\n\n\
     The class is the Rust type's own name. The quantity boundary's \
     operator check is not the library's only dimension check, and \
     the document layer's own refusal type reaches Python under \
     DOOR names rather than one type name: `LiteralError` from \
     literal construction and from the recorded-program lift; `ParseError` with `variant == \
     \"dimension\"` from `Doc.parse_formula`; `EditError` from \
     `Doc.apply`; and `PersistError` with `variant == \"dimension\"` \
     from `load`. Five doors, four classes — the roster with each \
     one's attribute is on `ErrorClass::DIMENSION_DOORS` in \
     `crate::errors`. Each carries the failing check's own tag, so \
     which check refused is branchable at every one."
);
pyo3::create_exception!(
    pncad,
    FmtQuantityError,
    PncadError,
    "`Length.format` or `Angle.format` refused a value: it is NaN or \
     ±∞, and a non-finite quantity has no display form. Carries \
     `variant` (`\"non_finite\"`) and `value`, the refused float.\n\n\
     Reachable, and that is why it is typed rather than asserted \
     away. `quantity`'s newtypes are plain value wrappers that \
     refuse no float, so `float(\"inf\") * mm` is an ordinary \
     `Length`; poison is stopped at the doors values LEAVE through, \
     and rendering one for a human is one of those. The recourse is \
     upstream by construction — nothing this formatter could be \
     asked differently turns poison into text — so the message names \
     the operation that produced the value."
);
pyo3::create_exception!(
    pncad,
    LiteralError,
    PncadError,
    "A value the expression layer refused: non-finite, or a count \
     written as a continuous literal. Carries `kind`, the stable tag \
     of the refusing arm.\n\n\
     Not `QuantityOpMismatch`: that one is the quantity boundary's \
     operator check, a different type. The expression layer's refusal \
     type has dimension-mismatch arms too, and it reaches Python at \
     five doors under four class names — the roster is on \
     `ErrorClass::DIMENSION_DOORS` in `crate::errors`. THIS class is \
     two of those five: literal construction, and the recorded-program \
     lift (which spells its tag `variant` rather than `kind` — filed, \
     not decided)."
);
pyo3::create_exception!(
    pncad,
    ParseError,
    PncadError,
    "`Doc.parse_formula` could not read the source as an expression. \
     Carries `variant`, the stable tag of the refusing arm, and \
     `pos`, the byte offset in the source — which for a parser is \
     the recourse, since it says WHERE to edit.\n\n\
     The arm's own payload rides beside them and is `None` on the \
     arms that do not carry it: `char`, `expected`, `found`, `text`, \
     `symbol`, `name`, `arity`/`given` (a function's declared arity \
     and the count supplied), and `kind`. That last one is the \
     dimension checker's tag, on `variant == \"dimension\"` — the \
     text door runs every smart constructor, so a reduction the \
     checker refuses arrives here rather than as `LiteralError`, \
     with the position a `LiteralError` has nowhere to put."
);
pyo3::create_exception!(
    pncad,
    EvalError,
    PncadError,
    "`Doc.eval` or `Doc.eval_count` refused an expression. Carries \
     `variant`, the stable tag of the refusing arm, plus `name` (the \
     parameter at fault), `expected` and `found` (dimension tags) \
     and `count`, each `None` where the arm does not carry it.\n\n\
     Numeric domain is NOT here: division by zero and out-of-domain \
     trig are not refusals in the expression layer — the evaluator \
     has no branches to hide them behind — and reach a caller as \
     `non_finite_result` on the finished value instead."
);
pyo3::create_exception!(
    pncad,
    PersistError,
    PncadError,
    "A save or load the persistence doors refused (bad header, \
     unparseable body, a document that fails the shared validator, \
     ...). Carries `variant`, the stable \
     tag of the refusing arm, plus every arm's payload as \
     attributes — `None` where the arm does not carry one.\n\n\
     Four arms wrap a refusal of their own (a profile-program fault, \
     a distribution fault, a snapshot invariant, a replayed edit's \
     `EditError`), and its word rides beside the carrier's on \
     `inner_variant`; the nested refusal's own payload is the inner \
     door's surface. `detail` is the underlying reporter's own words \
     wherever an arm has one, `document` the document's recorded ε \
     wherever an arm reports it, and `site` the kernel's prose for \
     where a non-finite float sits."
);
pyo3::create_exception!(
    pncad,
    ExportError,
    PncadError,
    "The document-layer export door refused. Carries `variant` and \
     `node`; a poisoning adds `through`, a wrong-kind value adds \
     `kind`."
);
pyo3::create_exception!(
    pncad,
    TessellateError,
    PncadError,
    "The tessellator refused a body. Carries `variant`, the stable tag \
     of the refusing arm, plus the arm's numbers as attributes \
     (`value`, `bound`, `requested`, `note`; `None` where \
     inapplicable).\n\n\
     The offending face or edge is an arena KEY and does not cross — \
     the curation exists to keep those unnameable — so a refusal names \
     WHICH arm fired and, where the arm carries one, the number that \
     makes it actionable. The message is the tessellator's own prose; \
     the tag is the branchable part."
);
pyo3::create_exception!(
    pncad,
    StlError,
    PncadError,
    "An STL export refused. Carries `variant`, the stable tag of the \
     refusing arm, plus the arm's payload as attributes — `None` \
     where the arm does not carry one.\n\n\
     Four Rust refusals share this class because they refuse the same \
     CALL: the writers' door, which reads whether each solid's mesh \
     bounds a region (`unbalanced_edge`, `winding`, `triangle_side`, \
     `index_out_of_range`, `not_finite`); the writers' own `StlError` \
     (`no_triangles`, `degenerate_triangle`, `too_many_triangles`, `io`); and the two \
     validated option newtypes, which are keyword arguments here — \
     `solid_name_unrepresentable`, `binary_header_too_long`, \
     `binary_header_sniffs_ascii`. The tags share one namespace, so \
     which refused is readable off `variant`.\n\n\
     The payload: `triangle`, `index`, `count`, `character`, `len`, \
     and `detail` — the underlying reporter's own words, whether \
     that reporter is the output sink or the UTF-8 decoder — and, for \
     a mesh that bounds no region, `chordal` (δ), `edge`, `forward`, \
     `backward`, `at`, `winding`, `patch`, `behind`, `front` and \
     `patches`."
);
pyo3::create_exception!(
    pncad,
    StepImportError,
    PncadError,
    "A STEP text the importer refused, or one that parsed to a \
     non-solid. Carries `variant` — the importer's own refusal tag, \
     one word per arm — or `wireframe`, which is not a refusal at \
     all: the file parsed, to something this door does not adopt. \
     Carries `promoted_kind` beside it, present on every arm and \
     `None` where that arm does not carry it.\n\n\
     `recognition_ambiguous` neither forwards nor withholds. The word \
     names the CONDITION — a face that cannot import without \
     promotion sits on a surface whose recognition estimator is \
     ill-conditioned at the file's own tolerance — and \
     `promoted_kind` says which analytic kind's estimator declined, \
     one of `plane`, `cylinder`, `cone`, `sphere` and `torus` (the \
     cylinder's is the one estimator with a conditioning margin, so it \
     is the one that declines). The two lead different places: a plane \
     that will not certify is a flatness question at the import \
     tolerance, a cylinder that will not is an ill-conditioned axis \
     and wants more of the patch. The entity ids and the conditioning \
     margin are in the message."
);
pyo3::create_exception!(
    pncad,
    PathError,
    PncadError,
    "The PATHS authoring algebra refused the geometry AT THE CALL \
     SITE (junction check, `NoCornerForFillet`, the tangent-line \
     close, a nonpositive radius, ...) — the same refusal the Rust \
     surface returns, raised where the verb was written. Carries \
     `variant`, the stable tag of the refusing arm."
);
pyo3::create_exception!(
    pncad,
    SelectRefusal,
    PncadError,
    "A selection query `select_where` could not answer — the same \
     typed refusal the Rust door returns (an in-band decided margin, \
     a tied name whose candidates disagree, a distance from a face \
     that is not a plane, \
     ...). Carries `reason`, the stable tag of the refusing arm, plus \
     the arm's payload as attributes (`None` where inapplicable)."
);
pyo3::create_exception!(
    pncad,
    IdentityError,
    PncadError,
    "A document identity could not be minted: the OS entropy source \
     refused. Identity is never defaulted — two documents sharing an \
     id are the same part, and a workspace refuses to hold both — so \
     the refusal is surfaced. Carries `variant`."
);
pyo3::create_exception!(
    pncad,
    WorkspaceError,
    PncadError,
    "The workspace store refused. Carries `variant`, the stable tag \
     of the refusing arm, and the arm's payload as attributes — \
     `path`, `id`, `first`, `second`, `wanted`, `found` — each \
     present on every arm and `None` where that arm does not carry \
     it.\n\n\
     The arm the store exists to make loud is `not_held`: a reference \
     names a VERSION, and a store that never held that version refuses \
     with `wanted`, and the document's head as `path` and `found`, \
     rather than resolving to other content. \
     `pncad.NOT_HELD_RECOURSE` is the recourse sentence its message \
     ends on. A save whose head another writer moved refuses \
     `head_moved`, ending on `pncad.HEAD_MOVED_RECOURSE`."
);
pyo3::create_exception!(
    pncad,
    MateError,
    PncadError,
    "The mate solve could not place a copy. Carries `variant`, the \
     stable tag of the refusing arm, and `fault` — the `MateFault` \
     VALUE, which carries the arm's payload.\n\n\
     The solve itself is TOTAL and never raises: a refusing bundle \
     must not fail an unrelated one, so `solve_document` records the \
     fault per placement and `SolvedPoses.fault` hands back the same value \
     this exception carries. This class is raised only where an \
     answer is a pose or nothing — `SolvedPoses.placement`. One \
     payload vocabulary, so the value and the exception cannot \
     disagree."
);
pyo3::create_exception!(
    pncad,
    ProductError,
    PncadError,
    "The whole-document gather refused. Carries `variant`, the stable \
     tag of the refusing arm, plus `node`, `through` and `read` (the \
     product slot's read, on `stranded_product`; `None` where the arm \
     does not carry them).\n\n\
     Its message names each node as the evaluation's own document \
     holds it (its label and tag, or its kind and tag with no label): the document the gather was taken \
     of. `node` and `through` carry the full ids.\n\n\
     A product is the body the document's product slot reads, \
     gathered whole or not at all — there are no partial products."
);
pyo3::create_exception!(
    pncad,
    SplitError,
    PncadError,
    "The `split` refactoring refused. Carries `variant`, the stable \
     tag of the refusing arm, plus its payload as attributes \
     (`node`, `consumer`, `input`, `param`, `name`, `id`, `mate`, \
     `moving`, `staying`), `None` where inapplicable."
);
pyo3::create_exception!(
    pncad,
    InlineError,
    PncadError,
    "The `inline` refactoring refused. Carries `variant`, the stable \
     tag of the refusing arm, plus its payload as attributes \
     (`node`, `by`, `name`, `param`, `key`, `host_epsilon`, \
     `part_epsilon`), `None` where inapplicable.\n\n\
     Inline crosses the SAME document seam evaluation does, so a \
     reference that will not resolve refuses under the seam's own \
     tags — `part_not_held`, `part_epsilon_seam`, \
     `part_unresolved` — the ones `EvaluationError.kind` already \
     speaks. A pin the store does not hold is refused here, never \
     silently retargeted."
);
pyo3::create_exception!(
    pncad,
    FlattenError,
    PncadError,
    "The `flatten` refactoring refused. Carries `variant`, the stable \
     tag of the refusing arm, plus its payload as attributes \
     (`node`, `by`, `name`, `param`), `None` where inapplicable."
);
pyo3::create_exception!(
    pncad,
    UpdateError,
    PncadError,
    "A whole-document pin update produced no edit list. Carries \
     `variant` (`no_such_reference` or `already_pinned`), `id` — the \
     document id, which both arms name because \"which part did you \
     mean\" is the only question an author can act on here — and \
     `pin`, the pin every site already names, on `already_pinned` \
     alone."
);
pyo3::create_exception!(
    pncad,
    ReadbackError,
    PncadError,
    "A read-back door could not say what a name denotes or where it \
     sits. Carries `variant`, the stable tag of the refusing arm, \
     plus the arm's payload as attributes (`node`, `through`, \
     `candidates`, `wanted`, `found`, `index`, `payload`, \
     `carrier`), each present on every arm and `None` where that arm \
     does not carry it.\n\n\
     Two refusals share this class because they refuse the same \
     CALL — \"where is the entity this name denotes\". The name \
     half resolves the name against the evaluation \
     (`no_such_name`, `ambiguous`, `wrong_kind`, `whole_body`, \
     `no_bodies`, `no_such_body`, `several_outputs`, the node \
     ladder); the GEOMETRY half reads the carrier and arrives \
     under its own tags, not a wrapper tag (`dangling_entity`, \
     `no_canonical_frame`, `no_carrier`, `pending_surface`). \
     `dangling_entity` is a \
     stale or foreign handle.\n\n\
     `ambiguous` is the one to read twice: a tie is a naming success \
     and a referencing failure, and the door refuses rather than \
     picking a candidate. `Evaluation.denotation` is how a caller \
     asks BEFORE reading a frame."
);
pyo3::create_exception!(
    pncad,
    HitTestError,
    PncadError,
    "A hit test could not answer. Carries `variant`, the stable tag of \
     the refusing arm, plus `node`, `through`, `kind`, `body` and \
     `hits`, each present on every arm and `None` where that arm does \
     not carry it.\n\n\
     A MISS is not this. The ray hitting no offered triangle is \
     `None`, typed, and an error is never flattened into it — so \
     catching this class never means \"nothing was there\".\n\n\
     Four arms are the standing ladder, spelled exactly as \
     `ReadbackError` spells it (`node_not_evaluated`, `node_failed`, \
     `node_poisoned`, `node_members`): a mesh displayed for a node this evaluation did \
     not produce cannot belong to it. `unnamed` is a KERNEL BUG \
     report — the node evaluated and the entity has no name in its \
     table — and it carries the entity's `kind` and `body`, never its \
     arena key.\n\n\
     `ambiguous` is the tie BETWEEN FACES, and it is the one to read \
     twice: the ray met several faces the run's band does not order — \
     each crossing within K·ε of another's face, as at a cube's shared \
     edge, a corner, or two coincident faces — and the door names them \
     all rather than choosing on a rule you did not ask for. `hits` \
     is the list of `PickHit`, one per tied face, each of them TRUE \
     and complete. Several triangles of ONE face are not this: they \
     are one answer, at the least `t` among them.\n\n\
     `across_spaces` is a pick whose targets live in different \
     spaces: no ray meets both, so nothing orders their hits.\n\n\
     `NodePick.patch_names` answers with instances of this class IN A \
     SLOT rather than raising: one naming-emission bug must not cost a \
     consumer the names of every other patch it is drawing. It and \
     `boundary_names` RAISE this class for a refusal of the whole \
     call — the pairing, or the standing — under the same words; their \
     message says a name lookup refused, because no hit test ran."
);
pyo3::create_exception!(
    pncad,
    NodePickError,
    PncadError,
    "A pick index could not be built. Carries `variant`, the stable \
     tag of the refusing arm, plus `node`, `through`, `kind`, `body`, \
     `hits`, `index_variant`, `patch`, `triangle` and `index`, each \
     present on every arm and `None` where that arm does not carry \
     it.\n\n\
     `not_a_body` and `no_such_body` are different states and stay \
     apart: a profile, declaration or mate NEVER draws, while a \
     node that draws nothing today (an annihilated boolean, an empty \
     split side) draws again after an edit.\n\n\
     Two arms FORWARD rather than wrap. The standing ladder arrives \
     under the tags `HitTestError` answers with, because it is the \
     same standing; a tessellation refusal arrives under the tessellator's own tag and \
     prose. What a forwarded arm does not bring is the inner refusal's \
     extra ATTRIBUTES — a tessellation refusal's `value`, `bound`, \
     `requested` and `note` stay on `TessellateError`, where \
     `Body.tessellate` raises them. `mesh_index` neither forwards nor \
     withholds: the word names the door whose invariant broke — the \
     pick INDEX's — and `index_variant` carries the payload's own \
     discriminant beside it, `position_out_of_range` today, with the \
     three numbers that arm carries: `patch` and `triangle` locate the \
     offending triangle in the mesh value, `index` is the position it \
     referenced outside the buffer. The payload's own type is not \
     raisable, so this is the only door those numbers cross."
);
pyo3::create_exception!(
    pncad,
    ChecksError,
    PncadError,
    "The advisory-check registry could not RUN. Carries `variant`, the \
     stable tag of the refusing arm (`placement_without_value`, \
     `evaluation_of_another_document`, `product_unavailable`, \
     `canceled`), and `node` — the placement without a value, \
     `None` on the other arms. Its message names each node as the \
     evaluation's own document holds it, the gather's included.\n\n\
     NOT a finding. A check that ran and disagreed is a value in the \
     report; this class means nothing was checked."
);
pyo3::create_exception!(
    pncad,
    CheckRefusal,
    PncadError,
    "`enforce_checks` refused: the report carries findings whose check \
     the CALLER configured at `Severity.Error`. Carries `findings`, \
     every refusing `CheckFinding` in report order.\n\n\
     The registry's one refusing path, and it refuses on nothing the \
     caller did not ask to be refused on — no default severity is \
     `Error`."
);
pyo3::create_exception!(
    pncad,
    FrameError,
    PncadError,
    "A frame constructor refused its inputs — the same typed refusal \
     the Rust door returns: a direction that was not DEFINITELY \
     usable (coincident eye and target, a roll reference along the \
     aim, a zero mirror normal), or a tolerance yielding no usable \
     band. Carries `variant`, the stable tag of the refusing arm — \
     which names the offending INPUT, so nothing else spells that \
     fact — plus the arm's payload as attributes, `None` where the \
     arm does not carry one.\n\n\
     A margin that landed in the ambiguity band carries the \
     classifier's diagnostic: `margin` (or `margin_low` / \
     `margin_high` for an enclosure), the band's `zero` and \
     `escalate`, and the deciding `predicate`, for error text only \
     and not a decision input. A definite zero carries none of it. \
     The band arm carries its own word on \
     `inner_variant`, with `field` and `value` beside it."
);

pyo3::create_exception!(
    pncad,
    DistributionFault,
    PncadError,
    "A `Distribution` constructor was handed offsets that break an \
     E2 invariant. Carries `variant` (the stable tag), and `field`, \
     `sigma`, `lo`, `hi` — the arms' payloads, present on every arm \
     and `None` where that arm does not carry one.\n\n\
     The kernel's own `Distribution::check` decides this, so a \
     distribution Python accepts is one the edit door and the \
     persistence validator accept too. Raised EARLY, at the value \
     rather than at the edit: the same fault reaches `EditError` as \
     `invalid_distribution` when a document is loaded or edited \
     another way."
);
pyo3::create_exception!(
    pncad,
    MeasureUnavailable,
    PncadError,
    "A mass could not be priced: the parameter carries a BAND, which \
     states limits without a shape. Carries `variant` and `param`, \
     the parameter that blocked the pricing.\n\n\
     A refusal, not an absence. `band` is the author saying they know \
     the extremes and not the distribution, and promoting it to a \
     uniform would be a strictly stronger claim than they made — so \
     the door refuses anything whose answer would depend on the \
     shape, and answers only the two cases every measure on the band \
     agrees about."
);
pyo3::create_exception!(
    pncad,
    NoFinerMate,
    PncadError,
    "No one mate says what two say together (`Doc.finer_mate`). Carries \
     `variant` (the stable tag), `which` of the two is at fault (`held` or \
     `by`), the `side` that did not read or evaluate, and `error`, the tag \
     an `EvaluationError` gives that side's own refusal: each `None` where \
     the reason has none. Where the parts differ, `angle` (radians) or \
     `distance` (metres) is how far apart `by` is left, and `one` is the \
     mate that holds `held` and brings `by` that near."
);
pyo3::create_exception!(
    pncad,
    McRefusal,
    PncadError,
    "A Monte-Carlo run produced nothing (ERROR-DESIGN E11.1). Carries \
     `variant` (the stable tag), and `param`, `node` and `cause` — the \
     arms' payloads, present on every arm and `None` where that arm \
     does not carry one.\n\n\
     Three ways a run has no estimate: a varying parameter carries a \
     BAND, which states limits without a shape and cannot be drawn \
     from (`band_has_no_measure`, `param`); the request asked for zero \
     samples, and an estimator over no draws has no estimate \
     (`no_samples`); or the document does not build at its nominal, so \
     there is nothing to replay (`nominal_does_not_build`, `node` and \
     `cause`).\n\n\
     The band arm's `variant` is `MeasureUnavailable`'s own word, \
     because it carries that refusal: the lane refuses the WHOLE run \
     naming the parameter rather than sampling the rest, since a mean \
     over a subset of the parameters is an estimate of a different \
     document."
);
pyo3::create_exception!(
    pncad,
    RangeRefusal,
    PncadError,
    "A certified range could not be searched. Carries `variant` (the \
     stable tag), and `lo`, `hi`, `analyzed`, `param`, `node`, `slot`, \
     `cause` and `varying` — the arms' payloads, present on every arm \
     and `None` where that arm does not carry one.\n\n\
     Decided before any geometry runs: the seed does not bracket the \
     field's current value (`seed_not_a_bracket`, the offsets asked for \
     as `lo` and `hi`); the document declares no such continuous \
     parameter (`not_a_continuous_param`, `param`) or defines it by a \
     formula, so it has no interval of its own (`param_is_defined`, \
     `param`); it has no such node \
     (`unknown_node`, `node`) or the node carries no such slot \
     (`unknown_slot`, `node` and `slot`); the slot holds a count, \
     which has no interval (`count_slot`); or \
     the slot reads a variable defined by a formula, which has no \
     interval of its own (`slot_is_defined`). A `built` evaluation of \
     another document is `evaluation_of_another_document` at the \
     kernel's door; this door raises ValueError for it first.\n\n\
     From the nominal build: a node does not build, or builds past a \
     question that no reading answers, so there is no build to prove an \
     interval the same as (`witness_does_not_build`, `node` and \
     `cause`), or the build was stopped (`stopped`).\n\n\
     `derivation` (`cause`), `seed_is_not_the_analyzed_axis` (`lo`, \
     `hi` and `analyzed`) and `more_than_one_axis_varies` (`varying`) \
     are the kernel's guards on its own derived document, and \
     `nothing_varies` is the driver's for a box with no axis, which a \
     seeded search always has; reading one is a kernel defect."
);
pyo3::create_exception!(
    pncad,
    AnalysisPolicyError,
    PncadError,
    "An `AnalysisPolicy` that cannot be honoured: `quantile_mass` is \
     not a finite number strictly inside `(0, 1)`. Carries `variant` \
     and `mass`, the requested share.\n\n\
     Mass 1 asks for an infinite box and mass 0 for an empty one, and \
     neither is a box."
);

pyo3::create_exception!(
    pncad,
    StepHandleError,
    PncadError,
    "An authored step handle that does not bind in the profile it was \
     read against. Carries `variant` (the stable tag), `loop_` and \
     `index` (the address, `None` where the arm has none) and `role` \
     (the role asked for, `None` where the arm has none).\n\n\
     `handle_off_program`: the stated loop has no step with the \
     handle's index and shape — a handle is valid for the program it \
     was authored for, and across `set_program` a step is held by its \
     `StepId`. `role_not_drawn`: the step's verb never draws that role. \
     `repeated_loop`: a block repeats the stated loop, once per value \
     of its index, so the handle names no one piece of it."
);

pyo3::create_exception!(
    pncad,
    ToleranceError,
    PncadError,
    "The environment sets a tolerance the kernel refuses, so this \
     process has none to decide at. Every door that decides geometry \
     raises it. Carries `variant` (`unparsable`, `invalid` or \
     `below_floor`), `variable` (the environment variable, \
     `CAD_TOLERANCE_EPS` or `CAD_AMBIGUITY_K`) and `raw` \
     (the text it holds).\n\n\
     Unset the variable to run at the default. Nothing is committed \
     by a refusal, so a corrected environment is read by the next \
     call."
);

/// **The run's tolerance, for a door Python calls**: Python cannot hold
/// a [`Tol`](pncad::tolerance::Tol), so each door that decides geometry
/// takes the run's here, and raises `ToleranceError` where the
/// environment's is refused.
pub(crate) fn run_tol() -> PyResult<pncad::tolerance::Tol> {
    pncad::tolerance::try_witness().map_err(|e| {
        Python::attach(|py| {
            let text = |s: &str| pyo3::types::PyString::new(py, s).into_any().unbind();
            typed_err(
                py,
                ErrorClass::Tolerance,
                e.to_string(),
                &[
                    ("variant", text(crate::tags::tolerance_env_error_tag(&e))),
                    ("variable", text(e.var)),
                    ("raw", text(&e.raw)),
                ],
            )
        })
    })
}

/// Raise the exception class [`ErrorClass`] names, with `fields`
/// attached as instance attributes.
///
/// This is the single construction site for every typed refusal, so
/// "the payload is attributes, not prose" is enforced in one place
/// rather than repeated at each raise — and so is its twin, "the
/// message is the kernel's own `Display`, never a `Debug` dump":
/// [`crate::errors::reads_as_prose`] runs here on every raise, which
/// makes the rule hold for doors written after it rather than only
/// for the ones it was written for.
///
/// **One attribute name is unusable: `args`.** It is
/// `BaseException`'s own, and CPython requires it to be a tuple, so
/// setting it to anything else — `None` included, which is what the
/// "every field on every arm" shape puts on the arms that do not
/// carry it — raises `TypeError: 'NoneType' object is not iterable`
/// from inside the raise itself. Found at LIB-B-EXPR-READ, where
/// `WrongArity`'s argument count wanted the name; it is `given`
/// there instead. The rest of `BaseException`'s surface
/// (`with_traceback`, `add_note`, `__notes__`) is method- or
/// dunder-shaped and no payload has wanted one.
///
/// It is a `debug_assert`, which in this workspace is live in every
/// profile — the root manifest keeps them on under release too — so it
/// runs over every door the Python suite exercises and stays on in a
/// built wheel. A Debug dump reaching a user is a binding bug, and
/// D9's converse says a detectable bug state panics; what the check
/// cannot see is a door no test reaches.
///
/// **The second thing enforced in one place: a class that carries a
/// discriminant mints it here.** [`ErrorClass::Evaluation`] holds a
/// [`crate::errors::EvalReason`] and [`ErrorClass::Validation`] a
/// [`crate::errors::ValidationRefusal`]; [`class_discriminant`] says
/// which attribute each writes and what word, and [`raise_typed`]
/// writes it — not the raise site, which cannot name either class
/// without naming a variant and therefore cannot spell a word of its
/// own. A site that passes one of those attributes anyway is
/// overwritten by the minted word, for the attribute the refusal in
/// hand writes, and named by the assertion below for EITHER attribute
/// the class mints onto; that is the one gap the type cannot close,
/// since the payload is a list of `(&str, Py<PyAny>)` pairs and any
/// name is spellable in it. The assertion reads
/// [`ClassDiscriminant::attributes`], which is why a `reason` passed
/// beside a `ValidationError` whose refusal writes `door` is caught
/// rather than reaching Python untouched.
pub(crate) fn typed_err(
    py: Python<'_>,
    class: ErrorClass,
    message: impl Into<String>,
    fields: &[(&str, Py<PyAny>)],
) -> PyErr {
    let message: String = message.into();
    debug_assert!(
        crate::errors::reads_as_prose(&message),
        "{} was raised with a `Debug` rendering where its human \
         message belongs: {message}",
        class.class_name()
    );
    // Over the class's WHOLE attribute set, not the one word this
    // value writes: `ValidationError` mints onto two attributes and a
    // site spelling the other one would otherwise survive the raise.
    let minted = class_discriminant(class);
    debug_assert!(
        minted.is_none_or(|d| !fields.iter().any(|(name, _)| d.attributes.contains(name))),
        "{}'s `{}` is minted from the discriminant its class carries; a \
         raise site that passes one too is spelling a Python-visible \
         word no tag map holds",
        class.class_name(),
        minted.map_or("", |d| spelled_discriminant(&d, fields).unwrap_or(""))
    );
    raise_typed(py, class, message, fields)
}

/// **A node's standing as the `node` and `through` attributes** every
/// door that carries one sets: `through` is `None` unless the node is
/// poisoned. An attribute whose construction fails degrades to `None`
/// rather than replacing the refusal the caller asked about.
pub(crate) fn standing_fields(
    py: Python<'_>,
    standing: pncad::document::NodeStanding,
) -> [Py<PyAny>; 2] {
    let node = |n| {
        Py::new(py, doc::NodeId(n))
            .map(|v| v.into_any())
            .unwrap_or_else(|_| py.None())
    };
    [
        node(standing.node()),
        standing.through().map_or_else(|| py.None(), node),
    ]
}

/// The class table and the attribute loop.
///
/// Split out from [`typed_err`] when a second raising door existed. It
/// has one caller now, so the split buys no sharing; it stays because
/// the two halves answer different questions — this one maps a class to
/// a Python exception type and hangs the payload on it, while
/// [`typed_err`] decides whether a message is fit to raise at all. A
/// reader looking for either finds it without the other.
fn raise_typed(
    py: Python<'_>,
    class: ErrorClass,
    message: String,
    fields: &[(&str, Py<PyAny>)],
) -> PyErr {
    let err = match class {
        ErrorClass::Edit => EditError::new_err(message),
        ErrorClass::Evaluation(_) => EvaluationError::new_err(message),
        ErrorClass::Validation(_) => ValidationError::new_err(message),
        ErrorClass::QuantityOp => QuantityOpMismatch::new_err(message),
        ErrorClass::FmtQuantity => FmtQuantityError::new_err(message),
        ErrorClass::Literal => LiteralError::new_err(message),
        ErrorClass::Parse => ParseError::new_err(message),
        ErrorClass::Eval => EvalError::new_err(message),
        ErrorClass::Persist => PersistError::new_err(message),
        ErrorClass::Export => ExportError::new_err(message),
        ErrorClass::Tessellate => TessellateError::new_err(message),
        ErrorClass::StlExport => StlError::new_err(message),
        ErrorClass::StepImport => StepImportError::new_err(message),
        ErrorClass::Path => PathError::new_err(message),
        ErrorClass::Select => SelectRefusal::new_err(message),
        ErrorClass::Frame => FrameError::new_err(message),
        ErrorClass::Identity => IdentityError::new_err(message),
        ErrorClass::Workspace => WorkspaceError::new_err(message),
        ErrorClass::Mate => MateError::new_err(message),
        ErrorClass::FinerMate => NoFinerMate::new_err(message),
        ErrorClass::Product => ProductError::new_err(message),
        ErrorClass::Split => SplitError::new_err(message),
        ErrorClass::Inline => InlineError::new_err(message),
        ErrorClass::Flatten => FlattenError::new_err(message),
        ErrorClass::Update => UpdateError::new_err(message),
        ErrorClass::Readback => ReadbackError::new_err(message),
        ErrorClass::HitTest => HitTestError::new_err(message),
        ErrorClass::NodePick => NodePickError::new_err(message),
        ErrorClass::Checks => ChecksError::new_err(message),
        ErrorClass::Enforce => CheckRefusal::new_err(message),
        ErrorClass::Distribution => DistributionFault::new_err(message),
        ErrorClass::Measure => MeasureUnavailable::new_err(message),
        ErrorClass::AnalysisPolicy => AnalysisPolicyError::new_err(message),
        ErrorClass::Mc => McRefusal::new_err(message),
        ErrorClass::Range => RangeRefusal::new_err(message),
        ErrorClass::StepHandle => StepHandleError::new_err(message),
        ErrorClass::Tolerance => ToleranceError::new_err(message),
    };
    // Attaching attributes needs the instance, which materialises the
    // exception value; a failure here would itself be a Python error,
    // so it replaces the original rather than being swallowed.
    let value = err.value(py);
    for (name, field) in fields {
        if let Err(set_failed) = value.setattr(*name, field.bind(py)) {
            return set_failed;
        }
    }
    // The class's OWN discriminant, after the raise site's fields so
    // that the word the class carries is the word Python reads even
    // where a site spelled one beside it (`typed_err` asserts that it
    // did not).
    if let Some(minted) = class_discriminant(class)
        && let Err(set_failed) = value.setattr(
            minted.attribute,
            pyo3::types::PyString::new(py, minted.word),
        )
    {
        return set_failed;
    }
    PyErr::from_value(value.clone().into_any())
}

/// What a class mints for itself: the attributes its own discriminant
/// can write, and the one this value writes with the word it writes
/// there.
#[derive(Clone, Copy)]
struct ClassDiscriminant {
    /// **Every** attribute this class's discriminant writes, over all
    /// of that discriminant's variants — one word for
    /// [`crate::errors::EvalReason`], two for
    /// [`crate::errors::ValidationRefusal`], whose four door refusals
    /// and one measurement refusal do not write the same one. It is
    /// the set a raise site of this class may not spell, and it is
    /// wider than `attribute` on purpose.
    attributes: &'static [&'static str],
    /// The attribute THIS value writes, which is one of `attributes`.
    attribute: &'static str,
    /// The word written there, from the discriminant's exhaustive map.
    word: &'static str,
}

/// The attribute a class's own carried discriminant is written to, and
/// the word written there — `None` for a class that carries none.
///
/// The two classes that carry one are the two whose discriminant is
/// this crate's decision rather than a kernel refusal's tag, and
/// carrying it is what takes the choice of word away from the raise
/// site: a site cannot name the class without naming a variant, and the
/// word is minted here from the exhaustive map rather than read off the
/// field list. Every other class's `variant` or `reason` is a kernel
/// enum's word, taken from that enum's own map at the raise.
///
/// **Exhaustive, with no wildcard arm.** A class that carries a
/// discriminant and is not named here would fall into a `None` the
/// assertion in [`typed_err`] reads as "nothing to check", so the
/// generalised assertion above is only as general as this table: the
/// next carrying class has to be written in, and the compiler is what
/// says so. Every class-keyed match in this crate is exhaustive for the
/// same reason.
fn class_discriminant(class: ErrorClass) -> Option<ClassDiscriminant> {
    match class {
        ErrorClass::Evaluation(reason) => Some(ClassDiscriminant {
            attributes: crate::errors::EvalReason::ATTRIBUTES,
            attribute: crate::errors::EvalReason::ATTRIBUTE,
            word: crate::tags::eval_reason_tag(reason),
        }),
        ErrorClass::Validation(refusal) => Some(ClassDiscriminant {
            attributes: crate::errors::ValidationRefusal::ATTRIBUTES,
            attribute: refusal.attribute(),
            word: crate::tags::validation_refusal_tag(refusal),
        }),
        ErrorClass::Edit
        | ErrorClass::QuantityOp
        | ErrorClass::FmtQuantity
        | ErrorClass::Literal
        | ErrorClass::Parse
        | ErrorClass::Eval
        | ErrorClass::Persist
        | ErrorClass::Export
        | ErrorClass::Tessellate
        | ErrorClass::StlExport
        | ErrorClass::StepImport
        | ErrorClass::Path
        | ErrorClass::Select
        | ErrorClass::Frame
        | ErrorClass::Identity
        | ErrorClass::Workspace
        | ErrorClass::Mate
        | ErrorClass::FinerMate
        | ErrorClass::Product
        | ErrorClass::Split
        | ErrorClass::Inline
        | ErrorClass::Flatten
        | ErrorClass::Update
        | ErrorClass::Readback
        | ErrorClass::HitTest
        | ErrorClass::NodePick
        | ErrorClass::Checks
        | ErrorClass::Enforce
        | ErrorClass::Distribution
        | ErrorClass::Measure
        | ErrorClass::AnalysisPolicy
        | ErrorClass::Mc
        | ErrorClass::Range
        | ErrorClass::StepHandle
        | ErrorClass::Tolerance => None,
    }
}

/// Which of a class's own attributes a raise site spelled, if any —
/// the name the assertion in [`typed_err`] reports.
fn spelled_discriminant(
    minted: &ClassDiscriminant,
    fields: &[(&str, Py<PyAny>)],
) -> Option<&'static str> {
    minted
        .attributes
        .iter()
        .copied()
        .find(|attribute| fields.iter().any(|(name, _)| name == attribute))
}

/// Python bindings for the pncad B-rep CAD kernel.
///
/// Author exact solids as a document, evaluate it, measure and export
/// the result. Start with `docs/GUIDE.md` §2.8 or the worked script
/// `crates/pncad-py/examples/bracket.py`; `crates/pncad-py/README.md`
/// covers installation. Refusals are typed exceptions carrying
/// attributes — all of them subclass `PncadError`.
///
/// The name `pncad` is a placeholder until the project is named.
#[pymodule]
#[pyo3(name = "pncad")]
fn pncad_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();

    m.add("PncadError", py.get_type::<PncadError>())?;
    m.add("EditError", py.get_type::<EditError>())?;
    m.add("EvaluationError", py.get_type::<EvaluationError>())?;
    m.add("ValidationError", py.get_type::<ValidationError>())?;
    m.add("QuantityOpMismatch", py.get_type::<QuantityOpMismatch>())?;
    m.add("FmtQuantityError", py.get_type::<FmtQuantityError>())?;
    m.add("LiteralError", py.get_type::<LiteralError>())?;
    m.add("ParseError", py.get_type::<ParseError>())?;
    m.add("EvalError", py.get_type::<EvalError>())?;
    m.add("PersistError", py.get_type::<PersistError>())?;
    m.add("ExportError", py.get_type::<ExportError>())?;
    m.add("TessellateError", py.get_type::<TessellateError>())?;
    m.add("StlError", py.get_type::<StlError>())?;
    m.add("StepImportError", py.get_type::<StepImportError>())?;
    m.add("PathError", py.get_type::<PathError>())?;
    m.add("SelectRefusal", py.get_type::<SelectRefusal>())?;
    m.add("FrameError", py.get_type::<FrameError>())?;
    m.add("IdentityError", py.get_type::<IdentityError>())?;
    m.add("WorkspaceError", py.get_type::<WorkspaceError>())?;
    m.add("MateError", py.get_type::<MateError>())?;
    m.add("NoFinerMate", py.get_type::<NoFinerMate>())?;
    m.add("ProductError", py.get_type::<ProductError>())?;
    m.add("SplitError", py.get_type::<SplitError>())?;
    m.add("InlineError", py.get_type::<InlineError>())?;
    m.add("FlattenError", py.get_type::<FlattenError>())?;
    m.add("UpdateError", py.get_type::<UpdateError>())?;
    m.add("ReadbackError", py.get_type::<ReadbackError>())?;
    m.add("HitTestError", py.get_type::<HitTestError>())?;
    m.add("NodePickError", py.get_type::<NodePickError>())?;
    m.add("ChecksError", py.get_type::<ChecksError>())?;
    m.add("CheckRefusal", py.get_type::<CheckRefusal>())?;
    m.add("DistributionFault", py.get_type::<DistributionFault>())?;
    m.add("MeasureUnavailable", py.get_type::<MeasureUnavailable>())?;
    m.add("AnalysisPolicyError", py.get_type::<AnalysisPolicyError>())?;
    m.add("McRefusal", py.get_type::<McRefusal>())?;
    m.add("RangeRefusal", py.get_type::<RangeRefusal>())?;
    m.add("StepHandleError", py.get_type::<StepHandleError>())?;
    m.add("ToleranceError", py.get_type::<ToleranceError>())?;

    quantity::register(m)?;
    path::register(m)?;
    step::register(m)?;
    place::register(m)?;
    pose::register(m)?;
    doc::register(m)?;
    thread::register(m)?;
    expr::register(m)?;
    select::register(m)?;
    readback::register(m)?;
    pick::register(m)?;
    resolve::register(m)?;
    store::register(m)?;
    mate::register(m)?;
    assembly::register(m)?;
    refactor::register(m)?;
    each::register(m)?;
    checks::register(m)?;
    mesh::register(m)?;
    value::register(m)?;
    analysis::register(m)?;
    range::register(m)?;
    measure::register(m)?;
    trace::register(m)?;

    // Build-provenance surface. The persistence format carries no
    // schema version to publish here (the persist module docs say
    // why): a file this build cannot read refuses `unreadable`.
    let meta = PyDict::new(py);
    meta.set_item("f64_only", true)?;
    meta.set_item("abi3", "py38")?;
    m.add("__build_info__", meta)?;

    Ok(())
}
