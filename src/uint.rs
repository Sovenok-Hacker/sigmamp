use std::{
    cmp::Ordering,
    ops::{Add, AddAssign, Mul, ShlAssign, ShrAssign, Sub, SubAssign},
};

use crate::raw_uint::pow::pow_assign;

use super::Limb;
use super::raw_uint::{
    add::add_assign_into,
    bitshift::{shl_assign, shr_assign},
    cmp::{eq, partial_cmp},
    mul::{multiply_karatsuba_into, multiply_naive_into},
    sub::sub_assign_into,
};

/// Arbirary large unsigned integer
#[derive(Debug, Eq, Clone)]
pub struct SigmaUInt {
    // Number polynomial coefficients representation
    // Starts from the least significant limb
    // If it has trailing zeros the universe will likely collapse :)
    limbs: Vec<Limb>,
}

impl SigmaUInt {
    pub fn zero() -> Self {
        SigmaUInt { limbs: vec![] }
    }
    pub fn from_usize(n: usize) -> Self {
        if n == 0 {
            return Self::zero();
        }
        SigmaUInt {
            limbs: vec![n as Limb],
        }
    }
    pub fn from_limbs(mut limbs: Vec<Limb>) -> Self {
        // Under no circumstances don't create uints from limb arrays that have trailing zeros

        while limbs.last() == Some(&0) {
            limbs.pop();
        }
        Self { limbs }
    }
    pub fn to_limbs(self: Self) -> Vec<Limb> {
        self.limbs
    }
}

impl AddAssign<&SigmaUInt> for SigmaUInt {
    fn add_assign(&mut self, rhs: &Self) {
        // Extend self.limbs if rhs.limbs is longer
        if self.limbs.len() < rhs.limbs.len() {
            self.limbs.resize(rhs.limbs.len(), 0);
        }

        // If there is carry, push it in the end
        if add_assign_into(&mut self.limbs, &rhs.limbs) {
            self.limbs.push(1);
        }
    }
}

impl SubAssign<&SigmaUInt> for SigmaUInt {
    fn sub_assign(&mut self, rhs: &SigmaUInt) {
        sub_assign_into(&mut self.limbs, &rhs.limbs);
    }
}

impl Add for SigmaUInt {
    type Output = SigmaUInt;
    fn add(self, rhs: Self) -> Self::Output {
        let mut r = self;
        r += &rhs;
        r
    }
}

impl Sub for SigmaUInt {
    type Output = SigmaUInt;
    fn sub(self, rhs: Self) -> Self::Output {
        let mut r = self;
        r -= &rhs;
        r
    }
}

impl ShlAssign<usize> for SigmaUInt {
    fn shl_assign(&mut self, rhs: usize) {
        shl_assign(&mut self.limbs, rhs);
    }
}

impl ShrAssign<usize> for SigmaUInt {
    fn shr_assign(&mut self, rhs: usize) {
        shr_assign(&mut self.limbs, rhs);
    }
}

impl Mul for SigmaUInt {
    type Output = SigmaUInt;
    fn mul(self, rhs: Self) -> Self::Output {
        let mut r: Vec<Limb> = vec![0; self.limbs.len() + rhs.limbs.len()];
        // TODO: Auto-select faster multiplication algorithm
        multiply_naive_into(&self.limbs, &rhs.limbs, &mut r);

        SigmaUInt::from_limbs(r)
    }
}

impl PartialEq for SigmaUInt {
    fn eq(&self, other: &Self) -> bool {
        eq(&self.limbs, &other.limbs)
    }
}

impl PartialOrd for SigmaUInt {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        partial_cmp(&self.limbs, &other.limbs)
    }
}
