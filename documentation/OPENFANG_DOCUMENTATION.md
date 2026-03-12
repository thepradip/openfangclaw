---
title: "OpenFang v0.3.34 — Complete Documentation"
subtitle: "Agent Operating System with ZeroClaw Safety Integration"
author: "AI Engineering Team — Antigravity"
date: "March 2026"
---

\newpage

# 1. Introduction

## 1.1 What is OpenFang?

OpenFang is an **open-source Agent Operating System** written in Rust. It provides a complete platform for deploying, managing, and monitoring autonomous AI agents with built-in safety controls, multi-provider LLM routing, and a full-featured web dashboard.

**Key capabilities:**

- Deploy and manage multiple AI agents with distinct personas and tool sets
- Multi-provider LLM support (Groq, OpenAI, Anthropic, Google, Ollama, and more)
- 60+ built-in skills and 40+ channel integrations (Telegram, Discord, Slack, WhatsApp, email)
- Workflow automation with visual builder and cron scheduling
- Enterprise security: PII redaction, audit trails, GDPR compliance, encrypted secrets
- ZeroClaw safety systems: emergency stop, SOP engine, credential scrubbing, model routing
- Single-binary deployment with embedded web dashboard (Alpine.js SPA)
- A2A (Agent-to-Agent) protocol for multi-agent collaboration
- OpenAI-compatible API endpoint for drop-in replacement

## 1.2 Architecture Overview

OpenFang is organized as a Rust workspace with **14 crates**:

| Crate | Purpose |
|-------|---------|
| `openfang-types` | Shared type definitions, config structs, error types |
| `openfang-memory` | SQLite-backed memory substrate, knowledge graph, sessions |
| `openfang-runtime` | Agent execution loop, LLM drivers, tool runner, PII/guardrails |
| `openfang-kernel` | Core kernel: agent registry, scheduling, audit, heartbeat |
| `openfang-api` | HTTP API server, web dashboard, WebSocket, middleware |
| `openfang-cli` | Interactive CLI with TUI dashboard |
| `openfang-channels` | Channel bridges (Telegram, Discord, Slack, email, etc.) |
| `openfang-wire` | OFP mesh networking protocol |
| `openfang-skills` | Skill registry, ClawHub marketplace, SkillForge |
| `openfang-hands` | Hardware integration (browser automation, data collection) |
| `openfang-extensions` | MCP server integrations, secret store, tunnels |
| `openfang-migrate` | Migration tools for importing from other platforms |
| `openfang-desktop` | Native desktop app (Tauri 2.0) |
| `xtask` | Build automation |

### Data Flow

```
User → [Channel/API/Dashboard] → OpenFang Kernel
    → Agent Registry → Agent Loop (Runtime)
        → LLM Provider (Groq/OpenAI/Anthropic/...)
        → Tool Runner (60+ skills)
        → Memory Substrate (SQLite)
    → Audit Trail (Merkle-authenticated)
    → Budget Tracker
```

## 1.3 System Requirements

- **Rust:** 1.75+ (edition 2021)
- **OS:** macOS, Linux, Windows
- **RAM:** 512 MB minimum, 2 GB recommended
- **Disk:** 100 MB for binary + data
- **API Key:** At least one LLM provider (Groq free tier works)

\newpage

# 2. Installation & Quick Start

## 2.1 Building from Source

```bash
git clone https://github.com/RightNow-AI/openfang.git
cd openfang

# Build release binary
cargo build --release -p openfang-cli

# Verify
./target/release/openfang --version
# openfang 0.3.34
```

## 2.2 First Run

```bash
# Set at least one LLM API key
export GROQ_API_KEY="gsk_your_key_here"

# Start the daemon
./target/release/openfang start

# Output:
#   ✔ Kernel booted (groq/llama-3.3-70b-versatile)
#   ✔ 167 models available
#   API:       http://127.0.0.1:4200
#   Dashboard: http://127.0.0.1:4200/
```

Open `http://127.0.0.1:4200/` in your browser to access the dashboard.

## 2.3 Configuration

Configuration lives at `~/.openfang/config.toml`. The file is created automatically on first run with defaults.

```toml
# Core settings
api_listen = "127.0.0.1:4200"
api_key = ""                    # Set for production
default_provider = "groq"
default_model = "llama-3.3-70b-versatile"

# Budget controls
[budget]
max_daily_usd = 0.0            # 0 = unlimited
max_monthly_usd = 0.0
alert_threshold = 0.8           # Alert at 80% of limit

# Security
[exec_policy]
mode = "Allowlist"              # Or "Permissive"
```

## 2.4 CLI Commands

| Command | Description |
|---------|-------------|
| `openfang start` | Start the daemon |
| `openfang status` | Check daemon status |
| `openfang chat` | Interactive TUI chat |
| `openfang agents list` | List all agents |
| `openfang agents create` | Create a new agent |
| `openfang stop` | Stop the daemon |

\newpage

# 3. Core Features

## 3.1 Agent Management

Agents are autonomous AI entities with configurable personas, models, tools, and skills.

**Create an agent via API:**

```bash
curl -X POST http://127.0.0.1:4200/api/agents \
  -H "Content-Type: application/json" \
  -d '{
    "manifest_toml": "[agent]\nname = \"Research Bot\"\nsystem_prompt = \"You are a research assistant.\"\n[runtime]\nmodel = \"llama-3.3-70b-versatile\""
  }'
```

**Send a message:**

```bash
curl -X POST http://127.0.0.1:4200/api/agents/{id}/message \
  -H "Content-Type: application/json" \
  -d '{"message": "Summarize the latest AI safety research."}'
```

**Agent Templates:** Reusable agent blueprints stored as TOML manifests.

```bash
# Create template
curl -X POST http://127.0.0.1:4200/api/templates \
  -H "Content-Type: application/json" \
  -d '{"name": "support-bot", "manifest_toml": "..."}'

# Spawn from template
curl -X POST http://127.0.0.1:4200/api/templates/support-bot/spawn \
  -H "Content-Type: application/json" \
  -d '{"name": "Support Agent v2"}'
```

## 3.2 Multi-Provider LLM Support

OpenFang supports 167+ models across multiple providers:

| Provider | Models | Auth |
|----------|--------|------|
| **Groq** | Llama 3.3, Mixtral, Gemma | `GROQ_API_KEY` |
| **OpenAI** | GPT-4o, GPT-4o-mini, o1, o3 | `OPENAI_API_KEY` |
| **Anthropic** | Claude Opus 4.6, Sonnet 4.6, Haiku 4.5 | `ANTHROPIC_API_KEY` |
| **Google** | Gemini 2.5 Pro/Flash | `GOOGLE_API_KEY` |
| **Ollama** | Any local model | Local (no key) |
| **LM Studio** | Any local model | Local (no key) |
| **GitHub Copilot** | GPT-4o via Copilot | OAuth flow |

**Set provider key:**

```bash
curl -X POST http://127.0.0.1:4200/api/providers/openai/key \
  -H "Content-Type: application/json" \
  -d '{"key": "sk-..."}'
```

## 3.3 Skills & Tools

60 bundled skills including: file operations, web search, shell execution, knowledge graph, cron scheduling, agent delegation, browser automation, image generation, text-to-speech, and more.

**List available skills:**

```bash
curl http://127.0.0.1:4200/api/skills
```

**ClawHub Marketplace:** Install community skills from the ClawHub ecosystem.

```bash
curl -X POST http://127.0.0.1:4200/api/clawhub/install \
  -H "Content-Type: application/json" \
  -d '{"slug": "web-scraper"}'
```

## 3.4 Channels & Integrations

40+ channel types for connecting agents to external messaging platforms:

| Category | Channels |
|----------|----------|
| **Chat** | Telegram, Discord, Slack, WhatsApp, Matrix |
| **Email** | SMTP/IMAP (any provider) |
| **Voice** | ElevenLabs TTS |
| **Custom** | Webhooks, A2A protocol |

**Configure Telegram:**

```bash
curl -X POST http://127.0.0.1:4200/api/channels/telegram/configure \
  -H "Content-Type: application/json" \
  -d '{"bot_token": "123456:ABC...", "agent": "assistant"}'
```

## 3.5 Workflows & Scheduling

Visual workflow builder with multi-step agent orchestration:

```bash
# Create a workflow
curl -X POST http://127.0.0.1:4200/api/workflows \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Daily Report",
    "steps": [
      {"agent": "analyst", "prompt": "Generate daily metrics report"},
      {"agent": "writer", "prompt": "Format the report for executives"}
    ]
  }'

# Schedule it
curl -X POST http://127.0.0.1:4200/api/cron/jobs \
  -H "Content-Type: application/json" \
  -d '{"name": "daily-report", "cron": "0 9 * * *", "workflow_id": "..."}'
```

## 3.6 Memory System

Dual-layer memory architecture:

- **Short-term:** Conversation sessions with automatic context window management
- **Long-term:** SQLite-backed knowledge graph with entity-relation storage
- **KV Store:** Per-agent key-value storage for persistent state

```bash
# Store a value
curl -X PUT http://127.0.0.1:4200/api/memory/agents/{id}/kv/user_preference \
  -H "Content-Type: application/json" \
  -d '{"value": "dark_mode"}'

# Retrieve
curl http://127.0.0.1:4200/api/memory/agents/{id}/kv/user_preference
```

\newpage

# 4. Security & Compliance

## 4.1 PII Redaction Engine

Automatically detects and redacts 9 categories of PII:

| Category | Pattern | Replacement |
|----------|---------|-------------|
| SSN | `123-45-6789` | `[SSN_REDACTED]` |
| Credit Card | `4111 1111 1111 1111` | `[CARD_REDACTED]` |
| Email | `user@example.com` | `[EMAIL_REDACTED]` |
| Phone | `(555) 123-4567` | `[PHONE_REDACTED]` |
| IP Address | `192.168.1.1` | `[IP_REDACTED]` |
| Date of Birth | `01/15/1990` | `[DOB_REDACTED]` |
| Medical Record | `MRN-12345` | `[MRN_REDACTED]` |
| API Key | `sk-abc123...` | `[API_KEY_REDACTED]` |
| AWS Key | `AKIA...` | `[AWS_KEY_REDACTED]` |

```bash
curl -X POST http://127.0.0.1:4200/api/pii/scan \
  -H "Content-Type: application/json" \
  -d '{"text": "Patient SSN is 123-45-6789 and email is john@hospital.com"}'

# Response:
# {
#   "contains_pii": true,
#   "redaction_count": 2,
#   "found_types": ["[SSN_REDACTED]", "[EMAIL_REDACTED]"],
#   "redacted_text": "Patient SSN is [SSN_REDACTED] and email is [EMAIL_REDACTED]"
# }
```

## 4.2 Output Guardrails

Configurable safety checks on every LLM response:

```toml
[guardrails]
blocked_phrases = ["password", "secret key", "credit card"]
max_response_length = 50000
flag_medical_advice = true
flag_financial_advice = true
log_flagged = true
```

## 4.3 Audit Trail

Merkle-authenticated audit log with tamper detection:

```bash
# Query audit log
curl "http://127.0.0.1:4200/api/audit/query?limit=10"

# Verify chain integrity
curl http://127.0.0.1:4200/api/audit/verify
# {"integrity": "ok", "entries": 42, "chain_valid": true}
```

## 4.4 GDPR Right-to-Delete

Complete agent data erasure:

```bash
curl -X DELETE http://127.0.0.1:4200/api/agents/{id}/data

# Response:
# {
#   "ok": true,
#   "deleted": {
#     "sessions_deleted": true,
#     "kv_entries_deleted": 5,
#     "usage_records_deleted": 42,
#     "agent_removed": true
#   },
#   "gdpr_compliant": true
# }
```

## 4.5 Security Posture Dashboard

Single-view security overview:

```bash
curl http://127.0.0.1:4200/api/security/posture

# Response:
# {
#   "api_key_configured": false,
#   "pii_redaction_enabled": false,
#   "exec_policy_mode": "Allowlist",
#   "budget_limit_set": false,
#   "audit_chain_integrity": true,
#   "agent_count": 3
# }
```

\newpage

# 5. ZeroClaw Safety Integration

On March 11, 2026, **16 modules** (4,517 lines of Rust, 90 tests) were merged from the [ZeroClaw](https://github.com/zeroclaw-labs/zeroclaw) project, adding enterprise safety, operational automation, and advanced runtime capabilities.

## 5.1 Emergency Stop (E-Stop)

Multi-level safety kill switch with fail-closed persistence. If state is corrupted on disk, all operations are blocked until explicitly resumed.

**E-Stop Levels:**

| Level | Effect | Severity |
|-------|--------|----------|
| `kill_all` | Halts ALL agent operations immediately | Critical |
| `network_kill` | Blocks all outbound network access | High |
| `domain_block` | Blocks specific domains (supports subdomain matching) | Medium |
| `tool_freeze` | Disables specific tools | Low |

**API Usage:**

```bash
# Check status
curl http://127.0.0.1:4200/api/estop
# {"kill_all":false,"network_kill":false,"blocked_domains":[],"frozen_tools":[],"is_engaged":false}

# Engage domain block
curl -X POST http://127.0.0.1:4200/api/estop/engage \
  -H "Content-Type: application/json" \
  -d '{"level":"domain_block","domains":["evil.com","malware.org"]}'
# {"ok":true,"status":{"blocked_domains":["evil.com","malware.org"],"is_engaged":true,...}}

# Resume
curl -X POST http://127.0.0.1:4200/api/estop/resume \
  -H "Content-Type: application/json" \
  -d '{"level":"domains","domains":["evil.com","malware.org"]}'
# {"ok":true,"status":{"blocked_domains":[],"is_engaged":false,...}}
```

**Configuration:**

```toml
[estop]
enabled = true
state_file = "estop-state.json"
require_otp_to_resume = false   # Set true for production
```

**Design:** State is persisted to `estop-state.json` with atomic writes and 0o600 permissions. On corruption, `kill_all` defaults to `true` (fail-closed). Subdomain matching: blocking `example.com` also blocks `api.example.com`.

## 5.2 Health Registry

Centralized component health tracking for all kernel subsystems.

```bash
curl http://127.0.0.1:4200/api/health-registry

# Response:
# {
#   "overall": "Healthy",
#   "uptime_secs": 435,
#   "components": [
#     {"name": "kernel", "health": "Healthy", "restart_count": 0},
#     {"name": "memory", "health": "Healthy", "restart_count": 0},
#     {"name": "scheduler", "health": "Healthy", "restart_count": 0},
#     {"name": "agent_registry", "health": "Healthy", "metadata": {"count": "3"}},
#     {"name": "event_bus", "health": "Healthy", "restart_count": 0}
#   ]
# }
```

**Health States:** Starting → Healthy → Degraded → Unhealthy → Stopped

The `overall_health()` function returns the worst status across all components.

## 5.3 Standard Operating Procedures (SOP Engine)

Multi-step, auditable agent procedures with approval gates, concurrency limits, retry policies, and cooldown periods.

```bash
# List SOPs
curl http://127.0.0.1:4200/api/sop

# List active runs
curl http://127.0.0.1:4200/api/sop/runs
```

**SOP Definition Example:**

```toml
[[sop]]
name = "incident-response"
description = "Automated incident response workflow"
trigger = { type = "Event", pattern = "alert.*critical" }
priority = "High"
max_concurrent = 1
cooldown_secs = 300
enabled = true

[[sop.steps]]
name = "acknowledge"
agent_prompt = "Acknowledge the alert and summarize the issue"
require_approval = false

[[sop.steps]]
name = "investigate"
agent_prompt = "Check logs and identify root cause"
require_approval = false
timeout_secs = 120

[[sop.steps]]
name = "remediate"
agent_prompt = "Apply the fix"
require_approval = true           # Human must approve
on_failure = { type = "Retry", max_retries = 2 }
```

**SOP Triggers:** Cron, Event pattern, Webhook, or Manual.

**Step Failure Actions:** Abort (default), Skip, or Retry with configurable max retries.

## 5.4 Smart Model Router

Routes LLM calls to the optimal provider based on semantic hints, with automatic fallback chains, exponential backoff, and API key rotation.

```bash
curl http://127.0.0.1:4200/api/model-router
```

**Configuration:**

```toml
[model_router]
enabled = true
default_provider = "groq"
default_model = "llama-3.3-70b-versatile"

[[model_router.routes]]
hint = "reasoning"
provider = "anthropic"
model = "claude-opus-4-6"
priority = 1

[[model_router.routes]]
hint = "fast"
provider = "groq"
model = "llama-3.3-70b-versatile"
priority = 1

[model_router.fallback_chains]
"claude-opus-4-6" = ["claude-sonnet-4-6", "gpt-4o"]
"gpt-4o" = ["claude-sonnet-4-6", "llama-3.3-70b-versatile"]
```

**Hint Routing:** When an agent sends `hint:reasoning`, the router selects Anthropic/Claude Opus. For `hint:fast`, it selects Groq/Llama. Unknown hints fall through to the default.

**Retry Logic:** Exponential backoff (2^attempt ms). 429 → retryable, 4xx → non-retryable, 5xx → retryable.

## 5.5 Credential Scrubber

Auto-redacts 14 categories of secrets from agent outputs before they reach the LLM context window, preventing accidental key exfiltration.

**Detected patterns:** OpenAI keys, Anthropic keys, AWS keys, GitHub tokens, Slack tokens, Bearer tokens, Database URLs, PEM private keys, JWT tokens, Discord tokens, passwords in config, generic hex secrets, generic API keys.

```bash
curl -X POST http://127.0.0.1:4200/api/credential-scrubber/test \
  -H "Content-Type: application/json" \
  -d '{"text":"Token: ghp_1234567890abcdefghij1234567890abcdef"}'

# Response:
# {
#   "scrubbed_text": "Token: ghp_...[REDACTED:GITHUB_TOKEN]",
#   "total_redactions": 1,
#   "types_found": ["GITHUB_TOKEN"]
# }
```

**Design:** Preserves first 4 characters for debugging context. Uses `regex-lite` for zero-dependency pattern matching. All patterns pre-compiled in `LazyLock` for zero runtime cost.

## 5.6 Retrieval-Augmented Generation (RAG)

Document ingestion with intelligent chunking and keyword-based retrieval for context injection.

```bash
# Check RAG status
curl http://127.0.0.1:4200/api/rag

# Query documents
curl -X POST http://127.0.0.1:4200/api/rag/query \
  -H "Content-Type: application/json" \
  -d '{"query": "deployment procedure", "tag": "ops"}'
```

**Configuration:**

```toml
[rag]
enabled = true
documents_dir = "documents"
chunk_size_chars = 2000
chunk_overlap_chars = 200
max_results = 5
```

**Chunking strategy:** Splits on paragraph boundaries, falls back to sentence boundaries. Configurable overlap ensures context isn't lost at boundaries. Supports `.md`, `.txt`, `.rst` files.

## 5.7 Code-Aware Knowledge Graph

Specialized graph for codebase structural understanding (885 lines — largest ZeroClaw module).

**Entity Types:** File, Function, Struct, Trait, Module, Crate, Enum, Constant

**Relationship Types:** Contains, Calls, Imports, Implements, References, Exports, DependsOn

```bash
curl http://127.0.0.1:4200/api/code-graph/stats
```

**Queries available:** `functions_in_file()`, `callers_of()`, `callees_of()`, `importers_of()`, `implementors_of()`, `dependencies_of()`, `search_by_name()`.

**Incremental re-indexing:** `remove_file()` cleans up all child entities for a given file path, enabling efficient re-indexing on file changes.

## 5.8 Encrypted Secret Store

ChaCha20-Poly1305 encrypted credential storage, preventing plaintext API key exposure on disk.

```bash
curl http://127.0.0.1:4200/api/secret-store/status
# {"available":true,"enabled":true,"key_file":".secret_key"}
```

**Format:** Encrypted values are stored as `enc2:<nonce>:<ciphertext>:<tag>`. Legacy `enc:` format is auto-migrated.

**Key Management:** 32-byte key generated on first use and persisted to `.secret_key` with 0o600 permissions.

## 5.9 Tunnel Manager

Expose the OpenFang API publicly via Cloudflare Tunnels, ngrok, Tailscale Funnel, or custom tunnel commands.

```bash
curl http://127.0.0.1:4200/api/tunnel/status
# {"provider":"none","active":false,"public_url":null,"error":null}
```

**Configuration:**

```toml
[tunnel]
provider = "ngrok"       # "cloudflare", "ngrok", "tailscale", "custom", "none"

[tunnel.ngrok]
auth_token = "enc2:..."  # Encrypted via SecretStore
domain = "my-agents.ngrok-free.app"
```

## 5.10 Composio OAuth Integration

Access 1,000+ third-party APIs (Gmail, Notion, GitHub, Slack, Salesforce) through Composio's OAuth infrastructure without storing tokens locally.

```toml
[composio]
enabled = true
api_key = "enc2:..."
default_entity_id = "default"
```

## 5.11 SkillForge — Auto Skill Discovery

Automated skill discovery and evaluation from GitHub and ClawHub repositories.

```bash
curl http://127.0.0.1:4200/api/skillforge/status
# {"enabled":false,"auto_integrate":false,"min_score":0.7,"sources":["github","clawhub"]}
```

**Scoring:** Weighted evaluation — 30% quality, 30% compatibility (Rust=1.0, Python=0.8), 20% freshness, 20% popularity. Skills above `min_score` are auto-integrated (if enabled).

## 5.12 PostgreSQL Memory Backend

Alternative to SQLite for distributed/multi-instance deployments. Schema-isolated with SQL injection prevention.

```toml
[postgres]
connection_url = "postgres://localhost/openfang"
pool_size = 5
schema = "openfang"
```

## 5.13 Observability Types

Type definitions for OpenTelemetry, Prometheus, and structured logging:

```toml
[observability]
enabled = true

[observability.prometheus]
enabled = true
endpoint = "/api/metrics"

[observability.opentelemetry]
enabled = false
otlp_endpoint = "http://localhost:4317"
service_name = "openfang"
```

## 5.14 Peripheral Board Types

Hardware integration types for STM32/Nucleo, Arduino, Raspberry Pi, and ESP32 boards with GPIO pin configuration.

```toml
[peripherals]
enabled = true

[[peripherals.boards]]
board_type = "RaspberryPi"
transport = "Native"
enabled = true
```

\newpage

# 6. API Reference

## 6.1 Core Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/health` | Health check |
| GET | `/api/health/detail` | Detailed health with component status |
| GET | `/api/status` | System status |
| GET | `/api/version` | Version info |
| GET | `/api/metrics` | Prometheus metrics (text format) |

## 6.2 Agent Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/agents` | List all agents |
| POST | `/api/agents` | Create/spawn agent |
| GET | `/api/agents/{id}` | Get agent details |
| DELETE | `/api/agents/{id}` | Kill agent |
| PATCH | `/api/agents/{id}` | Patch agent config |
| POST | `/api/agents/{id}/message` | Send message |
| POST | `/api/agents/{id}/message/stream` | Send message (SSE stream) |
| GET | `/api/agents/{id}/ws` | WebSocket chat |
| GET | `/api/agents/{id}/session` | Get current session |
| GET | `/api/agents/{id}/session/export` | Export session (JSON/Markdown) |
| POST | `/api/agents/{id}/session/import` | Import session |
| POST | `/api/agents/{id}/clone` | Clone agent |
| DELETE | `/api/agents/{id}/data` | GDPR delete all agent data |

## 6.3 Template Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/templates` | List templates |
| POST | `/api/templates` | Create template |
| DELETE | `/api/templates/{name}` | Delete template |
| POST | `/api/templates/{name}/spawn` | Spawn from template |

## 6.4 Security Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/security/posture` | Security posture overview |
| POST | `/api/pii/scan` | Scan text for PII |
| POST | `/api/guardrails/check` | Check output guardrails |
| GET | `/api/audit/query` | Query audit trail |
| GET | `/api/audit/verify` | Verify audit chain integrity |

## 6.5 Budget & Usage Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/budget` | Budget status |
| PUT | `/api/budget` | Update budget limits |
| GET | `/api/budget/agents` | Per-agent cost ranking |
| GET | `/api/budget/alerts` | Cost anomaly alerts |
| GET | `/api/usage/summary` | Usage summary |
| GET | `/api/usage/by-model` | Usage breakdown by model |

## 6.6 ZeroClaw Safety Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/estop` | Emergency stop status |
| POST | `/api/estop/engage` | Engage emergency stop |
| POST | `/api/estop/resume` | Resume from emergency stop |
| GET | `/api/health-registry` | Component health statuses |
| GET | `/api/sop` | List SOP definitions |
| GET | `/api/sop/runs` | List active SOP runs |
| GET | `/api/model-router` | Model router config |
| GET | `/api/rag` | RAG store statistics |
| POST | `/api/rag/query` | Query RAG documents |
| POST | `/api/credential-scrubber/test` | Test credential scrubbing |
| GET | `/api/tunnel/status` | Tunnel status |
| GET | `/api/secret-store/status` | Secret store status |
| GET | `/api/code-graph/stats` | Code graph statistics |
| GET | `/api/skillforge/status` | SkillForge config |

## 6.7 Channel & Webhook Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/channels` | List configured channels |
| POST | `/api/channels/{name}/configure` | Configure channel |
| POST | `/api/channels/{name}/test` | Test channel |
| GET | `/api/webhooks` | List managed webhooks |
| POST | `/api/webhooks` | Create webhook |
| POST | `/hooks/ingress/{id}` | Webhook ingress (HMAC-verified) |

## 6.8 OpenAI-Compatible API

Drop-in replacement for OpenAI's API:

```bash
curl http://127.0.0.1:4200/v1/chat/completions \
  -H "Content-Type: application/json" \
  -d '{
    "model": "llama-3.3-70b-versatile",
    "messages": [{"role":"user","content":"Hello!"}]
  }'
```

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/v1/chat/completions` | Chat completions |
| GET | `/v1/models` | List available models |

\newpage

# 7. Dashboard UI Guide

The OpenFang Dashboard is an Alpine.js single-page application embedded in the binary. Access it at `http://127.0.0.1:4200/`.

## 7.1 Navigation Pages

| Page | Description |
|------|-------------|
| **Agents** | Create, manage, and chat with agents |
| **Overview** | System health, status, usage summary |
| **Analytics** | Usage statistics by model and agent |
| **Logs** | Live SSE log stream + audit trail |
| **Sessions** | Session management and memory browser |
| **Approvals** | Human-in-the-loop approval queue |
| **Comms** | Inter-agent topology and messaging |
| **Workflows** | Create and run multi-step workflows |
| **Scheduler** | Cron jobs and trigger management |
| **Channels** | Configure messaging integrations |
| **Skills** | Browse, install, manage skills |
| **Hands** | Hardware/browser automation |
| **Safety** | ZeroClaw safety dashboard (NEW) |
| **Runtime** | System info and runtime status |
| **Settings** | Providers, models, config, security |

## 7.2 Safety & Operations Page

The Safety page (`#safety`) provides a unified view of all ZeroClaw safety systems:

- **Emergency Stop** — Real-time E-Stop status with engage/resume controls
- **Health Registry** — Component-by-component health table with restart counts
- **Model Router** — Active routes and fallback configuration
- **RAG Document Store** — Chunk count, tags, and configuration
- **Credential Scrubber** — Interactive test tool for verifying secret redaction
- **Tunnel Status** — Provider, public URL, and connection state
- **Secret Store** — Encryption status and availability
- **SkillForge** — Discovery engine configuration
- **Code Graph** — Entity and relation counts
- **SOPs** — Defined procedures with triggers, steps, and priority

## 7.3 Keyboard Shortcuts

| Shortcut | Action |
|----------|--------|
| `Ctrl+K` | Jump to Agents page |
| `Ctrl+N` | Create new agent |
| `Ctrl+Shift+F` | Toggle focus mode |
| `Escape` | Close mobile menu |

\newpage

# 8. Configuration Reference

Full `~/.openfang/config.toml` reference:

```toml
# ── Core ──
api_listen = "127.0.0.1:4200"
api_key = ""
default_provider = "groq"
default_model = "llama-3.3-70b-versatile"

# ── Budget ──
[budget]
max_daily_usd = 0.0
max_monthly_usd = 0.0
max_hourly_usd = 0.0
alert_threshold = 0.8

# ── Execution Policy ──
[exec_policy]
mode = "Allowlist"          # "Allowlist" or "Permissive"

# ── PII Redaction ──
[pii_redaction]
enabled = true
log_detections = true

# ── Output Guardrails ──
[guardrails]
blocked_phrases = ["password", "secret key"]
max_response_length = 50000
flag_medical_advice = true
flag_financial_advice = true
log_flagged = true

# ── Data Retention ──
[retention]
session_max_age_days = 90
audit_max_age_days = 365
max_sessions_per_agent = 100
cleanup_interval_hours = 24

# ── Per-Agent Rate Limits ──
[agent_rate_limits]
default_max_messages_per_minute = 30
default_max_tool_calls_per_minute = 60

# ── Emergency Stop ──
[estop]
enabled = true
state_file = "estop-state.json"
require_otp_to_resume = false

# ── SOP Engine ──
[sop]
enabled = true
sops_dir = "sops"
max_concurrent_total = 10
default_timeout_secs = 300

# ── Model Router ──
[model_router]
enabled = true
default_provider = "groq"
default_model = "llama-3.3-70b-versatile"

[[model_router.routes]]
hint = "reasoning"
provider = "anthropic"
model = "claude-opus-4-6"
priority = 1

[model_router.fallback_chains]
"claude-opus-4-6" = ["claude-sonnet-4-6", "gpt-4o"]

# ── RAG ──
[rag]
enabled = true
documents_dir = "documents"
chunk_size_chars = 2000
chunk_overlap_chars = 200
max_results = 5

# ── Composio OAuth ──
[composio]
enabled = false
api_key = ""

# ── Secret Store ──
[secret_store]
enabled = true

# ── Tunnel ──
[tunnel]
provider = "none"

# ── SkillForge ──
[skillforge]
enabled = false
auto_integrate = false
min_score = 0.7
sources = ["github", "clawhub"]

# ── Observability ──
[observability]
enabled = false

[observability.prometheus]
enabled = true
endpoint = "/api/metrics"

# ── PostgreSQL (alternative to SQLite) ──
[postgres]
connection_url = ""
pool_size = 5
schema = "openfang"
```

\newpage

# 9. Verification & Testing

## 9.1 Build Pipeline

```bash
cargo build --workspace --lib          # Must compile
cargo test --workspace                 # All tests must pass
cargo clippy --workspace --all-targets -- -D warnings  # Zero warnings
```

## 9.2 Test Results

```
Total: 1,978 tests passed, 0 failed

Breakdown:
  openfang-types:       354 tests
  openfang-runtime:     219 tests (PII, guardrails, scrubber, router, RAG, composio)
  openfang-kernel:       61 tests (estop, health_registry, sop_engine)
  openfang-memory:       33 tests (code_graph, postgres)
  openfang-extensions:   17 tests (secret_store, tunnel)
  openfang-skills:        9 tests (skillforge)
  openfang-api:           8 tests
  openfang-wire:         35 tests
  Remaining crates:   1,242 tests
```

## 9.3 Live Integration Testing

After building, verify with the running daemon:

```bash
# Start daemon
GROQ_API_KEY=<key> ./target/release/openfang start &
sleep 6

# Health
curl http://127.0.0.1:4200/api/health
# {"status":"ok","version":"0.3.34"}

# E-Stop
curl http://127.0.0.1:4200/api/estop
# {"kill_all":false,"network_kill":false,...,"is_engaged":false}

# Health Registry
curl http://127.0.0.1:4200/api/health-registry
# {"overall":"Healthy","uptime_secs":435,"components":[...]}

# Credential Scrubber
curl -X POST http://127.0.0.1:4200/api/credential-scrubber/test \
  -H "Content-Type: application/json" \
  -d '{"text":"ghp_1234567890abcdefghij1234567890abcdef"}'
# {"scrubbed_text":"ghp_...[REDACTED:GITHUB_TOKEN]","total_redactions":1,...}

# Security Posture
curl http://127.0.0.1:4200/api/security/posture
# {"api_key_configured":false,"audit_chain_integrity":true,...}
```

\newpage

# 10. Files Modified & Added

## 10.1 Phase 1-3 (Enterprise Features)

| File | Changes |
|------|---------|
| `openfang-types/src/config.rs` | +4 config structs |
| `openfang-types/src/webhook.rs` | +3 webhook types |
| `openfang-runtime/src/pii.rs` | NEW — PII redaction (9 tests) |
| `openfang-runtime/src/guardrails.rs` | NEW — Output guardrails (5 tests) |
| `openfang-kernel/src/kernel.rs` | +webhook registry |
| `openfang-memory/src/structured.rs` | +GDPR delete methods |
| `openfang-api/src/routes.rs` | +19 route handlers |
| `openfang-api/src/server.rs` | +19 route registrations |

## 10.2 Phase 4 — ZeroClaw Merge (16 new files)

| File | Lines | Tests |
|------|------:|------:|
| `openfang-types/src/estop.rs` | 126 | 4 |
| `openfang-types/src/observability.rs` | 112 | 2 |
| `openfang-types/src/peripherals.rs` | 155 | 3 |
| `openfang-types/src/sop.rs` | 209 | 4 |
| `openfang-types/src/tunnel.rs` | 109 | 2 |
| `openfang-kernel/src/estop.rs` | 240 | 8 |
| `openfang-kernel/src/health_registry.rs` | 210 | 5 |
| `openfang-kernel/src/sop_engine.rs` | 423 | 4 |
| `openfang-runtime/src/composio.rs` | 240 | 5 |
| `openfang-runtime/src/credential_scrubber.rs` | 162 | 8 |
| `openfang-runtime/src/model_router.rs` | 284 | 8 |
| `openfang-runtime/src/rag.rs` | 268 | 5 |
| `openfang-memory/src/code_graph.rs` | 885 | 12 |
| `openfang-memory/src/postgres.rs` | 237 | 8 |
| `openfang-extensions/src/secret_store.rs` | 262 | 6 |
| `openfang-extensions/src/tunnel.rs` | 235 | 2 |
| `openfang-skills/src/skillforge.rs` | 360 | 4 |
| **Total** | **4,517** | **90** |

## 10.3 Phase 5 — API & UI Integration

| File | Changes |
|------|---------|
| `Cargo.toml` | Added `cron`, `shlex`, `libc`, `open` to workspace deps |
| `openfang-runtime/Cargo.toml` | Fixed `tokio-tungstenite` to workspace |
| `openfang-kernel/Cargo.toml` | Fixed `cron`, `libc` to workspace |
| `openfang-desktop/Cargo.toml` | Fixed `open` to workspace |
| `openfang-api/src/routes.rs` | +15 ZeroClaw route handlers |
| `openfang-api/src/server.rs` | +14 route registrations |
| `openfang-api/static/index_body.html` | +Safety nav + page HTML |
| `openfang-api/static/js/pages/safety.js` | NEW — Safety page JS |
| `openfang-api/static/js/app.js` | Added 'safety' to valid pages |
| `openfang-api/src/webchat.rs` | Included safety.js in build |

\newpage

# Appendix A: Test Count History

| Milestone | Tests | Delta |
|-----------|------:|------:|
| Pre-Phase 1 baseline | 1,744 | — |
| After Phase 1-3 (enterprise) | 1,900 | +156 |
| After Phase 4 (ZeroClaw merge) | 1,978 | +78 |

# Appendix B: Supported Providers

| Provider | Env Variable | Models |
|----------|-------------|--------|
| Groq | `GROQ_API_KEY` | Llama 3.3 70B, Mixtral 8x7B, Gemma 2 9B |
| OpenAI | `OPENAI_API_KEY` | GPT-4o, GPT-4o-mini, o1, o3-mini |
| Anthropic | `ANTHROPIC_API_KEY` | Claude Opus 4.6, Sonnet 4.6, Haiku 4.5 |
| Google | `GOOGLE_API_KEY` | Gemini 2.5 Pro, Gemini 2.5 Flash |
| xAI | `XAI_API_KEY` | Grok-2 |
| Mistral | `MISTRAL_API_KEY` | Mistral Large, Codestral |
| DeepSeek | `DEEPSEEK_API_KEY` | DeepSeek-V3, DeepSeek-R1 |
| Ollama | (local) | Any GGUF model |
| LM Studio | (local) | Any loaded model |

# Appendix C: License

OpenFang is dual-licensed under **Apache-2.0 OR MIT**.

---

*Generated March 2026 — OpenFang v0.3.34 with ZeroClaw Safety Integration*
