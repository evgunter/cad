//! **Every length is read in the unit of the representation it belongs
//! to** (ISO 10303-43: an item is stated in the context of the
//! representation holding it), and every angle in that context's angle
//! unit.
//!
//! The witnesses are written here from FreeCAD's two-part file: its 1 mm
//! cube, `[0,1]³` in its own unit, placed through holders whose contexts
//! state other units. A pair of placements straddles two contexts, its
//! first item the placed representation's and its second the holder's, so
//! every row's oracle is the closed form of that reading.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::common;
use geom_core::Tol;
use step_import::{ImportOptions, NormalizationKind, StepImport, StepImportError, import_step};

/// The cube's representation, its solid and its shell.
const CUBE: u64 = 36;
const CUBE_SOLID: u64 = 37;
const CUBE_SHELL: u64 = 38;
/// The fixture's one placement at the origin, an item of every
/// representation.
const ORIGIN: u64 = 11;

// Units, by record.
const MM: u64 = 9001;
const INCH: u64 = 9002;
const CM: u64 = 9003;
const METRE: u64 = 9004;
const RADIAN: u64 = 9005;
const DEGREE: u64 = 9006;
const UNITS: &str = "\
#9001 = ( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) );
#9002 = ( CONVERSION_BASED_UNIT('INCH',#9012) LENGTH_UNIT() NAMED_UNIT(#9013) );
#9012 = LENGTH_MEASURE_WITH_UNIT(LENGTH_MEASURE(25.4),#9001);
#9013 = DIMENSIONAL_EXPONENTS(1.,0.,0.,0.,0.,0.,0.);
#9003 = ( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.CENTI.,.METRE.) );
#9004 = ( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT($,.METRE.) );
#9005 = ( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) );
#9006 = ( CONVERSION_BASED_UNIT('DEGREE',#9016) NAMED_UNIT(#9017) PLANE_ANGLE_UNIT() );
#9016 = PLANE_ANGLE_MEASURE_WITH_UNIT(PLANE_ANGLE_MEASURE(0.0174532925199433),#9005);
#9017 = DIMENSIONAL_EXPONENTS(0.,0.,0.,0.,0.,0.,0.);
";

/// The fixture with every record from `#192` on taken out: the cube's
/// representation, placed nowhere, and no sphere.
fn cube_alone() -> String {
    let text = common::freecad_fixture("twobody_importexport");
    let cut = text.find("#192 = ").expect("the first placement record");
    format!("{}ENDSEC;\nEND-ISO-10303-21;\n", &text[..cut])
}

fn append(text: &str, block: &str) -> String {
    let at = text.rfind("ENDSEC;").expect("an ENDSEC");
    format!("{}{block}{}", &text[..at], &text[at..])
}

/// `text` with its one occurrence of `old` replaced.
fn swap(text: &str, old: &str, new: &str) -> String {
    assert_eq!(text.matches(old).count(), 1, "one {old}");
    text.replace(old, new)
}

/// The cube's context restated with length unit `unit`.
fn cube_in(text: &str, unit: u64) -> String {
    swap(
        text,
        "((#188,#189,#190))",
        &format!("((#{unit},#189,#190))"),
    )
}

/// A frame at `origin`, in the unit of the representation that holds it,
/// whose x-axis is `x`.
#[derive(Clone, Copy)]
struct At([f64; 3], [f64; 3]);
const X: [f64; 3] = [1.0, 0.0, 0.0];
const Y: [f64; 3] = [0.0, 1.0, 0.0];

/// An assembly written record by record.
#[derive(Default)]
struct Assembly {
    records: String,
    next: u64,
    /// Each representation's items and context.
    reps: BTreeMap<u64, (Vec<u64>, u64)>,
}

impl Assembly {
    fn new() -> Self {
        Self {
            records: UNITS.to_owned(),
            next: 10_000,
            ..Self::default()
        }
    }

    fn id(&mut self) -> u64 {
        self.next += 1;
        self.next
    }

    /// A context stating `units`, and no uncertainty.
    fn context(&mut self, units: &[u64]) -> u64 {
        let id = self.id();
        let units: Vec<_> = units.iter().map(|u| format!("#{u}")).collect();
        let assigned = if units.is_empty() {
            String::new()
        } else {
            format!("GLOBAL_UNIT_ASSIGNED_CONTEXT(({}))", units.join(","))
        };
        writeln!(
            self.records,
            "#{id} = ( GEOMETRIC_REPRESENTATION_CONTEXT(3) {assigned} \
             REPRESENTATION_CONTEXT('','') );"
        )
        .unwrap();
        id
    }

    /// A representation that holds placements, in a context of its own
    /// stating `units`.
    fn holder(&mut self, units: &[u64]) -> u64 {
        let context = self.context(units);
        let id = self.id();
        self.reps.insert(id, (vec![ORIGIN], context));
        id
    }

    fn frame(&mut self, At(origin, x): At) -> u64 {
        let (at, point, dir) = (self.id(), self.id(), self.id());
        let list = |v: [f64; 3]| format!("({:?},{:?},{:?})", v[0], v[1], v[2]);
        writeln!(
            self.records,
            "#{at} = AXIS2_PLACEMENT_3D('',#{point},$,#{dir});\n\
             #{point} = CARTESIAN_POINT('',{});\n\
             #{dir} = DIRECTION('',{});",
            list(origin),
            list(x)
        )
        .unwrap();
        at
    }

    /// Relates the two placements as `rep` placed into `into`.
    fn relate(&mut self, (rep, one): (u64, u64), (into, two): (u64, u64)) -> u64 {
        let (relationship, transform) = (self.id(), self.id());
        writeln!(
            self.records,
            "#{relationship} = ( REPRESENTATION_RELATIONSHIP('','',#{rep},#{into}) \
             REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION(#{transform}) \
             SHAPE_REPRESENTATION_RELATIONSHIP() );\n\
             #{transform} = ITEM_DEFINED_TRANSFORMATION('','',#{one},#{two});"
        )
        .unwrap();
        relationship
    }

    /// `rep`'s own origin placed at `at` in the holder `into`, which lists
    /// the placement among its items.
    fn place(&mut self, rep: u64, into: u64, at: At) -> u64 {
        let two = self.frame(at);
        self.reps.get_mut(&into).expect("a holder").0.push(two);
        self.relate((rep, ORIGIN), (into, two))
    }

    /// The file: `base` with this assembly's records.
    fn text(&self, base: &str) -> String {
        let mut block = self.records.clone();
        for (id, (items, context)) in &self.reps {
            let items: Vec<_> = items.iter().map(|i| format!("#{i}")).collect();
            writeln!(
                block,
                "#{id} = SHAPE_REPRESENTATION('',({}),#{context});",
                items.join(",")
            )
            .unwrap();
        }
        append(base, &block)
    }
}

fn import(text: &str) -> Result<StepImport, StepImportError> {
    import_step(text, &ImportOptions::default(), Tol::witness())
}

fn refusal(text: &str) -> StepImportError {
    match import(text) {
        Err(e) => e,
        Ok(StepImport::Wireframe { curves, .. }) => {
            panic!("a refusal was expected, got {} curves", curves.len())
        }
        Ok(imported) => panic!("a refusal was expected, got {:?}", boxes(imported)),
    }
}

/// One solid's extent, in millimetres.
type Extent = ([f64; 3], [f64; 3]);

/// Each solid's extent over its vertices, and the body's volume, in mm.
fn boxes(imported: StepImport) -> (Vec<Extent>, f64) {
    let StepImport::Solid { body, .. } = imported else {
        panic!("a solid was expected");
    };
    let volume = topo::test_support::pinned_volume("the assembly", &body, Tol::witness()).volume;
    let body = body.into_body();
    let extents = body
        .solids()
        .map(|(_, solid)| {
            let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
            for &shell in &solid.shells {
                for &face in &body.get_shell(shell).unwrap().faces {
                    for (key, _, _) in body.face(face).unwrap().loops() {
                        let topo::LoopBoundary::Cycle { first } =
                            body.get_loop(key).unwrap().boundary
                        else {
                            continue;
                        };
                        for half in body.loop_cycle(first).unwrap() {
                            let start = body.get_half_edge(half).unwrap().start;
                            let p = body
                                .get_point(body.get_vertex(start).unwrap().point)
                                .unwrap();
                            for (k, c) in [p.x, p.y, p.z].into_iter().enumerate() {
                                lo[k] = lo[k].min(c * 1e3);
                                hi[k] = hi[k].max(c * 1e3);
                            }
                        }
                    }
                }
            }
            (lo, hi)
        })
        .collect();
    (extents, volume * 1e9)
}

/// The assembly is cubes at exactly these extents (mm), in this order,
/// and measures their volume. A cube's centroid is its extent's middle,
/// so the extents pin the centroids too.
fn assert_cubes(text: &str, want: &[Extent]) {
    let imported = import(text).unwrap_or_else(|e| panic!("{}", e.render()));
    let (got, volume) = boxes(imported);
    assert_eq!(got.len(), want.len(), "solids: {got:?}");
    let mut total = 0.0;
    for (i, ((lo, hi), (want_lo, want_hi))) in got.iter().zip(want).enumerate() {
        for k in 0..3 {
            assert!(
                (lo[k] - want_lo[k]).abs() <= 1e-9 && (hi[k] - want_hi[k]).abs() <= 1e-9,
                "solid {i} stands at {lo:?}..{hi:?} mm, not {want_lo:?}..{want_hi:?}"
            );
        }
        total += (0..3).map(|k| want_hi[k] - want_lo[k]).product::<f64>();
    }
    assert!(
        (volume - total).abs() <= 1e-9 * total,
        "volume {volume} mm³, not {total}"
    );
}

/// The cube of side `side` with its low corner at `lo`.
fn cube(lo: [f64; 3], side: f64) -> Extent {
    (lo, lo.map(|c| c + side))
}

/// A part in millimetres, 1 along x of a holder in another unit; and a
/// part in inches in a holder in millimetres.
#[test]
fn a_holder_in_another_unit_places_in_its_own() {
    for (unit, mm) in [(MM, 1.0), (INCH, 25.4), (CM, 10.0), (METRE, 1000.0)] {
        let mut a = Assembly::new();
        let root = a.holder(&[unit]);
        a.place(CUBE, root, At([0.5, 0.0, 0.0], X));
        assert_cubes(&a.text(&cube_alone()), &[cube([0.5 * mm, 0.0, 0.0], 1.0)]);
    }
    let mut a = Assembly::new();
    let root = a.holder(&[MM]);
    a.place(CUBE, root, At([1.0, 0.0, 0.0], X));
    assert_cubes(
        &a.text(&cube_in(&cube_alone(), INCH)),
        &[cube([1.0, 0.0, 0.0], 25.4)],
    );
}

/// The first placement of a pair is stated in the placed representation's
/// unit: the cube's point `(1, 0, 0)` mm goes to `(1, 0, 0)` in.
#[test]
fn the_first_placement_is_read_in_the_placed_representations_unit() {
    let mut a = Assembly::new();
    let root = a.holder(&[INCH]);
    let one = a.frame(At([1.0, 0.0, 0.0], X));
    let two = a.frame(At([1.0, 0.0, 0.0], X));
    a.reps.get_mut(&root).unwrap().0.push(two);
    a.relate((CUBE, one), (root, two));
    let base = swap(
        &cube_alone(),
        "REPRESENTATION('',(#11,#37),#187)",
        &format!("REPRESENTATION('',(#11,#37,#{one}),#187)"),
    );
    assert_cubes(&a.text(&base), &[cube([24.4, 0.0, 0.0], 1.0)]);
}

/// Four levels, a unit each, and a quarter turn in the second:
///
/// ```text
/// cube (mm) → A (in): (x, y, z) ↦ (x + 25.4, y, z)
/// A → B (m):          (x, y, z) ↦ (50 − y, x, z)
/// B → root (cm):      (x, y, z) ↦ (x, y + 30, z)
/// ```
#[test]
fn nested_assemblies_read_each_level_in_its_own_unit() {
    let mut a = Assembly::new();
    let (inner, middle, root) = (a.holder(&[INCH]), a.holder(&[METRE]), a.holder(&[CM]));
    a.place(CUBE, inner, At([1.0, 0.0, 0.0], X));
    a.place(inner, middle, At([0.05, 0.0, 0.0], Y));
    a.place(middle, root, At([0.0, 3.0, 0.0], X));
    assert_cubes(&a.text(&cube_alone()), &[cube([49.0, 55.4, 0.0], 1.0)]);
}

/// One part under two sub-assemblies of different units, both placed in
/// one root: `2 in + 1 m` and `2 cm + 3 m` along x.
#[test]
fn a_part_under_two_assemblies_is_placed_in_each_ones_unit() {
    let mut a = Assembly::new();
    let (one, other, root) = (a.holder(&[INCH]), a.holder(&[CM]), a.holder(&[METRE]));
    a.place(CUBE, one, At([2.0, 0.0, 0.0], X));
    a.place(CUBE, other, At([2.0, 0.0, 0.0], X));
    a.place(one, root, At([1.0, 0.0, 0.0], X));
    a.place(other, root, At([3.0, 0.0, 0.0], X));
    assert_cubes(
        &a.text(&cube_alone()),
        &[cube([1050.8, 0.0, 0.0], 1.0), cube([3020.0, 0.0, 0.0], 1.0)],
    );
}

/// Two parts in two units, each its own: a cube in inches beside the
/// sphere of radius 0.5 mm.
#[test]
fn two_parts_in_two_units_are_each_built_in_their_own() {
    let text = cube_in(
        &append(&common::freecad_fixture("twobody_importexport"), UNITS),
        INCH,
    );
    // The sphere stands at x = 3 mm, inside an inch cube: move it off.
    let text = swap(
        &text,
        "#20 = CARTESIAN_POINT('',(0.,0.,0.));",
        "#20 = CARTESIAN_POINT('',(100.,0.,0.));",
    );
    let (got, volume) = boxes(import(&text).unwrap_or_else(|e| panic!("{}", e.render())));
    assert_eq!(got[0], ([0.0; 3], [25.4; 3]));
    let (lo, hi) = got[1];
    assert!(
        (lo[0] - 103.0).abs() < 1e-9 && (hi[2] - lo[2] - 1.0).abs() < 1e-9,
        "the sphere's poles: {lo:?}..{hi:?}"
    );
    let want = 25.4_f64.powi(3) + std::f64::consts::PI / 6.0;
    assert!((volume - want).abs() <= 1e-9 * want, "{volume} vs {want}");
}

/// Two solids of one shell, held in millimetres and in inches: every
/// surface, curve and point is one record read twice, once in each unit.
#[test]
fn records_two_parts_share_are_read_in_each_parts_unit() {
    let mut a = Assembly::new();
    let root = a.holder(&[METRE]);
    let inches = a.holder(&[INCH]);
    let solid = a.id();
    writeln!(
        a.records,
        "#{solid} = MANIFOLD_SOLID_BREP('',#{CUBE_SHELL});"
    )
    .unwrap();
    a.reps.get_mut(&inches).unwrap().0.push(solid);
    a.place(CUBE, root, At([0.0, 0.0, 0.0], X));
    a.place(inches, root, At([1.0, 0.0, 0.0], X));
    a.place(CUBE, root, At([2.0, 0.0, 0.0], X));
    assert_cubes(
        &a.text(&cube_alone()),
        &[
            cube([0.0; 3], 1.0),
            cube([1000.0, 0.0, 0.0], 25.4),
            cube([2000.0, 0.0, 0.0], 1.0),
        ],
    );
}

/// One solid that two representations hold is one solid only where both
/// state it in one unit.
#[test]
fn a_solid_held_in_two_units_refuses() {
    let held = |unit| {
        let mut a = Assembly::new();
        let other = a.holder(&[unit]);
        a.reps.get_mut(&other).unwrap().0.push(CUBE_SOLID);
        a.text(&cube_alone())
    };
    assert_cubes(&held(MM), &[cube([0.0; 3], 1.0)]);
    match refusal(&held(INCH)) {
        StepImportError::Structure {
            id: CUBE_SOLID,
            what,
        } => assert!(what.contains("two different units"), "{what}"),
        other => panic!("the solid refuses, got {}", other.render()),
    }
    // In one length unit and two angle units, too: here a cone's.
    let mut a = Assembly::new();
    let other = a.holder(&[MM, DEGREE]);
    a.reps.get_mut(&other).unwrap().0.push(CONE_SOLID);
    match refusal(&a.text(CONE)) {
        StepImportError::Structure {
            id: CONE_SOLID,
            what,
        } => assert!(what.contains("two different units"), "{what}"),
        other => panic!("the cone refuses, got {}", other.render()),
    }
    // A context with no length unit is what there is to mend.
    let mut a = Assembly::new();
    let other = a.holder(&[]);
    a.reps.get_mut(&other).unwrap().0.push(CUBE_SOLID);
    match refusal(&a.text(&cube_alone())) {
        StepImportError::MalformedRecord { id, .. } => assert_eq!(id, a.reps[&other].1),
        other => panic!("the solid refuses, got {}", other.render()),
    }
}

/// A holder whose context states no length unit, or two, places nothing:
/// the refusal names the context, or the second unit.
#[test]
fn a_holder_stating_no_length_unit_or_two_refuses() {
    for units in [&[][..], &[RADIAN]] {
        let mut a = Assembly::new();
        let root = a.holder(units);
        a.place(CUBE, root, At([1.0, 0.0, 0.0], X));
        let context = a.reps[&root].1;
        match refusal(&a.text(&cube_alone())) {
            StepImportError::MalformedRecord { id, expected } => {
                assert_eq!(id, context, "{expected}");
                assert!(expected.contains("states a length unit"), "{expected}");
            }
            other => panic!("no unit refuses, got {}", other.render()),
        }
    }
    let mut a = Assembly::new();
    let root = a.holder(&[MM, INCH]);
    a.place(CUBE, root, At([1.0, 0.0, 0.0], X));
    match refusal(&a.text(&cube_alone())) {
        StepImportError::UnsupportedUnit { id: INCH, found } => {
            assert!(found.contains("second, different length unit"), "{found}");
        }
        other => panic!("two units refuse, got {}", other.render()),
    }
}

/// A context answers only what is asked of it: a holder that states units
/// of other quantities, or two for an angle that it states none of, places
/// by its length unit, and so does one of any subtype.
#[test]
fn a_unit_that_nothing_is_stated_in_refuses_nothing() {
    const OTHERS: &str = "\
#9021 = ( MASS_UNIT() NAMED_UNIT(*) SI_UNIT(.KILO.,.GRAM.) );
#9022 = ( NAMED_UNIT(*) SI_UNIT($,.SECOND.) TIME_UNIT() );
#9023 = ( NAMED_UNIT(#9017) RATIO_UNIT() );
#9024 = ( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT(.MILLI.,.RADIAN.) );
";
    let placed = |others: &[u64], part: bool| {
        let mut a = Assembly::new();
        a.records.push_str(OTHERS);
        let root = a.holder(&[&[INCH], others].concat());
        a.place(CUBE, root, At([1.0, 0.0, 0.0], X));
        let own: String = others.iter().map(|u| format!(",#{u}")).collect();
        let base = cube_alone();
        a.text(&if part {
            swap(&base, "((#188,#189,#190))", &format!("((#188{own}))"))
        } else {
            base
        })
    };
    let want = [cube([25.4, 0.0, 0.0], 1.0)];
    for others in [&[9021][..], &[9022], &[9023], &[9024], &[RADIAN, DEGREE]] {
        assert_cubes(&placed(others, false), &want);
        assert_cubes(&placed(others, true), &want);
    }
    let text = placed(&[], false);
    let root = text
        .lines()
        .find(|l| l.contains("= SHAPE_REPRESENTATION('',(#11,#1"))
        .expect("the holder");
    let named = root.replace("REPRESENTATION(", "REPRESENTATION_WITH_PARAMETERS(");
    assert_cubes(&swap(&text, root, &named), &want);
}

/// A placement that its own representation does not list is in no context
/// the file names. In one unit that asks nothing; in two, it refuses.
#[test]
fn a_placement_its_representation_does_not_list_refuses_between_two_units() {
    let unlisted = |unit, first: bool| {
        let mut a = Assembly::new();
        let root = a.holder(&[unit]);
        let two = a.frame(At([1.0, 0.0, 0.0], X));
        if first {
            a.relate((CUBE, two), (root, ORIGIN));
        } else {
            a.relate((CUBE, ORIGIN), (root, two));
        }
        a.text(&cube_alone())
    };
    assert_cubes(&unlisted(MM, true), &[cube([-1.0, 0.0, 0.0], 1.0)]);
    assert_cubes(&unlisted(MM, false), &[cube([1.0, 0.0, 0.0], 1.0)]);
    for first in [false, true] {
        match refusal(&unlisted(INCH, first)) {
            StepImportError::Structure { what, .. } => {
                assert!(what.contains("which unit"), "{what}");
            }
            other => panic!("the pair refuses, got {}", other.render()),
        }
    }
}

/// `MAPPED_ITEM`, the other way that a file states a placement, is not
/// read: it refuses as itself, whatever units its two contexts state.
#[test]
fn a_mapped_item_refuses_as_itself() {
    let mut a = Assembly::new();
    let root = a.holder(&[INCH]);
    let at = a.frame(At([1.0, 0.0, 0.0], X));
    let (map, item) = (a.id(), a.id());
    writeln!(
        a.records,
        "#{map} = REPRESENTATION_MAP(#{ORIGIN},#{CUBE});\n\
         #{item} = MAPPED_ITEM('',#{map},#{at});"
    )
    .unwrap();
    a.reps.get_mut(&root).unwrap().0.push(item);
    match refusal(&a.text(&cube_alone())) {
        StepImportError::UnsupportedEntity { id, keyword } => {
            assert_eq!((id, keyword.as_str()), (item, "MAPPED_ITEM"));
        }
        other => panic!("the mapped item refuses, got {}", other.render()),
    }
}

/// An uncertainty names the unit it is stated in, which need not be its
/// context's: 1e-7 mm in a context of inches is 1e-10 m.
#[test]
fn an_uncertainty_is_read_in_the_unit_it_names() {
    let text = cube_in(&append(&cube_alone(), UNITS), INCH);
    let imported = import(&text).unwrap_or_else(|e| panic!("{}", e.render()));
    let StepImport::Solid { eps_in, .. } = &imported else {
        panic!("a solid was expected");
    };
    assert_eq!(*eps_in, 1e-10);
    assert_eq!(boxes(imported).0, [([0.0; 3], [25.4; 3])]);
}

const CONE: &str = include_str!("fixtures/freecad/cone_trunc.step");
/// The fixture's solid.
const CONE_SOLID: u64 = 15;
/// The fixture's context, and its half-angle in radians and degrees.
const CONE_CONTEXT: u64 = 68;
const RADIANS: &str = "0.463647609001";
const DEGREES: &str = "26.56505117705";

/// The cone's volume in mm³: a frustum of radii 1 and 0.5, 1 high.
const CONE_VOLUME: f64 = std::f64::consts::PI * 1.75 / 3.0;

/// A cone whose context states no angle unit refuses naming the context;
/// a file that states no angle needs none.
#[test]
fn a_cone_in_a_context_with_no_angle_unit_refuses() {
    let text = swap(CONE, "(#69,#70,#71)", "(#69,#71)");
    match refusal(&text) {
        StepImportError::MalformedRecord { id, expected } => {
            assert_eq!(id, CONE_CONTEXT);
            assert!(expected.contains("states a plane-angle unit"), "{expected}");
        }
        other => panic!("the cone refuses, got {}", other.render()),
    }
    let text = swap(&cube_alone(), "((#188,#189,#190))", "((#188,#190))");
    assert_cubes(&text, &[cube([0.0; 3], 1.0)]);
}

/// The fixture's records with every id moved up by `by`.
fn moved_up(text: &str, by: u64) -> String {
    let start = text.find("DATA;").unwrap() + "DATA;".len();
    let data = &text[start..text.rfind("ENDSEC;").unwrap()];
    let mut out = String::new();
    for (i, piece) in data.split('#').enumerate() {
        let digits = piece.bytes().take_while(u8::is_ascii_digit).count();
        match piece[..digits].parse::<u64>() {
            Ok(id) if i > 0 => write!(out, "#{}{}", id + by, &piece[digits..]).unwrap(),
            _ if i > 0 => write!(out, "#{piece}").unwrap(),
            _ => out.push_str(piece),
        }
    }
    out
}

/// Two cones, one stated in radians and one in degrees, are the same
/// cone; where the second's context states no angle unit, the first's is
/// not lent to it.
#[test]
fn an_angle_is_read_in_its_own_contexts_unit() {
    let second = |angle: &str| {
        let restated = swap(
            &swap(CONE, "(#69,#70,#71)", &format!("(#69,{angle}#71)")),
            RADIANS,
            DEGREES,
        );
        let mut a = Assembly::new();
        let root = a.holder(&[MM]);
        a.place(10, root, At([0.0; 3], X));
        a.place(1010, root, At([50.0, 0.0, 0.0], X));
        a.text(&append(CONE, &moved_up(&restated, 1000)))
    };
    // Moved up with the rest, the reference lands on the unit.
    let degree = format!("#{},", DEGREE - 1000);
    let (_, volume) = boxes(import(&second(&degree)).unwrap_or_else(|e| panic!("{}", e.render())));
    assert!(
        (volume - 2.0 * CONE_VOLUME).abs() <= 1e-6 * CONE_VOLUME,
        "two cones measure {volume} mm³"
    );
    match refusal(&second("")) {
        StepImportError::MalformedRecord { id, .. } => assert_eq!(id, CONE_CONTEXT + 1000),
        other => panic!("the second cone refuses, got {}", other.render()),
    }
}

/// `levels` holders, each placed twice into the next: a cube copied
/// `2^levels` times from two placements a level, 2 mm apart at the first
/// and twice as far at each one up.
fn doubling(levels: u32) -> String {
    let mut a = Assembly::new();
    let mut below = CUBE;
    for level in 0..levels {
        let holder = a.holder(&[MM]);
        a.place(below, holder, At([0.0; 3], X));
        a.place(
            below,
            holder,
            At([2.0 * f64::from(level).exp2(), 0.0, 0.0], X),
        );
        below = holder;
    }
    a.text(&cube_alone())
}

/// Every path is an instance, and a graph whose paths pass the bound
/// refuses before one is walked, naming the part and the bound.
#[test]
fn an_assembly_that_doubles_at_every_level_is_laid_out_or_refused_by_its_count() {
    // The innermost placement turns slowest: the instances are ordered by
    // the ids of their placements, innermost first.
    let want: Vec<_> = [0.0, 4.0, 2.0, 6.0]
        .map(|x| cube([x, 0.0, 0.0], 1.0))
        .to_vec();
    assert_cubes(&doubling(2), &want);
    // Holders above the copies are no more copies: four, under 2¹⁵ more.
    let mut a = Assembly::new();
    let mut below = CUBE;
    for level in 0..(1 << 15) + 2 {
        let holder = a.holder(&[MM]);
        a.place(below, holder, At([0.0; 3], X));
        if level < 2 {
            a.place(
                below,
                holder,
                At([2.0 * f64::from(level).exp2(), 0.0, 0.0], X),
            );
        }
        below = holder;
    }
    assert_cubes(&a.text(&cube_alone()), &want);
    for levels in [30, 200] {
        match refusal(&doubling(levels)) {
            StepImportError::AssemblySpent { id: CUBE, out } => {
                assert_eq!((out.cap().name(), out.spent()), ("assembly_copies", 0));
            }
            other => panic!("{levels} levels refuse, got {}", other.render()),
        }
    }
}

/// A pair that the two representations list the other way round refuses
/// in any units, naming both placements, though a shared origin is in
/// both lists. Where a list is only short, the record is read as it is.
#[test]
fn a_pair_of_placements_listed_the_other_way_round_refuses() {
    let crossed = |unit, shared: bool| {
        let mut a = Assembly::new();
        let root = a.holder(&[unit]);
        let first = a.frame(At([5.0, 0.0, 0.0], X));
        let items = &mut a.reps.get_mut(&root).unwrap().0;
        if !shared {
            items.clear();
        }
        items.push(first);
        a.relate((CUBE, first), (root, ORIGIN));
        (a.text(&cube_alone()), first, root)
    };
    for unit in [MM, INCH] {
        for shared in [false, true] {
            let (text, at, into) = crossed(unit, shared);
            match refusal(&text) {
                StepImportError::PlacementsCrossed {
                    first,
                    second,
                    placed,
                    holder,
                    ..
                } => assert_eq!(
                    (first, second, placed, holder),
                    (at, ORIGIN, CUBE, into),
                    "unit #{unit}, shared {shared}"
                ),
                other => panic!("the pair refuses, got {}", other.render()),
            }
        }
    }
    // The part lists its solid alone: nothing says that the pair is crossed.
    let (text, ..) = crossed(MM, true);
    let text = swap(
        &text,
        "REPRESENTATION('',(#11,#37),#187)",
        "REPRESENTATION('',(#37),#187)",
    );
    assert_cubes(&text, &[cube([-5.0, 0.0, 0.0], 1.0)]);
}

/// A pair listed the other way round is in no doubt where both ways to
/// read it place every part alike, and then it is read. The two are
/// inverse motions: none and none, or half a turn about one axis. They
/// are told apart over the whole box that a part can stand in, so a turn
/// that no frame's own size shows refuses.
#[test]
fn a_pair_listed_the_other_way_round_is_read_where_both_ways_place_alike() {
    // The part's list has `second` and the holder's `first`, each stated
    // in its own list's unit.
    let crossed = |unit, first: At, second: At| {
        let mut a = Assembly::new();
        let root = a.holder(&[unit]);
        let (one, two) = (a.frame(first), a.frame(second));
        a.reps.get_mut(&root).unwrap().0 = vec![one];
        a.relate((CUBE, one), (root, two));
        swap(
            &a.text(&cube_alone()),
            "REPRESENTATION('',(#11,#37),#187)",
            &format!("REPRESENTATION('',(#{two},#37),#187)"),
        )
    };
    let reads = |text: &str, corner| assert_cubes(text, &[cube(corner, 1.0)]);
    let refuses = |text: &str| match refusal(text) {
        StepImportError::PlacementsCrossed { .. } => {}
        other => panic!("the pair refuses, got {}", other.render()),
    };
    let origin = At([0.0; 3], X);
    let off = At([5.0, 6.0, 7.0], Y);
    reads(&crossed(MM, origin, origin), [0.0; 3]);
    reads(&crossed(MM, off, off), [0.0; 3]);
    let turned = At([0.0; 3], [-1.0, 0.0, 0.0]);
    reads(&crossed(MM, origin, turned), [-1.0, -1.0, 0.0]);
    // One point in two units is two places, alike whichever is read first.
    reads(&crossed(INCH, origin, origin), [0.0; 3]);
    let along = At([5.0, 0.0, 0.0], X);
    reads(&crossed(INCH, along, along), [5.0 * 24.4, 0.0, 0.0]);
    refuses(&crossed(INCH, origin, along));

    // The band's two edges, in the fixture's millimetres: a shift by `d`
    // stands `2d` from its inverse, and a turn by `d / R` as far at `R`,
    // the box's reach, though both frames stand at the origin.
    // The file declares 1e-7 mm, which the run's ε floors.
    let run = geom_core::Band::linear(Tol::witness()).unwrap();
    let floored = (1e-10 / Tol::witness().eps()).max(1.0);
    let (zero, undecided) = (floored * run.zero(), floored * run.escalate());
    let reach = geom_core::tolerance::SESSION_BOX_EXTENT;
    for (apart, read) in [
        (0.9 * zero, true),
        (0.5 * (zero + undecided), false),
        (1.1 * undecided, false),
    ] {
        let shift = At([1e3 * apart / 2.0, 0.0, 0.0], X);
        let turn = At([0.0; 3], [1.0, apart / (2.0 * reach * 2.0_f64.sqrt()), 0.0]);
        for second in [shift, turn] {
            let text = crossed(MM, origin, second);
            if read {
                reads(&text, [0.0; 3]);
                // Read, and both moves said: the choice between the two
                // ways, and the motion taken as none, half as far.
                let model = import(&text).unwrap();
                let said: Vec<_> = model
                    .normalizations()
                    .iter()
                    .filter_map(|n| match n.kind {
                        NormalizationKind::PlacementReadAsStated { moved_by, .. } => {
                            Some(("as stated", moved_by / apart))
                        }
                        NormalizationKind::PlacementSnappedToIdentity { moved_by, .. } => {
                            Some(("identity", 2.0 * moved_by / apart))
                        }
                        _ => None,
                    })
                    .collect();
                assert_eq!(said.len(), 2, "{said:?}");
                assert_eq!((said[0].0, said[1].0), ("as stated", "identity"));
                assert!(
                    said.iter().all(|(_, of)| (of - 1.0).abs() < 1e-3),
                    "{said:?}"
                );
            } else {
                refuses(&text);
            }
        }
    }
}

/// An origin and an offset that both representations list fit the pair as
/// it is stated, whatever else they fit.
#[test]
fn a_pair_that_both_representations_list_whole_is_read_as_stated() {
    let mut a = Assembly::new();
    let root = a.holder(&[MM]);
    let at = a.frame(At([5.0, 0.0, 0.0], X));
    a.reps.get_mut(&root).unwrap().0.push(at);
    a.relate((CUBE, ORIGIN), (root, at));
    let text = swap(
        &a.text(&cube_alone()),
        "REPRESENTATION('',(#11,#37),#187)",
        &format!("REPRESENTATION('',(#11,#{at},#37),#187)"),
    );
    assert_cubes(&text, &[cube([5.0, 0.0, 0.0], 1.0)]);
}

const WIRE: &str = include_str!("fixtures/curveset_rational_circle.step");
/// The wireframe's representation, which lists the placement `#13`.
const WIRE_REP: u64 = 19;
const WIRE_ORIGIN: u64 = 13;

/// A representation that lists the wireframe's origin, in `unit`.
fn wire_holder(a: &mut Assembly, unit: u64) -> u64 {
    let id = a.holder(&[unit]);
    a.reps.get_mut(&id).unwrap().0 = vec![WIRE_ORIGIN];
    id
}

/// Places `rep` into `into` at `at`.
fn wire_place(a: &mut Assembly, rep: u64, into: u64, at: At) {
    let two = a.frame(at);
    a.reps.get_mut(&into).unwrap().0.push(two);
    a.relate((rep, WIRE_ORIGIN), (into, two));
}

fn wires(text: &str) -> Vec<step_import::WireframeCurve> {
    match import(text) {
        Ok(StepImport::Wireframe { curves, .. }) => curves,
        Ok(_) => panic!("a wireframe was expected"),
        Err(e) => panic!("{}", e.render()),
    }
}

/// The fixture with the curve `#9100` of `records` for its circle.
fn wire_of(records: &str) -> String {
    append(&swap(WIRE, "('', (#8))", "('', (#9100))"), records)
}

/// A line along y through `(x, 0, 0)` m.
fn line_at(x: f64) -> String {
    wire_of(&format!(
        "#9100 = LINE('',#9101,#9102);\n\
         #9101 = CARTESIAN_POINT('',({x:?},0.,0.));\n\
         #9102 = VECTOR('',#9103,1.);\n\
         #9103 = DIRECTION('',(0.,1.,0.));\n"
    ))
}

/// `base` placed once at `at`, in `unit`.
fn wire_placed(base: &str, unit: u64, at: At) -> String {
    let mut a = Assembly::new();
    let up = wire_holder(&mut a, unit);
    wire_place(&mut a, WIRE_REP, up, at);
    a.text(base)
}

/// `base` placed once at `(x, 0, 0)` m.
fn wire_moved(base: &str, x: f64) -> String {
    wire_placed(base, METRE, At([x, 0.0, 0.0], X))
}

/// `base` placed twice into each of `levels` holders.
fn wire_doubled(base: &str, levels: u32) -> String {
    let mut a = Assembly::new();
    let mut below = WIRE_REP;
    for _ in 0..levels {
        let up = wire_holder(&mut a, MM);
        wire_place(&mut a, below, up, At([0.0; 3], X));
        wire_place(&mut a, below, up, At([1.0, 0.0, 0.0], X));
        below = up;
    }
    a.text(base)
}

/// A wireframe is placed as a solid is: one copy for each path, by the
/// composed motion, each level in its own unit. The fixture is a circle of
/// radius 5 mm about the origin, in metres.
#[test]
fn a_placed_wireframe_is_copied_and_moved_with_its_assembly() {
    let mut a = Assembly::new();
    let (inner, root) = (wire_holder(&mut a, INCH), wire_holder(&mut a, CM));
    wire_place(&mut a, WIRE_REP, inner, At([1.0, 0.0, 0.0], X));
    wire_place(&mut a, inner, root, At([0.0, 3.0, 0.0], Y));
    wire_place(&mut a, inner, root, At([0.0, 0.0, 7.0], X));
    let curves = wires(&a.text(WIRE));
    // Along x by an inch, then turned a quarter and moved, or moved.
    let want = [[0.0, 55.4, 0.0], [25.4, 0.0, 70.0]];
    assert_eq!(curves.len(), want.len());
    for (curve, want) in curves.iter().zip(want) {
        assert!(curve.span.is_none());
        for k in 0..8 {
            let p = curve
                .carrier
                .eval(std::f64::consts::FRAC_PI_4 * f64::from(k));
            let (x, y, z) = (
                p.x * 1e3 - want[0],
                p.y * 1e3 - want[1],
                p.z * 1e3 - want[2],
            );
            assert!(
                (x.hypot(y) - 5.0).abs() <= 1e-9 && z.abs() <= 1e-9,
                "{p:?} is not on the circle of 5 mm about {want:?} mm"
            );
        }
    }
}

/// A curve that is part of its carrier is placed as that part: a quarter
/// circle and a segment, each a spline that import reads as its closed
/// form. A whole line is placed too, which has no ends.
#[test]
fn a_placed_curve_keeps_the_part_of_its_carrier_that_it_is() {
    let quarter = wire_of(
        "#9100 = ( BOUNDED_CURVE() B_SPLINE_CURVE(2,(#9101,#9102,#9103),.UNSPECIFIED.,.F.,.U.) \
         B_SPLINE_CURVE_WITH_KNOTS((3,3),(0.,1.),.UNSPECIFIED.) CURVE() \
         GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_CURVE((1.,0.7071067811865476,1.)) \
         REPRESENTATION_ITEM('') );\n\
         #9101 = CARTESIAN_POINT('',(0.005,0.,0.));\n\
         #9102 = CARTESIAN_POINT('',(0.005,0.005,0.));\n\
         #9103 = CARTESIAN_POINT('',(0.,0.005,0.));\n",
    );
    let segment = wire_of(
        "#9100 = B_SPLINE_CURVE_WITH_KNOTS('',1,(#9101,#9102),.UNSPECIFIED.,.F.,.U.,(2,2),(0.,1.),\
         .UNSPECIFIED.);\n\
         #9101 = CARTESIAN_POINT('',(0.005,0.,0.));\n\
         #9102 = CARTESIAN_POINT('',(0.,0.005,0.));\n",
    );
    for (what, base) in [("a quarter", quarter), ("a segment", segment)] {
        // Moved alone, and turned a quarter about z and moved by inches.
        for (placed, ends) in [
            (wire_moved(&base, 3.0), [[3.005, 0.0], [3.0, 0.005]]),
            (
                wire_placed(&base, INCH, At([2.0, 3.0, 0.0], Y)),
                [[0.0508, 0.0812], [0.0458, 0.0762]],
            ),
        ] {
            let curves = wires(&placed);
            let [curve] = curves.as_slice() else {
                panic!("{what}: one curve, got {curves:?}");
            };
            let Some((from, to)) = curve.span else {
                panic!("{what} is part of its carrier: {curve:?}");
            };
            for (t, [x, y]) in [from, to].into_iter().zip(ends) {
                let p = curve.carrier.eval(t);
                assert!(
                    (p.x - x).hypot(p.y - y).hypot(p.z) <= 1e-12,
                    "{what} ends at {p:?}, and not at ({x}, {y}, 0)"
                );
            }
        }
    }
    let curves = wires(&wire_moved(&line_at(2.0), 3.0));
    assert_eq!(curves.len(), 1);
    assert!((curves[0].carrier.eval(0.0).x - 5.0).abs() <= 1e-12);
}

/// A curve moved past the last finite number refuses, whatever its kind.
#[test]
fn a_curve_placed_past_the_last_number_refuses() {
    let spline = swap(WIRE, "(0.005, 0.0, 0.0)", "(1.7e308, 0.0, 0.0)");
    for base in [spline, line_at(1.7e308)] {
        match refusal(&wire_moved(&base, 1.7e308)) {
            StepImportError::Structure { what, .. } => {
                assert!(what.contains("not a finite number"), "{what}");
            }
            other => panic!("the placement refuses, got {}", other.render()),
        }
    }
}

/// A wireframe's copies are bounded, by the size of its curves: 2¹³ copies
/// are few of a circle and too many of a spline of 1,000 points. A set of
/// no curves is placed as any other, and is no way round the bound.
#[test]
fn a_wireframes_copies_are_bounded_by_its_curves_size() {
    let emptied = swap(WIRE, "('', (#8))", "('', ())");
    assert_eq!(wires(&wire_doubled(WIRE, 5)).len(), 32);
    assert_eq!(wires(&wire_doubled(&emptied, 5)).len(), 0);
    let points = 1_000;
    let mut long = String::new();
    for k in 0..points {
        let (id, x) = (10 * k + 1_000_000, 1e-3 * f64::from(k));
        writeln!(long, "#{id} = CARTESIAN_POINT('',({x:?},{:?},0.));", x * x).unwrap();
    }
    let refs: Vec<_> = (0..points)
        .map(|k| format!("#{}", 10 * k + 1_000_000))
        .collect();
    let inner = points - 4;
    let runs = format!("4{},4", ",1".repeat(usize::try_from(inner).unwrap()));
    let knots: Vec<_> = (0..inner + 2).map(|k| format!("{k}.")).collect();
    writeln!(
        long,
        "#9100 = B_SPLINE_CURVE_WITH_KNOTS('',3,({}),.UNSPECIFIED.,.F.,.U.,({runs}),({}),\
         .UNSPECIFIED.);",
        refs.join(","),
        knots.join(",")
    )
    .unwrap();
    let long = wire_of(&long);
    assert_eq!(wires(&wire_doubled(&long, 1)).len(), 2);
    for (base, levels, cap) in [
        (long.as_str(), 13, "wireframe_copies"),
        (WIRE, 30, "wireframe_copies"),
        (&emptied, 30, "assembly_steps"),
    ] {
        match refusal(&wire_doubled(base, levels)) {
            StepImportError::AssemblySpent { id: WIRE_REP, out } => {
                assert_eq!(out.cap().name(), cap);
            }
            other => panic!("2^{levels} copies refuse, got {}", other.render()),
        }
    }
}
