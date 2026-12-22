// Copyright 2026 The heapless-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use heapless::{BinaryHeap, Deque, LinearMap, String, Vec};

fn mix(digest: u64, x: u64) -> u64 {
    (digest ^ x).wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(23)
}

fn opt(v: Option<&u64>) -> u64 {
    match v {
        Some(x) => x + 1,
        None => 0,
    }
}

fn res<E>(r: Result<(), E>) -> u64 {
    match r {
        Ok(()) => 0,
        Err(_) => 1,
    }
}

fn digest(items: &[u64]) -> std::vec::Vec<u64> {
    let mut d = 0;
    for &x in items {
        d = mix(d, x);
    }
    vec![items.len() as u64, d]
}

struct State {
    v: Vec<u64, 8>,
    q: Deque<u64, 8>,
    m: LinearMap<u64, u64, 8>,
    h: BinaryHeap<u64, 8>,
    s: String<16>,
}

fn answer(st: &mut State, op: &[u8], a: &[u64]) -> std::vec::Vec<u64> {
    match (op[0], op[1]) {
        (b'v', b'z') => {
            st.v = Vec::new();
            vec![]
        }
        (b'v', b'p') => vec![res(st.v.push(a[0]))],
        (b'v', b'o') => vec![opt(st.v.pop().as_ref())],
        (b'v', b'i') => vec![res(st.v.insert(a[0] as usize, a[1]))],
        (b'v', b'r') => vec![st.v.remove(a[0] as usize)],
        (b'v', b's') => vec![st.v.swap_remove(a[0] as usize)],
        (b'v', b't') => {
            st.v.truncate(a[0] as usize);
            vec![]
        }
        (b'v', b'e') => vec![res(st.v.extend_from_slice(&a[1..]))],
        (b'v', b'R') => vec![res(st.v.resize(a[0] as usize, a[1]))],
        (b'v', _) => digest(st.v.as_slice()),

        (b'q', b'z') => {
            st.q = Deque::new();
            vec![]
        }
        (b'q', b'b') => vec![res(st.q.push_back(a[0]))],
        (b'q', b'f') => vec![res(st.q.push_front(a[0]))],
        (b'q', b'p') => vec![opt(st.q.pop_front().as_ref())],
        (b'q', b'q') => vec![opt(st.q.pop_back().as_ref())],
        (b'q', b'g') => vec![opt(st.q.get(a[0] as usize))],
        (b'q', b'F') => vec![opt(st.q.front())],
        (b'q', b'B') => vec![opt(st.q.back())],
        (b'q', b'c') => {
            st.q.clear();
            vec![]
        }
        (b'q', _) => {
            let mut items = std::vec::Vec::new();
            let mut i = 0;
            while i < st.q.len() {
                items.push(*st.q.get(i).unwrap());
                i += 1;
            }
            digest(&items)
        }

        (b'm', b'z') => {
            st.m = LinearMap::new();
            vec![]
        }
        (b'm', b'i') => match st.m.insert(a[0], a[1]) {
            Ok(old) => vec![0, opt(old.as_ref())],
            Err(_) => vec![2, 0],
        },
        (b'm', b'g') => vec![opt(st.m.get(&a[0]))],
        (b'm', b'r') => vec![opt(st.m.remove(&a[0]).as_ref())],
        (b'm', b'c') => vec![st.m.contains_key(&a[0]) as u64],
        (b'm', _) => {
            let mut d = 0;
            for (key, value) in st.m.as_slice() {
                d = mix(mix(d, *key), *value);
            }
            vec![st.m.len() as u64, d]
        }

        (b'h', b'z') => {
            st.h = BinaryHeap::new();
            vec![]
        }
        (b'h', b'p') => vec![res(st.h.push(a[0]))],
        (b'h', b'o') => vec![opt(st.h.pop().as_ref())],
        (b'h', b'k') => vec![opt(st.h.peek())],
        (b'h', _) => {
            let mut sum = 0u64;
            for &x in st.h.as_slice() {
                sum = sum.wrapping_add(mix(0, x));
            }
            vec![st.h.len() as u64, sum]
        }

        (b's', b'z') => {
            st.s = String::new();
            vec![]
        }
        (b's', b'p') => {
            let mut bytes = std::vec::Vec::new();
            for &b in &a[1..] {
                bytes.push(b as u8);
            }
            match core::str::from_utf8(&bytes) {
                Ok(text) => vec![res(st.s.push_str(text))],
                Err(_) => vec![u64::MAX],
            }
        }
        (b's', b'c') => match char::from_u32(a[0] as u32) {
            Some(c) => vec![res(st.s.push(c))],
            None => vec![u64::MAX],
        },
        (b's', b'o') => match st.s.pop() {
            Some(c) => vec![c as u64 + 1],
            None => vec![0],
        },
        (b's', b't') => {
            st.s.truncate(a[0] as usize);
            vec![]
        }
        _ => {
            let mut d = 0;
            for &b in st.s.as_bytes() {
                d = mix(d, b as u64);
            }
            vec![st.s.len() as u64, d]
        }
    }
}

// The numbers from `at` up to the colon or the end of the line, and where they stop.
fn numbers(data: &[u8], mut at: usize) -> (std::vec::Vec<u64>, usize) {
    let mut out = std::vec::Vec::new();
    loop {
        while data[at] == b' ' {
            at += 1;
        }
        if data[at] == b':' || data[at] == b'\n' {
            return (out, at);
        }
        let mut value: u64 = 0;
        while data[at] != b' ' && data[at] != b'\n' {
            value = value * 10 + (data[at] - b'0') as u64;
            at += 1;
        }
        out.push(value);
    }
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut st = State { v: Vec::new(), q: Deque::new(), m: LinearMap::new(), h: BinaryHeap::new(), s: String::new() };
    let mut passed = 0u64;
    let mut failed = 0u64;
    let mut from = 0;
    let mut line = 0;
    while from < data.len() {
        line += 1;
        let op = &data[from..from + 2];
        let (args, colon) = numbers(&data, from + 2);
        let (expected, end) = numbers(&data, colon + 1);
        let results = answer(&mut st, op, &args);
        if results == expected {
            passed += 1;
        } else {
            failed += 1;
            if failed < 20 {
                println!("wrong: line {}, {}: {:?} and not {:?}", line, op[0] as char, results, expected);
            }
        }
        from = end + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
