//! **The loft tool while one of its sections is worked out**: the match
//! that was found stands, and what cannot be drawn or picked yet is waited
//! for and no failure.
//!
//! Module kind: **driver** — tests of the app driver.

use pncad::document::PointArg;

use super::*;
use crate::loftmatch::MatchChoice;
use crate::tools::ToolKind;

/// The bench with a 40 mm and a 20 mm square drawn beside it, and the loft
/// tool open on the two.
fn lofting() -> (Bench, [RecipeNodeId; 2]) {
    let mut bench = Bench::at_rest();
    let had = bench.driver.session().doc().ids();
    for side in [0.04, 0.02] {
        let square = crate::test_support::rectangle_loop([0.0, 0.1], side, side);
        let loops = vec![square.into()];
        bench.ops(vec![SessionOp::AddProfile { loops }]);
    }
    bench.driver.settle().expect("settles");
    bench.driver.click("Zoom to fit", 0).expect("framed");
    bench.driver.settle().expect("settles");
    let doc = bench.driver.session().doc().clone();
    let mut made = doc.ids().into_iter().filter(|id| !had.contains(id));
    let sections = [(); 2].map(|()| made.next().expect("two profiles"));
    bench.driver.app.tools.open(ToolKind::Loft);
    let tool = bench.driver.app.tools.loft_mut().expect("open");
    sections.iter().for_each(|&node| tool.pick(&doc, node));
    (bench, sections)
}

/// One corner of the larger section goes in to `mm`, which leaves its
/// extent as it is, and the run stands where that section is worked out.
fn corner(bench: &mut Bench, section: RecipeNodeId, mm: f64) {
    bench.paced.hold(Some(section));
    bench.ops(vec![SessionOp::SetSlot {
        node: section,
        slot: SlotId::Profile {
            loop_: 0,
            step: 1,
            arg: PointArg::Target.x(),
        },
        value: crate::props::SlotValue::Continuous(mm * 1e-3),
    }]);
    bench.until_held();
    let owed = bench.driver.session().waits_for(section);
    assert!(owed.is_some(), "the premise: it is owed");
}

fn chosen(bench: &mut Bench) -> Vec<String> {
    let controls = bench.driver.controls();
    let labels = MatchChoice::ALL.map(|(_, label)| label);
    (controls.into_iter())
        .filter(|control| control.chosen == Some(true) && labels.contains(&&*control.name))
        .map(|control| control.name)
        .collect()
}

/// **The match filled in stands while a section is worked out again.**
///
/// *Red if* the loft tried is stepped by the sections that have a value
/// already: it is another loft then, of which nothing is known.
#[test]
fn the_match_filled_in_stands_while_a_section_is_owed() {
    let (mut bench, [large, _]) = lofting();
    bench.driver.settle().expect("settles");
    let in_order = [MatchChoice::ALL[0].1.to_owned()];
    assert_eq!(chosen(&mut bench), in_order, "the premise");
    corner(&mut bench, large, 35.0);
    assert_eq!(chosen(&mut bench), in_order, "while it is owed");
    bench.paced.hold(None);
    bench.driver.settle().expect("settles");
    assert_eq!(chosen(&mut bench), in_order, "with its result");
}

/// **While a section is worked out no point is picked on it**: the panel
/// names what it waits for, and a click in the picture takes nothing.
///
/// *Red if* the section is said to be one that cannot be drawn, or a click
/// goes past the tool and picks something else.
#[test]
fn a_section_that_is_owed_is_waited_for_and_takes_no_click() {
    let (mut bench, [large, small]) = lofting();
    bench.driver.settle().expect("settles");
    let tool = bench.driver.app.tools.loft_mut().expect("open");
    tool.matching_mut().choose(MatchChoice::Points);
    bench.driver.settle().expect("settles");
    assert!(bench.says("click a point on each section"), "the premise");

    corner(&mut bench, large, 35.0);
    let waits = bench.driver.session().waits_for(large).expect("owed");
    let waits = waits.said(bench.driver.session().committed_doc());
    assert!(bench.says(&format!("no point to click yet: {waits}")));
    assert!(!bench.says("cannot be drawn"));
    assert!(!bench.says("click a point on each section"));
    bench
        .driver
        .app
        .perform_batch(vec![SessionOp::Select(Selection::None)]);
    // On the outline of the other section, which would be one more of it.
    bench.click_at([0.01, 0.1, 0.0]);
    bench.frames(2);
    assert_eq!(bench.driver.session().selection(), &Selection::None);
    let tool = bench.driver.app.tools.loft().expect("open");
    assert_eq!(tool.picks(), [large, small]);
    assert!(tool.matching().struts().is_empty());

    bench.paced.hold(None);
    bench.driver.settle().expect("settles");
    assert!(bench.says("click a point on each section"), "to be picked");
}

/// **Where no trial of the loft has answered yet, no point is asked for.**
///
/// *Red if* the panel asks for a click where nothing of the loft is drawn.
#[test]
fn no_point_is_asked_for_before_the_sections_are_stood() {
    let (mut bench, _) = lofting();
    bench.paced.hold(Some(bench.cut));
    bench.heights(15.0);
    bench.until_held();
    let tool = bench.driver.app.tools.loft_mut().expect("open");
    tool.matching_mut().choose(MatchChoice::Points);
    bench.frames(2);
    assert!(bench.says("no point to click yet: "));
    assert!(!bench.says("click a point on each section"));
    bench.paced.hold(None);
    bench.driver.settle().expect("settles");
    assert!(bench.says("click a point on each section"));
}
