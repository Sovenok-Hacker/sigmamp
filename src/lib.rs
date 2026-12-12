pub mod raw_uint;
mod uint;
pub use uint::*;

#[cfg(target_pointer_width = "64")]
pub type Limb = u64;
#[cfg(target_pointer_width = "64")]
pub type DoubleLimb = u128;

#[cfg(target_pointer_width = "32")]
pub type Limb = u32;
#[cfg(target_pointer_width = "32")]
pub type DoubleLimb = u64;
