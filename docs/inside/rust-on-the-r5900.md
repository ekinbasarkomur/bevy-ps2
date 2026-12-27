# 1. Rust on the R5900

Part of [How Bevy runs on a PlayStation 2](../bevy-on-ps2.md). Next chapter:
[Bevy on the console](bevy-on-the-console.md).

Before Bevy can run, Rust has to. This chapter is about getting a Rust program, any
Rust program, to start on a PS2 and print "hello". Everything here was done in the
first version, 0.1.0, and **verified on a console**: the `selftest` example's 25 checks
of 64- and 128-bit integers, hardware floats, the heap, text formatting and atomics
pass on an SCPH-70004.

A few words first:

- **A compiler** turns source code into machine instructions for one kind of CPU.
  Rust's compiler, `rustc`, hands the last part of that work to **LLVM**, a code
  generator that knows many CPUs, the PS2's among them.
- **A target** is the description of what to compile for: which CPU, which operating
  system, how functions pass their arguments, how big a pointer is. Rust ships with
  about a hundred targets. Not one of them is a PS2.
- **A linker** takes the pieces the compiler made (object files and libraries) and
  joins them into one program, here an **ELF** file the console can load.
- **Cargo** is Rust's build tool: it fetches the libraries (*crates*) a program uses
  and calls the compiler for each.

## 1. A target of our own

**The problem.** `cargo build` needs to know what it builds for, and Rust has no
built-in answer for "a PS2". The nearest official target, a 64-bit little-endian MIPS,
would produce instructions the R5900 does not have and would pass arguments
differently from the PS2's C libraries.

**What was found.** LLVM already knows the R5900 by name: which instructions it lacks
(64-bit multiply and divide, among others), and a fault in its hardware with very short
loops that the compiler has to avoid. What was missing was only the description that
tells Rust to use it.

**What was done.** Rust accepts a target written as a JSON file. This is the whole of
[`ps2-ee.json`](../../ps2-ee.json):

```json
{
  "arch": "mips64",
  "cpu": "r5900",
  "data-layout": "e-m:e-p:32:32-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128",
  "features": "+noabicalls,+fix-r5900",
  "llvm-abiname": "n32",
  "llvm-target": "mips64el-unknown-none",
  "llvm-args": ["-mno-check-zero-division"],
  "max-atomic-width": 32,
  "atomic-cas": false,
  "panic-strategy": "abort",
  "relocation-model": "static",
  "target-pointer-width": 32,
  "emit-debug-gdb-scripts": false,
  "linker-flavor": "gnu-lld",
  "linker": "rust-lld"
}
```

What the important lines mean:

| Line | In plain words |
|---|---|
| `"cpu": "r5900"` | Make instructions for the PS2's CPU, not for a generic MIPS |
| `"+fix-r5900"` | Steer round the R5900's hardware fault with loops of six instructions or fewer |
| `"llvm-abiname": "n32"`, `"target-pointer-width": 32` | The **n32** convention: 64-bit registers, but pointers of 32 bits. It is what the PS2's GCC uses, so Rust functions and C functions can call each other |
| `"-mno-check-zero-division"` | Do not add a hardware trap after each integer division. (Rust checks for division by zero itself, before dividing, and panics with a message) |
| `"max-atomic-width": 32`, `"atomic-cas": false` | Atomic types of up to 32 bits, but no compare-and-swap: see [Atomics](#6-atomics-on-a-cpu-without-them) |
| `"panic-strategy": "abort"` | A panic stops the program instead of unwinding the stack, which would need tables and code the console has no room for |
| `"relocation-model": "static"` | The program is loaded at one fixed address; no code to move it about |

The two `linker` lines are never used for a console program: cargo is told to make a
*static library*, and the PS2's own toolchain links it ([section 4](#4-linking-with-ps2sdk-in-docker)).

## 2. Nightly, and Rust's own library built from source

**The problem.** Every Rust program uses `core` (the basic types: integers, `Option`,
slices, formatting) and usually `alloc` (`Box`, `Vec`, `String`). For official targets
they come ready-built with the compiler. For a target described by a JSON file there is
no ready-built `core`: a first build stops with

```text
error[E0463]: can't find crate for `core`
```

**What was done.** Cargo can build `core` and `alloc` from their source code along with
the program, with a flag named `build-std`. That flag, and target files in JSON, exist
only in the **nightly** compiler, the version of Rust rebuilt every night with
unfinished features. So the repository pins one nightly by date in
[`rust-toolchain.toml`](../../rust-toolchain.toml), and everyone who builds gets exactly
that one:

```toml
[toolchain]
channel = "nightly-2026-12-16"
components = ["rust-src", "rustfmt", "clippy"]
```

(`rust-src` is the source code of `core` and `alloc` that `build-std` compiles.) And
`./x ps2` calls cargo like this (from [`x`](../../x)):

```sh
cargo rustc -p quads --lib --crate-type staticlib --target ps2-ee.json \
    -Zbuild-std=core,alloc,compiler_builtins -Zbuild-std-features=compiler-builtins-mem
```

`compiler_builtins` holds the small routines the compiler calls on its own, such as
`memcpy` and 64-bit division; `compiler-builtins-mem` asks for its own `memcpy`,
`memset` and `memmove`.

## 3. `no_std`, and a heap

**The problem.** Rust's full standard library, `std`, expects an operating system: files
with paths, threads, a clock, a terminal, a way to ask for memory. The PS2 has a small
kernel and a BIOS, nothing like that. `std` does not build for it.

**What was done.** Every crate in this repository, and every game, starts with

```rust
#![no_std]
extern crate alloc;
```

`#![no_std]` says "only `core`"; `extern crate alloc` adds `Box`, `Vec`, `String` and
the rest of what needs a heap. What `std` would have given is supplied by the
repository's runtime crate, [`ps2-rt`](../../crates/ps2-rt/src/lib.rs):

| `std` has | `ps2-rt` gives instead |
|---|---|
| `fn main` | `ps2_rt::entry!(main)`: defines the C `main` that PS2SDK's start-up code calls |
| `println!` | `ps2_rt::println!`: text to the development machine over the network |
| `std::fs` | `ps2_rt::fs`: whole files on `host:`, the memory card, USB, the disc |
| `std::time::Instant` | `ps2_rt::time::cycles()`: the CPU's cycle counter |
| A memory allocator | `ps2_rt::heap`: below |
| A panic handler | Prints the message on the TV and over the network, then reports a failed test (status 101) |

**The allocator.** Rust asks for memory through one interface, `GlobalAlloc`. The
runtime implements it over the C library's `memalign` and `free`, which PS2SDK's
start-up code has already set up, and counts every byte on the way through. Going past
26 MiB is refused with a message, on the console and also on a PC and the web, so that
a game that fits on one fits on all (from
[`crates/ps2-rt/src/heap.rs`](../../crates/ps2-rt/src/heap.rs)):

```rust
let used = used() + layout.size();
if used > limit() {
    // Say why, once: what follows is Rust's generic "memory allocation failed" abort.
    if !REPORTED.swap_plain(true) {
        crate::println!(
            "OUT OF MEMORY: {} bytes requested with {} of {} in use.{}",
            // ...
        );
    }
    return core::ptr::null_mut();
}
```

## 4. Linking with PS2SDK in Docker

**The problem.** A program on the console needs code that runs before `main`: it sets up
the stack, clears memory, prepares the C library, and talks to the kernel. Writing all
of that from nothing would take months before the first "hello".

**What was tried.** Linking with [PS2SDK](https://github.com/ps2dev/ps2sdk), the
open-source software development kit for the PS2 (no part of Sony's own SDK is used).
It has the start-up code (`crt0`), a C library (newlib), the kernel calls, and
libraries for the controllers, the memory card and sound. It is built with a GCC for
the PS2, which is awkward to install on a Mac or Windows.

**What was done.**

1. Cargo builds the game, Bevy and the engine into one **static library**: a single
   `.a` file of machine code that is not a program yet.
2. The PS2 GCC links that library with PS2SDK. It runs inside a **Docker** image
   ([`docker/Dockerfile`](../../docker/Dockerfile)), a ready-made Linux with the
   toolchain installed, named by its digest so that every build has the same PS2SDK.
   The rules are a few lines of [`tools/link.mk`](../../tools/link.mk):

   ```make
   EE_LIBS = -L$(T)/ps2-ee/$(PROFILE) -l$(LIB) -ldebug -lpad -laudsrv -lmc
   # Drop functions and data nothing refers to. Debug builds have no link-time optimisation,
   # so without this all of Bevy's unused code would be loaded into the PS2's RAM.
   EE_LDFLAGS += -Wl,--gc-sections
   ```

3. A script rewrites a few instructions and checks the rest ([section 5](#5-floats-an-fpu-that-is-not-quite-standard)).
4. A second script checks the size against the 4 MiB budget
   ([chapter 5](program-size.md)).

![The console build: cargo makes a static library, the PS2 toolchain in Docker links it with PS2SDK, the fix-up script, the size check, then the ELF or a disc image](../images/console-build.svg)

Rust and C now call each other freely. The linker prints one warning, "linking abicalls
files with non-abicalls files", which is harmless: both sides make plain direct calls,
only a flag in the files' headers differs ([Architecture](../ARCHITECTURE.md#known-harmless-warning)).
`./x` hides it.

The plan from the start was to begin with C and replace it piece by piece: "Link with
PS2SDK first. Something runs on the console from day one. Each C piece is replaced by
Rust when the Rust version passes the same test" ([Architecture](../ARCHITECTURE.md#why-these-choices)).
Drawing is all Rust today; what is still C is listed in
[Architecture](../ARCHITECTURE.md#what-is-still-c).

## 5. Floats: an FPU that is not quite standard

Numbers with a fraction (`f32`) are what games are made of: positions, speeds, angles.
The R5900's FPU, the part of the CPU that does them, has three surprises.

### Not IEEE 754, so the compiler will not use it

**The problem.** Almost every CPU follows a standard for floats, IEEE 754: dividing by
zero gives infinity, `0.0 / 0.0` gives "not a number" (NaN), and so on. The PS2's FPU
does not: it has no infinity and no NaN, and a result too large is held at the largest
number instead. LLVM therefore does not trust the FPU's instructions for Rust's `f32`
and turns every `a * b` into a call to a software routine, `__mulsf3`, that does the
multiplication with integer instructions: hundreds of cycles for what the hardware does
in one.

**What was found.** The software routines have well-known names, and the linker uses a
routine defined in the program in preference to the library's. (The approach comes from
the MIT-licensed ps2-rust project; see [`NOTICE.md`](../../NOTICE.md).)

**What was done.** `ps2-rt` defines the four routines itself, each as the one hardware
instruction (from [`crates/ps2-rt/src/float.rs`](../../crates/ps2-rt/src/float.rs)):

```rust
fpu_op!(add, __addsf3, "add.s");
fpu_op!(sub, __subsf3, "sub.s");
fpu_op!(mul, __mulsf3, "mul.s");
fpu_op!(div, __divsf3, "div.s");
```

A call still costs several times the instruction it wraps, so after linking,
[`tools/r5900-fixup.py`](../../tools/r5900-fixup.py) replaces each call by the
instruction itself:

```text
jal  __mulsf3                         <the instruction after the call>
<the instruction after the call>  ->  mul.s $f0, $f12, $f13
```

It leaves a call alone where that would be unsafe: where some branch lands on it, or
where taking the call out would make a loop short enough to meet the hardware fault
above.

The result is the same arithmetic as C built by the PS2's own GCC. The price is that
`f32` results can differ from a PC's in the last bit, and that overflow and division by
zero hold at the largest number instead of giving infinity
([Three platforms](../PLATFORMS.md#what-is-not-the-same-and-cannot-be-promised)).

### Float compares that crash

**The problem.** The FPU has only four compare instructions (`c.f`, `c.eq`, `c.lt`,
`c.le`). Standard MIPS has more: "unordered" variants such as `c.ult` ("less than, or
either is NaN"). LLVM emits those, and on the console they crash.

**What was done.** Since the PS2 has no NaN, "unordered" can never be true, and each
unordered compare means exactly the same as its ordered twin. The fix-up script rewrites
each one in place. The [roadmap](../ROADMAP.md#tools-and-finish) has dropping the script as a
goal, once Rust ships an LLVM with the R5900's float-compare fixes.

### Instructions that must not be there

The same script then checks every instruction in the program and **fails the build** if
it finds one the R5900 lacks: double-precision float maths, 64-bit multiply and divide
(`dmult`, `ddiv`, ...), and the `ll`/`sc` pair used for atomics. A mistake there shows
up as a build error on the computer instead of a crash on the console.

### And two smaller ones

- **Square root** has a different encoding on the PS2 than on standard MIPS, so the
  runtime writes the instruction as a raw number: `.word 0x460C0004`, which is
  `sqrt.s $f0, $f12`.
- **`f64`** has no hardware at all. It works, in slow software. Games use `f32`, and
  `ps2_rt::float::{sin, cos, atan2}` for trigonometry, since the usual maths library
  works those out in `f64` (added in 0.8.0 for Pebble Rally).

The console's vector unit VU0 follows the same rules as the FPU, so the two can give
exactly the same results, but only if they do the same operations in the same order,
and even multiply each pair the same way round: on the PS2, `a × b` and `b × a` can
differ in the last bit. [Why the same sum can come out different](../vu0.md#why-the-same-sum-can-come-out-different)
explains it with small examples, and what the console showed.

## 6. Atomics on a CPU without them

**The problem.** An *atomic* operation is one that cannot be cut in half by an
interrupt or another core: "add one to this counter" as a single step. Bevy and the
crates under it use them (for shared counters and reference counts, for example). Most
CPUs build them on a pair of instructions, `ll` and `sc`. The R5900 does not have them.

**What was tried.** First, a target with no atomics at all (`max-atomic-width` unset).
That broke in version 0.3.0, when Bevy came in: some of its dependencies need the
atomic types to *exist*, even if they only read and write them.

**What was done.** Atomics are split in two halves:

- **Reading and writing** an atomic of up to 32 bits: on one core, an aligned read or
  write is already a single instruction that cannot be interrupted half-way. The
  target declares these (`"max-atomic-width": 32`), and the runtime defines the routines
  the compiler calls for them as plain reads and writes.
- **Read-modify-write** (`fetch_add`, `compare_exchange`): the target says there are
  none (`"atomic-cas": false`). Crates that need them get them from
  [`portable-atomic`](https://crates.io/crates/portable-atomic), which asks a
  **critical section** to make the operation uninterruptible. The runtime's critical
  section turns interrupts off for those few instructions, which on one core is enough
  (from [`crates/ps2-rt/src/atomics.rs`](../../crates/ps2-rt/src/atomics.rs)):

```rust
struct InterruptsOff;
set_impl!(InterruptsOff);

unsafe impl Impl for InterruptsOff {
    /// Returns whether interrupts were on, so nested sections restore correctly.
    unsafe fn acquire() -> RawRestoreState {
        unsafe { DIntr() != 0 }
    }
    unsafe fn release(were_enabled: RawRestoreState) {
        if were_enabled {
            unsafe { EIntr() };
        }
    }
}
```

`DIntr` and `EIntr` are PS2SDK's kernel calls for "interrupts off" and "on". One more
setting goes with this: builds pass `--cfg crossbeam_no_atomic`, which the crossbeam
crates (used under Bevy) need on a target without native atomics.

## 7. Living with the console's kernel

Two things went wrong on the console that no compiler could have caught. They are good
examples of why every milestone ends with a run on a real console.

- **A game that could not be stopped** (0.2.0). The console is started over the network
  by *ps2link*, a small program that stays in memory so the development machine can
  reset the console. The first drawing loop waited for the TV by asking a register again
  and again. That kept the CPU so busy that ps2link never ran, and the console could
  only be reset by hand. The fix: wait on a semaphore that the vertical-blank interrupt
  signals, so the CPU sleeps while it waits.
- **The same, by priority** (0.8.0). A program starts at thread priority 1, the most
  urgent; ps2link's thread has 20. A program that looped without sleeping starved it
  again. Programs now move themselves to priority 64 at start-up, and
  `examples/spin`, which hangs on purpose, proves on a console that a stuck program
  can always be reset over the network.

## What this chapter gives the next one

At the end of 0.1.0: Rust code runs on the console with a heap, formatting, hardware
floats, atomics, a panic screen and a pass/fail line for tests. That is everything Bevy
asks of a platform. The [next chapter](bevy-on-the-console.md) puts Bevy on top of it.
