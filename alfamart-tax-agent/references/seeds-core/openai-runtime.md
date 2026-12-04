# OpenAI host adapter

## Selection and scope
Use for ChatGPT, Codex or an OpenAI API application, not merely an OpenAI model behind Hermes. Read the [shared runtime contract](runtime-contract.md). Identify the exact product/runtime and available capabilities. Preserve the owner's advisory-only ChatGPT arrangement unless the current task explicitly authorizes execution, as for this personal skill update.

## Load and discover
Use the host's supported skill/context loading mechanism; a skill installed in ChatGPT does not establish Codex/API installation. Inspect exposed tools before selecting a connector, browser or executor. API applications must provide the instructions, artifacts, tool definitions and execution loop they actually support; a mention of a tool in a prompt is not registration. Check current [official tool documentation](https://developers.openai.com/api/docs/guides/tools) for implementation work; do not translate ChatGPT UI capabilities directly into API guarantees.

## Execute and persist
Use authorized tools for actual changes and primary-source retrieval. Distinguish generated advice/code from executed code, attachment from persisted record, and model context from durable memory. If tools or files are absent, provide a bounded analysis/handoff and mark the blocked checks. Do not claim access to the user's PC, Hermes, Claude session, deployment or account based on access to the local host. Never claim background work or automatic cross-product synchronization.

## Acceptance
Verify the exact loaded source and task outcome in this product; record provider/model when known without inventing settings. For handoff, supply [portable fields](run-contract.md#portable-handoff-fields), artifact references and reserved actions. Sharing/transferring and receiver acceptance remain separate operations. Native API integration and other products remain NOT RUN until checked there.
