# MB: the boolean pair's ball shrunk to one face (the second's)
from lib import *
sub(VD, "        Over::Pair => seated_extent((a, fa), (b, fb), band),", "        Over::Pair => seated_extent((b, fb), (b, fb), band),")
