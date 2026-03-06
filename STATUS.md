# STATUS — WebAssembly MVP Interpreter

## Current State (as of iteration 82)

**792 differential tests pass across 82 iterations.** All binary decoding, runtime, module instantiation, execution of all ~172 MVP instructions, and the full WAT pipeline (lex → parse types → parse instructions → parse module → execute) are complete. The interpreter is functionally complete for the WebAssembly MVP. Iterations 59–82 added extensive edge-case and coverage tests: WAT error rejection, br_table edge cases, data/element OOB, call_indirect edges, trap edges, memory grow edges, float special values, float memory round-trips, conversion edges, miscellaneous edge cases, i64 WAT tests, i64 bitwise ops, general bitwise ops, i32 comparisons, end-to-end programs, global WAT tests, control flow tests, i32 arithmetic WAT, float arithmetic WAT, float comparisons, and memory width tests. All source crate files (w1/w2/w3) are under 200 lines except declarative instruction/opcode enums.

## Project Structure

- **w1, w2, w3**: Three independent Rust crate implementations of the same wasm MVP interpreter
- **tests**: Differential test crate that compares outputs across all three implementations
- **spec/**: Reference spec documents

### Crate Sizes

| Crate | Files | Lines |
|-------|-------|-------|
| w1 | 57 | 6,475 |
| w2 | 59 | 6,818 |
| w3 | 62 | 6,775 |
| tests | 90 | 15,670 |
| **Total** | **268** | **35,738** |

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
| 59–82 | Edge-case and coverage expansion (see below) | 620→792 |

#### Iterations 59–82 Detail

These iterations added 172 tests across 22 new test modules, covering edge cases and deeper coverage:

- **WAT host functions** (`test_wat_host_func`) — host function integration via WAT
- **WAT error rejection** (`test_wat_errors`) — malformed WAT is properly rejected
- **br_table edge cases** (`test_br_table_edge`) — boundary indices, default arm
- **Data segment OOB** (`test_data_oob`) — out-of-bounds data segment init
- **Element segment OOB** (`test_elem_oob`) — out-of-bounds element segment init
- **call_indirect edges** (`test_call_indirect_edge`) — type mismatch, null entries
- **Trap edge cases** (`test_trap_edge`) — unreachable, div-by-zero, stack overflow
- **Memory grow edges** (`test_memory_grow_edge`) — grow failures, boundary pages
- **Float special values** (`test_float_special`) — NaN propagation, -0.0, infinity
- **Float↔memory round-trips** (`test_float_mem`) — f32/f64 load/store bit-exactness
- **Conversion edges** (`test_conv_edge`) — trunc/extend/reinterpret boundary values
- **Miscellaneous edges** (`test_misc_edge`) — select, drop, nop, unreachable combos
- **i64 WAT tests** (`test_i64_wat`) — i64 operations via WAT text format
- **i64 bitwise ops** (`test_i64_bitwise`) — and/or/xor/shl/shr/rotl/rotr
- **General bitwise ops** (`test_bitwise`) — i32 bitwise operations
- **i32 comparisons** (`test_i32_cmp`) — all i32 comparison operators
- **End-to-end programs** (`test_programs`) — fibonacci, gcd, factorial, primality, power, memory arrays
- **Global WAT tests** (`test_global_wat`) — global get/set via WAT
- **Control flow tests** (`test_control_flow`) — nested blocks, loops, multi-level branches
- **i32 arithmetic WAT** (`test_i32_arith_wat`) — i32 arithmetic via WAT
- **Float arithmetic WAT** (`test_float_arith_wat`) — f32/f64 arithmetic via WAT
- **Float comparisons** (`test_float_cmp`) — f32/f64 comparison operators
- **Memory width tests** (`test_mem_width`) — load/store 8/16/32-bit widths

### Test Modules (88 modules in tests/src/)

| Category | Modules |
|----------|---------|
| Core types | test_value_type, test_values, test_opcode, test_external_kind |
| Binary decoding | test_leb128, test_module_header, test_sections, test_decode_type, test_decode_function, test_decode_import, test_decode_table, test_decode_memory, test_decode_export, test_decode_start, test_decode_init_expr, test_decode_global, test_decode_element, test_decode_code, test_decode_data |
| Module/runtime | test_instruction, test_module, test_trap, test_memory, test_global, test_table, test_store, test_module_instance, test_instantiate, test_import, test_import_mem |
| Execution | test_exec, test_exec_i32, test_exec_i64, test_exec_f32, test_exec_f64, test_exec_conv, test_exec_mem, test_exec_control, test_exec_call, test_exec_runtime |
| Host/multi-module | test_host_func, test_multi_module |
| Fuzz | test_fuzz_int, test_fuzz_float, test_fuzz_memory |
| WAT pipeline | test_wat_lexer, test_wat_parse_types, test_wat_parse_instr, test_wat_parse_module, test_wat_exec, test_wat_exec_ext, test_wat_call_indirect, test_wat_folded, test_wat_names, test_wat_labels, test_wat_inline_export, test_wat_inline_import, test_wat_elem, test_wat_data, test_wat_stress, test_wat_comments_hex, test_wat_integration, test_wat_linking, test_wat_named_exports, test_wat_host_func, test_wat_errors |
| Edge cases | test_trunc_boundary, test_br_table_edge, test_data_oob, test_elem_oob, test_call_indirect_edge, test_trap_edge, test_memory_grow_edge, test_float_special, test_float_mem, test_conv_edge, test_misc_edge |
| Coverage expansion | test_i64_wat, test_i64_bitwise, test_bitwise, test_i32_cmp, test_programs, test_global_wat, test_control_flow, test_i32_arith_wat, test_float_arith_wat, test_float_cmp, test_mem_width |

### Module Structure per Crate (w1/w2/w3)

Each crate has 57–62 source files in `src/`:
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

### Edge Cases & Coverage (COMPLETE — iters 59–82)
- [x] WAT host functions, WAT error rejection
- [x] br_table edges, data OOB, element OOB, call_indirect edges
- [x] Trap edges, memory grow edges
- [x] Float special values (NaN, -0.0, infinity), float↔memory round-trips
- [x] Conversion boundary values, miscellaneous instruction edges
- [x] i64 WAT, i64 bitwise, i32 bitwise, i32 comparisons
- [x] End-to-end programs (fibonacci, gcd, factorial, primality, power, memory arrays)
- [x] Global WAT, control flow, i32 arithmetic WAT, float arithmetic WAT, float comparisons, memory widths

### Multi-value Returns
- Not an MVP-1.0 requirement (post-MVP extension); runtime already handles N-ary results via `Vec<Value>` / `return_arity`, so structural support exists if needed later.

### Validation (NOT STARTED)
- [ ] Single-pass type checking of instruction sequences

## Source File Size Report (as of iteration 82)

### Source crates (w1/w2/w3) — all non-declarative files under 200 lines

Only declarative enum/table files exceed 200 lines:

| File | Lines | Reason |
|------|-------|--------|
| w3/src/instruction.rs | 522 | Instruction enum + parse — inherently large |
| w2/src/instruction.rs | 511 | Same |
| w2/src/opcode.rs | 404 | Opcode constant table |
| w1/src/opcode.rs | 401 | Same |
| w3/src/opcode.rs | 400 | Same |
| w1/src/instruction.rs | 391 | Same |

### Test files over 200 lines (27 files)

| File | Lines |
|------|-------|
| tests/src/test_leb128.rs | 369 |
| tests/src/test_instantiate.rs | 330 |
| tests/src/test_module.rs | 328 |
| tests/src/test_import_mem.rs | 320 |
| tests/src/test_multi_module.rs | 317 |
| tests/src/test_exec_call.rs | 284 |
| tests/src/test_instruction.rs | 259 |
| tests/src/test_exec_f32.rs | 249 |
| tests/src/test_exec_f64.rs | 246 |
| tests/src/test_module_header.rs | 245 |
| tests/src/test_global.rs | 245 |
| tests/src/test_wat_parse_instr.rs | 243 |
| tests/src/test_module_instance.rs | 236 |
| tests/src/test_memory.rs | 234 |
| tests/src/test_host_func.rs | 234 |
| tests/src/test_decode_init_expr.rs | 232 |
| tests/src/test_sections.rs | 230 |
| tests/src/test_wat_stress.rs | 229 |
| tests/src/test_exec.rs | 226 |
| tests/src/test_decode_import.rs | 223 |
| tests/src/test_exec_conv.rs | 222 |
| tests/src/test_wat_folded.rs | 219 |
| tests/src/test_store.rs | 217 |
| tests/src/test_import.rs | 212 |
| tests/src/test_exec_control.rs | 211 |
| tests/src/test_fuzz_float.rs | 209 |
| tests/src/test_table.rs | 202 |

## Gap Analysis

| Gap | Impact | Effort | Notes |
|-----|--------|--------|-------|
| Test file splitting (27 test files >200 lines) | Medium — test files are less critical than source | Medium | Refactor only, no new logic |
| Validation / type-checking | **Low priority** — out of scope for functional completeness | Large | Not needed for correct execution of valid modules |
| WAT multi-result blocks | **Low** — post-MVP extension | Medium | Runtime already supports N-ary results |

