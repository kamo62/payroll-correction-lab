# 10-hour build roadmap

The starter is a runnable offline time-card calculation slice. These bounded items add the requested payroll variations, API adapter, and review.

1. **Time and export rules — 3 hours.** Add multiple breaks, multiple shifts, time-zone-aware timestamps, rounding policy, and export periods.
   - Acceptance: independently calculated fixtures cover daylight-saving boundaries, two breaks, a shift crossing midnight, and rounding at the configured boundary.
2. **Microsoft Graph adapter — 3 hours.** Add read-only v1.0 team schedule timeCards retrieval, permission handling, paging, and normalized nested event parsing.
   - Acceptance: a saved synthetic Graph response maps clock-in, clock-out, and all breaks; pagination and permission errors are tested offline.
3. **Browser correction review — 2 hours.** Present the original timeCard, exported minutes, computed minutes, proposed correction, and closed-export hold.
   - Acceptance: a reviewer can inspect source timestamps and see that +15 remains pending without a write control enabled for a closed export.
4. **Policy and audit checks — 2 hours.** Define correction approval and audit-event contracts.
   - Acceptance: approved and rejected synthetic adjustments preserve original entries and produce deterministic audit output; invalid timestamps fail clearly.

Total planned build work: 10 hours. This roadmap is separate from the working CLI case.
