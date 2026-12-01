# MA (the author's claim): the split mint levered at the corner: both reaches the
# shortest boundary edge's
from lib import *
sub(CV, "    reaches.try_fold(first, |far, reach| Ok(far.max(reach?)))", "    reaches.try_fold(first, |far, reach| Ok(far.min(reach?)))")
sub(PF, "        Ok(Self { below, above })", "        Ok(Self { below, above: below })")
