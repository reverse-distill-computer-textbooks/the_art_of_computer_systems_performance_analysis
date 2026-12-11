# 9. Planning capacity and designing fair benchmarks

Capacity planning asks when a growing workload will exhaust a resource or violate a service objective. Benchmarking creates comparable evidence about capacity, latency, or cost under a representative workload. A peak-throughput score at an unspecified latency is not a capacity plan.

## 9.1 Turn a forecast into an action plan

Inventory resources and workloads; define demand classes, current service levels, historical trends, budget and lead times. Calibrate a model against baseline counters, forecast separately by class, test upgrades and forecast error, then monitor when actuals diverge. For a single CPU, utilization is approximately X × D, where X is jobs/s and D is CPU seconds/job. At 700 jobs/s and 0.8 ms/job, utilization is 0.56; with a 0.70 budgeting threshold, the trigger is about 875 jobs/s if request mix stays fixed.

## 9.2 Plan around uncertainty, bottleneck shifts, and lead time

One growth percentage hides changes in mix, burst size and work per request. If search doubles while read-only requests stay flat, compute scenario-specific resource demand rather than scaling last month’s total. Supply constraints and long purchase lead times make trigger dates more actionable than absolute saturation dates. An upgrade may expose another bottleneck: a larger CPU pool may reach a shared storage limit before realizing its advertised multiplier.

## 9.3 Recognize benchmarks that answer the wrong question

An unrepresentative input, a weak control, a driver bottleneck or a different stopping rule can reverse a ranking. Run at controlled offered loads with matched hardware, dataset, cache regime, correctness and error policy; preserve versions, observation windows and replications. If a tool caps delivery at 30k operations/s, finding both candidates near 30k only bounds what the harness generated. It does not establish equal service capacity.

## 9.4 Stop tuning the scoreboard instead of the product

A tiny in-cache dataset or an undocumented specialized path can produce a spectacular result irrelevant to the intended deployment. Separate record-setting runs from default-supported comparisons, and disclose benchmark-specific tuning and resource cost. Define acceptance first, such as highest sustained successful throughput subject to p99 ≤ 40 ms and errors ≤ 0.1%, and publish the workload envelope where it holds.

## 9.5 Generate the load you intend to measure

An open-loop driver schedules arrivals independently of completions; a closed-loop driver reissues only when an outstanding request finishes, often after think time. The latter models interactive clients but may reduce pressure during stalls. With 40 clients, mean think time 80 ms and mean response 20 ms, the closed-cycle rate is 40/0.1 = 400 requests/s. If response grows to 120 ms, rate falls to 200/s. Measure intended versus actual issue time and generator headroom.

## 9.6 Emulate interactive terminals without conflating think and service

Remote-terminal emulation historically replayed typed transactions and interpreted responses as an actual user would; modern browser or RPC scripts can use the same model. Wait for the correct logical completion before proceeding, exclude synthetic think time from service response, and sample human pauses rather than issuing every command immediately. Use this when the load should self-throttle like a user population rather than mimic independent arrivals.

## 9.7 Separate the emulator’s workload, scheduler, and observer

A practical emulator combines session scripts and state, per-user timing, transport, output recognition, timestamps, run control and reporting. Use a monotonic clock to measure elapsed duration and bind every response to its request/session. Log driver backlog separately from system response: if a launch was 30 ms late and the server took 12 ms, the two intervals explain different failures.

## 9.8 Know which behaviors a replay cannot reproduce

One fixed replay can omit adaptive user behavior, typing patterns and session abandonment; closed tests can mask overload, and the emulation host can itself saturate. Validate emulator resource use, and compare its mix, timing and completions against a passive workload sample. Do not extrapolate from one scripted user journey to all workflows.

## Practice and answer

**Q.** A workload has 80% 0.5 ms jobs and 20% 2.5 ms jobs. Where is the CPU threshold at 75% utilization? What if the slow class grows to 40%?

**A.** Initially the mean demand is 0.9 ms/job, giving about 833 jobs/s. The changed mean is 1.3 ms/job, lowering the threshold to about 577 jobs/s even with unchanged hardware. Capacity is a property of the workload and objective, not just a hardware label.
