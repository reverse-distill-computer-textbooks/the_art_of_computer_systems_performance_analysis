# 22. Isolating interactions with replicated cells

Once each cell is independently repeated, you can test whether a configuration effect changes across workloads without equating interactions with run noise. For a 2×2 example take cell means (10,14;12,20) with two observations one unit below and above every mean.

## 22.1 Fit row, column and interaction terms

For response yᵢⱼₖ use μ + αᵢ + βⱼ + γᵢⱼ + εᵢⱼₖ. Center main effects and make every row and column of γ sum to zero. For the example, choosing the second row instead of the first adds 2 in column 1 but 6 in column 2: the simple effect changes.

## 22.2 Separate main shifts from the cell correction

The grand mean is 14; row shifts are (−2,+2), column shifts (−3,+3). After subtracting grand and both main effects from each cell mean, the interaction matrix is (+1,−1;−1,+1). These corrections show where the additive prediction fails.

## 22.3 Calculate residuals around cell means

Each error is the difference between an observed run and its cell mean. Here SSE = 8, and there are a·b·(r−1) = 4 error degrees of freedom, so MSE = 2. Equal counts simplify pooling, but do not make unequal noise variances disappear.

## 22.4 Split total variation four ways

For a rows, b columns and r replicates, compute row SS = brΣαᵢ², column SS = arΣβⱼ², interaction SS = rΣγᵢⱼ², and the within-cell SSE. The example's four values are 32, 72, 8, 8; corrected total SS is 120. This sum checks that the orthogonal decomposition matches the input.

## 22.5 Use pure-error mean square in the F ratios

Divide each fitted SS by its degrees of freedom: a−1, b−1, and (a−1)(b−1), respectively. Divide those mean squares by MSE for the F ratios, here 16, 36 and 4 with denominator df = 4. Inspect the interaction before treating marginal effects as universal. Large practical differences can warrant action even with a wide statistical interval.

## 22.6 Report uncertainty on decision-relevant contrasts

For balanced equally replicated means, a linear contrast with cell weights cᵢⱼ has estimated variance (MSE/r)Σcᵢⱼ² under independent equal-variance errors. The difference of the two simple row effects is 4, and its four ±1 weights give SE = 2. With t₄ ≈ 2.776, the 95% interval is about [−1.55, 9.55]; the estimated interaction could matter, but the precision is insufficient to give a firm sign at that confidence level.

**Self-check.** Does replicating only the (row 1, column 1) configuration produce a balanced design? **Answer:** No. It can give some pure-error information under strong assumptions, but weakens diagnosis elsewhere and invalidates these simple balanced formulas.