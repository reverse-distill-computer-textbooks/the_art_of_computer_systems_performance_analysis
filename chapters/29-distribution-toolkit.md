# 29. Matching probability distributions to mechanisms

Choose the support and mechanism before fitting. Whether the variable is a count, a duration, a probability, or a normalized estimator matters more than open-ended distribution searching. Variance and tails need independent checks after calibration.

## 29.1 One binary outcome

Bernoulli(p) encodes success as 1 and failure as 0; mean p, variance p(1−p). Use it for one trial with fixed event probability. At p=0.03 the variance is 0.0291, not 0.03 exactly.

## 29.2 A random fraction on the unit interval

Beta(α,β) has support [0,1] and mean α/(α+β). Beta(2,8) has mean 0.2. It can represent variation in cache hit rates across workloads or a conjugate prior for an unknown Bernoulli probability. Fitting it to unconstrained counts is inappropriate.

## 29.3 Counting successes in a fixed number of trials

A Binomial(n,p) is the sum of n independent equal-probability Bernoulli trials, with mean np. With n=4 and p=0.25, no successes has probability (0.75)⁴≈0.3164. Correlated device faults usually require another model.

## 29.4 A sum of squared standard normals

Independent standard-normal squares sum to χ²(ν), with mean ν and variance 2ν. Use it for Gaussian variance inference and as an asymptotic reference for some discrepancy tests. Estimated parameters can cost degrees of freedom.

## 29.5 Time through several exponential phases

An Erlang(k,λ) is the sum of k independent Exponential(λ) durations, suitable for serial memoryless stages of equal rate. With k=4 and λ=2/min, mean is 2 min and standard deviation 1 min, unlike the 2 min standard deviation of one exponential with the same mean.

## 29.6 A continuous duration with constant hazard

Exponential(λ) has survival exp(−λt), mean 1/λ, and no memory of elapsed age. At rate 2/min, the probability of waiting longer than 0.5 min is e⁻¹. Do not assume constant hazard where age or accumulated wear changes failure risk.

## 29.7 A ratio of independent scaled sums of squares

F(d₁,d₂) is (U/d₁)/(V/d₂) for independent χ² variables with their indicated degrees of freedom. Use it in classical ANOVA when model assumptions justify independent variance components. Similar-looking variance ratios do not automatically have an F reference.

## 29.8 Generalizing sums of exponential phases

Gamma(α,λ) with shape α and rate λ has mean α/λ and variance α/λ². With α=2.5 and λ=5/s, those are 0.5 s and 0.1 s². A noninteger shape is useful for approximation but does not describe an integer count of physical stages.

## 29.9 Trial count to the first success

With support 1,2,…, a geometric variable has mean 1/p and P(T>k)=(1−p)ᵏ. At p=0.4, the mean trials is 2.5, while mean failures before success is 1.5. State which convention the library uses.

## 29.10 Positive values with normal logarithms

If log X is Normal(μ,σ²), the median of X is exp(μ) and its mean exp(μ+σ²/2). At μ=0, σ=1, median is 1 and mean about 1.65. This can model multiplicative variability, but check high quantiles rather than extrapolating a fitted center.

## 29.11 Modeling overdispersed counts and repeated successes

An integer-shape negative binomial can count failures before r successes with constant p; the mean is r(1−p)/p. An extension to noninteger shape supports a wider count family, also obtainable as a Gamma–Poisson mixture. At r=2, p=0.5, mean failures is 2, variance 4, exceeding the mean.

## 29.12 Modeling additive deviations

Normal(μ,σ²) is symmetric and lives on the whole real line, making it useful for deviations and means of independent finite-variance terms. It may allocate substantial probability to impossible negative durations: at μ=1 ms, σ=2 ms, roughly 31% is below zero. Use a physically defensible duration model instead.

## 29.13 Modeling power-law tails

For a Type I Pareto with minimum xₘ and exponent α, survival is (xₘ/x)ᵅ for x≥xₘ. At α=1.5, mean is 3xₘ but variance is infinite. Do not infer a stable second moment from a short run; a contractual maximum implies a truncated model instead.

## 29.14 Expressing the integer stopping-time form

A Pascal variable can count trials until the rth success, equivalently summing r independent geometric trial counts. For r=3 and p=0.25, mean total trials is 12; failures prior to the third success average 9. Pascal and integer negative binomial are closely related; verify whether the chosen parameterization includes success trials.

## 29.15 Counting events in a fixed exposure window

With a homogeneous Poisson process of rate λ, a window T contains Poisson(λT) events, with variance equal to the mean. At 2/s over 0.5 s, no arrivals has probability e⁻¹. Time-varying rates or clustering can invalidate a homogeneous fit; constant average rate alone does not prove Poisson arrivals.

## 29.16 Accounting for unknown scale in a standardized mean

The classical one-sample Student t statistic uses sample standard deviation in the denominator and n−1 degrees of freedom for independent Gaussian observations. With 5 independent replications, use 4 degrees of freedom, not 4,999 from ongoing requests within the runs. For small degrees of freedom the t reference has heavier tails than the normal.

## 29.17 Spreading mass over a bounded interval

A continuous Uniform(a,b) has constant density, mean (a+b)/2 and variance (b−a)²/12. Jitter from 2 to 8 ns has standard deviation √3 ns. Known bounds alone do not justify equal probability per unit length.

## 29.18 Giving each supported integer equal probability

A uniform integer on {a,…,b} has b−a+1 outcomes each with matching probability. Uniform choice among 10 slots from an 8-bit source by reducing mod 10 is biased: remainders 0–5 have 26 preimages, the last four 25. Reject values 250–255 before reduction or use a validated bounded integer sampler.

## 29.19 Choosing a flexible lifetime hazard

A Weibull with scale η and shape β has survival exp(−(t/η)ᵝ). The hazard increases for β>1 and decreases for β<1. At t=η survival is e⁻¹ regardless of β. Scale alone fails to describe age-dependent replacement risk.

## 29.20 Checking distribution identities across code paths

Exponential is Gamma with shape 1 and Weibull with shape 1 under matching units (Weibull scale = inverse exponential rate). Erlang is Gamma with integer shape. Poisson counts and exponential interarrival times describe the same homogeneous point process in distinct units. Use these links as cross-implementation checks.

## Practice and answers

**Q.** A count spends most windows at zero but occasionally arrives in correlated bursts. Its variance is six times its mean. Is a homogeneous Poisson a reasonable first model for tail predictions?  
**A.** Not without further explanation. A homogeneous Poisson with matched exposure has equal mean and variance. Investigate changing rates or serial dependence; even a negative-binomial marginal fit need not capture the ordering of bursts.
