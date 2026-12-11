from itertools import product
import unittest

from examples.factorial import fit


class FactorialTests(unittest.TestCase):
    def test_all_ternary_cell_means_and_replicate_counts(self):
        for y in product(range(-1, 2), repeat=8):
            for r in (1, 2, 3):
                cells = [[a + 2*j for j in range(r)] for a in y]
                f = fit(cells)
                for mask in range(8):
                    plus, minus = [], []
                    for i, xs in enumerate(cells):
                        (plus if (i & mask).bit_count() % 2 == 0 else minus).extend(xs)
                    self.assertEqual(f.contrast_sums[mask], sum(plus)-sum(minus))
                # Independent within-cell pair metric: sum_{i<j}(xi-xj)^2.
                expected = sum((x-y)**2 for xs in cells for i,x in enumerate(xs) for y in xs[:i])
                self.assertEqual(f.sse_numerator, expected)
                self.assertEqual(f.residual_df, 8*(r-1))

    def test_fixture_and_validation(self):
        f = fit([[92,94], [108,110], [98,100], [102,104]])
        self.assertEqual(tuple(f.coefficient(i) for i in range(4)), (101,-5,0,-3))
        self.assertEqual((f.sse,f.residual_df), (8,4))
        for bad in [[],[[] ,[]],[[1],[2,3]],[[1],[2],[3]],[[True],[0]],[[10**9+1],[0]]]:
            with self.assertRaises(ValueError):
                fit(bad)
