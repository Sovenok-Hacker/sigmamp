use std::cmp::Ordering;

use crate::{Limb, raw_uint::cmp::partial_cmp};

pub fn sub_assign_into(a: &mut Vec<Limb>, b: &Vec<Limb>) {
    let mut borrow: bool = false;

    // If minuend is smaller than subtrahend, the result must be negative, therefore the subtraction is impossible in unsigned integers
    if partial_cmp(&a, &b) == Some(Ordering::Less) {
        panic!("Overflow, subtraction resulted in negative number")
    }

    // Subtraction itself, with carry
    for (dst, &src) in a[..b.len()].iter_mut().zip(b) {
        let (diff, b1) = dst.overflowing_sub(borrow as u64);
        let (diff, b2) = diff.overflowing_sub(src);
        *dst = diff;
        borrow = b1 || b2;
    }

    // Propagate the carry
    if borrow {
        for dst in &mut a[b.len()..] {
            (*dst, borrow) = dst.overflowing_sub(1);
            if !borrow {
                break;
            }
        }
    }

    // If that damn borrow is still not zero, the result must be negative, therefore the subtraction is impossible in unsigned integers
    if borrow {
        panic!("Overflow, subtraction resulted in negative number")
    }

    // I said no trailing zeros!
    while a.last() == Some(&0) {
        a.pop();
    }
}
