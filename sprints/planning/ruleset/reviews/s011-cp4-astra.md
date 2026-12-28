CLEAR

**C1 fixed.** `run.rs:143–149` rejects unscheduled jobs before creating any output or ledger entry. The start record includes the complete job and assignment. The regression tests cover all requested cases.

**C2 fixed.** All three public functions carry the requested comment verbatim.

## Correction records

**AGREE WITH CHANGES.** Build them this sprint, before team development begins.

Accept Claude's five points with three qualifications:

- Give every correction its own unique ID. Require it to supersede the current end of its correction chain. Reject competing branches as well as cycles and unknown IDs.
- Determine held-out exposure from the original run's seeds and seed kind, including reproductions. No subsequent correction may remove or reclassify that exposure.
- Validate corrections under the ledger's exclusive lock before appending. A malformed correction must never make an otherwise readable ledger unusable.

Keep the original records and the complete correction history visible. Count only the effective entry in cost totals.

No further ruling from Ken needed.