# BUDDY — Agent Runtime Specification

## 1. Task Lifecycle
`created` → `planned` → `running` → `waiting_input` | `waiting_approval` → `completed`
Additional terminal/pause states: `paused`, `blocked`, `failed`, `cancelled`.

## 2. Specialist Agent Contract
```rust
trait Agent {
    fn capabilities(&self) -> Vec<AgentCapability>;
    async fn execute(
        &self,
        context: AgentContext,
        request: AgentRequest,
    ) -> Result<AgentResult, AgentError>;
}
```
The orchestrator (`buddy-agent`) owns scheduling, permissions, state, and cancellation; individual agents cannot bypass `buddy-security`.

## 3. Hardware-Aware Concurrency Policy
- 1 active local inference request at a time (`num_ctx: 4096`).
- Max 2 lightweight agent tasks queued/coordinating.
- Sequential model execution by default.
