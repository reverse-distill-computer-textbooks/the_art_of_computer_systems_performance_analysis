# 12. Summarizing measurements without erasing their structure

A summary is useful when it preserves what matters for the decision. Report the units, sampling frame and number of independent observations so the summary can be interpreted.

## 12.1 Distinguish a probability model from an empirical sample

A random variable assigns a numeric outcome; probabilities describe its model, while observed frequencies estimate behavior under sampling assumptions. A sample statistic such as mean request time varies across samples. A distribution of individual requests answers a different question from the distribution of a mean over whole runs.

## 12.2 Pick a location summary that answers the question

Mean divides total cost by count; median splits ranks; mode reports the most frequent value or density peak. For 2, 2, 3, 4 and 19 ms, the mean is 6 ms, median 3 ms and observed mode 2 ms. Report which one you mean. For continuous sample data, an empirical modal bin also depends on bin choice.

## 12.3 Choose mean, median or mode according to loss and scale

For expected spend per request, use a mean. For a typical user experience with a long upper tail, median plus tail quantiles tells more than mean alone. For a nominal feature such as preferred device family, mode is legitimate and mean of arbitrary numeric category codes is not. Medians solve a rank or absolute-error question, not an additive resource question.

## 12.4 Avoid averaging averages on unequal bases

If a 10-job batch takes 10 ms/job on average and a 90-job batch takes 2 ms/job, the pooled mean is (10×10 + 90×2)/100 = 2.8 ms/job, not 6 ms. Equal-batch averaging would instead describe a random batch chosen uniformly. Stratify by workload before interpreting aggregate trends that may reflect a change in composition.

## 12.5 Summarize positive multiplicative factors in log space

The geometric mean is exp(mean(log xᵢ)), for positive xᵢ. Gains of 1.5× and 0.8× over equal periods compound to 1.2×; the repeated equivalent factor is √1.2 ≈ 1.095×. Log computation reduces numeric overflow, but the method cannot handle zero or negative factors unchanged.

## 12.6 Use harmonic averaging for fixed-work rates

With equal data amounts at each rate rᵢ, total time is proportional to Σ1/rᵢ. Splitting 240 MB into two halves sent at 20 and 60 MB/s takes 6 + 2 = 8 s, hence effective rate 30 MB/s. If the intervals instead last equal amounts of time, their effective aggregate rate is the arithmetic mean (40 MB/s).

## 12.7 Distinguish a ratio expectation from a ratio of expectations

E[X/Y] generally differs from E[X]/E[Y]. One shard handles 100 jobs with 1 failure and another handles 10 with 2 failures: average shard loss rate is (1% + 20%)/2 = 10.5%, while a uniformly selected job sees 3/110 ≈ 2.73% loss. The pooled rate weights shard percentages by the number exposed. Report zero denominators rather than silently dropping them.

## 12.8 Describe spread rather than guessing it from the center

Use sample variance Σ(xᵢ−x̄)²/(n−1) to estimate variance under IID sampling and take the square root for original units. For 3, 5 and 7 ms, mean 5 ms and sample SD 2 ms. Spread is not the standard error of the mean; under independence, the latter is s/√n. High percentiles and counts help interpret long tails.

## 12.9 Select a dispersion measure compatible with the data

SD measures RMS deviation and is sensitive to extreme observations; IQR describes the middle half, and quantiles reveal the tail explicitly. CV = SD/mean is useful across scales with a meaningful positive mean and ratio units, but unstable near zero. Prefer domain decisions: p99−p50 is meaningful for latency headroom, whereas a signed net error that averages near zero should not be ranked by CV.

## 12.10 Inspect the entire shape before assuming a model

Use a histogram to see modes, an empirical CDF for threshold probabilities, and quantile–quantile comparisons for fitted families. A curved Q–Q plot may indicate mismatched tail behavior, but short plots cannot prove a distribution. A small outlier cluster may reflect a distinct cold-start path; inspect condition labels before fitting one curve to the pooled data.

## Practice and answer

**Q.** Two 30-second intervals deliver at 4 and 16 GB/s. Two transfers of 30 GB deliver at the same rates. Give the aggregate rates.

**A.** The equal-time average is 10 GB/s; equal work gives 60/(30/4 + 30/16) = 6.4 GB/s. The durations, not the mere number of observations, determine the effective rate.
