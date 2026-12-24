# The price harness — never merged

Times one `drive()` over one box, in an ordinary build. The price of
deleting the box run's at-rest exception was taken with it on 2026-12-24
(`work/boxfinish/a-gathers-second-pass-asks-every-placement-of-the-first-again.md`).

    ./build.sh <checkout> <target dir> ./bin-main     # once for each tree, one at a time
    ./time.sh 7 main=./bin-main del=./bin-del > rows.txt
    python3 tab.py rows.txt main del
    ./profile.sh ./bin-del 'pin_in_bore#v37' 50 pin.txt && python3 prof.py pin.txt

- **`docs/`** holds the five corpus documents as main `c0e1fe19f0` saves
  them, each with one free variable boxed at ε/16. A tree that changes the
  format needs them saved again.
- **It is no test**, since editor-core's dev-dependencies turn on
  `read-pins-testing`, which derives each held value again to check it.
  `build.sh` refuses a build with a test feature on.
- **A build** took up to 16 minutes here, and each binary is about 1 GB.
- Keep the machine idle while timing, and read a row only if it says
  `c1 r0 s0`; `tab.py` prints a NOTE for any other.
