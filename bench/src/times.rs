// Copyright 2026 The heapless-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark. It also compiles against the Rust crate `heapless`, with which it compares: see README.md. The
// types `V`, `Q`, `M`, `H` and `S` stand for each crate's own.

use crate::{H, M, Q, S, V};
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 15;
const ROUNDS: usize = 2000;

fn report(name: &str, best: u64, calls: usize) {
    let hundredths = best * 100 / calls as u64;
    println!("{:<28} {:>9}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

fn numbers(len: usize, seed: u64) -> Vec<u64> {
    let mut state = seed;
    let mut out = Vec::new();
    for _ in 0..len {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        out.push(state >> 40);
    }
    out
}

pub fn all() {
    let values = numbers(256, 20261223);
    let keys = numbers(32, 7);
    let (mut best_vec, mut best_deque, mut best_map, mut best_heap, mut best_string) =
        (u64::MAX, u64::MAX, u64::MAX, u64::MAX, u64::MAX);
    for _ in 0..RUNS {
        // Fill a vector of 256, then empty it.
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut v = V::new();
            for &x in values.iter() {
                let _ = black_box(v.push(x));
            }
            let mut sum = 0u64;
            while let Some(x) = v.pop() {
                sum = sum.wrapping_add(x);
            }
            black_box(sum);
        }
        best_vec = best_vec.min(start.elapsed().as_nanos() as u64);

        // A queue of 64 that wraps: push at the back, take from the front.
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut q = Q::new();
            let mut sum = 0u64;
            for &x in values.iter() {
                if q.is_full() {
                    sum = sum.wrapping_add(q.pop_front().unwrap());
                }
                let _ = black_box(q.push_back(x));
            }
            black_box(sum);
        }
        best_deque = best_deque.min(start.elapsed().as_nanos() as u64);

        // A map of 32: insert, get and remove each key.
        let start = Instant::now();
        for _ in 0..ROUNDS / 8 {
            let mut m = M::new();
            for (i, &k) in keys.iter().enumerate() {
                let _ = black_box(m.insert(k, i as u64));
            }
            let mut sum = 0u64;
            for &k in keys.iter() {
                sum = sum.wrapping_add(*m.get(black_box(&k)).unwrap());
            }
            for &k in keys.iter() {
                black_box(m.remove(&k));
            }
            black_box(sum);
        }
        best_map = best_map.min(start.elapsed().as_nanos() as u64);

        // A heap of 256: push all, then pop all.
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut h = H::new();
            for &x in values.iter() {
                let _ = black_box(h.push(x));
            }
            let mut last = 0u64;
            while let Some(x) = h.pop() {
                last = last.wrapping_add(x);
            }
            black_box(last);
        }
        best_heap = best_heap.min(start.elapsed().as_nanos() as u64);

        // A string of 1024 bytes, from words of 8.
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut s = S::new();
            while s.push_str(black_box("sensor-7")).is_ok() {}
            black_box(s.len());
        }
        best_string = best_string.min(start.elapsed().as_nanos() as u64);
    }
    report("Vec push and pop", best_vec, ROUNDS * 512);
    report("Deque push_back, pop_front", best_deque, ROUNDS * 256);
    report("LinearMap insert, get, rm", best_map, ROUNDS / 8 * 96);
    report("BinaryHeap push and pop", best_heap, ROUNDS * 512);
    report("String push_str", best_string, ROUNDS * 128);
}
