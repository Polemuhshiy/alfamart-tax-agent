# Claude host adapter

## Selection and scope
Use for Claude.ai, Claude Code or an Anthropic API application, not merely an Anthropic model behind Hermes. Read the [shared runtime contract](runtime-contract.md). Discover which surface the owner actually uses; do not assume Claude Code, a subscription feature, local filesystem access or a configured API. Claude's executor/reviewer role is task-assigned, never inferred from model brand.

## Load and discover
Use the native loading mechanism supported by that surface. Claude Code filesystem skills and API skill/container mechanisms differ; verify the current [Claude Code skills documentation](https://code.claude.com/docs/en/skills) or [Claude skills overview](https://platform.claude.com/docs/en/agents-and-tools/agent-skills/overview) before installation. Preserve the portable name/description-only router. OpenAI-specific agents/openai.yaml is host metadata, not Claude runtime configuration. Read Core/shared contract and only task-relevant references. A pasted router without its linked files is partial context, not a complete installation.

## Execute and persist
Use only actually exposed and authorized tools. Inspect project rules and permission settings before changes; do not bypass approval controls or grant broad preapproved tools. Separate generated text/code from executed results. Do not assume shared memory, project folders, connectors or credentials with ChatGPT/Hermes. Upload or install only within separately scoped authorization, and verify the native loader's exact source before claiming readiness.

## Acceptance
Use the same task acceptance criteria as other hosts with comparable inputs, while recording model/tools/limits. Follow [portable handoff](run-contract.md#portable-handoff-fields). Status of the user's Claude product, installation, native execution and resume for RC7 is NOT RUN; this adapter is prepared guidance, not an account connection.
