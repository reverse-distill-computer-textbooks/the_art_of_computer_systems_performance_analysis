# 17. Full factorials with two levels per knob

With two levels per factor and equal coverage, a sign table extracts all coefficients by averaging signed responses. Start with the [paired coding lab](../start.md#factorial-contrasts-lab) to see how this works on arrays of measurements.

## 17.1 Build the four-cell model

Code low as −1 and high as +1 for factors A and B. Use y = q₀ + qₐa + qᵦb + qₐᵦab. Consider a logging switch A and a batch-size switch B. In order (−,−), (+,−), (−,+), (+,+), suppose throughput is 84, 88, 96, 120. The change due to logging configuration depends on batch size: 4 versus 24.

## 17.2 Recover coefficients from contrasts

For that example, q₀ = 97, qₐ = 7, qᵦ = 11, qₐᵦ = 5. A high-minus-low marginal difference is 2qₐ = 14, while the difference of the two simple A effects is 4qₐᵦ = 20. Name your convention: “effect” can mean either the fitted coefficient or a scaled contrast. Never report a number with the convention unstated.

## 17.3 Calculate effects with sign columns

Construct columns 1, a, b, ab; each element of ab is the row's a times b. Multiply a column elementwise by y and divide the sum by 4. The four columns are mutually orthogonal, so interaction variation does not leak into a main effect. Randomize the physical run order while retaining the sign table in the data.

## 17.4 Ask what accounts for measured variation

For a balanced two-level design with N treatment cells, each non-intercept term accounts for Nq² units of centered sum of squares. Here the three contributions are 196, 484 and 100, totaling 780. Batch size accounts for roughly 62% of the **observed** variation. One observation per cell leaves no pure-error degrees of freedom in the saturated model, so this is not a significance test.

## 17.5 Scale the idea to more knobs

For k factors, make one column per subset by multiplying its factor signs; the empty subset is the intercept. The full grid has 2ᵏ cells and the same number of columns. Computing every effect can be framed as a Walsh–Hadamard transform. The experimental cost still doubles with every additional knob, so limit levels to the region that matters.

**Self-check.** What is the simple A effect at B = +1? **Answer:** 2(qₐ + qₐᵦ) = 24, not the marginal 14.