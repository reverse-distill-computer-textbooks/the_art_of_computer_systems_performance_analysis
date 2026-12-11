# 30. Reading a queue model

A queueing model separates how work arrives from how capacity serves it. Write down what crosses the boundary and what counts as a completion before applying a formula; otherwise “requests per second” may mean attempts at one boundary and accepted calls at another.

## 30.1 Decode the queue specification

In shorthand A/S/m, A identifies interarrival times, S service times, and m the number of servers. M means exponential holding times (Poisson arrivals when the interarrival times are independent exponential); D means deterministic; G means general. Write capacity, source population, and scheduling discipline if they are not at their defaults. For example, our M/M/2/5 label denotes two parallel exponential workers with room for five requests **including** the two in service; there are three waiting positions. A separate queue per worker would not be the same model. The label earns its keep when translating a diagram into assumptions you can test.

## 30.2 Start from conservation

In a lossless queue the population changes only through arrivals and departures: Q(T) − Q(0) = A(T) − D(T). For finite capacity, replace attempted arrivals by admitted ones. A stable work-conserving single server with finite mean service s and accepted rate x has busy fraction xs; in an infinite-buffer single-server model the offered traffic λs must be below one for ordinary steady-state calculations. Finite capacity instead bounds the number of waiting jobs by dropping or blocking work. If attempts are 110/s and 10/s are rejected, a stable queue completes 100/s on average. This check does not require knowing the arrival distribution.

## 30.3 Connect time in the system to occupancy

Little's law L = XW uses the same population, boundary, and averaging regime on all three sides. Think of the area under Q(t): every request contributes the duration of its presence to that area. Divide by the measurement duration and factor the sum into throughput times mean sojourn, handling jobs that straddle the window consistently. If the accepted workload averages 200/s and 30 ms inside a gateway, it contributes an average six resident requests; if its mean wait before a worker is 10 ms, the waiting-only occupancy is two. The law does not identify the wait distribution or p99.

## 30.4 Distinguish the clock from the state process

The time index and state space are separate choices. Queue depth is an integer-valued continuous-time process; the sequence of depths seen at completions is sampled at discrete event indices. A Poisson process counts arrivals, a renewal model has independent interarrival intervals with a general common distribution, and a Markov model makes the present state sufficient to predict the future. When service is not memoryless, queue length alone often is not Markov: two equally full queues with different service already consumed can have different probabilities of finishing next. Include residual work, age, or a service phase when that information is needed.

## Check your understanding

**Q.** Offered rate is 100/s, 5% is rejected, and accepted requests average 20 ms. What population should a consistent resident-job counter show?

**A.** About 1.9 jobs: 95/s × 0.020 s, not two jobs. Rejected attempts never enter this counter.