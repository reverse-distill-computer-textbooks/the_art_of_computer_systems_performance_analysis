# 3. Match techniques and measures to the decision

## 3.1 Choose an observation or model

Observe a running implementation, simulate a hypothetical design, or use analytical bounds for an interpretable check. Use measurement to validate whether the model’s traffic and service assumptions are plausible.

## 3.2 Describe outcomes before metrics

Distinguish correct completion, incorrect completion, and no completion. Report latency conditional on success alongside success rate; counting retries as output overstates meaningful throughput.

## 3.3 Keep common measures distinct

560 completed batches in 8 s means 70 batches/s. Disk busy time of 3.2 s over that window means utilization 40%. Neither implies a latency percentile or the ability to sustain more load.

## 3.4 State what direction is desirable

Throughput is typically higher-is-better, error rate lower-is-better, and an occupancy target may penalize deviation both ways. Do not directly average milliseconds and requests/s.

## 3.5 Specify an acceptance test

Replace ‘responsive’ with a p99 latency limit at a declared offered load, workload mix, and minimum success rate. Document timeouts, warm-up and how uncertainty across runs is reported.

## Check your understanding

**Q.** Why report offered load as well as goodput?

**A.** A saturated service can finish fewer jobs as offered work rises. Goodput alone does not reveal the lost or deferred demand.
