use super::*;
use bellman::groth16::VerifyingKey;
use pairing::{
    bls12_381::{G1Affine, G2Affine},
    CurveAffine,
};
use std::ffi::CString;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Barrier;
use std::thread;

static NEXT_FILE: AtomicUsize = AtomicUsize::new(0);

struct Fixture(PathBuf);

impl Fixture {
    fn new(bytes: &[u8]) -> Self {
        let path = std::env::temp_dir().join(format!(
            "sapling-参数-{}-{}.params",
            std::process::id(),
            NEXT_FILE.fetch_add(1, Ordering::Relaxed),
        ));
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap();
        file.write_all(bytes).unwrap();
        Fixture(path)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn hash(bytes: &[u8]) -> [u8; 64] {
    let mut hasher = Blake2b::new(64);
    hasher.update(bytes);
    let mut result = [0; 64];
    result.copy_from_slice(hasher.finalize().as_bytes());
    result
}

// A tiny, serializable parameter object for loader/state tests, not a Sapling
// proving fixture. Actual Sapling compatibility is covered by the ignored test.
fn parameter_bytes() -> Vec<u8> {
    let g1 = G1Affine::one();
    let g2 = G2Affine::one();
    let parameters = Parameters::<Bls12> {
        vk: VerifyingKey {
            alpha_g1: g1,
            beta_g1: g1,
            beta_g2: g2,
            gamma_g2: g2,
            delta_g1: g1,
            delta_g2: g2,
            ic: vec![g1],
        },
        h: Arc::new(vec![]),
        l: Arc::new(vec![]),
        a: Arc::new(vec![]),
        b_g1: Arc::new(vec![]),
        b_g2: Arc::new(vec![]),
    };
    let mut bytes = Vec::new();
    parameters.write(&mut bytes).unwrap();
    bytes.extend_from_slice(b"transcript included in the hash");
    bytes
}

#[test]
fn malformed_hashes_are_rejected() {
    assert_eq!(decode_hash(&[b'0'; 128]), Ok([0; 64]));
    for bad in &[
        vec![],
        vec![b'0'; 127],
        vec![b'0'; 129],
        vec![b'g'; 128],
        vec![255; 128],
    ] {
        assert_eq!(decode_hash(bad), Err(InitError::InvalidArgument));
    }
}

#[test]
fn snapshot_hash_precedes_parsing_and_covers_transcript() {
    let bytes = parameter_bytes();
    assert!(parse_snapshot(&bytes, &hash(&bytes)).is_ok());
    // This is not parseable, but a wrong digest must be reported first.
    assert!(matches!(
        parse_snapshot(&[], &[0; 64]),
        Err(InitError::HashMismatch)
    ));
    assert!(matches!(
        parse_snapshot(&[], &hash(&[])),
        Err(InitError::InvalidParameters)
    ));
    for end in &[1, 100, bytes.len() / 2] {
        let truncated = &bytes[..*end];
        assert!(matches!(
            parse_snapshot(truncated, &hash(truncated)),
            Err(InitError::InvalidParameters)
        ));
    }
    let mut altered = bytes.clone();
    *altered.last_mut().unwrap() ^= 1;
    assert!(matches!(
        parse_snapshot(&altered, &hash(&bytes)),
        Err(InitError::HashMismatch)
    ));
}

#[test]
fn failed_second_file_publishes_nothing_and_retry_succeeds() {
    let bytes = parameter_bytes();
    let good = Fixture::new(&bytes);
    let bad = Fixture::new(&[]);
    let store = ParameterStore::new();
    assert_eq!(
        store.initialize(&good.0, hash(&bytes), &bad.0, hash(&[])),
        Err(InitError::InvalidParameters)
    );
    assert!(store.get().is_none());
    fs::remove_file(&bad.0).unwrap();
    assert_eq!(
        store.initialize(&good.0, hash(&bytes), &bad.0, hash(&[])),
        Err(InitError::Io)
    );
    assert!(store.get().is_none());
    assert_eq!(
        store.initialize(&good.0, hash(&bytes), &good.0, hash(&bytes)),
        Ok(())
    );
    let original = store.get().unwrap();
    // Same hashes succeed even after temporary files have been removed.
    fs::remove_file(&good.0).unwrap();
    assert_eq!(
        store.initialize(&good.0, hash(&bytes), &good.0, hash(&bytes)),
        Ok(())
    );
    assert_eq!(
        store.initialize(&good.0, [0; 64], &good.0, hash(&bytes)),
        Err(InitError::AlreadyInitialized)
    );
    assert!(Arc::ptr_eq(&original, &store.get().unwrap()));
}

#[test]
fn oversized_file_is_rejected_without_publication() {
    let file = Fixture::new(&[]);
    OpenOptions::new()
        .write(true)
        .open(&file.0)
        .unwrap()
        .set_len(MAX_PARAMETER_BYTES + 1)
        .unwrap();
    let store = ParameterStore::new();
    assert_eq!(
        store.initialize(&file.0, [0; 64], &file.0, [0; 64]),
        Err(InitError::TooLarge)
    );
    assert!(store.get().is_none());
}

#[test]
fn concurrent_initializers_share_one_complete_object() {
    let bytes = parameter_bytes();
    let file = Fixture::new(&bytes);
    let store = Arc::new(ParameterStore::new());
    let barrier = Arc::new(Barrier::new(8));
    let workers: Vec<_> = (0..8)
        .map(|_| {
            let store = store.clone();
            let barrier = barrier.clone();
            let path = file.0.clone();
            let hash = hash(&bytes);
            thread::spawn(move || {
                barrier.wait();
                assert_eq!(store.initialize(&path, hash, &path, hash), Ok(()));
                let loaded = store.get().unwrap();
                assert!(loaded.spend.vk == loaded.output.vk);
                loaded
            })
        })
        .collect();
    for worker in workers {
        assert!(Arc::ptr_eq(&worker.join().unwrap(), &store.get().unwrap()));
    }
}

#[test]
fn competing_parameter_sets_cannot_replace_the_winner() {
    let bytes = parameter_bytes();
    let mut different_bytes = bytes.clone();
    different_bytes.push(1);
    let first = Fixture::new(&bytes);
    let second = Fixture::new(&different_bytes);
    let store = Arc::new(ParameterStore::new());
    let barrier = Arc::new(Barrier::new(2));
    let workers: Vec<_> = vec![
        (first.0.clone(), hash(&bytes)),
        (second.0.clone(), hash(&different_bytes)),
    ]
    .into_iter()
    .map(|(path, hash)| {
        let store = store.clone();
        let barrier = barrier.clone();
        thread::spawn(move || {
            barrier.wait();
            (store.initialize(&path, hash, &path, hash), hash)
        })
    })
    .collect();
    let results: Vec<_> = workers.into_iter().map(|w| w.join().unwrap()).collect();
    assert_eq!(results.iter().filter(|r| r.0 == Ok(())).count(), 1);
    assert_eq!(
        results
            .iter()
            .filter(|r| r.0 == Err(InitError::AlreadyInitialized))
            .count(),
        1
    );
    let winner = results.iter().find(|r| r.0 == Ok(())).unwrap().1;
    assert_eq!(store.get().unwrap().hashes, [winner, winner]);
}

#[cfg(not(target_os = "windows"))]
#[test]
fn checked_ffi_rejects_bad_arguments_and_files() {
    use std::os::unix::ffi::OsStrExt;
    use std::ptr;
    let hash = CString::new("0".repeat(128)).unwrap();
    let path = b"absent.params";
    let call = ::librustzcash_init_zksnark_params_checked;
    assert_eq!(
        call(ptr::null(), 0, ptr::null(), ptr::null(), 0, ptr::null()),
        1
    );
    assert_eq!(
        call(
            path.as_ptr(),
            usize::MAX,
            hash.as_ptr(),
            path.as_ptr(),
            path.len(),
            hash.as_ptr()
        ),
        1
    );
    assert_eq!(
        call(
            b"x\0y".as_ptr(),
            3,
            hash.as_ptr(),
            path.as_ptr(),
            path.len(),
            hash.as_ptr()
        ),
        1
    );
    let bad_hash = CString::new("invalid").unwrap();
    assert_eq!(
        call(
            path.as_ptr(),
            path.len(),
            bad_hash.as_ptr(),
            path.as_ptr(),
            path.len(),
            hash.as_ptr()
        ),
        1
    );
    let missing = Fixture::new(&[]);
    fs::remove_file(&missing.0).unwrap();
    let missing_path = missing.0.as_os_str().as_bytes();
    assert_eq!(
        call(
            missing_path.as_ptr(),
            missing_path.len(),
            hash.as_ptr(),
            path.as_ptr(),
            path.len(),
            hash.as_ptr()
        ),
        2
    );
    let empty = Fixture::new(&[]);
    let empty_path = empty.0.as_os_str().as_bytes();
    assert_eq!(
        call(
            empty_path.as_ptr(),
            empty_path.len(),
            hash.as_ptr(),
            path.as_ptr(),
            path.len(),
            hash.as_ptr()
        ),
        4
    );
    assert!(::SAPLING_PARAMETERS.get().is_none());
}

#[test]
fn parameter_consumers_fail_before_mutating_context_or_outputs() {
    use pairing::Field;
    use sapling_crypto::jubjub::{edwards, FixedGenerators, JubjubParams};
    assert!(::SAPLING_PARAMETERS.get().is_none());
    let mut verification = ::SaplingVerificationContext {
        bvk: edwards::Point::zero(),
    };
    let mut cv = [0u8; 32];
    ::JUBJUB
        .generator(FixedGenerators::ValueCommitmentRandomness)
        .write(&mut cv[..])
        .unwrap();
    let zero = [0; 32];
    let proof = [0; ::GROTH_PROOF_SIZE];
    assert!(!::librustzcash_sapling_check_spend(
        &mut verification,
        &cv,
        &zero,
        &zero,
        &zero,
        &proof,
        &[0; 64],
        &zero
    ));
    assert!(verification.bvk == edwards::Point::zero());
    assert!(!::librustzcash_sapling_check_output(
        &mut verification,
        &cv,
        &zero,
        &zero,
        &proof
    ));
    assert!(verification.bvk == edwards::Point::zero());
    assert!(!::librustzcash_sapling_check_spend_new(
        &cv, &zero, &zero, &zero, &proof, &[0; 64], &zero
    ));
    assert!(!::librustzcash_sapling_check_output_new(
        &cv, &zero, &zero, &proof
    ));
    let mut proving = ::SaplingProvingContext {
        bsk: ::Fs::one(),
        bvk: edwards::Point::zero(),
    };
    let mut output_cv = [9; 32];
    let mut rk = [9; 32];
    let mut output_proof = [9; ::GROTH_PROOF_SIZE];
    assert!(!::librustzcash_sapling_output_proof(
        &mut proving,
        &zero,
        &[0; 11],
        &zero,
        &zero,
        0,
        &mut output_cv,
        &mut output_proof
    ));
    assert!(!::librustzcash_sapling_spend_proof(
        &mut proving,
        &cv,
        &zero,
        &[0; 11],
        &zero,
        &zero,
        0,
        &zero,
        &[0; 1065],
        &mut output_cv,
        &mut rk,
        &mut output_proof
    ));
    assert!(proving.bsk == ::Fs::one());
    assert!(proving.bvk == edwards::Point::zero());
    assert_eq!(output_cv, [9; 32]);
    assert_eq!(rk, [9; 32]);
    assert!(output_proof.iter().all(|b| *b == 9));
}

// Run alone: publishes the global set. Defaults to the SDK's parameter hashes;
// production fixtures can override both hashes via the environment.
#[cfg(not(target_os = "windows"))]
#[test]
#[ignore]
fn real_parameters_initialize_via_checked_ffi() {
    use std::os::unix::ffi::OsStrExt;
    let directory = PathBuf::from(
        std::env::var_os("SAPLING_TEST_PARAMS_DIR").expect("SAPLING_TEST_PARAMS_DIR"),
    );
    let spend = directory.join("sapling-spend.params");
    let output = directory.join("sapling-output.params");
    let spend = spend.as_os_str().as_bytes();
    let output = output.as_os_str().as_bytes();
    let sh = CString::new(std::env::var("SAPLING_TEST_SPEND_HASH").unwrap_or_else(|_| "8270785a1a0d0bc77196f000ee6d221c9c9894f55307bd9357c3f0105d31ca63991ab91324160d8f53e2bbd3c2633a6eb8bdf5205d822e7f3f73edac51b2b70c".into())).unwrap();
    let oh = CString::new(std::env::var("SAPLING_TEST_OUTPUT_HASH").unwrap_or_else(|_| "657e3d38dbb5cb5e7dd2970e8b03d69b4787dd907285b5a7f0790dcc8072f60bf593b32cc2d1c030e00ff5ae64bf84c5c3beb84ddc841d48264b4a171744d028".into())).unwrap();
    for _ in 0..2 {
        assert_eq!(
            ::librustzcash_init_zksnark_params_checked(
                spend.as_ptr(),
                spend.len(),
                sh.as_ptr(),
                output.as_ptr(),
                output.len(),
                oh.as_ptr()
            ),
            0
        );
    }
    assert!(::SAPLING_PARAMETERS.get().is_some());
}
