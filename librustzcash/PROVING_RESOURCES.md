# Sapling proving resource admission

Spend and Output proof generation now share a process-wide admission gate and
one bounded Bellman CPU pool per loaded Rust library instance. Admission occurs
before circuit synthesis or context/output mutation. Verification, Merkle
hashing, signatures, key operations, parameter initialization, and Sprout do not
consume these slots. Existing Bellman callers keep their original worker policy.

## Defaults and configuration

Set these environment variables before starting the JVM. They are read once on
the first proof request and cannot be changed by an individual request.

| Variable | Default | Accepted range |
| --- | --- | --- |
| `TRON_SAPLING_MAX_PROOFS` | 2 | 1–8 |
| `TRON_SAPLING_MEMORY_BUDGET_MIB` | 256 | 128–4096 |
| `TRON_SAPLING_WORKER_THREADS` | 2 | 1–8 |

Spend reserves **256 MiB**, Output **128 MiB**. Both the count and weighted-memory
limits must admit an operation. Defaults therefore allow one Spend or two
Outputs, but not a Spend plus an Output. A budget below 256 MiB cannot admit a
Spend. For example, a count limit of 2 and 512 MiB budget permit two Spends.

These are conservative working-set **reservation estimates**, not measured
allocation counters or a hard RSS limit. The fixed circuits have 98,777 Spend
and 7,827 Output constraints before the prover's input constraints (see their
existing circuit tests); reservations include headroom for vectors, FFT scratch,
multiexponentiation buckets and per-operation thread stacks. They exclude shared
parameter storage, the JVM, allocator retention, and other node work. Reassess
the estimates when changing circuits or proving internals. A hard process memory
limit requires OS/process isolation; this patch does not guarantee recovery from
OOM or constrain the entire JVM to the configured number of MiB.

No native admission queue is maintained. Exhausted capacity or contention on the
short admission lock returns the existing `false` result promptly and preserves
all output buffers and the proving context. Valid requests may therefore fail
transiently under load. Callers can use bounded retries/backoff at the wallet/API
layer; JNI does not spin or accumulate waiting proof jobs. Malformed or out-of-
range configuration refuses proving and sets `LIBRUSTZCASH_FFI_RESOURCE_CONFIG`
(3); the companion JNI reports `IllegalStateException`. Restart with corrected
configuration to retry. Verification remains available.

## Worker bounds and reservation lifetime

The shared CPU pool has `WORKER_THREADS` threads. FFT chunk sizes round up rather
than down, preventing uneven lengths from creating extra chunks. FFT's explicit
parallel split also uses at most that thread count. With `P` admitted operations
and `W` configured threads, this Sapling path uses at most `W + P*W` worker
threads, plus up to `P` calling JVM threads. Defaults allow at most 6 worker
threads. This bound describes the audited Sapling domain operations; the general
Bellman `scope` API is not a sandbox for arbitrary client closures.

Each admitted operation owns an RAII reservation. Every background CPU task also
owns a reference, including tasks queued in that pool. A failed proof or dropped
future cannot prematurely return capacity while its task is still running.
Task buffers are dropped before the task's reservation reference. Scoped FFT
threads join before their enclosing operation releases its reservation. Errors
and unwinding release capacity once all work actually finishes; a Java request
timeout does not forcibly stop native computation or immediately free its slot.
Cooperative cancellation is a separate extension.

The gate is only on the two proving FFI exports. java-tron `release_v4.8.3`
uses those exports in `ZenTransactionBuilder` and
`ShieldedTRC20ParametersBuilder`. Proof checking and binding-signature checking
do not acquire admission. Accepted proofs use the same circuit, randomness,
public inputs and verification equations as before.

## Tests and integration

```sh
cargo test --offline --locked -p librustzcash --lib
cargo test --offline --locked --release -p bellman --lib
```

Tests cover independent count/memory limits, concurrent admission, malformed
configuration, panic cleanup, and a caller unwinding while a real CPU task is
blocked: capacity stays reserved until that task exits. Bellman tests compare
FFT results and fixed-randomness proof components across legacy and bounded workers.

The companion SDK's `NativeProvingResourcesTest` uses an explicit instrumented
release JNI and child JVMs. It tests admission exhaustion with real valid
Spend/Output inputs, unchanged outputs, retries using the same nonempty context,
final binding-signature verification, validation while proving is saturated,
eight concurrent rejected callers, and configuration errors. Production builds
have no reserve/release test exports.

This branch builds on the panic-boundary/atomic-initialization changes in Rust
PR #16. The companion SDK builds on #23 and updates only configuration-error
reporting, tests, documentation and the Rust gitlink. Release integration still
needs to combine the independent fixes and rebuild all four packaged JNI
artifacts before updating java-tron's SDK dependency.

Local validation (macOS x86_64, JDK 8): 26 Rust library tests passed (one
fixture-dependent initializer test remains ignored by default), all 11 Bellman
tests passed in release mode, 42 Java tests passed with the instrumented release
JNI, and all 4 resource scenarios also passed with java-tron's production
parameters. The normal release JNI passed 35 tests and exports no injection or
reservation test symbols. Linux and aarch64 artifacts remain to be validated.
