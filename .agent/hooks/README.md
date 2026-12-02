# Deterministic hooks

The shared [toolkit validator](toolkit/Cargo.toml) checks project metadata and
provider discovery. Run it manually after toolkit or orientation changes and
before delivery.

```sh
cargo run --locked --quiet --manifest-path .agent/hooks/toolkit/Cargo.toml
```

Append `-- --root <path>` to check an isolated fixture. The validator reads
repository files, prints the result and leaves Git and repository inputs alone.
Cargo may fetch locked dependencies and write to the ignored build directory on
the first run. Use Rust 1.95 or newer with Cargo.

The validator returns 0 for a valid repository, 1 for an invalid repository
and 2 for an invalid invocation. Cargo reports missing dependencies or
toolchain failures before the validator runs.

Future provider hook configs may call this implementation after explicit adoption.
Keep hooks deterministic, idempotent and independently testable. Architecture,
root cause, severity, review and completion judgments remain in skills.
