# 5. Select workloads that represent the decision

## 5.1 Cover the services the user exercises

List boundary operations and exercise combinations. Measuring only reads misses writes; measuring reads during writeback can expose interference missed by isolated tests.

## 5.2 Choose the appropriate replay detail

Summary arrival rates are cheap to share but erase bursts. Preserve timestamps or clustered arrival gaps when queues respond to temporal behavior; abstract the payload if its contents are irrelevant.

## 5.3 Validate along driving dimensions

80% 32 KiB and 20% 1 MiB requests have the same mean as fixed 230.4 KiB requests but exercise buffering and allocation differently. Preserve causal size mixes and class correlations.

## 5.4 Check whether traffic drifted

Record when the workload was collected and reassess after migration, software changes, or deployment growth. A historical trace is a regression test, not automatic evidence of current capacity.

## 5.5 Evaluate practical constraints

Require consistent semantics on both candidates, acceptable collection cost, synthetic or sanitized data when needed, and a reproducible generator. Check that privacy-safe transformations do not erase locality.

## Check your understanding

**Q.** When does a closed-loop driver hide overload?

**A.** When real arrivals are independent of completion. A fixed client population slows its submissions as latency rises.
