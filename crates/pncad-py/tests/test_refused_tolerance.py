"""The environment's tolerance, refused.

ε and K are the process's and are read once, so each row runs in a child
process whose environment holds the value.
"""

import json
import os
import subprocess
import sys
import unittest

# Asks one door for a decision, under a refused value and then with the
# variable gone, and prints what came of each.
_ASK = """
import json, os
from pncad import PncadError, ToleranceError, circle, m

def ask():
    circle((0.0 * m, 0.0 * m), 1.0 * m)

try:
    ask()
    said = {"ran": True}
except ToleranceError as e:
    said = {
        "variant": e.variant,
        "variable": e.variable,
        "raw": e.raw,
        "text": str(e),
        "caught_as_pncad": isinstance(e, PncadError),
    }
    del os.environ[e.variable]
    ask()
    said["ran_after"] = True
print(json.dumps(said))
"""


def _said(**variables: str) -> dict:
    env = {
        k: v
        for k, v in os.environ.items()
        if k not in ("CAD_TOLERANCE_EPS", "CAD_AMBIGUITY_K")
    }
    child = subprocess.run(
        [sys.executable, "-c", _ASK],
        capture_output=True,
        text=True,
        timeout=60,
        check=False,
        env={**env, **variables},
    )
    if child.returncode != 0:
        raise AssertionError(child.stderr[-3000:])
    return json.loads(child.stdout)


class TestARefusedTolerance(unittest.TestCase):
    def test_a_refused_value_raises_and_commits_nothing(self):
        """Each refused value raises `ToleranceError` with its variable
        and text, and a corrected environment is read by the next call."""
        rows = (
            ("CAD_TOLERANCE_EPS", "bogus", "unparsable"),
            ("CAD_TOLERANCE_EPS", "-1e-9", "invalid"),
            ("CAD_TOLERANCE_EPS", "1e-15", "below_floor"),
            ("CAD_AMBIGUITY_K", "2", "invalid"),
        )
        for variable, raw, variant in rows:
            with self.subTest(variable=variable, raw=raw):
                said = _said(**{variable: raw})
                self.assertEqual(said["variant"], variant)
                self.assertEqual(said["variable"], variable)
                self.assertEqual(said["raw"], raw)
                self.assertIn(variable, said["text"])
                self.assertTrue(said["caught_as_pncad"])
                self.assertTrue(said["ran_after"])

    def test_the_eps_is_asked_at_the_environments_k(self):
        """An ε that the default K admits is refused at a K whose least ε
        is larger, and the text says which K."""
        said = _said(CAD_TOLERANCE_EPS="1e-11", CAD_AMBIGUITY_K="2.001")
        self.assertEqual(said["variant"], "below_floor")
        self.assertEqual(said["variable"], "CAD_TOLERANCE_EPS")
        self.assertIn("K = 2.001", said["text"])
        self.assertTrue(said["ran_after"])

    def test_an_unset_variable_runs(self):
        self.assertEqual(_said(), {"ran": True})


if __name__ == "__main__":
    unittest.main()
