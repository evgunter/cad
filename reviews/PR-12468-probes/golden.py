"""The golden's moved coordinate: 2 sin 0.6 against each value."""
from drive import *
p='S 0 0 W 1 0 RL 2 0.6'; t=exact(p)
for q in ('base','rev'):
    o=probe(q,['q|'+p])[0]; print(q,[ (d(h).hex(), float((mpf(d(h))-e)/mpf(2)**-52)) for h,e in zip(o,t)], 'units 2^-52')
