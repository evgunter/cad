```rust

/// **Two arcs that sweep one wall are one cylinder only where their radii
/// are one** (`side_cylinders_cosurface`). A pin's wall is two tangent
/// quarter arcs, of radii `a` and `other`; at equal values the extrude
/// builds one cylinder, on the first arc's carrier. A pad of radius `a`
/// stands against the second quarter alone. With both arcs reading `a`
/// nothing is found; with the second reading `b` the wall is left, and at
/// `b = 0.49` the pad comes off the pin.
#[test]
fn a_wall_swept_by_two_arcs_is_one_cylinder_only_where_their_radii_are_one() {
    use crate::corpus::{PlacePart, Recorder, placed_in};
    use editor_core::{Coord, Dimension, DocEdit, FreeVar, Operand, TargetAxis, VarDecl, VarName};
    let scene = |other: &'static str, value: f64| {
        let mut r = Recorder::new();
        for (name, v) in [("a", 0.5), ("b", value)] {
            r.push(DocEdit::DeclareVar {
                name: VarName::from_static(name),
                def: VarDecl::Free(FreeVar::continuous(Dimension::Length, v)),
            });
        }
        let var = |n| Formula::named(VarName::from_static(n), Dimension::Length);
        let zero = || Formula::zero(Dimension::Length);
        let turn = |n| Formula::turn_over(n).unwrap();
        let arc = |r, n| {
            ProgramStep::ArcTo(ProgramArcData::Sweep {
                r,
                side: profile::ArcSide::Left,
                angle: turn(n),
            })
        };
        let to = |p| ProgramStep::LineTo(ProgramTarget::Point(len2(p)));
        let mut swept = |mut steps: Vec<_>, h| {
            steps.push(ProgramStep::LineTo(ProgramTarget::Start));
            let p = r.insert(Node::Profile(ProfileProgram {
                loops: vec![LoopProgram::Chain(steps)],
                ids: vec![],
                on: None,
            }));
            r.insert(Node::Extrude {
                profile: p.into(),
                distance: len(h),
            })
        };
        let pin = swept(
            vec![
                ProgramStep::At([var("a"), zero()]),
                ProgramStep::Angle(turn(4)),
                arc(var("a"), 4),
                ProgramStep::Tangent,
                arc(var(other), 4),
                to([0.0, -0.2]),
            ],
            2.0,
        );
        let pad = swept(
            vec![
                ProgramStep::At([zero(), var("a")]),
                ProgramStep::Angle(turn(2)),
                arc(var("a"), 8),
                to([-1.5, 1.5]),
                to([0.0, 1.5]),
            ],
            1.0,
        );
        let axes = [TargetAxis::X, TargetAxis::Y, TargetAxis::Z];
        let up = editor_core::Placed {
            mates: vec![],
            values: (axes.iter())
                .zip([zero(), zero(), len(0.5)])
                .map(|(&a, by)| (Coord::slide(a), by))
                .chain(axes.map(|a| (Coord::Spin(Some(a)), Formula::zero(Dimension::Angle))))
                .collect(),
        };
        let pin = Operand::output(pin, 0);
        let pad = placed_in(&mut r, &pin, Operand::output(pad, 0), up);
        let union = r.insert(Node::Union {
            members: editor_core::Bodies::spelled(vec![
                editor_core::BodyRead::plain(pin),
                pad.into(),
            ]),
        });
        r.place_part(union);
        let ev = run(&r.doc);
        let solids = crate::corpus::body_of(&ev, union).solids().count();
        (unproven(&r.doc, &ev).len(), solids)
    };
    assert_eq!(scene("b", 0.49).1, 2, "moved, the pad comes off the pin");
    assert_eq!(scene("a", 0.5), (0, 1), "one radius, at every value");
    let (found, solids) = scene("b", 0.5);
    assert_eq!(solids, 1);
    assert!(found > 0, "the wall rests on a == b, and nothing says so");
}
```
