# 28. Converting a uniform stream into useful variates

The generator provides uniform variates; the simulation needs service times, failure counts, and categorical choices. A sampler is a second algorithm with its own correctness and numeric stability.

## 28.1 Transforming quantiles

For U uniform, return inf{x:F(x)≥U}. With a discrete retry count having probabilities 0.65, 0.25, 0.10 for 0, 1, 2, the cumulative cutoffs are 0.65, 0.90, 1.00. A draw 0.83 returns 1. For exponential rate λ, stable inversion is −log1p(−U)/λ with U in [0,1), taking care over whether zero wait is acceptable at U=0 in finite arithmetic.

## 28.2 Accepting proposals according to a likelihood ratio

Sample X from g and independently sample U. If f(x)≤M g(x) everywhere, accept when U≤f(X)/(M g(X)). For f(x)=2x on [0,1] with a uniform proposal, M=2, acceptance is X, and about half the proposals survive. A missed envelope peak biases output even when acceptance rates look plausible.

## 28.3 Sampling through latent classes

A mixture draws a component and then samples from that component. If 80% of tasks average 1 ms and 20% average 9 ms, a component-based sampler preserves two populations and has mean 2.6 ms. Using one exponential with that mean is not the same distribution and can erase the slow class.

## 28.4 Adding independent pieces

Generate independent components and sum them when the target is a convolution. Three exponential stages of rate 4/s yield an Erlang duration with mean 0.75 s and variance 3/16 s². Reusing a single draw for all three stages triples the variance relative to the independent construction.

## 28.5 Exploiting a defining identity

Generate a target variable by its relation to simpler ones. For two independent standard normals N₁, N₂, the squared radius N₁²+N₂² has a χ² distribution with two degrees of freedom; its mean is two. Reusing N₁ for both coordinates destroys the intended law even though the mean remains correct.

## Practice and answers

**Q.** For rejection sampling, does reducing an overly conservative envelope constant from 5 to 2 affect the target?  
**A.** Not if 2 is still a valid global bound. It changes expected proposals per acceptance from 5 to 2 without changing the accepted distribution.
