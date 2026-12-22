# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `heapless`

Copyright (c) 2017 Jorge Aparicio, under the [MIT](licenses/heapless/LICENSE-MIT) or
[Apache-2.0](licenses/heapless/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `heapless/src` | The interface of version 0.9.4, in its `src`: the names, the signatures and what each method does |

The code inside is new. `tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is
in this repository.

## arrayvec-rattle

The folder `arrayvec` is the package of [arrayvec-rattle](https://github.com/jiayaoqijia/arrayvec-rattle) at commit
[`ce173fe`](https://github.com/jiayaoqijia/arrayvec-rattle/tree/ce173fe52c024ae70027b28c1ee3b5da9a064dd6), with its
proofs, unchanged. It is by the same authors and under the same license as this repository. It follows the interface of
the Rust crate `arrayvec`, by Ulrik Sverdrup and others, under the [MIT](licenses/arrayvec/LICENSE-MIT) or
[Apache-2.0](licenses/arrayvec/LICENSE-APACHE) license. `heapless::Vec`, `String`, `LinearMap` and `BinaryHeap` keep
their elements in it.

## Rattle's library

Copyright 2026 Anthropic PBC, under [Apache-2.0](licenses/rattle/LICENSE). Each file keeps its notice, and a comment
says where it comes from.

| Files | Come from |
|:--|:--|
| `heapless/src/binary_heap/sifting.rt` | `library/std/src/collections/binary_heap/sifting.rt`, without two functions |
| `push_on` and `pop_from` in `heapless/src/binary_heap.rt` | `library/std/src/collections/binary_heap.rt`, over an `ArrayVec` |
| `position`, `next`, `previous` and `drop_range` in `heapless/src/deque.rt` | `library/std/src/collections/vec_deque` |
| `heapless/proofs/Heap.antt`, `heapless/proofs/Invariants/Heap.antt` | The proofs of `BinaryHeap`, with other goal names |
| `heapless/proofs/Ring/Lists.antt`, `heapless/proofs/Ring/Elements.antt` | `library/std/proofs/Collections/Deque` |
| Parts of `heapless/proofs/Invariants.antt` and `heapless/proofs/Lib.antt` | The invariants of the ring and of `drop_range`, and two answers of `VecDeque::clear`. A comment marks each part |

All of it is at Rattle's commit
[`3237c14`](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56).

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
