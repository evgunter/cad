//! Runs on main's build and on the PR's.
use super::*;
use pncad::document as d;
#[test]
fn rv_reads() {
    let Ok(dir) = std::env::var("RV_IN") else { return };
    let dir = std::path::Path::new(&dir);
    for n in ["plain", "text", "font"] {
        let t = std::fs::read_to_string(dir.join(n)).unwrap();
        println!("{n}: {:?}", d::load(&t, Tol::witness()).map(|x| d::save(&x, Tol::witness()).unwrap() == t).map_err(|e| e.to_string()));
    }
    let ws = pncad::workspace::Workspace::open(dir.join("s"));
    println!("store opens {:?}", ws.as_ref().map(|w| w.documents().len()));
    let ws = ws.unwrap();
    for f in std::fs::read_dir(dir.join("s/.pncad-store/ids")).unwrap() {
        let f = f.unwrap(); let id = d::DocumentId::parse_hex(f.file_name().to_str().unwrap()).unwrap();
        for p in std::fs::read_dir(f.path()).unwrap() {
            let pin = d::ContentPin::parse_hex(p.unwrap().file_name().to_str().unwrap()).unwrap();
            println!("{id} {pin}: {:?}", ws.resolve(&d::DocRef { id, pin }, Tol::witness()).map(|_| ()).map_err(|e| e.to_string()));
        }
    }
}
/// What documents without text or font spell, the same on both builds.
#[test]
fn rv_spells() {
    for (l, h) in [("a", 1.0), ("b", 2.0), ("c", 0.1)] {
        let doc = ws_part_at(l, h);
        let s = d::save(&doc, Tol::witness()).unwrap();
        println!("SPELL {l} {} {}", d::ContentPin::of_bytes(s.as_bytes()), d::content_pin(&doc, Tol::witness()).unwrap());
    }
    let (asm, _) = asm2a_assembly("rv-asm", ws_ref(&ws_part_at("a", 1.0)), 3);
    println!("SPELL asm {} {}", d::ContentPin::of_bytes(d::save(&asm, Tol::witness()).unwrap().as_bytes()), d::content_pin(&asm, Tol::witness()).unwrap());
}
