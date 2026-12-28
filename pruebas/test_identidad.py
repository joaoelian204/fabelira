"""Que una voz se reconozca y no se confunda con otra."""

import sys
import unittest
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent.parent / "motor/colab"))
from identidad import COMUN, SUYA, propia


class Identidad(unittest.TestCase):
    def test_quita_lo_que_tienen_en_comun(self):
        azar = np.random.default_rng(3)
        una, otra = (COMUN + azar.normal(0, 0.1, COMUN.size) for _ in range(2))
        # tal cual se parecen casi del todo: por eso antes no se distinguian
        self.assertGreater(una @ otra / np.linalg.norm(una) / np.linalg.norm(otra), 0.9)
        self.assertLess(propia(una) @ propia(otra), 0.2)
        otra_vez = una + azar.normal(0, 0.05, COMUN.size)
        self.assertGreater(propia(una) @ propia(otra_vez), SUYA)
        self.assertAlmostEqual(float(propia(una) @ propia(una)), 1, places=4)


if __name__ == "__main__":
    unittest.main()
