# STATUS — WebAssembly MVP Interpreter

## Current State (as of iteration 58)

**620 differential tests pass across 58 iterations.** All binary decoding, runtime, module instantiation, execution of all ~172 MVP instructions, and the full WAT pipeline (lex → parse types → parse instructions → parse module → execute) are complete. The interpreter is functionally complete for the WebAssembly MVP. Recent work (iters 50–58) focused on file splitting, WAT feature coverage (data/element segments, trunc boundaries, comments/hex, inline imports, inline exports, integration tests, named exports, cross-module linking). Remaining work: a second round of file splitting (14 non-declarative files still over 200 lines), optional validation, and minor cleanup.

## Project Structure

- **w1, w2, w3**: Three independent Rust crate implementations of the same wasm MVP interpreter
- **tests**: Differential test crate that compares outputs across all three implementations
- **spec/**: Reference spec documents

### Crate Sizes

| Crate | Files | Lines |
|-------|-------|-------|
| w1 | 53 | 6,454 |
| w2 | 53 | 6,707 |
| w3 | 58 | 6,684 |
| tests | 67 | 12,397 |
| **Total** | **231** | **32,242** |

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
| 45 | WAT name resolution ($name → index) | 541 |
| 46 | Refactor: extract exec_call.rs from exec.rs | 541 |
| 47 | WAT stress tests + start-function e2e | 553 |
| 48 | WAT label names for br/br_if/br_table | 561 |
| 49 | WAT inline export abbreviations | 569 |
| 50 | File splitting refactor — first pass, non-declarative files under ~200 lines | 569 |
| 51 | Trunc float→int boundary tests | 577 |
| 52 | WAT data segment e2e tests + fix w2 parse_init_expr | 583 |
| 53 | WAT element segment e2e tests | 589 |
| 54 | WAT comments and hex literal round-trip tests | 597 |
| 55 | WAT inline import abbreviations in all 3 crates + tests | 605 |
| 56 | WAT integration tests — bubblesort, strlen, accumulator, memcpy | 609 |
| 57 | Named export/start tests + fix w3 export/start resolution | 615 |
| 58 | WAT cross-module linking tests | 620 |

### Module Structure per Crate (w1/w2/w3)

Each crate has 53–58 source files in `src/`:
- **Types & values**: `types.rs`, `values.rs`, `opcode.rs`
- **Binary reader**: `binary.rs`, `error.rs`
- **Header & sections**: `module_header.rs`, `sections.rs`
- **Section decoders** (12): `decode_type.rs`, `decode_import.rs`, `decode_function.rs`, `decode_table.rs`, `decode_memory.rs`, `decode_global.rs`, `decode_export.rs`, `decode_start.rs`, `decode_element.rs`, `decode_code.rs`, `decode_data.rs`, `decode_init_expr.rs`
- **Instruction parsing**: `instruction.rs`
- **Module integration**: `module.rs`
- **Runtime data structures**: `trap.rs`, `memory.rs`, `table.rs`, `global.rs`
- **Runtime store & instances**: `store.rs`, `func_instance.rs`, `module_instance.rs`
- **Instantiation**: `instantiate.rs`
- **Execution engine**: `exec.rs`, `exec_call.rs`, `exec_control.rs`, `exec_i32.rs`, `exec_i64.rs`, `exec_f32.rs`, `exec_f64.rs`, `exec_conv.rs`, `exec_mem.rs`, plus crate-specific extras (`exec_dispatch.rs`, `exec_branch.rs`, `exec_global.rs`, `exec_local.rs`, `exec_misc.rs`, `exec_numeric.rs`)
- **VM linking/dispatch**: `vm_link.rs` (all crates), `vm_dispatch.rs` (w3 only)
- **WAT lexer**: `wat_lexer.rs` + helpers (w1: `wat_lex_impl.rs`, w2: `wat_lex_helpers.rs`, w3: `wat_lex_num.rs` + `wat_lex_str.rs`)
- **WAT parser**: `wat_parse_types.rs`, `wat_parse_instr.rs`, `wat_parse_instr_num.rs`, `wat_parse_instr_aux.rs`, `wat_parse_module.rs`, `wat_parse_fields.rs`, `wat_parse_fields_aux.rs`, `wat_parse_fold.rs`
- **WAT names**: `wat_names.rs`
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

### WAT Text Format (COMPLETE)
- [x] Lexer, type parser, instruction parser, module parser
- [x] WAT→execution bridge (parsed_instructions flow)
- [x] call_indirect end-to-end tested (iter 42)
- [x] `call_indirect (type N)` syntax (iter 43)
- [x] **Folded s-expressions** — e.g. `(i32.add (i32.const 1) (i32.const 2))` (iter 44)
- [x] **Folded init expressions** — e.g. `(global (mut i32) (i32.const 0))` (iter 44)
- [x] Start function parsing (`(start N)` in module parser, tested in parse tests)
- [x] **Named identifiers** (`$name` → numeric indices) — iter 45
- [x] **Label names** (`br $label`, `br_if $label`, `br_table $label`) — iter 48
- [x] **Inline exports** (`(func (export "name") ...)` for func/memory/table/global) — iter 49
- [x] **Inline imports** (`(func (import "mod" "name") ...)`) — iter 55
- [x] **Start function WAT execution test** — iter 47
- [x] **Data segments** via WAT — iter 52
- [x] **Element segments** via WAT — iter 53
- [x] **Comments and hex literals** — iter 54
- [x] **Integration tests** (bubblesort, strlen, accumulator, memcpy) — iter 56
- [x] **Named exports + start resolution** — iter 57
- [x] **Cross-module linking** via WAT — iter 58

### Multi-value Returns
- Not an MVP-1.0 requirement (post-MVP extension); runtime already handles N-ary results via `Vec<Value>` / `return_arity`, so structural support exists if needed later.

### Validation (NOT STARTED)
- [ ] Single-pass type checking of instruction sequences

## Gap Analysis

| Gap | Impact | Effort | Notes |
|-----|--------|--------|-------|
| File splitting (14 non-declarative files >200 lines) | **High** — PLAN.md requires ~200 lines per module | Medium | Refactor only, no new logic |
| Validation / type-checking | **Low priority** — out of scope for functional completeness | Large | Not needed for correct execution of valid modules |
| WAT multi-result blocks | **Low** — post-MVP extension | Medium | Runtime already supports N-ary results |

## Files Over Target (as of iteration 58)

### Must refactor (>300 lines, not declarative)
| File | Lines | Action |
|------|-------|--------|
| w1/src/wat_parse_module.rs | 354 | Split — extract module-field helpers |
| w2/src/wat_parse_fields.rs | 306 | Split — extract field parsing helpers |

### Acceptable (declarative enums/tables)
| File | Lines | Reason |
|------|-------|--------|
| w3/src/instruction.rs | 522 | Instruction enum + parse — inherently large |
| w2/src/instruction.rs | 511 | Same |
| w2/src/opcode.rs | 404 | Opcode constant table |
| w1/src/opcode.rs | 401 | Same |
| w3/src/opcode.rs | 400 | Same |
| w1/src/instruction.rs | 391 | Same |

### Over 200 lines (non-declarative, need splitting)
| File | Lines |
|------|-------|
| w1/src/wat_parse_module.rs | 354 |
| w2/src/wat_parse_fields.rs | 306 |
| w2/src/exec_control.rs | 295 |
| w2/src/vm_link.rs | 285 |
| w1/src/vm_link.rs | 280 |
| w1/src/exec_control.rs | 279 |
| w3/src/wat_parse_module.rs | 270 |
| w2/src/wat_lex_helpers.rs | 246 |
| w2/src/wat_parse_instr.rs | 245 |
| w2/src/exec_i32.rs | 244 |
| w1/src/wat_lex_impl.rs | 241 |
| w3/src/exec_i32.rs | 216 |
| w3/src/exec_mem.rs | 209 |
| w3/src/exec_i64.rs | 203 |

## Next Task: iter 59 — Second file-splitting pass

Split all 14 non-declarative files over 200 lines to bring them under the 200-line target.

