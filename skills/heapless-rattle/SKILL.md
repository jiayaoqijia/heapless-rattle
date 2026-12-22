---
name: heapless-rattle
description: "Use heapless-rattle, proved collections of a fixed capacity for Rattle that keep their elements in place and never use the heap: Vec, String, Deque, LinearMap and BinaryHeap. Use when Rattle code (.rt files) needs a bounded buffer, queue, ring, small map or priority queue without allocation, when porting Rust code that uses the `heapless` crate, or when a proof has to say what such a collection holds."
license: GPL-3.0-only
---

# heapless-rattle

Collections of a capacity `N` that is part of their type. A push into a full one gives the element back. The contracts
are proved, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `heapless-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/heapless-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "heapless_rattle")
   local_path_override(module_name = "heapless_rattle", path = "../heapless-rattle")
   ```

3. Add `"@heapless_rattle//heapless"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use heapless::{BinaryHeap, Deque, LinearMap, String, Vec};

let mut v: Vec<u32, 8> = Vec::new();
v.push(1);                                  // Ok(()), or Err(1) when full
let mut q: Deque<u32, 4> = Deque::new();
q.push_back(5); q.push_front(4);            // Result<(), T> each
q.pop_front();                              // Some(4)
let mut m: LinearMap<u8, u32, 8> = LinearMap::new();
m.insert(1, 500);                           // Ok(None); Ok(Some(old)) for a key it has; Err((k, v)) when full
m.get(&1);                                  // Some(&500)
let mut h: BinaryHeap<u8, 4> = BinaryHeap::new();
h.push(3); h.push(9);
h.pop();                                    // Some(9), the greatest
let mut s: String<16> = String::new();
s.push_str("node-");                        // Err(CapacityError) if it doesn't fit, and then s stays
```

- **`BinaryHeap<T, N>` is a max-heap**, which is `heapless`'s `BinaryHeap<T, Max, N>`. For a min-heap put
  `core::cmp::Reverse(x)` in it.
- **`LinearMap::remove` moves the last entry** into the place of the one it takes out, so the order of the entries
  changes, as in the crate.
- Keys of a `LinearMap` need only `PartialEq`, and it searches them one by one: keep it small.

## Prove with it

A proof sees each collection as a list: `List T` for `Vec`, `Deque` (from the front) and `BinaryHeap`, `List (K × V)`
for a `LinearMap`, and the bytes for a `String`. The words are those of Rattle's library, so a `heapless::Vec` reads as
a `Vec` does.

| After | The fact is |
|:--|:--|
| `v.push(x)` | `elim result [ Ok _ ↦ length v.old < N × (v.new ≡ v.old ++ [ x ]) \| Err e ↦ (length v.old ≡ N) × (e ≡ x) × (v.new ≡ v.old) ]` |
| `q.push_front(x)` | the same, with `x ∷ q.old` |
| `q.pop_front()` | `result ≡ get_elem? q.old 0` and `q.new ≡ drop 1 q.old` |
| `q.pop_back()` | `result ≡ get_elem? q.old (length q.old - 1)` and `q.new ≡ take (length q.old - 1) q.old` |
| `m.get(&k)` | `seen result ≡ lookup eq m.now k`, where `eq` is `K-PartialEq.eq` |
| `m.insert(k, x)` | `Ok old ↦ old ≡ lookup eq m.old k × m.new ≡ inserted eq m.old k x`, or `Err` when the key is new and `m` is full |
| `m.remove(&k)` | `result ≡ lookup eq m.old k` and `m.new ≡ removed eq m.old k` |
| `h.pop()` | `Takes h.old result h.new` (a permutation) and `IsGreatest T-Ord.cmp h.old result` |
| `h.push(x)` | `Ok _ ↦ Perm h.new (x ∷ h.old)` |

`lookup`, `inserted`, `removed`, `has` and `index_of` are in `Rattle.heapless.specs`. Each is a short recursion on
the list of entries, so a proof by induction on it is easy. `IsGreatest` and `Takes` are those of
`Rattle.std.specs.Collections.BinaryHeap`.

## When the build fails

- An open goal names the step and the facts it may use. A push whose `Err` case a caller can't rule out needs the
  length: `length v.old < N` comes from `is_full()` or `len()`.
- `bazel run //PACKAGE:NAME.dev` lists open goals faster than a build, but gives no verdict. Only `bazel build` does.
- Rattle's own skills, `rattle` and `antt`, help with the language and the proofs.
