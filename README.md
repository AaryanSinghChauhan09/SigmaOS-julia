# SigmaOS-julia

Julia package registry reader and Project.toml parser in Rust for SigmaOS.

## Testing

```bash
cargo test
```

## License

GPL-3.0-or-later


## Commands

```sh
usage: sigmaos-julia <command> [args]
commands:
  parse <Project.toml>   parse a Julia project file
  deps <Project.toml>    list dependency names
```

Run `sigmaos-julia --help` (or with no arguments) for usage.

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

Related SigmaOS **data-science** repositories:

- [SigmaOS-airbyte](https://github.com/AaryanSinghChauhan09/SigmaOS-airbyte) — Airbyte ELT connector management for SigmaOS
- [SigmaOS-bigquery](https://github.com/AaryanSinghChauhan09/SigmaOS-bigquery) — BigQuery serverless data warehouse client for SigmaOS
- [SigmaOS-databricks](https://github.com/AaryanSinghChauhan09/SigmaOS-databricks) — Databricks lakehouse workspace and job integration for SigmaOS
- [SigmaOS-dbeaver](https://github.com/AaryanSinghChauhan09/SigmaOS-dbeaver) — DBeaver connection config reader and writer in Rust
- [SigmaOS-fivetran](https://github.com/AaryanSinghChauhan09/SigmaOS-fivetran) — Fivetran automated data pipeline connector for SigmaOS
