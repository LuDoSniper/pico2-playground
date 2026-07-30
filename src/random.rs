use core::ops::Range;

pub struct RandomGenerator {
    state: u32,
}

impl RandomGenerator {
    pub fn new(seed: u32) -> Self {
        Self::from_seed(seed)
    }

    pub fn from_seed(seed: u32) -> Self {
        Self { state: seed }
    }

    pub fn next_u32(&mut self) -> u32 {
        self.state = self
            .state
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        self.state
    }

    pub fn next_range(&mut self, range: Range<u32>) -> u32 {
        assert!(range.start < range.end);

        let range_size = range.end - range.start;
        let random = self.next_u32() as u64;

        let scaled = ((random * range_size as u64) >> 32) as u32;

        range.start + scaled
    }
}
