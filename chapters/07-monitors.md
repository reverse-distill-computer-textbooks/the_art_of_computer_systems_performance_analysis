# 7. Observe the system without changing the answer

## 7.1 Name events and observation methods

Tracing records selected occurrences, sampling inspects state at selected instants, and counters summarize events. A snapshot series is not automatically a record of exact event order.

## 7.2 Classify monitoring by its mechanism

Distinguish event-driven versus periodic observation and hardware, software, or hybrid implementation. A periodic profiler estimates exposure; a transaction trace measures selected boundary transitions.

## 7.3 Add software probes where semantics matter

A software probe can know which request, phase or outcome it sees. At 100,000 events/s and 96 bytes/event expect 9.6 MB/s before framing.

### 7.3.1 Budget perturbation and loss

Specify filter, buffer overflow and timebase. If 7% of events are discarded when buffers fill at peak, the observations are not missing at random. Count drops and measure overhead.

## 7.4 Capture events at the hardware boundary

Hardware counters reveal cycles and microarchitectural events without inserting a full software record for each. Read scope, overflow, multiplexing, and definition before interpretation.

## 7.5 Combine complementary views

Software supplies context; hardware counts lower-level occurrences. Align time and scope before comparing; a global miss counter cannot identify which request caused a miss.

## 7.6 Bridge firmware, hardware, and software

Device firmware can timestamp service; software can join the result to a job ID. Calibration across clock domains establishes the uncertainty of the timing difference.

## 7.7 Monitor distributed requests end to end

Carry correlation IDs and causal parenting. Host clocks and transport make a collection timestamp different from event time; retries complicate attribution.

### 7.7.1 Observe locally with known coverage

Use semantic event boundaries and report missing spans. Misaligned clocks may invalidate cross-host submillisecond differences even when every trace has an identifier.

### 7.7.2 Collect with loss and time metadata

Batch transport while retaining source timestamps, host identifiers and drop counters. A collector timestamp is contaminated by batching and queueing delays.

### 7.7.3 Aggregate with correct denominators

100 requests averaging 2 ms and 900 averaging 8 ms together average 7.4 ms. Quantiles require underlying observations or mergeable distribution summaries, not local p99 averages.

### 7.7.4 Show comparable windows

Align intervals and units, mark rollouts and changes in replica count, and offer per-node breakdown. Global means may hide an overloaded partition.

### 7.7.5 Check rival explanations

Rising depth and latency fit congestion, but can come from slower service or arriving bursts. Inspect service time and completions, then test the proposed cause.

### 7.7.6 Operate the console as part of the system

Expose monitor health, configuration, and controlled adjustment of sampling. Log changes: turning on ten times the traces can itself produce a different bottleneck.

## Check your understanding

**Q.** Why can tracing hide the worst incident?

**A.** Buffers or transport may drop events preferentially at peak load. The monitor’s coverage statistics are part of the result.
