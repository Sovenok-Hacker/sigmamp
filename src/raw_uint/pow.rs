use crate::{
    Limb, raw_uint::bitshift::shr_assign, raw_uint::div::divrem_binary_into,
    raw_uint::mul::multiply_naive_into,
};

pub fn pow_assign(n: &mut Vec<Limb>, exp: usize) {
    if n.is_empty() && exp > 0 {
        return;
    }

    if exp == 0 {
        *n = vec![1];
        return;
    } else if exp == 1 {
        return;
    }
    let mut tmp = Vec::new();
    match exp % 2 {
        0 => {
            // Raise to a half of the power
            pow_assign(n, exp / 2);
            // And square
            multiply_naive_into(n, n, &mut tmp);
        }
        1 => {
            let on = n.clone();
            pow_assign(n, exp - 1);
            multiply_naive_into(n, &on, &mut tmp);
        }
        _ => unreachable!(),
    }
    *n = tmp;
}

pub fn pow_mod_into(base: &Vec<Limb>, exp: &Vec<Limb>, modulus: &Vec<Limb>, out: &mut Vec<Limb>) {
    assert!(!modulus.is_empty(), "Modulus cannot be zero");
    if modulus == &Vec::from([1]) {
        out.clear();
        return;
    }

    // res = 1 % modulus
    let mut res = Vec::from([1]);
    // b = base % modulus
    let mut b = base.clone();
    let mut q_scratch = Vec::new();
    divrem_binary_into(&mut b, modulus, &mut q_scratch);

    let mut e = exp.clone();
    let mut tmp = Vec::new();

    while !e.is_empty() {
        // If lowest bit of e is 1: res = (res * b) % modulus
        if e[0] & 1 == 1 {
            multiply_naive_into(&res, &b, &mut tmp);
            divrem_binary_into(&mut tmp, modulus, &mut q_scratch);
            std::mem::swap(&mut res, &mut tmp);
        }

        shr_assign(&mut e, 1);

        if !e.is_empty() {
            // b = (b * b) % modulus
            multiply_naive_into(&b, &b, &mut tmp);
            divrem_binary_into(&mut tmp, modulus, &mut q_scratch);
            std::mem::swap(&mut b, &mut tmp);
        }
    }

    *out = res;
}
