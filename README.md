# omniCTF Shabal-256 wordlist attack

Target: `fdec178d06a81b3b4ff199ca43082ab58b328cd799640ddac726b71fb0b3ebd0`

This project performs the specified byte-preserving Latin-1-compatible wordlist
mutation and compares each result with Shabal-256.  It never writes the expanded
candidate space to disk.

## Environment recorded for this run

- OS: Windows 11 Home, version 10.0.26200
- CPU: Intel Core Ultra 7 256V (8 logical processors)
- GPU: Intel Arc 140V; Hashcat is not installed and no locally available GPU
  Shabal-256 cracker was found.
- Wordlist: `./rockyou.txt` (also retained as `rockyou.txt.gz`)
- Implementation: Rust `shabal` crate 0.5, plus Rayon for CPU parallelism.

## Build and test

```powershell
cargo test --release
cargo build --release
```

The tests in `src/main.rs` cover all supplied mutation examples and validate the
Shabal-256 value for `helloworld`:

`d945dee21ffca23ac232763aa9cac6c15805f144db9d6c97395437e01c8595a8`

## Run

```powershell
.\target\release\omnictf-shabal-cracker.exe .\rockyou.txt 2> crack.err.log | Tee-Object crack.out.log
```

The run reports its complete search-space count, then every 10 million tested
candidates.  A confirmed hit prints the exact password, its Shabal-256 digest,
and `omniCTF{sha256(password_bytes)}`.  `crack.err.log` retains the live
benchmark/progress record.

## Current search definition

For each input line, only the line ending (`LF`, with an optional preceding
`CR`) is removed.  The first ASCII alphabetic byte is uppercased; then every
ASCII alphabetic byte in the final three byte positions is toggled independently;
finally `000` through `999` are appended.  Entries with no toggleable byte in
those positions produce no candidates, as required by the exact-one-toggle rule.

The initial full-space count was 14,344,393 input lines, 20,976,155 toggle
prefixes, and 20,976,155,000 candidate hashes.  Early measured throughput was
about 6.0--7.6 million Shabal-256 hashes/sec on CPU.
