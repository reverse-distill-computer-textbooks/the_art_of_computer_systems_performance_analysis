# 4. Know what each benchmark actually exercises

## 4.1 One instruction, two different questions

A dependent addition chain probes result latency; independent accumulators probe issue throughput. Verify optimized code retains the work and subtract or bound setup overhead.

## 4.2 Approximate with weighted instruction mixes

A 60% share of one-cycle instructions and 40% of three-cycle instructions suggests 1.8 cycles/instruction only in a serial cost model. Latency overlap and cache misses can invalidate the estimate.

## 4.3 Exercise an isolated inner loop

A stencil on 32 KiB and the same stencil on 64 MiB may exercise different memory layers. Measure its share of application cost before extrapolating a kernel-only speedup.

## 4.4 Control an artificial operation mixture

A synthetic program varies CPU, memory and I/O intensity deliberately. Validate that omitted burst and cross-feature correlations are not the drivers of the real metric.

## 4.5 Use real programs with useful inputs

Application suites retain interactions. Specify versions, input scale and correctness checks; small warm-cache fixtures cannot stand in for disk-limited deployments.

## 4.6 Read classic benchmark results in context

Historic tests emphasize distinct mechanisms. Use complementary tests and inspect individual results, not just an aggregate score.

### 4.6.1 Prime-marking loops

A sieve exercises repeated strided writes. An array larger than cache changes its working-set behavior without changing the mathematical operation.

### 4.6.2 A nested recursive workload

Small Ackermann arguments stress call and stack management. An iterative equivalent measures a different path; include stack exhaustion in outcome reporting.

### 4.6.3 A synthetic numerical mix

Whetstone uses a specified combination of numerics and control. Report compiler options and source conventions before comparing scores.

### 4.6.4 A dense linear solve

LINPACK-style solves emphasize dense arithmetic, tiling and library quality. Publish problem size, precision and residual; sparse workloads have different data movement.

### 4.6.5 A synthetic integer/control mix

Dhrystone has nonfloating operations and control or procedure work. Compiler transformations make an unqualified rate ambiguous and portability does not imply representativeness.

### 4.6.6 Several numerical kernels

Livermore loops expose sensitivity to loop structure. Use per-loop results to detect speedups on regular loops that mask regressions on irregular access.

### 4.6.7 An account-update transaction mix

Debit/credit testing requires useful, correct commits. If one system acknowledges before durable storage and the other after, the rates measure different work.

### 4.6.8 Standardized application suites

SPEC families improve reproducibility through shared rules and input conventions. Check release, compiler, metric and component scores before applying a result to your problem.

## Check your understanding

**Q.** A loop sped up 4× but consumed 20% of serial execution. What is the best elapsed speedup if nothing else changes?

**A.** 1/(0.8+0.2/4) ≈ 1.18×.
