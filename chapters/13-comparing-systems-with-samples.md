# 13. Estimating differences from benchmark samples

Plan the unit of inference before collecting data. Measurements on thousands of packets from one run do not usually provide thousands of independent replications of its environment.

## 13.1 Define which population the run represents

A population might be repeated builds on the same machine under a defined cache state, or a set of machines and workloads. Samples can be large yet systematically unrepresentative: a thousand tests on one cool node do not estimate fleet performance during warm production traffic. Randomize or block on relevant conditions and state which population is supported by the design.

## 13.2 Put an uncertainty interval on the mean

For independent normal observations with unknown variance, a two-sided interval is x̄ ± t* s/√n with n−1 degrees of freedom. For 9 independent runs, mean 42 ms, SD 3 ms, t* ≈ 2.306 at 95%; interval is about [39.69,44.31] ms. With skew, dependence, or small n, justify the approximation or choose an appropriate method. Repeated runs are the relevant units if requests inside runs are dependent.

## 13.3 Check a zero-mean claim in its own units

Compute t = (x̄−0)/(s/√n) after centering the measured quantity on the null value. Equivalently check whether a matched two-sided interval excludes zero. For mean improvement 1.2 ms and SE 0.8 ms from 16 independent comparisons, t = 1.5 is below the 95% two-sided cutoff (about 2.131). This is insufficient evidence of a nonzero mean, not evidence of equal systems.

## 13.4 Compare alternatives directly, not by comparing labels

Define a signed difference such as old minus new milliseconds. The uncertainty of that difference is not the same as either machine’s interval alone. Match the analysis to how observations were acquired.

### 13.4.1 Use pairs when workloads or conditions can be matched

Compute one difference per pair and analyze these differences. For old runtimes [28,40,55] and new [26,37,51] on shared workload instances, differences are [2,3,4] ms. Their SD is 1 ms, even though individual machine results vary widely across workloads. Randomize version order inside each pair to reduce warm-up and carryover bias.

### 13.4.2 Use independent-sample inference for unmatched runs

Welch’s difference SE is √(s₁²/n₁ + s₂²/n₂), with approximate Welch–Satterthwaite degrees of freedom. For SDs 6 and 3 ms over 16 and 9 independent runs, SE is √(36/16 + 9/9) = √3.25 ≈ 1.803 ms. Do not assume a common variance merely because both samples report latency.

### 13.4.3 Treat error-bar overlap as a screening cue only

Two individual 95% intervals can overlap even when a direct 95% difference interval excludes zero. For independent estimates with SE 1 and means 0 and 3, approximate individual intervals overlap (each half-width 1.96), yet the difference SE is √2 and 3−1.96√2 ≈ 0.23. Use the direct paired or independent comparison when the decision matters.

## 13.5 Choose a confidence level based on costs and prior design

Higher nominal confidence makes intervals wider for the same data. Predeclare the level and target precision, accounting for multiple planned comparisons if needed. Choosing 80% only after 95% failed produces misleading repeated-sampling behavior. In safety-critical capacity decisions, the acceptable chance of underestimating risk also informs which one-sided bound to use.

## 13.6 Report magnitude, uncertainty, and significance together

A test answers a specified incompatibility question; an interval shows plausible effect sizes under its assumptions. A 0.1 ms improvement with a narrow CI may be statistically detectable yet irrelevant against a 2 ms minimum useful improvement. Conversely a wide interval spanning both harmful and helpful effects means the experiment is inconclusive. Test a preset equivalence margin if the goal is equivalence.

## 13.7 Use a one-sided bound for a directional guarantee

A lower bound for throughput can support a floor, while an upper bound for mean delay can support a budget. Use x̄ − t₁₋α s/√n or x̄ + t₁₋α s/√n with the one-sided quantile, respectively. Declare direction first. If both slowdowns and speedups matter, use a two-sided interval.

## 13.8 Respect binomial boundaries when estimating a proportion

A 0/200 observed error fraction is not evidence of zero true errors. With independent Bernoulli trials, a one-sided exact 95% upper bound is 1−0.05^(1/200) ≈ 1.49%. Use Wilson or an exact method for general counts when near boundaries or at small n. If faults occur in correlated bursts, treating each request independently overstates the evidence.

## 13.9 Make sample-size choices before measuring

Precision needs a variance estimate, confidence level and target half-width; power needs a baseline, minimum effect and false-positive/false-negative rates. Use pilot data and check how results change at worse variability. Record a stopping rule rather than repeatedly peeking until a favorable CI appears.

### 13.9.1 Derive mean sample size from target half-width

At moderate n, plan n ≥ (z*σ/h)², rounded up, with known or pilot SD σ and target half-width h. At σ=4 ms, h=1 ms, z*=1.96, plan 62 independent runs as a first approximation. Unknown σ and small n call for a t-based or simulation check.

### 13.9.2 Bound a proportion with enough independent trials

For a first planning estimate, n ≥ z*²p(1−p)/h². If p is unknown use 0.5 as a worst-case variance, then refine using binomial intervals. At 95% and ±0.03, that approximation gives about 1,068 trials. For rare events and relative precision, explicitly check expected counts and exact binomial properties.

### 13.9.3 Match sample-size calculations to paired or independent comparisons

For equal groups, a rough n per arm for half-width h is 2(z*σ/h)² when the groups have common SD σ. A paired plan substitutes the SD of within-pair differences into the single-mean formula. If replicate SD is 5 ms per arm but paired variation is 2 ms, pairing can save many runs only when matched measurements are genuinely comparable and different pairs remain independent.

## Practice and answer

**Q.** The mean difference (old minus new) is 2.5 ms and its 95% interval is [0.2,4.8] ms. Does it justify a guaranteed improvement of at least 2 ms?

**A.** No. It supports a positive average difference under the model, but the lower limit is below 2 ms. It also says nothing directly about any one new run or its p99.
