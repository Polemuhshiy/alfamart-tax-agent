# Run and learning contract

## Before each meaningful run
Read current project decisions, open items and recent run records if available. Prefer existing project memory; do not create contradictory parallel truth. Pin scope/input and acceptance. Never store secrets, contact details or sensitive coordinates.

## Report after execution (Bahasa Indonesia)
RUN ID / timestamp WITA / lead and supports / target artifact or exact commit / environment.
Expected versus observed, including exact check counts only when measured.
Verdict per check: PASS / FAIL / BLOCKED / NOT RUN / CONDITIONAL / N/A with reason.
Evidence location, finding, smallest next action and responsible role. Include the ordered next-work plan with statuses selesai / berjalan / antre; do not imply work continues in the background after the turn.
Distinguish source-read/static-check success from behavior, independent review, production and business outcomes.

## Persist learning
Append run, decision and verified lesson to authorized project memory; retain old failures and correct by a new entry. Lesson fields: observation, evidence, scope, proposed rule, counterexample, regression case and outcome. If writing unavailable, mark PERSISTENCE BLOCKED; do not claim remembered automatically.
Apply task-local improvements immediately where authorized. Promote reusable changes only through evolution review. No automatic canonical changes, scheduled background work or learning claims from merely repeating a prompt.

## Portable handoff fields
Use within the existing authorized record, not a new parallel reporting system:
- Task ID, timestamp/timezone, intended benefit and start/finish acceptance.
- Seeds candidate version and source hash/immutable revision when available; do not fabricate missing identifiers.
- Sending host/product, model/provider if known, role, lead/supports; receiving host/role if assigned.
- Project identity, branch/revision or artifact version, environment and accessible artifact/evidence references.
- Scope, authority source, explicit reservations and sensitive material to exclude.
- Expected/observed results; completed, failed, pending and uncertain operations with IDs; note possibly changed state.
- Rollback/recovery and exactly one next useful action with owner.
- Record separate transfer, source-verification, authorization and execution statuses with observed evidence. Sent does not mean accepted; accepted does not mean executed; executed does not mean successful. Use NOT RUN/BLOCKED where appropriate; no automatic shared-memory claim.
The receiver rereads accessible artifacts and current rules, verifies state/version/authority and continues only its authorized part. Do not duplicate completed mutations. If unavailable, mark the specific missing verification BLOCKED and prepare a bounded next step.
