use super::{librustzcash_merkle_hash, librustzcash_merkle_hash_checked};
use std::ptr;

fn decode(text: &str) -> [u8; 32] {
    assert_eq!(text.len(), 64);
    let mut bytes = [0; 32];
    for i in 0..32 {
        bytes[i] = u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap();
    }
    bytes
}

#[test]
fn all_valid_depths_match_pre_fix_vectors() {
    let mut counts = [0; 63];
    for line in include_str!("tests/merkle_hash_vectors.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let fields: Vec<_> = line.split_whitespace().collect();
        let depth = fields[0].parse::<usize>().unwrap();
        let a = decode(fields[1]);
        let b = decode(fields[2]);
        let expected = decode(fields[3]);
        let mut actual = [9; 32];
        assert!(librustzcash_merkle_hash_checked(depth, &a, &b, &mut actual));
        assert_eq!(actual, expected, "checked depth {}", depth);
        librustzcash_merkle_hash(depth, &a, &b, &mut actual);
        assert_eq!(actual, expected, "legacy depth {}", depth);
        counts[depth] += 1;
    }
    assert!(counts.iter().all(|n| *n == 3));
}

#[test]
fn invalid_depth_preserves_output_and_allows_retry() {
    let a = [0; 32];
    let b = [0; 32];
    let mut expected = [0; 32];
    assert!(librustzcash_merkle_hash_checked(62, &a, &b, &mut expected));
    for depth in &[63, 64, usize::MAX / 2, usize::MAX] {
        for sentinel in &[0, 9, 255] {
            let mut result = [*sentinel; 32];
            assert!(!librustzcash_merkle_hash_checked(
                *depth,
                &a,
                &b,
                &mut result
            ));
            assert_eq!(result, [*sentinel; 32]);
            assert!(librustzcash_merkle_hash_checked(62, &a, &b, &mut result));
            assert_eq!(result, expected);
        }
    }
}

#[test]
fn null_pointers_are_rejected_without_writing() {
    let input = [0; 32];
    let mut result = [9; 32];
    assert!(!librustzcash_merkle_hash_checked(
        0,
        ptr::null(),
        &input,
        &mut result
    ));
    assert_eq!(result, [9; 32]);
    assert!(!librustzcash_merkle_hash_checked(
        0,
        &input,
        ptr::null(),
        &mut result
    ));
    assert_eq!(result, [9; 32]);
    assert!(!librustzcash_merkle_hash_checked(
        0,
        &input,
        &input,
        ptr::null_mut()
    ));
    assert!(!librustzcash_merkle_hash_checked(
        63,
        ptr::null(),
        ptr::null(),
        &mut result
    ));
    assert_eq!(result, [9; 32]);
}

#[test]
fn output_can_alias_inputs() {
    let a = [17; 32];
    let b = [35; 32];
    let mut expected = [0; 32];
    assert!(librustzcash_merkle_hash_checked(32, &a, &b, &mut expected));
    let mut left = a;
    let p = &mut left as *mut [u8; 32];
    assert!(librustzcash_merkle_hash_checked(32, p, &b, p));
    assert_eq!(left, expected);
    let mut right = b;
    let p = &mut right as *mut [u8; 32];
    assert!(librustzcash_merkle_hash_checked(32, &a, p, p));
    assert_eq!(right, expected);
    assert!(librustzcash_merkle_hash_checked(32, &a, &a, &mut expected));
    let mut both = a;
    let p = &mut both as *mut [u8; 32];
    assert!(librustzcash_merkle_hash_checked(32, p, p, p));
    assert_eq!(both, expected);
}
