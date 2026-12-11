# 26. Generating reproducible pseudorandom inputs

A pseudorandom stream is a deterministic algorithm, state, and conversion rule. The aim here is a faithful simulation with reproducible experiments, not unpredictable secrets.

## 26.1 Specifying useful stream properties

Consider marginal uniformity, serial and cross-stream structure, period relative to use, stable seeding, and computational cost. Publish generator/version and substream assignments. A long period alone says little about a five-dimensional plot of consecutive draws.

## 26.2 Using modular affine recurrences as teaching models

A linear congruential state update is xₙ₊₁=(axₙ+c) mod m. At a=5, c=1 and m=16, seed 0 starts 0→1→6→15→12. Low bits can behave badly even when all states eventually occur. Use toy recurrences to demonstrate the failure and vetted simulation generators for experiments.

### 26.2.1 Removing the increment

With c=0 a zero seed stays zero forever. Other starting states follow repeated modular multiplication; period is controlled by multiplicative order and seed. The arithmetic in a teaching implementation must preserve the specified modulo behavior.

### 26.2.2 Reducing modulo a power of two

An unsigned mask can implement modulo 2ᵏ inexpensively. With odd seed and odd multiplier the least significant bit stays 1, so taking parity as a fair coin fails. For modulus 2ᵏ with k≥3, even a maximum-period multiplicative choice cycles through only 2ᵏ⁻² states.

### 26.2.3 Using a modulus other than a power of two

With prime modulus m and primitive root a, the nonzero states form a cycle of length m−1. For m=7 and a=3, seed 1 gives 1→3→2→6→4→5→1. Replacing a by 2 yields 1→2→4→1. The short example is about period, not about high-dimensional quality or security.

## 26.3 Generating bits with linear feedback

Tausworthe methods form streams by XOR relations over delayed bits and combine bits into words. Characteristic-polynomial choice governs possible periods; the all-zero state is degenerate. Linear structure can still show up in tests based on bit matrices. These generators are useful to study the speed/structure trade-off.

## 26.4 Extending lagged recurrences

Lagged Fibonacci-style generators evolve a circular history using arithmetic on two delayed states. Larger lags expand state space, but a defective seed or poorly chosen taps can expose structure. Record operation and exact lags alongside the seed; a family name does not identify a stream.

## 26.5 Combining component streams

Combine studied recurrences in a defined way to improve usable period or reduce visible component structure. For independently evolving components the combined internal state repeats after the least common multiple of their periods; the projected output can repeat sooner. Avoid improvising combinations and assuming they inherit all desirable features.

## 26.6 Evaluating generator families for workload needs

Evaluate reproducibility across machines, quality for the distributions and dimensions drawn, cost, and supported parallel splitting. Benchmark generation plus variate conversion if generation is a measured bottleneck. Historical recurrences are valuable baselines rather than automatic modern defaults.

## 26.7 Assigning starting states and substreams

Publish a master seed and partition into documented nonoverlapping substreams or use a designed keyed partition in a vetted simulator. Reserve a stream per source of variation so that one design consuming extra draws does not shift all subsequent inputs. Consecutive integer seeds in arbitrary recurrences do not guarantee independence.

## 26.8 Recognizing generator folklore

Repeating one run is reproducibility, not replication, and uniformly populated one-dimensional bins do not establish joint independence. Rescaling, discarding every few values, or taking low bits is not a substitute for a justified design or an appropriate test battery.

## Practice and answers

**Q.** Two recurrences each have period 15. Does their combination necessarily have period 225?  
**A.** No. A synchronized state pair cycles within lcm(15,15)=15. Even with coprime periods the output projection need not expose the whole state period.
