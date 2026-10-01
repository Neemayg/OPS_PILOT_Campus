# OpsPilot Event Reliability & Failure Handling

## 1. Reliability Principles

1. **Transactional Atomicity**: Event emission succeeds if and only if the associated domain state mutation commits.
2. **At-Least-Once Delivery**: Consumers query unprocessed events (`processed = 0`) and update `processed = 1` upon handling.
3. **Idempotency**: Downstream consumer handlers use `event_id` or aggregate entity checks to ignore duplicate event deliveries safely.
4. **Domain State Integrity**: Event processing failures in background consumers do not roll back already committed relational domain state.
