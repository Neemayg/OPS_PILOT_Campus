# OpsPilot Domain Event Versioning Strategy

## 1. Schema Versioning Rules

Domain events are long-lived historical records. OpsPilot enforces explicit versioning rules:

1. **Envelope Versioning**: Every event envelope includes `version = "v1.0"`.
2. **Additive Evolution**: New payload fields must be optional (`Option<T>`) or provide default values to maintain backward compatibility with historical events.
3. **Immutability**: Once written to `domain_events`, an event payload is immutable and cannot be rewritten or truncated.
4. **Consumer Handling**: Consumers inspect `event.version` and deserialize via serde using fallback default implementations.
