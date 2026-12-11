# 36. Reduce a large network without hiding its bottleneck

An aggregate center is useful when its interface preserves the dependency that matters. Replacing several devices by one fixed-rate server is tempting, but it can erase the transition from one customer's sequential path to several customers using devices concurrently.

## 36.1 Make capacity a function of local population

A center with μ(k) changes its total service rate as k customers gather. A pool of three identical workers at 20 jobs/s each has μ(1)=20, μ(2)=40, and μ(k≥3)=60; modeling it as 60/s even with one customer confuses parallel throughput with single-job latency. An aggregate of several queues can have a different μ(k) curve, with diminishing increases that are not simple integer multiples. In a product-form calculation apply each occupancy's rate when computing its factor. Outside product form, a count-dependent departure rate can still be a useful approximation, but it needs validation.

## 36.2 Replace an internal network by its flow at each fixed population

Choose an interface and a reference completion, short-circuit the subsystem, and solve its throughput X_sub(k) conditional on k customers inside. Replace it in the outer network by a flow-equivalent center with μ(k)=X_sub(k) on the same visit scale. For the two-server subsystem in Chapter 35, the equivalent center rates are X_sub(1)=1/1.5=2/3/s and X_sub(2)=1.5/1.75=6/7/s. Its factors reproduce G_sub(1)=1.5 and G_sub(2)=1.75: taking reciprocals of the rate ratios telescopes. For this product-form setting, convolution then gives the same outer stationary occupancy factor as summing over all internal allocations. If different job classes, boundary markings, or other modes change internal flow, retain that information or treat the reduction as approximate.

## 36.3 Know what an aggregate cannot predict

Matching the rate curve does not necessarily preserve visit correlations, transient recovery, latency tails, or the per-device distribution of work inside the subsystem. A pair of workers with a downstream join is not equivalent to a pool just because the average end-to-end rate is the same. Likewise, high percentiles from phenomenologically similar models can diverge when retries synchronize or work sizes have heavy tails. Compare a richer simulation or measurements by workload class when these mechanisms matter. Report which quantities the abstraction preserves and over which population range it was checked.

## Check your understanding

**Q.** A subsystem matches measured throughput at every tested population but misses p99 latency. Do you increase the service rate to fix p99?

**A.** Not without investigating. The rate may already be correct. Queue discipline, variance, branch synchronization, and temporal dependence can alter p99 without changing mean flow.