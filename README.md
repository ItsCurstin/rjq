# rjq – JSON Query CL## 📦 Installation

### From Releases (Recommended)

Download pre-built binaries from [GitHub Releases](https://github.com/yourusername/rjq/releases):

- **Linux (x86_64):** `rjq-linux-x86_64`
- **Linux (musl):** `rjq-linux-x86_64-musl`
- **Windows:** `rjq-windows-x86_64.exe`
- **macOS (Intel):** `rjq-macos-x86_64`
- **macOS (Apple Silicon):** `rjq-macos-aarch64`

### From Crates.io

```bash
cargo install rjq
```

### Build from source

You'll need [Rust](https://www.rust-lang.org/tools/install) installed.

```bash
git clone https://github.com/yourusername/rjq.git
cd rjq
cargo build --release
```

The binary will be available at:

`target/release/rjq`

You can copy it to a directory on your `$PATH` (Linux/macOS) or add it to PATH on Windows.://github.com/yourusername/rjq/workflows/CI/badge.svg)](https://github.com/yourusername/rjq/actions)
[![Release](https://github.com/yourusername/rjq/workflows/Release/badge.svg)](https://github.com/yourusername/rjq/releases)
[![Crates.io](https://img.shields.io/crates/v/rjq.svg)](https://crates.io/crates/rjq)
[![codecov](https://codecov.io/gh/yourusername/rjq/branch/main/graph/badge.svg)](https://codecov.io/gh/yourusername/rjq)

A fast, lightweight command-line tool written in Rust for querying and formatting JSON files using [JSONPath](https://goessner.net/articles/JsonPath/).

---

## ✨ Features

- Query JSON files with **JSONPath expressions**
- **Stdin/pipe support** - no need to save data to files first
- Pretty-print (default) or compact JSON output (`--no-pretty`)
- Cross-platform: Linux, macOS, Windows
- Simple, fast, and memory-efficient
- Perfect for Unix-style command pipelines
- Easily extensible for contributors

---

## 📦 Installation

### Build from source

You’ll need [Rust](https://www.rust-lang.org/tools/install) installed.

```bash
git clone https://github.com/yourusername/rjq.git
cd rjq
cargo build --release
```

The binary will be available at:

`target/release/rjq`

You can copy it to a directory on your `$PATH` (Linux/macOS) or add it to PATH on Windows.

---

## 🚀 Usage

### Basic Commands

**From file:**

```bash
rjq --file data.json --query <JSONPath>
```

**From stdin (pipe):**

```bash
echo '{"name": "Alice"}' | rjq --query name
curl -s https://api.example.com/data | rjq --query users[0]
cat data.json | rjq --query .languages
```

### Options

- `--file <FILE>` Path to JSON file (optional, reads from stdin if not provided)
- `--query <QUERY>` JSONPath query (optional, defaults to entire file)
- `--no-pretty` Disable pretty-print output (optional, default: pretty-print enabled)

---

## 📝 Examples

Given the file `data.json`:

```json
{
  "users": [
    { "name": "Alice", "age": 30 },
    { "name": "Bob", "age": 25 }
  ],
  "languages": ["Rust", "Go", "Python"]
}
```

**Get all users**

```bash
rjq --file data.json --query .users
```

**Filter user by name** (PowerShell needs single quotes `'...'`)

```bash
rjq --file data.json --query '.users[?(@.name=="Alice")].age'
```

Output:

```json
[30]
```

**Get languages in compact form**

```bash
rjq --file data.json --query .languages --no-pretty
```

Output:

```json
["Rust", "Go", "Python"]
```

### 🔄 Stdin/Pipe Examples

**Pipe JSON data directly:**

```bash
echo '{"users": [{"name": "Alice", "age": 30}]}' | rjq
```

**Query piped data:**

```bash
echo '{"users": [{"name": "Alice", "age": 30}]}' | rjq --query "users[0].name"
```

Output: `"Alice"`

**Use with curl for API responses:**

```bash
curl -s https://api.github.com/users/octocat | rjq --query login
```

**Chain with other tools:**

```bash
cat multiple-files.json | rjq --query ".results" | rjq --query "length"
```

---

## ⚠️ Notes

- **Windows PowerShell:** Always wrap JSONPath queries in single quotes `'...'`
- Pretty-printing defaults to true. Use `--pretty=false` to disable.
- Invalid queries will return an error.

---

## 🛠 Development

Run with:

```bash
cargo run -- --file data.json --query .users
```

Run tests:

```bash
cargo test
```

---

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/new-thing`)
3. Commit your changes (`git commit -m "Add new thing"`)
4. Push to your branch (`git push origin feature/new-thing`)
5. Open a Pull Request

We welcome bug fixes, new features, and documentation improvements!
