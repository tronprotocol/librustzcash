//! Exported ABI: catch panics before leaving Rust and publish staged state only on success.
//! Internal implementations use the Rust ABI; never call another extern entry inside a guard.

use super::*;

#[no_mangle]
pub extern "system" fn librustzcash_init_zksnark_params(
    spend_path: *const InitCodeUnit,
    spend_path_len: usize,
    spend_hash: *const c_char,
    output_path: *const InitCodeUnit,
    output_path_len: usize,
    output_hash: *const c_char,
) {
    if librustzcash_init_zksnark_params_checked(
        spend_path,
        spend_path_len,
        spend_hash,
        output_path,
        output_path_len,
        output_hash,
    ) != 0
    {
        std::process::abort();
    }
}

#[no_mangle]
pub extern "system" fn librustzcash_init_zksnark_params_checked(
    spend_path: *const InitCodeUnit,
    spend_path_len: usize,
    spend_hash: *const c_char,
    output_path: *const InitCodeUnit,
    output_path_len: usize,
    output_hash: *const c_char,
) -> u32 {
    boundary::run(8, || {
        let value = librustzcash_init_zksnark_params_checked_impl(
            spend_path,
            spend_path_len,
            spend_hash,
            output_path,
            output_path_len,
            output_hash,
        );
        value
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_tree_uncommitted(result: *mut [c_uchar; 32]) {
    if !librustzcash_tree_uncommitted_checked(result) {
        std::process::abort();
    }
}

#[no_mangle]
pub extern "system" fn librustzcash_tree_uncommitted_checked(result: *mut [c_uchar; 32]) -> bool {
    boundary::run(false, || {
        if result.is_null() {
            boundary::invalid_argument();
            return false;
        }
        let mut result_local = [0u8; 32];
        librustzcash_tree_uncommitted_impl(&mut result_local);
        boundary::before_commit();
        unsafe {
            *result = result_local;
        }
        true
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_merkle_hash(
    depth: size_t,
    a: *const [c_uchar; 32],
    b: *const [c_uchar; 32],
    result: *mut [c_uchar; 32],
) {
    if !librustzcash_merkle_hash_checked(depth, a, b, result) {
        std::process::abort();
    }
}

#[no_mangle]
pub extern "system" fn librustzcash_merkle_hash_checked(
    depth: size_t,
    a: *const [c_uchar; 32],
    b: *const [c_uchar; 32],
    result: *mut [c_uchar; 32],
) -> bool {
    boundary::run(false, || {
        if a.is_null() || b.is_null() || result.is_null() {
            boundary::invalid_argument();
            return false;
        }
        let mut result_local = [0u8; 32];
        librustzcash_merkle_hash_impl(depth, a, b, &mut result_local);
        boundary::before_commit();
        unsafe {
            *result = result_local;
        }
        true
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_to_scalar(
    input: *const [c_uchar; 64],
    result: *mut [c_uchar; 32],
) {
    if !librustzcash_to_scalar_checked(input, result) {
        std::process::abort();
    }
}

#[no_mangle]
pub extern "system" fn librustzcash_to_scalar_checked(
    input: *const [c_uchar; 64],
    result: *mut [c_uchar; 32],
) -> bool {
    boundary::run(false, || {
        if input.is_null() || result.is_null() {
            boundary::invalid_argument();
            return false;
        }
        let mut result_local = [0u8; 32];
        librustzcash_to_scalar_impl(input, &mut result_local);
        boundary::before_commit();
        unsafe {
            *result = result_local;
        }
        true
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_ask_to_ak(
    ask: *const [c_uchar; 32],
    result: *mut [c_uchar; 32],
) {
    if !librustzcash_ask_to_ak_checked(ask, result) {
        std::process::abort();
    }
}

#[no_mangle]
pub extern "system" fn librustzcash_ask_to_ak_checked(
    ask: *const [c_uchar; 32],
    result: *mut [c_uchar; 32],
) -> bool {
    boundary::run(false, || {
        if ask.is_null() || result.is_null() {
            boundary::invalid_argument();
            return false;
        }
        let mut result_local = [0u8; 32];
        librustzcash_ask_to_ak_impl(ask, &mut result_local);
        boundary::before_commit();
        unsafe {
            *result = result_local;
        }
        true
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_nsk_to_nk(
    nsk: *const [c_uchar; 32],
    result: *mut [c_uchar; 32],
) {
    if !librustzcash_nsk_to_nk_checked(nsk, result) {
        std::process::abort();
    }
}

#[no_mangle]
pub extern "system" fn librustzcash_nsk_to_nk_checked(
    nsk: *const [c_uchar; 32],
    result: *mut [c_uchar; 32],
) -> bool {
    boundary::run(false, || {
        if nsk.is_null() || result.is_null() {
            boundary::invalid_argument();
            return false;
        }
        let mut result_local = [0u8; 32];
        librustzcash_nsk_to_nk_impl(nsk, &mut result_local);
        boundary::before_commit();
        unsafe {
            *result = result_local;
        }
        true
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_crh_ivk(
    ak: *const [c_uchar; 32],
    nk: *const [c_uchar; 32],
    result: *mut [c_uchar; 32],
) {
    if !librustzcash_crh_ivk_checked(ak, nk, result) {
        std::process::abort();
    }
}

#[no_mangle]
pub extern "system" fn librustzcash_crh_ivk_checked(
    ak: *const [c_uchar; 32],
    nk: *const [c_uchar; 32],
    result: *mut [c_uchar; 32],
) -> bool {
    boundary::run(false, || {
        if ak.is_null() || nk.is_null() || result.is_null() {
            boundary::invalid_argument();
            return false;
        }
        let mut result_local = [0u8; 32];
        librustzcash_crh_ivk_impl(ak, nk, &mut result_local);
        boundary::before_commit();
        unsafe {
            *result = result_local;
        }
        true
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_check_diversifier(diversifier: *const [c_uchar; 11]) -> bool {
    boundary::run(false, || {
        if diversifier.is_null() {
            boundary::invalid_argument();
            return false;
        }
        let value = librustzcash_check_diversifier_impl(diversifier);
        value
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_ivk_to_pkd(
    ivk: *const [c_uchar; 32],
    diversifier: *const [c_uchar; 11],
    result: *mut [c_uchar; 32],
) -> bool {
    boundary::run(false, || {
        if ivk.is_null() || diversifier.is_null() || result.is_null() {
            boundary::invalid_argument();
            return false;
        }
        let mut result_local = [0u8; 32];
        let value = librustzcash_ivk_to_pkd_impl(ivk, diversifier, &mut result_local);
        boundary::before_commit();
        if value {
            unsafe {
                *result = result_local;
            }
        }
        value
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_sapling_generate_r(result: *mut [c_uchar; 32]) {
    if !librustzcash_sapling_generate_r_checked(result) {
        std::process::abort();
    }
}

#[no_mangle]
pub extern "system" fn librustzcash_sapling_generate_r_checked(result: *mut [c_uchar; 32]) -> bool {
    boundary::run(false, || {
        if result.is_null() {
            boundary::invalid_argument();
            return false;
        }
        let mut result_local = [0u8; 32];
        librustzcash_sapling_generate_r_impl(&mut result_local);
        boundary::before_commit();
        unsafe {
            *result = result_local;
        }
        true
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_sapling_compute_nf(
    diversifier: *const [c_uchar; 11],
    pk_d: *const [c_uchar; 32],
    value: uint64_t,
    r: *const [c_uchar; 32],
    ak: *const [c_uchar; 32],
    nk: *const [c_uchar; 32],
    position: uint64_t,
    result: *mut [c_uchar; 32],
) -> bool {
    boundary::run(false, || {
        if diversifier.is_null()
            || pk_d.is_null()
            || r.is_null()
            || ak.is_null()
            || nk.is_null()
            || result.is_null()
        {
            boundary::invalid_argument();
            return false;
        }
        let mut result_local = [0u8; 32];
        let value = librustzcash_sapling_compute_nf_impl(
            diversifier,
            pk_d,
            value,
            r,
            ak,
            nk,
            position,
            &mut result_local,
        );
        boundary::before_commit();
        if value {
            unsafe {
                *result = result_local;
            }
        }
        value
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_sapling_compute_cm(
    diversifier: *const [c_uchar; 11],
    pk_d: *const [c_uchar; 32],
    value: uint64_t,
    r: *const [c_uchar; 32],
    result: *mut [c_uchar; 32],
) -> bool {
    boundary::run(false, || {
        if diversifier.is_null() || pk_d.is_null() || r.is_null() || result.is_null() {
            boundary::invalid_argument();
            return false;
        }
        let mut result_local = [0u8; 32];
        let value =
            librustzcash_sapling_compute_cm_impl(diversifier, pk_d, value, r, &mut result_local);
        boundary::before_commit();
        if value {
            unsafe {
                *result = result_local;
            }
        }
        value
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_sapling_ka_agree(
    p: *const [c_uchar; 32],
    sk: *const [c_uchar; 32],
    result: *mut [c_uchar; 32],
) -> bool {
    boundary::run(false, || {
        if p.is_null() || sk.is_null() || result.is_null() {
            boundary::invalid_argument();
            return false;
        }
        let mut result_local = [0u8; 32];
        let value = librustzcash_sapling_ka_agree_impl(p, sk, &mut result_local);
        boundary::before_commit();
        if value {
            unsafe {
                *result = result_local;
            }
        }
        value
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_sapling_ka_derivepublic(
    diversifier: *const [c_uchar; 11],
    esk: *const [c_uchar; 32],
    result: *mut [c_uchar; 32],
) -> bool {
    boundary::run(false, || {
        if diversifier.is_null() || esk.is_null() || result.is_null() {
            boundary::invalid_argument();
            return false;
        }
        let mut result_local = [0u8; 32];
        let value = librustzcash_sapling_ka_derivepublic_impl(diversifier, esk, &mut result_local);
        boundary::before_commit();
        if value {
            unsafe {
                *result = result_local;
            }
        }
        value
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_sapling_verification_ctx_init(
) -> *mut SaplingVerificationContext {
    boundary::run(std::ptr::null_mut(), || {
        let value = librustzcash_sapling_verification_ctx_init_impl();
        value
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_sapling_verification_ctx_free(
    ctx: *mut SaplingVerificationContext,
) {
    if !librustzcash_sapling_verification_ctx_free_checked(ctx) {
        std::process::abort();
    }
}

#[no_mangle]
pub extern "system" fn librustzcash_sapling_verification_ctx_free_checked(
    ctx: *mut SaplingVerificationContext,
) -> bool {
    boundary::run(false, || {
        if ctx.is_null() {
            boundary::invalid_argument();
            return false;
        }
        librustzcash_sapling_verification_ctx_free_impl(ctx);
        true
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_sapling_check_spend(
    ctx: *mut SaplingVerificationContext,
    cv: *const [c_uchar; 32],
    anchor: *const [c_uchar; 32],
    nullifier: *const [c_uchar; 32],
    rk: *const [c_uchar; 32],
    zkproof: *const [c_uchar; GROTH_PROOF_SIZE],
    spend_auth_sig: *const [c_uchar; 64],
    sighash_value: *const [c_uchar; 32],
) -> bool {
    boundary::run(false, || {
        if ctx.is_null()
            || cv.is_null()
            || anchor.is_null()
            || nullifier.is_null()
            || rk.is_null()
            || zkproof.is_null()
            || spend_auth_sig.is_null()
            || sighash_value.is_null()
        {
            boundary::invalid_argument();
            return false;
        }
        let mut ctx_local = unsafe { (*ctx).clone() };
        let value = librustzcash_sapling_check_spend_impl(
            &mut ctx_local,
            cv,
            anchor,
            nullifier,
            rk,
            zkproof,
            spend_auth_sig,
            sighash_value,
        );
        boundary::before_commit();
        if value {
            unsafe {
                *ctx = ctx_local;
            }
        }
        value
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_sapling_check_spend_new(
    cv: *const [c_uchar; 32],
    anchor: *const [c_uchar; 32],
    nullifier: *const [c_uchar; 32],
    rk: *const [c_uchar; 32],
    zkproof: *const [c_uchar; GROTH_PROOF_SIZE],
    spend_auth_sig: *const [c_uchar; 64],
    sighash_value: *const [c_uchar; 32],
) -> bool {
    boundary::run(false, || {
        if cv.is_null()
            || anchor.is_null()
            || nullifier.is_null()
            || rk.is_null()
            || zkproof.is_null()
            || spend_auth_sig.is_null()
            || sighash_value.is_null()
        {
            boundary::invalid_argument();
            return false;
        }
        let value = librustzcash_sapling_check_spend_new_impl(
            cv,
            anchor,
            nullifier,
            rk,
            zkproof,
            spend_auth_sig,
            sighash_value,
        );
        value
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_sapling_check_output(
    ctx: *mut SaplingVerificationContext,
    cv: *const [c_uchar; 32],
    cm: *const [c_uchar; 32],
    epk: *const [c_uchar; 32],
    zkproof: *const [c_uchar; GROTH_PROOF_SIZE],
) -> bool {
    boundary::run(false, || {
        if ctx.is_null() || cv.is_null() || cm.is_null() || epk.is_null() || zkproof.is_null() {
            boundary::invalid_argument();
            return false;
        }
        let mut ctx_local = unsafe { (*ctx).clone() };
        let value = librustzcash_sapling_check_output_impl(&mut ctx_local, cv, cm, epk, zkproof);
        boundary::before_commit();
        if value {
            unsafe {
                *ctx = ctx_local;
            }
        }
        value
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_sapling_check_output_new(
    cv: *const [c_uchar; 32],
    cm: *const [c_uchar; 32],
    epk: *const [c_uchar; 32],
    zkproof: *const [c_uchar; GROTH_PROOF_SIZE],
) -> bool {
    boundary::run(false, || {
        if cv.is_null() || cm.is_null() || epk.is_null() || zkproof.is_null() {
            boundary::invalid_argument();
            return false;
        }
        let value = librustzcash_sapling_check_output_new_impl(cv, cm, epk, zkproof);
        value
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_sapling_final_check(
    ctx: *mut SaplingVerificationContext,
    value_balance: int64_t,
    binding_sig: *const [c_uchar; 64],
    sighash_value: *const [c_uchar; 32],
) -> bool {
    boundary::run(false, || {
        if ctx.is_null() || binding_sig.is_null() || sighash_value.is_null() {
            boundary::invalid_argument();
            return false;
        }
        let mut ctx_local = unsafe { (*ctx).clone() };
        let value = librustzcash_sapling_final_check_impl(
            &mut ctx_local,
            value_balance,
            binding_sig,
            sighash_value,
        );
        boundary::before_commit();
        if value {
            unsafe {
                *ctx = ctx_local;
            }
        }
        value
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_sapling_final_check_new(
    value_balance: int64_t,
    binding_sig: *const [c_uchar; 64],
    sighash_value: *const [c_uchar; 32],
    spend_cv: *const c_uchar,
    spend_cv_len: size_t,
    output_cv: *const c_uchar,
    output_cv_len: size_t,
) -> bool {
    boundary::run(false, || {
        if binding_sig.is_null()
            || sighash_value.is_null()
            || spend_cv.is_null()
            || output_cv.is_null()
        {
            boundary::invalid_argument();
            return false;
        }
        let value = librustzcash_sapling_final_check_new_impl(
            value_balance,
            binding_sig,
            sighash_value,
            spend_cv,
            spend_cv_len,
            output_cv,
            output_cv_len,
        );
        value
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_sapling_output_proof(
    ctx: *mut SaplingProvingContext,
    esk: *const [c_uchar; 32],
    diversifier: *const [c_uchar; 11],
    pk_d: *const [c_uchar; 32],
    rcm: *const [c_uchar; 32],
    value: uint64_t,
    cv: *mut [c_uchar; 32],
    zkproof: *mut [c_uchar; GROTH_PROOF_SIZE],
) -> bool {
    boundary::run(false, || {
        if ctx.is_null()
            || esk.is_null()
            || diversifier.is_null()
            || pk_d.is_null()
            || rcm.is_null()
            || cv.is_null()
            || zkproof.is_null()
        {
            boundary::invalid_argument();
            return false;
        }
        // Admission precedes circuit synthesis, output writes and context copying.
        let worker = match proving_resources::acquire(proving_resources::Kind::Output) {
            Some(worker) => worker,
            None => return false,
        };
        let mut cv_local = [0u8; 32];
        let mut zkproof_local = [0u8; GROTH_PROOF_SIZE];
        let mut ctx_local = unsafe { (*ctx).clone() };
        let value = librustzcash_sapling_output_proof_impl(
            &mut ctx_local,
            &worker,
            esk,
            diversifier,
            pk_d,
            rcm,
            value,
            &mut cv_local,
            &mut zkproof_local,
        );
        boundary::before_commit();
        if value {
            unsafe {
                *cv = cv_local;
            }
            unsafe {
                *zkproof = zkproof_local;
            }
            unsafe {
                *ctx = ctx_local;
            }
        }
        value
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_sapling_spend_sig(
    ask: *const [c_uchar; 32],
    ar: *const [c_uchar; 32],
    sighash: *const [c_uchar; 32],
    result: *mut [c_uchar; 64],
) -> bool {
    boundary::run(false, || {
        if ask.is_null() || ar.is_null() || sighash.is_null() || result.is_null() {
            boundary::invalid_argument();
            return false;
        }
        let mut result_local = [0u8; 64];
        let value = librustzcash_sapling_spend_sig_impl(ask, ar, sighash, &mut result_local);
        boundary::before_commit();
        if value {
            unsafe {
                *result = result_local;
            }
        }
        value
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_sapling_binding_sig(
    ctx: *const SaplingProvingContext,
    value_balance: int64_t,
    sighash: *const [c_uchar; 32],
    result: *mut [c_uchar; 64],
) -> bool {
    boundary::run(false, || {
        if ctx.is_null() || sighash.is_null() || result.is_null() {
            boundary::invalid_argument();
            return false;
        }
        let mut result_local = [0u8; 64];
        let value =
            librustzcash_sapling_binding_sig_impl(ctx, value_balance, sighash, &mut result_local);
        boundary::before_commit();
        if value {
            unsafe {
                *result = result_local;
            }
        }
        value
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_sapling_spend_proof(
    ctx: *mut SaplingProvingContext,
    ak: *const [c_uchar; 32],
    nsk: *const [c_uchar; 32],
    diversifier: *const [c_uchar; 11],
    rcm: *const [c_uchar; 32],
    ar: *const [c_uchar; 32],
    value: uint64_t,
    anchor: *const [c_uchar; 32],
    witness: *const [c_uchar; 1 + 33 * SAPLING_TREE_DEPTH + 8],
    cv: *mut [c_uchar; 32],
    rk_out: *mut [c_uchar; 32],
    zkproof: *mut [c_uchar; GROTH_PROOF_SIZE],
) -> bool {
    boundary::run(false, || {
        if ctx.is_null()
            || ak.is_null()
            || nsk.is_null()
            || diversifier.is_null()
            || rcm.is_null()
            || ar.is_null()
            || anchor.is_null()
            || witness.is_null()
            || cv.is_null()
            || rk_out.is_null()
            || zkproof.is_null()
        {
            boundary::invalid_argument();
            return false;
        }
        // Admission precedes circuit synthesis, output writes and context copying.
        let worker = match proving_resources::acquire(proving_resources::Kind::Spend) {
            Some(worker) => worker,
            None => return false,
        };
        let mut cv_local = [0u8; 32];
        let mut rk_out_local = [0u8; 32];
        let mut zkproof_local = [0u8; GROTH_PROOF_SIZE];
        let mut ctx_local = unsafe { (*ctx).clone() };
        let value = librustzcash_sapling_spend_proof_impl(
            &mut ctx_local,
            &worker,
            ak,
            nsk,
            diversifier,
            rcm,
            ar,
            value,
            anchor,
            witness,
            &mut cv_local,
            &mut rk_out_local,
            &mut zkproof_local,
        );
        boundary::before_commit();
        if value {
            unsafe {
                *cv = cv_local;
            }
            unsafe {
                *rk_out = rk_out_local;
            }
            unsafe {
                *zkproof = zkproof_local;
            }
            unsafe {
                *ctx = ctx_local;
            }
        }
        value
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_sapling_proving_ctx_init() -> *mut SaplingProvingContext {
    boundary::run(std::ptr::null_mut(), || {
        let value = librustzcash_sapling_proving_ctx_init_impl();
        value
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_sapling_proving_ctx_free(ctx: *mut SaplingProvingContext) {
    if !librustzcash_sapling_proving_ctx_free_checked(ctx) {
        std::process::abort();
    }
}

#[no_mangle]
pub extern "system" fn librustzcash_sapling_proving_ctx_free_checked(
    ctx: *mut SaplingProvingContext,
) -> bool {
    boundary::run(false, || {
        if ctx.is_null() {
            boundary::invalid_argument();
            return false;
        }
        librustzcash_sapling_proving_ctx_free_impl(ctx);
        true
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_zip32_xsk_master(
    seed: *const c_uchar,
    seedlen: size_t,
    xsk_master: *mut [c_uchar; 169],
) {
    if !librustzcash_zip32_xsk_master_checked(seed, seedlen, xsk_master) {
        std::process::abort();
    }
}

#[no_mangle]
pub extern "system" fn librustzcash_zip32_xsk_master_checked(
    seed: *const c_uchar,
    seedlen: size_t,
    xsk_master: *mut [c_uchar; 169],
) -> bool {
    boundary::run(false, || {
        if seed.is_null() || xsk_master.is_null() {
            boundary::invalid_argument();
            return false;
        }
        let mut xsk_master_local = [0u8; 169];
        librustzcash_zip32_xsk_master_impl(seed, seedlen, &mut xsk_master_local);
        boundary::before_commit();
        unsafe {
            *xsk_master = xsk_master_local;
        }
        true
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_zip32_xsk_derive(
    xsk_parent: *const [c_uchar; 169],
    i: uint32_t,
    xsk_i: *mut [c_uchar; 169],
) {
    if !librustzcash_zip32_xsk_derive_checked(xsk_parent, i, xsk_i) {
        std::process::abort();
    }
}

#[no_mangle]
pub extern "system" fn librustzcash_zip32_xsk_derive_checked(
    xsk_parent: *const [c_uchar; 169],
    i: uint32_t,
    xsk_i: *mut [c_uchar; 169],
) -> bool {
    boundary::run(false, || {
        if xsk_parent.is_null() || xsk_i.is_null() {
            boundary::invalid_argument();
            return false;
        }
        let mut xsk_i_local = [0u8; 169];
        librustzcash_zip32_xsk_derive_impl(xsk_parent, i, &mut xsk_i_local);
        boundary::before_commit();
        unsafe {
            *xsk_i = xsk_i_local;
        }
        true
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_zip32_xfvk_derive(
    xfvk_parent: *const [c_uchar; 169],
    i: uint32_t,
    xfvk_i: *mut [c_uchar; 169],
) -> bool {
    boundary::run(false, || {
        if xfvk_parent.is_null() || xfvk_i.is_null() {
            boundary::invalid_argument();
            return false;
        }
        let mut xfvk_i_local = [0u8; 169];
        let value = librustzcash_zip32_xfvk_derive_impl(xfvk_parent, i, &mut xfvk_i_local);
        boundary::before_commit();
        if value {
            unsafe {
                *xfvk_i = xfvk_i_local;
            }
        }
        value
    })
}

#[no_mangle]
pub extern "system" fn librustzcash_zip32_xfvk_address(
    xfvk: *const [c_uchar; 169],
    j: *const [c_uchar; 11],
    j_ret: *mut [c_uchar; 11],
    addr_ret: *mut [c_uchar; 43],
) -> bool {
    boundary::run(false, || {
        if xfvk.is_null() || j.is_null() || j_ret.is_null() || addr_ret.is_null() {
            boundary::invalid_argument();
            return false;
        }
        let mut j_ret_local = [0u8; 11];
        let mut addr_ret_local = [0u8; 43];
        let value =
            librustzcash_zip32_xfvk_address_impl(xfvk, j, &mut j_ret_local, &mut addr_ret_local);
        boundary::before_commit();
        if value {
            unsafe {
                *j_ret = j_ret_local;
            }
            unsafe {
                *addr_ret = addr_ret_local;
            }
        }
        value
    })
}
