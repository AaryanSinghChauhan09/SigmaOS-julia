# SigmaOS-julia — Agent Guidelines

## Component Purpose
Julia package registry reader and Project.toml parser in Rust.

## Principles Applied
- Single Responsibility
- Error Handling
- Memory Safety
- Safe Concurrency

## Do Not
- Use unsafe code
- Hardcode credentials
- Skip error handling

## Testing
Run: cargo test
