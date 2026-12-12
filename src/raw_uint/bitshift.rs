use crate::Limb;

pub fn shl_assign(n: &mut Vec<Limb>, bits: usize) {
    if n.is_empty() || bits == 0 {
        return;
    }

    let (limb, bit) = (bits / 64, bits % 64);

    if bit > 0 {
        let top_carry = n[n.len() - 1] >> (64 - bit);
        for i in (1..n.len()).rev() {
            n[i] = (n[i] << bit) | (n[i - 1] >> (64 - bit));
        }
        n[0] <<= bit;
        if top_carry != 0 {
            n.push(top_carry);
        }
    }

    if limb > 0 {
        n.splice(0..0, std::iter::repeat_n(0, limb));
    }
}

pub fn shr_assign(n: &mut Vec<Limb>, bits: usize) {
    if n.is_empty() || bits == 0 {
        return;
    }

    let (limb, bit) = (bits / 64, bits % 64);

    if limb >= n.len() {
        n.clear();
        return;
    } else if limb > 0 {
        n.drain(0..limb);
    }

    if bit > 0 {
        for i in 0..(n.len() - 1) {
            n[i] = (n[i] >> bit) | (n[i + 1] << (64 - bit));
        }

        if let Some(last) = n.last_mut() {
            *last >>= bit;
        }
    }

    while n.last() == Some(&0) {
        n.pop();
    }
}
