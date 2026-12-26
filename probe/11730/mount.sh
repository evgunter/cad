set -e
for t in head main; do cp /home/user/r11730-probe/r11730_probe.rs /home/user/r11730-$t/crates/geom-brep/src/contact/r11730_probe.rs
 grep -q r11730_probe /home/user/r11730-$t/crates/geom-brep/src/contact.rs || sed -i 's/^mod two_walls_rows;/mod two_walls_rows;\n#[cfg(test)]\nmod r11730_probe;/' /home/user/r11730-$t/crates/geom-brep/src/contact.rs; done
for t in head main; do cp /home/user/r11730-probe/r11730_docs.rs /home/user/r11730-$t/crates/editor-core/tests/r11730_docs.rs
 grep -q r11730_docs /home/user/r11730-$t/crates/editor-core/Cargo.toml || sed -i '0,/^\[\[test\]\]/s//[[test]]\nname = "r11730_docs"\npath = "tests\/r11730_docs.rs"\n\n[[test]]/' /home/user/r11730-$t/crates/editor-core/Cargo.toml; done
