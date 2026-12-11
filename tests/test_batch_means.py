from itertools import combinations, product
import unittest

from examples.batch_means import summarize


def pairwise_se_squared(values):
    n = len(values)
    return sum((x - y) ** 2 for x, y in combinations(values, 2)) / (n*n*(n-1))


class BatchMeansTests(unittest.TestCase):
    def test_hand_fixture(self):
        s = summarize([1., 1., 3., 3.], 2)
        self.assertEqual(s.mean, 2)
        self.assertEqual(s.batch_count, 2)
        self.assertAlmostEqual(s.iid_se**2, 1/3)
        self.assertAlmostEqual(s.batch_se**2, 1)

    def test_independent_pairwise_reference(self):
        for values in product([-1., 0., 1.], repeat=6):
            for batch in [1, 2, 3]:
                s = summarize(values, batch)
                batch_means = [sum(values[i+j]/batch for j in range(batch))
                               for i in range(0, len(values), batch)]
                self.assertAlmostEqual(s.iid_se**2, pairwise_se_squared(values))
                self.assertAlmostEqual(s.batch_se**2, pairwise_se_squared(batch_means))
                self.assertAlmostEqual(s.mean, sum(batch_means)/len(batch_means))

    def test_invalid_inputs(self):
        for batch in [0, 3, 4]:
            with self.assertRaises(ValueError):
                summarize([1., 1., 3., 3.], batch)
        for observations in [[float("nan"), 0.], [1.7e308, -1.7e308]]:
            with self.assertRaises(ValueError):
                summarize(observations, 1)
