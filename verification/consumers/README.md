# What an application actually builds

An application adds `stellar-colibri` once and imports the APIs it uses. The [five sample applications](Cargo.toml) all use the same runtime package without feature selection. Each is built separately so that features from another consumer cannot change its dependency graph.

## Reproduce the measurement

Run these from the repository root with the [pinned Rust toolchain](../../rust-toolchain.toml), including `llvm-tools-preview`. The first command runs the five programs and checks their dependency trees. The second also performs clean and incremental builds and runs the ledger benchmark. Add `--offline` after caching dependencies. Expect several minutes for five full release builds.

```sh
python3 -B verification/consumers.py
python3 -B verification/consumers.py --measure --throughput
```

Inspect `target/consumers/measurements.json`. Each application directory under `target/consumers` also contains its Cargo timings, resolved features and duplicate dependencies. [The script](../consumers.py) fails on duplicate Colibri, Convee or Stellar XDR versions, unexpected SDK feature selection, or a development dependency such as the testkit, a generator, build verifier, Wasmtime or the image test renderer reaching an application.

## Build and link results

These are single-run observations on 2026-12-20 using an Apple M4 with 10 CPU cores and 24 GiB RAM, `aarch64-apple-darwin`, Rust and Cargo 1.96.0, LLVM 22.1.2, cached downloads, thin LTO and release overflow checks. The source digest from the report begins `208e3caf8853`. The timings are indicative. CPU load, caches, linker, toolchain and target architecture affect them.

| Consumer | Clean build | No changes | Application rebuild | Executable | Text section | Peak build RSS |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [Parse XLM and round-trip stroops](amount/src/main.rs) | 47.18 s | 0.36 s | 2.97 s | 683 KiB | 400 KiB | 2.39 GiB |
| [Encode and decode a typed XDR tuple](codec/src/main.rs) | 49.20 s | 0.37 s | 3.55 s | 786 KiB | 480 KiB | 2.38 GiB |
| [Sign and verify a message](signer/src/main.rs) | 48.64 s | 0.37 s | 3.13 s | 772 KiB | 480 KiB | 2.37 GiB |
| [Simulate a token balance read](read/src/main.rs) | 59.79 s | 0.39 s | 15.51 s | 8,998 KiB | 6,320 KiB | 2.42 GiB |
| [Stream 45 captured XLM transfers](stream/src/main.rs) | 56.48 s | 0.40 s | 10.97 s | 5,268 KiB | 3,904 KiB | 2.39 GiB |

Every dependency tree had **178 package versions** excluding the application itself. A first build pays for that resolved graph. The optimized application sizes vary with what reaches the linker. For example, the amount program had no visible Convee, XDR, Tokio, HTTP, Wasm parser or PNG symbols. The token balance application had visible Convee, XDR, Tokio and HTTP symbols. Symbol counts cannot establish that every unused byte was removed. Inlining, symbol stripping and shared code affect attribution.

Each clean build starts with an empty target directory. A no-change run uses that same directory. The application rebuild removes just the leaf package's build products and reuses compiled dependencies. Executable size includes headers, metadata and symbols. Text size comes from `llvm-size`. Peak memory samples the Cargo process tree at roughly 100 ms intervals with `ps`. The RSS sum can double-count shared memory and miss short spikes.

## Decoding and backpressure

[The benchmark](throughput/src/main.rs) uses captured [ledger fixtures](../fixtures/ledgers/) and `stats_alloc` in its own executable. Run `python3 -B verification/consumers.py --throughput --rounds 32` to change the default eight repetitions. This profile writes `target/consumers/throughput.json`.

Decoding starts with an in-memory JSON page. Each iteration parses the ledger, gets its header, visits transactions and operations and then rescans the decoded transaction index in reverse. The second scan made zero allocations across all four ledgers. That property is asserted on every run.

| Ledger | Transactions | Operations | Mean decode | Allocations per decode |
| ---: | ---: | ---: | ---: | ---: |
| 30,000,000 | 51 | 141 | 651 µs | 763 |
| 55,000,000 | 335 | 833 | 3,298 µs | 9,378 |
| 60,661,500 | 257 | 527 | 2,753 µs | 19,348 |
| 60,661,501 | 244 | 471 | 1,937 µs | 14,174 |

The stream then reads the last two ledgers eight times. A handler intentionally yields every 32 operations. The check requires exactly one pending page, ordered progress through both ledgers and a checkpoint at 60,661,502. Both runs delivered 7,984 operations.

| Handler | Operations per second | Peak sampled live allocation above baseline | Live allocation after streaming |
| --- | ---: | ---: | ---: |
| Process each operation and release it | 157,891 | 3.82 MiB | 192 bytes |
| Keep every delivered operation | 156,430 | 53.98 MiB | 53.96 MiB |

For long-running streams, process events in the callback and retain only the application data you need. The figures exclude network latency and JSON download time. They measure this specific input and consumer. They are neither a capacity guarantee nor a comparison with another language.
