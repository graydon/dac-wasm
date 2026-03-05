# STATUS — WebAssembly MVP Interpreter

## Current State (as of iteration 42)

**520 differential tests pass across 42 iterations.** All binary decoding, runtime, module instantiation, execution of all ~172 MVP instructions, and the full WAT pipeline (lex → parse types → parse instructions → parse module → execute) are complete. WAT call_indirect is tested end-to-end (iter 42: basic dispatch, OOB, recursive fib). The weakest areas are: (1) `exec.rs` at 452–494 lines still needs splitting, (2) WAT only supports flat instruction syntax — no folded s-expressions, no `(type N)` syntax for `call_indirect`, (3) validation/type-checking not started.

## Project Structure

- **w1, w2, w3**: Three independent Rust crate implementations of the same wasm MVP interpreter
- **tests**: Differential test crate that compares outputs across all three implementations
- **spec/**: Reference spec documents

### Crate Sizes

| Crate | Files | Lines |
|-------|-------|-------|
| w1 | 47 | 5,851 |
| w2 | 46 | 5,943 |
| w3 | 48 | 5,990 |
| tests | 54 | 10,439 |
| **Total** | **195** | **28,223** |

### Completed Iterations

| Iter | Description | Tests |
|------|-------------|-------|
| 1 | Core types: ValueType, Value, BlockType, FuncType, Limits, etc. | 28 |
| 2 | LEB128, module header, DecodeError | 66 |
| 3 | Section parsing with ordering validation | 76 |
| 4 | Type section decoder | 87 |
| 5 | Function + Import section decoders | 104 |
| 6 | Table, Memory, Export, Start decoders | 126 |
| 7 | Init expression + Global section decoders | 154 |
| 8 | Element + Data section decoders | 166 |
| 9 | Code section decoder | 176 |
| 10 | Module struct + decode_module() | 187 |
| 11 | Instruction enum (~172 variants) + parser | 203 |
| 12 | Trap enum + Memory struct | 223 |
| 13 | Table struct | 234 |
| 14 | GlobalInstance struct | 247 |
| 15 | Store, FuncInstance, ModuleInstance | 274 |
| 16 | Module instantiation | 283 |
| 17 | Execution skeleton (Vm, Frame, invoke, dispatch) | 298 |
| 18 | i32 arithmetic/comparison (29 ops) | 310 |
| 19 | i64 arithmetic/comparison (29 ops) | 322 |
| 20 | f32 arithmetic/comparison (20 ops) | 331 |
| 21 | f64 arithmetic/comparison (20 ops) | 340 |
| 22 | Conversion/reinterpret ops (25 ops) | 349 |
| 23 | Memory load/store (25 ops) | 361 |
| 24 | Control flow: Block/Loop/If/Else/End + Br/BrIf | 373 |
| 25 | Call/CallIndirect/BrTable | 383 |
| 26 | Call stack depth limit + run_start() | 386 |
| 27 | Function import resolution | 390 |
| 28 | Refactor: extract exec_control.rs | 390 |
| 29 | Memory/table/global import resolution | 395 |
| 30 | Host function calls | 399 |
| 31 | Multi-module linking (add_module) | 403 |
| 32 | Fuzz tests: i32/i64 | 408 |
| 33 | Fuzz tests: f32/f64 NaN edge cases | 417 |
| 34 | Fuzz tests: memory growth | 423 |
| 35 | WAT lexer/tokenizer | 439 |
| 36 | WAT type parser | 451 |
| 37 | WAT instruction parser | 469 |
| 38 | WAT module parser | 493 |
| 39 | Refactor: extract vm_link.rs, vm_dispatch.rs | 493 |
| 40 | WAT→execution bridge (10 end-to-end tests) | 503 |
| 41 | Extended WAT exec tests (select, drop, br_table, memory, conversions, traps) | 515 |
| 42 | WAT call_indirect tests (dispatch table, OOB, recursive fib) | 520 |

### Module Structure per Crate (w1/w2/w3)

Each crate has 46–48 source files in `src/`:
- **Types & values**: `types.rs`, `values.rs`, `opcode.rs`
- **Binary reader**: `binary.rs`, `error.rs`
- **Header & sections**: `module_header.rs`, `sections.rs`
- **Section decoders** (12): `decode_type.rs`, `decode_import.rs`, `decode_function.rs`, `decode_table.rs`, `decode_memory.rs`, `decode_global.rs`, `decode_export.rs`, `decode_start.rs`, `decode_element.rs`, `decode_code.rs`, `decode_data.rs`, `decode_init_expr.rs`
- **Instruction parsing**: `instruction.rs`
- **Module integration**: `module.rs`
- **Runtime data structures**: `trap.rs`, `memory.rs`, `table.rs`, `global.rs`
- **Runtime store & instances**: `store.rs`, `func_instance.rs`, `module_instance.rs`
- **Instantiation**: `instantiate.rs`
- **Execution engine**: `exec.rs`, `exec_control.rs`, `exec_i32.rs`, `exec_i64.rs`, `exec_f32.rs`, `exec_f64.rs`, `exec_conv.rs`, `exec_mem.rs`
- **VM linking/dispatch**: `vm_link.rs` (all crates), `vm_dispatch.rs` (w3 only)
- **WAT lexer**: `wat_lexer.rs` + helpers (w1: `wat_lex_impl.rs`, w2: `wat_lex_helpers.rs`, w3: `wat_lex_num.rs` + `wat_lex_str.rs`)
- **WAT parser**: `wat_parse_types.rs`, `wat_parse_instr.rs`, `wat_parse_instr_num.rs`, `wat_parse_module.rs`, `wat_parse_fields.rs`
- **Import values** (w1 only): `import_value.rs`
- **Entry point**: `lib.rs`

## Full MVP Scope Checklist

### Decoding Layer (COMPLETE)
- [x] Core types, LEB128, module header, section parsing, all 11 decoders, Module, Instruction enum

### Runtime + Instantiation (COMPLETE)
- [x] Trap, Memory, Table, GlobalInstance, Store, FuncInstance, ModuleInstance
- [x] instantiate() with data/element segment init

### Execution Engine (COMPLETE)
- [x] All ~172 MVP instructions dispatched
- [x] Control flow, calls, call_indirect, br_table
- [x] Call stack depth limit, start function invocation
- [x] Function/memory/table/global import resolution
- [x] Host function calls, multi-module linking

### WAT Text Format (COMPLETE — flat syntax only)
- [x] Lexer, type parser, instruction parser, module parser
- [x] WAT→execution bridge (parsed_instructions flow)
- [x] call_indirect end-to-end tested (iter 42)
- [ ] **Folded s-expressions** — e.g. `(i32.add (i32.const 1) (i32.const 2))` — NOT supported
- [ ] **`call_indirect (type N)` syntax** — currently only `call_indirect N` (bare index)
- [ ] **Named identifiers** ($name references) — NOT supported (indices only)

### Validation (NOT STARTED)
- [ ] Single-pass type checking of instruction sequences

## Files Over Target

### Must refactor (>400 lines, not declarative)
| File | Lines | Action |
|------|-------|--------|
| w1/src/exec.rs | 452 | Extract `call_function()` + stack helpers → `exec_call.rs` |
| w2/src/exec.rs | 494 | Same |
| w3/src/exec.rs | 494 | Same |

### Acceptable (declarative enums/tables)
| File | Lines | Reason |
|------|-------|--------|
| w3/src/instruction.rs | ~522 | Instruction enum + parse — inherently large |
| w2/src/instruction.rs | ~511 | Same |
| w1/src/opcode.rs | ~401 | Opcode constant table |
| w2/src/opcode.rs | ~404 | Same |
| w3/src/opcode.rs | ~400 | Same |

### Borderline (>250 lines, monitor)
| File | Lines |
|------|-------|
| w3/src/exec_control.rs | 307 |
| w2/src/exec_control.rs | 295 |
| w2/src/vm_link.rs | 285 |
| w1/src/wat_parse_fields.rs | 280 |
| w1/src/vm_link.rs | 280 |
| w1/src/exec_control.rs | 279 |
| w3/src/wat_parse_fields.rs | 258 |

## Next Task: iter 43 — Refactor exec.rs → extract exec_call.rs

**Rationale:** `exec.rs` has been over the 400-line target since iter 39, now at 452–494 lines across all 3 crates. Two prior refactors (iter 28: exec_control.rs, iter 39: vm_link.rs) reduced it but it grew back. The `call_function()` method plus associated stack/frame helpers are a natural extraction boundary — they form a self-contained calling-convention unit separate from the instruction dispatch loop.

**Scope:** Pure structural refactor. Extract `call_function()` and any helper methods it depends on (stack push/pop helpers, host-func dispatch) into `exec_call.rs` in all 3 crates. Zero behavior change, zero new tests. Target: `exec.rs` under 350 lines after extraction.

**Files to touch:**
- `w1/src/exec.rs` (452 → ~330)
- `w2/src/exec.rs` (494 → ~350)
- `w3/src/exec.rs` (494 → ~350)
- `w1/src/exec_call.rs` (NEW, ~120)
- `w2/src/exec_call.rs` (NEW, ~140)
- `w3/src/exec_call.rs` (NEW, ~140)
- `w1/src/lib.rs`, `w2/src/lib.rs`, `w3/src/lib.rs` (add `mod exec_call;`)

