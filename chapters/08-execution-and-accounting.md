# 8. Locate program costs and account for resource use

## 8.1 Measure CPU and elapsed behavior separately

A sampled CPU profiler explains where active CPU time went; blocked-time instrumentation explains waits. A job taking 10 s with only 2 CPU seconds may be limited elsewhere.

### 8.1.1 Design for attribution and bounded overhead

Fixed-period sampling can alias workload periods. Vary the phase, verify symbols and optimized call attribution, and compare monitored and unmonitored timings.

## 8.2 Optimize the measured limiting path

Reducing a 40 ms serial component of a 100 ms response to 20 ms gives 1.25× speedup. For concurrent work, the same gain may be invisible if the component is off the critical path.

## 8.3 Use accounting records with explicit semantics

Record job class, boundary times, consumption, outcome and retries. Completion-only logs omit in-flight work and may undercount during an incident.

## 8.4 Align sample windows and available capacity

400 CPU seconds in 100 s across eight always-available cores equals 50% of aggregate capacity. If processor count changed or records span the reporting boundary, adjust exposure.

## 8.5 Answer questions at the right granularity

If 1000 jobs at 0.3 CPU s use 300 s and two at 80 CPU s use 160 s, the first class is the fleet budget target while the second may dominate a person’s delay.

## Check your understanding

**Q.** Elapsed time rose while CPU usage stayed flat. Where should you look?

**A.** Check locks, queues, I/O and throttling, then compare instrumentation coverage across runs.
