# 11. Comparing performance without denominator tricks

Ratios are meaningful only when numerator, denominator, weighting and preference direction match the decision. Keep raw observations alongside derived quantities so the comparison can be audited.

## 11.1 Use a common reference that answers the question

If old X takes 8 ms and new X takes 4 ms, speedup is 2×. If old Y takes 18 ms and new Y takes 6 ms, speedup is 3×. The faster relative improvement is not the faster new system: new X still takes less time. For site migration, report each candidate’s absolute performance under the same workload as well as improvement over the relevant incumbent.

## 11.2 Choose a ratio with the right units and direction

Throughput per watt is jobs/J under simultaneous steady-state measurement; watts per job/s is its reciprocal. At 1500 jobs/s and 300 W, efficiency is 5 jobs/J. It is not a good sole ranking when one candidate violates latency or reliability limits. Define constraints first; report component metrics and interpret higher- or lower-is-better explicitly.

## 11.3 Compare improvements on controlled base configurations

A feature with 20% gain on a weak baseline need not produce a better result than a 10% gain on a stronger one. A patch improving 100 to 120 requests/s does not outperform one improving 200 to 220 requests/s. Hold the surrounding platform constant where possible, test each feature across representative baselines, or label enhancement and final performance as distinct comparisons.

## 11.4 Name which denominator each percentage uses

Latency shrinking from 50 ms to 40 ms is a 20% reduction relative to 50 ms. Restoring 50 ms from 40 ms is a 25% increase relative to 40 ms. For an inverse metric, delay reduction is not the same as capacity increase unless all else is fixed and operation rate is the reciprocal of that delay. Distinguish percentage points from a relative percentage: error rate 2% to 3% is +1 point and +50% relative.

## 11.5 Audit how a convenient ratio manufactures a win

A comparison can be made favorable by choosing a different baseline for each component, replacing a component metric with a composite, changing weights, ignoring an unfavorable workload or emphasizing a percentage on a tiny quantity. Recompute each candidate using agreed rules, show denominators, and list which assumptions change the ranking. Use this checklist when a procurement claim is compelling but impossible to reconstruct.

## 11.6 Aggregate the work before aggregating a ratio

For total runtime of a workload mix, sum time for each required task with explicit counts, then divide totals. For fixed throughput accounting, divide total completed work by total elapsed time, not by equally weighting per-interval rates of unequal duration. Geometric means can summarize positive benchmark ratios under a multiplicative equal-benchmark question and preserve relative comparisons under common reference changes; they are not a prediction of time to complete a weighted workload mix.

## Practice and answer

**Q.** Two jobs take A = (1 s, 10 s) and B = (2 s, 8 s). Which machine finishes a workload with 5 first-type jobs and 1 second-type job faster?

**A.** A takes 15 s; B takes 18 s. The geometric mean of per-task B/A ratios is √(2 × 0.8) ≈ 1.265, an equal-task normalized summary, not a replacement for the weighted runtime calculation.
