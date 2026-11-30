# Sapling verification context failure semantics

`librustzcash_sapling_check_spend` adds a Spend value commitment to the
verification context only after its signature and proof pass. Similarly,
`librustzcash_sapling_check_output` subtracts an Output commitment only after its
proof passes. Any `false` return leaves the accumulated commitment (`bvk`)
unchanged, including when the context already contains successful checks.

Previously, both functions updated the context before validating the remaining
fields, signature and proof. Reusing that context after rejection could then
make a valid transaction fail its final binding-signature check.

This changes when the existing commitment calculation is committed, not proof
acceptance rules, point decoding, subgroup checks, public inputs, or signatures.
The context-free `_new` verification entry points and Sprout are unchanged.
Parameter initialization, missing-parameter errors and proving-context recovery
are separate changes; this patch does not include those fixes. Callers must still
initialize parameters successfully before verification and provide valid pointers
with exclusive access to a context while modifying it.

## Regression tests

Run the ordinary library tests from the workspace root:

```sh
cargo test --offline --locked -p librustzcash --lib
```

The two new ordinary tests check invalid Spend anchors and Output commitments
against empty and nonempty contexts without loading parameters.

Run the real-proof test separately in release mode:

```sh
SAPLING_TEST_PARAMS_DIR=/absolute/path/to/sdk/src/test/resources/params \
  cargo test --offline --locked --release -p librustzcash --lib \
  verification_tests::real_proof_failures_preserve_context_and_allow_retry \
  -- --ignored --exact
```

It is ignored by default because it requires parameter files, initializes global
state and generates proofs. The default expected hashes match the SDK fixtures.
For java-tron production parameters, also set `SAPLING_TEST_SPEND_HASH` and
`SAPLING_TEST_OUTPUT_HASH` to the fixed trusted production hashes.

The test generates a valid Spend/Output pair, checks both the stateful and
context-free APIs, and verifies the final binding signature. It then checks
signature rejection, malformed proof encodings, a small-order ephemeral key,
and actual Groth16 rejection by changing otherwise valid public inputs while
retaining a correctly encoded proof and valid Spend authorization signature.
Each failure must leave an empty or previously used context unchanged. Retrying
with valid inputs must produce the same accumulated commitment as a fresh
context and pass the final binding-signature check.

No JNI signature change is required. To ship the fix, the SDK must adopt this Rust
revision (or a revision combining the desired independent fixes), rebuild the
native libraries, and replace the resources included in its published JAR.
