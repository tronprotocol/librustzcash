use super::*;
use rng::test_support::with_failure;
use std::ffi::CString;

fn context() -> SaplingProvingContext {
    SaplingProvingContext {
        bsk: Fs::one(),
        bvk: JUBJUB
            .generator(FixedGenerators::ValueCommitmentRandomness)
            .clone()
            .into(),
    }
}

#[test]
fn scalar_and_signature_entropy_errors_preserve_outputs() {
    for written in &[0, 16, 32] {
        let mut scalar = [9u8; 32];
        with_failure(*written, || {
            assert!(!librustzcash_sapling_generate_r_checked(&mut scalar));
        });
        assert_eq!(scalar, [9; 32]);

        let mut ask = [0u8; 32];
        ask[0] = 1;
        let mut signature = [9u8; 64];
        with_failure(*written, || {
            assert!(!librustzcash_sapling_spend_sig(
                &ask,
                &[0; 32],
                &[3; 32],
                &mut signature,
            ));
        });
        assert!(signature.iter().all(|b| *b == 9));

        let ctx = context();
        let saved_bvk = ctx.bvk.clone();
        with_failure(*written, || {
            assert!(!librustzcash_sapling_binding_sig(
                &ctx,
                0,
                &[3; 32],
                &mut signature
            ));
        });
        assert!(ctx.bsk == Fs::one());
        assert!(ctx.bvk == saved_bvk);
        assert!(signature.iter().all(|b| *b == 9));

        // After the injected failure is removed, the same context still signs.
        assert!(librustzcash_sapling_binding_sig(
            &ctx,
            0,
            &[3; 32],
            &mut signature
        ));
        let key = redjubjub::PublicKey(ctx.bvk.clone());
        let mut message = [3; 64];
        key.0.write(&mut message[..32]).unwrap();
        assert!(key.verify(
            &message,
            &Signature::read(&signature[..]).unwrap(),
            FixedGenerators::ValueCommitmentRandomness,
            &JUBJUB,
        ));
        assert!(librustzcash_sapling_generate_r_checked(&mut scalar));
        assert!(Fs::from_repr(read_fs(&scalar)).is_ok());
    }
}

// Run alone: this test initializes process-global proving parameters.
// SAPLING_TEST_PARAMS_DIR=/path/to/params cargo test -p librustzcash --lib \
//   entropy_tests::proof_entropy_errors_with_parameters -- --ignored --exact
#[test]
#[ignore]
fn proof_entropy_errors_with_parameters() {
    let directory = PathBuf::from(
        std::env::var_os("SAPLING_TEST_PARAMS_DIR")
            .expect("set SAPLING_TEST_PARAMS_DIR to the Sapling parameter directory"),
    );
    let spend_hash = CString::new("8270785a1a0d0bc77196f000ee6d221c9c9894f55307bd9357c3f0105d31ca63991ab91324160d8f53e2bbd3c2633a6eb8bdf5205d822e7f3f73edac51b2b70c").unwrap();
    let output_hash = CString::new("657e3d38dbb5cb5e7dd2970e8b03d69b4787dd907285b5a7f0790dcc8072f60bf593b32cc2d1c030e00ff5ae64bf84c5c3beb84ddc841d48264b4a171744d028").unwrap();
    init_zksnark_params(
        &directory.join("sapling-spend.params"),
        spend_hash.as_ptr(),
        &directory.join("sapling-output.params"),
        output_hash.as_ptr(),
    );
    let mut key = [0u8; 32];
    JUBJUB
        .generator(FixedGenerators::SpendingKeyGenerator)
        .write(&mut key[..])
        .unwrap();
    let diversifier = [
        0x4c, 0x41, 0x8c, 0xf6, 0x5a, 0x72, 0x10, 0xd9, 0xb6, 0x65, 0x88,
    ];
    let mut witness = [0u8; 1 + 33 * SAPLING_TREE_DEPTH + 8];
    witness[0] = SAPLING_TREE_DEPTH as u8;
    for i in 0..SAPLING_TREE_DEPTH {
        witness[1 + 33 * i] = 32;
    }
    for written in &[0, 16, 32] {
        let mut ctx = context();
        let saved_bvk = ctx.bvk.clone();
        let mut cv = [9u8; 32];
        let mut rk = [9u8; 32];
        let mut proof = [9u8; GROTH_PROOF_SIZE];
        with_failure(*written, || {
            assert!(!librustzcash_sapling_spend_proof(
                &mut ctx,
                &key,
                &[0; 32],
                &diversifier,
                &[0; 32],
                &[0; 32],
                0,
                &[0; 32],
                &witness,
                &mut cv,
                &mut rk,
                &mut proof,
            ));
        });
        assert!(ctx.bsk == Fs::one());
        assert!(ctx.bvk == saved_bvk);
        assert_eq!(cv, [9; 32]);
        assert_eq!(rk, [9; 32]);
        assert!(proof.iter().all(|b| *b == 9));

        with_failure(*written, || {
            assert!(!librustzcash_sapling_output_proof(
                &mut ctx,
                &[0; 32],
                &diversifier,
                &key,
                &[0; 32],
                0,
                &mut cv,
                &mut proof,
            ));
        });
        assert!(ctx.bsk == Fs::one());
        assert!(ctx.bvk == saved_bvk);
        assert_eq!(cv, [9; 32]);
        assert!(proof.iter().all(|b| *b == 9));
    }
}
