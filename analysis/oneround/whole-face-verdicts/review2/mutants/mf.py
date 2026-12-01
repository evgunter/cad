# MF: the given path's restated verdict under the opposite orientation
from lib import *
sub(BM, "            Origin::Given(GivenDecision::Rest) => Some(SameCarrier::carried(false)),\n            Origin::Given(GivenDecision::Continuation) => Some(SameCarrier::carried(true)),", "            Origin::Given(GivenDecision::Rest) => Some(SameCarrier::carried(true)),\n            Origin::Given(GivenDecision::Continuation) => Some(SameCarrier::carried(false)),")
