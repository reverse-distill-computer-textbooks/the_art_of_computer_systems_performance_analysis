# 31. Solving one service station

Separate the state transition rates from the performance quantities inferred after solving them. The same occupancy state probabilities can yield different waiting-time observables depending on the arrival process and service discipline.

## 31.1 Balance neighboring population states

A birth–death chain changes occupancy by one at a time. With upward rate λₙ and downward rate μₙ from state n, stationarity on an adjacent edge gives pₙλₙ = pₙ₊₁μₙ₊₁. Starting at p₀, multiply rate ratios and then normalize. For λ₀ = 3, λ₁ = 1, μ₁ = 2, μ₂ = 4 and maximum occupancy two, the relative weights are 1, 3/2, 3/8. State two then has probability 3/23. This shortcut applies to the one-dimensional birth–death chain; a batch arrival that jumps several states requires a different balance argument.

## 31.2 One exponential worker and an unlimited buffer

For independent Poisson arrivals and exponential service, constant λ and μ produce pₙ = (1−ρ)ρⁿ, ρ = λ/μ < 1. Then L = ρ/(1−ρ) and W = 1/(μ−λ), including mean service; Wq = W − 1/μ. An image worker of rate 30/s with 24 accepted jobs/s has mean residence about 167 ms despite taking only 33 ms of mean service. The formula helps estimate the cost of operating near capacity; it is not a reason to infer exponential service from the measured mean. At λ ≥ μ the geometric stationary distribution is not normalizable.

## 31.3 Pool several exponential workers

For an M/M/m queue with one line, μₙ = μ min(n,m). Set a = λ/μ and ρ = a/m; the unnormalized probability weights are aⁿ/n! up to n = m and aᵐ/m! × ρⁿ⁻ᵐ above m. The probability an arrival waits equals the stationary probability all workers are busy under Poisson arrivals; then Wq = P(wait)/(mμ−λ). With two workers at 8/s each and λ = 8/s, P(wait) = 1/3 and Wq ≈ 41.7 ms. Two independent 4/s queues feeding 8/s workers each would have Wq = 125 ms. Pooling helps because a waiting job can take the next free worker, not because total service capacity grew.

## 31.4 Stop the chain at a real buffer limit

With total capacity B, keep only weights for n = 0…B and renormalize those. For Poisson attempts, P(block) = p_B and actual throughput is λ(1−p_B). This makes finite stationary occupancy possible even at an offered rate above raw capacity, at the expense of blocking. For λ = μ and one worker with total capacity two, all three states are equally likely; one attempt in three is dropped. Average admitted occupancy is one, so average sojourn for admitted jobs is 3/(2λ). If buffering means “waiting slots” in an implementation, add the workers before setting B.

## 31.5 Change the model when memorylessness fails

M/G/1 with FCFS uses the service second moment: Wq = λ E[S²]/(2(1−ρ)). Two services with identical means but different variance need not yield the same wait. With λ = 8/s and E[S] = 0.1 s, deterministic service produces Wq = 0.2 s, while exponential service doubles that to 0.4 s. If interarrival times also lose memorylessness the formula no longer applies; fit a different model, bound, or simulate. A finite-source model can need state-dependent arrivals because users already waiting cannot generate another outstanding request.

## Check your understanding

**Q.** Doubling the buffer eliminates persistent overload because it reduces drops. True?

**A.** No. It can absorb more bursts, but it cannot raise service capacity. At persistent overload, the extra buffer typically adds waiting before the admitted throughput settles near the same capacity.