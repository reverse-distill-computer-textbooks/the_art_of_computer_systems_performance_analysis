# 16. Designing experiments that answer a decision

Treat an experiment as a map from controlled changes to measurements, not as a pile of runs. Decide what result would justify changing the system before committing to a design.

## 16.1 Name the experimental objects

A response is what you record, such as tail latency per run; a factor is what you change, such as queue depth; and a level is a particular setting, such as 16 entries. A treatment is a combination of levels, and a replicate repeats that treatment on an independently rerun experimental unit. Hardware revision can be a block rather than a factor if it is only there to absorb background differences. Record both the raw measurement and the assignment of factor levels.

## 16.2 Design away the usual traps

If all shallow-queue runs occur first and the machine heats up later, queue depth and temperature are confounded. Randomize execution order within comparable blocks, collect independent repetitions, verify invariants, and retain rejected-run reasons. Remeasuring one run ten times quantifies measurement noise, not run-to-run variation. Decide in advance how to handle initialization, timeouts, and missing observations.

## 16.3 Choose an experiment family

Full coverage buys interaction estimates; a smaller design saves time by giving some of them up. Plan run count and interpretation together. Three binary factors need eight distinct settings in a full design, versus four in a half fraction.

### 16.3.1 Change one knob near a reference

Start at a nominated reference, then change one factor at a time. This is cheap for local troubleshooting. It cannot tell whether a knob's effect persists at other settings; the answer may reverse. For three binary factors this uses four runs before replication, unlike the eight-run full design.

### 16.3.2 Cross all planned settings

A factor with three levels and one with four levels yields 12 treatment combinations; three independent replicates require 36 runs. Choose this when interactions are likely and all levels can be crossed. Balance makes simple marginal comparisons interpretable and, for ordinary fixed effects, keeps the associated contrasts orthogonal.

### 16.3.3 Use a designed subset for screening

Instead of selecting a convenient subset, deliberately tie some level columns together. For three binary factors, the restriction C = AB yields four settings and aliases C with AB. This aids screening if interactions are believed small. Add the complementary fraction if that assumption fails.

**Self-check.** Doubling request concurrency cuts latency at low batch size but raises it at high batch size. Is one-at-a-time tuning adequate? **Answer:** No. That reversal is an interaction; cross concurrency with batch size and compare simple effects.