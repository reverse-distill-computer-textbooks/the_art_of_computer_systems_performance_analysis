# Start here

An independent study guide to Raj Jain’s *The Art of Computer Systems Performance Analysis: Techniques for Experimental Design, Measurement, Simulation, and Modeling* ([Wiley 1991 edition](https://www.wiley.com/en-ie/the-art-of-computer-systems-performance-analysis-techniques-for-experimental-design-measurement-simulation-and-modeling-p-9780471503361), ISBN 978-0-471-50336-1). The reader follows the original edition's 36-chapter numbering, checked against the [Wiley edition transcript](https://studylib.net/doc/28441900/raj-k.-jain---the-art-of-computer-systems-performance-ana...). The [author’s short online index](https://www.cse.wustl.edu/~jain/books/perf_toc.htm) repeats two simulation chapters and shifts the queueing chapter labels by two; the edition's own preface and detailed contents do not. Use the [author’s resources](https://www.cse.wustl.edu/~jain/books/perfbook.htm) for errata and lectures.

## Start with the decision

- **Choose a metric that could change your mind.** Specify the workload, system boundary, metric, desired direction, and a decision threshold before looking at the numbers. Distinguish delivered throughput at an acceptable tail from peak throughput in overload.
- **Make repeatability part of the experiment.** Record the design, run order, warm-up, time window, independent experimental unit, and how failed runs are handled. Distinguish correlated requests inside a run from separate randomized trials.
- **Use the cheapest credible model.** Pick measurement, simulation, or an analytic model based on the assumptions and the decision. Check predictions against data outside the calibration region before using an extrapolation to justify a design.

## Factorial contrasts lab

![An interaction plot: prefetch increases latency for a small cache but decreases it for a large cache](images/factorial-interaction.svg)

Suppose both cache size and prefetch policy could change service latency. A balanced 2² experiment runs all four combinations twice. The cell means in the program are 93 (+,+), 109 (−,+), 99 (+,−), 103 (−,−) ms. Prefetch has **zero marginal average effect**, yet cuts latency by 6 ms on the larger cache and adds 6 ms on the smaller cache. Calling it “irrelevant” based on one marginal effect would make the wrong choice at either cache size.

The models code the high level +1 and the low level −1. A cell's bitmask marks its low factors. The sign of a contrast is then (−1) to the power of the number of shared set bits between the cell mask and the contrast mask. The Walsh–Hadamard transform obtains every signed sum without rescanning observations for every contrast; divide by the observation count for the regression coefficients. For a main effect, twice the coefficient gives the high-minus-low difference averaged across other factors. For an interaction, report the relevant conditional differences explicitly to avoid scaling ambiguity. Equal replicates let the saturated model isolate within-cell error (SSE 8 and 4 residual degrees of freedom here). With a single observation per cell there is no pure-error variance estimate. Randomize run order and ensure replication is genuinely independent before attaching inferential meaning.

Both ports compare every coefficient numerator to direct signed groups and within-cell SSE arithmetic to independent pairwise differences across 19,683 small designs. Arithmetic is exact for the supported integer inputs until division for display. A balanced method is not a substitute for regression with missing or unequal cells.

[Python contrasts](examples/factorial.py) · [Rust contrasts](examples/factorial.rs) · [Python enumeration tests](tests/test_factorial.py)

## Batch means lab

Treating every timestamp as an independent replication can make uncertainty look too small. In the demo, each of four synthetic values (8, 12, 10, 14) is repeated four times. The mean stays 11, but the naive independent-observation standard error is 0.577350; averaging into four contiguous batches and treating those means as approximately independent yields 1.290994. Making batches even longer leaves only two, so the estimated standard error can move either way. Do not choose a batch size simply because it gives the interval you want.

Nonoverlapping batches should be long relative to the dependence time but numerous enough to provide stable variance estimates. Do not batch an unremoved warm-up or drift and call it stationarity; repeated independent runs may be preferable. This lab compares estimated standard errors, not confidence interval coverage. Both ports use an independent pairwise variance identity on 2,187 short trace/batch combinations and a separate hand-checkable fixture.

[Python batch means](examples/batch_means.py) · [Rust batch means](examples/batch_means.rs) · [Python reference tests](tests/test_batch_means.py)

## Editions and back matter

The book groups references by part and closes with notation/reference material, appendices and a subject index. This guide's passages, examples and questions are new; use the original for its formula tables, data, and exercises. No published exercise solutions are reprinted. The searchable sidebar and Markdown chapter list are generated from the same chapter order.
