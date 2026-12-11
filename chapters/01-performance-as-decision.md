# 1. Evaluate performance to make a decision

## 1.1 Map the evaluation toolkit

Measure what runs, simulate what has not been built, or derive a bound when assumptions are transparent. An analytic bottleneck bound can prevent an expensive simulation of unattainable throughput.

## 1.2 Make engineering judgments explicit

A service completing 1300 requests/s with a 3% miss rate cannot satisfy a 1% miss limit; a 1150 requests/s service with 0.2% misses can. The correct comparison depends on the decision and audience.

## 1.3 Use research venues as starting points

Read methodology from communities like ACM SIGMETRICS. Compare from archived workloads and code rather than transferring an isolated headline rate across platforms.

## 1.4 Design a checkable project

For a cache-policy comparison specify the trace mix, p95 latency, byte-hit rate, fixed capacity, paired replay, and a held-out trace. A useful negative result bounds plausible gains.

## Check your understanding

**Q.** What does ‘18% faster’ still leave unspecified?

**A.** The baseline, served work, conditions, metric and uncertainty. You cannot yet make a choice.
