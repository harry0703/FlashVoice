# flashvoice-tracing-config

Shared tracing initialization for FlashVoice. Logs are written to standard output and daily rolling files. `RUST_LOG` controls filtering, and repeated initialization is ignored.

```rust
let log_dir = std::path::Path::new("./logs");
flashvoice_tracing_config::init_once(log_dir);

tracing::info!("Application started");
```

The crate retains the non-blocking writer guard until process exit so buffered tail messages are not lost. Logs must not contain API keys, tokens, transcript text, audio, or private user paths.

Licensed under Apache-2.0.
