CLEAR

- **D1 fixed.** `ledger.rs:625–705,849–881`. Exposure is resolved across all supplied ledgers before corrections are applied. Unresolved parents permit cost changes only.
- **D2 fixed.** `ledger.rs:469–482,870–877`. Corrected costs overlay the latest original work figures.
- **D3 fixed.** `ledger.rs:429–435`. Imported reproductions without parents are rejected.
- **Attribution-only corrections confirmed.** `ledger.rs:587–593`. Measured costs remain eligible for the load estimate.

All 12 ledger tests passed independently. Published totals reproduce exactly.

The skipped-line diagnostic numbering is acceptable. It identifies the supplied files without affecting accounting or correction decisions.

No remaining findings. Sprint 011 may ship.