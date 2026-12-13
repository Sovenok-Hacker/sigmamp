use std::cmp::Ordering;

use sigmamp::{
    Limb, SigmaUInt,
    raw_uint::{
        add::add_assign_into,
        bitshift::shl_assign,
        cmp::partial_cmp,
        div::divrem_binary_into,
        mul::{multiply_karatsuba_into, multiply_naive_into},
        pow::{pow_assign, pow_mod_into},
        sub::sub_assign_into,
    },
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

#[test]
fn test_shl_zero_and_zero_shift() {
    // 0 << anything = 0 (must remain canonical empty limbs)
    let mut zero = SigmaUInt::zero();
    zero <<= 0;
    assert!(zero.clone().to_limbs().is_empty(), "0 << 0 must stay empty");
    zero <<= 137;
    assert!(zero.to_limbs().is_empty(), "0 << 137 must stay empty");

    // x << 0 = x
    let mut a = SigmaUInt::from_limbs(Vec::from([0x1234_5678_9ABC_DEF0, 0x0FED_CBA9_8765_4321]));
    let expected = a.clone();
    a <<= 0;
    assert_eq!(a, expected, "x << 0 must not alter value");
}

#[test]
fn test_shl_sub_limb_and_overflow_new_limb() {
    // Shift within single limb without creating a new limb
    let mut a = SigmaUInt::from_limbs(Vec::from([1]));
    a <<= 63;
    assert_eq!(a.clone().to_limbs(), vec![1u64 << 63]);

    // Shift by 1 more bit spills into a second limb
    a <<= 1;
    assert_eq!(a.to_limbs(), vec![0, 1]);
}

#[test]
fn test_shl_cross_limb_carry_propagation() {
    // Top bits of limb 0 must carry cleanly into bottom bits of limb 1,
    // and top bits of limb 1 must spill into a new limb 2
    let mut a = SigmaUInt::from_limbs(Vec::from([0xF000_0000_0000_0001, 0x8000_0000_0000_0002]));
    a <<= 4;

    // limb 0: 0x0000_0000_0000_0010
    // limb 1: (0x8000_0000_0000_0002 << 4) | 0xF = 0x0000_0000_0000_002F
    // limb 2: 0x8000_0000_0000_0002 >> 60 = 0x8
    assert_eq!(
        a.to_limbs(),
        vec![0x0000_0000_0000_0010, 0x0000_0000_0000_002F, 0x8],
        "Cross-limb bit carry failed"
    );
}

#[test]
fn test_shl_exact_limb_multiple() {
    // Shift by exact multiples of 64 bits (tests bit_shift == 0 edge case)
    let mut a = SigmaUInt::from_limbs(Vec::from([0xDEAD_BEEF, 0xCAFE_BABE]));
    a <<= 128; // 2 whole limbs
    assert_eq!(
        a.to_limbs(),
        vec![0, 0, 0xDEAD_BEEF, 0xCAFE_BABE],
        "Exact 128-bit limb shift failed"
    );
}

#[test]
fn test_shl_combined_limb_and_bit_shift() {
    // Shift by 64 + 8 = 72 bits (1 full limb + 8 sub-limb bits)
    let mut a = SigmaUInt::from_limbs(Vec::from([0xFF00_0000_0000_0001]));
    a <<= 72;

    assert_eq!(
        a.to_limbs(),
        vec![0, 0x0000_0000_0000_0100, 0xFF],
        "Combined limb + sub-limb shift failed"
    );
}

#[test]
fn test_shr_zero_and_zero_shift() {
    // 0 >> anything = 0 (must stay canonical empty limbs)
    let mut zero = SigmaUInt::zero();
    zero >>= 0;
    assert!(zero.clone().to_limbs().is_empty(), "0 >> 0 must stay empty");
    zero >>= 137;
    assert!(zero.to_limbs().is_empty(), "0 >> 137 must stay empty");

    // x >> 0 = x
    let mut a = SigmaUInt::from_limbs(Vec::from([0x1234_5678_9ABC_DEF0, 0x0FED_CBA9_8765_4321]));
    let expected = a.clone();
    a >>= 0;
    assert_eq!(a, expected, "x >> 0 must not alter value");
}

#[test]
fn test_shr_cross_limb_carry_and_trim_top() {
    // Bottom bits of limb 1 carry into top bits of limb 0,
    // and top limb shrinks to 0 and gets trimmed
    let mut a = SigmaUInt::from_limbs(Vec::from([
        0x0000_0000_0000_0010,
        0x0000_0000_0000_002F,
        0x8,
    ]));
    a >>= 4;

    assert_eq!(
        a.to_limbs(),
        vec![0xF000_0000_0000_0001, 0x8000_0000_0000_0002],
        "Cross-limb right carry or top-limb trim failed"
    );
}

#[test]
fn test_shr_exact_limb_multiple() {
    // Shift by exact multiples of 64 bits (tests bit_shift == 0 edge case)
    let mut a = SigmaUInt::from_limbs(Vec::from([0x1111, 0x2222, 0xDEAD_BEEF, 0xCAFE_BABE]));
    a >>= 128; // drops bottom 2 limbs
    assert_eq!(
        a.to_limbs(),
        vec![0xDEAD_BEEF, 0xCAFE_BABE],
        "Exact 128-bit right shift failed"
    );
}

#[test]
fn test_shr_overshift_to_zero() {
    // Shifting by >= bit_len must yield canonical empty zero without panicking
    let mut a = SigmaUInt::from_limbs(Vec::from([0xFFFF_FFFF_FFFF_FFFF, 0x0000_0000_0000_0001]));
    a >>= 65; // exact bit length is 65
    assert!(
        a.to_limbs().is_empty(),
        "Shifting out all bits must leave empty limbs"
    );

    let mut b = SigmaUInt::from_limbs(Vec::from([1, 2, 3]));
    b >>= 10_000; // limb_shift >> len
    assert!(
        b.to_limbs().is_empty(),
        "Overshift past limb count must leave empty limbs"
    );
}

#[test]
fn test_shl_shr_roundtrip() {
    let original = SigmaUInt::from_limbs(Vec::from([
        0x0123_4567_89AB_CDEF,
        0xFEDC_BA98_7654_3210,
        0x0000_FFFF_0000_FFFF,
    ]));

    for shift in [1, 7, 31, 63, 64, 65, 127, 128, 193] {
        let mut x = original.clone();
        x <<= shift;
        x >>= shift;
        assert_eq!(x, original, "Roundtrip (x << {shift}) >> {shift} failed");
    }
}

#[test]
fn test_pow_zero_and_one_edge_cases() {
    // 0^0 = 1
    let mut zero_to_zero = Vec::new();
    pow_assign(&mut zero_to_zero, 0);
    assert_eq!(zero_to_zero, Vec::from([1]), "0^0 must be 1");

    // 0^k = 0 (canonical empty Vec) for k >= 1
    let mut zero_to_five = Vec::new();
    pow_assign(&mut zero_to_five, 5);
    assert!(
        zero_to_five.is_empty(),
        "0^5 must remain canonical empty zero"
    );

    // x^0 = 1
    let mut x = Vec::from([0xDEAD_BEEF, 0xCAFE_BABE]);
    pow_assign(&mut x, 0);
    assert_eq!(x, Vec::from([1]), "x^0 must be 1");

    // x^1 = x
    let orig = Vec::from([0xDEAD_BEEF, 0xCAFE_BABE]);
    let mut x1 = orig.clone();
    pow_assign(&mut x1, 1);
    assert_eq!(x1, orig, "x^1 must equal x");
}

#[test]
fn test_pow_two_matches_left_shift() {
    // 2^k must equal 1 << k across single-limb and multi-limb boundaries
    for exp in [0, 1, 2, 7, 63, 64, 65, 128, 255] {
        let mut p = Vec::from([2]);
        pow_assign(&mut p, exp);

        let mut shifted = Vec::from([1]);
        shl_assign(&mut shifted, exp);

        assert_eq!(p, shifted, "2^{exp} failed to match 1 << {exp}");
    }
}

#[test]
fn test_pow_odd_and_even_multi_limb() {
    // (2^32 + 1)^4 = 2^128 + 4*2^96 + 6*2^64 + 4*2^32 + 1
    // limb 0: (4 << 32) | 1
    // limb 1: (4 << 32) | 6
    // limb 2: 1
    let mut base = Vec::from([(1u64 << 32) | 1]);
    pow_assign(&mut base, 4);
    assert_eq!(
        base,
        Vec::from([(4u64 << 32) | 1, (4u64 << 32) | 6, 1]),
        "(2^32 + 1)^4 binomial expansion mismatch"
    );

    // Odd exponent check: 3^40 = 12_157_665_459_056_928_801 (fits in u64)
    // 3^41 = 3^40 * 3 -> 36_472_996_377_170_786_403 = 1 * 2^64 + 18_026_252_303_461_234_787
    let mut three = Vec::from([3]);
    pow_assign(&mut three, 41);
    assert_eq!(
        three,
        Vec::from([18_026_252_303_461_234_787, 1]),
        "3^41 multi-limb carry mismatch"
    );
}

fn assert_divrem_valid(
    a: Vec<Limb>,
    b: Vec<Limb>,
    expected_q: Option<Vec<Limb>>,
    expected_r: Option<Vec<Limb>>,
    msg: &str,
) {
    let mut r = a.clone();
    let mut q = Vec::new();
    divrem_binary_into(&mut r, &b, &mut q);

    // 1. Invariant: neither q nor r may have trailing zero limbs
    assert_ne!(q.last(), Some(&0), "{msg}: quotient has trailing zero");
    assert_ne!(r.last(), Some(&0), "{msg}: remainder has trailing zero");

    // 2. Remainder must be strictly less than divisor (r < b)
    assert_eq!(
        partial_cmp(&r, &b),
        Some(Ordering::Less),
        "{msg}: remainder >= divisor"
    );

    // 3. Euclidean identity: q * b + r == a
    let mut check = Vec::new();
    multiply_karatsuba_into(&q, &b, &mut check);
    if check.len() < r.len() {
        check.resize(b.len(), 0);
    }
    add_assign_into(&mut check, &r);
    assert_eq!(check, a, "{msg}: q * b + r != a");

    if let Some(eq_q) = expected_q {
        assert_eq!(q, eq_q, "{msg}: unexpected quotient");
    }
    if let Some(eq_r) = expected_r {
        assert_eq!(r, eq_r, "{msg}: unexpected remainder");
    }
}

#[test]
#[should_panic]
fn test_divrem_by_zero_panics() {
    let mut a = Vec::from([42]);
    let zero: Vec<Limb> = Vec::new();
    let mut q = Vec::new();
    divrem_binary_into(&mut a, &zero, &mut q);
}

#[test]
fn test_divrem_edge_cases() {
    // 0 / b = (0, 0)
    assert_divrem_valid(
        Vec::new(),
        Vec::from([123, 456]),
        Some(Vec::new()),
        Some(Vec::new()),
        "0 / b failed",
    );

    // a < b -> q = 0, r = a
    assert_divrem_valid(
        Vec::from([999]),
        Vec::from([1000]),
        Some(Vec::new()),
        Some(Vec::from([999])),
        "a < b failed",
    );

    // a == b -> q = 1, r = 0
    let x = Vec::from([0xDEAD_BEEF, 0xCAFE_BABE]);
    assert_divrem_valid(
        x.clone(),
        x,
        Some(Vec::from([1])),
        Some(Vec::new()),
        "a == b failed",
    );

    // a / 1 -> q = a, r = 0
    let y = Vec::from([1, 2, 3]);
    assert_divrem_valid(
        y.clone(),
        Vec::from([1]),
        Some(y),
        Some(Vec::new()),
        "a / 1 failed",
    );
}

#[test]
fn test_divrem_limb_boundaries_and_powers_of_two() {
    // (2^128 + 5) / 2^64 = q: 2^64 ([0, 1]), r: 5 ([5])
    let dividend = Vec::from([5, 0, 1]);
    let divisor = Vec::from([0, 1]);
    assert_divrem_valid(
        dividend,
        divisor,
        Some(Vec::from([0, 1])),
        Some(Vec::from([5])),
        "(B^2 + 5) / B failed",
    );

    // Max 2-limb number divided by max 1-limb number:
    // (B^2 - 1) / (B - 1) = B + 1 ([1, 1]), remainder 0
    assert_divrem_valid(
        Vec::from([Limb::MAX, Limb::MAX]),
        Vec::from([Limb::MAX]),
        Some(Vec::from([1, 1])),
        Some(Vec::new()),
        "(B^2 - 1) / (B - 1) failed",
    );
}

#[test]
fn test_divrem_random_sweep() {
    let mut seed: u64 = 0xD171_510A_9876_5432;
    let mut next_limb = || -> Limb {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed
    };

    for len_a in 1..=12 {
        for len_b in 1..=len_a {
            let mut a: Vec<Limb> = (0..len_a).map(|_| next_limb()).collect();
            let mut b: Vec<Limb> = (0..len_b).map(|_| next_limb()).collect();
            if let Some(last) = a.last_mut() {
                *last |= 1;
            }
            if let Some(last) = b.last_mut() {
                *last |= 1;
            }

            assert_divrem_valid(
                a,
                b,
                None,
                None,
                &format!("random divrem failed at len_a={len_a}, len_b={len_b}"),
            );
        }
    }
}

#[test]
fn test_pow_mod_edge_cases() {
    let mut out = Vec::new();

    // Any base^exp mod 1 == 0
    pow_mod_into(
        &Vec::from([12345]),
        &Vec::from([6789]),
        &Vec::from([1]),
        &mut out,
    );
    assert!(out.is_empty(), "x^y mod 1 must be canonical empty zero");

    // 0^0 mod m == 1 (for m > 1)
    pow_mod_into(&Vec::new(), &Vec::new(), &Vec::from([97]), &mut out);
    assert_eq!(out, Vec::from([1]), "0^0 mod 97 must be 1");

    // 0^k mod m == 0 (for k >= 1, m > 1)
    pow_mod_into(&Vec::new(), &Vec::from([42]), &Vec::from([97]), &mut out);
    assert!(out.is_empty(), "0^42 mod 97 must be 0");

    // Base larger than modulus: (100)^3 mod 97 == 3^3 mod 97 == 27
    pow_mod_into(
        &Vec::from([100]),
        &Vec::from([3]),
        &Vec::from([97]),
        &mut out,
    );
    assert_eq!(out, Vec::from([27]), "100^3 mod 97 must be 27");
}

#[test]
fn test_pow_mod_fermat_little_theorem() {
    // 2^127 - 1 is the 12th Mersenne prime (two limbs: [Limb::MAX, Limb::MAX >> 1])
    let p = Vec::from([Limb::MAX, Limb::MAX >> 1]);
    let mut p_minus_1 = p.clone();
    sub_assign_into(&mut p_minus_1, &Vec::from([1]));

    let base = Vec::from([0x1234_5678_9ABC_DEF0, 0x0000_0000_0000_0042]);
    let mut out = Vec::new();

    // By Fermat's Little Theorem: base^(p - 1) mod p == 1
    pow_mod_into(&base, &p_minus_1, &p, &mut out);
    assert_eq!(
        out,
        Vec::from([1]),
        "Fermat's Little Theorem failed on M_127"
    );
}

#[test]
fn test_pow_mod_multi_limb_rsa_roundtrip() {
    // Two 64-bit primes:
    // p = 2^64 - 59 (largest 64-bit prime)
    // q = 2^64 - 83 (second largest 64-bit prime)
    let p = Limb::MAX - 58;
    let q = Limb::MAX - 82;

    let mut n = Vec::new();
    multiply_karatsuba_into(&Vec::from([p]), &Vec::from([q]), &mut n);

    // phi(n) = (p - 1) * (q - 1)
    let mut phi = Vec::new();
    multiply_karatsuba_into(&Vec::from([p - 1]), &Vec::from([q - 1]), &mut phi);

    // Public exponent e = 3; precomputed modular inverse d = e^-1 mod phi(n)
    // phi = (2^64 - 60)(2^64 - 84) = 2^128 - 144*2^64 + 5040
    // d = 226854911280625640538028973878395189195
    //   = 12297829382473034314 * 2^64 + 12297829382473037771
    let e = Vec::from([3]);
    let d = Vec::from([12297829382473037771, 12297829382473034314]);

    let msg = Vec::from([0xCAFE_BABE_DEAD_BEEF, 0x0123_4567_89AB_CDEF]);
    let mut cipher = Vec::new();
    let mut decrypted = Vec::new();

    pow_mod_into(&msg, &e, &n, &mut cipher);
    assert_ne!(cipher, msg, "Ciphertext should differ from plaintext");

    pow_mod_into(&cipher, &d, &n, &mut decrypted);
    assert_eq!(decrypted, msg, "RSA m^(e*d) mod n != m");
}
