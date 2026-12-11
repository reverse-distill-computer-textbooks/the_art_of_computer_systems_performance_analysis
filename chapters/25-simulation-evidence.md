# 25. Turning simulation output into evidence

Check three separate questions: did the code execute the intended model, does the model describe the target system, and is the estimator precise for its stated regime?

## 25.1 Checking the implemented model

Verification compares the executable with the specification. Favor checks of state transitions, time integration, and metrics that can survive independent review, not merely repeat the output used during development.

### 25.1.1 Separating the model into testable pieces

Make arrivals, dispatch, completions and measurement explicit components. Test the collector on a prescribed timeline with no random generator. The fault then has a local witness rather than one aggregate latency discrepancy.

### 25.1.2 Building assertions into the model

After draining a loss queue, verify arrived = completed + rejected; mid-run, add the current population to the right side. Require nonnegative residual work and monotonically nondecreasing event timestamps. Catch double-departure close to the state where it occurs.

### 25.1.3 Stepping through event behavior with a reviewer

Review clock, queue contents, scheduled events and counters with someone who did not write the code. Include ties and edge cases; a transition table of event × state can reveal impossible actions hidden by random inputs.

### 25.1.4 Removing randomness to create an oracle

Use arrivals at 0, 2, 4 and a single FIFO server with fixed service 3. Completions 3, 6 and 9 imply response times 3, 4 and 5. A different run with randomness disabled is useful only if its expected result is derived independently.

### 25.1.5 Checking a smaller special case

Set routing to a single service center and disable priority. Verify against the corresponding queue identity before enabling routing and classes one at a time. A pass for the special case does not guarantee the added branches.

### 25.1.6 Reading a compact event trace

Record timestamp, sequence ID, action, occupancy before/after, and triggering entity. When an identity fails, shrink to the first divergent event. Logging should not change tie order or draw extra random numbers.

### 25.1.7 Inspecting state while a run progresses

An occupancy step plot can expose impossible negative depth or a clock stuck on one instant. Use it diagnostically, not as a statistical test, and keep instrumentation off the modeled timing path.

### 25.1.8 Perturbing an input slightly

For a smooth analytical case, an arrival rate shift from 40/s to 41/s at service rate 100/s has mean response change from 16.67 to 16.95 ms. A jump to 30 ms suggests an issue unless a documented capacity threshold changed. Do not demand smoothness of discrete schedulers at tie boundaries.

### 25.1.9 Taking parameters to known extremes

With no arrivals and an initially empty queue, busy time and completions are zero. Mean response is undefined because there are no observations. At zero buffer capacity, define explicitly whether waiting slots or total system slots are counted.

### 25.1.10 Reconciling different counters

For a drained run, the integral of number in system equals the sum of individual response durations, since each job contributes one unit of occupancy between arrival and departure. For a fixed observation window, include partially observed job intervals on both sides.

### 25.1.11 Varying the pseudorandom starting point

Changing the seed should change the path, but not systematically change the estimated target beyond expected sampling variation. Check stream assignments and record the generator version. A handful of similar outputs is not proof that streams are disjoint.

## 25.2 Checking against the system of interest

Validation is about fitness for a purpose and workload range. A model can be valid for mean throughput under stable load yet fail to predict high percentiles after deployment changes.

### 25.2.1 Using informed expectations

Ask whether trends match mechanisms: adding cache can help a reuse-heavy stream without helping a scan. Convert intuition into a testable expectation before seeing the simulation plot; a violation calls for investigation, not automatic rejection.

### 25.2.2 Comparing with held-out measurements

Fit service times with one workload and compare predicted queueing delay against independently measured load levels, with uncertainty for both. A bottleneck calibrated at 20% utilization may predict well there yet miss the throughput knee.

### 25.2.3 Cross-checking against known results

For a stable M/M/1 with λ=80/s and μ=100/s, stationary mean response is 50 ms. Estimate only after a warmup design, then check that analytic value against replication uncertainty. This validates that scenario only.

## 25.3 Handling initialization bias

Steady-state runs usually start from a tractable but atypical state. An empty system biases early delay down. By contrast, an empty start may be the estimand in an opening-hour study; removing it would then erase the effect sought.

### 25.3.1 Diluting the startup regime

A much longer run can reduce the effect of finite startup history if a stable stationary regime is reachable. Long alone is not sufficient for a persistent backlog, long rare cycles, or an unstable model.

### 25.3.2 Choosing a more representative state

Initialize from a defensible stationary distribution when known. Setting each queue to its mean is not a distribution and can miss routing correlations or residual service-time bias.

### 25.3.3 Truncating near recurring behavior

The range heuristic discards an initial observation if it is a minimum or maximum of the remaining suffix, stopping when the first retained observation lies strictly inside that suffix range. In 0, 2, 7, 6, 8, 7 it drops 0 and 2, then stops at 7. A single noise spike can enlarge the suffix range and stop the rule too early; use it as a heuristic rather than evidence of stationarity.

### 25.3.4 Dropping a planned warmup

Use separate pilot runs to choose a discard duration, then collect fresh production runs with the rule fixed. Discarding the initial 30 min in every 3 h run yields 2.5 h of observations per run; it does not make successive requests independent.

### 25.3.5 Smoothing the across-run trajectory

Align independent replications at time zero, average the response at each time, and smooth the resulting curve to reveal a shared transient. Do not average sites with different time-varying operating conditions and call the result stationary.

### 25.3.6 Inspecting successive batch averages

Plot consecutive time-batch means; persistent early drift suggests startup contamination. Increase batch duration until within-run dependence is manageable, and retain enough batches to estimate variance. Batching does not cure trend or a steadily rising backlog. The [Batch means lab](../start.md#batch-means-lab) compares uncertainty estimates with and without batch aggregation.

## 25.4 Estimating a finite-horizon outcome

A terminating simulation answers a finite experiment such as total late requests in a two-hour maintenance window. Replicate the whole window including initial state, use one output per replication, and use the prescribed stopping rule. Dropping the beginning changes the question.

## 25.5 Choosing a run budget from uncertainty

Pick the metric, replication unit, confidence level, and desired error before production runs. If running until a naive confidence interval first gets narrow, coverage can change; use a planned two-stage design or an uncertainty method justified for sequential looks.

### 25.5.1 Using independent replications

Let Yᵣ be one post-warmup mean per independent run. Estimate the grand mean with mean(Yᵣ) and standard error sY/√r. Replication labels, seeds and start-state generation matter more than the number of events in each log.

### 25.5.2 Estimating variance from long batches

Partition one long stationary run into nonoverlapping equal-duration batches. Treat batch means as approximately independent only if the dependence is weak at that scale. Doubling batch size reduces leakage of correlation into the interval but also halves the number of batches.

### 25.5.3 Restarting at genuine regeneration points

A regeneration point returns the process to a state that erases relevant past dependence, for example a single-server queue empty just after departure with future renewal input reset or memoryless. Estimate a time mean by total reward divided by total cycle time; averaging per-cycle ratios instead overweights short cycles.

## 25.6 Reducing variance without changing the target

For comparing two policies, reuse exogenous random inputs with one stream per input type and analyze paired differences. If both estimates have variance 9 and covariance 7, the paired difference has variance 4 instead of the independent 18. If covariance is negative, the strategy can backfire. Antithetic pairs and control variates likewise need a justified dependence or known expectation.

## Practice and answers

**Q.** A long run shows narrow error bars formed from 50,000 sequential request latencies, but independent runs disagree strongly. Is this proof that the model is invalid?  
**A.** No. First fix inference: correlated responses do not supply 50,000 independent observations. Then separately check whether a well-estimated output agrees with independent real-system data.
