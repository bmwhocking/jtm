# jtm

A fast, memory-efficient Rust CLI tool that extracts `.jsonl` files from a `.zip` archive and merges them into size-limited `.txt` chunks without splitting JSON records.

## Features

- **Streaming Extraction:** Reads `.jsonl` files directly from `.zip` archives without decompressing the entire archive to disk.
- **Line-by-Line Chunking:** Preserves JSON record integrity by only rolling over to a new output file on line boundaries.
- **Standard Decimal Sizing:** Caps output chunks using decimal megabytes (`1 MB = 1,000,000 bytes`) so file sizes match standard OS file manager displays (Ubuntu/macOS) and API upload limits.
- **Low Memory Footprint:** Uses buffered reading and writing (`BufReader`/`BufWriter`) to handle large datasets smoothly.
- **Safe Rust:** Enforces `unsafe_code = "forbid"` at the crate level.

## Prerequisites

- [Rust and Cargo](https://www.rust-lang.org/tools/install) (Edition 2021+)

## Installation

Clone the repository and build the release binary:

```bash
git clone https://github.com/bmwhocking/jtm.git
cd jtm
cargo build --release
```

The compiled executable will be located at:

```text
target/release/jtm
```

*(Optional)* Install it directly into your Cargo bin directory so you can run `jtm` from anywhere:

```bash
cargo install --path .
```

## Usage

```bash
jtm <archive.zip> <max_size_in_mb>
```

### Example

Split all `.jsonl` files inside `dataset.zip` into `.txt` chunks of up to 90 MB each:

```bash
./target/release/jtm dataset.zip 90
```

## Output Behavior

- **File Naming:** Output files are created in the same directory as the input `.zip` archive, using the archive's base name:
  - First chunk: `dataset.txt`
  - Subsequent chunks: `dataset_2.txt`, `dataset_3.txt`, etc.
- **Non-JSONL Files:** Any files inside the archive that do not end with `.jsonl` are automatically skipped.
- **Newline Handling:** If a `.jsonl` file does not end with a trailing newline, `jtm` appends one to prevent adjacent JSON objects from merging onto the same line.
- **Single-Line Edge Case:** If an individual JSON line exceeds `<max_size_in_mb>` on its own, it is still written intact to its own chunk rather than being truncated.

## Project Structure

```text
jtm/
├── Cargo.toml
├── LICENSE
├── README.md
└── src/
    └── main.rs
```

## License

This project is licensed under the MIT License. See the [LICENSE](LICENSE) file for details.