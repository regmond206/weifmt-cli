# weifmt-cli

A small Rust CLI that turns a wei amount into an exact ether string. It never uses floats: the parser keeps the value as `u128`, then splits it at 18 decimal places. I wrote it while learning how fixed-point money formatting works, so the code and tests stay close to the problem.

## Quick start

```sh
cargo run --quiet --bin weifmt -- 1234500000000000000
```

Output:

```text
1.2345
```

Build once and run the binary directly:

```sh
cargo build --release
./target/release/weifmt 1000000000000000000
```

## Options

| Flag | Default | What it does |
| --- | --- | --- |
| `<WEI>` | required | Unsigned wei amount as decimal digits only. |
| `--keep-trailing` | off | Keep all 18 decimal places instead of trimming zeros. |
| `--suffix <TEXT>` | none | Append text after the number, for example ` ETH`. |
| `-h`, `--help` | | Print usage and exit. |
| `-V`, `--version` | | Print the crate version and exit. |

Examples:

```sh
weifmt --keep-trailing 1
# 0.000000000000000001

weifmt --suffix ' ETH' 2500000000000000000
# 2.5 ETH
```

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | The amount was parsed and printed. |
| `2` | Missing argument, unknown flag, or invalid wei value. |

## Tests

```sh
cargo test
```

The tests cover zero, whole ether values, tiny wei amounts, trailing-zero trimming, and invalid input. The formatter and parser live in `src/lib.rs`; `src/main.rs` only handles arguments and printing.
