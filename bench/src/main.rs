// Copyright 2026 The heapless-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

pub(crate) type V = heapless::Vec<u64, 256>;
pub(crate) type Q = heapless::Deque<u64, 64>;
pub(crate) type M = heapless::LinearMap<u64, u64, 32>;
pub(crate) type H = heapless::BinaryHeap<u64, 256>;
pub(crate) type S = heapless::String<1024>;

fn main() {
    times::all();
}
