import sys
name=sys.argv[1]
I='crates/topo/src/injective.rs'
M={
 'no_line_arm':[(I,"""            | (Surface::Cone { .. }, Some(c @ ChartCurve::Focal(_))) => Some(Reading::Line(c)),""",""" => Some(Reading::Line(c)),""")],
 'side_flip_line':[(I,"""    let sigma = face_side(ue, iso, b.orientation()).ok_or(Unpresented::Local)?;""","""    let sigma = face_side(ue, iso, b.orientation()).ok_or(Unpresented::Local)?;
    let sigma = if let Surface::Cone { .. } = surface { -sigma } else { sigma };""")],
 'leaves_any':[(I,"""    let lever = speed[held.index()];
    let away = if from_start { 1.0 } else { -1.0 };""","""    if matches!(h, ChartCurve::Focal(_)) { return Ok(()); }
    let lever = speed[held.index()];
    let away = if from_start { 1.0 } else { -1.0 };""")],
 'conic_admit_all':[(I,"""        (Curve3::Ellipse(a), Curve3::Ellipse(b)) => {
            // The stored `v`""","""        (Curve3::Ellipse(_), Curve3::Ellipse(_)) if true => true,
        (Curve3::Ellipse(a), Curve3::Ellipse(b)) => {
            // The stored `v`""")],
}
for f,a,b in M[name]:
    s=open(f).read(); assert s.count(a)==1,(name,f,s.count(a)); s=s.replace(a,b); open(f,'w').write(s)
print('applied',name)
