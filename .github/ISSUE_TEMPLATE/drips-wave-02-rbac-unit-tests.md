---
name: "🧪 [Contracts] Add Missing RBAC Unit Tests"
about: Good First Issue — Drips Wave
labels: ["good first issue", "drips-wave", "rust", "testing", "soroban"]
---

## Context

The RBAC contract (`contracts/rbac/src/lib.rs`) has three passing tests:

- `admin_can_grant_and_revoke`
- `pause_unpause_cycle`
- `non_admin_cannot_grant`

Several important edge cases are **not yet covered**. This issue asks you to add them.

## Task

Add the following test functions inside the existing `#[cfg(test)] mod tests` block in `contracts/rbac/src/lib.rs`:

| Test name | What it verifies |
|---|---|
| `double_pause_returns_error` | Calling `pause()` twice returns `Err(RbacError::AlreadyPaused)` |
| `unpause_when_not_paused_returns_error` | Calling `unpause()` on a live contract returns `Err(RbacError::NotPaused)` |
| `non_admin_cannot_pause` | A non-admin address panics when calling `pause()` |
| `revoke_nonexistent_role_is_idempotent` | Revoking a role that was never granted does not panic and `has_role` returns `false` |
| `multiple_roles_independent` | Granting OPERATOR to address A does not grant MINTER to address A |

## Acceptance Criteria

- [ ] All 5 new tests are added to `contracts/rbac/src/lib.rs`.
- [ ] `cargo test -p stellar-rbac` passes with 0 failures.
- [ ] No changes to contract logic — tests only.
- [ ] Each test has a one-line doc comment explaining what it asserts.

## Local Setup

```bash
# Install Rust + Soroban toolchain (Ubuntu)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
rustup target add wasm32-unknown-unknown
cargo install --locked soroban-cli@21.0.0

# Clone and run tests
git clone https://github.com/your-org/stellar-finance.git
cd stellar-finance
cargo test -p stellar-rbac
```

## Scope Note

This task is **one file, tests only** — `contracts/rbac/src/lib.rs`. No frontend or other contract changes needed.
