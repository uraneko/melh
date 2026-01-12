#![no_std]
extern crate alloc;
use alloc::vec::Vec;

pub fn salt() -> Vec<u8> {
    let size = rand::random_range(8..16);

    (0..size)
        .into_iter()
        .map(|_| rand::random_range(0..255))
        .collect::<Vec<u8>>()
}
