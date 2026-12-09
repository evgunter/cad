import re, sys
# Keep the test step's lines, strip the job/step/timestamp prefix and ANSI codes.
for line in open(sys.argv[1], errors="replace"):
    parts = line.rstrip("\n").split("\t", 2)
    if len(parts) < 3 or parts[1] != "test":
        continue
    s = re.sub(r"^\S+Z ", "", parts[2])
    s = re.sub(r"(\x1b|\^\[)\[[0-9;]*m", "", s)
    print(s)
