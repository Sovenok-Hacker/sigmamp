use crate::{Limb, raw_uint::mul::multiply_naive_into};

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
            // TODO: Auto-select faster multiplication algorithm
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
