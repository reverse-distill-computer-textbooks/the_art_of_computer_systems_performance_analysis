# 14. Fitting and checking a simple regression

A regression describes how the conditional mean of a response changes with a predictor. In a performance experiment, it can distinguish fixed per-call overhead from marginal cost, but only within a range where the proposed scaling is supported.

## 14.1 Decide what a useful model should get right

Use an interpretable form with acceptable predictive error for the intended decision. A model y = β₀ + β₁x + ε separates fixed and incremental costs if residuals show no persistent structure. Check relevance, parsimony, residuals and held-out prediction rather than maximizing R² alone; a line might fit throughputs at low load and miss the saturated regime.

## 14.2 Estimate intercept and slope by least squares

For distinct predictor values, define Sₓₓ = Σ(xᵢ−x̄)² and Sₓᵧ = Σ(xᵢ−x̄)(yᵢ−ȳ). Then b₁ = Sₓᵧ/Sₓₓ and b₀ = ȳ−b₁x̄. For paired measurements (1,4), (2,5), (3,8), (4,9) with x in KiB and y in microseconds, x̄=2.5 and ȳ=6.5; Sₓₓ=5, Sₓᵧ=9, so b₁=1.8 µs/KiB and b₀=2.0 µs. Constant x cannot identify a slope.

## 14.3 Partition spread into fitted signal and residual error

For ordinary least squares with an intercept, SST = Σ(yᵢ−ȳ)² = SSR + SSE. In the example, predictions [3.8,5.6,7.4,9.2] give residuals [0.2,−0.6,0.6,−0.2]; SSE=0.8, SST=17 and R²=1−0.8/17 ≈ 0.953. That describes variation captured in these observed x values, not causal attribution or out-of-range accuracy. With constant y the standard R² ratio is undefined.

## 14.4 Estimate the residual standard deviation with the right degrees of freedom

The error SD estimate is sₑ = √(SSE/(n−2)) for simple regression with intercept and slope under the constant-variance model. In the example sₑ=√0.4≈0.632 µs. Residuals fanning outward with x imply that a single sₑ hides heteroskedasticity; use a justified model, a variance-aware method, or separate regime analysis.

## 14.5 Quantify coefficient uncertainty, not just fit quality

For independent normal errors with constant unknown variance and fixed predictor settings, SE(b₁)=sₑ/√Sₓₓ and SE(b₀)=sₑ√(1/n+x̄²/Sₓₓ). Apply a t cutoff with n−2 degrees of freedom. The example slope SE≈0.283 and 95% multiplier ≈4.303, giving about [0.58,3.02] µs/KiB. Notice how the tiny sample produces a wide slope interval despite high R².

## 14.6 Distinguish an estimated mean from a new execution

At x₀, the fitted mean has SE = sₑ√(1/n+(x₀−x̄)²/Sₓₓ). A future individual observation has predictive SE = sₑ√(1+1/n+(x₀−x̄)²/Sₓₓ): the additional 1 accounts for its fresh noise. At x₀=2.5, prediction is 6.5 µs, and the two SEs are about 0.316 and 0.707 µs. Both widen far from the measured center; this width does not guard against structural extrapolation failure.

## Practice and answer

**Q.** A fit near x=8–16 cores has a negative intercept. Must the code run in negative time at x=0?

**A.** No. The intercept describes the fitted line at its zero point; that point is outside the observed regime. Center the predictor to interpret the intercept as expected response at a meaningful setting. Test other ranges rather than giving the extrapolation physical meaning.

The 1991 chapter body includes §§14.3–14.4 even though the available electronic contents skips those two entries.
