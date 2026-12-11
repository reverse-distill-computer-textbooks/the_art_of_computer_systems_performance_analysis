# 15. Regression with more predictors and more realistic shapes

Choose a model family that reflects how systems behave. Add complexity to improve the intended prediction or interpretation, not simply to improve an in-sample score.

## 15.1 Fit several predictors without confusing fit and cause

A model y = β₀ + β₁x₁ + β₂x₂ + ε describes conditional mean shifts holding the other modeled predictors fixed. For synthetic latency y = 4 + 0.02B + 1.5M with B in KiB and M cache misses, the predicted increase from 100 to 200 KiB at fixed M is 2 µs. That partial comparison is meaningful only when such a change is represented by the design or plausible data. Use a numerical QR or SVD solve rather than explicitly inverting XᵀX.

### 15.1.1 Compare nested fits by how much residual spread they remove

With n observations and q fitted parameters in an expanded model, the residual df are n−q. If a nested reduced model has p parameters, the added-block F statistic is ((SSEᵣ−SSE𝒻)/(q−p))/(SSE𝒻/(n−q)) under independent, homoskedastic normal errors and full rank. For n=24, p=2, q=4, reduced SSE=90 and full SSE=60, F = 5 with (2,20) df. The test is about those added terms, not proof that the remaining residual behavior is acceptable.

### 15.1.2 Diagnose predictors that move together

If every test that adds cores also doubles cache, the data cannot cleanly allocate benefit to either factor. Exact collinearity means coefficient vectors are not uniquely identifiable; near-collinearity can leave fit good but individual estimates unstable. VIFⱼ = 1/(1−Rⱼ²), from fitting predictor j to the other predictors, is 10 when Rⱼ²=0.9. Plan independent variation, combine physically redundant features, or state that only aggregate prediction is warranted.

## 15.2 Encode categories and interactions explicitly

With an intercept, use one fewer indicator than the number of levels; the omitted category is the reference. For y = 2 + 0.05S + 3I + 0.02SI, I=0 for the base codec and 1 for another. At S=100, predicted means are 7 and 12. The difference changes with size because the interaction shifts slope as well as the intercept. Codes such as {1,2,3} otherwise imply an unjustified numeric trend.

## 15.3 Fit curvature without extrapolating the curve blindly

A regression can be linear in parameters even when it uses nonlinear features such as x². Terms may represent setup, congestion, or saturation; when hardware limits imply a plateau, a bounded response curve can be more defensible than a high-order polynomial. Center and scale x before forming powers; use held-out data in the important range and check whether the fitted curve respects monotonicity or physical bounds.

## 15.4 Transform variables to improve the model, then interpret on the original scale

A log response converts proportional changes to additive coefficients and can stabilize variance for multiplicative scatter. A 0.10 coefficient means exp(0.10)−1 ≈ 10.5% change in the modeled typical response, not 0.10 units of y. Back-transforming a fitted log mean generally predicts a geometric center, not an arithmetic mean. Under normal log residuals of variance σ², the arithmetic conditional mean includes the multiplier exp(σ²/2). For Box–Cox, use positive data and check whether the transformation actually improves residuals and prediction.

## 15.5 Investigate outliers rather than deleting surprises

Separate unusual x (leverage), unusual y given x (a large studentized residual) and effect on the fitted model (influence, e.g. Cook’s distance). A thermal-throttling run can be genuine evidence about a new regime. Check timestamps and configuration, compare fits with and without flagged observations, and document any exclusion rule. Evaluate robust alternatives if the measurement process routinely yields heavy-tailed errors.

## 15.6 Avoid false confidence from automatic model selection

Plot actual-versus-predicted values and residuals by workload and run order. Randomly splitting requests from the same run lets correlated examples leak into both train and test; split whole runs or machines when that matches deployment. Watch for omitted variables, inappropriate extrapolation, feature selection on evaluation data, and treating failure to reject a coefficient as proof of irrelevance.

## Practice and answer

**Q.** A cache size coefficient becomes negative when core count is added. Is larger cache proven to harm performance?

**A.** No. Check predictor correlation, uncertainty, effects varying across strata, and whether cache size actually varied at fixed core count. A conditional estimate from a weak design is not a causal result.
