# 35. Normalize a closed product-form network

Mean-value analysis is attractive for some averages. Convolution also recovers normalizing coefficients, useful for exact occupancy probabilities and for centers whose rates change with occupancy.

## 35.1 Assign each feasible allocation a weight

For visit ratio Vᵢ and total service rate μᵢ(k) at local count k, let fᵢ(0) = 1 and fᵢ(k) = fᵢ(k−1)Vᵢ/μᵢ(k). For a qualifying closed single-class network, the weight of joint occupancy (n₁,…,nₘ) is the product of its center weights. G(N) is the sum of the weights with Σᵢnᵢ = N, and the probability is weight divided by G(N). For two single servers with unit visits and rates 2/s and 1/s, two jobs can be split (2,0), (1,1), or (0,2). The corresponding weights 0.25, 0.5, and 1 add to 1.75. The most likely split has both jobs at the slower server.

## 35.2 Build normalizers one center at a time

Treat each fᵢ as a list indexed by occupancy. If Gⱼ(n) normalizes the first j centers, then Gⱼ(n) = Σₖ₌₀ⁿ fⱼ(k)Gⱼ₋₁(n−k), starting with G₀(0)=1 and G₀(n>0)=0. That sum is convolution: fixing k jobs at the new center leaves n−k to allocate among the others. For the two-center example, multiplying truncated sequences (1, 0.5, 0.25) and (1, 1, 1) gives (1, 1.5, 1.75). The full convolution is quadratic in population per center; fixed single-server factors are geometric, so their own update can reuse Gⱼ(n−1) to run linearly. For large N, keep scale control or stable ratio calculations instead of trusting raw floating-point coefficients.

## 35.3 Derive device and cycle outputs

For N>0, X(N)=G(N−1)/G(N) on the visit-ratio time scale. To see why, multiply each nonempty local state weight by its service rate and move one customer out of the corresponding station factor; the result is VᵢG(N−1) before dividing by G(N). A station's marginal for nᵢ=k is fᵢ(k)G_without_i(N−k)/G(N), where the second coefficient omits station i. In the example, X(2)=1.5/1.75=6/7 cycles/s and the slow station is busy with probability (0.5+1)/1.75=6/7. The normalizer itself is not a probability of an event; its scale depends on how the visit ratios were normalized.

## 35.4 Give thinking users a delay station, not a bottleneck

A delay center with mean think time Z and unit visits serves k thinking users concurrently, so its total rate is k/Z. Its weight is Zᵏ/k!, not Zᵏ. In a two-user system with unit mean exponential service at one CPU and think time two seconds, the CPU factor is (1,1,1) and think factor is (1,2,2). Thus G(1)=3, G(2)=5 and throughput is 0.6 cycles/s. The active mean response is 2/0.6 − 2 ≈ 1.33 s. Modeling the same think phase as one shared worker would introduce an artificial resource limit when multiple users think at once.

## Check your understanding

**Q.** If all visit ratios are doubled, does that double the measured per-device throughput?

**A.** No. G(n) scales by 2ⁿ, so G(n−1)/G(n) halves, and the product VᵢX stays the same. The reference cycle scale has changed, not the physical flow.