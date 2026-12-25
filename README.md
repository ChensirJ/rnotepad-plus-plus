# rnotepad

A small, dependency-free Rust library and CLI for reading very large text files without loading the whole file into memory. It builds a sparse byte-offset index and supports random line access, including LF, CRLF, UTF-8, and binary content.

## Usage

```sh
cargo run -- file.txt 42
cargo run -- file.txt --stats
cargo run -- file.txt --stride 4096 --chunk-size 65536
```

Line numbers are zero-based. With no line number, the file is streamed to standard output. The library API is `LargeFile::open`, `read_line_bytes`, and `read_line`.

## Development

```sh
cargo test
cargo build --release
```

Licensed under MIT.
