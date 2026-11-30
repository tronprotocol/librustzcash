use super::*;
use std::sync::{mpsc, Barrier};
use std::time::Duration;

fn limits(active: usize, mib: u64) -> Limits {
    Limits {
        max_proofs: active,
        memory: mib * MIB,
        threads: 2,
    }
}

#[test]
fn count_and_weight_limits_are_independent() {
    let gate = Gate::new(limits(2, 256));
    let first = gate.acquire(Kind::Output).unwrap();
    assert!(gate.acquire(Kind::Spend).is_none());
    let second = gate.acquire(Kind::Output).unwrap();
    assert!(gate.acquire(Kind::Output).is_none());
    drop((first, second));
    let spend = gate.acquire(Kind::Spend).unwrap();
    assert!(gate.acquire(Kind::Output).is_none());
    drop(spend);
    assert_eq!(gate.usage.lock().unwrap().reserved, 0);

    let gate = Gate::new(limits(1, 4096));
    let first = gate.acquire(Kind::Output).unwrap();
    assert!(gate.acquire(Kind::Output).is_none());
    drop(first);
    assert!(gate.acquire(Kind::Spend).is_some());
}

#[test]
fn concurrent_admission_never_exceeds_either_budget() {
    let gate = Gate::new(limits(2, 256));
    let start = Arc::new(Barrier::new(9));
    let admitted = Arc::new(Barrier::new(9));
    let release = Arc::new(Barrier::new(9));
    let mut threads = Vec::new();
    for i in 0..8 {
        let (gate, start, admitted, release) = (
            gate.clone(),
            start.clone(),
            admitted.clone(),
            release.clone(),
        );
        threads.push(std::thread::spawn(move || {
            start.wait();
            let lease = gate.acquire(if i % 2 == 0 {
                Kind::Spend
            } else {
                Kind::Output
            });
            admitted.wait();
            release.wait();
            drop(lease);
        }));
    }
    start.wait();
    admitted.wait();
    {
        let usage = gate.usage.lock().unwrap();
        assert!(usage.active > 0 && usage.active <= 2);
        assert!(usage.reserved <= 256 * MIB);
    }
    release.wait();
    for thread in threads {
        thread.join().unwrap();
    }
    assert_eq!(gate.usage.lock().unwrap().active, 0);
    assert!(gate.acquire(Kind::Spend).is_some());
}

#[test]
fn unwind_releases_admission_without_poisoning_gate() {
    let gate = Gate::new(limits(1, 256));
    let result = std::panic::catch_unwind(|| {
        let _lease = gate.acquire(Kind::Spend).unwrap();
        panic!("proof failed");
    });
    assert!(result.is_err());
    assert!(gate.acquire(Kind::Spend).is_some());
}

#[test]
fn scoped_worker_panic_releases_its_operation_reservation() {
    let gate = Gate::new(limits(1, 256));
    let worker = Worker::new_limited(2).with_resource_guard(gate.acquire(Kind::Spend).unwrap());
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        worker.scope(2, |scope, _| {
            scope.spawn(|| panic!("scoped proof worker failed"));
        });
    }));
    assert!(result.is_err());
    assert!(gate.acquire(Kind::Spend).is_some());
}

#[test]
fn running_task_keeps_budget_after_caller_unwinds() {
    let gate = Gate::new(limits(1, 256));
    let lease = gate.acquire(Kind::Spend).unwrap();
    let shared = Worker::new_limited(2);
    let worker = shared.with_resource_guard(lease);
    let (started_tx, started_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let (finished_tx, finished_rx) = mpsc::channel();
    // A signal sent by the task's destructor confirms cancellation cleanup.
    struct Signal(mpsc::Sender<()>);
    impl Drop for Signal {
        fn drop(&mut self) {
            let _ = self.0.send(());
        }
    }
    let future = worker.compute(move || -> Result<(), ()> {
        let _signal = Signal(finished_tx);
        started_tx.send(()).unwrap();
        release_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        Ok(())
    });
    started_rx.recv_timeout(Duration::from_secs(5)).unwrap();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let (_worker, _future) = (worker, future);
        panic!("caller failed while worker still runs");
    }));
    assert!(result.is_err());
    assert!(gate.acquire(Kind::Output).is_none());
    release_tx.send(()).unwrap();
    finished_rx.recv_timeout(Duration::from_secs(5)).unwrap();
    // Task-local cleanup precedes the reservation's destructor by a few steps.
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(_lease) = gate.acquire(Kind::Spend) {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "worker leaked reservation"
        );
        std::thread::yield_now();
    }
}

#[test]
fn configuration_is_bounded_and_malformed_values_fail_closed() {
    let defaults = Limits::parse(|_| Ok(None)).unwrap();
    assert_eq!(defaults.max_proofs, 2);
    assert_eq!(defaults.memory, 256 * MIB);
    assert_eq!(defaults.threads, 2);
    for name in &[
        "TRON_SAPLING_MAX_PROOFS",
        "TRON_SAPLING_MEMORY_BUDGET_MIB",
        "TRON_SAPLING_WORKER_THREADS",
    ] {
        for value in &["", "-1", "0", "garbage", "18446744073709551616"] {
            assert!(Limits::parse(|key| Ok(if key == *name {
                Some(value.to_string())
            } else {
                None
            }))
            .is_err());
        }
    }
    assert!(Limits::parse(|_| Err(())).is_err());
    assert!(
        Limits::parse(|key| Ok(if key == "TRON_SAPLING_WORKER_THREADS" {
            Some("9".into())
        } else {
            None
        }))
        .is_err()
    );
}
