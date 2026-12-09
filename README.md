# Payroll Correction Lab

A small offline Rust CLI that calculates one Microsoft Graph timeCard and compares its net duration with a closed payroll export. The synthetic cross-midnight shift runs 22:00–06:00, has a 30-minute break, and yields 450 worked minutes. A closed export at 435 minutes leaves a proposed +15-minute correction on hold.

## Run

From this directory:

    cargo run --offline --locked
    cargo test --offline --locked

The CLI reads the checked-in files under fixtures/. It makes no network calls and uses only the Rust standard library. The fixture reader intentionally supports a small unquoted CSV subset.

## Case and contract

- Contract and field boundaries: docs/contract.md
- Build roadmap: docs/roadmap.md
- Fixtures: fixtures/time_cards.csv and fixtures/closed_payroll_export.csv
- Exact output: expected/output.txt

The closed export and its state are illustrative local data. The CLI proposes a correction but does not reopen or write to payroll.

## Official API references

- [Microsoft Graph v1.0 List timeCards](https://learn.microsoft.com/en-us/graph/api/schedule-list-timecards?view=graph-rest-1.0)
- [Microsoft Graph v1.0 timeCard resource](https://learn.microsoft.com/en-us/graph/api/resources/timecard?view=graph-rest-1.0)
