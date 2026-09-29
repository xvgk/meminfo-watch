# meminfo-watch

Reads `/proc/meminfo` and exits non-zero when used memory crosses a warning or critical threshold.

## Quick start

```sh
cargo run -- --warn 90
```

Sample output on a host with 15.6 GiB total and 2.1 GiB available:

```text
mem_total_kb=16384000 mem_available_kb=2202000 used_pct=86.6 pressure=ok
```

Point it at a fixture or another procfs mount:

```sh
cargo run -- --meminfo tests/fixtures/meminfo.txt --warn 80 --critical 95
```

## What it does

- Parses `MemTotal`, `MemAvailable`, `MemFree`, `Buffers`, and `Cached`.
- Computes used memory as `MemTotal - MemAvailable`.
- Falls back to `MemFree + Buffers + Cached` when `MemAvailable` is absent.
- Compares the used percentage with `--warn` and `--critical`.
- Prints a single line report and returns an exit code for scripts.

## Options

| Flag | Default | Meaning |
| --- | --- | --- |
| `--warn` | `90` | Warning threshold as percent used. |
| `--critical` | `95` | Critical threshold as percent used. |
| `--meminfo` | `/proc/meminfo` | Path to a meminfo-format file. |
| `--help` | | Print usage and exit. |

`--critical` must be greater than or equal to `--warn`. Both thresholds must be
in the inclusive range `0..=100`.

## Output and exit codes

The report format is stable enough for shell checks:

```text
mem_total_kb=<u64> mem_available_kb=<u64> used_pct=<f64> pressure=<ok|warn|critical>
```

| Exit | Meaning |
| --- | --- |
| `0` | Pressure is below the warning threshold. |
| `1` | Pressure is at or above `--warn` but below `--critical`. |
| `2` | Pressure is at or above `--critical`, or input/argument parsing failed. |

## Development

```sh
git clone https://github.com/xvgk/meminfo-watch
cd meminfo-watch
cargo test
cargo fmt --check
cargo clippy -- -D warnings
```

The implementation uses only the Rust standard library. The parser lives in
`src/meminfo.rs`; the CLI wrapper is `src/main.rs`; integration tests use
in-memory `BufReader` fixtures.

## Limitations

The tool reports a point-in-time snapshot. It does not sample, daemonize, or
account for swap. On kernels without `MemAvailable`, the fallback is an
approximation and may overstate available memory.

## License

MIT. See `LICENSE`.
