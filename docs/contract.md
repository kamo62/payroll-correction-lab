# Case contract

## Scope

This starter reads one synthetic Microsoft Graph v1.0 timeCard projection and one local closed payroll-export record. It calculates elapsed minutes across midnight, subtracts one break, and compares the result to the exported minutes. A correction is proposed for review and held because the export is closed.

## Input and documented fields

time_cards.csv flattens documented Microsoft Graph properties:

- id and userId identify the timeCard and its user.
- state is clockedOut for this closed example.
- clockInEvent.dateTime and clockOutEvent.dateTime are projected from nested timeCardEvent values.
- breaks.start.dateTime and breaks.end.dateTime are projected from one nested break.
- The properties are documented on the Microsoft Graph v1.0 timeCard resource.

The synthetic timeCard runs from 22:00 to 06:00 with a 30-minute break: 480 - 30 = 450 minutes.

## Illustrative fields

closed_payroll_export.csv is local teaching data. exportId, state=closed, and illustrativeExportedMinutes=435 are not Graph timeCard properties. The proposed adjustment is +15 minutes. It is held for review; this CLI does not change Graph, open a payroll system, or write an export.

## Offline fixture shape and limits

These are compact, flat CSV projections, not raw Microsoft Graph JSON bodies. The dotted column names represent paths through nested Graph objects. The standard-library time calculation reads local HH:MM values from the matching +02:00 timestamps in this fixture. It supports a shift shorter than 24 hours with a single break and does not generalise time-zone transitions or multiple breaks yet. All identifiers are synthetic; no employee names or real payroll data are included.

## Acceptance contract

- Running cargo run --offline --locked reads the checked-in fixtures and prints expected/output.txt.
- Running cargo test --offline --locked exercises that same fixture-loading path and asserts the exact output.
- A cross-midnight shift ending earlier on the clock is treated as ending on the following day.
- Break minutes are subtracted once from elapsed minutes.
- A closed export produces a proposed correction marked HELD; no write is attempted.

## Offline adapter contract

Capture the JSON returned by GET `/v1.0/teams/{teamsId}/schedule/timeCards`. In a live tenant the least-privileged Graph permission for this read is `Schedule.Read.All`. An offline adapter reads the `value` collection and uses the stored continuation corresponding to `@odata.nextLink` to find the next fixture file. Keep the team ID, response status and request window with the export. A denied read or missing continuation cannot become an empty successful result.

Group cards by time-card identity, with the team ID kept as provenance. Keep full offset-aware timestamps and all break events in the imported form. Match a card to a closed payroll row through an approved employee mapping and its pay period. The supplied CSVs give a known normalisation target for a single cross-midnight shift.

## Official references

- Microsoft Graph v1.0 list timeCards: https://learn.microsoft.com/en-us/graph/api/schedule-list-timecards?view=graph-rest-1.0
- Microsoft Graph v1.0 timeCard schema: https://learn.microsoft.com/en-us/graph/api/resources/timecard?view=graph-rest-1.0
