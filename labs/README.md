# Value of a noisy report

A greenhouse operator can either leave a vent alone or close it before a cold spell. Leaving it open costs 8 units in cold conditions and nothing otherwise. Closing costs 3 units regardless of weather. An optional report arrives before the decision and may be noisy. The model uses quarters for each probability, so all joint weights have denominator 16. Values returned are expected utility numerators; utilities are negative costs.

Without the report, maximize after summing across both possible signals. With a report, choose the best action separately for each signal, then sum the weighted branch values and subtract the report fee. A zero-weight branch is harmless: no conditional division is needed. The fee is paid whenever ordering the report; compare the resulting net value against the no-report baseline before ordering. If the report were received after acting, the two branches could not use different actions.

```sh
python3 labs/decision_information.py
python3 labs/decision_information.py --test
rustc --edition=2021 -D warnings labs/decision_information.rs -o /tmp/decision_information
/tmp/decision_information
/tmp/decision_information --test
```

Tests check 375 parameter tuples against an independent exhaustive policy search, including zero-probability reports and uninformative signals.
