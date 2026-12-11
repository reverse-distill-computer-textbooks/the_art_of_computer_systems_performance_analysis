# 18. Replicated factorials and experimental error

Replicate each cell to measure run-to-run variation separately from genuine differences between settings. In this chapter's example, the four cell means in (−,−), (+,−), (−,+), (+,+) order are 16, 12, 19, 11 ms; every cell has independent observations one millisecond below and above its mean.

## 18.1 Cross the settings and repeat each cell

Use both levels of each factor in every possible combination. Two factors with two replicates per cell cost eight runs. Interleave the treatment assignments in execution order, rather than performing both replicates back to back if host state may drift. Preserve replicate IDs and any block assignment in the result table.

## 18.2 Calculate contrasts from cell averages

Compute the sign-table contrasts on means rather than separately on all eight observations. The example fits q₀ = 14.5, qₐ = −3, qᵦ = 0.5, qₐᵦ = −1. For equal replication these are also the coefficients from least squares on the raw observations. With unequal replication the orthogonal equal-weight derivation needs reconsideration.

## 18.3 Estimate noise within treatment settings

Use the difference between each observation and its cell mean as the residual. The example has eight residuals of magnitude 1, so SSE = 8; with four fitted cell means, the error degrees of freedom are 4 and MSE = 2 ms². The residual standard deviation estimates the run-scale noise, while a cell average is less variable than a single run.

## 18.4 Split fitted variation from residual variation

With equal r and N cells, a term contributes Nrq². Here A, B and AB contribute 72, 2 and 8; adding SSE = 8 gives total centered SS = 90. A's fraction is 80%, describing this experiment's chosen range and baseline distribution. Widening one knob's tested range can mechanically change its fraction.

## 18.5 Quantify uncertainty on the estimated effects

Under independent normal errors with common variance, SE(q) = √(MSE/(Nr)) for each sign-table coefficient. Here it equals 0.5 ms; with four error degrees of freedom the two-sided 95% multiplier is about 2.776. A's coefficient interval is [−4.388, −1.612] ms. To report the marginal high-minus-low difference, double the endpoints as well as the estimate.

## 18.6 Distinguish a mean forecast from a new run

At a fitted vertex of the saturated replicated design, the mean response has SE = √(MSE/r) = 1 ms. A future independent observation at that same vertex has prediction SE = √(MSE·(1+1/r)) = √3 ms. The second interval is wider because a new run has its own residual. These formulas do not support interpolation to settings between tested levels without a justified physical model.

## 18.7 Inspect residual behavior

Plot residuals versus run order to detect drift, versus fitted response for changing spread, and against normal quantiles for unusual tails. Only two observations per cell make a plot weak evidence; consider more runs or explicit blocks if scientifically warranted. Do not reinterpret residual dependence as evidence that a configuration has a genuine effect.

## 18.8 Use a log scale when effects are ratios

Suppose latency means for two work sizes are 10 and 40 ms on a slow host and 5 and 20 ms on a faster one. The absolute reductions differ but the speedup is consistently 2×. Raw-scale interaction reflects differing units of change at each load. Logs turn products into sums; exponentiating 2q for a factor yields its multiplicative high-to-low ratio. Only log positive responses and inspect whether residuals are better behaved on that scale.

## 18.9 Extend replication across the whole 2ᵏ grid

Collect every treatment r times, fit terms via sign contrasts, and estimate the common noise using 2ᵏ(r−1) residual degrees of freedom. If using many intervals, a handful of nonzero-looking results can arise by chance; distinguish screening from validation and predeclare important contrasts. If reruns are correlated, more nominal replicates do not automatically give tighter valid intervals.

**Self-check.** Why not treat all 8 measurements as independent estimates of one common mean? **Answer:** Treatment changes the expected response; residuals should be measured relative to their own cell means.