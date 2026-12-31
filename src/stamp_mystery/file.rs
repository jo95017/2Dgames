//! Reading the files that the tools make. They are part of the program, so they are never cut
//! short.

/// What is left to read.
pub(super) struct File(pub &'static [u8]);

impl File {
    pub fn bytes<const N: usize>(&mut self) -> [u8; N] {
        let (first, rest) = self
            .0
            .split_first_chunk()
            .expect("a file made by the tools is whole");
        self.0 = rest;
        *first
    }

    /// A whole number in two bytes.
    pub fn whole(&mut self) -> usize {
        usize::from(u16::from_le_bytes(self.bytes()))
    }
}
