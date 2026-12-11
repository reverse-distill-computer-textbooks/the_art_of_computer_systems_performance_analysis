"""Compare IID and nonoverlapping batch-means standard-error estimates.

The units of series and of both estimates match. No confidence level is
promised. Use on equally spaced observations after addressing warm-up.
"""
from dataclasses import dataclass
from math import isfinite, sqrt


@dataclass(frozen=True)
class Summary:
    mean: float
    iid_se: float
    batch_se: float
    batch_count: int


def _mean(values):
    return sum(values) / len(values)


def _se(values):
    n = len(values)
    center = _mean(values)
    return sqrt(sum((x - center) * (x - center) for x in values) / (n * (n - 1)))


def summarize(series, batch):
    """Compare estimates using all points; require at least two equal batches."""
    n = len(series)
    if type(batch) is not int or batch < 1 or n // batch < 2 or n % batch:
        raise ValueError("batch must divide the sample and leave at least two groups")
    if not all(isfinite(x) for x in series):
        raise ValueError("observations must be finite")
    means = [_mean(series[i:i + batch]) for i in range(0, n, batch)]
    result = Summary(_mean(series), _se(series), _se(means), len(means))
    if not all(isfinite(x) for x in (result.mean, result.iid_se, result.batch_se)):
        raise ValueError("arithmetic overflow; rescale the observations")
    return result


if __name__ == "__main__":
    # Deliberate persistence within each run, not a coverage experiment.
    series = [value for value in [8., 12., 10., 14.] for _ in range(4)]
    print("size count  mean     iid_se batch_se")
    for batch in [1, 2, 4, 8]:
        s = summarize(series, batch)
        print(f"{batch:4d} {s.batch_count:5d} {s.mean:5.2f} {s.iid_se:10.6f} {s.batch_se:8.6f}")
