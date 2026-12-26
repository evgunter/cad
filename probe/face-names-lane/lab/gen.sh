s=/home/user/cad/crates/topo/src/boolean/parted_merge_rows.rs
python3 - "$s" <<'P'
import sys,re
s=open(sys.argv[1]).read()
s=re.sub(r"use super::overlap::RegionCell;\nuse super::\{(.*?)\};\nuse crate::AtRestBody;\nuse crate::body::Body;\nuse crate::entity::FaceKey;\nuse crate::test_support::",r"use topo::RegionCell;\nuse topo::{\1};\nuse topo::AtRestBody;\nuse topo::Body;\nuse topo::FaceKey;\nuse topo::test_support::",s,flags=re.S)
s=re.sub(r"// Gated to where.*?\];\n","",s,flags=re.S)
s=re.sub(r"\(\[`super::descent`\]\)","",s)
assert "super::" not in s and "crate::" not in s,[l for l in s.split("\n") if "super::" in l or "crate::" in l]
open("tests/rows.rs","w").write(s)
P
