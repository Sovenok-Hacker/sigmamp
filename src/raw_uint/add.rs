use crate::Limb;

pub fn add_assign_into(a: &mut Vec<Limb>, b: &Vec<Limb>) -> bool {
    let mut carry: bool = false;

    // Addition itself, with carry
    for (dst, &src) in a[..b.len()].iter_mut().zip(b) {
        let (sum, c1) = dst.overflowing_add(carry as u64);
        let (sum, c2) = sum.overflowing_add(src);
        *dst = sum;
        carry = c1 || c2;
    }

    // Propagate the carry
    if carry {
        for dst in &mut a[b.len()..] {
            (*dst, carry) = dst.overflowing_add(1);
            if !carry {
                break;
            }
        }
    }

    carry
}
