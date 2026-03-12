# OpenFang Millionaire Playbook

## The Definitive Guide to Building a Million-Dollar Business with AI Agents

**Version 2.0 | March 2026**

---

# Table of Contents

1. [What is OpenFang?](#1-what-is-openfang)
2. [Quick Start — Zero to Running in 5 Minutes](#2-quick-start)
3. [Top 10 Million-Dollar Use Cases](#3-top-10-use-cases)
4. [Use Case 1: AI Customer Support Agency](#use-case-1)
5. [Use Case 2: Content Factory (Social Media Empire)](#use-case-2)
6. [Use Case 3: AI-Powered Lead Generation Machine](#use-case-3)
7. [Use Case 4: Automated Code Review & DevOps Agency](#use-case-4)
8. [Use Case 5: Multi-Channel AI Sales Team](#use-case-5)
9. [Use Case 6: AI Research & Report Generation Service](#use-case-6)
10. [Use Case 7: Automated Trading & Financial Analysis](#use-case-7)
11. [Use Case 8: AI-Powered SaaS Monitoring Platform](#use-case-8)
12. [Use Case 9: White-Label AI Agent Marketplace](#use-case-9)
13. [Use Case 10: Enterprise AI Operations Center](#use-case-10)
14. [Master Feature Guide — Every Feature Explained](#4-master-feature-guide)
15. [Revenue Models & Pricing Strategies](#5-revenue-models)
16. [Scaling Playbook — From $0 to $1M ARR](#6-scaling-playbook)
17. [API Reference Cheat Sheet](#7-api-cheat-sheet)
18. [Appendix: Full Endpoint Catalog](#appendix)

---

# 1. What is OpenFang?

OpenFang is an **open-source Agent Operating System** — a single Rust binary that lets you create, orchestrate, and monetize AI agents at scale. Think of it as the operating system for AI agents the way Linux is for servers.

### Why OpenFang Makes You Money

| Capability | Business Value |
|---|---|
| **144+ API endpoints** | Build any product on top |
| **44+ channel integrations** | Reach customers everywhere |
| **50+ LLM models** | Use cheapest model per task, maximize margins |
| **Crew orchestration** | Teams of agents = superhuman output |
| **Approval system** | Enterprise-grade human-in-the-loop |
| **Budget controls** | Never overspend on LLM costs |
| **OpenAI-compatible API** | Drop-in replacement for existing apps |
| **A2A protocol** | Federate with other agent systems |
| **MCP support** | Connect to any tool ecosystem |
| **Single binary** | Deploy anywhere in seconds |

### Architecture at a Glance

```
┌─────────────────────────────────────────────────────────────┐
│                    OpenFang Kernel                            │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐       │
│  │  Agents   │ │ Workflows│ │  Crews   │ │ Scheduler│       │
│  └──────────┘ └──────────┘ └──────────┘ └──────────┘       │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐       │
│  │  Memory   │ │  Skills  │ │  Budget  │ │ Approvals│       │
│  └──────────┘ └──────────┘ └──────────┘ └──────────┘       │
├─────────────────────────────────────────────────────────────┤
│  44+ Channels │ 50+ LLMs │ MCP Servers │ A2A Protocol       │
├─────────────────────────────────────────────────────────────┤
│  REST API (144+ endpoints) │ WebSocket │ SSE Streaming       │
├─────────────────────────────────────────────────────────────┤
│  Web Dashboard │ CLI │ OpenAI-Compatible API                 │
└─────────────────────────────────────────────────────────────┘
```

---

# 2. Quick Start — Zero to Running in 5 Minutes

### Step 1: Install & Build

```bash
git clone https://github.com/your-org/openfang.git
cd openfang
cargo build --release -p openfang-cli
```

### Step 2: Configure

```bash
mkdir -p ~/.openfang
cat > ~/.openfang/config.toml << 'EOF'
api_key = "your-dashboard-password"
listen_addr = "127.0.0.1:4200"
log_level = "info"

[budget]
max_daily_usd = 10.0
max_monthly_usd = 100.0
alert_threshold = 0.80
EOF
```

### Step 3: Set Your LLM Provider Key

```bash
# Pick ONE (or multiple for fallback):
export GROQ_API_KEY="gsk_..."        # Free tier: 30 req/min
export ANTHROPIC_API_KEY="sk-ant-..."  # Best quality
export OPENAI_API_KEY="sk-..."         # Most compatible
export GOOGLE_API_KEY="AI..."          # Gemini models
```

### Step 4: Start the Daemon

```bash
./target/release/openfang start &
sleep 5
curl -s http://127.0.0.1:4200/api/health
# {"status":"healthy","version":"0.3.34","uptime_secs":5}
```

### Step 5: Open the Dashboard

Open `http://127.0.0.1:4200` in your browser. You'll see the full management dashboard.

### Step 6: Create Your First Agent

```bash
curl -s -X POST http://127.0.0.1:4200/api/agents \
  -H "Content-Type: application/json" \
  -d '{
    "name": "my-first-agent",
    "system_prompt": "You are a helpful assistant.",
    "model": "groq/llama-3.3-70b-versatile"
  }'
```

### Step 7: Talk to It

```bash
curl -s -X POST http://127.0.0.1:4200/api/agents/AGENT_ID/message \
  -H "Content-Type: application/json" \
  -d '{"message": "Hello! What can you do?"}'
```

**Congratulations — you have a running AI agent OS.**

---

# 3. Top 10 Million-Dollar Use Cases

| # | Use Case | Revenue Model | Target Market | Time to $100K ARR |
|---|---|---|---|---|
| 1 | AI Customer Support Agency | Per-ticket pricing | SMBs | 3-6 months |
| 2 | Content Factory | Monthly retainer | Brands/Creators | 2-4 months |
| 3 | AI Lead Generation Machine | Per-lead pricing | B2B SaaS | 4-6 months |
| 4 | Automated Code Review Agency | Per-repo subscription | Dev teams | 3-6 months |
| 5 | Multi-Channel AI Sales Team | Commission + retainer | E-commerce | 4-8 months |
| 6 | AI Research & Report Service | Per-report pricing | Consulting firms | 2-4 months |
| 7 | Automated Trading Analysis | Subscription | Traders/Funds | 6-12 months |
| 8 | AI SaaS Monitoring Platform | Per-service pricing | SaaS companies | 6-12 months |
| 9 | White-Label AI Marketplace | Platform fee | Agencies | 6-12 months |
| 10 | Enterprise AI Ops Center | Enterprise license | Fortune 500 | 12-18 months |

---

# Use Case 1: AI Customer Support Agency {#use-case-1}

**Revenue potential: $200K-$2M ARR**

### The Business

Offer 24/7 AI customer support to small-medium businesses. Each client gets a dedicated support agent that handles Telegram, Discord, Email, WhatsApp, and web chat simultaneously.

### Step-by-Step Implementation

#### Step 1: Create a Support Agent Template

```bash
curl -s -X POST http://127.0.0.1:4200/api/templates \
  -H "Content-Type: application/json" \
  -d '{
    "name": "customer-support-pro",
    "system_prompt": "You are a professional customer support agent for {{company_name}}. Your knowledge base: {{knowledge_base}}. Rules: 1) Always be polite and helpful. 2) If you cannot resolve, escalate to human. 3) Never share internal data. 4) Track ticket status. Company products: {{products}}.",
    "model": "groq/llama-3.3-70b-versatile",
    "tool_profile": "messaging",
    "tags": ["support", "customer-facing"]
  }'
```

#### Step 2: Spawn Per-Client Agents from Template

```bash
curl -s -X POST http://127.0.0.1:4200/api/templates/customer-support-pro/spawn \
  -H "Content-Type: application/json" \
  -d '{
    "name": "acme-support",
    "variables": {
      "company_name": "Acme Corp",
      "knowledge_base": "Acme sells widgets. Returns within 30 days. Shipping: 3-5 business days.",
      "products": "Widget Pro ($99), Widget Lite ($49), Widget Enterprise (custom pricing)"
    }
  }'
```

#### Step 3: Connect Multiple Channels

```bash
# Telegram
curl -s -X POST http://127.0.0.1:4200/api/channels/telegram/configure \
  -H "Content-Type: application/json" \
  -d '{"bot_token": "123456:ABC-DEF"}'

# Discord
curl -s -X POST http://127.0.0.1:4200/api/channels/discord/configure \
  -H "Content-Type: application/json" \
  -d '{"bot_token": "MTIz...", "guild_id": "9876543210"}'

# Email
curl -s -X POST http://127.0.0.1:4200/api/channels/email/configure \
  -H "Content-Type: application/json" \
  -d '{
    "imap_host": "imap.gmail.com",
    "smtp_host": "smtp.gmail.com",
    "email": "support@acme.com",
    "password": "app-password"
  }'

# WhatsApp
curl -s -X POST http://127.0.0.1:4200/api/channels/whatsapp/qr/start
# Then scan QR code from dashboard
```

#### Step 4: Bind Agent to Channels

```bash
curl -s -X POST http://127.0.0.1:4200/api/bindings \
  -H "Content-Type: application/json" \
  -d '{
    "agent_id": "ACME_AGENT_ID",
    "channels": ["telegram", "discord", "email", "whatsapp"]
  }'
```

#### Step 5: Set Budget Controls

```bash
curl -s -X PUT http://127.0.0.1:4200/api/budget/agents/ACME_AGENT_ID \
  -H "Content-Type: application/json" \
  -d '{
    "max_daily_usd": 5.0,
    "max_monthly_usd": 100.0
  }'
```

#### Step 6: Enable Approval for Sensitive Actions

```bash
# Require human approval before executing refunds or sharing internal info
curl -s -X POST http://127.0.0.1:4200/api/approvals \
  -H "Content-Type: application/json" \
  -d '{
    "agent_id": "ACME_AGENT_ID",
    "tools": ["shell_exec", "channel_send"],
    "auto_approve_safe": true
  }'
```

#### Step 7: Schedule Daily Reports

```bash
curl -s -X POST http://127.0.0.1:4200/api/cron/jobs \
  -H "Content-Type: application/json" \
  -d '{
    "agent_id": "ACME_AGENT_ID",
    "cron_expr": "0 9 * * *",
    "prompt": "Generate a daily support report: tickets handled, common issues, escalations needed. Send to the Telegram channel.",
    "name": "daily-support-report"
  }'
```

### Pricing Model

| Plan | Price | Included |
|------|-------|----------|
| Starter | $299/mo | 1 agent, 2 channels, 500 tickets/mo |
| Growth | $799/mo | 3 agents, 5 channels, 2,000 tickets/mo |
| Enterprise | $2,499/mo | Unlimited agents, all channels, priority support |

### Cost Structure (Your Costs)

- Groq Llama 70B: ~$0.001 per ticket (essentially free)
- Server: $20/mo VPS
- **Margin: 95%+**

---

# Use Case 2: Content Factory (Social Media Empire) {#use-case-2}

**Revenue potential: $300K-$1M ARR**

### The Business

Run an AI content agency that produces social media posts, blog articles, newsletters, and video scripts for multiple brands simultaneously. Each brand gets a dedicated content crew.

### Step-by-Step Implementation

#### Step 1: Create Specialized Content Agents

```bash
# Researcher agent
curl -s -X POST http://127.0.0.1:4200/api/agents \
  -H "Content-Type: application/json" \
  -d '{
    "name": "trend-researcher",
    "system_prompt": "You are a trend researcher. Find viral topics, trending hashtags, and content opportunities. Use web_search to find current trends. Always cite sources.",
    "model": "groq/llama-3.3-70b-versatile",
    "tool_profile": "research"
  }'

# Writer agent
curl -s -X POST http://127.0.0.1:4200/api/agents \
  -H "Content-Type: application/json" \
  -d '{
    "name": "content-writer",
    "system_prompt": "You are an expert social media copywriter. You write engaging, viral content. Always match the brand voice. Include relevant hashtags. Keep posts concise and punchy.",
    "model": "anthropic/claude-sonnet-4-20250514",
    "tool_profile": "research"
  }'

# Editor/Reviewer agent
curl -s -X POST http://127.0.0.1:4200/api/agents \
  -H "Content-Type: application/json" \
  -d '{
    "name": "content-editor",
    "system_prompt": "You are a senior content editor. Review content for: brand consistency, engagement potential, factual accuracy, grammar, platform optimization. Rate each piece 1-10 and suggest improvements.",
    "model": "anthropic/claude-sonnet-4-20250514",
    "tool_profile": "messaging"
  }'
```

#### Step 2: Create a Content Crew

```bash
curl -s -X POST http://127.0.0.1:4200/api/crews \
  -H "Content-Type: application/json" \
  -d '{
    "name": "content-factory",
    "description": "Multi-agent content production team",
    "members": [
      {"agent_id": "WRITER_ID", "role": "leader"},
      {"agent_id": "RESEARCHER_ID", "role": "worker"},
      {"agent_id": "EDITOR_ID", "role": "reviewer"}
    ]
  }'
```

#### Step 3: Run a Content Production Task

```bash
curl -s -X POST http://127.0.0.1:4200/api/crews/CREW_ID/task \
  -H "Content-Type: application/json" \
  -d '{
    "input": "Create a week of social media content (7 posts) for a SaaS startup that sells project management tools. Target audience: startup founders and product managers. Platforms: Twitter/X, LinkedIn, Instagram. Include: hooks, body copy, hashtags, and best posting times."
  }'
```

The crew works like this:
1. **Leader (Writer)** decomposes into subtasks: "Research trending PM topics", "Write 7 posts"
2. **Worker (Researcher)** finds trending topics via `web_search`
3. **Reviewer (Editor)** checks quality and brand voice
4. **Leader** synthesizes the final content calendar

#### Step 4: Use Scratchpad for Brand Guidelines

```bash
# Store brand voice guide in shared scratchpad
curl -s -X PUT http://127.0.0.1:4200/api/crews/CREW_ID/scratchpad/brand_voice \
  -H "Content-Type: application/json" \
  -d '{
    "value": {
      "tone": "professional but friendly",
      "avoid": ["jargon", "clickbait", "negative language"],
      "emojis": "minimal, max 2 per post",
      "hashtags": "3-5 per post",
      "cta": "always include a soft call-to-action"
    },
    "agent_id": "WRITER_ID"
  }'
```

#### Step 5: Schedule Automated Content Runs

```bash
# Every Monday at 6 AM — generate the week's content
curl -s -X POST http://127.0.0.1:4200/api/cron/jobs \
  -H "Content-Type: application/json" \
  -d '{
    "agent_id": "WRITER_ID",
    "cron_expr": "0 6 * * 1",
    "prompt": "Generate this weeks content calendar. Research trending topics first, then create 7 posts for each platform (Twitter, LinkedIn, Instagram). Use the brand voice guidelines from the scratchpad.",
    "name": "weekly-content-gen"
  }'
```

#### Step 6: Auto-Publish via Channel Integration

```bash
# Connect to social platforms via webhooks or direct integration
curl -s -X POST http://127.0.0.1:4200/api/channels/slack/configure \
  -H "Content-Type: application/json" \
  -d '{"webhook_url": "https://hooks.slack.com/services/T.../B.../xxx"}'
```

### Pricing Model

| Plan | Price | Deliverables |
|------|-------|-------------|
| Solo Creator | $499/mo | 30 posts/mo, 2 platforms |
| Growth Brand | $1,499/mo | 90 posts/mo, 4 platforms, blog posts |
| Agency | $3,999/mo | 300+ posts/mo, all platforms, video scripts |

---

# Use Case 3: AI-Powered Lead Generation Machine {#use-case-3}

**Revenue potential: $500K-$3M ARR**

### The Business

Build an automated B2B lead generation system that researches prospects, enriches data, crafts personalized outreach, and manages follow-ups across email and LinkedIn.

### Step-by-Step Implementation

#### Step 1: Create the Lead Gen Crew

```bash
# Prospector — finds leads
curl -s -X POST http://127.0.0.1:4200/api/agents \
  -H "Content-Type: application/json" \
  -d '{
    "name": "prospector",
    "system_prompt": "You are a B2B lead researcher. Given an ICP (Ideal Customer Profile), use web_search to find companies and decision-makers that match. Return structured JSON with: company_name, website, contact_name, title, linkedin_url, company_size, industry.",
    "model": "groq/llama-3.3-70b-versatile",
    "tool_profile": "research"
  }'

# Enricher — researches each lead deeply
curl -s -X POST http://127.0.0.1:4200/api/agents \
  -H "Content-Type: application/json" \
  -d '{
    "name": "lead-enricher",
    "system_prompt": "You are a lead enrichment specialist. Given a company name and contact, research: recent news, funding rounds, tech stack, pain points, competitors. Output a detailed lead profile with personalization hooks.",
    "model": "groq/llama-3.3-70b-versatile",
    "tool_profile": "research"
  }'

# Copywriter — crafts personalized outreach
curl -s -X POST http://127.0.0.1:4200/api/agents \
  -H "Content-Type: application/json" \
  -d '{
    "name": "outreach-writer",
    "system_prompt": "You are a cold email expert with 95%+ open rates. Write hyper-personalized outreach emails. Rules: 1) Under 150 words. 2) Reference specific company details. 3) Clear value proposition. 4) Soft CTA. 5) No spam triggers. 6) Sound human, not AI.",
    "model": "anthropic/claude-sonnet-4-20250514",
    "tool_profile": "messaging"
  }'

# Create the crew
curl -s -X POST http://127.0.0.1:4200/api/crews \
  -H "Content-Type: application/json" \
  -d '{
    "name": "lead-gen-machine",
    "description": "Automated B2B lead generation pipeline",
    "members": [
      {"agent_id": "OUTREACH_WRITER_ID", "role": "leader"},
      {"agent_id": "PROSPECTOR_ID", "role": "worker"},
      {"agent_id": "ENRICHER_ID", "role": "worker"}
    ]
  }'
```

#### Step 2: Define Your ICP and Run

```bash
curl -s -X POST http://127.0.0.1:4200/api/crews/CREW_ID/task \
  -H "Content-Type: application/json" \
  -d '{
    "input": "Find 20 Series A-C SaaS startups in the developer tools space with 50-200 employees. For each, find the VP of Engineering or CTO. Research each company deeply and craft a personalized cold email offering our AI code review service."
  }'
```

#### Step 3: Use Workflows for Multi-Step Pipelines

```bash
curl -s -X POST http://127.0.0.1:4200/api/workflows \
  -H "Content-Type: application/json" \
  -d '{
    "name": "lead-pipeline",
    "description": "Research → Enrich → Write → Review",
    "steps": [
      {
        "name": "prospect",
        "agent_name": "prospector",
        "prompt": "Find 10 companies matching this ICP: {{input}}",
        "output_var": "prospects"
      },
      {
        "name": "enrich",
        "agent_name": "lead-enricher",
        "prompt": "Enrich these prospects with detailed research: {{prospects}}",
        "output_var": "enriched"
      },
      {
        "name": "write",
        "agent_name": "outreach-writer",
        "prompt": "Write personalized cold emails for each: {{enriched}}",
        "output_var": "emails"
      }
    ]
  }'
```

#### Step 4: Schedule Daily Prospecting

```bash
curl -s -X POST http://127.0.0.1:4200/api/cron/jobs \
  -H "Content-Type: application/json" \
  -d '{
    "agent_id": "PROSPECTOR_ID",
    "cron_expr": "0 7 * * 1-5",
    "prompt": "Find 10 new leads matching our ICP. Exclude companies we have already contacted (check scratchpad for contacted_companies list).",
    "name": "daily-prospecting"
  }'
```

### Pricing: $0.50-$5.00 per qualified lead. 1,000 leads/month = $5,000/month per client.

---

# Use Case 4: Automated Code Review & DevOps Agency {#use-case-4}

**Revenue potential: $200K-$1M ARR**

### Step-by-Step Implementation

#### Step 1: Create Code Review Agents

```bash
# Senior reviewer
curl -s -X POST http://127.0.0.1:4200/api/agents \
  -H "Content-Type: application/json" \
  -d '{
    "name": "code-reviewer",
    "system_prompt": "You are a senior software engineer reviewing code. Check for: security vulnerabilities (OWASP Top 10), performance issues, code smells, missing error handling, race conditions, and best practice violations. Use file_read to examine code. Rate severity: Critical/High/Medium/Low.",
    "model": "anthropic/claude-sonnet-4-20250514",
    "tool_profile": "coding"
  }'

# DevOps agent
curl -s -X POST http://127.0.0.1:4200/api/agents \
  -H "Content-Type: application/json" \
  -d '{
    "name": "devops-agent",
    "system_prompt": "You are a DevOps engineer. Monitor CI/CD pipelines, analyze build failures, suggest infrastructure improvements. Use shell_exec for system checks.",
    "model": "groq/llama-3.3-70b-versatile",
    "tool_profile": "automation"
  }'
```

#### Step 2: Set Up Webhook for GitHub PRs

```bash
# Create webhook endpoint
curl -s -X POST http://127.0.0.1:4200/api/webhooks \
  -H "Content-Type: application/json" \
  -d '{
    "name": "github-pr-review",
    "agent_id": "CODE_REVIEWER_ID",
    "prompt_template": "Review this pull request:\nTitle: {{title}}\nDescription: {{body}}\nChanged files: {{files}}\n\nProvide a detailed code review with severity ratings."
  }'
# Returns a webhook URL: /hooks/ingress/{id}
# Point GitHub webhook to: http://your-server:4200/hooks/ingress/{id}
```

#### Step 3: Use Browser Automation for Dashboard Monitoring

```bash
curl -s -X POST http://127.0.0.1:4200/api/agents/DEVOPS_ID/message \
  -H "Content-Type: application/json" \
  -d '{
    "message": "Navigate to our Grafana dashboard at http://grafana.internal/d/api-latency, take a screenshot, and analyze if there are any latency spikes above 500ms in the last hour."
  }'
```

#### Step 4: Code Knowledge Graph

The Code Graph feature indexes your codebase structure:
```bash
# Check code graph stats
curl -s http://127.0.0.1:4200/api/code-graph/stats
```

Agents use `knowledge_query` to understand:
- Function call chains
- Import dependencies
- Which files implement which traits
- Impact analysis for changes

### Pricing: $99-$499/mo per repository

---

# Use Case 5: Multi-Channel AI Sales Team {#use-case-5}

**Revenue potential: $500K-$2M ARR**

### Step-by-Step Implementation

#### Step 1: Create Sales Team Crew

```bash
# SDR agent (outbound prospecting)
curl -s -X POST http://127.0.0.1:4200/api/agents \
  -H "Content-Type: application/json" \
  -d '{
    "name": "sdr-bot",
    "system_prompt": "You are an SDR. Qualify inbound leads by asking: budget, authority, need, timeline (BANT). Be conversational, not robotic. If qualified, schedule a demo call. Track all interactions in memory.",
    "model": "groq/llama-3.3-70b-versatile",
    "tool_profile": "messaging"
  }'

# Product specialist (answers technical questions)
curl -s -X POST http://127.0.0.1:4200/api/agents \
  -H "Content-Type: application/json" \
  -d '{
    "name": "product-specialist",
    "system_prompt": "You are a product expert. Answer detailed technical questions about our product. Use RAG to search product docs. Always be accurate — never guess.",
    "model": "anthropic/claude-sonnet-4-20250514",
    "tool_profile": "research"
  }'
```

#### Step 2: Connect All Sales Channels

```bash
# Website chat (via WebSocket)
# Dashboard at http://127.0.0.1:4200 already provides this

# Telegram for customer inquiries
curl -s -X POST http://127.0.0.1:4200/api/channels/telegram/configure \
  -H "Content-Type: application/json" \
  -d '{"bot_token": "BOT_TOKEN"}'

# Email for formal communications
curl -s -X POST http://127.0.0.1:4200/api/channels/email/configure \
  -H "Content-Type: application/json" \
  -d '{"imap_host": "imap.gmail.com", "smtp_host": "smtp.gmail.com", "email": "sales@company.com", "password": "app-pwd"}'

# Discord for community sales
curl -s -X POST http://127.0.0.1:4200/api/channels/discord/configure \
  -H "Content-Type: application/json" \
  -d '{"bot_token": "DISCORD_TOKEN"}'
```

#### Step 3: Use Agent Memory for CRM

```bash
# Store lead info in agent memory
curl -s -X PUT http://127.0.0.1:4200/api/memory/agents/SDR_ID/kv/lead_john_doe \
  -H "Content-Type: application/json" \
  -d '{"value": {"name": "John Doe", "company": "Acme", "stage": "qualified", "budget": "$10k", "next_step": "demo scheduled March 15"}}'

# Retrieve later
curl -s http://127.0.0.1:4200/api/memory/agents/SDR_ID/kv/lead_john_doe
```

#### Step 4: Trigger-Based Follow-Ups

```bash
# Create event trigger: when a lead goes quiet for 3 days, send follow-up
curl -s -X POST http://127.0.0.1:4200/api/triggers \
  -H "Content-Type: application/json" \
  -d '{
    "agent_id": "SDR_ID",
    "pattern": {"type": "system", "keywords": ["follow_up_due"]},
    "prompt": "Check all leads in memory. For any lead with no interaction in 3+ days, send a friendly follow-up message via their preferred channel."
  }'
```

---

# Use Case 6: AI Research & Report Generation Service {#use-case-6}

**Revenue potential: $300K-$1M ARR**

### Step-by-Step Implementation

#### Step 1: Build a Research Crew

```bash
# Deep researcher
curl -s -X POST http://127.0.0.1:4200/api/agents \
  -H "Content-Type: application/json" \
  -d '{
    "name": "deep-researcher",
    "system_prompt": "You are a senior research analyst. Conduct thorough research using web_search and web_fetch. Always verify facts from multiple sources. Cite every claim. Structure findings with clear headers.",
    "model": "anthropic/claude-sonnet-4-20250514",
    "tool_profile": "research"
  }'

# Data analyst
curl -s -X POST http://127.0.0.1:4200/api/agents \
  -H "Content-Type: application/json" \
  -d '{
    "name": "data-analyst",
    "system_prompt": "You analyze data and create insights. Extract numbers, trends, and patterns from research. Create tables, comparisons, and recommendations. Use shell_exec for data processing when needed.",
    "model": "groq/llama-3.3-70b-versatile",
    "tool_profile": "coding"
  }'

# Report writer
curl -s -X POST http://127.0.0.1:4200/api/agents \
  -H "Content-Type: application/json" \
  -d '{
    "name": "report-writer",
    "system_prompt": "You write professional business reports. Combine research and analysis into polished, executive-ready documents. Include: executive summary, methodology, findings, recommendations, appendix.",
    "model": "anthropic/claude-sonnet-4-20250514",
    "tool_profile": "coding"
  }'

# Research crew
curl -s -X POST http://127.0.0.1:4200/api/crews \
  -H "Content-Type: application/json" \
  -d '{
    "name": "research-team",
    "description": "Deep research → analysis → report generation",
    "members": [
      {"agent_id": "REPORT_WRITER_ID", "role": "leader"},
      {"agent_id": "RESEARCHER_ID", "role": "worker"},
      {"agent_id": "ANALYST_ID", "role": "worker"}
    ]
  }'
```

#### Step 2: Run Research Tasks

```bash
curl -s -X POST http://127.0.0.1:4200/api/crews/CREW_ID/task \
  -H "Content-Type: application/json" \
  -d '{
    "input": "Create a comprehensive market analysis report on the AI Agent market in 2026. Include: market size, key players (OpenAI, Anthropic, Google, open-source), growth projections, adoption trends by industry, pricing models, and investment activity. Target audience: venture capital firm partners."
  }'
```

#### Step 3: Use RAG for Document-Enriched Research

```bash
# Query existing document store
curl -s -X POST http://127.0.0.1:4200/api/rag/query \
  -H "Content-Type: application/json" \
  -d '{"query": "AI agent market size 2026", "top_k": 5}'
```

### Pricing: $500-$5,000 per report. 20 reports/month = $10K-$100K/month.

---

# Use Case 7: Automated Trading & Financial Analysis {#use-case-7}

**Revenue potential: $200K-$5M ARR**

### Step-by-Step Implementation

#### Step 1: Create Analysis Agents

```bash
# Market analyst
curl -s -X POST http://127.0.0.1:4200/api/agents \
  -H "Content-Type: application/json" \
  -d '{
    "name": "market-analyst",
    "system_prompt": "You are a quantitative market analyst. Monitor financial news, earnings reports, and market data. Identify patterns, anomalies, and opportunities. Always include risk assessment. Use web_search for real-time data.",
    "model": "anthropic/claude-sonnet-4-20250514",
    "tool_profile": "research"
  }'

# Risk assessor
curl -s -X POST http://127.0.0.1:4200/api/agents \
  -H "Content-Type: application/json" \
  -d '{
    "name": "risk-assessor",
    "system_prompt": "You are a risk management specialist. Evaluate every trade suggestion for: drawdown risk, volatility exposure, correlation risk, black swan scenarios. Score risk 1-10. Recommend position sizing.",
    "model": "groq/llama-3.3-70b-versatile",
    "tool_profile": "research"
  }'
```

#### Step 2: Schedule Regular Analysis

```bash
# Pre-market analysis every morning
curl -s -X POST http://127.0.0.1:4200/api/cron/jobs \
  -H "Content-Type: application/json" \
  -d '{
    "agent_id": "ANALYST_ID",
    "cron_expr": "0 6 * * 1-5",
    "prompt": "Analyze pre-market conditions: futures, overnight news, earnings calendar, key economic data releases today. Identify top 3 opportunities and top 3 risks. Send summary to Telegram.",
    "name": "premarket-brief"
  }'

# Hourly market pulse
curl -s -X POST http://127.0.0.1:4200/api/cron/jobs \
  -H "Content-Type: application/json" \
  -d '{
    "agent_id": "ANALYST_ID",
    "cron_expr": "0 * 9-16 * * 1-5",
    "prompt": "Quick market pulse: major moves, volume spikes, sector rotation. Alert only if something unusual is happening.",
    "name": "hourly-pulse"
  }'
```

#### Step 3: E-Stop for Safety

```bash
# Emergency stop if market crashes — halt all agent activity
curl -s -X POST http://127.0.0.1:4200/api/estop/engage \
  -H "Content-Type: application/json" \
  -d '{"level": "halt_all"}'

# Resume after review
curl -s -X POST http://127.0.0.1:4200/api/estop/resume \
  -H "Content-Type: application/json" \
  -d '{"level": "halt_all"}'
```

### Pricing: $199-$999/mo subscription. 500 subscribers = $100K-$500K/month.

---

# Use Case 8: AI-Powered SaaS Monitoring Platform {#use-case-8}

**Revenue potential: $300K-$2M ARR**

### Step-by-Step Implementation

#### Step 1: Create Monitoring Agents

```bash
# Site monitor (browser-based)
curl -s -X POST http://127.0.0.1:4200/api/agents \
  -H "Content-Type: application/json" \
  -d '{
    "name": "site-monitor",
    "system_prompt": "You monitor websites for uptime, performance, and visual regressions. Use browser_navigate to visit URLs, browser_screenshot to capture state, and compare against baselines. Alert on: downtime, slow load (>3s), layout breaks, SSL errors.",
    "model": "groq/llama-3.3-70b-versatile",
    "tool_profile": "automation"
  }'

# API monitor
curl -s -X POST http://127.0.0.1:4200/api/agents \
  -H "Content-Type: application/json" \
  -d '{
    "name": "api-monitor",
    "system_prompt": "You monitor API endpoints. Use web_fetch to test endpoints. Check: response time, status codes, response schema validity, rate limits. Alert on: 5xx errors, timeout, schema changes, performance degradation.",
    "model": "groq/llama-3.3-70b-versatile",
    "tool_profile": "research"
  }'
```

#### Step 2: Schedule Health Checks

```bash
# Every 5 minutes — check critical endpoints
curl -s -X POST http://127.0.0.1:4200/api/cron/jobs \
  -H "Content-Type: application/json" \
  -d '{
    "agent_id": "API_MONITOR_ID",
    "cron_expr": "*/5 * * * *",
    "prompt": "Check all monitored endpoints from scratchpad. For any failures, send alert to Telegram and Slack with details.",
    "name": "health-check-5min"
  }'
```

#### Step 3: Store Monitoring Targets in Scratchpad

```bash
curl -s -X PUT http://127.0.0.1:4200/api/crews/MONITOR_CREW_ID/scratchpad/endpoints \
  -H "Content-Type: application/json" \
  -d '{
    "value": [
      {"url": "https://api.client1.com/health", "expected_status": 200, "max_ms": 500},
      {"url": "https://api.client2.com/v1/status", "expected_status": 200, "max_ms": 1000},
      {"url": "https://client3.com", "type": "website", "check_ssl": true}
    ],
    "agent_id": "API_MONITOR_ID"
  }'
```

### Pricing: $29-$299/mo per monitored service.

---

# Use Case 9: White-Label AI Agent Marketplace {#use-case-9}

**Revenue potential: $500K-$5M ARR**

### The Business

Use OpenFang's Skills, Hands, and ClawHub integration to run a marketplace where developers publish AI agent templates and businesses buy them.

### Step-by-Step Implementation

#### Step 1: Use the Built-in Marketplace

```bash
# Search ClawHub marketplace
curl -s http://127.0.0.1:4200/api/clawhub/search?q=customer+support

# Browse by category
curl -s http://127.0.0.1:4200/api/clawhub/browse

# Install a skill
curl -s -X POST http://127.0.0.1:4200/api/clawhub/install \
  -H "Content-Type: application/json" \
  -d '{"slug": "awesome-support-skill"}'
```

#### Step 2: Create Custom Skills for Your Marketplace

```bash
curl -s -X POST http://127.0.0.1:4200/api/skills/create \
  -H "Content-Type: application/json" \
  -d '{
    "name": "ecommerce-support",
    "description": "AI customer support optimized for e-commerce",
    "type": "prompt",
    "system_prompt_injection": "You specialize in e-commerce support: order tracking, returns, product recommendations, shipping inquiries.",
    "tools": [
      {
        "name": "track_order",
        "description": "Look up order status",
        "parameters": {"type": "object", "properties": {"order_id": {"type": "string"}}}
      }
    ]
  }'
```

#### Step 3: Use Hands for Pre-Built Autonomous Agents

```bash
# List available hands
curl -s http://127.0.0.1:4200/api/hands

# Activate a hand
curl -s -X POST http://127.0.0.1:4200/api/hands/social-media-manager/activate \
  -H "Content-Type: application/json" \
  -d '{"config": {"platforms": ["twitter", "linkedin"], "posting_frequency": "daily"}}'
```

#### Step 4: Expose via OpenAI-Compatible API

```bash
# Your customers can use standard OpenAI SDK
curl -s http://127.0.0.1:4200/v1/models
curl -s -X POST http://127.0.0.1:4200/v1/chat/completions \
  -H "Content-Type: application/json" \
  -d '{
    "model": "openfang/customer-support",
    "messages": [{"role": "user", "content": "Track order #12345"}]
  }'
```

### Revenue: 20% platform fee on all transactions. 1,000 active users x $50/mo average = $600K ARR.

---

# Use Case 10: Enterprise AI Operations Center {#use-case-10}

**Revenue potential: $1M-$10M ARR**

### The Business

Sell OpenFang as a managed enterprise AI platform with governance, compliance, and audit capabilities.

### Step-by-Step Implementation

#### Step 1: Security-First Configuration

```bash
cat >> ~/.openfang/config.toml << 'EOF'

[approval]
require_approval = ["shell_exec", "web_fetch", "file_write"]
timeout_secs = 300
auto_approve_autonomous = false

[budget]
max_daily_usd = 500.0
max_monthly_usd = 10000.0
alert_threshold = 0.70

[guardrails]
block_patterns = ["DROP TABLE", "rm -rf", "eval(", "exec("]
max_output_tokens = 4096
EOF
```

#### Step 2: Enable Full Audit Trail

```bash
# Query audit log
curl -s http://127.0.0.1:4200/api/audit/recent?limit=100

# Verify tamper-proof integrity
curl -s http://127.0.0.1:4200/api/audit/verify
# {"verified": true, "chain_length": 15234, "root_hash": "abc123..."}

# Search audit by criteria
curl -s "http://127.0.0.1:4200/api/audit/query?agent_id=X&action=tool_call&from=2026-03-01"
```

#### Step 3: Credential Scrubbing (Prevent Data Leaks)

```bash
# Test credential scrubber
curl -s -X POST http://127.0.0.1:4200/api/credential-scrubber/test \
  -H "Content-Type: application/json" \
  -d '{"text": "My API key is sk-ant-api03-abc123 and my password is hunter2"}'
# Returns: scrubbed text with keys redacted

# The scrubber runs automatically on all LLM inputs/outputs
```

#### Step 4: Secret Store for Enterprise Credentials

```bash
# Check secret store status
curl -s http://127.0.0.1:4200/api/secret-store/status
# Encrypted with ChaCha20-Poly1305, keys persisted to disk
```

#### Step 5: Health Monitoring Dashboard

```bash
# Component health
curl -s http://127.0.0.1:4200/api/health-registry

# Prometheus metrics (connect to Grafana)
curl -s http://127.0.0.1:4200/api/metrics

# Detailed system health
curl -s http://127.0.0.1:4200/api/health/detail
```

#### Step 6: A2A Federation (Connect to Client AI Systems)

```bash
# Discover client's agent
curl -s -X POST http://127.0.0.1:4200/api/a2a/discover \
  -H "Content-Type: application/json" \
  -d '{"url": "https://client-system.com/.well-known/agent.json"}'

# Send task to external agent
curl -s -X POST http://127.0.0.1:4200/api/a2a/send \
  -H "Content-Type: application/json" \
  -d '{
    "agent_url": "https://client-system.com",
    "task": "Process invoice #INV-2026-001"
  }'
```

#### Step 7: Multi-Instance Networking (OFP)

```bash
# Check peer network
curl -s http://127.0.0.1:4200/api/network/status
curl -s http://127.0.0.1:4200/api/peers

# Agents on different machines can communicate via OFP mesh
```

### Pricing: $5,000-$50,000/mo enterprise license with SLA.

---

# 4. Master Feature Guide — Every Feature Explained {#4-master-feature-guide}

## Agent Management

| Feature | How to Use | Business Value |
|---------|-----------|---------------|
| **Create Agent** | `POST /api/agents` | Core building block — each agent is a revenue unit |
| **Agent Templates** | `POST /api/templates` → `POST /api/templates/{name}/spawn` | Standardize offerings, instant deployment per client |
| **Agent Cloning** | `POST /api/agents/{id}/clone` | Duplicate a tuned agent for a new client in 1 API call |
| **Agent Modes** | Observe / Assist / Full | Control risk: read-only agents for monitoring, full agents for automation |
| **Tool Profiles** | minimal / coding / research / messaging / automation / full | Match tools to agent purpose — minimize attack surface |
| **Model Selection** | `PUT /api/agents/{id}/model` | Use cheap models for simple tasks, premium for complex — optimize margins |
| **Agent Files** | `PUT /api/agents/{id}/files/{name}` | Give agents knowledge bases, configs, reference docs |

## Crew Orchestration

| Feature | How to Use | Business Value |
|---------|-----------|---------------|
| **Create Crew** | `POST /api/crews` with leader + workers | Teams produce higher quality than single agents |
| **Run Crew Task** | `POST /api/crews/{id}/task` | One API call triggers multi-agent pipeline |
| **Shared Scratchpad** | `PUT /api/crews/{id}/scratchpad/{key}` | Agents share context without message passing |
| **Role-Based Access** | Leader=ReadWrite, Reviewer=ReadOnly | Prevent reviewers from corrupting shared state |
| **Task History** | `GET /api/crews/{id}/tasks` | Track all crew work for billing and quality |

## Workflow Engine

| Feature | How to Use | Business Value |
|---------|-----------|---------------|
| **Sequential Steps** | `"mode": "sequential"` | Chain agents: research → write → review |
| **Fan-Out** | `"mode": "fan_out"` then `"mode": "collect"` | Parallel processing: 5 agents research simultaneously |
| **Conditional** | `"mode": "conditional", "condition": "keyword"` | Branch logic: only run review if output contains "error" |
| **Loop** | `"mode": "loop", "until": "approved"` | Iterate until quality threshold met |
| **Variables** | `"output_var": "research"` then `{{research}}` | Pass data between steps |
| **Error Handling** | `"error_mode": "skip"` or `"retry"` | Resilient pipelines that don't break on one failure |

## Scheduling & Automation

| Feature | How to Use | Business Value |
|---------|-----------|---------------|
| **Cron Jobs** | `POST /api/cron/jobs` with cron expression | Automated recurring tasks — no human intervention |
| **One-Shot Schedules** | `POST /api/schedules` with timestamp | Delayed execution — schedule a report for Friday |
| **Interval Schedules** | `"every_secs": 300` | Every-5-minute monitoring |
| **Max Concurrent** | Config setting | Prevent resource exhaustion |

## 44+ Channel Integrations

| Channel | Config Endpoint | Best For |
|---------|----------------|----------|
| **Telegram** | `/api/channels/telegram/configure` | Customer support, notifications |
| **Discord** | `/api/channels/discord/configure` | Community management |
| **Slack** | `/api/channels/slack/configure` | Team collaboration, internal bots |
| **WhatsApp** | `/api/channels/whatsapp/qr/start` | Customer-facing businesses |
| **Email** | `/api/channels/email/configure` | Professional communications |
| **Teams** | `/api/channels/teams/configure` | Enterprise environments |
| **Signal** | `/api/channels/signal/configure` | Privacy-focused users |
| **Matrix** | `/api/channels/matrix/configure` | Open-source communities |
| **LinkedIn** | `/api/channels/linkedin/configure` | B2B outreach |
| **Reddit** | `/api/channels/reddit/configure` | Community engagement |
| + 34 more | Same pattern | Any messaging platform |

## Security & Governance

| Feature | How to Use | Business Value |
|---------|-----------|---------------|
| **Approval Gates** | `POST /api/approvals` | Human-in-the-loop for risky actions |
| **Budget Controls** | `PUT /api/budget` | Never exceed spending limits |
| **E-Stop** | `POST /api/estop/engage` | Emergency halt all agents instantly |
| **Credential Scrubber** | Automatic — always on | Prevent API key leaks to LLMs |
| **Secret Store** | Encrypted at rest | Secure credential management |
| **Audit Trail** | `GET /api/audit/recent` | Tamper-proof activity log for compliance |
| **Taint Tracking** | Automatic | Block shell injection attacks |
| **PII Redaction** | `POST /api/pii/scan` | GDPR/CCPA compliance |

## Model & Cost Optimization

| Feature | How to Use | Business Value |
|---------|-----------|---------------|
| **50+ Models** | `GET /api/models` | Pick the right model for each task |
| **Model Router** | Automatic routing by complexity | Simple queries → cheap model, complex → premium |
| **Fallback Chains** | Config: `fallback_provider` | Auto-switch if primary LLM is down |
| **Per-Agent Budgets** | `PUT /api/budget/agents/{id}` | Isolate costs per client/agent |
| **Usage Analytics** | `GET /api/usage/by-model` | Optimize spend by seeing which models cost most |

---

# 5. Revenue Models & Pricing Strategies {#5-revenue-models}

## Model 1: Per-Agent SaaS (Most Common)

```
Free Tier:  1 agent, 100 messages/day, 2 channels
Starter:    $49/mo  — 3 agents, 1,000 msgs/day, 5 channels
Pro:        $199/mo — 10 agents, unlimited msgs, all channels, crews
Enterprise: $999/mo — unlimited everything, SSO, audit, SLA
```

**Your cost per user**: $2-10/mo (LLM costs on Groq)
**Margin**: 85-95%

## Model 2: Usage-Based (Maximizes Revenue)

```
$0.01 per message processed
$0.10 per crew task executed
$0.05 per workflow run
$1.00 per scheduled report generated
```

## Model 3: Managed Service (Highest Value)

```
Setup fee: $2,000-$10,000
Monthly retainer: $1,000-$5,000
Includes: Custom agent development, channel setup, monitoring
```

## Model 4: Platform/Marketplace (Highest Scale)

```
20% fee on all skill/hand transactions
Featured listings: $99/mo
Enterprise marketplace license: $5,000/mo
```

## Cost Optimization Tips

1. **Use Groq for 90% of tasks** — free tier: 30 req/min, paid: $0.05/M tokens
2. **Route only complex tasks to Claude/GPT** — use Model Router
3. **Cache common responses** — same question = cached answer, $0 cost
4. **Set per-agent budgets** — prevent runaway costs
5. **Use smaller models for classification/routing** — Llama 8B for intent detection, 70B for generation

---

# 6. Scaling Playbook — From $0 to $1M ARR {#6-scaling-playbook}

## Month 1-2: Foundation ($0-$1K MRR)

1. Pick ONE use case from the top 10
2. Build your first agent crew
3. Get 3-5 beta customers (friends, network, indie hackers)
4. Iterate on prompts and workflows daily
5. Track every metric: response quality, cost per task, customer satisfaction

## Month 3-4: Product-Market Fit ($1K-$10K MRR)

1. Standardize your offering with templates
2. Create self-serve onboarding (API + docs)
3. Add billing (Stripe integration via webhook)
4. Get 20-50 paying customers
5. Build case studies from early wins

## Month 5-8: Growth ($10K-$50K MRR)

1. Launch content marketing (use your own content crew!)
2. Add white-label capability for agencies
3. Hire one support person (or use your own AI agents)
4. Expand to adjacent use cases
5. Set up affiliate/referral program

## Month 9-12: Scale ($50K-$100K MRR = $600K-$1.2M ARR)

1. Enterprise sales (contracts, SLAs, custom deployments)
2. Marketplace launch (let others build on your platform)
3. API partnerships (Zapier, Make.com integrations)
4. Raise seed round if needed ($1M+ ARR is fundable)
5. Hire engineering team to extend OpenFang

## Key Metrics to Track

| Metric | Target | How to Measure |
|--------|--------|---------------|
| Cost per task | < $0.01 | `GET /api/usage/summary` |
| Agent uptime | > 99.5% | `GET /api/health/detail` |
| Customer response quality | > 4.5/5 | Manual review + feedback |
| MRR growth | > 20% month-over-month | Billing system |
| LLM cost ratio | < 10% of revenue | `GET /api/budget` vs revenue |

---

# 7. API Reference Cheat Sheet {#7-api-cheat-sheet}

## Most Used Endpoints

```bash
# System
GET  /api/health                      # Health check
GET  /api/status                      # Full status
POST /api/shutdown                    # Graceful shutdown

# Agents (CRUD)
GET  /api/agents                      # List all
POST /api/agents                      # Create new
GET  /api/agents/{id}                 # Get details
DEL  /api/agents/{id}                 # Delete

# Messaging
POST /api/agents/{id}/message         # Send & get response
POST /api/agents/{id}/message/stream  # Stream response (SSE)

# Crews
POST /api/crews                       # Create crew
POST /api/crews/{id}/task             # Run crew task
GET  /api/crews/{id}/scratchpad       # Read shared scratchpad
PUT  /api/crews/{id}/scratchpad/{key} # Write to scratchpad

# Workflows
POST /api/workflows                   # Create pipeline
POST /api/workflows/{id}/run          # Execute pipeline

# Scheduling
POST /api/cron/jobs                   # Schedule recurring task
GET  /api/cron/jobs                   # List jobs

# Channels
POST /api/channels/{name}/configure   # Connect channel
GET  /api/channels                    # List channels

# Budget
GET  /api/budget                      # Current spend
PUT  /api/budget                      # Set limits
GET  /api/usage/summary               # Usage stats

# Security
GET  /api/audit/recent                # Audit log
POST /api/estop/engage                # Emergency stop
GET  /api/approvals                   # Pending approvals
POST /api/approvals/{id}/approve      # Approve action

# Models
GET  /api/models                      # Available models
GET  /api/providers                   # LLM providers
POST /api/providers/{name}/key        # Set API key

# Skills & Marketplace
GET  /api/skills                      # Installed skills
POST /api/skills/install              # Install skill
GET  /api/clawhub/browse              # Browse marketplace

# A2A (Federation)
POST /api/a2a/discover                # Discover external agent
POST /api/a2a/send                    # Send task to external agent
```

---

# Appendix: Full Endpoint Catalog {#appendix}

OpenFang exposes **144+ REST API endpoints** across these categories:

| Category | Endpoint Count | Key Prefix |
|---|---|---|
| Agent Management | 28 | `/api/agents/*` |
| Session Management | 12 | `/api/sessions/*`, `/api/agents/*/session*` |
| Crew Orchestration | 14 | `/api/crews/*` |
| Workflows | 4 | `/api/workflows/*` |
| Scheduling | 10 | `/api/schedules/*`, `/api/cron/*` |
| Channels | 7 | `/api/channels/*` |
| Memory & Knowledge | 5 | `/api/memory/*`, `/api/code-graph/*` |
| Skills & Marketplace | 9 | `/api/skills/*`, `/api/clawhub/*` |
| Hands | 13 | `/api/hands/*` |
| Budget & Usage | 9 | `/api/budget/*`, `/api/usage/*` |
| Models & Providers | 10 | `/api/models/*`, `/api/providers/*` |
| Security | 8 | `/api/security/*`, `/api/estop/*`, `/api/approvals/*` |
| Audit & Logs | 4 | `/api/audit/*`, `/api/logs/*` |
| A2A Protocol | 8 | `/api/a2a/*`, `/a2a/*` |
| Webhooks & Triggers | 7 | `/api/webhooks/*`, `/api/triggers/*` |
| Integrations | 6 | `/api/integrations/*` |
| Configuration | 4 | `/api/config/*` |
| System & Health | 6 | `/api/health*`, `/api/status`, `/api/metrics` |
| MCP | 2 | `/api/mcp/*`, `/mcp` |
| OpenAI Compat | 2 | `/v1/*` |

## Supported LLM Providers (30+)

Anthropic (Claude), OpenAI (GPT), Google (Gemini), Groq, Mistral, Cohere, AWS Bedrock, Perplexity, Together AI, Replicate, SambaNova, Cerebras, DeepSeek, X.AI (Grok), Fireworks AI, Anyscale, Ollama (local), LM Studio (local), and more.

## Supported Channel Platforms (44+)

Telegram, Discord, Slack, WhatsApp, Email, Signal, Matrix, Microsoft Teams, Mattermost, Webex, IRC, Google Chat, Twitch, Rocket.Chat, Zulip, XMPP, Line, Viber, Messenger, Reddit, Mastodon, Bluesky, Feishu, Revolt, Nextcloud Chat, Guilded, Keybase, Threema, Nostr, LinkedIn, DingTalk, Discourse, Gitter, Ntfy, Gotify, Webhook, Pumble, Flock, Twist, Mumble, and more.

---

## Final Words

OpenFang is not just software — it's a business platform. Every feature is designed to help you:

1. **Create value** — AI agents that do real work
2. **Deliver at scale** — 44+ channels, 50+ models, crews of agents
3. **Control costs** — budget limits, model routing, usage tracking
4. **Stay safe** — approvals, audit trails, credential scrubbing, e-stop
5. **Grow revenue** — templates, marketplace, white-label, A2A federation

The tools are here. The platform is ready. Now build your million-dollar AI business.

---

*Built with OpenFang v0.3.34 — The Agent Operating System*

*2,002 tests passing | Zero clippy warnings | Production-grade Rust*
