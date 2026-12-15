# BUDDY — Security V2

## 1. Four-Layer Permission Model
1. **Application Access**: Allowed folders, programs, and services.
2. **Behavior Rules**: User-configured automation rules (e.g. "Ask before modifying existing files").
3. **Action Policy**: Rust-enforced `Allow`, `RequireApproval`, or `Deny`.
4. **Individual Approval**: Single-use, time-bounded, action-scoped `ApprovalRecord` in `ApprovalStore`.

## 2. Current Implementation (`crates/buddy-security/src/lib.rs`)
- `ApprovalStore`: Thread-safe `Mutex<HashMap<String, ApprovalRecord>>` with atomic `consume_approval` and `cancel_approval`.
- `validate_tool_call`: Validates `get_current_time`, `get_system_info`, `search_files`, `read_file`, `open_application`, and denies unknown tools.
- `canonicalize_and_verify_workspace_path`: Resolves symlinks/junctions via `std::fs::canonicalize` and enforces `D:\Buddy` boundary.
- 5 unit tests written (execution pending MSVC `link.exe` in local Developer PowerShell).
