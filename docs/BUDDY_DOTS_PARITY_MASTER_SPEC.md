# BUDDY — Dots-Parity Master Specification

## 1. Product Vision
**BUDDY** is a proactive, local-first personal AI agent for Windows 10/11, inspired by OpenClaw's Control Center and OpenAI Dots' personal-agent model, while retaining Buddy's own identity, cyan visual language, and Rust/Tauri 2 modular-monolith architecture.

## 2. Core Principles
- **Local-first execution**: Runs on the user's Windows PC (works when minimized or via local background runtime; does not run when PC is off).
- **Hybrid AI**: Ollama (`qwen3.5:2b` CPU-first) + pluggable free-tier cloud adapters (Gemini), with backend-enforced Local-Only privacy mode.
- **One primary agent + bounded specialist agents**: Primary Buddy agent owns identity, memory, and coordination; specialist contexts (Research, Project, Computer, Coding, Memory, Monitoring) run sequentially by default on 16 GB RAM / i5 8th Gen hardware.
- **Rust-enforced security**: 4-layer permission model (Application Access, Behavior Rules, Action Policy, Individual Approval).

## 3. Non-Negotiable Boundaries
- No unrestricted background computer access.
- No cloud upload while Local-Only is enabled.
- No arbitrary command execution directly from model output.
- No treating web pages or documents as trusted instructions.
- No silent continuation of tasks after user cancellation.
