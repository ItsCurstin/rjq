# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Initial release of rjq JSON query CLI
- JSONPath-style query support
- Array indexing and filtering
- Pretty-print JSON output
- Cross-platform support (Windows, macOS, Linux)
- Comprehensive test suite
- Library crate for reusable JSON querying

### Features

- Query JSON files with nested path expressions
- Support for array indices: `users[0].name`
- Support for array filtering: `users[?(@.name=="Alice")]`
- Optional pretty-printing with `--no-pretty` flag
- Fast and memory-efficient JSON processing

### Technical

- Built with Rust 2024 edition
- Uses `serde_json` for JSON parsing
- Uses `clap` for CLI argument parsing
- Comprehensive unit and integration tests
- CI/CD pipeline with GitHub Actions

## [0.1.0] - 2025-08-19

### Added

- Initial project setup
- Basic JSON querying functionality
- CLI interface with file and query parameters
- Error handling with `anyhow`
- README with usage examples
