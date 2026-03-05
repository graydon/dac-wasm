# STATUS — WebAssembly MVP Interpreter

## Current State (as of iteration 44)

**533 differential tests pass across 44 iterations.** All binary decoding, runtime, module instantiation, execution of all ~172 MVP instructions, and the full WAT pipeline (lex → parse types → parse instructions → parse module → execute) are complete, including `call_indirect (type N)` syntax (iter 43) and WAT folded s-expressions (iter 44). The folded form `(i32.add (i32.const 1) (i32.const 2))` is now fully supported, along with folded `block`, `loop`, `if/then/else`, mixed flat+folded, and folded init expressions. The biggest remaining gap is name resolution (`$name` → index). Secondary gaps: `exec.rs` still over target (452–494 lines).

## Project Structure

- **w1, w2, w3**: Three independent Rust crate implementations of the same wasm MVP interpreter
- **tests**: Differential test crate that compares outputs across all three implementations
- **spec/**: Reference spec documents

### Crate Sizes

| Crate | Files | Lines |
|-------|-------|-------|
| w1 | 47 | 5,865 |
| w2 | 46 | 5,950 |
| w3 | 48 | 6,001 |
| tests | 54 | 10,452 |
| **Total** | **195** | **28,268** |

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
| 43 | `call_indirect (type N)` syntax in all 3 instruction parsers | 521 |
| 44 | WAT folded s-expressions + folded init expressions | 533 |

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

### WAT Text Format
- [x] Lexer, type parser, instruction parser, module parser
- [x] WAT→execution bridge (parsed_instructions flow)
- [x] call_indirect end-to-end tested (iter 42)
- [x] `call_indirect (type N)` syntax (iter 43)
- [x] **Folded s-expressions** — e.g. `(i32.add (i32.const 1) (i32.const 2))` (iter 44)
- [x] **Folded init expressions** — e.g. `(global (mut i32) (i32.const 0))` (iter 44)
- [x] Start function parsing (`(start N)` in module parser, tested in parse tests)
- [ ] **Named identifiers** (`$name` references → numeric indices) — NOT supported (indices only)
- [ ] **Start function WAT execution test** — parsing works but no end-to-end run_start test via WAT

### Multi-value Returns
- Not an MVP-1.0 requirement (post-MVP extension); runtime already handles N-ary results via `Vec<Value>` / `return_arity`, so structural support exists if needed later.

### Validation (NOT STARTED)
- [ ] Single-pass type checking of instruction sequences

## Gap Analysis

| Gap | Impact | Effort | Notes |
|-----|--------|--------|-------|
| Name resolution (`$name` → index) | **High** — biggest WAT usability gap; module parser already skips `$id` tokens but discards them | Medium — add a name map per namespace (func/type/local/global/memory/table) during parse, resolve references in a second pass or inline | Touches `wat_parse_module.rs`, `wat_parse_fields.rs`, `wat_parse_instr.rs` |
| exec.rs refactor | **Low** (hygiene) — 452–494 lines, over 400-line target | Small — extract `call_function()` + stack helpers → `exec_call.rs` | Deferred twice; no behavior change |
| WAT start-function execution test | **Low** — parsing already works, just missing e2e coverage | Tiny — one test in `test_wat_exec.rs` | |
| More WAT stress tests | **Low-Medium** — current 39 WAT exec tests cover basics + folded but miss nested blocks, multi-function interplay, complex globals | Small per test | |
| Validation / type-checking | **Low priority** — out of scope for functional completeness | Large | Not needed for correct execution of valid modules |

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
| w3/src/instruction.rs | 522 | Instruction enum + parse — inherently large |
| w2/src/instruction.rs | 511 | Same |
| w2/src/opcode.rs | 404 | Opcode constant table |
| w1/src/opcode.rs | 401 | Same |
| w3/src/opcode.rs | 400 | Same |

### Borderline (>250 lines, monitor)
| File | Lines |
|------|-------|
| w3/src/exec_control.rs | 307 |
| w2/src/exec_control.rs | 295 |
| w2/src/vm_link.rs | 285 |
| w1/src/wat_parse_fields.rs | 280 |
| w1/src/vm_link.rs | 280 |
| w1/src/exec_control.rs | 279 |
| w1/src/wat_parse_instr.rs | 260 |
| w3/src/wat_parse_fields.rs | 258 |

## Next Task: iter 45 — survey needed

Run survey to determine highest-value next task. Top candidates:
- **Name resolution** (`$name` → index) — biggest remaining WAT usability gap
- **exec.rs refactor** — still over target at 452-494 lines
- **WAT start-function execution test** — tiny gap
- **More stress tests** — improve coverage

