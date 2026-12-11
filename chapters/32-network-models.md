# 32. Connecting queues into a model

Individual servers explain local waits. A network model adds repeated visits, routes, and the distinction between an externally injected workload and a circulating population.

## 32.1 Pick the source boundary: external arrivals or recirculation

Open models accept exogenous arrivals and let jobs leave. Write λᵢ = eᵢ + Σⱼ λⱼ pⱼᵢ to separate traffic arriving from outside from visits generated inside. An ingress stream of 25 jobs/s that revisits an internal worker with probability 0.2 has 31.25 visits/s to that worker if all jobs visit once to start. In a closed model the number of circulating jobs is fixed, possibly with a delay or think station; scale visit ratios to a specified reference transition and solve completion rate rather than treating it as an independent input. Choose the open model when offered demand is nearly independent of current delay, and closed when each client waits for completion before issuing its next request.

## 32.2 Recognize when joint probabilities factor

In a qualifying network, stationary occupancy weights can be built from a factor per station instead of solving every joint state. For single-class open Jackson queues, traffic equations, Markov routing, exponential FCFS service, and stable nodes yield independent geometric occupancies for single-server centers. Closed populations instead condition the product on total job count, so the occupancies are not independent: with two jobs, a full first station precludes any jobs at the second. Factorization is an equilibrium result, not a license to treat all observed departure and return streams as independent Poisson events. Blocking, synchronization, or class-sensitive FCFS service can prevent the assumed product form.

## 32.3 Give each computer resource a meaningful station

Consider an interactive image editor: a client may think, issue a job, visit CPU twice and storage once, then return to thinking. Give CPU and storage separate service centers if contention is different, and represent think time as a delay center that lets clients think concurrently. If average CPU service per visit is 3 ms and storage service per visit is 9 ms, per-cycle demand is 6 ms CPU and 9 ms storage. The throughput ceiling of the single storage worker is then about 111 completed cycles/s. But if storage work overlaps CPU through asynchronous fork/join, serial residence sums may double-count elapsed time; redraw the model before extrapolating.

## Check your understanding

**Q.** Can running an open benchmark at 200 jobs/s and a closed benchmark with 200 users be treated as the same experiment?

**A.** No. One specifies an external rate; the other specifies a population. Closed throughput depends on response and think time and can fall if service gets slower.