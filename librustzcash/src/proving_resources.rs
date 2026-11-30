//! Process-wide admission and working-set reservations for Sapling proving only.
use bellman::multicore::Worker;
use std::sync::{Arc, Mutex};

const MIB: u64 = 1024 * 1024;

#[derive(Clone, Copy)]
pub(crate) enum Kind {
    Spend,
    Output,
}

impl Kind {
    fn reservation(self) -> u64 {
        // Conservative admission estimates for the fixed Sapling circuits.
        // They are not allocator/RSS limits and exclude shared parameter storage.
        match self {
            Kind::Spend => 256 * MIB,
            Kind::Output => 128 * MIB,
        }
    }
}

#[derive(Clone, Copy)]
struct Limits {
    max_proofs: usize,
    memory: u64,
    threads: usize,
}

impl Limits {
    fn parse(mut get: impl FnMut(&str) -> Result<Option<String>, ()>) -> Result<Self, ()> {
        fn number(text: Option<String>, default: u64, min: u64, max: u64) -> Result<u64, ()> {
            let value = match text {
                None => default,
                Some(s) => s.parse::<u64>().map_err(|_| ())?,
            };
            if value < min || value > max {
                Err(())
            } else {
                Ok(value)
            }
        }
        Ok(Limits {
            max_proofs: number(get("TRON_SAPLING_MAX_PROOFS")?, 2, 1, 8)? as usize,
            memory: number(get("TRON_SAPLING_MEMORY_BUDGET_MIB")?, 256, 128, 4096)? * MIB,
            threads: number(get("TRON_SAPLING_WORKER_THREADS")?, 2, 1, 8)? as usize,
        })
    }
}

#[derive(Default)]
struct Usage {
    active: usize,
    reserved: u64,
}

struct Gate {
    limits: Limits,
    usage: Mutex<Usage>,
}

impl Gate {
    fn new(limits: Limits) -> Arc<Self> {
        Arc::new(Gate {
            limits,
            usage: Mutex::new(Usage::default()),
        })
    }

    fn acquire(self: &Arc<Self>, kind: Kind) -> Option<Arc<Lease>> {
        let reservation = kind.reservation();
        // No native admission queue, including contention on this short lock.
        let mut usage = self.usage.try_lock().ok()?;
        if usage.active >= self.limits.max_proofs
            || reservation > self.limits.memory - usage.reserved
        {
            return None;
        }
        usage.active += 1;
        usage.reserved += reservation;
        Some(Arc::new(Lease {
            gate: self.clone(),
            reservation,
        }))
    }
}

struct Lease {
    gate: Arc<Gate>,
    reservation: u64,
}

impl Drop for Lease {
    fn drop(&mut self) {
        let mut usage = self.gate.usage.lock().unwrap_or_else(|e| e.into_inner());
        usage.active -= 1;
        usage.reserved -= self.reservation;
    }
}

struct Resources {
    gate: Arc<Gate>,
    worker: Worker,
}

impl Resources {
    fn from_env() -> Result<Self, ()> {
        let limits = Limits::parse(|name| match std::env::var(name) {
            Ok(value) => Ok(Some(value)),
            Err(std::env::VarError::NotPresent) => Ok(None),
            Err(_) => Err(()),
        })?;
        Ok(Resources {
            gate: Gate::new(limits),
            worker: Worker::new_limited(limits.threads),
        })
    }
}

lazy_static! {
    static ref RESOURCES: Result<Resources, ()> = Resources::from_env();
}

pub(crate) fn acquire(kind: Kind) -> Option<Worker> {
    let resources = match *RESOURCES {
        Ok(ref resources) => resources,
        Err(_) => {
            super::boundary::resource_config_error();
            return None;
        }
    };
    resources
        .gate
        .acquire(kind)
        .map(|lease| resources.worker.with_resource_guard(lease))
}

// Test-artifact-only admission handles; no live configuration or production hook.
#[cfg(feature = "ffi-panic-test")]
#[no_mangle]
pub extern "system" fn librustzcash_test_reserve_proof(output: bool) -> *mut Worker {
    match acquire(if output { Kind::Output } else { Kind::Spend }) {
        Some(worker) => Box::into_raw(Box::new(worker)),
        None => std::ptr::null_mut(),
    }
}

#[cfg(feature = "ffi-panic-test")]
#[no_mangle]
pub extern "system" fn librustzcash_test_release_proof(worker: *mut Worker) {
    if !worker.is_null() {
        drop(unsafe { Box::from_raw(worker) });
    }
}

#[cfg(test)]
mod tests;
