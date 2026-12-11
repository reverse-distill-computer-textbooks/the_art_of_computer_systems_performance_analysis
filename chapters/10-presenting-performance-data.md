# 10. Making performance charts answer a question

The visual encoding should fit the decision. Show variability, workload, and units explicitly; a technically correct mark can still encourage a false comparison.

## 10.1 Match marks to variable types

A configuration name is nominal; risk tier is ordered; latency and throughput are quantitative. For measured latency versus load, use a scatter or line chart on a quantitative axis. A line across alphabetically arranged CPU names implies an ordering that does not exist; use labeled dots instead. Distinguish measured points from model curves.

## 10.2 Design for a comparison someone can reproduce

Label units, experiment conditions, and reference lines; identify whether error bars are percentiles, variation across runs, or confidence intervals for an estimate. Align scales for comparable panels. For capacity, show throughput and latency against offered load with the same horizontal scale and mark the objective crossing; this is more interpretable than mixing different units on one unlabeled scale.

## 10.3 Look for chart construction errors before reading the result

An unmarked axis break, inconsistent intervals, smoothed interpolation and dense legends can hide how much data was observed. A bar chart starting at 98 ms makes 100 and 103 ms appear as lengths 2 and 5; bar lengths no longer represent the raw ratio. For small differences, a clearly labeled dot plot with uncertainty can show the gap without misleading length encoding.

## 10.4 Resist misleading pictograms and scales

Doubling an icon's width and height makes its area four times larger; an extra perspective dimension further exaggerates apparent size. Show comparable values as positions or simple lengths instead. A log axis is useful for proportional changes across several orders of magnitude if it is explicit and zero is not plotted as a regular point.

## 10.5 Read overlap and serialization from a timeline

A Gantt-style chart displays start and finish intervals on a common time axis. If preparation occupies [0,3] ms and disk work [1,6] ms, their summed activity is 8 ms and system elapsed time is 6 ms. Timelines make overlap, idle gaps, dependencies and critical-path opportunities visible; for long workloads use aggregated views plus a representative zoom.

## 10.6 Compare a profile on radial axes with caution

Kiviat or radar plots place normalized metrics on spokes. They help a trained reader identify a qualitative pattern in fixed-order periodic reports, not estimate small differences. Use one scale convention per metric across all configurations and make clear which direction is desirable. Polygon size depends on adjacent metrics, so it is not a trustworthy scalar score.

### 10.6.1 Interpret shape relative to the axis design

Alternating desirable high values with desirable low values can make a typical favorable shape look like a star rather than a large disk. Reordering axes can change a star into a very different polygon without changing any measured value. Explicitly annotate goals or convert metrics to a consistent desirable direction, and use aligned bars for numerical ranking.

### 10.6.2 Adapt a radial profile without mixing meanings

For an accelerator board, spokes could compare achieved bandwidth, power, p99 latency and host CPU load against budget. A power observation of 180 W against a 200 W cap and bandwidth of 180 GB/s against a 200 GB/s minimum have equal raw ratios of 0.9, yet one passes and the other fails. Normalize against a meaningful reference and keep a table of underlying values.

## 10.7 Flag departures from a historical operating baseline

A Schumacher-style chart can show a table or banded collection of standardized readings. With historical mean 120 jobs/s and SD 8 jobs/s, 136 jobs/s is 2 SD above baseline. A flag prompts investigation, not an automatic proof of a regression; seasonality, changing mix, and dozens of simultaneous comparisons produce flags even when nothing broke.

## 10.8 Explain the tradeoff before handing over one chart

A presenter can choose which system, workload or period to emphasize; a decision maker can also favor a chart that confirms expectations. Provide the full comparison matrix, a sensitivity view, provenance and a concise decision rule. If system A wins on median but fails p99, show both under identical loads instead of letting preferred plots determine the answer.

## Practice and answer

**Q.** Which visualization reveals whether an optimization overlapped stages or simply sped them up?

**A.** Compare event timelines with the same clock origin and stage labels. A throughput chart shows the outcome, but it does not show whether two stages now execute concurrently.
