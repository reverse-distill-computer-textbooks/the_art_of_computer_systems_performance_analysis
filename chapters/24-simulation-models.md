# 24. Designing a simulation that answers a decision

If measuring a proposed system is impossible and a closed-form model would discard the dominant mechanism, execute a deliberately simplified model. The deliverable is a claim about an experiment with a known boundary, not a video of a convincing run.

## 24.1 Avoiding routine simulation mistakes

Name the response, units, start/end conditions, and workload before coding. A simulation with 10,000 request completions can still be one correlated sample path; treating each completion as an independent replication overstates precision. If a simple bound rules out your design already, use the bound first.

## 24.2 Why technically correct studies still fail

Separate decision risk from implementation risk. A valid instrument for SSD write latency does not establish a host application's deadline compliance. Ask the decision-maker what would change the decision, record dependencies and limitations, and reserve time for comparison to reality. Confidence intervals do not quantify the error from omitting a flush or retry stage.

## 24.3 The pieces of an executable model

A system state contains enough information to determine the next transition given the next input. An event is a state change at a simulated time; an entity carries attributes, such as a job's arrival time. Resource occupancy is a time integral, unlike mean response, which is a per-completion average. The time unit and tie rules belong to the model.

## 24.4 Choosing an implementation language

Build in a familiar general-purpose language when the experiment needs custom state and can be verified with short independent tests. A simulation library adds event queues and instrumentation without reinventing the calendar; a modeling language can expose assumptions to reviewers. Compare reproducibility, speed, profile visibility, and ability to trace individual events, not just syntax.

## 24.5 Selecting a simulation style

Use independent draws for a static expectation, a recorded input stream to study counterfactual behavior on observed work, and a future-event model for interacting time-dependent components. These styles may be combined; the independence assumption must not silently transfer between them.

### 24.5.1 Monte Carlo without a simulation clock

Estimate the chance that a static compound tolerance exceeds a budget by repeatedly drawing an independent vector of component delays, adding them and counting exceedances. With 420 exceedances in 10,000 independent trials, the estimate is 0.042 and estimated standard error is √(0.042 × 0.958 / 10,000) ≈ 0.0020. Independence is a claim about trials; components within a trial may be correlated if modeled.

### 24.5.2 Replaying recorded inputs

Replay the same timestamped reads against two replacement policies for a paired comparison. First check that the trace includes keys, timing, and request outcomes and that it reflects the population of interest. Preserving externally recorded arrival times is reasonable for an open input stream but not necessarily for clients that issue the next request upon completion.

### 24.5.3 Jumping between state-changing events

Pop the earliest timestamp, update time integrals using the old state, process the event, then schedule any successors. In a full one-slot buffer a departure at t=8 and an arrival at t=8 lead to different losses under different tie rules. Specify which rule hardware or measurement implements and test it explicitly.

## 24.6 Choosing and testing the event calendar

A sorted list gives easy inspection but expensive insertion; a binary heap normally gives O(log n) insertion and removal and supports a stable key (time, priority, serial). Bucket calendars can exploit arrival regularity but need care when all events cluster. Check monotone time and no events left beyond a terminating horizon that contaminate counters.

## Practice and answers

**Q.** Occupancy is 2 over [0,3), 6 over [3,4), and 0 over [4,8). What is mean occupancy?  
**A.** (2×3 + 6×1 + 0×4)/8 = 1.5, not the unweighted mean of visited levels.
