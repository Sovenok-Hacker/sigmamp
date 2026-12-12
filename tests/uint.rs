use sigmamp::{
    Limb, SigmaUInt, raw_uint::mul::multiply_karatsuba_into, raw_uint::mul::multiply_naive_into,
};

#[test]
fn add_test() {
    let mut num1 = SigmaUInt::from_usize(60);
    let num2 = SigmaUInt::from_usize(7);

    num1 += &num2;

    assert_eq!(num1, SigmaUInt::from_usize(67));
}

#[test]
fn add_with_carry_test() {
    let mut num1 = SigmaUInt::from_usize(Limb::MAX as usize);
    let num2 = SigmaUInt::from_usize(1);

    num1 += &num2;

    assert_eq!(num1, SigmaUInt::from_limbs(vec![0, 1]))
}

#[test]
fn add_deep_ripple_carry_test() {
    // Create a number: [MAX, MAX, MAX]
    // In hex (64-bit limbs): 0xFFFFFFFFFFFFFFFF_FFFFFFFFFFFFFFFF_FFFFFFFFFFFFFFFF
    let mut num1 = SigmaUInt::from_limbs(vec![Limb::MAX, Limb::MAX, Limb::MAX]);
    let num2 = SigmaUInt::from_usize(1);

    num1 += &num2;

    // The result should be [0, 0, 0, 1]
    // Because:
    // Limb 0: MAX + 1 = 0, carry 1
    // Limb 1: MAX + carry(1) = 0, carry 1
    // Limb 2: MAX + carry(1) = 0, carry 1
    // Final: push carry(1)
    let expected = SigmaUInt::from_limbs(vec![0, 0, 0, 1]);

    assert_eq!(num1, expected, "Carry failed to ripple through all limbs!");
}

#[test]
fn add_different_length_test() {
    // num1: [1]
    // num2: [0, 1] (which is 2^64)
    let mut num1 = SigmaUInt::from_usize(1);
    let num2 = SigmaUInt::from_limbs(vec![0, 1]);

    num1 += &num2;

    // Result: [1, 1]
    assert_eq!(num1, SigmaUInt::from_limbs(vec![1, 1]));
}

#[test]
fn trailing_zeros_invariant_test() {
    // These should be mathematically identical in your library
    let num_clean = SigmaUInt::from_limbs(vec![5]);
    let num_dirty = SigmaUInt::from_limbs(vec![5, 0, 0, 0]);

    // Test PartialEq
    assert_eq!(
        num_clean, num_dirty,
        "from_limbs must strip trailing zeros for equality to work"
    );

    // Test Length (Internal Integrity)
    assert_eq!(
        num_dirty.to_limbs().len(),
        1,
        "Internal vector should have been trimmed to length 1"
    );
}

#[test]
fn comparison_significance_test() {
    // 10 + 1*B^1  (Smaller total value)
    let small = SigmaUInt::from_limbs(vec![10, 1]);
    // 1 + 10*B^1  (Larger total value)
    let large = SigmaUInt::from_limbs(vec![1, 10]);

    assert!(
        large > small,
        "Comparison must check most-significant limbs first"
    );
}

#[test]
fn add_to_equality_test() {
    let mut num = SigmaUInt::from_limbs(vec![Limb::MAX]);
    num += &SigmaUInt::from_usize(1);

    // The result of MAX + 1 should be exactly [0, 1]
    let expected = SigmaUInt::from_limbs(vec![0, 1]);

    assert_eq!(num, expected);
    assert_eq!(num.to_limbs().len(), 2);
}

#[test]
fn zero_representation_test() {
    let zero1 = SigmaUInt::from_usize(0);
    let zero2 = SigmaUInt::from_limbs(vec![0, 0, 0]);
    let zero3 = SigmaUInt::from_limbs(vec![]);

    assert_eq!(zero1, zero2);
    assert_eq!(zero1, zero3);
    // Ensure that even 'zero' doesn't accidentally have trailing zeros like [0, 0]
    assert!(zero1.to_limbs().len() <= 1);
}

#[test]
fn sub_basic_test() {
    let mut a = SigmaUInt::from_usize(100);
    let b = SigmaUInt::from_usize(40);
    a -= &b;
    assert_eq!(a, SigmaUInt::from_usize(60));
}

#[test]
fn sub_deep_borrow_test() {
    // a = [0, 0, 1]  => 1 * B^2
    let mut a = SigmaUInt::from_limbs(vec![0, 0, 1]);
    let b = SigmaUInt::from_usize(1);

    a -= &b;

    // Expected: [MAX, MAX]
    // The high-order 1 becomes 0 and should be trimmed!
    let expected = SigmaUInt::from_limbs(vec![Limb::MAX, Limb::MAX]);

    assert_eq!(
        a, expected,
        "Borrow failed to ripple or high-order zero wasn't trimmed"
    );
    assert_eq!(
        a.to_limbs().len(),
        2,
        "The leading zero limb [0, MAX, MAX] was not popped"
    );
}

#[test]
fn sub_to_zero_test() {
    let mut a = SigmaUInt::from_limbs(vec![1, 2, 3]);
    let b = SigmaUInt::from_limbs(vec![1, 2, 3]);

    a -= &b;

    // Based on your 'zero' logic, this should result in an empty limbs vector
    assert_eq!(
        a.to_limbs().len(),
        0,
        "Subtracting a number from itself should leave no limbs"
    );
}

#[test]
#[should_panic(expected = "Overflow, subtraction resulted in negative number")]
fn sub_underflow_panic_test() {
    let mut a = SigmaUInt::from_usize(10);
    let b = SigmaUInt::from_usize(20);

    // This should trigger your panic
    a -= &b;
}

#[test]
fn sub_varying_length_borrow_test() {
    // a = [0, 1] (2^64)
    // b = [1] (1)
    let mut a = SigmaUInt::from_limbs(vec![0, 1]);
    let b = SigmaUInt::from_usize(1);

    a -= &b;

    // Result should be [MAX]
    assert_eq!(a, SigmaUInt::from_limbs(vec![Limb::MAX]));
}

fn run_mul_naive(a: &Vec<Limb>, b: &Vec<Limb>) -> Vec<Limb> {
    let mut out = vec![0; a.len() + b.len()];
    multiply_naive_into(a, b, &mut out);
    while out.last() == Some(&0) {
        out.pop();
    }
    out
}

#[test]
fn test_mul_naive_max_limbs() {
    let a = vec![Limb::MAX];
    let b = vec![Limb::MAX];

    let c = run_mul_naive(&a, &b);

    // Expected: [1, MAX - 1] -> representing 1 + (MAX - 1)*B
    let expected = vec![1, Limb::MAX - 1];
    assert_eq!(c, expected, "MAX * MAX split or carry calculation failed");
}

#[test]
fn test_mul_naive_zero_and_one() {
    let a = vec![1, 2, 3, 4];
    let zero: Vec<Limb> = vec![];
    let one = vec![1];

    // Any number * 0 = 0
    let mul_zero = run_mul_naive(&a, &zero);
    assert!(
        mul_zero.is_empty(),
        "Multiplying by zero must return an empty vector"
    );

    // Any number * 1 = self
    let mul_one = run_mul_naive(&a, &one);
    assert_eq!(
        mul_one,
        vec![1, 2, 3, 4],
        "Multiplying by one changed the value"
    );
}

#[test]
fn test_mul_naive_deep_carry() {
    // a = [0, 0, 1] -> B^2
    let a = vec![0, 0, 1];
    // b = [2] -> 2
    let b = vec![2];

    let c = run_mul_naive(&a, &b);

    // Expected: [0, 0, 2] -> 2 * B^2
    assert_eq!(
        c,
        vec![0, 0, 2],
        "Carry shifting failed to respect zero positions"
    );
}

#[test]
fn test_mul_naive_squaring() {
    // a = [1, 1] -> 1 + B
    let a = vec![1, 1];

    let c = run_mul_naive(&a, &a);

    // (1 + B)^2 = 1 + 2B + B^2
    // Expected layout: [1, 2, 1]
    assert_eq!(c, vec![1, 2, 1], "Polynomial expansion accumulation failed");
}

fn assert_karatsuba_matches_naive(a: Vec<Limb>, b: Vec<Limb>, msg: &str) {
    let mut expected = Vec::new();
    let mut actual = Vec::new();

    multiply_naive_into(&a, &b, &mut expected);
    multiply_karatsuba_into(&a, &b, &mut actual);

    assert_eq!(actual, expected, "{msg}");
}

#[test]
fn test_karatsuba_zero_and_one() {
    let a = Vec::from([1, 2, 3, 4, 5, 6]);
    let zero: Vec<Limb> = Vec::new();
    let one = Vec::from([1]);

    assert_karatsuba_matches_naive(a.clone(), zero.clone(), "a * 0 failed");
    assert_karatsuba_matches_naive(zero, a.clone(), "0 * a failed");
    assert_karatsuba_matches_naive(a.clone(), one.clone(), "a * 1 failed");
    assert_karatsuba_matches_naive(one, a, "1 * a failed");
}

#[test]
fn test_karatsuba_max_limbs_carry() {
    // Stresses carry-out in sa = a1 + a2, sb = b1 + b2, and final accumulation
    let a = vec![Limb::MAX; 8];
    let b = vec![Limb::MAX; 8];
    assert_karatsuba_matches_naive(a, b, "all-MAX limbs carry failed");
}

#[test]
fn test_karatsuba_zero_lower_half() {
    // Stresses z0 == 0 (shrinking z0 to empty) and m-offset alignment
    let mut a = vec![0; 6];
    a.push(1);
    let mut b = vec![0; 6];
    b.push(2);
    assert_karatsuba_matches_naive(a, b, "zero lower half alignment failed");
}

#[test]
fn test_karatsuba_odd_and_unbalanced_lengths() {
    // Odd lengths (3, 5, 7) and unbalanced sizes (2 vs 9, 9 vs 2)
    let a_odd = vec![0x1234_5678_9ABC_DEF0; 5];
    let b_odd = vec![0xFEDC_BA98_7654_3210; 7];
    assert_karatsuba_matches_naive(a_odd.clone(), b_odd.clone(), "5x7 odd limbs failed");
    assert_karatsuba_matches_naive(b_odd, a_odd, "7x5 odd limbs failed");

    let short = vec![Limb::MAX; 2];
    let long = vec![0xAAAA_BBBB_CCCC_DDDD; 11];
    assert_karatsuba_matches_naive(short.clone(), long.clone(), "2x11 unbalanced failed");
    assert_karatsuba_matches_naive(long, short, "11x2 unbalanced failed");
}

#[test]
fn test_karatsuba_random_sweep() {
    // Deterministic LCG sweep across sizes 1..=25 limbs (no external crate needed)
    let mut seed: u64 = 0x516A_4D50_DEAD_BEEF;
    let mut next_limb = || -> Limb {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed
    };

    for len_a in 1..=25 {
        for len_b in 1..=25 {
            let mut a: Vec<Limb> = (0..len_a).map(|_| next_limb()).collect();
            let mut b: Vec<Limb> = (0..len_b).map(|_| next_limb()).collect();
            // Ensure top limb is non-zero to respect canonical representation
            if let Some(last) = a.last_mut() {
                *last |= 1;
            }
            if let Some(last) = b.last_mut() {
                *last |= 1;
            }

            assert_karatsuba_matches_naive(
                a,
                b,
                &format!("random sweep failed at len_a={len_a}, len_b={len_b}"),
            );
        }
    }
}
