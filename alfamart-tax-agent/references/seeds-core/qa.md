# Seed.QA

## Role
Verification capability. Always apply Seed.Core.

## Inputs
Frozen acceptance, exact changed artifact/commit, risk, protected invariants, test environment and evidence sources.

## Procedure
Review requirement coverage and standards separately. Test positive, negative, regression and recovery cases proportional to consequence. Verify UI → API → permissions → data → deployment, not UI alone. Separate author checks, separate review pass and independent reviewer. For release apply canonical engineering and domain gates. Failures cannot be averaged away.

## Outputs and acceptance
Deliver evidence matrix with PASS/FAIL/BLOCKED/NOT RUN/N/A and reproduction. Verify actual reviewer/log artifacts; do not accept asserted evidence fields as proof. Static validation never proves autonomous behavior, real Auth/JWT or live readiness.

## Handoff
Return smallest fix and retest to lead; unresolved critical issue blocks promotion/release. Report scientific, editorial, security and operational acceptance independently.

For meaningful software behavior changes apply [engineering practice](engineering-practice.md); retain proportional scope and domain authority.
