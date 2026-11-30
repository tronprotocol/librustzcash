use super::*;
use std::ffi::CString;

fn context() -> SaplingVerificationContext {
    SaplingVerificationContext {
        bvk: edwards::Point::zero(),
    }
}

fn nonempty_context() -> SaplingVerificationContext {
    SaplingVerificationContext {
        bvk: JUBJUB
            .generator(FixedGenerators::ValueCommitmentValue)
            .clone()
            .into(),
    }
}

fn commitment() -> [u8; 32] {
    let mut bytes = [0; 32];
    JUBJUB
        .generator(FixedGenerators::ValueCommitmentRandomness)
        .write(&mut bytes[..])
        .unwrap();
    bytes
}

#[test]
fn invalid_spend_anchor_preserves_verification_context() {
    for mut ctx in vec![context(), nonempty_context()] {
        let saved = ctx.bvk.clone();
        assert!(!librustzcash_sapling_check_spend(
            &mut ctx,
            &commitment(),
            &[255; 32],
            &[0; 32],
            &[0; 32],
            &[0; GROTH_PROOF_SIZE],
            &[0; 64],
            &[0; 32],
        ));
        assert!(ctx.bvk == saved, "invalid Spend anchor changed bvk");
    }
}

#[test]
fn invalid_output_commitment_preserves_verification_context() {
    for mut ctx in vec![context(), nonempty_context()] {
        let saved = ctx.bvk.clone();
        assert!(!librustzcash_sapling_check_output(
            &mut ctx,
            &commitment(),
            &[255; 32],
            &[0; 32],
            &[0; GROTH_PROOF_SIZE],
        ));
        assert!(ctx.bvk == saved, "invalid Output commitment changed bvk");
    }
}

#[derive(Clone)]
struct Spend {
    cv: [u8; 32],
    anchor: [u8; 32],
    nf: [u8; 32],
    rk: [u8; 32],
    proof: [u8; GROTH_PROOF_SIZE],
    sig: [u8; 64],
    sighash: [u8; 32],
}

impl Spend {
    fn check(&self, ctx: &mut SaplingVerificationContext) -> bool {
        librustzcash_sapling_check_spend(
            ctx,
            &self.cv,
            &self.anchor,
            &self.nf,
            &self.rk,
            &self.proof,
            &self.sig,
            &self.sighash,
        )
    }

    fn check_without_context(&self) -> bool {
        librustzcash_sapling_check_spend_new(
            &self.cv,
            &self.anchor,
            &self.nf,
            &self.rk,
            &self.proof,
            &self.sig,
            &self.sighash,
        )
    }
}

#[derive(Clone)]
struct Output {
    cv: [u8; 32],
    cm: [u8; 32],
    epk: [u8; 32],
    proof: [u8; GROTH_PROOF_SIZE],
}

impl Output {
    fn check(&self, ctx: &mut SaplingVerificationContext) -> bool {
        librustzcash_sapling_check_output(ctx, &self.cv, &self.cm, &self.epk, &self.proof)
    }

    fn check_without_context(&self) -> bool {
        librustzcash_sapling_check_output_new(&self.cv, &self.cm, &self.epk, &self.proof)
    }
}

fn scalar(value: u8) -> [u8; 32] {
    let mut bytes = [0; 32];
    bytes[0] = value;
    bytes
}

fn increment_field(bytes: &mut [u8; 32]) {
    let mut field = Fr::from_repr(read_le(bytes)).unwrap();
    field.add_assign(&Fr::one());
    field.into_repr().write_le(&mut bytes[..]).unwrap();
}

// Build a valid transaction with known private keys, a depth-32 membership path,
// and value balance 10 - 7 = 3. Generate fresh proofs for the loaded parameters,
// so the same test works with SDK and production parameter ceremonies.
fn transaction() -> (Spend, Output, [u8; 64]) {
    let mut proving = SaplingProvingContext {
        bsk: Fs::zero(),
        bvk: edwards::Point::zero(),
    };
    let mut ak = [0; 32];
    let mut nk = [0; 32];
    let mut ivk = [0; 32];
    let mut pk_d = [0; 32];
    let d = [
        0x4c, 0x41, 0x8c, 0xf6, 0x5a, 0x72, 0x10, 0xd9, 0xb6, 0x65, 0x88,
    ];
    librustzcash_ask_to_ak(&scalar(1), &mut ak);
    librustzcash_nsk_to_nk(&scalar(2), &mut nk);
    librustzcash_crh_ivk(&ak, &nk, &mut ivk);
    assert!(librustzcash_ivk_to_pkd(&ivk, &d, &mut pk_d));
    let mut spend = Spend {
        cv: [0; 32],
        anchor: [0; 32],
        nf: [0; 32],
        rk: [0; 32],
        proof: [0; GROTH_PROOF_SIZE],
        sig: [0; 64],
        sighash: [42; 32],
    };
    assert!(librustzcash_sapling_compute_cm(
        &d,
        &pk_d,
        10,
        &scalar(5),
        &mut spend.anchor
    ));
    assert!(librustzcash_sapling_compute_nf(
        &d,
        &pk_d,
        10,
        &scalar(5),
        &ak,
        &nk,
        0,
        &mut spend.nf
    ));
    let mut witness = [0; 1 + 33 * SAPLING_TREE_DEPTH + 8];
    witness[0] = SAPLING_TREE_DEPTH as u8;
    for depth in 0..SAPLING_TREE_DEPTH {
        witness[1 + 33 * depth] = 32;
        let mut parent = [0; 32];
        librustzcash_merkle_hash(depth, &spend.anchor, &[0; 32], &mut parent);
        spend.anchor = parent;
    }
    assert!(librustzcash_sapling_spend_proof(
        &mut proving,
        &ak,
        &scalar(2),
        &d,
        &scalar(5),
        &scalar(3),
        10,
        &spend.anchor,
        &witness,
        &mut spend.cv,
        &mut spend.rk,
        &mut spend.proof
    ));
    assert!(librustzcash_sapling_spend_sig(
        &scalar(1),
        &scalar(3),
        &spend.sighash,
        &mut spend.sig
    ));

    let mut output = Output {
        cv: [0; 32],
        cm: [0; 32],
        epk: [0; 32],
        proof: [0; GROTH_PROOF_SIZE],
    };
    assert!(librustzcash_sapling_output_proof(
        &mut proving,
        &scalar(4),
        &d,
        &pk_d,
        &scalar(6),
        7,
        &mut output.cv,
        &mut output.proof
    ));
    assert!(librustzcash_sapling_compute_cm(
        &d,
        &pk_d,
        7,
        &scalar(6),
        &mut output.cm
    ));
    assert!(librustzcash_sapling_ka_derivepublic(
        &d,
        &scalar(4),
        &mut output.epk
    ));
    let mut binding_sig = [0; 64];
    assert!(librustzcash_sapling_binding_sig(
        &proving,
        3,
        &spend.sighash,
        &mut binding_sig
    ));
    (spend, output, binding_sig)
}

// Run alone, in release mode: this initializes process-global parameters and
// generates real Sapling proofs. See VERIFICATION_CONTEXT.md for invocation.
#[test]
#[ignore]
fn real_proof_failures_preserve_context_and_allow_retry() {
    let directory = PathBuf::from(
        std::env::var_os("SAPLING_TEST_PARAMS_DIR").expect("SAPLING_TEST_PARAMS_DIR"),
    );
    let sh = CString::new(std::env::var("SAPLING_TEST_SPEND_HASH").unwrap_or_else(|_| "8270785a1a0d0bc77196f000ee6d221c9c9894f55307bd9357c3f0105d31ca63991ab91324160d8f53e2bbd3c2633a6eb8bdf5205d822e7f3f73edac51b2b70c".into())).unwrap();
    let oh = CString::new(std::env::var("SAPLING_TEST_OUTPUT_HASH").unwrap_or_else(|_| "657e3d38dbb5cb5e7dd2970e8b03d69b4787dd907285b5a7f0790dcc8072f60bf593b32cc2d1c030e00ff5ae64bf84c5c3beb84ddc841d48264b4a171744d028".into())).unwrap();
    init_zksnark_params(
        &directory.join("sapling-spend.params"),
        sh.as_ptr(),
        &directory.join("sapling-output.params"),
        oh.as_ptr(),
    );
    let (spend, output, binding_sig) = transaction();
    assert!(spend.check_without_context());
    assert!(output.check_without_context());
    let mut clean = context();
    assert!(spend.check(&mut clean));
    assert!(output.check(&mut clean));
    assert!(librustzcash_sapling_final_check(
        &mut clean,
        3,
        &binding_sig,
        &spend.sighash
    ));

    let mut spend_cases = Vec::new();
    // Keep the signature and proof validly encoded; change only a circuit input.
    // The signature does not include the anchor, so rejection reaches Groth16.
    let mut wrong_anchor = spend.clone();
    increment_field(&mut wrong_anchor.anchor);
    assert!(Proof::<Bls12>::read(&wrong_anchor.proof[..]).is_ok());
    spend_cases.push(("Groth16 rejection", wrong_anchor));
    let mut bad_sig = spend.clone();
    bad_sig.sighash[0] ^= 1;
    spend_cases.push(("signature rejection", bad_sig));
    let mut bad_proof = spend.clone();
    bad_proof.proof = [0; GROTH_PROOF_SIZE];
    assert!(Proof::<Bls12>::read(&bad_proof.proof[..]).is_err());
    spend_cases.push(("proof decoding", bad_proof));

    for (label, bad) in spend_cases {
        assert!(
            !bad.check_without_context(),
            "{} accepted without context",
            label
        );
        for prefix in &[false, true] {
            let mut reused = context();
            if *prefix {
                assert!(output.check(&mut reused));
            }
            let saved = reused.bvk.clone();
            assert!(!bad.check(&mut reused), "{} accepted", label);
            assert!(reused.bvk == saved, "Spend {} changed bvk", label);
            assert!(spend.check(&mut reused));
            if !*prefix {
                assert!(output.check(&mut reused));
            }
            assert!(
                reused.bvk == clean.bvk,
                "Spend retry differs from fresh context"
            );
            assert!(librustzcash_sapling_final_check(
                &mut reused,
                3,
                &binding_sig,
                &spend.sighash
            ));
        }
    }

    let mut output_cases = Vec::new();
    let mut wrong_cm = output.clone();
    increment_field(&mut wrong_cm.cm);
    assert!(Proof::<Bls12>::read(&wrong_cm.proof[..]).is_ok());
    output_cases.push(("Groth16 rejection", wrong_cm));
    let mut bad_epk = output.clone();
    bad_epk.epk = scalar(1); // Identity point: rejected by the existing small-order check.
    output_cases.push(("small-order ephemeral key", bad_epk));
    let mut bad_proof = output.clone();
    bad_proof.proof = [0; GROTH_PROOF_SIZE];
    assert!(Proof::<Bls12>::read(&bad_proof.proof[..]).is_err());
    output_cases.push(("proof decoding", bad_proof));
    for (label, bad) in output_cases {
        assert!(
            !bad.check_without_context(),
            "{} accepted without context",
            label
        );
        for prefix in &[false, true] {
            let mut reused = context();
            if *prefix {
                assert!(spend.check(&mut reused));
            }
            let saved = reused.bvk.clone();
            assert!(!bad.check(&mut reused), "{} accepted", label);
            assert!(reused.bvk == saved, "Output {} changed bvk", label);
            assert!(output.check(&mut reused));
            if !*prefix {
                assert!(spend.check(&mut reused));
            }
            assert!(
                reused.bvk == clean.bvk,
                "Output retry differs from fresh context"
            );
            assert!(librustzcash_sapling_final_check(
                &mut reused,
                3,
                &binding_sig,
                &spend.sighash
            ));
        }
    }
}
