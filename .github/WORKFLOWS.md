# GitHub Actions Configuration Guide

This project uses GitHub Actions for automated testing, releases, and maintenance.

## Workflows Overview

### 1. CI Workflow (`.github/workflows/ci.yml`)

**Triggers:** Push to main/develop, Pull Requests
**Purpose:** Continuous Integration testing

- **Multi-platform testing:** Ubuntu, Windows, macOS
- **Rust versions:** Stable and Beta
- **Checks:** Format, Clippy lints, build, tests
- **Code coverage:** Uses tarpaulin
- **Security audit:** Checks for known vulnerabilities

### 2. Release Workflow (`.github/workflows/release.yml`)

**Triggers:** Git tags matching `v*.*.*` (e.g., `v0.1.0`)
**Purpose:** Automated releases and publishing

- **Cross-compilation:** Builds for multiple targets
- **GitHub Releases:** Creates release with binaries
- **Crates.io:** Publishes to Rust package registry

**Supported targets:**

- `x86_64-unknown-linux-gnu` (Linux)
- `x86_64-unknown-linux-musl` (Linux static)
- `x86_64-pc-windows-msvc` (Windows)
- `x86_64-apple-darwin` (macOS Intel)
- `aarch64-apple-darwin` (macOS Apple Silicon)

### 3. Nightly Workflow (`.github/workflows/nightly.yml`)

**Triggers:** Daily schedule (2 AM UTC), Manual dispatch
**Purpose:** Test with Rust nightly, performance benchmarks

- **Nightly compatibility:** Test with latest Rust features
- **Performance benchmarks:** Large file testing
- **Manual trigger:** For on-demand performance testing

## Setup Instructions

### Required Secrets

Add these to your GitHub repository settings:

1. **CARGO_REGISTRY_TOKEN** (for crates.io publishing)
   ```bash
   # Get token from https://crates.io/me
   # Go to GitHub repo → Settings → Secrets → New repository secret
   ```

### Optional Setup

1. **Codecov** (for coverage reports)

   - Sign up at https://codecov.io
   - Add your repository
   - Coverage badge will appear in CI

2. **Dependabot** (for dependency updates)
   ```yaml
   # Create .github/dependabot.yml
   version: 2
   updates:
     - package-ecosystem: "cargo"
       directory: "/"
       schedule:
         interval: "weekly"
   ```

## Release Process

### Creating a Release

1. **Update version** in `Cargo.toml`
2. **Update CHANGELOG.md** with new features
3. **Commit changes**
4. **Create and push tag:**
   ```bash
   git tag v0.1.1
   git push origin v0.1.1
   ```
5. **Workflow automatically:**
   - Builds cross-platform binaries
   - Creates GitHub release
   - Publishes to crates.io

### Pre-release Testing

```bash
# Test locally before tagging
cargo test
cargo clippy -- -D warnings
cargo fmt --check
cargo audit
```

## Manual Workflow Triggers

### Run Nightly Tests

```bash
# Via GitHub web interface:
# Go to Actions → Nightly → Run workflow
```

### Performance Benchmarking

```bash
# Triggers benchmark job in nightly workflow
# Creates large test files and measures query performance
```

## Workflow Status Badges

Add to your README.md:

```markdown
[![CI](https://github.com/yourusername/rjq/workflows/CI/badge.svg)](https://github.com/yourusername/rjq/actions)
[![Release](https://github.com/yourusername/rjq/workflows/Release/badge.svg)](https://github.com/yourusername/rjq/releases)
[![codecov](https://codecov.io/gh/yourusername/rjq/branch/main/graph/badge.svg)](https://codecov.io/gh/yourusername/rjq)
```

## Troubleshooting

### Common Issues

1. **Missing secrets:** Ensure CARGO_REGISTRY_TOKEN is set
2. **Cross-compilation failures:** Check target support in workflow
3. **Test timeouts:** Increase timeout in workflow if needed
4. **Coverage failures:** Tarpaulin might fail on some platforms

### Local Testing

```bash
# Test what CI will run
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --verbose
cargo build --release
```
