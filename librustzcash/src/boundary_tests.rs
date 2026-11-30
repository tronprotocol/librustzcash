use super::boundary::{
    librustzcash_take_last_error as error, librustzcash_test_inject_panic as inject,
};
use super::*;

#[test]
fn panic_preserves_output_and_next_call_clears_status() {
    for point in &[1, 2, 5] {
        let mut output = [9; 32];
        inject(*point);
        librustzcash_tree_uncommitted_checked(&mut output);
        assert_eq!(output, [9; 32]);
        assert_eq!(error(), 1);
        assert_eq!(error(), 0);
        librustzcash_tree_uncommitted_checked(&mut output);
        assert_eq!(error(), 0);
        assert_ne!(output, [9; 32]);
    }
    inject(1);
    librustzcash_tree_uncommitted_checked(&mut [0; 32]);
    librustzcash_tree_uncommitted_checked(&mut [0; 32]);
    assert_eq!(error(), 0);
}

#[test]
fn real_implementation_panics_do_not_cross_ffi() {
    let mut output = [9; 32];
    librustzcash_merkle_hash_checked(63, &[0; 32], &[0; 32], &mut output);
    assert_eq!(error(), 1);
    assert_eq!(output, [9; 32]);
    librustzcash_merkle_hash_checked(62, &[0; 32], &[0; 32], &mut output);
    assert_eq!(error(), 0);
    let mut child = [9; 169];
    librustzcash_zip32_xsk_derive_checked(&[255; 169], 0, &mut child);
    assert_eq!(error(), 1);
    assert_eq!(child, [9; 169]);
}

#[test]
fn constructor_panic_returns_null_and_can_retry() {
    inject(1);
    assert!(librustzcash_sapling_proving_ctx_init().is_null());
    assert_eq!(error(), 1);
    let ctx = librustzcash_sapling_proving_ctx_init();
    assert!(!ctx.is_null());
    assert_eq!(error(), 0);
    librustzcash_sapling_proving_ctx_free_checked(ctx);
    assert_eq!(error(), 0);
}

#[test]
fn status_is_thread_local() {
    inject(1);
    librustzcash_tree_uncommitted_checked(&mut [0; 32]);
    std::thread::spawn(|| {
        assert_eq!(error(), 0);
        librustzcash_tree_uncommitted_checked(&mut [0; 32]);
        assert_eq!(error(), 0);
    })
    .join()
    .unwrap();
    assert_eq!(error(), 1);
}

#[test]
fn null_pointer_is_rejected_without_dereferencing() {
    librustzcash_tree_uncommitted_checked(std::ptr::null_mut());
    assert_eq!(error(), 2);
}
