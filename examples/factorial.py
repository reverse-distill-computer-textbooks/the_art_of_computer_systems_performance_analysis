"""Balanced two-level factorial contrasts, using integer sufficient statistics."""
from dataclasses import dataclass


@dataclass(frozen=True)
class Fit:
    contrast_sums: tuple[int, ...]
    observation_count: int
    sse_numerator: int
    repeats: int

    def coefficient(self, mask):
        return self.contrast_sums[mask] / self.observation_count

    @property
    def sse(self):
        return self.sse_numerator / self.repeats

    @property
    def residual_df(self):
        return self.observation_count - len(self.contrast_sums)


def fit(cells: list[list[int]]) -> Fit:
    """Cells indexed by mask of low (−1) factors, all other factors +1."""
    m = len(cells)
    if not 2 <= m <= 4096 or m & (m - 1):
        raise ValueError("need 2^k cells for 1 <= k <= 12")
    r = len(cells[0])
    if not 1 <= r <= 4096 or any(len(cell) != r for cell in cells):
        raise ValueError("need the same 1–4096 replicates in all cells")
    if any(type(x) is not int or abs(x) > 10**9 for cell in cells for x in cell):
        raise ValueError("use integer measurements in [-10^9, 10^9]")
    coeff = [sum(xs) for xs in cells]
    sse = sum(r * sum(y*y for y in row) - c*c for row, c in zip(cells, coeff))
    stride = 1
    while stride < m:
        for block in range(0, m, 2 * stride):
            for i in range(block, block + stride):
                a, b = coeff[i], coeff[i + stride]
                coeff[i], coeff[i + stride] = a + b, a - b
        stride *= 2
    return Fit(tuple(coeff), m*r, sse, r)


if __name__ == '__main__':
    # Columns: larger cache (A), prefetch enabled (B). Lower latency is better.
    f = fit([[92,94], [108,110], [98,100], [102,104]])
    for mask, label in enumerate(['intercept','cache','prefetch','interaction']):
        print(f"{label}: coefficient {f.coefficient(mask):.2f}")
    print(f"pure error SSE: {f.sse:.2f}; df: {f.residual_df}")
