# Start here

Ask what the system must do, for how long, and under which conditions. "Still working on the first mission," "working at a sampled moment," and "recovered quickly after disruption" are different targets.

![Three reliability questions branch from a failure event](../diagrams/reliability-questions.svg)

## Choose a reading path

- [Hazard and life distributions](01.md) for nonrepairable components.
- [System structure](02.md) and [repair and availability](03.md) for dependencies and downtime.
- [Maintenance decisions](10.md) for balancing replacement cost and useful operating time.

## Consecutive failure lab

[Python](../examples/runs.py) and [Rust](../examples/runs.rs). Test an independent-component line with exact outcome counts. The dynamic program tracks trailing runs of failures; exhaustive enumeration checks the result. Do not use the independence model when adjacent devices share a physical cause.

## Age replacement lab

[Python](../examples/replacement.py) and [Rust](../examples/replacement.rs). Compare tail-sum and explicit lifetime calculations for cost per operating time. Check what happens when failure and scheduled replacement fall on the same discrete tick.

[Run both labs](../examples/README.md) · [Edition details](references.md) · [Chapter index](../CHAPTERS.md)
