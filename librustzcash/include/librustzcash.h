#ifndef LIBRUSTZCASH_INCLUDE_H_
#define LIBRUSTZCASH_INCLUDE_H_

#include <stdint.h>

extern "C" {
#ifdef WIN32
    typedef uint16_t codeunit;
#else
    typedef uint8_t codeunit;
#endif

    enum librustzcash_ffi_error {
        LIBRUSTZCASH_FFI_OK = 0,
        LIBRUSTZCASH_FFI_PANIC = 1,
        LIBRUSTZCASH_FFI_INVALID_ARGUMENT = 2,
        LIBRUSTZCASH_FFI_RESOURCE_CONFIG = 3
    };

    /// Checked and non-void Sapling/ZIP32/utility entries contain unwinding Rust
    /// panics and reset this calling-thread status. Legacy void entries remain
    /// fatal on failure: use their checked replacements for recovery.
    /// Equihash and Sprout are outside this contract.
    /// After EVERY recoverable call, bindings must read this status
    /// before invoking another entry and must propagate nonzero as failure.
    /// Reading clears it. Panic fallbacks are false, null, or INIT_PANIC.
    /// Output arrays and mutable contexts are committed only on success.
    /// Non-null pointers still require valid storage and exclusive context use.
    uint32_t librustzcash_take_last_error();

    /// Sapling Spend/Output proving shares process-wide admission limits.
    /// Capacity exhaustion returns false without changing outputs or context;
    /// it does not enqueue the request or consume verification capacity.
    /// Startup environment (read once at first proof): MAX_PROOFS 2 (1..8),
    /// MEMORY_BUDGET_MIB 256 (128..4096), WORKER_THREADS 2 (1..8), each prefixed
    /// TRON_SAPLING_. Spend reserves 256 MiB; Output reserves 128 MiB.
    /// These are working-set admission estimates, not a process RSS hard cap.
    /// Invalid configuration sets FFI_RESOURCE_CONFIG and refuses proving.

    void librustzcash_to_scalar(const unsigned char *input, unsigned char *result);

    /// Recoverable variant: false on failure; also inspect take_last_error().
    bool librustzcash_to_scalar_checked(const unsigned char *input, unsigned char *result);

    void librustzcash_ask_to_ak(const unsigned char *ask, unsigned char *result);

    /// Recoverable variant: false on failure; also inspect take_last_error().
    bool librustzcash_ask_to_ak_checked(const unsigned char *ask, unsigned char *result);

    void librustzcash_nsk_to_nk(const unsigned char *nsk, unsigned char *result);

    /// Recoverable variant: false on failure; also inspect take_last_error().
    bool librustzcash_nsk_to_nk_checked(const unsigned char *nsk, unsigned char *result);

    void librustzcash_crh_ivk(const unsigned char *ak, const unsigned char *nk, unsigned char *result);

    /// Recoverable variant: false on failure; also inspect take_last_error().
    bool librustzcash_crh_ivk_checked(const unsigned char *ak, const unsigned char *nk, unsigned char *result);

    bool librustzcash_check_diversifier(const unsigned char *diversifier);

    bool librustzcash_ivk_to_pkd(const unsigned char *ivk, const unsigned char *diversifier, unsigned char *result);

    /// Legacy ABI: initialization failure aborts the process. New callers must
    /// use the checked entry point below and propagate its error to the caller.
    void librustzcash_init_zksnark_params(
        const codeunit* spend_path,
        size_t spend_path_len,
        const char* spend_hash,
        const codeunit* output_path,
        size_t output_path_len,
        const char* output_hash
    );

    enum librustzcash_init_status {
        LIBRUSTZCASH_INIT_OK = 0,
        LIBRUSTZCASH_INIT_INVALID_ARGUMENT = 1,
        LIBRUSTZCASH_INIT_IO_ERROR = 2,
        LIBRUSTZCASH_INIT_TOO_LARGE = 3,
        LIBRUSTZCASH_INIT_HASH_MISMATCH = 4,
        LIBRUSTZCASH_INIT_INVALID_PARAMETERS = 5,
        LIBRUSTZCASH_INIT_ALREADY_INITIALIZED = 6,
        LIBRUSTZCASH_INIT_UNAVAILABLE = 7,
        LIBRUSTZCASH_INIT_PANIC = 8
    };

    /// Loads Sapling parameters and publishes both parameter sets and their
    /// verification keys together. Returns a librustzcash_init_status value.
    /// Expected input, I/O, hash and parsing failures return an error, not panic.
    /// Expected failure publishes nothing and permits retry; an existing set is
    /// retained. A panic during loading poisons the store: restart is required.
    /// Concurrent initialization is serialized. Repeating the same hash pair is
    /// successful without reopening files; a different pair is rejected.
    /// Each file is limited to 64 MiB, including its transcript. Its complete
    /// snapshot is hashed before those same bytes are parsed.
    /// Paths must point to readable codeunit arrays of the stated lengths (bytes
    /// on Unix, UTF-16 units on Windows), nonempty and without embedded NULs.
    /// Hashes must be valid NUL-terminated strings of 128 lowercase hex digits.
    /// Null pointers are rejected; other invalid pointers remain caller errors.
    /// The caller must treat nonzero status as initialization failure and must
    /// not mark initialization complete or start services requiring parameters.
    uint32_t librustzcash_init_zksnark_params_checked(
        const codeunit* spend_path,
        size_t spend_path_len,
        const char* spend_hash,
        const codeunit* output_path,
        size_t output_path_len,
        const char* output_hash
    );

    /// Validates the provided Equihash solution against
    /// the given parameters, input and nonce.
    bool librustzcash_eh_isvalid(
        uint32_t n,
        uint32_t k,
        const unsigned char* input,
        size_t input_len,
        const unsigned char* nonce,
        size_t nonce_len,
        const unsigned char* soln,
        size_t soln_len
    );

    /// Writes the "uncommitted" note value for empty leaves
    /// of the merkle tree. `result` must be a valid pointer
    /// to 32 bytes which will be written.
    void librustzcash_tree_uncommitted(
        unsigned char *result
    );

    /// Recoverable variant: false on failure; also inspect take_last_error().
    bool librustzcash_tree_uncommitted_checked(
        unsigned char *result
    );

    /// Computes a merkle tree hash for a given depth.
    /// The `depth` parameter should not be larger than
    /// 62.
    ///
    /// `a` and `b` each must be of length 32, and must each
    /// be scalars of BLS12-381.
    ///
    /// The result of the merkle tree hash is placed in
    /// `result`, which must also be of length 32.
    void librustzcash_merkle_hash(
        size_t depth,
        const unsigned char *a,
        const unsigned char *b,
        unsigned char *result
    );

    /// Recoverable variant: false on failure; also inspect take_last_error().
    bool librustzcash_merkle_hash_checked(
        size_t depth,
        const unsigned char *a,
        const unsigned char *b,
        unsigned char *result
    );

    /// Computes the signature for each Spend description, given the key
    /// `ask`, the re-randomization `ar`, the 32-byte sighash `sighash`,
    /// and an output `result` buffer of 64-bytes for the signature.
    ///
    /// This function will fail if the provided `ask` or `ar` are invalid.
    bool librustzcash_sapling_spend_sig(
        const unsigned char *ask,
        const unsigned char *ar,
        const unsigned char *sighash,
        unsigned char *result
    );

    /// Creates a Sapling proving context. Please free this when you're done.
    void * librustzcash_sapling_proving_ctx_init();

    /// This function (using the proving context) constructs a Spend proof
    /// given the necessary witness information. It outputs `cv` (the value
    /// commitment) and `rk` (so that you don't have to compute it) along
    /// with the proof.
    bool librustzcash_sapling_spend_proof(
        void *ctx,
        const unsigned char *ak,
        const unsigned char *nsk,
        const unsigned char *diversifier,
        const unsigned char *rcm,
        const unsigned char *ar,
        const uint64_t value,
        const unsigned char *anchor,
        const unsigned char *witness,
        unsigned char *cv,
        unsigned char *rk,
        unsigned char *zkproof
    );

    /// This function (using the proving context) constructs an Output
    /// proof given the necessary witness information. It outputs `cv`
    /// and the `zkproof`.
    /// Rejects the identity recipient public key and a zero ephemeral secret.
    /// These produce a public encryption shared secret. Rejection returns false
    /// without changing the context or outputs; historical verification is unchanged.
    bool librustzcash_sapling_output_proof(
        void *ctx,
        const unsigned char *esk,
        const unsigned char *diversifier,
        const unsigned char *pk_d,
        const unsigned char *rcm,
        const uint64_t value,
        unsigned char *cv,
        unsigned char *zkproof
    );

    /// This function (using the proving context) constructs a binding
    /// signature. You must provide the intended valueBalance so that
    /// we can internally check consistency.
    bool librustzcash_sapling_binding_sig(
        const void *ctx,
        int64_t valueBalance,
        const unsigned char *sighash,
        unsigned char *result
    );

    /// Frees a Sapling proving context returned from
    /// `librustzcash_sapling_proving_ctx_init`.
    void librustzcash_sapling_proving_ctx_free(void *);

    /// Recoverable variant: false on failure; also inspect take_last_error().
    bool librustzcash_sapling_proving_ctx_free_checked(void *);

    /// Creates a Sapling verification context. Please free this
    /// when you're done.
    void * librustzcash_sapling_verification_ctx_init();

    /// Check the validity of a Sapling Spend description,
    /// accumulating the value commitment into the context.
    bool librustzcash_sapling_check_spend(
        void *ctx,
        const unsigned char *cv,
        const unsigned char *anchor,
        const unsigned char *nullifier,
        const unsigned char *rk,
        const unsigned char *zkproof,
        const unsigned char *spendAuthSig,
        const unsigned char *sighashValue
    );

    /// Check the validity of a Sapling Output description,
    /// accumulating the value commitment into the context.
    bool librustzcash_sapling_check_output(
        void *ctx,
        const unsigned char *cv,
        const unsigned char *cm,
        const unsigned char *ephemeralKey,
        const unsigned char *zkproof
    );

    /// Finally checks the validity of the entire Sapling
    /// transaction given valueBalance and the binding signature.
    bool librustzcash_sapling_final_check(
        void *ctx,
        int64_t valueBalance,
        const unsigned char *bindingSig,
        const unsigned char *sighashValue
    );

    /// Check the validity of a Sapling Spend description
    /// This function is only called by specific contract
    bool librustzcash_sapling_check_spend_new(
            const unsigned char *cv,
            const unsigned char *anchor,
            const unsigned char *nullifier,
            const unsigned char *rk,
            const unsigned char *zkproof,
            const unsigned char *spendAuthSig,
            const unsigned char *sighashValue
    );

    /// Check the validity of a Sapling Output description,
    /// This function is only called by specific contract
    bool librustzcash_sapling_check_output_new(
            const unsigned char *cv,
            const unsigned char *cm,
            const unsigned char *ephemeralKey,
            const unsigned char *zkproof
    );

    /// Finally checks the validity of the entire Sapling
    /// transaction given valueBalance and the binding signature.
    /// This function is only called by specific contract
    bool librustzcash_sapling_final_check_new(
            int64_t valueBalance,
            const unsigned char *bindingSig,
            const unsigned char *sighashValue,
            const unsigned char *spendCv,
            size_t spendCvLen,
            const unsigned char *outputCv,
            size_t outputCvLen
    );

    /// Frees a Sapling verification context returned from
    /// `librustzcash_sapling_verification_ctx_init`.
    void librustzcash_sapling_verification_ctx_free(void *);

    /// Recoverable variant: false on failure; also inspect take_last_error().
    bool librustzcash_sapling_verification_ctx_free_checked(void *);

    /// Compute a Sapling nullifier.
    ///
    /// The `diversifier` parameter must be 11 bytes in length.
    /// The `pk_d`, `r`, `ak` and `nk` parameters must be of length 32.
    /// The result is also of length 32 and placed in `result`.
    /// Returns false if the diversifier or pk_d is not valid
    bool librustzcash_sapling_compute_nf(
        const unsigned char *diversifier,
        const unsigned char *pk_d,
        const uint64_t value,
        const unsigned char *r,
        const unsigned char *ak,
        const unsigned char *nk,
        const uint64_t position,
        unsigned char *result
    );

    /// Compute a Sapling commitment.
    ///
    /// The `diversifier` parameter must be 11 bytes in length.
    /// The `pk_d` and `r` parameters must be of length 32.
    /// The result is also of length 32 and placed in `result`.
    /// Returns false if the diversifier or pk_d is not valid
    bool librustzcash_sapling_compute_cm(
        const unsigned char *diversifier,
        const unsigned char *pk_d,
        const uint64_t value,
        const unsigned char *r,
        unsigned char *result
    );

    /// Compute [sk] [8] P for some 32-byte
    /// point P, and 32-byte Fs. If P or sk
    /// are invalid, returns false. Otherwise,
    /// the result is written to the 32-byte
    /// `result` buffer.
    bool librustzcash_sapling_ka_agree(
        const unsigned char *p,
        const unsigned char *sk,
        unsigned char *result
    );

    /// Compute g_d = GH(diversifier) and returns
    /// false if the diversifier is invalid.
    /// Computes [esk] g_d and writes the result
    /// to the 32-byte `result` buffer. Returns
    /// false if `esk` is not a valid scalar.
    bool librustzcash_sapling_ka_derivepublic(
        const unsigned char *diversifier,
        const unsigned char *esk,
        unsigned char *result
    );

    /// Generate uniformly random scalar in Jubjub.
    /// The result is of length 32.
    void librustzcash_sapling_generate_r(
        unsigned char *result
    );

    /// Recoverable variant: false on failure; also inspect take_last_error().
    bool librustzcash_sapling_generate_r_checked(
        unsigned char *result
    );

    /// Sprout JoinSplit proof generation.
    void librustzcash_sprout_prove(
        unsigned char *proof_out,

        const unsigned char *phi,
        const unsigned char *rt,
        const unsigned char *h_sig,

        const unsigned char *in_sk1,
        uint64_t in_value1,
        const unsigned char *in_rho1,
        const unsigned char *in_r1,
        const unsigned char *in_auth1,

        const unsigned char *in_sk2,
        uint64_t in_value2,
        const unsigned char *in_rho2,
        const unsigned char *in_r2,
        const unsigned char *in_auth2,

        const unsigned char *out_pk1,
        uint64_t out_value1,
        const unsigned char *out_r1,

        const unsigned char *out_pk2,
        uint64_t out_value2,
        const unsigned char *out_r2,

        uint64_t vpub_old,
        uint64_t vpub_new
    );

    /// Sprout JoinSplit proof verification.
    bool librustzcash_sprout_verify(
        const unsigned char *proof,
        const unsigned char *rt,
        const unsigned char *h_sig,
        const unsigned char *mac1,
        const unsigned char *mac2,
        const unsigned char *nf1,
        const unsigned char *nf2,
        const unsigned char *cm1,
        const unsigned char *cm2,
        uint64_t vpub_old,
        uint64_t vpub_new
    );

    /// Derive the master ExtendedSpendingKey from a seed.
    void librustzcash_zip32_xsk_master(
        const unsigned char *seed,
        size_t seedlen,
        unsigned char *xsk_master
    );

    /// Recoverable variant: false on failure; also inspect take_last_error().
    bool librustzcash_zip32_xsk_master_checked(
        const unsigned char *seed,
        size_t seedlen,
        unsigned char *xsk_master
    );

    /// Derive a child ExtendedSpendingKey from a parent.
    void librustzcash_zip32_xsk_derive(
        const unsigned char *xsk_parent,
        uint32_t i,
        unsigned char *xsk_i
    );

    /// Recoverable variant: false on failure; also inspect take_last_error().
    bool librustzcash_zip32_xsk_derive_checked(
        const unsigned char *xsk_parent,
        uint32_t i,
        unsigned char *xsk_i
    );

    /// Derive a child ExtendedFullViewingKey from a parent.
    bool librustzcash_zip32_xfvk_derive(
        const unsigned char *xfvk_parent,
        uint32_t i,
        unsigned char *xfvk_i
    );

    /// Derive a PaymentAddress from an ExtendedFullViewingKey.
    bool librustzcash_zip32_xfvk_address(
        const unsigned char *xfvk,
        const unsigned char *j,
        unsigned char *j_ret,
        unsigned char *addr_ret
    );
}

#endif // LIBRUSTZCASH_INCLUDE_H_
