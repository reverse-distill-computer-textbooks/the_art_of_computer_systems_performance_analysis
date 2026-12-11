# 19. Screening with fractions of the full factorial

A fraction does not recover all full-grid information at a discount. It exchanges identifiable terms for run savings in a way you can read directly from the design.

## 19.1 Construct the fraction from sign rules

For factors A, B, C and D, enumerate all eight combinations of A, B and C, then set the fourth sign D = ABC in every row. This creates a half fraction of the 16-run grid. Choose generators before seeing results and retain them with the data. Flip to D = −ABC for a complementary fraction when you need to separate aliases.

## 19.2 Explain what an estimated effect contains

Under D = ABC the D column equals ABC, so the measured coefficient represents qᴅ + qₐᵦ꜀. AB and CD likewise share a column. If observed AB is large, it may come from AB, CD, or both. Repeating the same eight settings reduces noise but cannot tell those terms apart.

## 19.3 Derive aliases by multiplying the defining relation

For the chosen fraction I = ABCD. Multiply any term by ABCD, observing that A² = B² = C² = D² = I. This gives A ↔ BCD and AB ↔ CD. With multiple generators, form the full defining group first; otherwise you may miss aliases created by products of generators.

## 19.4 Use resolution to pick a screening design

Resolution is the shortest nonidentity defining word length. In a regular resolution III design, main effects can alias with two-factor interactions. Resolution IV protects mains from two-factor aliases but allows pairs of two-factor interactions to alias. In resolution V, two-factor interactions can still alias with three-factor terms. Select resolution according to what you expect to be large and which effects would change the decision.

**Self-check.** The D = ABC fraction estimates AB + CD = 6 ms; the other half estimates AB − CD = 2 ms. What are the separate coefficients? **Answer:** Averaging gives AB = 4 ms; half the difference gives CD = 2 ms.