# pdf_to_text

[![Release](https://github.com/eduardocodigo0/pdf_to_text/actions/workflows/release.yml/badge.svg)](https://github.com/eduardocodigo0/pdf_to_text/actions/workflows/release.yml)

A Rust CLI that extracts the text content from a PDF file and prints it to the terminal.

## Installation

### Downloading the executable (Windows)

Grab `pdf_to_text-windows-x86_64.exe` from the [releases](../../releases/latest) page and run:

```powershell
.\pdf_to_text-windows-x86_64.exe -p .\document.pdf
```

### From source

Requires [Rust](https://rustup.rs/) (edition 2024, Rust 1.85 or newer).

```powershell
git clone https://github.com/eduardocodigo0/pdf_to_text.git
cd pdf_to_text
cargo build --release
```

The binary is written to `target/release/pdf_to_text.exe`.

You can also install it into Cargo's `PATH`:

```powershell
cargo install --path .
```

## Usage

```text
A program to output a PDF content as text

Usage: pdf_to_text.exe --path <PATH>

Options:
  -p, --path <PATH>
  -h, --help         Print help
  -V, --version      Print version
```

Example:

```powershell
pdf_to_text -p .\report.pdf
```

The extracted text is written to standard output, so it can be redirected to a file:

```powershell
pdf_to_text -p .\report.pdf > report.txt
```

## Development

```powershell
cargo build          # debug build
cargo run -- -p .\document.pdf
cargo test
```

## Releases

The [`.github/workflows/release.yml`](.github/workflows/release.yml) workflow builds the Windows
binary whenever a `v*` tag is pushed:

```powershell
git tag v0.1.0
git push origin v0.1.0
```

The release is published automatically with the `pdf_to_text-windows-x86_64.exe` asset.

## License

Distributed under the MIT License. See [LICENSE](LICENSE) for details.
