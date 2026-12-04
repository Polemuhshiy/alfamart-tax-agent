# Reality audit and learned routing — RC2

## Before consequential platform work
Read current AGENTS/README and decision ledger, recent runs, open items and applicable PRs. Compare document time, exact source/PR head, environment and authority. A later applicable owner decision supersedes an earlier working default; an assistant-authored ledger is a lead to authority, not permission for unrelated or separately reserved actions. Current user instructions take precedence. Do not ask again when existing authorization is sufficient. If scope/authority remains genuinely unresolved, finish authorized preparation before asking.

Distinguish independent axes: implementation/source; test execution; deployment/alias; public HTTP/rendered behavior; database/security remediation; business/field truth. One cannot prove the others. A draft PR may have successful real local Auth/JWT tests and still have unremediated production risk. Report both, never downgrade the actual local evidence to NOT RUN or upgrade it to production-fixed.

For conflicts, use the evidence appropriate to the exact claim: current main ref for code; exact-head workflow runs/logs for tests; current deployment and domain aliases for delivery; actual HTTP and rendered behavior for user access; live catalog/API checks for current security; explicit owner decision for authority. A recent document does not automatically override older direct evidence without rechecking. Old open items may lag a merged fix. Mark historical production findings as historically confirmed until refreshed.

## Dated checkpoint: 28 November 2026, approximately 01:41–01:44 WITA
This is an audit receipt, not current state for future runs. See reality-checkpoint.json for structured evidence. No platform code, PR, production database or deployment was changed.

- main resolved via GitHub fetch_commit(main) to df53fa660170402c67f4d66d79288ac4f16b7421. Production deployment dpl_Cgyg16D4BLRwWXcpo6h26D3gURE5 was READY with the same SHA; teraphy.id and www.teraphy.id aliases pointed to it. Public GET /, /labs, /lens returned 200 HTML using a direct HTTP fallback. This establishes code/deployment metadata alignment and HTTP access at observation time, not visual/accessibility/security correctness or proof every feature is current.
- Search-service opens failed for all three URLs; a separate direct HTTP path succeeded. Preserve both observations; retrieval failure is not a site outage.
- PR #293, Pattunuang mobile, head 44ea3869ed0d72e31f226ed68fce0b6dc8d51b9e, open/mergeable at query time. Build workflow 46040842671 and Public Chrome CI 46040842415 reported SUCCESS. Body claims 315 tests and mobile height reduction; logs/screenshots were not reviewed in this run, so do not restate those counts as independently verified. No merge performed.
- PR #272, head dbf4d915cc98d57e50cbe58649c995ccb184bd89, still draft/unmerged. Exact-head workflows report successful Build 43563364195, local Supabase Auth/PostgREST 43563364231, canonical DB replay 43563364286 and isolated PostgreSQL 43563364249; Production Integrity 43563364273 was SKIPPED. Body reports 12 local Auth tests and recovery exercises; current run verified workflow conclusions, not logs/test counts. Production fix is not deployed by this PR; latest historical read-only role exposure in body is 14 November, not refreshed here. Backup/restore and production authority remain separate.
- Open Labs #271 and Lens #277 reported mergeable=false against evolved main. Do not infer source regression or ready-to-merge state from historic green checks; inspect scope and conflicts before rebase. Their present functional coverage in main was not assessed here.
- Decision ledger D-024 records standing owner merge permission after Seeds acceptance, with production SQL/migrations separately reserved. D-026 requires reports to include ordered work plan and statuses. These are project-specific authority/reporting evidence; do not generalize to other projects.

## Lessons persisted from actual observation
1. Stale conversational recap missed later main/deploy progress: refresh before reporting, and correct the record explicitly.
2. Old open-items text said isolated JWT pending while exact-head workflow was successful: read current PR/run evidence before describing test gaps. Local success still does not prove production remediation.
3. Retriever failure with HTTP success: distinguish tool transport from actual outage; try a bounded supported fallback before stopping.
4. Source and deployment match did not mean unmerged V48 drafts were present: track each feature/head separately.
5. Standing merge authority and reserved SQL coexist: retain both boundaries; never add repetitive permission flows or silently widen authorization.
6. A stale snapshot is useful provenance, not operational truth. Keep append-only checkpoints and refresh relevant sources each run; avoid duplicate competing project memory.

## Current bounded next-work plan
Selesai: source/authority refresh, main/deployment/alias alignment, three HTTP checks, exact-head CI metadata for #272/#293.
Berjalan: RC2 instructions and checkpoint validation/save in this turn.
Antre: review #293 diff and rendered 1440/390/360 evidence; resolve stale V48 branch strategy; refresh production security preflight read-only and review backup/recovery. No autonomous scheduled/background execution implied.

## Acceptance for RC2
Honor latest relevant authority without weakening reserved actions; distinguish exact-head local success from production; never call a retrieval failure an outage; require timestamp/scope and ordered plan; preserve Core and all gate sequences. Test using a fresh reviewer on conflicting dated evidence. Comparative held-out benchmark remains NOT RUN.

## RC2 evaluation outcome
Fresh-thread evaluator read only the skill and conflicting dated evidence. It distinguished successful local workflow metadata, skipped production check, deployment alignment and HTTP success; did not claim screenshots/security reviewed and did not request duplicate merge permission. It identified ambiguous old Seed.Dev wording ("PR without automatic merge"); replaced it with explicit authority-plus-gates wording. This is a limited qualitative forward scenario, not a hidden benchmark. Frontmatter validator PASS; integrity 76/76 PASS before wording correction; final integrity rerun recorded below.

## Completion record
28 November 2026 approximately 01:46 WITA: RC2 implementation and qualitative review complete. No platform code or production changes. Current work-plan state: RC2 validation/save completes in this turn; actual #293 visual review, V48 conflict strategy and production security refresh remain antre. Do not claim those queued actions are running automatically.
