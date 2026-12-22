// Copyright 2026 The heapless-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `heapless` 0.9.4.
//!
//! A case is a line `OP ARGS : RESULTS`, all numbers in base 10. An optional value is 0 for `None`, and the value
//! plus 1 for `Some`. A `Result` is 0 for `Ok` and 1 for `Err`. A list is given by its length and a digest, as `mix`
//! makes it. Each kind of collection has one value that its cases act on, with these capacities: `Vec<u64, 8>`,
//! `Deque<u64, 8>`, `LinearMap<u64, u64, 8>`, `BinaryHeap<u64, Max, 8>` and `String<16>`. The operations:
//!
//! - `vz` a new vector; `vp A` push; `vo` pop; `vi I A` insert; `vr I` remove; `vs I` swap_remove; `vt N` truncate;
//!   `ve N A...` extend_from_slice of N numbers; `vR N A` resize; `vl` the length and digest of the elements
//! - `qz` a new deque; `qb A` push_back; `qf A` push_front; `qp` pop_front; `qq` pop_back; `qg I` get; `qF` front;
//!   `qB` back; `qc` clear; `ql` the length and digest of the elements, from the front
//! - `mz` a new map; `mi K A` insert, as 0 and the old value as an option, or 2 and 0 if it was refused; `mg K` get;
//!   `mr K` remove; `mc K` contains_key; `ml` the length and digest of the entries, in the map's order
//! - `hz` a new heap; `hp A` push; `ho` pop; `hk` peek; `hl` the length and the sum of `mix(0, x)` over the elements
//! - `sz` a new string; `sp N B...` push_str of the text with these N bytes; `sc C` push of the char C; `so` pop, as
//!   an optional char; `st N` truncate; `sl` the length and digest of the bytes

use heapless::binary_heap::Max;
use heapless::{BinaryHeap, Deque, LinearMap, String, Vec};
use std::io::Write;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }
}

fn mix(digest: u64, x: u64) -> u64 {
    (digest ^ x).wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(23)
}

fn digest<'a>(items: impl Iterator<Item = &'a u64>) -> (u64, u64) {
    let (mut n, mut d) = (0, 0);
    for &x in items {
        n += 1;
        d = mix(d, x);
    }
    (n, d)
}

fn opt(v: Option<&u64>) -> u64 {
    match v {
        Some(x) => x + 1,
        None => 0,
    }
}

fn res<E>(r: Result<(), E>) -> u64 {
    if r.is_ok() { 0 } else { 1 }
}

fn line(out: &mut std::vec::Vec<u8>, op: &str, args: &[u64], results: &[u64]) {
    out.extend_from_slice(op.as_bytes());
    for a in args {
        write!(out, " {}", a).unwrap();
    }
    out.extend_from_slice(b" :");
    for r in results {
        write!(out, " {}", r).unwrap();
    }
    out.push(b'\n');
}

const CHARS: [char; 6] = ['a', 'z', '0', 'é', '€', '𝄞'];

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let rounds: u64 = std::env::args().nth(2).map(|s| s.parse().unwrap()).unwrap_or(400);
    let mut random = Random { state: 2026 };
    let mut out = std::vec::Vec::new();

    for _ in 0..rounds {
        // ---- Vec
        let mut v: Vec<u64, 8> = Vec::new();
        line(&mut out, "vz", &[], &[]);
        for _ in 0..120 {
            let a = random.below(100);
            match random.below(10) {
                0 | 1 => line(&mut out, "vp", &[a], &[res(v.push(a))]),
                2 => line(&mut out, "vo", &[], &[opt(v.pop().as_ref())]),
                3 => {
                    let i = random.below(v.len() as u64 + 1);
                    line(&mut out, "vi", &[i, a], &[res(v.insert(i as usize, a))]);
                }
                4 if !v.is_empty() => {
                    let i = random.below(v.len() as u64);
                    line(&mut out, "vr", &[i], &[v.remove(i as usize)]);
                }
                5 if !v.is_empty() => {
                    let i = random.below(v.len() as u64);
                    line(&mut out, "vs", &[i], &[v.swap_remove(i as usize)]);
                }
                6 => {
                    let n = random.below(10);
                    v.truncate(n as usize);
                    line(&mut out, "vt", &[n], &[]);
                }
                7 => {
                    let n = random.below(4);
                    let items: std::vec::Vec<u64> = (0..n).map(|_| random.below(100)).collect();
                    let mut args = vec![n];
                    args.extend_from_slice(&items);
                    line(&mut out, "ve", &args, &[res(v.extend_from_slice(&items))]);
                }
                8 => {
                    let n = random.below(10);
                    line(&mut out, "vR", &[n, a], &[res(v.resize(n as usize, a))]);
                }
                _ => {
                    let (n, d) = digest(v.iter());
                    line(&mut out, "vl", &[], &[n, d]);
                }
            }
        }

        // ---- Deque
        let mut q: Deque<u64, 8> = Deque::new();
        line(&mut out, "qz", &[], &[]);
        for _ in 0..120 {
            let a = random.below(100);
            match random.below(10) {
                0 | 1 => line(&mut out, "qb", &[a], &[res(q.push_back(a))]),
                2 | 3 => line(&mut out, "qf", &[a], &[res(q.push_front(a))]),
                4 => line(&mut out, "qp", &[], &[opt(q.pop_front().as_ref())]),
                5 => line(&mut out, "qq", &[], &[opt(q.pop_back().as_ref())]),
                6 => {
                    let i = random.below(10);
                    line(&mut out, "qg", &[i], &[opt(q.get(i as usize))]);
                }
                7 => {
                    line(&mut out, "qF", &[], &[opt(q.front())]);
                    line(&mut out, "qB", &[], &[opt(q.back())]);
                }
                8 if random.below(8) == 0 => {
                    q.clear();
                    line(&mut out, "qc", &[], &[]);
                }
                _ => {
                    let (n, d) = digest(q.iter());
                    line(&mut out, "ql", &[], &[n, d]);
                }
            }
        }

        // ---- LinearMap
        let mut m: LinearMap<u64, u64, 8> = LinearMap::new();
        line(&mut out, "mz", &[], &[]);
        for _ in 0..120 {
            let k = random.below(12);
            let a = random.below(100);
            match random.below(8) {
                0 | 1 | 2 => {
                    let r = match m.insert(k, a) {
                        Ok(old) => [0, opt(old.as_ref())],
                        Err(_) => [2, 0],
                    };
                    line(&mut out, "mi", &[k, a], &r);
                }
                3 => line(&mut out, "mg", &[k], &[opt(m.get(&k))]),
                4 | 5 => line(&mut out, "mr", &[k], &[opt(m.remove(&k).as_ref())]),
                6 => line(&mut out, "mc", &[k], &[m.contains_key(&k) as u64]),
                _ => {
                    let (mut n, mut d) = (0, 0);
                    for (key, value) in m.iter() {
                        n += 1;
                        d = mix(mix(d, *key), *value);
                    }
                    line(&mut out, "ml", &[], &[n, d]);
                }
            }
        }

        // ---- BinaryHeap
        let mut h: BinaryHeap<u64, Max, 8> = BinaryHeap::new();
        line(&mut out, "hz", &[], &[]);
        for _ in 0..120 {
            let a = random.below(20);
            match random.below(6) {
                0 | 1 | 2 => line(&mut out, "hp", &[a], &[res(h.push(a))]),
                3 | 4 => line(&mut out, "ho", &[], &[opt(h.pop().as_ref())]),
                _ => {
                    line(&mut out, "hk", &[], &[opt(h.peek())]);
                    let sum = h.iter().fold(0u64, |s, &x| s.wrapping_add(mix(0, x)));
                    line(&mut out, "hl", &[], &[h.len() as u64, sum]);
                }
            }
        }

        // ---- String
        let mut s: String<16> = String::new();
        line(&mut out, "sz", &[], &[]);
        for _ in 0..120 {
            let c = CHARS[random.below(CHARS.len() as u64) as usize];
            match random.below(6) {
                0 | 1 => {
                    let n = random.below(4);
                    let mut text = std::string::String::new();
                    for _ in 0..n {
                        text.push(CHARS[random.below(CHARS.len() as u64) as usize]);
                    }
                    let mut args = vec![text.len() as u64];
                    args.extend(text.bytes().map(|b| b as u64));
                    line(&mut out, "sp", &args, &[res(s.push_str(&text))]);
                }
                2 => line(&mut out, "sc", &[c as u64], &[res(s.push(c))]),
                3 => line(&mut out, "so", &[], &[s.pop().map(|c| c as u64 + 1).unwrap_or(0)]),
                4 => {
                    // A place where a char starts, or the end.
                    let ends: std::vec::Vec<usize> =
                        s.char_indices().map(|(i, _)| i).chain(std::iter::once(s.len())).collect();
                    let n = ends[random.below(ends.len() as u64) as usize];
                    s.truncate(n);
                    line(&mut out, "st", &[n as u64], &[]);
                }
                _ => {
                    let (mut n, mut d) = (0, 0);
                    for b in s.bytes() {
                        n += 1;
                        d = mix(d, b as u64);
                    }
                    line(&mut out, "sl", &[], &[n, d]);
                }
            }
        }
    }

    std::fs::File::create(&path).unwrap().write_all(&out).unwrap();
    let cases = out.iter().filter(|&&b| b == b'\n').count();
    println!("wrote {} cases to {}", cases, path);
}
