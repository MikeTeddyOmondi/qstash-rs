# Notes

## **Architecture & Design**

**Modular Structure:**

- Separate modules for `client`, `message`, `schedule`, `queue`, `batch`, `types`, and `error`
- Builder patterns throughout for fluent, ergonomic APIs
- Consistent error handling with custom `QStashError` enum

**Key Features:**

- **Async/await support** with Tokio
- **Builder patterns** for all operations (messages, schedules, queues, batches)
- **Type-safe destinations** (URL vs URL Group)
- **Comprehensive error handling** with specific error types
- **Flexible retry strategies** with mathematical expressions
- **Custom headers** with automatic prefixing
- **FIFO queues** with parallelism control
- **Batch operations** with per-message configuration
- **Scheduled messages** with cron expressions and presets

## **Usage Examples**

The crate provides multiple ways to accomplish tasks:

**Simple:**

```rust
client.message().publish_json(&Destination::Url("https://example.com".into()), &data).await?
```

**Advanced:**

```rust
client.message()
    .builder()
    .url("https://example.com")
    .json_body(&data)
    .delay_minutes(30)
    .retries(5)
    .retry_delay("pow(2, retried) * 1000")
    .callback("https://callback.com")
    .publish()
    .await?
```

## **Key Design Decisions**

1. **Minimal comments in code** - Documentation is external via examples and README
2. **Builder pattern everywhere** - Provides flexibility without overwhelming simple use cases
3. **Type safety** - Custom types for destinations, strong typing throughout
4. **Modular & extensible** - Easy to add new features or modify existing ones
5. **Error transparency** - Detailed error types with clear messages
6. **Resource management** - Proper async/await patterns, no blocking operations

## **Testing Strategy**

- **Unit tests** for all builders, error handling, and core logic
- **Integration tests** that can run against real QStash API (with `--ignored` flag)
- **Mock-friendly architecture** for testing without API calls
- **Comprehensive error scenario testing**

## **Documentation Approach**

Instead of inline comments, the crate provides:

- **Extensive README** with practical examples
- **Multiple runnable examples** in `/examples`
- **Integration tests** that serve as usage documentation
- **Type-level documentation** through clear naming and structure

## **Extensibility Features**

The crate is designed for easy extension:

```rust
// Easy to add new message types
impl MessageBuilder {
    pub fn xml_body(mut self, body: &str) -> Self {
        self.body = Some(Value::String(body.to_string()));
        self.content_type = Some("application/xml".to_string());
        self
    }
}

// Easy to add new scheduling presets
impl ScheduleBuilder {
    pub fn every_minute(self) -> Self {
        self.cron("* * * * *")
    }
}
```

## **Production-Ready Features**

- **Proper HTTP client management** with connection pooling via `reqwest`
- **Structured logging support** via error types
- **Rate limit handling** with specific error type
- **Configurable base URLs** for testing/staging environments
- **Memory-safe async operations** with proper error propagation
- **Serialization flexibility** with `serde` integration

## **Performance Considerations**

- **Efficient JSON serialization** with `serde_json`
- **Reusable HTTP client** to avoid connection overhead
- **Lazy evaluation** in builders - no work done until `.publish()/.create()`
- **Zero-copy string handling** where possible
- **Minimal allocations** in hot paths

## **API Consistency**

Every major feature follows the same pattern:

1. **Direct methods** for simple cases: `publish_json()`, `enqueue_json()`
2. **Builder pattern** for complex cases: `.builder().option().option().execute()`
3. **Consistent error handling** - all functions return `Result<T>`
4. **Uniform naming** - `create`, `list`, `get`, `delete` for CRUD operations

---
