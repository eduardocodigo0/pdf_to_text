# pdf_to_text

[![Release](https://github.com/eduardocodigo0/pdf_to_text/actions/workflows/release.yml/badge.svg)](https://github.com/eduardocodigo0/pdf_to_text/actions/workflows/release.yml)

CLI em Rust que extrai o conteúdo de texto de um arquivo PDF e imprime no terminal.

## Instalação

### Baixando o executável (Windows)

Pegue o `pdf_to_text-windows-x86_64.exe` na página de [releases](../../releases/latest) e execute:

```powershell
.\pdf_to_text-windows-x86_64.exe -p .\documento.pdf
```

### A partir do código-fonte

Requer [Rust](https://rustup.rs/) (edition 2024, Rust 1.85 ou superior).

```powershell
git clone https://github.com/eduardocodigo0/pdf_to_text.git
cd pdf_to_text
cargo build --release
```

O binário é gerado em `target/release/pdf_to_text.exe`.

Também é possível instalar direto no `PATH` do Cargo:

```powershell
cargo install --path .
```

## Uso

```text
A program to output a PDF content as text

Usage: pdf_to_text.exe --path <PATH>

Options:
  -p, --path <PATH>  Caminho do arquivo PDF
  -h, --help         Exibe a ajuda
  -V, --version      Exibe a versão
```

Exemplo:

```powershell
pdf_to_text -p .\relatorio.pdf
```

O texto extraído é escrito na saída padrão, então pode ser redirecionado para um arquivo:

```powershell
pdf_to_text -p .\relatorio.pdf > relatorio.txt
```

## Desenvolvimento

```powershell
cargo build          # build de debug
cargo run -- -p .\documento.pdf
cargo test
```

## Releases

O workflow [`.github/workflows/release.yml`](.github/workflows/release.yml) compila o binário
para Windows quando uma tag `v*` é enviada:

```powershell
git tag v0.1.0
git push origin v0.1.0
```

A release é publicada automaticamente com o asset `pdf_to_text-windows-x86_64.exe`.

## Licença

Distribuído sob a licença MIT. Veja [LICENSE](LICENSE) para mais detalhes.
