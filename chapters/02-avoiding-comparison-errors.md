# 2. Avoid experiments that answer the wrong question

## 2.1 Detect common evaluation failures

Faults include an unspecified objective, warm-up contamination, a biased workload, conveniently chosen metrics, and selective reporting. A median of 20 ms among 900 successes is not a fair win over 24 ms among all 1000 successes unless failures are shown separately.

## 2.2 Make a plan before measuring

Define the boundary, services, outcomes, metrics, representative workload, factors, constants, measurement or modeling method, design, and analysis. For a 2×2 cache-size/prefetch study run the same traces across all four cells in randomized blocks and retain latency and goodput separately.

## Check your understanding

**Q.** Are thousands of requests in one run thousands of independent system replications?

**A.** No. They share machine state and run conditions. Replicate at the run or independently randomized block level.
