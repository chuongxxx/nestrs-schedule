# Dependency Mapping

| Upstream dependency | Rust replacement | Notes |
| --- | --- | --- |
| `cron` | `cron` crate | Used for cron expression parsing and schedule representation. |
| Nest decorators / reflection | local metadata values | Rust has no runtime decorator metadata, so decorators return structured metadata records. |
| Node timers | local registry handles | Timer lifecycle is represented by handles and registry APIs; application runtimes can bind them to async timers. |
