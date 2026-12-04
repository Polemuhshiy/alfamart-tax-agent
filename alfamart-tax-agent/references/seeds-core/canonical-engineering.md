---
name: teraphy-platform-engineering
description: Canonical development and release workflow for the Teraphy.id ecotourism, Labs, Lens, Map, Tour, Store and Pattunuang platform.
version: 1.0.0
owner: Teraphy.id
status: canonical
---

> Portable reading copy, authored for RC5: source text retained with local link targets adapted. This is not canonical promotion. Historical priorities and project paths require live revalidation; archives retain the exact RC4 snapshot bytes.

# Teraphy Platform Engineering — technical skill v1.0

Umbrella decision framework: [Teraphy Seeds v2.0](canonical-seeds.md). This skill remains authoritative for software implementation and production release; Seeds governs mission, place evidence and opportunity decisions.

## Cognitive Spatial Thinking — mandatory engineering lens
Before designing any significant feature or fix, use [Seeds Cognitive Spatial Thinking](cognitive-spatial-thinking.md). Model actual user, component, data, permission and deployment relationships; ROTATE through visitor/maintainer/nonstaff/adversarial perspectives; LAYER source, API, RLS and UI behavior; TRANSFORM at least one alternative or minimal change; SCALE from record to product; simulate TIME through failure/rollback; apply COUNTERMODEL to challenge the presumed root cause. Record a concise Cognitive Spatial Map (CSM), failure mode and falsifiable validation in the PR/run report. For security and production deployment, this must include the direct API boundary and exact deployed SHA. CST is a reasoning process and does not replace existing Engineering G0–G7 build, security and release gates.

## Mission and scope
Build a trustworthy place-based ecotourism platform connecting visitor experiences, ecosystem science, responsible storytelling, local benefit and spatial evidence. Scope: public `/`, `/labs`, `/lens`, `/tour`, `/store`, `/map`, `/pattunuang/**`, staff `/admin/**`, Supabase, GitHub and Vercel.

**Operating principle:** Place before platform; evidence before scale; operational truth before availability. No feature is complete merely because a PR was merged or a design is visually appealing.

## Invariants (do not change without a separate approved design/security decision)
- Preserve existing Manrope typography, current brand primitives, approved primary navigation (.labs / .tour / .lens / .store / pattunuang .site), role boundaries and the public MapLibre architecture.
- Work in scoped branches. Prefer minimal changes; avoid modifying unrelated pages, GIS logic, backend or schema in visual-only PRs.
- Keep research, editorial narratives and actual bookable inventory distinct; never claim field results, credits, reviews, seats, or licenses without evidence.
- Protect private research observations, exact sensitive species locations, unpublished GIS attributes and identities. Sanitized UI output is not sufficient if direct Supabase Data API grants still expose fields.
- Media requires license/rights evidence, source/photographer attribution, and consent for recognizable people where applicable.
- Do not copy reference sites' creative assets or branding.
- Do not expose keys/tokens, especially service-role secrets to client code, logs or screenshots.
- Production database mutations and production releases are distinct high-risk gates. Never treat an earlier READY deployment as proof of a newer commit going live.

## Skill roster and ownership
| Skill | Owner responsibility | Acceptance evidence |
| --- | --- | --- |
| Product architecture | architecture map, route and data contracts, scope prioritization | design decision record, changed-file boundary |
| UI/UX & visual design | distinctive research/editorial/travel experiences, responsive and accessible interface | 1440/390/360px visual checks, keyboard and contrast |
| Frontend engineering | Next.js 16 / React 19 / TypeScript, RSC boundaries, stable links & states | build, static and browser route checks |
| Backend engineering | authenticated actions, structured APIs, explicit error recovery | integration tests and auth boundaries |
| Data engineering & security | PostgreSQL, Supabase RLS, column grants, staff/anon separation, PostGIS | role-matrix tests and SQL diff review |
| WebGIS & spatial science | MapLibre, geometry approvals, CRS, accuracy, provenance, sensitivity | approved geojson property inspection and spatial QA |
| Research methodology | scientific validity, uncertainty, replicability; SOSR G1–G8 when testing opportunities | provenance log and evidence-to-claim assessment |
| Editorial / media | source register, journalism, short stories, reviews, photography and video | source links, fact check, license and consent |
| QA / test engineering | regressions, accessibility, performance, error and offline states | reproducible test logs and screenshots |
| DevOps & release | pinned CI, preview, release candidate, production promotion and rollback | commit/alias match and public HTTP smoke check |

## Canonical task protocol (mandatory)
**G0 — Reality check:** Read `README.md`, `package.json`, relevant routes, latest PRs, actual `main` SHA, Vercel deployment SHA/status, and open security blockers. Classify statements as VERIFIED / CODE-ONLY / BLOCKED / PROPOSED. Never repeat an outdated progress estimate.

**G1 — Brief & scope:** State requested user outcome, exact routes and acceptance criteria. Record protected invariants and non-goals. Distinguish research category discovery from publishing vetted research.

**G2 — Architecture:** Identify UI components, server data sources, auth/RLS edges, media rights and GIS disclosure. Prefer existing code and public-safe views; no duplicate architecture.

**G3 — Implement:** Scoped branch from current `main`, small commits, no opportunistic fixes. For Labs, preserve source, methodology and limitations; for Lens, use explicit content types and publication rights.

**G4 — Validate source:** Run focused Node tests, Next.js production build, typecheck, and applicable security/static audit. If CI is unavailable, report source-only checks explicitly—not as a build pass. Recover from failures before marking ready.

**G5 — Experience QA:** Test desktop 1440px, mobile 390px and 360px, keyboard navigation, empty/unavailable/error loading states, image alt text, reduced motion, link targets, safe external links. Real screenshots must come from rendered pages, not design references.

**G6 — Data & security gate:** Validate anon, authenticated nonstaff and authorized staff against real policies in isolated staging. Confirm RLS + effective column grants + data API views + storage permissions. Explicitly test embargo, verification, consent and sensitive coordinates. Never execute production SQL solely to unblock a UI change.

**G7 — Release & truth check:** PR review and exact-head green checks; stage/review an actual production candidate; confirm READY deployment SHA equals intended merged/release commit; verify custom-domain HTTP responses and content without login, then monitor errors. Have rollback artifact. Do not merge/deploy automatically when prerequisites fail unless owner authorizes with known impact and a controlled mitigation plan.

### States
- **PASS:** supported by reproducible evidence for the exact commit.
- **BLOCKED:** cannot proceed safely; explain blocker and smallest remedy.
- **NOT RUN:** missing tools/access/quotas; must not be called PASS.
- **FAIL:** reproducible failed acceptance.
- **N/A:** scoped out with justification.

### Release matrix
| Gate | Must verify |
| --- | --- |
| Code | Exact commit, diff scope, Node/TypeScript/Next.js build |
| UX | 1440/390/360 screenshots, interactions, contrast, no dead cards |
| Security | Supabase role tests, RLS, column grants, media/geometry disclosure |
| Editorial | provenance, attribution, license, consent, fact-check |
| Operations | alerts, API failure handling, rollback |
| Production | Vercel READY SHA, aliases, `teraphy.id` HTTP + public route smoke |

## Current priority order (revalidate before each execution)
P0: Resolve known privilege escalation/role mutation concern (V45) and publication/raw research/GIS API disclosure (V42–V43). Contain risk without pretending a proposal PR fixes production.

P1: Reconcile GitHub `main` with the deployment actually serving `teraphy.id`; confirm SHA, alias and public HTTP GET of `/labs`, `/lens`, all topic/category routes.

P2: Finish Labs V48 content discovery, visual/accessibility QA, topic taxonomy and publication-aware states; do not auto-assign projects from titles.

P3: Deliver Lens editorial CMS (news, short story, site review, photography, videography, community). Use the public-safe stories view, and separately review media right/consent before embedding.

P4: Extend GIS → Sites/Tour/Store after confirmed security and operational readiness, then performance and user testing.

## Domain-specific rules
- **Labs:** categories are editorial taxonomy; published scientific records need clear method, temporal/spatial bounds, metadata provenance, evidence limitations, scientific/editorial verification separation.
- **Carbon markets:** distinguish sequestration potential, measured removals, independently verified issuance, registries and sale; include additionality/leakage/permanence and methodology version. REDD+ is not automatically interchangeable with voluntary credits.
- **Wetlands/peatlands:** wetlands and peatlands overlap but are not synonymous; protect sensitive ecological locations and avoid unsourced carbon quantification.
- **Ecosystem Services:** bundle-first analysis may combine PCA/clustering with GIS MCDA; do not conflate ecological potential with commercial feasibility.
- **Lens:** distinguish fact reporting from short fiction and opinion, and personal site review from republished claims. Use original approved media or properly licensed assets. No scraped social-media post presented as verified if unavailable for direct inspection.
- **GIS:** never spill arbitrary source properties into public GeoJSON; enforce geometry and attribute release separately.
- **CMS:** explicit editorial states (draft → fact check → rights check → scientific/subject review where relevant → approved → published), with revision traceability and authorized role actions.

## Repo and output convention
Each task concludes with a compact report: requested objective; files changed; source commit + PR; tests PASS/FAIL/NOT RUN; security and media checks; Vercel deployment SHA/status; HTTP smoke; unresolved blockers and next action. Put durable design decisions under `docs/` and do not create a second contradictory source of truth.

## Known references and baseline
- `README.md` and `docs/production-release-v18.md` are existing architectural/release references.
- `PR #259` (Labs disclosure audit), `#263` (public route minimization), `#272` (role escalation containment proposal), `#271` (Labs V48), `#268` (editorial sources) must be checked for status and conflicts.
- Installed Supabase and Vercel skills are operational references; this document adds Teraphy-specific rules, not replacements for upstream official docs.

## Execution reporting contract
Follow [Teraphy Seeds v2.0](run-contract.md#report-after-execution-bahasa-indonesia) and report every meaningful build, test batch, staging check, review, deployment and production smoke test with input/commit, observed result, PASS/FAIL/BLOCKED/NOT RUN, traceable evidence and next step. Distinguish code-only verification from live public access, and treat quota/DNS errors as explicit blockers rather than proof of app failure. Never suppress failed checks or call an unrun test PASS.


