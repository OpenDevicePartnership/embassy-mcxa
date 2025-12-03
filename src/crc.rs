//! Cyclic Redundandy Check (CRC)

use core::marker::PhantomData;

use crate::{Peri, PeripheralType, peripherals};

/// CRC driver.
pub struct Crc<'d, T, M> {
    _peri: Peri<'d, T>,
    _config: Config,
    _phantom: PhantomData<M>,
}

mod sealed {
    pub trait SealedMode {}
}

/// Mode of operation: 32 or 16-bit CRC.
#[allow(private_bounds)]
pub trait Mode: sealed::SealedMode {}

/// 16-bit CRC.
pub struct Crc16;
impl sealed::SealedMode for Crc16 {}
impl Mode for Crc16 {}

/// 32-bit CRC.
pub struct Crc32;
impl sealed::SealedMode for Crc32 {}
impl Mode for Crc32 {}

/// CRC configuration.
#[derive(Copy, Clone, Debug)]
#[non_exhaustive]
pub struct Config {
    /// Reverse bit order of input?
    pub reverse_in: ReverseIn,

    /// 1's complement input?
    pub complement_in: ComplementIn,

    /// Reverse CRC bit order?
    pub reverse_out: ReverseOut,

    /// 1's complement CRC?
    pub complement_out: ComplementOut,

    /// CRC Seed
    pub seed: u32,
}

impl Config {
    /// Create a new CRC config.
    #[must_use]
    pub fn new(
        reverse_in: ReverseIn,
        complement_in: ComplementIn,
        reverse_out: ReverseOut,
        complement_out: ComplementOut,
        seed: u32,
    ) -> Self {
        Config {
            reverse_in,
            complement_in,
            reverse_out,
            complement_out,
            seed,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            reverse_in: ReverseIn::No,
            complement_in: ComplementIn::No,
            reverse_out: ReverseOut::No,
            complement_out: ComplementOut::No,
            seed: 0xffff_ffff,
        }
    }
}

/// Reverse bit order of input.
#[derive(Copy, Clone, Debug)]
pub enum ReverseIn {
    No,
    Yes,
}

/// 1's complement input.
#[derive(Copy, Clone, Debug)]
pub enum ComplementIn {
    No,
    Yes,
}

/// Reverse bit irder of output.
#[derive(Copy, Clone, Debug)]
pub enum ReverseOut {
    No,
    Yes,
}

/// 1's complement output.
#[derive(Copy, Clone, Debug)]
pub enum ComplementOut {
    No,
    Yes,
}
