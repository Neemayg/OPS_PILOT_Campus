# Enterprise Scalability & Performance — OpsPilot Phase 10

## Horizontal Scale Architecture
- **Stateless Axum Nodes**: Rust Axum Core backend instances are stateless and can scale horizontally behind an L7 load balancer.
- **Database Connection Pooling**: PostgreSQL pool (`sqlx::Pool`) with PgBouncer connection pooling limits resource contention under high concurrent loads.
- **Outbox Worker Scoping**: Distributed outbox processors lock records via database row-level locking (`FOR UPDATE SKIP LOCKED`) to prevent duplicate event dispatching across instances.
