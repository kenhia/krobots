REVISE

**D1 — blocking. `ledger.rs:729–780,1093–1102`.** Cross-ledger exposure makes totals depend on ledger order. Read the reproduction first and its removal can stand. Read its held-out parent first and that removal is refused.

Resolve exposure across all supplied ledgers before evaluating corrections. At correction time, treat an unresolved reproduction parent conservatively and permit cost changes only. Test both ledger orders for identical totals and correction decisions.

**D2 — blocking. `ledger.rs:665–675,736,529–534`.** A cost correction during a held-out run freezes its then-current work figures. A subsequent end record updates the original, but the replacement still supplies the earlier counts. This violates the cost-only rule.

For exposed runs, apply corrected cost fields over the latest original work figures. Test a cost correction between progress and completion.

**D3 — should-fix. `ledger.rs:626–630`, `run.rs:439–442`.** The import command requires a reproduction parent, but the ledger reader accepts an imported reproduction without one. Enforce the requirement in both places and test it.

The remaining agreed rules are implemented and tested, including chain integrity, locked validation, replacement and removal, audit history and author counts. All eight ledger unit tests passed.

## Rulings

- **Bad lines:** Agree with visible skipping and fatal cross-ledger duplicate IDs.
- **Creating exposure by correction:** Agree with refusal.
- **Import exposure:** Agree, subject to D1 and D3.
- **Work after correction:** Agree for ordinary runs. D2 governs exposed runs.
- **Corrected figures:** Agree with excluding them from the load estimate. Attribution-only corrections retain measured costs.

**The real correction is right.** The original schedule played 192 segments against the intended parent's 96. Reclassifying it as development, clearing the parent and retaining all 903,699 ticks and measured costs is correct. The published totals reproduce exactly.

No Ken ruling needed.