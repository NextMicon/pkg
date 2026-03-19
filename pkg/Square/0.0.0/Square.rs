//! Square wave generator peripheral driver for NextMicon
use core::ptr::write_volatile;

pub struct Square {
    base: *mut u32,
}

impl Square {
    pub const fn new(base: usize) -> Self {
        Self {
            base: base as *mut u32,
        }
    }

    #[inline(always)]
    fn write_reg(&self, offset: usize, val: u32) {
        unsafe { write_volatile(self.base.add(offset), val) }
    }

    /// Set raw clock counter value.
    pub fn set(&self, clk: u32) {
        self.write_reg(0, clk);
    }

    /// Start oscillating at the given frequency (Hz).
    pub fn freq(&self, f: u32) {
        self.write_reg(0, crate::CLK_HZ / 2 / f);
    }

    /// Stop oscillating.
    pub fn stop(&self) {
        self.write_reg(0, 0);
    }
}

unsafe impl Send for Square {}
unsafe impl Sync for Square {}
