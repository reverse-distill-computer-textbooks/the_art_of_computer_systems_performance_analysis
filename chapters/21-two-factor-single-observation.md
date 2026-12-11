# 21. Crossing two factors without cell replicates

A complete row-by-column table with a single observation in each cell can support an additive model. Use it only when interaction can plausibly be ignored or when you explicitly are using the result as a screen. Consider a 2×3 latency table in milliseconds: rows (8,12,15) and (10,13,17).

## 21.1 Fit an additive row and column model

Write yᵢⱼ = μ + αᵢ + βⱼ + εᵢⱼ, with row and column shifts each summing to zero. The model implies parallel means: the expected difference between two rows is constant across columns. If that is untenable, the design lacks the observations to distinguish interaction from pure error.

## 21.2 Compute effects by averaging over the other factor

The row means are 35/3 and 40/3, the column means are 9, 12.5, and 16, and the grand mean is 12.5. Subtracting the grand mean gives row effects −5/6 and +5/6, and column effects −3.5, 0, and +3.5. To predict a particular cell, combine the chosen row and column terms once each.

## 21.3 Interpret the residual with care

Use eᵢⱼ = yᵢⱼ − ȳᵢ· − ȳ·ⱼ + ȳ··. The first row's residuals are (−1/6,+1/3,−1/6), with opposite signs in the second. Their SSE is 1/3. These deviations would also contain true interaction, if present; there is no pure-error estimate from this table.

## 21.4 Attribute row, column and leftover variation

The balanced sums of squares are bΣαᵢ² and aΣβⱼ²; add SSE to get corrected total variation. Here rows contribute 25/6, columns 49, and residual 1/3. Multiplicity factors b and a are needed because each fitted row and column shift is used in several cells.

## 21.5 Build an additive-model ANOVA

Use a−1 row and b−1 column degrees of freedom and (a−1)(b−1) for the residual. In the example MSE = 1/6 and F_row = (25/6)/(1/6) = 25. Interpret the F reference only under the additive model and its error assumptions. An implausibly small denominator can produce very large statistics even with little independent evidence.

## 21.6 Compute intervals for planned row contrasts

With independent common-variance errors and additivity, the difference between two row averages has estimated SE = √(2MSE/b). Here that is 1/3 ms; with two residual degrees of freedom the two-sided 95% interval is about 5/3 ± 1.434. Caution: inference rests on the residual as error, not on independent estimates of error inside cells.

## 21.7 Select a multiplicative model if the mechanism suggests it

If doubling work multiplies latency similarly on two systems, a constant ratio may be more meaningful than a constant difference. An additive model on log y corresponds to multiplicative row and column effects on y. A log-scale contrast Δ back-transforms to a ratio exp(Δ); the raw-scale expected value is not generally the exponential of mean log y.

## 21.8 Handle absent cells without fabricating observations

In the 2×3 example, if (row 2, column 3) is missing, the additive model estimates it as 16.5: add the mean observed row difference (2+1)/2 to 15. Fit to the five observed cells and use their design matrix for degrees of freedom: rank 4 leaves one residual df, not two. An imputed fitted value is not an observed replicate. Verify that rows and columns remain connected by observed combinations, or some comparisons cannot be estimated at all.

**Self-check.** Can a full model with row, column and row×column terms estimate independent error here? **Answer:** No. It fits every cell exactly; the degrees of freedom are exhausted.