# 6. Summarize a trace without losing its mechanism

## 6.1 Separate trace, attributes, and synthetic model

A record may contain time, class, size and destination; a model may preserve only class-specific sizes and class transitions. Document which dependencies were intentionally discarded.

## 6.2 Average over the right population

100 jobs at 6 ms and 900 at 2 ms yield an overall mean of 2.4 ms, not 4 ms. Class averages need weights from actual event counts.

## 6.3 Report variation and tails

For 1, 1, 1 and 17 ms, the mean 5 ms is not a typical request. Standard deviation, coefficient of variation for positive means, and quantiles answer different spread questions.

## 6.4 Bin one feature at a time

Specify bin edges, mass versus density, and overflow policy. Bin choices can reveal or obscure a bimodal request-size mix; compare traces with the same bins.

## 6.5 Retain joint demand when it matters

Separate CPU and I/O histograms cannot show whether the same jobs stress both resources. Use a joint histogram or conditional distribution if overlap affects contention.

## 6.6 Find principal variance directions

For two standardized features with correlation 0.9, sum and difference directions have eigenvalues 1.9 and 0.1. The first explains 95% of variance; the second may still predict rare service regressions.

## 6.7 Model event sequences with transitions

Normalize counts of transitions out of each class. A bulk-to-bulk probability of 0.8 implies a mean bulk run of five events in a first-order model; compare actual runs before using it.

## 6.8 Group similar jobs for replay

Choose representatives and weights that preserve outcome-relevant patterns. Validate reconstructed trace performance, not merely geometric closeness of each job to its group.

### 6.8.1 Sample regimes and validate separately

Include rare peak or backup periods and restore their proper sampling weights. Hold out complete time blocks rather than scattering near-duplicate events between training and validation.

### 6.8.2 Use features that explain performance

CPU demand and locality may be useful where app label is not. Duplicate measurements can double-weight a feature; check cluster stability after feature changes.

### 6.8.3 Transform long-tailed variables

Using log₂(bytes) makes 16→32 and 512→1024 equal steps. Give zero-size requests an explicit category or consistent offset policy.

### 6.8.4 Investigate outliers before trimming

A giant request can be a bad record or the valid maintenance job that overwhelms a tail. Look at provenance, report exposure, and retain legitimate rare traffic.

### 6.8.5 Scale variables deliberately

Changing bytes to KiB changes Euclidean geometry unless feature scales follow. Choose scaling according to the dimensions meaningful for the decision.

### 6.8.6 Choose an appropriate distance

Euclidean emphasizes large deviations, Manhattan sums absolute differences, and Hamming counts binary mismatches. Normalize inputs consistently and inspect how choices affect groups.

### 6.8.7 Compare grouping procedures

Centroids work for numeric compact clusters; hierarchical methods show nested structure but depend on linkage. Check stability and performance on unseen blocks.

### 6.8.8 Cut edges in a minimum spanning tree

Points 0, 1, 2 and 10 yield tree edges 1, 1 and 8; removing 8 separates the last point. Chains of intermediate points can hide a meaningful boundary.

### 6.8.9 Interpret weights and representatives

A medoid is a real workload member; a centroid can be infeasible. Show the group’s event count and resource use because 5% of jobs could consume 40% of device time.

### 6.8.10 Test what grouping loses

Feature choices, distances and group counts change results. Validate against independent throughput, delays, and burst patterns, and retain time structure separately if it drives the queue.

## Check your understanding

**Q.** Can marginals replace a joint distribution?

**A.** Only when dependence is irrelevant or negligible for the question. They cannot preserve joint extremes, ordering, or contention correlations.
