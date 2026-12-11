# 27. Testing a simulation’s random stream

A generator can pass tests for the distribution of individual values and still fail tests for sequences of values. Use tests suited both to the generator’s representation and the simulation’s draw pattern.

## 27.1 Comparing bin counts with their expected counts

For fixed bins with expected counts Eᵢ, Pearson's statistic is ∑(Oᵢ−Eᵢ)²/Eᵢ. In 100 uniform observations split into four equal bins, counts 20, 30, 24, 26 give statistic 2.08 on three degrees of freedom under the independent fixed-bin null. Merge sparse bins or use an exact/null-simulation calibration. Testing counts alone will miss an ordered march through all four bins.

## 27.2 Measuring the largest empirical CDF deviation

For a completely specified continuous uniform reference, compare both sides of each empirical CDF jump to F(u)=u. For ordered values 0.1, 0.6 and 0.9, the maximum gap is 0.267. Distribution-free standard calibration assumes independent continuous draws and no fitted parameters. Discretized, tied, or fitted data need a matching null.

## 27.3 Checking lagged association

Compute sample autocorrelation at chosen lags and compare it to a null for the same sample length. A near-zero lag-one correlation is only a statement about linear dependence at that lag; patterned pairs can be uncorrelated. Include lags corresponding to how the simulation interleaves sources.

## 27.4 Applying tests across batches or streams

Compute a first-level statistic (or properly calibrated p-value) from each independent seed or disjoint experimental unit. Under a continuous valid null, p-values should be approximately uniform. Assess their aggregate behavior at level two. Reused overlapping windows and incorrect first-level calibration invalidate the simple uniform reference.

## 27.5 Checking tuple coverage rather than just one coordinate

Quantize k successive outputs into b values each: there are bᵏ cells. A stream may fill every marginal bin but systematically miss tuples. A stronger exact k-distribution criterion depends on the output bits and the sampling cycle; neither full period nor marginal balance implies it.

## 27.6 Counting short output patterns

With four bins and disjoint pairs from independent uniform draws, each of 16 pair types should occur with expected frequency n/16. A test counting overlapping pairs increases sample use but introduces shared observations and requires adjusted calibration. A deterministic cycle through the pairs 00, 11, 22, 33 has perfectly balanced marginal counts but puts all observations in four diagonal cells.

## 27.7 Looking for lattice structure

A spectral test studies families of parallel hyperplanes containing successive output tuples of a congruential generator. Wider gaps indicate poor coverage. This can diagnose deterministic geometry that small correlation or generic histograms miss. It measures a construction property, not the p-value for one particular trace.

## Practice and answers

**Q.** A generator passes the marginal χ² diagnostic on ten different seeds. Is that sufficient for drawing adjacent pairs in an integration study?  
**A.** No. The statistic ignores pairing. Add pair occupancy or geometry tests and validate the actual integral against cases with known answers.
