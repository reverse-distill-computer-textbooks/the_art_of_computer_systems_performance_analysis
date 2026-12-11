# 23. Full factorials with more factors and levels

General factorial analysis separates the effect of each factor and their interactions without requiring every factor to have exactly two levels. The combinatorial cost is a reason to be selective, not a reason to ignore likely interactions.

## 23.1 Specify a model for the crossed treatments

For three factors use an intercept, three main effects, three pairwise interactions, the three-way term, and residual variation. With levels 2, 3 and 4 and r = 3 independent replicates, there are 24 cells and 72 observations. Ask whether all settings are valid and whether costly factors need a block or a split-plot design rather than full randomization.

## 23.2 Build effects using marginal means

A term for a subset of factors is the corresponding marginal mean after subtracting all lower-order terms in that subset. For A×C in the 2×3×4 grid use ȳₐ·꜀ − ȳₐ·· − ȳ··꜀ + ȳ··· and multiply the squared coefficient sum by 3r for its SS. Its df is (2−1)(4−1) = 3; the full model has 23 corrected model df and 48 pure-error df. The A×C average may conceal a three-way interaction if its pattern changes across B.

## 23.3 Use informal screens to find where to investigate

When runs are too scarce for a well-powered formal model, quick views can suggest which patterns justify replication. Informal screens are evidence about these measurements, not tests that control false alarms.

### 23.3.1 Inspect the treatment-response pattern

Arrange the table to see whether favorable outcomes recur at the same factor level. Before comparing rows, check that run order, warm-up, and all intended combinations have been respected. If the best observed throughput always occurs on the second host, inspect whether all workloads use both hosts before blaming the hardware.

### 23.3.2 Compare levels in sorted outcomes

Rank settings by response and inspect which levels recur near the top or bottom. Ranks are useful when only ordinal comparisons are defensible, but they discard magnitude. Four winning runs may represent a 1% consistency advantage or a single operating regime; return to the underlying measurements and inspect tie handling.

### 23.3.3 Screen with ranges of level averages

Calculate the maximum minus the minimum marginal mean for each factor and compare in the original response units. If three buffer levels average 103, 110 and 108 operations per second, the range is 7. More tested levels and larger noise can inflate the apparent range; it cannot substitute for resolving interactions, uncertainty, or the operating cost of choosing a setting.

**Self-check.** A change has zero marginal effect but flips from +5 at one workload to −5 at another. What analysis catches this? **Answer:** Compare the simple effects and include their interaction. Ranking by marginal range alone can miss it.