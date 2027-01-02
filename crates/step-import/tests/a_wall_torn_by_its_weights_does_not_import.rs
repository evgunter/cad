//! **A STEP solid whose spline wall is torn at its seam by its weights alone
//! does not import.** The file is a sound barrel's, its rational wall one face
//! that uses its seam's edge twice, with one weight of the wall's last column
//! changed: the seam's two rows then have the same control points and are two
//! curves.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::ChartAxis;
use geom_core::Tol;
use step_import::{ImportOptions, StepImport, import_step};
use topo::test_support::{barrel, barrel_solid_one_face, finished, weighted};

/// The weight every column of the sound wall has at its middle.
const MIDDLE: f64 = 2.0;

/// The barrel's file, the middle weight of the wall's last column `w` in it.
fn file(w: f64) -> String {
    let tol = Tol::witness();
    let wall = weighted(&barrel(1.0, 0.0), |_, j| if j == 1 { MIDDLE } else { 1.0 });
    let body = barrel_solid_one_face(&wall, ChartAxis::U, false, tol).unwrap();
    let text = step_export::step_string(
        &finished("the barrel", body, tol),
        &step_export::StepOptions::default(),
        tol,
    )
    .unwrap();
    // The wall's weights are the file's one list of them with a list a column.
    let at = text
        .find("RATIONAL_B_SPLINE_SURFACE((")
        .expect("a rational wall");
    let end = at + text[at..].find("))").expect("the weights end");
    let last = at + text[at..end].rfind('(').expect("a list a column") + 1;
    let column: Vec<&str> = text[last..end].split(',').map(str::trim).collect();
    assert_eq!(
        column
            .iter()
            .map(|x| x.parse::<f64>().unwrap())
            .collect::<Vec<_>>(),
        [1.0, MIDDLE, 1.0],
        "the last column's weights"
    );
    format!(
        "{}{}, {w:?}, {}{}",
        &text[..last],
        column[0],
        column[2],
        &text[end..]
    )
}

/// *Breaks if* a net closes by its control points alone: each torn file then
/// imports as a solid.
#[test]
fn a_wall_torn_by_its_weights_does_not_import() {
    let read = |w: f64| import_step(file(w), &ImportOptions::default(), Tol::witness());
    let sound = read(MIDDLE).unwrap_or_else(|e| panic!("the sound barrel: {}", e.render()));
    assert!(matches!(sound, StepImport::Solid { .. }));
    let answers = [3.0, 1.0001].map(|factor| (factor, read(MIDDLE * factor)));
    let imported: Vec<f64> = (answers.iter())
        .filter(|(_, answer)| answer.is_ok())
        .map(|&(factor, _)| factor)
        .collect();
    assert!(
        imported.is_empty(),
        "torn by a factor {imported:?}, it imports"
    );
    for (_, answer) in answers {
        let said = answer.err().map(|e| e.render()).unwrap_or_default();
        assert!(said.contains("two sides part along its seam"), "{said}");
        assert!(said.contains("re-export the file more precisely"), "{said}");
    }
}
