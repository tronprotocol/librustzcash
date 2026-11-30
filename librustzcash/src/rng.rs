//! Fallible OS seeding followed by operation-local ChaCha20 output.
//!
//! The legacy rand 0.4 `Rng` interface cannot report read errors. Never pass an
//! OS RNG to it: acquire a complete seed first, then use a generator that does
//! not read or automatically reseed from the OS during proving or signing.

use rand::Rng;
use rand_chacha::rand_core::{RngCore, SeedableRng};
use rand_chacha::ChaCha20Rng;

pub(crate) struct OperationRng(ChaCha20Rng);

impl OperationRng {
    pub(crate) fn new() -> Result<Self, getrandom::Error> {
        Self::from_entropy(fill_entropy)
    }

    fn from_entropy<F>(fill: F) -> Result<Self, getrandom::Error>
    where
        F: FnOnce(&mut [u8]) -> Result<(), getrandom::Error>,
    {
        let mut seed = [0u8; 32];
        // Discard even partially filled seeds on error. There is no fallback.
        fill(&mut seed)?;
        Ok(OperationRng(ChaCha20Rng::from_seed(seed)))
    }
}

// Adapt the seeded generator to the rand version used by bellman and Sapling.
impl Rng for OperationRng {
    fn next_u32(&mut self) -> u32 {
        self.0.next_u32()
    }

    fn next_u64(&mut self) -> u64 {
        self.0.next_u64()
    }

    fn fill_bytes(&mut self, dest: &mut [u8]) {
        self.0.fill_bytes(dest)
    }
}

fn fill_entropy(seed: &mut [u8]) -> Result<(), getrandom::Error> {
    #[cfg(test)]
    if let Some(written) = test_support::failure_after() {
        seed[..written].iter_mut().for_each(|b| *b = 0xa5);
        return Err(getrandom::Error::UNSUPPORTED);
    }
    getrandom::getrandom(seed)
}

#[cfg(test)]
pub(crate) mod test_support {
    use std::cell::Cell;

    thread_local! {
        static FAILURE_AFTER: Cell<Option<usize>> = Cell::new(None);
        static FAILURE_CALLS: Cell<usize> = Cell::new(0);
    }

    pub(super) fn failure_after() -> Option<usize> {
        let failure = FAILURE_AFTER.with(|v| v.get());
        if failure.is_some() {
            FAILURE_CALLS.with(|v| v.set(v.get() + 1));
        }
        failure
    }

    pub(crate) fn with_failure<F: FnOnce()>(written: usize, action: F) {
        assert!(written <= 32);
        FAILURE_AFTER.with(|v| assert_eq!(v.replace(Some(written)), None));
        FAILURE_CALLS.with(|v| v.set(0));
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                FAILURE_AFTER.with(|v| v.set(None));
            }
        }
        let _reset = Reset;
        action();
        // Prevent unrelated earlier failures from making boundary tests pass.
        FAILURE_CALLS
            .with(|v| assert_eq!(v.get(), 1, "entropy failure was not exercised exactly once"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_failed_and_partial_seed_reads() {
        for written in &[0, 16, 32] {
            let result = OperationRng::from_entropy(|seed| {
                seed[..*written].iter_mut().for_each(|b| *b = 0xa5);
                Err(getrandom::Error::UNSUPPORTED)
            });
            assert!(result.is_err());
        }
    }

    #[test]
    fn seeded_output_matches_chacha20_without_more_entropy_reads() {
        let mut calls = 0;
        let mut rng = OperationRng::from_entropy(|seed| {
            calls += 1;
            seed.copy_from_slice(&[0x42; 32]);
            Ok(())
        })
        .unwrap();
        let mut expected = ChaCha20Rng::from_seed([0x42; 32]);
        // Cross many ChaCha block boundaries using each legacy Rng operation.
        for _ in 0..100 {
            assert_eq!(rng.next_u32(), expected.next_u32());
            assert_eq!(rng.next_u64(), expected.next_u64());
            let mut actual_bytes = [0; 97];
            let mut expected_bytes = [0; 97];
            rng.fill_bytes(&mut actual_bytes);
            expected.fill_bytes(&mut expected_bytes);
            assert_eq!(actual_bytes[..], expected_bytes[..]);
        }
        assert_eq!(calls, 1);
    }
}
