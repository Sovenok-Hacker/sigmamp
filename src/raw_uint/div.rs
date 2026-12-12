use std::{cmp::Ordering, panic};

use crate::{
    Limb,
    raw_uint::{
        bitshift::{shl_assign, shr_assign},
        cmp::partial_cmp,
        sub::sub_assign_into,
    },
};

fn bit_len(n: &Vec<Limb>) -> usize {
    if n.is_empty() {
        0
    } else {
        (n.len() - 1) * 64 + (64 - n.last().unwrap().leading_zeros() as usize)
    }
}

fn set_bit(n: &mut Vec<Limb>, bit: usize) {
    let idx = bit / 64;
    if n.len() <= idx {
        n.resize(idx + 1, 0);
    }
    n[idx] |= 1 << (bit % 64);
}

pub fn divrem_binary_into(a: &mut Vec<Limb>, b: &Vec<Limb>, out_q: &mut Vec<Limb>) {
    if b.is_empty() {
        panic!("Division by zero!")
    }
    if partial_cmp(a, b) == Some(Ordering::Less) {
        out_q.clear();
        return;
    }
    if a == b {
        a.clear();
        *out_q = Vec::from([1]);
        return;
    }

    let shift = bit_len(a) - bit_len(b);
    let mut divisor = b.clone();
    shl_assign(&mut divisor, shift);

    out_q.clear();

    for i in (0..=shift).rev() {
        if partial_cmp(a, &divisor) != Some(Ordering::Less) {
            sub_assign_into(a, &divisor);
            set_bit(out_q, i);
        }
        if i > 0 {
            shr_assign(&mut divisor, 1);
        }
    }
}
