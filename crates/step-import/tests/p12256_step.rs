//! Review probes of PR 12256: read back from STEP.
#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod a_grooved_block_read_back_shells;
mod common;

use geom_core::Tol;
use step_import::{StepImport, import_step};
use sweep::test_support::{corners, finished, prism};

/// A slot that leans, whose sides' frames the file states turned by `turn`
/// about their own normals. The body is the same one at every turn.
#[test]
fn table_turned_frames() {
    let tol = Tol::witness();
    for (mouth, floor) in [(1.0, 0.1), (0.5, 0.1), (3.0, 2.0)] {
        let at = |w: f64, z: f64| [(30.0 - w / 2.0, z), (30.0 + w / 2.0, z)];
        let ([l, r], [fl, fr]) = (at(mouth, 30.0), at(floor, 10.0));
        let o = [
            (0.0, 0.0),
            (60.0, 0.0),
            (60.0, 30.0),
            r,
            fr,
            fl,
            l,
            (0.0, 30.0),
        ]
        .map(|(x, z)| (x * 1e-3, z * 1e-3));
        let body = finished("bar", prism(corners(&o), 40e-3, tol), tol);
        let text =
            step_export::step_string(&body, &step_export::StepOptions::default(), tol).unwrap();
        for turn in [0.0f64, 0.3, 0.785, 1.2] {
            let turned = turn_planes(&text, turn);
            let back = match import_step(&turned, &common::own_import_options(), tol) {
                Ok(StepImport::Solid { body, .. }) => body,
                Ok(_) => {
                    println!("STEP {mouth}/{floor} turn {turn}: no solid");
                    continue;
                }
                Err(e) => {
                    println!("STEP {mouth}/{floor} turn {turn}: {}", e.render());
                    continue;
                }
            };
            for t in [3e-3, 4e-3, 4.8e-3] {
                println!(
                    "STEP {mouth}/{floor} turn {turn} wall {t}: {}",
                    match topo::shell(&back, t, tol, geom_core::WorkAllowance::ONE) {
                        Ok(_) => "shells".into(),
                        Err(e) => format!("{e}"),
                    }
                );
            }
        }
    }
}

/// `text` with each PLANE's reference direction turned about its axis.
fn turn_planes(text: &str, by: f64) -> String {
    let find = |id: &str| -> Option<(usize, usize)> {
        let k = format!("\n{id}=");
        let k2 = format!("\n{id} =");
        let i = text.find(&k).or_else(|| text.find(&k2))? + 1;
        Some((i, i + text[i..].find(';')?))
    };
    let ids = |s: &str| -> Vec<String> {
        s[s.find('=').unwrap()..]
            .split('#')
            .skip(1)
            .map(|p| {
                format!(
                    "#{}",
                    p.chars()
                        .take_while(char::is_ascii_digit)
                        .collect::<String>()
                )
            })
            .collect()
    };
    let nums = |s: &str| -> Vec<f64> {
        let a = s.rfind('(').unwrap() + 1;
        let b = s[a..].find(')').unwrap() + a;
        s[a..b]
            .split(',')
            .map(|x| x.trim().parse().unwrap())
            .collect()
    };
    let mut out = text.to_owned();
    let mut extra = 900000;
    let mut added = String::new();
    for line in text
        .lines()
        .filter(|l| l.contains("=PLANE(") || l.contains("= PLANE(") || l.contains("=PLANE "))
    {
        let place = ids(line)[0].clone();
        let (a, b) = find(&place).unwrap();
        let p = &text[a..b];
        let r = ids(p);
        let (z, x) = (find(&r[1]).unwrap(), find(&r[2]).unwrap());
        let (z, x) = (nums(&text[z.0..z.1]), nums(&text[x.0..x.1]));
        let y = [
            z[1] * x[2] - z[2] * x[1],
            z[2] * x[0] - z[0] * x[2],
            z[0] * x[1] - z[1] * x[0],
        ];
        let n: Vec<String> = (0..3)
            .map(|k| format!("{:.17E}", x[k] * by.cos() + y[k] * by.sin()))
            .collect();
        extra += 1;
        added += &format!("#{extra}=DIRECTION('',({}));\n", n.join(","));
        out = out.replacen(
            p,
            &p.replacen(&format!("{})", r[2]), &format!("#{extra})"), 1),
            1,
        );
    }
    if by == 0.0 {
        return text.to_owned();
    }
    assert!(!added.is_empty(), "no plane line: {}", &text[..3000]);
    let at = out.rfind("ENDSEC;").unwrap();
    out.insert_str(at, &added);
    out
}
