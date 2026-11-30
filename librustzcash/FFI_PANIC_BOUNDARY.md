# Sapling and ZIP32 panic boundary

The release library now uses `panic = 'unwind'`. The crate refuses to compile
with `panic = 'abort'`, because that would silently disable recovery. The 32
recoverable entry points in `src/ffi.rs` catch unwinding Rust panics **inside**
the exported function. Their implementations in `rustzcash.rs` use the ordinary
Rust ABI, so a panic does not first cross another non-unwinding `extern` boundary.
Sprout and Equihash are outside this change; their implementations are unchanged.

## Return and binding contract

`librustzcash_take_last_error()` returns and clears the calling thread's status:

| Value | Meaning |
| --- | --- |
| 0 | No boundary error; still inspect the function's normal return value |
| 1 | A Rust panic was caught |
| 2 | A null argument was rejected by the boundary |
| 3 | Sapling proving resource configuration is invalid |

Every recoverable entry resets this status. Read it before making another Rust
call on that thread. Panic returns `false` for boolean operations, null for
context constructors, and `LIBRUSTZCASH_INIT_PANIC` (8) for checked initialization.
Expected initialization errors keep their existing codes. Ordinary invalid
proofs continue to return `false`; no proof acceptance rules are changed.

Eleven formerly void operations have new `_checked` boolean counterparts. JNI
must use these, propagate `false`, and check the boundary status after every
operation, including existing boolean and pointer-returning operations. The old
void symbols remain fail-closed: failure aborts rather than silently returning
unchanged bytes as fresh randomness, a derived key, or a successful operation.
The existing checked initializer replaces the legacy void initializer.

**Rust and JNI must ship together.** Merely relinking an old JNI against this
library does not provide the new contract. The companion JNI preserves Java
method signatures and throws `IllegalStateException` for a caught panic, after
releasing native array/string resources. An existing pending exception wins.

## State and output publication

Each output is computed into a local fixed-size array. Mutable proving and
verification contexts are cloned into owned local values. Only a successful
implementation result commits those values to caller storage. False returns and
panics leave original arrays and contexts unchanged, so the same context can be
retried. Input/output aliasing is safe at the Rust boundary because publication
occurs after the implementation finishes reading inputs. The JNI's separate
array-copy contracts still apply.

Current contexts consist solely of owned scalar/point values with no fallible
destructors. Adding shared state, interior mutability, or custom `Drop` requires
reassessing this guarantee; `AssertUnwindSafe` is not a rollback mechanism.

This branch depends on the checked, atomic parameter initializer from commit
`0e03e8e758567bccfbeb6f4561eb9b0eece3abf8`. Parameters publish as one immutable
object. A panic while holding the loader lock leaves the store poisoned and
unavailable; initialization must fail and the node must not start parameter-
dependent services. A restart is required for that case. Expected file/hash
errors still permit retry. Free functions consume a handle; callers must never
reuse a freed pointer or race access to a context.

This boundary supplements the independent randomness, verification-state, and
Merkle-depth fixes. Release integration must combine those commits and retain
their explicit expected-error handling inside ordinary Rust implementations;
their checked exported names must not be nested inside a `catch_unwind` closure.

## Validation

```sh
cargo test --offline --locked -p librustzcash --lib
cargo build --offline --locked --release -p librustzcash
```

Unit tests cover real implementation panics, output preservation, status reset,
thread isolation, null pointers, constructor failure/retry, and a panic payload
whose destructor itself panics. Destruction is separately guarded; only a second
panicking payload is intentionally leaked to prevent an unwind through FFI.

The companion SDK runs child JVMs with `-Xcheck:jni` against a **release** build
using the opt-in `ffi-panic-test` feature. Its bridge injects one-shot, thread-local
panics at entry, before staged output/context commit, during parameter loading,
and through Bellman's CPU pool and scoped workers. It covers every JNI method,
real Spend/Output proofs, retry on the same contexts, and final binding-signature
verification against a fresh context. SDK and production parameter sets can be
selected independently. Ordinary `cargo test` alone does not establish release
JNI containment.

Validated locally on macOS x86_64 with JDK 8: 20 Rust unit tests passed (the
fixture-dependent initialization unit test remains ignored by default), 38 Java
tests passed with the instrumented release JNI, all 3 panic scenarios also passed
with java-tron's production parameters, and 35 Java tests passed against the
uninstrumented release JNI. A forced `panic=abort` build was rejected by the
compile-time guard. The ordinary Rust library exports no injection symbol.
Linux and aarch64 release artifacts remain to be built and validated.

Never distribute an artifact built with `ffi-panic-test`. Default builds have no
injection entry point and no environment-variable panic trigger. JNI build/test
instructions are in the companion SDK's `docs/ffi-panic-boundary.md`.

## Limits

This contains unwinding Rust panics, including worker panics propagated back to
the calling thread. It cannot contain invalid-pointer UB, segmentation faults,
allocation aborts, explicit process aborts, a panic hook that aborts, or double
panics during stack unwinding. FFI pointer capacity and exclusive-access
contracts still apply. See Rust's [catch_unwind documentation](https://doc.rust-lang.org/std/panic/fn.catch_unwind.html)
and [FFI unwind rules](https://doc.rust-lang.org/nomicon/ffi.html#ffi-and-unwinding).
