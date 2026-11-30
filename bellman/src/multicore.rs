//! This is an interface for dealing with the kinds of
//! parallel computations involved in bellman. It's
//! currently just a thin wrapper around CpuPool and
//! crossbeam but may be extended in the future to
//! allow for various parallelism strategies.

use num_cpus;
use futures::{Future, IntoFuture, Poll};
use futures_cpupool::{CpuPool, CpuFuture};
use crossbeam::{self, Scope};
use std::sync::Arc;

#[derive(Clone)]
pub struct Worker {
    cpus: usize,
    pool: CpuPool,
    bounded_chunks: bool,
    resource_guard: Option<Arc<dyn Send + Sync>>,
}

impl Worker {
    // We don't expose this outside the library so that
    // all `Worker` instances have the same number of
    // CPUs configured.
    pub(crate) fn new_with_cpus(cpus: usize) -> Worker {
        Worker {
            cpus: cpus,
            pool: CpuPool::new(cpus),
            bounded_chunks: false,
            resource_guard: None,
        }
    }

    pub fn new() -> Worker {
        Self::new_with_cpus(num_cpus::get())
    }

    /// A shared bounded pool. Unlike the legacy policy, scope chunks round up,
    /// so processing N elements never creates more than `cpus` chunk threads.
    pub fn new_limited(cpus: usize) -> Worker {
        assert!(cpus > 0);
        let mut worker = Self::new_with_cpus(cpus);
        worker.bounded_chunks = true;
        worker
    }

    /// Keep an operation's resource reservation alive in every background task,
    /// even when the caller drops a future or unwinds before that task finishes.
    pub fn with_resource_guard(&self, guard: Arc<dyn Send + Sync>) -> Worker {
        let mut worker = self.clone();
        worker.resource_guard = Some(guard);
        worker
    }

    pub fn log_num_cpus(&self) -> u32 {
        log2_floor(self.cpus)
    }

    pub fn compute<F, R>(
        &self, f: F
    ) -> WorkerFuture<R::Item, R::Error>
        where F: FnOnce() -> R + Send + 'static,
              R: IntoFuture + 'static,
              R::Future: Send + 'static,
              R::Item: Send + 'static,
              R::Error: Send + 'static
    {
        let future = match self.resource_guard {
            Some(ref guard) => self.pool.spawn(GuardedFuture {
                inner: Some(::futures::future::lazy(f)),
                _guard: Some(guard.clone()),
            }),
            None => self.pool.spawn_fn(f),
        };
        WorkerFuture { future }
    }

    pub fn scope<'a, F, R>(
        &self,
        elements: usize,
        f: F
    ) -> R
        where F: FnOnce(&Scope<'a>, usize) -> R
    {
        let chunk_size = if elements < self.cpus {
            1
        } else if self.bounded_chunks {
            elements / self.cpus + if elements % self.cpus == 0 { 0 } else { 1 }
        } else {
            elements / self.cpus
        };

        crossbeam::scope(|scope| {
            f(scope, chunk_size)
        })
    }
}

// Field order matters: drop the work and its captured buffers before the lease.
struct GuardedFuture<F> {
    inner: Option<F>,
    _guard: Option<Arc<dyn Send + Sync>>,
}

impl<F: Future> Future for GuardedFuture<F> {
    type Item = F::Item;
    type Error = F::Error;

    fn poll(&mut self) -> Poll<Self::Item, Self::Error> {
        let result = self.inner.as_mut().expect("future polled after completion").poll();
        if let Ok(::futures::Async::NotReady) = result {
            return result;
        }
        // Dispose captured work before releasing its reservation, and do both
        // before the pool notifies the waiting caller that the task completed.
        self.inner.take();
        self._guard.take();
        result
    }
}

pub struct WorkerFuture<T, E> {
    future: CpuFuture<T, E>
}

// Exercised by a separate release test artifact, never by production builds.
#[cfg(feature = "ffi-panic-test")]
pub fn test_worker_panic(scoped: bool) {
    let worker = Worker::new_with_cpus(2);
    if scoped {
        worker.scope(2, |scope, _| {
            scope.spawn(|| panic!("injected scoped worker panic"));
        });
    } else {
        let _ = worker.compute(|| -> Result<(), ()> {
            panic!("injected CPU pool panic")
        }).wait();
    }
}

impl<T: Send + 'static, E: Send + 'static> Future for WorkerFuture<T, E> {
    type Item = T;
    type Error = E;

    fn poll(&mut self) -> Poll<Self::Item, Self::Error>
    {
        self.future.poll()
    }
}

fn log2_floor(num: usize) -> u32 {
    assert!(num > 0);

    let mut pow = 0;

    while (1 << (pow+1)) <= num {
        pow += 1;
    }

    pow
}

#[test]
fn test_log2_floor() {
    assert_eq!(log2_floor(1), 0);
    assert_eq!(log2_floor(2), 1);
    assert_eq!(log2_floor(3), 1);
    assert_eq!(log2_floor(4), 2);
    assert_eq!(log2_floor(5), 2);
    assert_eq!(log2_floor(6), 2);
    assert_eq!(log2_floor(7), 2);
    assert_eq!(log2_floor(8), 3);
}

#[test]
fn limited_scope_never_exceeds_thread_budget_for_uneven_chunks() {
    for cpus in 1..5 {
        let worker = Worker::new_limited(cpus);
        for elements in 0..33 {
            worker.scope(elements, |_, chunk| {
                assert!(chunk > 0);
                let chunks = elements / chunk + if elements % chunk == 0 { 0 } else { 1 };
                assert!(chunks <= cpus);
            });
        }
    }
    // The existing/Sprout worker policy is intentionally unchanged.
    let original = Worker::new_with_cpus(4);
    original.scope(7, |_, chunk| assert_eq!(chunk, 1));
}

#[test]
fn completed_task_releases_its_guard_before_notifying_caller() {
    use std::sync::atomic::{AtomicBool, Ordering};
    struct Signal(Arc<AtomicBool>);
    impl Drop for Signal { fn drop(&mut self) { self.0.store(true, Ordering::SeqCst); } }
    let released = Arc::new(AtomicBool::new(false));
    let worker = Worker::new_limited(1).with_resource_guard(Arc::new(Signal(released.clone())));
    let future = worker.compute(|| Ok::<(), ()>(()));
    drop(worker);
    future.wait().unwrap();
    assert!(released.load(Ordering::SeqCst));
}
