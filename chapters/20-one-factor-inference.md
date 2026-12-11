# 20. Comparing several settings of one factor

Use one-way analysis when only one factor is varied but it has several levels, possibly categorical. Consider comparison runs at three cache capacities with measured throughput pairs (9,11), (12,14), (16,18).

## 20.1 Fit a mean for each level

Use yᵢⱼ = μ + αᵢ + εᵢⱼ; i identifies a level and j its replicate. For a balanced design, use Σαᵢ = 0 to distinguish the intercept from the shifts. This does not impose a straight-line trend across level labels. If meaningful capacity is a numeric scale and the goal is extrapolation, consider a separately validated regression.

## 20.2 Estimate level shifts from marginal means

The level means are 10, 13, 17 and the grand mean is 40/3. Subtracting it yields effects −10/3, −1/3, and 11/3. A comparison between the largest and smallest capacities is 7 units, regardless of which intercept convention you use.

## 20.3 Estimate variance inside groups

Compute deviations around the corresponding level mean, not the grand mean. In this example six deviations of magnitude 1 give SSE = 6 and error df = 6−3 = 3, so MSE = 2. Treating each repeated device counter read as an independent input stream run would make this error estimate misleading.

## 20.4 Decompose overall spread

Between-level SS = Σ nᵢ(ȳᵢ−ȳ)² = 148/3 and within-level SS = 6. These sum to total centered SS = 166/3. Remember the allocation describes variation over these chosen levels; it is not necessarily the share observed under a production load distribution.

## 20.5 Test a common-mean null

The F statistic compares MS_between = (148/3)/2 = 74/3 to MSE = 2, giving F = 37/3 with (2,3) degrees of freedom. Under independent normal equal-variance errors and the common-mean null, use its upper-tail probability. Rejection says at least one mean differs; it neither finds the pair nor provides a practical effect size.

## 20.6 Diagnose observations and residuals

Check per-level spread, residual-vs-order plots, and a normal quantile plot. A one-off throttled run should remain visible with its experimental context; fix a design problem by adding blocks or explaining exclusions, not by dropping inconvenient points after finding them. Heterogeneous variances may call for another model or a variance-robust comparison.

## 20.7 Put intervals around targeted differences

For a planned comparison of independent group means with common variance, SE(ȳᵢ−ȳⱼ) = √[MSE(1/nᵢ+1/nⱼ)]. Here SE = √2; using the 95% t multiplier ≈ 3.182 with three degrees of freedom gives a largest-versus-smallest difference interval of about [2.50, 11.50]. Adjust inference when screening all possible pairs.

## 20.8 Account for different numbers of runs per group

The pooled intercept convention uses a mean weighted by nᵢ and imposes Σ nᵢαᵢ = 0; use nᵢ as weights for between-level SS. Distinguish that overall mean from the equally weighted mean of the treatment levels. If unequal counts arise from systematic failures, the problem is not fixed by weighting alone; identify what population the retained runs represent.

**Self-check.** If each group is shifted upward by 100, does the F statistic change? **Answer:** No. Only the grand mean changes, while all deviations used in the two SS terms remain unchanged.