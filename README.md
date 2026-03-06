# Differential Auto-Correction (DAC)

This is another experiment in LLM agent-based coding that explores a
technique I think is worth sharing.

## Background (skip if you are impatient)

Like many people, I'm seeing agents increasingly able to write code
that "mostly works" and has "mostly the right shape", but that still
contains a fairly regular supply of bugs. Often these bugs are small
and subtle and easily overlooked. The kind of mistakes it's hard to
catch in code review, that we trust expert colleagues using human
brains with a lifetime of good coding habits not to make, and that we
_wish_ agents with their statistical prediction networks wouldn't
make. But that they keep making.

Of course there's a lot of conversation about grounding agent output
in
[testing](https://simonwillison.net/guides/agentic-engineering-patterns/red-green-tdd/)
and specifications, and I'm not here to argue against that. I think
that works fairly well and helps a lot! But there are always going to
be gaps in specifications and tests, and developing a large
high-quality test suite is expensive, unless you have the agent write
the tests. And if you do that, then you're sort of back in a similar
situation where you don't _really_ know if the tests cover enough
territory or contain equally glaring mistakes and omissions.

This quandary reminded me of something that happened to me in recent
years: I learned about [differential
fuzzing](https://en.wikipedia.org/wiki/Differential_testing). I
had known about normal fuzzing for a long time, but differential
fuzzing is quite different. Whereas with normal fuzzing you have to
define some kind of invariants or correctness criteria for the system
(which the fuzzer checks against), in differential fuzzing you take
two or more implementations of the program -- or alternatively two
different inputs that you think are equivalent under some interesting
equivalence relation -- and just run them both and compare the
results.

What's cool about this as a bug-finding technique is you don't have to
know which one is correct and which one is incorrect for it to be
valuable to know when they differ. The fuzzer flags every time it
finds one that differs. And this almost always indicates that one of
the two cases is a bug. Of course it's still up to human (or
higher-level machine-simulated-intelligence) judgment to decide what
the bug is, but this is a simple and effective way of finding
bugs. And it's often more powerful than normal fuzzing because you
don't have to think about what correctness means up front at all, or
write down every single invariant or correctness check you might want
to perform. You just have to think about equivalence relations in
input, or have two separate implementations of your program sitting
around.

Of course, people often don't have two copies of their program sitting
around, or any obvious equivalence relations that they can define over
multiple inputs. So differential fuzzing only sometimes works.

But I got to thinking: If writing programs via agent is cheap, then
why don't I just have it write multiple copies of the same program and
compare their outputs? Or even randomly compare them -- differentially
fuzz them? This won't necessarily tell the agent which program is
correct, but it will give the agent a signal that it missed something
in one of its implementations and it should go back and figure out why
they differ.  And in fact, if I have it write three copies, then it
can even do something similar to [triple modular
redundancy](https://en.wikipedia.org/wiki/Triple_modular_redundancy)
or [N-version
programming](https://en.wikipedia.org/wiki/N-version_programming)
and assume that a 2/3 majority vote represents a signal about which
one is correct as well.

## Experiment

Over the last day and a half I gave Opus the task of writing
a Wasm interpreter from specs. This isn't an especially hard task
for it -- it could probably "one-shot it" and the specs are very
detailed -- but that wasn't the point.

I also asked it to write that interpreter in triplicate, and to write
tests that didn't just check functionality but _compare_ functionality
between implementations. Any difference was a new place I wanted it to
look to see if it had made a mistake. A 2/3 disagreement was to be a
signal that the 2 were right and it should fix the other. A 3-way
disagreement meant "roll back to previous commit and try again".

I was curious if this sort of control loop -- which I'm calling
**differential auto-correction (DAC)** -- might actually help. Could
it find bugs in its work that would otherwise have slipped through a
"one-shot" implementation?

## Results

I think broadly speaking the answer is .. maybe-yes?

I mean okay, here are some caveats:

  - It's possible that another technique would have provoked Opus to
    just eyeball all these bugs too. Maybe I could have just asked it
    "hey find bugs in the stuff you just wrote"; that often also seems
    to work.
  - I have no idea if this implements Wasm and it's only run for 2 days.
  - I gave it [a bunch of constraints](PLAN.md) that probably pollute the experiment.
  - I just noticed I had it write tests after code not before (doh!)
  - I didn't tell it to aim for runtime efficiency or anything.
  - Opus independently decided not to write a validator.
  - Pretty sure it crashes on any error.
  - Probably also eats your laundry.

But ALL THAT ASIDE: if I read through the edit sequence I see some
interesting evidence of the pattern I was hoping to see: small
point-fixes to things that were _superficially_ ok-looking, but in fact
subtly wrong. Perhaps this will lead some of you to incorporate this
technique into your own work?

Naturally, I had Opus write up the evidence, but my laziness did not
prevent me from browsing through it and forming an opinion. But here
is what it thinks it found, you may judge for yourself:

-- snip --

# Differential Testing Bug Discoveries

This report catalogs commits where running identical tests against all three wasm
interpreter implementations (w1, w2, w3) revealed divergences that led to bug
fixes. The repository contains 104 development iterations; 15 of them required
corrections to one or more implementations after differential testing exposed a
discrepancy.

## Behavioral Bug Fixes

These commits fixed genuine logic errors where an implementation produced
incorrect results, decoded binary incorrectly, or crashed in the wrong
circumstances.

| # | Iter | Commit | Impl | Bug → Fix |
|---|------|--------|------|-----------|
| 1 | 5 | [c32dc57](https://github.com/graydon/dac-wasm/commit/c32dc578801a7593a0838d0fc12615ad66b6aef0) | w2 | **Import kind byte decoded as LEB128 instead of raw byte.** w2 used `read_varuint7()` (multi-byte LEB128) for the external-kind discriminator in import entries; changed to `read_byte()`. |
| 2 | 6 | [2d557cb](https://github.com/graydon/dac-wasm/commit/2d557cb8c00d38ce4a51e54833fd531b01b89335) | w2 | **Limits flag decoded with wrong width.** w2 read the has-max flag in `decode_limits` as `read_varuint7()` (7-bit) instead of `read_varuint1()` (1-bit boolean); changed to `read_varuint1()`. |
| 3 | 11 | [5cefe0b](https://github.com/graydon/dac-wasm/commit/5cefe0bca76e20359b2e74e1a6964626f0d7922f) | w3 | **Reserved bytes accepted non-zero values.** w3 used `read_varuint1()` for the reserved byte in `call_indirect`/`memory.size`/`memory.grow`, silently accepting non-zero values; changed to `read_byte()` with an explicit `== 0x00` check. |
| 4 | 16 | [f78dddf](https://github.com/graydon/dac-wasm/commit/f78dddf71046a6ec7a6bd948585ca30bbf89d4f0) | w3 | **Incorrect function instance fields during instantiation.** w3 set `module_idx: 0` for all functions and redundantly re-parsed code bytes instead of using the function body index; fixed to `module_idx: i as u32` and `code: Vec::new()`. |
| 5 | 30 | [ac17cd8](https://github.com/graydon/dac-wasm/commit/ac17cd812430f050b217378ff773417d15c26711) | w3 | **Host function arguments popped from the stack twice.** w3 host-call dispatch redundantly popped arguments that the caller had already popped and passed in as `args`; removed the duplicate pop loop. |
| 6 | 31 | [709147a](https://github.com/graydon/dac-wasm/commit/709147a0fc105b2e4b56a37588b67b1262ed1b9d) | w3 | **`call_indirect` resolved type index against the wrong module.** In cross-module calls, w3 looked up the type index in the *calling* module instead of the *target function's owning* module; fixed to resolve `target_mod_idx` from `FuncInstance::Local { module_idx }`. |
| 7 | 52 | [8be1485](https://github.com/graydon/dac-wasm/commit/8be14852900f1d952eeabd3feb55b2895f78ca32) | w2 | **WAT data segment parser failed on doubly-nested offset expressions.** w2 `parse_init_expr` did not handle `(offset (i32.const 0))` with inner folded parentheses; added detection and consumption of the extra `)`. |
| 8 | 57 | [93a94e4](https://github.com/graydon/dac-wasm/commit/93a94e47dcaddb574daec4f4d262bde441f9a5dd) | w3 | **WAT export/start used numeric-only index parsing.** w3 used `read_u32` for export and start function indices, failing when a `$name` identifier was used; added `resolve_or_read_u32` helper to resolve named references. |
| 9 | 35 | [b54dda4](https://github.com/graydon/dac-wasm/commit/b54dda4f6e016d418eb34e0f1e4b0bff7ebf51c5) | w2, w3 | **WAT lexer mishandled identifiers and float literals.** w2 stripped the `$` prefix from identifier tokens; w2 and w3 classified `inf`/`nan`/`nan:0x...` as `Keyword` instead of `Number`; fixed both. |
| 10 | 37 | [b2ee25a](https://github.com/graydon/dac-wasm/commit/b2ee25a0c5aa3cc676afbbcc94219f9f970c8342) | w2, w3 | **WAT block types and memory alignments parsed incorrectly.** w2 and w3 `parse_block_type` matched bare `i32` keywords instead of `(result i32)` syntax, and their memory instruction natural alignments used byte counts (1/2/4/8) instead of the required log₂ encoding (0/1/2/3); both corrected. |

## Error Message Harmonizations

These commits fixed divergences in error message strings or error variant
choices. While not behavioral bugs, differential testing caught these
inconsistencies between the three implementations.

| # | Iter | Commit | Impl | Bug → Fix |
|---|------|--------|------|-----------|
| 11 | 5 | [c32dc57](https://github.com/graydon/dac-wasm/commit/c32dc578801a7593a0838d0fc12615ad66b6aef0) | w1 | **Error format string for invalid external kind diverged.** w1 used `"invalid external_kind: 0x{:02x}"` while w2 used `"invalid external kind: {}"`; harmonized w1 to match. |
| 12 | 6 | [2d557cb](https://github.com/graydon/dac-wasm/commit/2d557cb8c00d38ce4a51e54833fd531b01b89335) | w2, w3 | **Invalid table element type produced different error variants.** w2 had a different error format string, and w3 used `DecodeError::InvalidValueType` instead of `DecodeError::Other`; both harmonized. |
| 13 | 7 | [bcb68bf](https://github.com/graydon/dac-wasm/commit/bcb68bf56c8f682d7af6d4995faa43593639d778) | w2 | **Init expression end-byte error message diverged.** w2 said `"expected 0x0B end byte in init expression"` while w1/w3 said `"expected end (0x0B) after init expression"`; w2 changed to match. |
| 14 | 9 | [08ab7f8](https://github.com/graydon/dac-wasm/commit/08ab7f86bc7b4cebbb2880886d1a428d30ee70a5) | w3 | **Function body end-opcode error message diverged.** w3 said `"function body must end with 0x0B (end)"` while w1/w2 said `"...0x0B (end opcode)"`; w3 changed to match. |
| 15 | 12 | [d211f0a](https://github.com/graydon/dac-wasm/commit/d211f0a3640413889499c5ad7ba971be38fdb4ea) | w3 | **Trap display strings diverged.** w3 used `"unreachable instruction hit"` and `"memory access out of bounds"` while w1/w2 used `"unreachable instruction executed"` and `"out of bounds memory access"`; w3 changed to match. |
| 16 | 27 | [bbc0f86](https://github.com/graydon/dac-wasm/commit/bbc0f8685ae48181287a8ae5804feb2199e53d45) | w1 | **Import error message diverged.** w1 said `"not enough import values provided"` while w2/w3 said `"not enough import values for function imports"`; w1 changed to match. |
| 17 | 29 | [4aab1e8](https://github.com/graydon/dac-wasm/commit/4aab1e853d45aef2ce36a1a24d466f44809d8383) | w1, w3 | **Import kind mismatch error included inconsistent context.** w1 appended `"at index {i}"` and w3 appended `"for {module}.{field}"` while w2 used plain `"import kind mismatch"`; w1 and w3 harmonized to match w2. |

## Summary

Across 104 development iterations, differential testing caught **17 divergences** in 15 commits:

- **10 behavioral bugs** — incorrect decoding, wrong module resolution, double stack pops, incorrect alignments, missing parser support
- **7 error message inconsistencies** — different wording or error variants for the same failure condition

By implementation:
- **w3** was corrected most often (10 fixes across 9 commits)
- **w2** required 7 fixes across 6 commits
- **w1** required 4 fixes across 4 commits (all error-message harmonizations)
