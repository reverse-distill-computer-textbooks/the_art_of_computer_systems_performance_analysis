# 34. Solve means without enumerating every state

Pick the load model before picking the solver. In an open model the outside arrival rate is imposed; in a closed model the population is imposed and the cycle throughput is an output.

## 34.1 Compute open-network response from the traffic equations

Solve the mean traffic and use the correct per-center occupancy formula. In an open Jackson network with single-server stations, external completion throughput X and visit demands Dᵢ imply Uᵢ = XDᵢ. The per-cycle contribution to response is Dᵢ/(1−Uᵢ); this already includes all visits to center i. Suppose a request visits CPU and disk once, demands 4 ms and 6 ms, and arrives at 100/s. Utilizations are 0.4 and 0.6, and mean cycle response is 4/0.6 + 6/0.4 ≈ 21.67 ms. If one required node reaches utilization one, the lossless stationary open model no longer predicts finite equilibrium waiting there.

## 34.2 Walk the closed network up by population

For a single-class closed product-form model with load-independent single servers, an arriving customer at population n sees the station's mean Lᵢ(n−1) for a population with one fewer customer. In per-cycle units calculate Rᵢ(n) = Dᵢ[1+Lᵢ(n−1)], then X(n) = n/[Z+ΣᵢRᵢ(n)] and Lᵢ(n) = X(n)Rᵢ(n). Start with Lᵢ(0) = 0; a delay center contributes Z and does not inflate it via waiting. For demands 20 and 10 ms and think time 70 ms, X(1) = 10/s and L(1) = (0.2, 0.1). With two customers, R₂clients = 24 + 11 = 35 ms and X(2) ≈ 19.05/s. This recurrence is exact under its assumptions, not an adjustment that can be applied to any network just because it is closed.

## 34.3 Replace population recursion by an iterative estimate

A simple approximate MVA substitutes Lᵢ(n−1) ≈ [(n−1)/n]Lᵢ(n) and solves the resulting fixed-point equations. It treats adding one customer as changing each center's mean count proportionally, which can be inaccurate when the bottleneck fills disproportionately. For the two-client case in §34.2, initialize estimated occupancies to 0.2 and 0.1. One pass predicts residence contributions 22 and 10.5 ms and cycle throughput ≈ 19.51/s; that is an iterate, not the converged answer. Check the residual, cap iteration, then compare an approximation with exact MVA on small models or around changes of bottleneck. Approximation has more payoff when multiple classes make the exact population-vector table too large.

## 34.4 Bound performance before solving exactly

For the usual single-class product-form model with constant-capacity single servers and think time Z, let D be total demand, Dmax the largest demand, and Davg the arithmetic mean across the service centers. The queueing increment in response at population n is ΣᵢDᵢLᵢ(n−1). Mean queue lengths and demands are similarly ordered here, so the increment lies between Davg·Q and Dmax·Q, where Q is the total mean population at the service centers in the (n−1)-customer system. Use operational throughput bounds at n−1 to bound Q = n−1 − ZX(n−1), then convert response bounds to throughput bounds via the interactive law; also enforce X ≤ 1/Dmax. In the model of §34.2 at n = 2, Q = 0.3 exactly. The resulting response interval is 30 + 15×0.3 to 30 + 20×0.3 ms, or 34.5–36 ms. The exact 35 ms fits. A target outside an interval can decide a design question without solving every occupancy; a target inside cannot. See [Jain’s worked course notes](https://www.cs.wustl.edu/~jain/cse567-15/ftp/k_34mva.pdf#page=31) for the bounds and their assumptions.

## Check your understanding

**Q.** Why not plug Lᵢ(n) directly into exact MVA?

**A.** The observed system after removing the tagged arriving customer has n−1 customers. Using Lᵢ(n) can make the tagged customer wait for itself and changes the calculation.