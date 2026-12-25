import re,sys
def sub(p,a,b,n=1):
    s=open(p).read(); assert s.count(a)>=1,(p,a); assert s.count(a)==n or n==0,(p,a,s.count(a)); open(p,'w').write(s.replace(a,b))
K='crates/geom-core/src/k_stats.rs'
F='geom_core::k_stats::fault'
sub(K,"/// An index as a mark holds it.\nfn place(","""/// Reviewer's fault switch.
pub fn fault(n: u32) -> bool {
    static F: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *F.get_or_init(|| std::env::var("FAULT").ok().and_then(|v| v.parse().ok()).unwrap_or(0)) == n
}

/// An index as a mark holds it.
fn place(""")
sub(K,"                    top.left.retain(|_, left| left.marks <= marks);","                    if !fault(1) {\n                        top.left.retain(|_, left| left.marks <= marks);\n                    }")
sub(K,"        let Some(Left { rests, .. }) = top.left.get(&reading) else {","        let Some(Left { rests, .. }) = top.left.get(&reading).filter(|_| !fault(2)) else {")
sub(K,"        top.again.escalated += usize::from(rests.escalated);\n        top.again.unread += usize::from(rests.unread);","        if !fault(3) {\n            top.again.escalated += usize::from(rests.escalated);\n            top.again.unread += usize::from(rests.unread);\n        }")
sub(K,"CandidateRead::Clear if !escalated && !unread => {","CandidateRead::Clear if !escalated && (!unread || fault(14)) => {")
O='crates/topo/src/boolean/ops.rs'
sub(O,"                    Ok(Err(_)) | Err(_) => CandidateRead::Unread,\n                };\n                (read, verdict.map(Some))",f"                    Ok(Err(_)) | Err(_) if {F}(4) => CandidateRead::Clear,\n                    Ok(Err(_)) | Err(_) => CandidateRead::Unread,\n                }};\n                (read, verdict.map(Some))")
sub(O,"(!meets, meets)",f"(!meets || {F}(10), meets)")
sub(O,"(!reached, reached)",f"(!reached || {F}(11), reached)")
G='crates/topo/src/boolean/glue.rs'
sub(G,"            if matches!(section, Some(Err(_))) {\n                return (CandidateRead::Unread, ());",f"            if matches!(section, Some(Err(_))) {{\n                if {F}(5) {{\n                    return (CandidateRead::Clear, ());\n                }}\n                return (CandidateRead::Unread, ());")
sub(G,"                            Stand::Meet => CandidateRead::Stands,",f"                            Stand::Meet => CandidateRead::Stands,\n                            _ if {F}(6) => CandidateRead::Clear,")
sub(G,"                    tangent(CandidateRead::Unread)",f"                    tangent(if {F}(20) {{ CandidateRead::Clear }} else {{ CandidateRead::Unread }})")
sub(G,"        Err(TangencyFailure::Unsupported) => Ok((CandidateRead::Unread, None)),",f"        Err(TangencyFailure::Unsupported) if {F}(7) => Ok((CandidateRead::Clear, None)),\n        Err(TangencyFailure::Unsupported) => Ok((CandidateRead::Unread, None)),")
sub(G,"        Ok(glue) => Ok((CandidateRead::Stands, Some(glue))),",f"        Ok(glue) if {F}(19) => Ok((CandidateRead::Clear, Some(glue))),\n        Ok(glue) => Ok((CandidateRead::Stands, Some(glue))),")
sub(G,"                Ok(Err(_)) | Err(PairUnread::Extent(_)) => Ok(CandidateRead::Unread),",f"                Ok(Err(_)) | Err(PairUnread::Extent(_)) if {F}(21) => Ok(CandidateRead::Clear),\n                Ok(Err(_)) | Err(PairUnread::Extent(_)) => Ok(CandidateRead::Unread),")
V='crates/topo/src/boolean/vtxfac.rs'
sub(V,"                    Some(Ok(_)) => CandidateRead::Stands,\n                    Some(Err(_)) => CandidateRead::Unread,",f"                    Some(Ok(_)) if {F}(8) => CandidateRead::Clear,\n                    Some(Err(_)) if {F}(22) => CandidateRead::Clear,\n                    Some(Ok(_)) => CandidateRead::Stands,\n                    Some(Err(_)) => CandidateRead::Unread,")
sub('crates/topo/src/boolean/face_reading.rs',"        (matches!(clear, Ok(true)), clear)",f"        (matches!(clear, Ok(true)) || {F}(9), clear)")
R='crates/topo/src/boolean/reduce.rs'
sub(R,"(!may_meet, may_meet)",f"(!may_meet || {F}(12), may_meet)")
sub(R,"            Self::Deferred => CandidateRead::Unread,",f"            Self::Deferred if {F}(18) => CandidateRead::Clear,\n            Self::Deferred => CandidateRead::Unread,")
sub(R,"    const fn read(&self) -> CandidateRead {","    fn read(&self) -> CandidateRead {")
sub('crates/topo/src/stands.rs',"                Ok(Witness::Blocked(_) | Witness::InBand(_)) | Err(_) => CandidateRead::Unread,",f"                Ok(Witness::Blocked(_) | Witness::InBand(_)) | Err(_) if {F}(15) => {{\n                    CandidateRead::Clear\n                }}\n                Ok(Witness::Blocked(_) | Witness::InBand(_)) | Err(_) => CandidateRead::Unread,")
sub('crates/topo/src/boolean/node.rs',"                Some(Err(_)) => return Ok(CandidateRead::Unread),",f"                Some(Err(_)) if {F}(16) => return Ok(CandidateRead::Clear),\n                Some(Err(_)) => return Ok(CandidateRead::Unread),")
sub('crates/topo/src/boolean/point_touch.rs',"        let read = if asked.recorded().escalations.is_empty() {",f"        let read = if asked.recorded().escalations.is_empty() || {F}(17) {{")
B='crates/sweep/src/blend/reach.rs'
s=open(B).read(); a="                Ok(CandidateRead::Stands)\n            };\n            try_candidate(STRIP_BANDS"; assert s.count(a)==1
open(B,'w').write(s.replace(a,f"                Ok(if {F}(13) {{ CandidateRead::Clear }} else {{ CandidateRead::Stands }})\n            }};\n            try_candidate(STRIP_BANDS"))
