# 33. Check a model against counters

Operational laws use matched measurements and flow accounting rather than starting from exponential assumptions. Use notation X for cycle throughput, Xᵢ for station throughput, Sᵢ for mean service per visit, Vᵢ for visits per cycle, and Dᵢ = VᵢSᵢ for service demand per cycle.

## 33.1 Infer busy time from completed work

For a single continuously observed resource, Uᵢ = XᵢSᵢ when busy time and visit counts refer to the same work and interval. With 600 visits completed in 20 s and 12 s spent busy, Xᵢ = 30/s, Uᵢ = 0.6, and inferred service is 20 ms/visit. Counter deltas at a short window's boundaries can include unfinished service; keep boundary corrections or use long, stationary windows. For a parallel pool use total busy-server time and distinguish mean workers busy from utilization averaged across workers.

## 33.2 Convert end-to-end cycles to station visits

The forced-flow law Xᵢ = Vᵢ X counts average visits per completed cycle. A stage that receives 60/s when the service completes 20 cycles/s has three visits per cycle, not necessarily three from every request. Use per-class accounting when routes differ across workloads. If retries or in-flight jobs accumulate, use one consistent completion count and measurement interval rather than dividing counters from different regimes. Combined with utilization, Uᵢ = X Dᵢ for a single server.

## 33.3 Apply Little's law at each selected boundary

Lᵢ = Xᵢ Rᵢ connects average station occupancy with mean residence Rᵢ per visit, including wait and service. If a stage reports 3.3 resident jobs at 110 visits/s, it has 30 ms mean residence. One cannot divide that occupancy by cycle throughput without converting visits: at 55 cycles/s that would instead give 60 ms of aggregate time at the stage per cycle. Use separate waiting and service counters when diagnosing which component changed.

## 33.4 Add times in the right units

For serial visits, the mean response time across stages is R = Σᵢ VᵢRᵢ. A request with two decode visits at mean 20 ms each and a single 50 ms write averages 90 ms through those stations. This is a mean, not a percentile, and requires the visit-weighted residence definition: when a request makes more visits, it contributes more observations to the station's per-visit mean. Parallel branches do not fit the serial sum; a join can wait for the maximum of branch times rather than the sum.

## 33.5 Include think time for interactive clients

An interactive population of N users alternates response R and think time Z; N = X(R+Z). This follows by counting a user's whole cycle, or by adding Little's law across the active and delay populations. With 60 users, 2 seconds thinking, and 25 completions/s, R = 60/25 − 2 = 0.4 s. If the formula gives a negative response, the measurements or model boundary are inconsistent. In particular, multiple outstanding requests per user violate the simple one-outstanding-cycle model.

## 33.6 Locate a capacity ceiling and check what changes it

For single-server centers Uᵢ ≤ 1 implies X ≤ 1/Dmax. With demands 30 ms compute and 10 ms storage, the compute ceiling is about 33.3 cycles/s. Halving storage demand reduces low-load service time but does not move that ceiling; halving compute demand moves it to about 66.7 cycles/s, where compute is still nominally the bottleneck. When demand or available capacity depends on the load, repeat the measurement across regimes instead of extrapolating from one value of Dmax.

## Check your understanding

**Q.** One CPU is 80% occupied when 40 cycles/s complete, and requests visit twice on average. Is service demand 10 ms or 20 ms?

**A.** Demand per cycle is 0.8/40 = 20 ms. The 10 ms number is service per visit.