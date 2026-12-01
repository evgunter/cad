# MM: a lone-vertex loop is passed over, not refused
from lib import *
sub(CV, "        BoundaryMember::Isolated { .. } => Some(Err(BoundaryReachUnread::LoneVertex)),", "        BoundaryMember::Isolated { .. } => None,")
