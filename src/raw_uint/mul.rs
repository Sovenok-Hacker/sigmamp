use std::cmp::{max, min};

use crate::{
    DoubleLimb, Limb,
    raw_uint::{add::add_assign_into, sub::sub_assign_into},
};

pub fn multiply_naive_into(a: &Vec<Limb>, b: &Vec<Limb>, out: &mut Vec<Limb>) {
    out.clear();
    if a.is_empty() || b.is_empty() {
        return;
    }
    out.resize(a.len() + b.len(), 0);

    for i in 0..a.len() {
        let mut carry: DoubleLimb = 0;

        for j in 0..b.len() {
            let t = out[i + j] as DoubleLimb + (a[i] as DoubleLimb) * (b[j] as DoubleLimb) + carry; // Current auxilary result

            out[i + j] = t as Limb; // Put the least half into i+j's limb
            carry = t >> Limb::BITS; // Carry is ... well, the part that doesn't fit
        }

        out[i + b.len()] = carry as Limb;
    }

    while out.last() == Some(&0) {
        out.pop();
    }
}

pub fn multiply_karatsuba_into(a: &Vec<Limb>, b: &Vec<Limb>, out: &mut Vec<Limb>) {
    if a.len() <= 48 || b.len() <= 48 {
        // For small numbers, fallback to naive multiplication
        return multiply_naive_into(a, b, out);
    }
    out.clear();
    out.resize(a.len() + b.len(), 0);

    // Split the number approximately in half
    let m = min(a.len(), b.len()) / 2;

    // Low and high parts of each number, cut at m limbs
    let (a1, a2) = (&a[..m], &a[m..]);
    let (b1, b2) = (&b[..m], &b[m..]);

    let mut z0: Vec<Limb> = vec![];
    let mut z2: Vec<Limb> = vec![];

    let mut sa: Vec<Limb> = vec![0; max(m, a.len() - m) + 1];
    let mut sb: Vec<Limb> = vec![0; max(m, b.len() - m) + 1];

    let mut z3: Vec<Limb> = vec![];

    multiply_karatsuba_into(&a1.to_vec(), &b1.to_vec(), &mut z0);
    multiply_karatsuba_into(&a2.to_vec(), &b2.to_vec(), &mut z2);
    add_assign_into(&mut sa, &a1.to_vec());
    add_assign_into(&mut sa, &a2.to_vec());
    add_assign_into(&mut sb, &b1.to_vec());
    add_assign_into(&mut sb, &b2.to_vec());
    multiply_karatsuba_into(&sa, &sb, &mut z3);
    sub_assign_into(&mut z3, &z2);
    sub_assign_into(&mut z3, &z0);

    out[..z0.len()].copy_from_slice(&z0);
    out[2 * m..2 * m + z2.len()].copy_from_slice(&z2);
    if !z3.is_empty() {
        z3.splice(0..0, std::iter::repeat_n(0, m));
    }
    add_assign_into(out, &z3);

    while out.last() == Some(&0) {
        out.pop();
    }
}
