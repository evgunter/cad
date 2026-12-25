//! Review probes: a torus face's sense, or its bounds' orientation, turned in a STEP file.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code)]
#[path = "../../sweep/tests/zz_probe.rs"]
mod zz_probe;
#[path = "zz_readers.rs"]
mod zz_readers;
use geom_core::Tol;
use step_import::{ImportOptions, StepImport, import_step};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use zz_probe::{less, profiles, torus_faces, verdict, wedge};

fn flip(s: &str) -> String {
    let i = s.rfind(".T.").max(s.rfind(".F.")).unwrap();
    let to = if &s[i..i + 3] == ".T." { ".F." } else { ".T." };
    format!("{}{to}{}", &s[..i], &s[i + 3..])
}
fn read(text: &str, tol: Tol) -> String {
    match import_step(text, &ImportOptions::default(), tol) {
        Ok(StepImport::Solid { body, .. }) => {
            let b = body.clone().into_body();
            format!("IMPORTED {} torus faces: {}", torus_faces(&b).len(), verdict(&b, tol))
        }
        Ok(_) => "no solid".into(),
        Err(e) => format!("refused: {}", e.render().replace('\n', " ").chars().take(420).collect::<String>()),
    }
}
#[test]
fn turned_in_the_file() {
    let tol = Tol::witness();
    let mut bodies = vec![];
    for (what, prof) in profiles() {
        for (t, turn) in [("1.5", Revolution::Partial(1.5)), ("full", Revolution::Full)] {
            bodies.push((format!("{what} {t}"), revolved_about_y(prof.clone(), turn, tol)));
        }
    }
    let ring = revolved_about_y(profiles().into_iter().find(|p| p.0 == "o-ring").unwrap().1, Revolution::Full, tol);
    if let Ok(b) = less(&ring, &wedge((1.2, 1.8), (0.3, 0.9), 0.7, 0.9, tol), tol) { bodies.push(("notched ring".into(), b)); }
    if let Ok(b) = less(&ring, &wedge((0.05, 3.5), (-1.0, 3.0), 0.7, 0.9, tol), tol) { bodies.push(("elbow".into(), b)); }
    for (what, body) in bodies {
        let body = finished(&what, body, tol);
        let text = match step_export::step_string(&body, &step_export::StepOptions::default(), tol) {
            Ok(t) => t,
            Err(e) => { println!("## {what}: export {e:?}"); continue; }
        };
        println!("## {what}: {}", read(&text, tol));
        let tori: Vec<String> = text.lines().filter(|l| l.contains("TOROIDAL_SURFACE")).map(|l| l.split(['=', ' ']).next().unwrap().to_owned()).collect();
        let is = |l: &str| l.contains("ADVANCED_FACE") && tori.iter().any(|t| l.contains(&format!("{t},")));
        if !text.lines().any(is) { println!("   no torus face line: {tori:?}"); println!("{}", text.lines().filter(|l| l.contains("FACE")).take(3).collect::<Vec<_>>().join("\n")); }
        let n = text.lines().filter(|l| is(l)).count();
        let turn = |which: Option<usize>| {
            let mut k = 0;
            text.lines().map(|l| if is(l) { k += 1; if which.is_none_or(|w| w + 1 == k) { flip(l) } else { l.to_owned() } } else { l.to_owned() }).collect::<Vec<_>>().join("\n")
        };
        println!("   all {n} senses turned: {}", read(&turn(None), tol));
        if n > 1 { println!("   one sense turned: {}", read(&turn(Some(0)), tol)); }
        // The bounds of the torus faces turned, the senses left.
        let bounds: Vec<String> = text.lines().filter(|l| is(l)).flat_map(|l| l.split('(').nth(2).unwrap_or("").split(')').next().unwrap().split(',').map(|s| s.trim().to_owned()).collect::<Vec<_>>()).filter(|s| s.starts_with('#')).collect();
        let t = text.lines().map(|l| if bounds.iter().any(|b| l.split(['=', ' ']).next() == Some(b.as_str())) && l.contains("BOUND") { flip(l) } else { l.to_owned() }).collect::<Vec<_>>().join("\n");
        println!("   {} bounds turned: {}", bounds.len(), read(&t, tol));
    }
}

/// Each torus band written as other writers do, two rims and no seam: read,
/// and read with its sense turned.
#[test]
fn seamless_bands() {
    let tol = Tol::witness();
    for (what, prof) in profiles() {
        if what.contains("o-ring") || what == "ogee" { continue; }
        let body = finished(what, revolved_about_y(prof, Revolution::Full, tol), tol);
        let text = step_export::step_string(&body, &step_export::StepOptions::default(), tol).unwrap();
        let line = |id: &str| text.lines().find(|l| l.split(['=', ' ']).next() == Some(id)).unwrap().to_owned();
        let refs = |l: &str| -> Vec<String> { let l = &l[l.find('(').unwrap()..]; l.split(|c: char| !(c == '#' || c.is_ascii_digit())).filter(|s| s.starts_with('#')).map(str::to_owned).collect() };
        let torus = text.lines().find(|l| l.contains("TOROIDAL_SURFACE")).unwrap().split(['=', ' ']).next().unwrap().to_owned();
        let face = text.lines().find(|l| l.contains("ADVANCED_FACE") && refs(l).last() == Some(&torus)).unwrap().to_owned();
        let bound = refs(&face)[0].clone();
        let lp = refs(&line(&bound))[0].clone();
        let oriented = refs(&line(&lp));
        let curve = |o: &String| refs(&line(o))[0].clone();
        let rims: Vec<String> = oriented.iter().filter(|o| oriented.iter().filter(|p| curve(p) == curve(o)).count() == 1).cloned().collect();
        assert_eq!((oriented.len(), rims.len()), (4, 2), "{what}: {face} {}", line(&lp));
        let new = format!("{}\n#900001=EDGE_LOOP('',({}));\n#900002=EDGE_LOOP('',({}));\n#900003=FACE_BOUND('',#900001,.T.);\n#900004=FACE_BOUND('',#900002,.T.);",
            face.replacen(&format!("({bound})"), "(#900003,#900004)", 1), rims[0], rims[1]);
        assert!(new.contains("#900003,#900004"), "{face}");
        for turned in [false, true] {
            let new = if turned { let (a, b) = new.split_once('\n').unwrap(); format!("{}\n{b}", flip(a)) } else { new.clone() };
            println!("## seamless {what}, turned {turned}: {}", read(&text.replacen(&face, &new, 1), tol));
        }
    }
}
