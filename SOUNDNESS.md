# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Every function gives the elements and the result that its contract says**, for every element type and capacity.
A collection is the list of its elements: those of a `Vec` and a `BinaryHeap` in the order in which they are stored,
those of a `Deque` from the front, the entries of a `LinearMap` in the order in which it keeps them, and the bytes of a
`String`. The contracts are in [`heapless/src`](heapless/src), and the words of a `LinearMap`'s contracts are in
[`heapless/specs/Lib.antt`](heapless/specs/Lib.antt).

**Nothing grows past its capacity.** A push or an insert into a full collection gives the element back, with
`Err`, and leaves the collection as it was. The contracts say exactly when that happens.

**A `BinaryHeap` gives its greatest element first.** `pop` takes out an element that no other is greater than, and the
others stay, as a permutation. `peek` shows that element.

**A `LinearMap` finds what was stored.** `get` gives the value of the first entry with the key, `insert` replaces that
value or adds an entry at the end, and `remove` moves the last entry into the place of the one it takes out, as the
crate does.

**`Deque` and `BinaryHeap` drop what they hold**, each element once, when they are cleared or dropped.

**They never panic, except where a contract says so, and always end.** `Vec::remove` and `swap_remove` panic on an index
past the end, and `String::truncate` and `remove` inside a character, as in the crate.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has `unsafe` code, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom. The slots that hold the elements are Rattle's `Slot`, whose contracts say which are full.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Are the answers those of `heapless`? | The tests compare them in many cases. The order in which a `BinaryHeap` stores its elements is not compared, only which elements it holds and which comes out |
| Does the `BinaryHeap` order hold for an `Ord` that is not a total order? | No. Like Rattle's own `BinaryHeap`, the contracts assume the laws of `Ord`, which Rattle checks for each type |
| Can a program run out of stack? | Nothing. That ends the program, and the theorem allows that. A large capacity on the stack makes it likelier |

## What the proofs rest on

- **The contracts**, and the words of Rattle's library that they use: the lists of `Vec`, slices and rings, `IsHeap`
  and `IsGreatest` of its `BinaryHeap`, and the definitions in `heapless/specs`. A proof shows that the code does what
  they say, not that they say what you want.
- **arrayvec-rattle**, whose `ArrayVec` and `ArrayString` hold the elements of `Vec`, `String`, `LinearMap` and
  `BinaryHeap`. Its proofs are checked with each build here.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
