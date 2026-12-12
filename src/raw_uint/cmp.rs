use crate::Limb;
use std::cmp::Ordering;

pub fn eq(a: &[Limb], b: &[Limb]) -> bool {
    if a.len() != b.len() {
        return false;
    }

    for (a, b) in a.iter().zip(b.iter()) {
        if a != b {
            return false;
        }
    }

    true
}

pub fn partial_cmp(a: &[Limb], b: &[Limb]) -> Option<std::cmp::Ordering> {
    if a.len() != b.len() {
        return a.len().partial_cmp(&b.len());
    }

    for (a, b) in a.iter().zip(b.iter()).rev() {
        if a != b {
            return a.partial_cmp(b);
        }
    }

    Some(Ordering::Equal)
}
