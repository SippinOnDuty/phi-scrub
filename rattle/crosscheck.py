"""Write the random file used to compare the Rust crate with the proven Rattle program.

    python3 crosscheck.py > rand2m.txt
    phi-scrub --core < rand2m.txt | sha256sum                                  # the Rust crate
    bazel-bin/tests/programs/phi_scrub/phi_scrub < rand2m.txt | sha256sum      # the proven program

The two sums must be equal.
"""
import random
import sys

random.seed(20261219)
ALPHABET = "0123456789" * 4 + " -./()" * 3 + " ,_:x#ab\t"
out = sys.stdout.buffer
for _ in range(2_000_000):
    out.write(("".join(random.choice(ALPHABET) for _ in range(random.randint(0, 40))) + "\n").encode("ascii"))
