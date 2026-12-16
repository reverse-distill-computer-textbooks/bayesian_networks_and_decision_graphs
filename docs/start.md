# Start here

A Bayesian network helps you compute what to believe after observing evidence. A decision graph adds what you can do, what you will know when you act, and what the outcomes are worth. A signal can improve a forecast without changing an action; an influence diagram makes this difference explicit.

![A hidden equipment state generates a report; the report is seen before the action, and the action and state determine utility.](../assets/influence.svg)

## Decision information lab

Compare one action selected before any report with a policy allowed to adapt to a noisy report. With the report, choose the best action separately for each report value, then average the results. Without it, first average over unknown outcomes and then choose one action. This **information order** changes the optimization, and the report is worth buying only if its gross value exceeds its price.

[Python implementation](../labs/decision_information.py) · [Rust implementation](../labs/decision_information.rs) · [Run instructions](../labs/README.md)

## Reading path

The first four chapters motivate the graph, model construction, gradual learning and decisions. The last three make computations reproducible: compile a graph for belief updates, analyze evidence and explanations, then solve influence diagrams by respecting the information available to each decision.

[Publisher’s first-edition contents](https://link.springer.com/content/pdf/bfm:978-1-4757-3502-4/1)
