<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">heapless-rattle</h1>

<p align="center">
  <strong>Collections of a fixed capacity that never use the heap, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/rust-embedded/heapless"><code>heapless</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20heapless%200.9.4-254%2C840%20cases-blue" alt="tested against heapless 0.9.4: 254,840 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/rust-embedded/heapless"><img src="https://img.shields.io/badge/port%20of-heapless-dea584?logo=rust&amp;logoColor=white" alt="port of: heapless" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!NOTE]
> **It has five of the crate's collections**: `Vec`, `String`, `Deque`, `LinearMap` and `BinaryHeap`, all proved. The
> hash maps `IndexMap` and `IndexSet`, the queues for threads and the memory pools are not here: see
> [What is missing](#what-is-missing).

Each collection has a capacity `N` that is part of its type, and keeps its elements in place, so a program needs no
allocator. A push into a full one fails and gives the element back, and the contracts say exactly when.

```rust
use heapless::{BinaryHeap, Deque, LinearMap};

// The last four readings: a full window drops its oldest one first.
let mut window: Deque<u32, 4> = Deque::new();
for reading in [21, 22, 25, 31, 30, 24] {
    if window.is_full() {
        let _ = window.pop_front();
    }
    let _ = window.push_back(reading);
}
assert!(window.front() == Some(&25) && window.back() == Some(&24));

let mut settings: LinearMap<u8, u32, 8> = LinearMap::new();
assert!(settings.insert(1, 500) == Ok(None));
assert!(settings.insert(1, 250) == Ok(Some(500)));

let mut alarms: BinaryHeap<u8, 4> = BinaryHeap::new();
for level in [2, 7, 4, 7] {
    assert!(alarms.push(level).is_ok());
}
assert!(alarms.push(9) == Err(9));        // full
assert!(alarms.pop() == Some(7));         // the greatest first
```

| Claim | Basis |
|:--|:--|
| Each method of `Vec`, `String`, `Deque` and `LinearMap` gives the elements and the result that its contract says, and a full collection refuses exactly when it is full | **Proved**, for every element type and capacity |
| `BinaryHeap::pop` takes out a greatest element, and keeps the others | **Proved** |
| Nothing reads a slot that is empty, and `Deque` and `BinaryHeap` drop each element once | **Proved** |
| It gives the same answers as the Rust crate, in 254,840 cases | **Tested** |
| Each call takes 1.8 to 4.5 times as long as in the Rust crate | **Measured**, on one machine |

**Related work.** [arrayvec-rattle](https://github.com/jiayaoqijia/arrayvec-rattle) has a proved `ArrayVec` and
`ArrayString`, which this port builds on. Rattle's standard library has a proved `VecDeque` and `BinaryHeap` on the
heap, whose ring and sifting this port takes.

## Features

- **`Vec<T, N>`** and **`String<N>`**, which hold up to `N` elements or bytes.
- **`Deque<T, N>`**, a ring that pushes and pops at both ends in constant time.
- **`LinearMap<K, V, N>`**, a small map that searches its keys one by one and needs only `PartialEq`.
- **`BinaryHeap<T, N>`**, a priority queue that gives the greatest element first.
- **The Rust crate's names and results**, `Result<(), T>` for a push, so a program needs few changes.
- **No `unsafe`** and no axioms. The elements are in Rattle's `Slot`s, and the proofs follow which are full.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/heapless-rattle.git
cd heapless-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/heapless.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/heapless.txt

# The benchmark, here and with the Rust crate
bazel run //bench
(cd bench/rust && cargo run --release)
```

The first build also checks the proofs of Rattle's standard library, which takes about half an hour on 8 cores. This
library's own proofs, with those of `arrayvec`, take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "heapless_rattle")
local_path_override(module_name = "heapless_rattle", path = "../heapless-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@heapless_rattle//heapless",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A contract sees each
collection as a list, in the words of Rattle's own library, so a `heapless::Vec` reads as a `Vec` does. A push says:

```
elim result [
  | Ok _ ↦ length self.old < N × (self.new ≡ self.old ++ [ item ])
  | Err refused ↦ (length self.old ≡ N) × (refused ≡ item) × (self.new ≡ self.old)
]
```

A `LinearMap` is the list of its entries, and [`heapless/specs`](heapless/specs/Lib.antt) defines what its methods do
to it, each by a short recursion, with `eq` for the keys' `==`:

```
lookup eq [] _ = none                                      -- the value of the first entry with the key
lookup eq (entry ∷ rest) key = cond (eq entry.0 key) (some entry.1) (lookup eq rest key)

inserted eq [] key value = (key, value) ∷ []               -- that entry takes the value, or a new one goes last
inserted eq (entry ∷ rest) key value =
    cond (eq entry.0 key) ((entry.0, value) ∷ rest) (entry ∷ inserted eq rest key value)

removed eq entries key = removed_at eq entries (index_of eq entries key)   -- the last entry takes its place
```

```mermaid
flowchart LR
    src["<b>heapless/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>heapless/specs</b><br/>lists, entries, heaps"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>heapless/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Type | Function | Promise |
|:--|:--|:--|
| all | `new`, `len`, `is_empty`, `capacity`, `is_full` | No elements; the number of elements, whether it is 0, `N`, and whether it is `N` |
| `Vec` | `push`, `insert` | The element is added, or given back with `Err` exactly when the vector is full |
| `Vec` | `pop`, `remove`, `swap_remove`, `truncate`, `clear`, `resize`, `extend_from_slice` | The elements afterwards, and what is taken out, as for Rattle's `Vec` |
| `String` | `push_str`, `push`, `pop`, `truncate`, `remove` | The bytes afterwards, and `Err` exactly when the text doesn't fit; never a broken character |
| `Deque` | `push_back`, `push_front` | The element is added at that end, or given back exactly when the deque is full |
| `Deque` | `pop_front`, `pop_back`, `front`, `back`, `get` | The element at that end or index, and the rest |
| `Deque` | `clear`, and dropping it | No elements, and each one dropped once |
| `LinearMap` | `get`, `contains_key` | `lookup` and `has` of the entries |
| `LinearMap` | `insert` | The old value and the entries `inserted`; or, for a new key when full, the pair back and nothing changed |
| `LinearMap` | `remove` | The old value, and the entries `removed` |
| `BinaryHeap` | `push` | The element is added, as a permutation, or given back when full |
| `BinaryHeap` | `pop`, `peek` | A greatest element, and the others as a permutation |

Nothing panics, except `Vec::remove` and `swap_remove` past the end and `String::truncate` and `remove` inside a
character, where the crate panics too. Every call ends.

[`example`](example) has a function `record` that keeps the last four readings in a `Deque`, with a contract that says
which ones. The tactic proves it from the contracts of `is_full`, `pop_front` and `push_back`.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts and the definitions.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the contracts in [`heapless/src`](heapless/src), and the definitions in
  [`heapless/specs`](heapless/specs) and in Rattle's library that they name.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library (here those of `Slot` and of slices), and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes and what can be learnt from its timing. A program can still end
because it has no stack left, and a collection of a large capacity on the stack makes that likelier.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Part | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `heapless` | 605 | 275 | 871 |
| `arrayvec`, copied from arrayvec-rattle | 829 | 296 | 1,873 |

`Vec` and `String` wrap the `ArrayVec` and `ArrayString` of arrayvec-rattle, and their proofs are short. About 650
lines of the proofs of `heapless` come from Rattle's library: the lemmas on rings of slots for `Deque`, and the proofs
of the sifting of `BinaryHeap`, which hold here as they are, over an `ArrayVec` in place of a `Vec`. The rest is the
search of `LinearMap`: one loop invariant, and a lemma for each method on the list of entries.

## Design

**Storage.** `Vec`, `String`, `LinearMap` and `BinaryHeap` keep their elements in an `ArrayVec`: `N` slots, the first
`len` of them full. A `Deque` has `N` slots of its own, read as a ring.

```mermaid
flowchart LR
    subgraph ring["Deque&lt;T, 6&gt;: head 4, len 4"]
        direction LR
        s0["slot 0<br/>c"] --- s1["slot 1<br/>d"] --- s2["slot 2<br/>empty"] --- s3["slot 3<br/>empty"] --- s4["slot 4<br/>a"] --- s5["slot 5<br/>b"]
    end
    ring --> list["the list a, b, c, d"]
    classDef full fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef empty fill:#f1f3f5,stroke:#adb5bd,color:#1b1b1b
    class s0,s1,s4,s5 full
    class s2,s3 empty
```

The elements of a `Deque` start at `head` and wrap past the last slot. Its invariant says that the `len` slots from
`head` are full, and its contracts speak of the list that they hold, from the front.

**The heap.** A push puts the element last and raises it past each smaller parent. A pop takes out the root, moves the
last element there, lowers it to the bottom past the greater child at each level, and then raises it again, as the
crate and Rust's standard library do.

**The map.** `LinearMap` searches its entries from the first, so each call costs one comparison an entry. That is fast
for the few entries that it is meant for.

## API

| Type | Available |
|:--|:--|
| `Vec<T, N>` | `new`, `len`, `is_empty`, `is_full`, `capacity`, `as_slice`, `as_mut_slice`, `push`, `pop`, `insert`, `remove`, `swap_remove`, `truncate`, `clear`, `resize`, `extend_from_slice`, `from_slice`, `starts_with` |
| `String<N>` | `new`, `len`, `is_empty`, `capacity`, `as_bytes`, `as_str`, `push_str`, `push`, `pop`, `truncate`, `remove`, `clear` |
| `Deque<T, N>` | `new`, `len`, `is_empty`, `is_full`, `capacity`, `push_back`, `push_front`, `pop_front`, `pop_back`, `front`, `back`, `get`, `clear` |
| `LinearMap<K, V, N>` | `new`, `len`, `is_empty`, `is_full`, `capacity`, `as_slice`, `get`, `contains_key`, `insert`, `remove`, `clear` |
| `BinaryHeap<T, N>` | `new`, `len`, `is_empty`, `is_full`, `capacity`, `as_slice`, `push`, `pop`, `peek`, `clear` |

### What is missing

- `IndexMap` and `IndexSet`, the hash maps of a fixed capacity; `SortedLinkedList`, `HistoryBuf`, `CString`.
- The queues for threads and interrupts, `spsc` and `mpmc`, and the memory pools in `pool`. They need atomics and
  shared memory that these proofs don't cover.
- `BinaryHeap<T, Min, N>`. Here a `BinaryHeap` is the crate's `BinaryHeap<T, Max, N>`; for a min-heap, put
  `core::cmp::Reverse(x)` in it.
- Iterators: `iter`, `iter_mut` and `into_iter` of a `Deque`, a `LinearMap` and a `BinaryHeap`, and `Deque::as_slices`.
  `get`, `as_slice` and `pop` cover the same ground. `LinearMap::get_mut`, `keys`, `values` and the entry API.
- `Vec` and `String` methods beyond those above, such as `retain`, `dedup`, `insert` into a `String`, and `Extend`;
  `serde`, `ufmt` and `defmt`.

## Use it with an AI model

[`skills/heapless-rattle`](skills/heapless-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/heapless-rattle
/plugin install heapless-rattle@heapless-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/heapless-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Keep the last 16 readings of each of 8 sensors without a heap, and prove that the average uses only the newest ones.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`heapless/src`](heapless/src) | The code, with its contracts |
| [`heapless/specs`](heapless/specs) | The names of the words that the contracts use, and the definition of a `LinearMap` |
| [`heapless/proofs`](heapless/proofs) | The proofs |
| [`arrayvec`](arrayvec) | arrayvec-rattle's `ArrayVec` and `ArrayString`, with their proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 254,840 cases, and compares each with what the Rust crate 0.9.4 gave. They are 400 rounds,
and each round makes one collection of each kind and acts on it 120 times at random: a `Vec<u64, 8>`, a
`Deque<u64, 8>`, a `LinearMap<u64, u64, 8>` with 12 keys, a `BinaryHeap<u64, Max, 8>` with 20 values, and a
`String<16>` with characters of one to four bytes. The capacities are small, so that the collections are often full,
and a full one has to refuse. The deque wraps around its slots, and the map's order after `remove` is compared too. For
the heap, the test compares which elements it holds and which comes out, and not the order in which it stores them.

<details>
<summary><b>Seventeen planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- in `Vec`: `push` refuses one element early, `pop` keeps the last element, `insert` puts the element at the front,
  and `remove` swaps in the last element
- in `String`: `push_str` refuses a string that fits exactly
- in `Deque`:
  - `push_back` writes at the head, and `push_front` keeps the old head
  - `pop_front` keeps the head, and `pop_back` takes the front
  - `get` reads slot 0
- in `LinearMap`:
  - `get` gives the first value
  - `insert` keeps the old value
  - `remove` keeps the order of the entries, where the crate moves the last one in
  - the search skips the first entry
- in `BinaryHeap`: `push` thinks it is full one element early, `pop` stops sifting when one element is left, and
  `peek` gives the last element

Each was refused because a contract was no longer proved. Four more were refused too, but only because a proof named a
step of the code that was no longer there, or because a value could no longer be dropped: `Vec::pop` that takes two
elements, `BinaryHeap::push` and `pop` that forget to sift up, and `pop` that skips the sift down. They aren't counted.
The sources without the bugs build again.

</details>

## Benchmarks

One call, and the lower the better. `Rust` is `heapless` 0.9.4, compiled by rustc 1.97 with LTO. Rattle always assumes
a processor with AVX2, and the last column lets rustc assume it too.

| Call | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `Vec::push` and `pop`, 256 of each into a `Vec<u64, 256>` | 1.94 ns | 1.10 ns | **1.08 ns** |
| `Deque::push_back` and `pop_front` on a full `Deque<u64, 64>` | 5.96 ns | **1.82 ns** | **1.82 ns** |
| `LinearMap::insert`, `get` and `remove` of 32 keys | 25.4 ns | **11.9 ns** | 13.3 ns |
| `BinaryHeap::push` and `pop`, 256 of each | 13.6 ns | 7.15 ns | **6.66 ns** |
| `String::push_str` of 8 bytes into a `String<1024>` | 6.98 ns | **1.54 ns** | 1.57 ns |

These are the best of three runs of 15 rounds each, on a shared cloud machine (Intel Xeon at 2.2 GHz) that others were
using at the time, so small differences mean little. This port is slower in each, and it hasn't been tuned for speed
yet. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `heapless` there.

### Does it run on a microcontroller?

Not yet. Rattle builds for x86-64 Linux only. The collections need no allocator, so they would suit one once Rattle
has such a target.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //heapless:heapless.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/heapless-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

RustSec lists ten advisories for `heapless`. Eight are about parts that this port doesn't have: the iterator of `Vec`
(RUSTSEC-2020-0145), `IndexMap` (RUSTSEC-2026-0576, -0582), `SortedLinkedList` (-0578), the `FindMutView` of a sorted
list (-0574), the queues `spsc` (-0575) and the pool's stack (-0580), and `Deque::make_contiguous` (-0581). The
ninth, RUSTSEC-2026-0579, is about building a full `Deque` with `TryFrom`, which isn't here either. The tenth,
RUSTSEC-2026-0577, is about an element whose `Drop` panics, and nothing here is proved or tested about that.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

heapless-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface follows [`heapless`](https://github.com/rust-embedded/heapless) by Jorge Aparicio and others, which is
under the [MIT](licenses/heapless/LICENSE-MIT) or [Apache-2.0](licenses/heapless/LICENSE-APACHE) license. It has no part
in this port. The ring of `Deque` and the sifting of `BinaryHeap`, with their proofs, come from Rattle's standard
library, under Apache-2.0. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
