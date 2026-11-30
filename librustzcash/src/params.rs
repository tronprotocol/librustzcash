//! Fallible Sapling parameter loading and atomic, immutable publication.

use bellman::groth16::{prepare_verifying_key, Parameters, PreparedVerifyingKey};
use blake2_rfc::blake2b::Blake2b;
use pairing::bls12_381::Bls12;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::sync::{Arc, Mutex};

// Both the production and SDK Sapling files fit within this per-file limit.
// Includes the transcript after the serialized parameters.
pub(crate) const MAX_PARAMETER_BYTES: u64 = 64 * 1024 * 1024;

// Stable values exposed by librustzcash_init_zksnark_params_checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub(crate) enum InitError {
    InvalidArgument = 1,
    Io = 2,
    TooLarge = 3,
    HashMismatch = 4,
    InvalidParameters = 5,
    AlreadyInitialized = 6,
    Unavailable = 7,
}

pub(crate) struct SaplingParameters {
    pub spend: Parameters<Bls12>,
    pub output: Parameters<Bls12>,
    pub spend_vk: PreparedVerifyingKey<Bls12>,
    pub output_vk: PreparedVerifyingKey<Bls12>,
    hashes: [[u8; 64]; 2],
}

pub(crate) struct ParameterStore {
    // Serialize loaders as well as publication, bounding concurrent memory use.
    // Consumers clone the Arc and release the lock before proving/verifying.
    inner: Mutex<Option<Arc<SaplingParameters>>>,
}

impl ParameterStore {
    pub(crate) fn new() -> Self {
        ParameterStore {
            inner: Mutex::new(None),
        }
    }

    pub(crate) fn get(&self) -> Option<Arc<SaplingParameters>> {
        self.inner.lock().ok().and_then(|state| state.clone())
    }

    pub(crate) fn initialize(
        &self,
        spend_path: &Path,
        spend_hash: [u8; 64],
        output_path: &Path,
        output_hash: [u8; 64],
    ) -> Result<(), InitError> {
        let hashes = [spend_hash, output_hash];
        let mut state = self.inner.lock().map_err(|_| InitError::Unavailable)?;
        if let Some(ref existing) = *state {
            // Hashes identify the loaded data, not the (possibly temporary) paths.
            return if existing.hashes == hashes {
                Ok(())
            } else {
                Err(InitError::AlreadyInitialized)
            };
        }

        // Hash each bounded snapshot before parsing those exact bytes. Never
        // reopen a pathname between hashing and deserializing the parameters.
        let spend = load_parameters(spend_path, &spend_hash)?;
        let output = load_parameters(output_path, &output_hash)?;
        let spend_vk = prepare_verifying_key(&spend.vk);
        let output_vk = prepare_verifying_key(&output.vk);
        // A panic here must leave no published parameters. The poisoned store
        // deliberately rejects subsequent use until the process is restarted.
        super::boundary::checkpoint(6);
        *state = Some(Arc::new(SaplingParameters {
            spend,
            output,
            spend_vk,
            output_vk,
            hashes,
        }));
        Ok(())
    }
}

pub(crate) fn decode_hash(text: &[u8]) -> Result<[u8; 64], InitError> {
    if text.len() != 128 {
        return Err(InitError::InvalidArgument);
    }
    let mut hash = [0; 64];
    fn digit(b: u8) -> Result<u8, InitError> {
        match b {
            b'0'..=b'9' => Ok(b - b'0'),
            b'a'..=b'f' => Ok(b - b'a' + 10),
            _ => Err(InitError::InvalidArgument),
        }
    }
    for (i, pair) in text.chunks(2).enumerate() {
        hash[i] = (digit(pair[0])? << 4) | digit(pair[1])?;
    }
    Ok(hash)
}

fn load_parameters(path: &Path, hash: &[u8; 64]) -> Result<Parameters<Bls12>, InitError> {
    let file = File::open(path).map_err(|_| InitError::Io)?;
    let metadata = file.metadata().map_err(|_| InitError::Io)?;
    if !metadata.is_file() {
        return Err(InitError::Io);
    }
    if metadata.len() > MAX_PARAMETER_BYTES {
        return Err(InitError::TooLarge);
    }
    let mut bytes = Vec::new();
    // Metadata alone is insufficient: the file may grow while being read.
    file.take(MAX_PARAMETER_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| InitError::Io)?;
    if bytes.len() as u64 > MAX_PARAMETER_BYTES {
        return Err(InitError::TooLarge);
    }
    parse_snapshot(&bytes, hash)
}

fn parse_snapshot(bytes: &[u8], expected_hash: &[u8; 64]) -> Result<Parameters<Bls12>, InitError> {
    let mut hasher = Blake2b::new(64);
    hasher.update(bytes);
    if hasher.finalize().as_bytes() != expected_hash {
        return Err(InitError::HashMismatch);
    }
    // Retain the existing point-decoding policy. The complete transcript was
    // authenticated above, including bytes the parameter parser does not use.
    Parameters::<Bls12>::read(bytes, false).map_err(|_| InitError::InvalidParameters)
}

#[cfg(test)]
mod tests;
