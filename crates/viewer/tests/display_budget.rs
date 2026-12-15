//! **The picture the application opens on has a cost, and it is
//! bounded.**
//!
//! The behaviour of Open was never the defect. `docio::open` and
//! `SessionOp::Open` are exercised in `doc_io.rs` and always were; the
//! typed door works, the resolver rebinds, the round trip is
//! byte-stable. What went untested was what opening a document
//! COSTS: a request the budget does not bind must be drawn as asked,
//! and one it binds must be coarsened to a picture near the budget
//! rather than left to make Open wait on millions of triangles.
//! The tour's gallery ring is the fixture for both: ~1.6·10⁵
//! triangles at the starting 0.1 mm (inside the budget, drawn as
//! asked) and ~1.6·10⁶ at 0.01 mm (bound, and coarsened).
//!
//! These rows are that gap. Triangle counts are deterministic (D9:
//! byte-identical mesh for identical `(body, chordal)`), so the cost
//! is a fact a test can hold, and `scene::fit_delta` is the policy
//! that aims it at `scene::TRIANGLE_BUDGET`.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use editor_core::ProfileDoc;
use pncad::geom_core::Tol;
use pncad::quantity::MM;
use viewer::readout;
use viewer::scene::{
    self, DisplayTolerance, INITIAL_DELTA, ProbeStop, SCALE_PROBE_DELTA, TRIANGLE_BUDGET,
};
use viewer::session::DocSession;

use crate::corpus;

/// A request the gallery ring exceeds the budget at, where the ring's
/// ~8·10⁴ triangles at 0.1 mm become ~1.6·10⁶ at 5 μm (the 1/δ law
/// `fit_delta` solves). The budget rows need a document that is
/// actually over budget, and since the torus sizing spends its chord
/// bound without slack the ring is not one at the starting δ any more.
///
/// **Chosen to be over budget, not derived from [`INITIAL_DELTA`].**
/// It is twenty times finer than the starting δ as both stand, but that
/// is an observation rather than the requirement: what this constant
/// has to be is a request the fixture exceeds the budget at, and
/// spelling it `INITIAL_DELTA / 10.0` would break the row the moment
/// the starting δ coarsened — a decade under a coarser start is a δ
/// this same doc records as INSIDE the budget.
const OVER_BUDGET_DELTA: f64 = 5.0e-6;

/// The tour's gallery ring, as the committed fixture.
fn gallery_ring(tol: Tol) -> DocSession {
    let mut session = crate::common::inline_without_door(gallery_ring_doc(tol), tol);
    session.pump();
    session
}

/// The same fixture as a document, for the rows that open every
/// document the same way.
fn gallery_ring_doc(tol: Tol) -> ProfileDoc {
    // The fixture is stamped at the ε it was born at; `doc_io.rs` owns
    // the proof that ε is its only ε-dependent byte. Here the document
    // only has to LOAD, at whatever ε the draw gave the row.
    pncad::document::load(&crate::common::gallery_ring_at(tol), tol)
        .expect("the re-stamped fixture loads")
}

fn delta(value: f64) -> DisplayTolerance {
    DisplayTolerance::new(value).expect("a positive δ")
}

/// **The ring at the δ the application starts on is INSIDE the
/// budget, and is drawn as asked** — the display-side statement of
/// the torus chart sizing: `mesh::sizing::torus_grid_steps` spends the
/// doubly-curved chord bound with no slack in its constant, and what
/// that buys the viewer is the gallery ring opening at 0.1 mm rather
/// than at whatever the budget could afford. A count over a quarter of
/// the budget here is the torus sizing gone loose by an order of
/// magnitude, not noise.
#[test]
fn the_gallery_ring_at_the_starting_delta_is_inside_the_budget() {
    let tol = Tol::witness();
    let session = gallery_ring(tol);
    let body = session.landed_body().expect("the ring gathers");
    let requested = delta(INITIAL_DELTA);
    let fitted = scene::fit_delta(body, requested, tol).expect("the ring fits");
    assert_eq!(fitted.delta, requested, "the ring is drawn as asked");
    assert_eq!(fitted.requested_cost, None, "nothing was over budget");
    let mesh =
        scene::scene_of_body(body, requested, tol).expect("the ring draws at the starting delta");
    let triangles = mesh.stats().triangles;
    assert!(
        triangles < TRIANGLE_BUDGET / 4,
        "the ring at the starting δ is {triangles} triangles — over a quarter of the \
         {TRIANGLE_BUDGET} budget, which is the torus sizing gone loose again"
    );
}

/// The other side of the same rule: a document the budget does not
/// bind is drawn at exactly the δ it was asked for, and says nothing.
///
/// The plate fixture is a small part of the kind a session opens on,
/// so if the budget ever started moving δ here, every such session
/// would open on a coarsened picture with a status line explaining
/// itself.
#[test]
fn a_document_inside_the_budget_is_drawn_as_asked() {
    let tol = Tol::witness();
    let (doc, _) = viewer::scene::plate_with_hole(tol).expect("the plate fixture");
    let mut session = crate::common::inline_without_door(doc, tol);
    session.pump();
    let body = session.landed_body().expect("the plate gathers");
    let requested = delta(INITIAL_DELTA);
    let fitted = scene::fit_delta(body, requested, tol).expect("the plate fits");

    assert_eq!(fitted.delta, requested, "the plate is drawn as asked");
    assert_eq!(
        fitted.requested_cost, None,
        "nothing was over budget, so there is nothing to report"
    );
    assert_eq!(
        fitted.wording(MM),
        None,
        "and the status line stays quiet about a picture drawn as asked"
    );
}

/// The report, when there is one: the sentence names both δ and the
/// budget, because a picture opened at a δ nobody asked for has to say
/// what it is and why (#1097's posture: a door that cannot open says
/// so) — and it has to say that the budget is not a cap, which is the
/// next question a reader has.
#[test]
fn a_coarsened_picture_says_so_in_both_numbers() {
    let tol = Tol::witness();
    let session = gallery_ring(tol);
    let body = session.landed_body().expect("the ring gathers");
    let fitted = scene::fit_delta(body, delta(OVER_BUDGET_DELTA), tol).expect("fits");
    let wording = fitted
        .wording(MM)
        .expect("a coarsened picture has a sentence");
    for needle in [
        // The renders, not a second formatting of them: a needle built
        // with a format string of its own would hold the sentence to
        // that string rather than to the δ, which is the defect the
        // render exists to close (`no_delta_renders_as_a_number_a_
        // delta_cannot_be`).
        &fitted.delta.render_in(MM),
        &delta(OVER_BUDGET_DELTA).render_in(MM),
        &TRIANGLE_BUDGET.to_string(),
        &"not a cap".to_owned(),
    ] {
        assert!(
            wording.contains(needle.as_str()),
            "the sentence does not carry {needle}: {wording}"
        );
    }
}

/// The coarsest δ [`DisplayTolerance::new`] accepts: the largest whose
/// millimetre value is still an `f64`.
///
/// **It is also the largest the δ field can commit**, which is why the
/// door's bound is this number and not one someone picked. The field
/// parses millimetres and commits `mm * 1.0e-3`
/// (`crate::pane::view`'s `delta_field`), so the coarsest δ a person
/// can name is `f64::MAX * 1.0e-3` — and
/// [`the_door_refuses_a_delta_whose_millimetre_value_is_not_one`]
/// measures that this is exactly where the millimetre product stops
/// being finite. Everything past it is a δ only the crate's own
/// arithmetic could reach.
const COARSEST_DELTA: f64 = f64::MAX * 1.0e-3;

/// **The property, over one δ the door accepts**: the render reads back
/// through the millimetre unit's text door
/// (`quantity::UnitDef::canonical`) as a δ the door accepts, within the
/// render's own stated accuracy.
///
/// Read in metres, where the told rule's grid is: a told length is
/// never finer than the spacing of the canonical floats at its value,
/// so at a subnormal δ one float of metres is the whole of it (a
/// thousand of the millimetre float's gaps), and at the coarsest δ the
/// render is a number of millimetres no float holds, which the text door
/// reads all the same.
///
/// **The character bound is asserted separately**
/// ([`fits_and_reads_back_as_a_delta`]), because it is not part of the
/// property.
fn reads_back_as_a_delta(d: DisplayTolerance) {
    let (read, text) = reads_back_near(d);
    assert!(
        DisplayTolerance::new(read).is_ok(),
        "δ {:e} m renders as {text} mm, which is not a δ this door accepts",
        d.get()
    );
}

/// [`reads_back_as_a_delta`]'s nearness half alone: the render read back
/// through the text door, in metres, and the render itself.
fn reads_back_near(d: DisplayTolerance) -> (f64, String) {
    let text = d.render_in(MM);
    let delta = d.get();
    let read = pncad::quantity::Decimal::parse(&text)
        .map(|number| MM.def().canonical(&number))
        .unwrap_or_else(|| panic!("δ {delta:e} m renders as {text} mm, which is not a number"));
    // Four figures, and half of a tenth of ε (1e-10 m) where that is
    // finer; never finer than half the decade step above the floats'
    // gap at δ, and a float of slack for the text door's rounding.
    let gap = delta.next_up() - delta;
    let grid = ((0.5e-10_f64).min(delta * 5.0e-4) * (1.0 + 1.0e-9)).max(5.0 * gap);
    assert!(
        (read - delta).abs() <= grid + gap,
        "δ {delta:e} m renders as {text} mm, further from it than the render's own grid"
    );
    (read, text)
}

/// [`reads_back_as_a_delta`], and inside the character bound — which is
/// every δ below the band at the top of the type.
fn fits_and_reads_back_as_a_delta(d: DisplayTolerance) {
    let text = d.render_in(MM);
    assert!(
        text.chars().count() <= readout::MAX_CHARS,
        "δ {} mm renders as {text}, past the {} character bound",
        d.get() * 1.0e3,
        readout::MAX_CHARS
    );
    reads_back_as_a_delta(d);
}

/// **No δ renders as a number a δ cannot be.** The field, the badge and
/// the sentence above all show δ as millimetres of text, and `{:.3}`
/// over millimetres reads `0.000` below half a micrometre — a value
/// [`DisplayTolerance::new`] refuses, in every place a user reads the δ
/// in force as a number they can act on. All three go through
/// [`DisplayTolerance::render_in`], so this row covers all three — in
/// millimetres, the finest length unit, where the conversion gives way
/// first.
///
/// **The population is every δ the door accepts, and the row reaches
/// both ends of it.** A geometric grid carries the millimetre and metre
/// magnitudes a user types; the ends it cannot reach are named, and they
/// now include the TOP — [`COARSEST_DELTA`], the band below it where
/// four figures round out of the format, and the last δ under that band.
/// The row used to stop at a kilometre, three hundred decades short,
/// and so stated a universal it never tested at the end where the
/// millimetre conversion is what gives way.
///
/// **What the door REFUSES is the other half of the same claim**, and
/// it is pinned next door rather than here:
/// [`the_door_refuses_a_delta_whose_millimetre_value_is_not_one`] names
/// where the accepted set now ends, so "every δ the door accepts" is a
/// population with a stated edge rather than one this row's grid
/// happens to stop at.
///
/// **This is where the δ door's own acceptance is checked**, and it is
/// deliberately not checked a second time inside the render. The render
/// asks one question — does this text read back as the value — and for
/// a δ this door accepts that implies the rest; the implication is what
/// this row measures, over the whole type, rather than something the
/// render restates as a predicate no input can falsify.
#[test]
fn no_delta_renders_as_a_number_a_delta_cannot_be() {
    // The grid the round-trip measurement used, a decade below the
    // kernel's finest to a decade above the coarsest δ a user types.
    let mut sampled: u32 = 0;
    let mut value = 1.0e-12_f64;
    while value < 1.0e-1 {
        fits_and_reads_back_as_a_delta(delta(value));
        sampled += 1;
        value *= 1.01;
    }
    assert!(sampled > 2_000, "the sweep covered only {sampled} δ");
    // And the ends of the type, which a geometric grid does not reach:
    // the smallest subnormal, the smallest normal, a kilometre.
    for end in [5.0e-324, f64::MIN_POSITIVE, 1.0e3] {
        fits_and_reads_back_as_a_delta(delta(end));
    }
    // The three decades under the top, which the grid above stops a
    // hundred decades short of. A ×1.01 step steps clean over the band
    // at the top, so the band's own members are named below rather than
    // sampled.
    let mut value = 1.0e303_f64;
    while value <= COARSEST_DELTA {
        fits_and_reads_back_as_a_delta(delta(value));
        value *= 1.01;
    }
    // The band, where the character bound is what gives way and the
    // property is all that is owed: its first δ, the coarsest δ there
    // is, and — one `f64` below the band — the last δ four figures
    // still carry, which is nine characters again.
    const BAND_LOW: f64 = 1.7975e305;
    reads_back_as_a_delta(delta(BAND_LOW));
    // The coarsest δ is told on the nearest grid point, and that is one
    // float above it, a δ the door refuses: a told δ rounds to nearest
    // rather than to the side a δ can be
    // (`work/vgeom/a-told-delta-at-the-top-of-the-type-reads-back-as-one-the-door-refuses.md`).
    // The δ field's own text is exact and is not this render
    // (`DisplayTolerance::field_text_in`).
    let (read, _) = reads_back_near(delta(COARSEST_DELTA));
    assert!(
        DisplayTolerance::new(read).is_err(),
        "the coarsest δ's render reads back as a δ the door accepts: the row \
         above is closed and this case rejoins the band"
    );
    fits_and_reads_back_as_a_delta(delta(f64::from_bits(BAND_LOW.to_bits() - 1)));
    // And PAST the bound, where the door's own answer decides: a δ it
    // accepts owes this property like any other, and a δ it refuses is
    // the row next door. Written as a condition rather than as a
    // refusal because the claim here is about the render — on a tree
    // whose door has no upper bound these are accepted and render as
    // `inf`, and this is the assertion that says so.
    for past in [1.0e306, 1.0e307, f64::MAX] {
        if let Ok(d) = DisplayTolerance::new(past) {
            reads_back_as_a_delta(d);
        }
    }
}

/// **The top of the type is a refusal, not a render** — the other half
/// of `no_delta_renders_as_a_number_a_delta_cannot_be`, and the reason
/// that row's universal is true rather than untested.
///
/// A δ past [`COARSEST_DELTA`] is finite and strictly positive and
/// `mesh::tessellate` would take it, so the door's old predicate
/// accepted it — and its millimetre value overflows, so what a user
/// reading in millimetres ([`DisplayTolerance::render_in`]) would read
/// is `inf`: not a δ the door accepts,
/// and infinitely far from the value. No text can repair that, because
/// the millimetre value is not an `f64` at all; what the door holds is
/// the only place the render's domain can be made total.
///
/// **The bound is measured here rather than asserted from a constant.**
/// It is where `δ * 1.0e3` stops being finite, and that is exactly
/// `f64::MAX * 1.0e-3` — the largest δ the field's own commit path
/// in millimetres (`mm * 1.0e-3` over a finite `mm`) can name. So the
/// narrowing takes nothing a person could have typed in millimetres.
#[test]
fn the_door_refuses_a_delta_whose_millimetre_value_is_not_one() {
    assert!(
        (COARSEST_DELTA * 1.0e3).is_finite(),
        "the coarsest δ still has a millimetre value"
    );
    let past = f64::from_bits(COARSEST_DELTA.to_bits() + 1);
    assert!(
        (past * 1.0e3).is_infinite(),
        "and one `f64` further there is none — {past} is the bound's other side"
    );
    assert!(
        DisplayTolerance::new(COARSEST_DELTA).is_ok(),
        "so the door accepts every δ a millimetre reading names"
    );
    for refused in [past, 1.0e306, 1.0e307, f64::MAX] {
        assert!(
            refused.is_finite() && refused > 0.0,
            "{refused} is a length the old predicate accepted"
        );
        assert!(
            DisplayTolerance::new(refused).is_err(),
            "δ {refused} has no millimetre value, so the door owes a refusal \
             rather than a render of infinity"
        );
    }
}

/// **Millimetres are the finest length row of the unit table** — the
/// claim [`scene::MM_PER_METRE`] stands on, since a δ whose millimetre
/// value is finite has a value in every length row only while no row
/// is finer. Read from `quantity::UNITS`, so a finer row reds here.
#[test]
fn millimetres_are_the_finest_length_row() {
    let finest = pncad::quantity::UNITS
        .iter()
        .filter(|row| row.as_length().is_some())
        .map(|row| row.factor())
        .fold(f64::INFINITY, f64::min);
    assert_eq!(
        1.0 / finest,
        scene::MM_PER_METRE,
        "the finest length row's factor is {finest}, and the door's bound is not its reciprocal"
    );
}

/// The two δ the field used to lie about, by the numbers the item that
/// filed it named: 0.4 µm read `0.000` and 1.6 µm read `0.002`.
#[test]
fn the_two_deltas_the_fixed_three_decimal_render_lied_about() {
    assert_eq!(delta(0.4e-6).render_in(MM), "0.0004");
    assert_eq!(delta(1.6e-6).render_in(MM), "0.0016");
    // Both are exact here, which is what a decimal spelling buys where
    // it fits at all: the field shows the δ in force rather than a
    // rounding of it.
    assert_eq!("0.000", format!("{:.3}", 0.4e-6 * 1.0e3), "the old render");
    assert_eq!("0.002", format!("{:.3}", 1.6e-6 * 1.0e3), "and the other");
}

/// **What the render does to a budget δ's seventeen significant
/// figures: it shows the ones the grid asks for.** `fit_delta` solves
/// `constant / budget`, so a δ the budget chose is a quotient with no
/// short spelling at all. The render's grid is four figures, and a
/// tenth of ε where that is finer; a tenth of ε is 1e-7 mm, coarser
/// than this δ's fourth figure, so four are kept, and this text is
/// still a render and never a commit path.
#[test]
fn a_budget_delta_renders_to_the_grid_rather_than_to_its_figures() {
    // A constant in triangle·metres, exactly as `fit_delta` forms it.
    let constant = 0.374_612_345_678_901_2_f64;
    #[allow(clippy::cast_precision_loss)]
    let solved = constant / TRIANGLE_BUDGET as f64;
    let d = delta(solved);
    let mm = d.get() * 1.0e3;
    let exact = format!("{mm}");
    assert_eq!(exact, "0.0003746123456789012", "seventeen figures");
    let rendered = d.render_in(MM);
    assert_eq!(rendered, "0.0003746", "and the render keeps four");
    assert!(
        exact.chars().count() > rendered.chars().count(),
        "a δ the budget chose has no spelling this short that is exact"
    );
}

/// Every document the budget is asked about, in one place: every
/// parametric corpus document (the ones the application's own latency
/// rows drive) and the tour's gallery ring. `die_composed_tour` is the
/// other gallery document and is already in the corpus.
fn budgeted_documents(tol: Tol) -> Vec<(&'static str, ProfileDoc)> {
    let mut out: Vec<(&'static str, ProfileDoc)> = corpus::documents()
        .into_iter()
        .filter(|c| crate::common::corpus_pick::bump_op(&c.doc, &c.bump).is_some())
        .map(|c| (c.name, c.doc))
        .collect();
    out.push(("gallery_ring", gallery_ring_doc(tol)));
    out
}

/// What the budget answered for one document at one request, and what
/// answering cost: the largest single rung the ladder ran (the number
/// the fit's invariant is about) and the sum over all of them (the
/// number a person waits for).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Answer {
    document: &'static str,
    requested: f64,
    delta: f64,
    requested_cost: Option<f64>,
    largest_probe: usize,
    probe_triangles: usize,
    stop: ProbeStop,
}

/// **The budget's answer is a value, and this is the whole of it** —
/// every parametric corpus document and both gallery documents, at the
/// δ the application starts on and at [`OVER_BUDGET_DELTA`], where the
/// budget binds on the curved ones.
///
/// Thirty documents, two requests each, and six rows where
/// the budget binds. **The δ is the answer to a question about the
/// body and the budget**, so the work of finding it may change and
/// these may not: a row that moves is a change to what the viewer
/// opens documents at, and has to be argued as one. The fifty-three
/// rows the budget does not bind hold the tighter half of that — the
/// δ asked for, drawn as asked, priced off the very mesh a single
/// probe at [`scene::fit_delta`]'s probe factor reads.
///
/// The two counts and the stop reason are here for the same purpose:
/// what the fit costs is as much a behaviour as what it answers, and
/// a rung count that grows — or a body that stops being read as flat
/// — moves a number in this table rather than going unnoticed.
const ANSWERS: &[Answer] = &[
    Answer {
        document: "die",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 348,
        probe_triangles: 1044,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "die",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 348,
        probe_triangles: 1044,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "corner_table",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 60,
        probe_triangles: 180,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "corner_table",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 60,
        probe_triangles: 180,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "heat_sink",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 152,
        probe_triangles: 456,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "heat_sink",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 152,
        probe_triangles: 456,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "crossing_slots",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 60,
        probe_triangles: 180,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "crossing_slots",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 60,
        probe_triangles: 180,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "nested_islands_105",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 60,
        probe_triangles: 180,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "nested_islands_105",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 60,
        probe_triangles: 180,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "nested_islands_106_depth1",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 32,
        probe_triangles: 64,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "nested_islands_106_depth1",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 32,
        probe_triangles: 96,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "nested_islands_106_depth2",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 44,
        probe_triangles: 132,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "nested_islands_106_depth2",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 44,
        probe_triangles: 132,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "declared_tangency",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 152,
        probe_triangles: 312,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "declared_tangency",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 544,
        probe_triangles: 704,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "kitchen_sink",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 280,
        probe_triangles: 528,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "kitchen_sink",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 940,
        probe_triangles: 1188,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "cut_cylinder",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 456,
        probe_triangles: 512,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "cut_cylinder",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 2056,
        probe_triangles: 2584,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "measured_web",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 12,
        probe_triangles: 24,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "measured_web",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 12,
        probe_triangles: 36,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "boss_union",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 204,
        probe_triangles: 396,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "boss_union",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 852,
        probe_triangles: 1044,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "die_fillet",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 1772,
        probe_triangles: 2804,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "die_fillet",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 31692,
        probe_triangles: 32724,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "die_chamfer",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 44,
        probe_triangles: 88,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "die_chamfer",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 44,
        probe_triangles: 132,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "die_pips",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 374,
        probe_triangles: 420,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "die_pips",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 7250,
        probe_triangles: 7786,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "heat_sink_fins",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 60,
        probe_triangles: 180,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "heat_sink_fins",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 60,
        probe_triangles: 180,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "die_tool",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 2184,
        probe_triangles: 3192,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "die_tool",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 43440,
        probe_triangles: 44448,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "face_sketch",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 28,
        probe_triangles: 56,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "face_sketch",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 28,
        probe_triangles: 84,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "part_select",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 24,
        probe_triangles: 72,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "part_select",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 24,
        probe_triangles: 72,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "symmetric_plate",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 28,
        probe_triangles: 84,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "symmetric_plate",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 28,
        probe_triangles: 84,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "die_composed",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 1790,
        probe_triangles: 2618,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "die_composed",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 27980,
        probe_triangles: 28808,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "die_composed_tour",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 15254,
        probe_triangles: 18400,
        stop: ProbeStop::AtTheRequest,
    },
    // The one-band die's cost, exact as the fit computes it.
    Answer {
        document: "die_composed_tour",
        requested: 5e-6,
        delta: 1.1248938565032009e-5,
        requested_cost: Some(2249787.7130064014),
        largest_probe: 113006,
        probe_triangles: 161590,
        stop: ProbeStop::Converged,
    },
    Answer {
        document: "plate_param",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 364,
        probe_triangles: 660,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "plate_param",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 1452,
        probe_triangles: 1748,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "kiss_carry",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 48,
        probe_triangles: 144,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "kiss_carry",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 48,
        probe_triangles: 144,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "tube_ring",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 40704,
        probe_triangles: 45312,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "tube_ring",
        requested: 5e-6,
        delta: 3.2195327962043786e-5,
        requested_cost: Some(6439065.592408757),
        largest_probe: 122840,
        probe_triangles: 127448,
        stop: ProbeStop::Converged,
    },
    Answer {
        document: "tube_arc",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 6716,
        probe_triangles: 11964,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "tube_arc",
        requested: 5e-6,
        delta: 5.1423363626906294e-6,
        requested_cost: Some(1028467.2725381259),
        largest_probe: 121948,
        probe_triangles: 127196,
        stop: ProbeStop::Converged,
    },
    Answer {
        document: "hollow_tube_elbow",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 18184,
        probe_triangles: 23672,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "hollow_tube_elbow",
        requested: 5e-6,
        delta: 1.4101095536214232e-5,
        requested_cost: Some(2820219.107242846),
        largest_probe: 118284,
        probe_triangles: 123772,
        stop: ProbeStop::Converged,
    },
    Answer {
        document: "hollow_tube_ring",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 73996,
        probe_triangles: 78572,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "hollow_tube_ring",
        requested: 5e-6,
        delta: 5.856286274679293e-5,
        requested_cost: Some(11712572.549358586),
        largest_probe: 115860,
        probe_triangles: 120436,
        stop: ProbeStop::Converged,
    },
    Answer {
        document: "reshaped_rod",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 100,
        probe_triangles: 136,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "reshaped_rod",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 360,
        probe_triangles: 496,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "pin_in_bore",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 1608,
        probe_triangles: 2368,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "pin_in_bore",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 7148,
        probe_triangles: 7908,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "axis_projection",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 1162,
        probe_triangles: 1798,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "axis_projection",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 5162,
        probe_triangles: 5798,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "blocks_on_one_floor",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 24,
        probe_triangles: 72,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "blocks_on_one_floor",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 24,
        probe_triangles: 72,
        stop: ProbeStop::Flat,
    },
    Answer {
        document: "revolves_on_one_axis",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 576,
        probe_triangles: 1080,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "revolves_on_one_axis",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 2550,
        probe_triangles: 3054,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "path_sweeps",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 868,
        probe_triangles: 1260,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "path_sweeps",
        requested: 5e-6,
        delta: 5e-6,
        requested_cost: None,
        largest_probe: 3688,
        probe_triangles: 4080,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "gallery_ring",
        requested: 0.0001,
        delta: 0.0001,
        requested_cost: None,
        largest_probe: 10512,
        probe_triangles: 14660,
        stop: ProbeStop::AtTheRequest,
    },
    Answer {
        document: "gallery_ring",
        requested: 5e-6,
        delta: 8.236822876478181e-6,
        requested_cost: Some(1647364.575295636),
        largest_probe: 122340,
        probe_triangles: 126488,
        stop: ProbeStop::Converged,
    },
];

#[test]
fn the_budget_commits_the_delta_it_always_has() {
    let tol = Tol::witness();
    let mut answers: Vec<Answer> = Vec::new();
    for (document, doc) in budgeted_documents(tol) {
        let mut session = crate::common::inline_without_door(doc, tol);
        session.pump();
        let body = session
            .landed_body()
            .unwrap_or_else(|| panic!("{document} gathers"));
        for requested in [INITIAL_DELTA, OVER_BUDGET_DELTA] {
            let fitted = scene::fit_delta(body, delta(requested), tol)
                .unwrap_or_else(|error| panic!("{document} fits at {requested}: {error}"));
            // The per-rung bound, on every document the fit is ever
            // asked about: a rung is PLACED at
            // `scene::placed_rung_cost` triangles, and what it counts
            // meets that up to the law's own error. The 1% is that
            // error and nothing else — the largest rung the corpus
            // produces is 121_272, under the placement itself. Sizing
            // a probe off the REQUEST had no bound at all: at 0.01 mm
            // `hollow_tube_ring` ran one of 1_452_960.
            //
            // The bound is READ rather than restated, and that does
            // not make this row circular: the other side of the
            // comparison is a count tessellated from a real body, so a
            // ladder that placed its probe elsewhere still exceeds
            // this and says so.
            let placed = scene::placed_rung_cost();
            #[allow(clippy::cast_precision_loss)]
            let largest = fitted.largest_probe as f64;
            assert!(
                largest <= placed * 1.01,
                "{document} at δ = {requested}: a single rung tessellated {} triangles, past \
                 the {placed} a rung is placed at by more than the law's error",
                fitted.largest_probe
            );
            answers.push(Answer {
                document,
                requested,
                delta: fitted.delta.get(),
                requested_cost: fitted.requested_cost,
                largest_probe: fitted.largest_probe,
                probe_triangles: fitted.probe_triangles,
                stop: fitted.stop,
            });
        }
    }
    let committed: Vec<Answer> = ANSWERS.to_vec();
    if answers != committed {
        let rows: Vec<String> = answers.iter().map(source_of).collect();
        panic!(
            "the budget answers differently than it did. What it answers now, \
             as this table's own source:\n{}",
            rows.join("\n")
        );
    }
}

/// One row as its own source, so a run that moves the table hands back
/// the table to paste.
fn source_of(a: &Answer) -> String {
    format!(
        "    Answer {{ document: {:?}, requested: {:?}, delta: {:?}, \
         requested_cost: {:?}, largest_probe: {}, probe_triangles: {}, stop: ProbeStop::{:?} }},",
        a.document,
        a.requested,
        a.delta,
        a.requested_cost,
        a.largest_probe,
        a.probe_triangles,
        a.stop
    )
}

/// The most a drawn picture may carry, as a multiple of the budget.
/// The corpus's worst is `hollow_tube_ring` at 1.0025. The terms that
/// put a picture over are stated in `scene::TRIANGLE_BUDGET`'s "A
/// target, not a cap"; the ceil one grows with the count of curved
/// faces, and the headroom is for a document with more of them.
const BAND_UPPER: f64 = 1.05;

/// The least a picture the budget binds may carry, as a multiple of the
/// budget. Not derived: the shortfall is the bound body's planar share
/// (`scene::TRIANGLE_BUDGET` again), and the corpus's lowest is
/// `die_composed_tour` at 0.927; the tube documents land at 0.99–1.003.
/// A δ 10% coarser than the fit's answer would red two of the seven
/// bound rows (`die_composed_tour`, `tube_arc`), and 15% coarser all
/// of them.
const BAND_LOWER: f64 = 0.9;

/// **No PROBE is larger than the picture it sizes**, on every document
/// the budget is asked about and at both requests.
///
/// The claim is per rung, not over the ladder: the sum across rungs is
/// a cost and can exceed a small picture (an all-planar body pays two
/// rungs of the same mesh). What cannot happen is a single
/// tessellation larger than the one the answer draws — no rung runs at
/// a δ finer than the committed one, and the count is non-increasing
/// in δ.
///
/// The defect this closes lived on the other side of the bind: a probe
/// sized off the REQUEST costs
/// `budget · δ_fitted / (PROBE_FACTOR · δ_requested)`, which passes the
/// picture the moment the budget has to coarsen δ by more than
/// `PROBE_FACTOR`. `hollow_tube_ring` at 0.01 mm tessellated 1_452_960
/// triangles to size a 1_002_536-triangle picture.
///
/// **And the picture lands near the budget wherever the budget
/// binds** — the guard `scene::TRIANGLE_BUDGET` states its precision
/// against, in a band read off this corpus ([`BAND_UPPER`],
/// [`BAND_LOWER`]). The rows it binds on are exactly the table's
/// bound rows, so the band cannot quietly shrink to fewer of them.
///
/// Every row the budget does not bind is held under the same upper
/// bound. On this corpus that is no check on a [`ProbeStop::Flat`]
/// row: every Flat document draws a few hundred triangles, so a flat
/// body growing below its last rung is `scene.rs`'s fake-probe row's
/// to show, not this one's.
///
/// The picture is [`scene::scene_of_body`] at the committed δ, counted
/// by its own `stats().triangles`.
#[test]
fn no_probe_out_tessellates_the_picture_it_sizes() {
    let tol = Tol::witness();
    let mut bound_rows: Vec<(&'static str, f64)> = Vec::new();
    for (document, doc) in budgeted_documents(tol) {
        let mut session = crate::common::inline_without_door(doc, tol);
        session.pump();
        let body = session
            .landed_body()
            .unwrap_or_else(|| panic!("{document} gathers"));
        for requested in [INITIAL_DELTA, OVER_BUDGET_DELTA] {
            let fitted = scene::fit_delta(body, delta(requested), tol)
                .unwrap_or_else(|error| panic!("{document} fits at {requested}: {error}"));
            let picture = scene::scene_of_body(body, fitted.delta, tol)
                .unwrap_or_else(|error| {
                    panic!("{document} draws at {}: {error}", fitted.delta.get())
                })
                .stats()
                .triangles;
            assert!(
                fitted.largest_probe <= picture,
                "{document} at δ = {requested}: a rung tessellated {} triangles to size a \
                 picture of {picture}",
                fitted.largest_probe
            );
            #[allow(clippy::cast_precision_loss)]
            let ratio = picture as f64 / TRIANGLE_BUDGET as f64;
            assert!(
                ratio <= BAND_UPPER,
                "{document} at δ = {requested} draws {picture} triangles, {ratio:.4}× the \
                 budget: past the {BAND_UPPER}× its ceil terms account for"
            );
            if fitted.requested_cost.is_some() {
                bound_rows.push((document, requested));
                assert!(
                    ratio >= BAND_LOWER,
                    "{document} at δ = {requested} is bound and draws {picture} triangles, \
                     {ratio:.4}× the budget: under the {BAND_LOWER}× the corpus's planar \
                     share accounts for"
                );
            }
        }
    }
    let table: Vec<(&'static str, f64)> = ANSWERS
        .iter()
        .filter(|a| a.requested_cost.is_some())
        .map(|a| (a.document, a.requested))
        .collect();
    assert_eq!(
        bound_rows, table,
        "the band's lower side checked these bound rows, and the table binds on these"
    );
}

/// The tour's two gallery documents — the multi-copy ones the display
/// budget was written for.
fn gallery_documents(tol: Tol) -> Vec<(&'static str, ProfileDoc)> {
    let tour = corpus::documents()
        .into_iter()
        .find(|c| c.name == "die_composed_tour")
        .expect("the tour's die is a corpus document")
        .doc;
    vec![
        ("die_composed_tour", tour),
        ("gallery_ring", gallery_ring_doc(tol)),
    ]
}

/// What a body tessellates to at one δ, in triangles.
fn triangles_at(body: &pncad::topo::AtRestBody<f64>, delta: f64, tol: Tol) -> usize {
    let mesh = pncad::mesh::tessellate(body, delta, tol)
        .unwrap_or_else(|error| panic!("a body tessellates at δ = {delta}: {error:?}"));
    mesh.patches.iter().map(|patch| patch.triangles.len()).sum()
}

/// The mesh's own extent — the diagonal of its points' bounding box,
/// the way `scene::fit_delta` reads it off the scale probe.
fn extent_of(body: &pncad::topo::AtRestBody<f64>, delta: f64, tol: Tol) -> f64 {
    let mesh = pncad::mesh::tessellate(body, delta, tol).expect("a body tessellates");
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in &mesh.positions {
        for (axis, value) in p.to_array().into_iter().enumerate() {
            lo[axis] = lo[axis].min(value);
            hi[axis] = hi[axis].max(value);
        }
    }
    let span: Vec<f64> = (0..3).map(|axis| hi[axis] - lo[axis]).collect();
    (span[0].powi(2) + span[1].powi(2) + span[2].powi(2)).sqrt()
}

/// **The count a body tessellates to has stopped falling by the time δ
/// reaches the body's own extent** — the fact `scene::fit_delta` rests
/// its first rung on, since it reads a count at the scale probe's δ
/// and prices it at the extent.
///
/// So the interval this samples is the one the code pairs: the extent
/// itself, a little above it, and on up to the scale probe's own δ. A
/// body that still subdivided anywhere in there would make the first
/// rung's constant an under-count, and the rung below it dearer than
/// the ladder priced.
///
/// It also holds the other half of the fit's invariant — the count is
/// non-increasing in δ — between the coarsest rung and the picture.
#[test]
fn a_bodys_count_has_stopped_falling_by_its_own_extent() {
    let tol = Tol::witness();
    for (document, doc) in budgeted_documents(tol) {
        let mut session = crate::common::inline_without_door(doc, tol);
        session.pump();
        let body = session
            .landed_body()
            .unwrap_or_else(|| panic!("{document} gathers"));
        // The δ the scale probe runs at, read from the ladder rather
        // than restated: the rows below are about the first rung's
        // count, which is the count AT this δ whatever it is.
        let scale = SCALE_PROBE_DELTA;
        let extent = extent_of(body, scale, tol);
        assert!(
            extent > 0.0 && extent.is_finite(),
            "{document} has no extent to start a ladder at"
        );
        let floor = triangles_at(body, scale, tol);
        for delta in [extent, extent * 1.5, extent * 10.0, extent * 1.0e3] {
            assert_eq!(
                triangles_at(body, delta, tol),
                floor,
                "{document} (extent {extent} m) tessellates differently at δ = {delta} m than \
                 at the scale probe's {scale} m, so the first rung's count is not the count \
                 the ladder prices at the extent"
            );
        }
        assert!(
            floor <= triangles_at(body, INITIAL_DELTA, tol),
            "{document} tessellates to MORE triangles at its own extent than at the starting δ"
        );
    }
}

/// **A budget δ is an answer about the body and the budget, and about
/// nothing else** — ask for a finer δ and the same document opens
/// at the same δ.
///
/// That is what a fit whose probe is placed by the ANSWER buys, and it
/// is not a restatement of the table above: a probe placed by the
/// REQUEST reads the 1/δ constant at a different place for every
/// request, so the same body under the same budget answers a different
/// δ each time it is asked, and the finer the request the more it
/// tessellates to say so.
///
/// The rows are the two gallery documents at the three requests they
/// are opened at — the application's starting δ, [`OVER_BUDGET_DELTA`]
/// and a decade below that — over the requests where the budget binds, which is where
/// there is an answer to be independent.
#[test]
fn a_budget_delta_does_not_depend_on_the_delta_asked_for() {
    let tol = Tol::witness();
    for (document, doc) in gallery_documents(tol) {
        let mut session = crate::common::inline_without_door(doc, tol);
        session.pump();
        let body = session
            .landed_body()
            .unwrap_or_else(|| panic!("{document} gathers"));
        let mut bound: Vec<(f64, f64)> = Vec::new();
        for requested in [INITIAL_DELTA, OVER_BUDGET_DELTA, OVER_BUDGET_DELTA / 10.0] {
            let fitted = scene::fit_delta(body, delta(requested), tol)
                .unwrap_or_else(|error| panic!("{document} fits at {requested}: {error}"));
            if fitted.requested_cost.is_some() {
                bound.push((requested, fitted.delta.get()));
            }
        }
        assert!(
            bound.len() >= 2,
            "{document} is inside the budget at every request here, so it has no answer for \
             this row to hold still"
        );
        let (first_requested, answer) = bound[0];
        for &(requested, delta) in &bound[1..] {
            assert_eq!(
                delta, answer,
                "{document} opens at {delta} when {requested} is asked for and at {answer} \
                 when {first_requested} is, though the budget and the body are the same"
            );
        }
    }
}
