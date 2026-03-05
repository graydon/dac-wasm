# STATUS — WebAssembly MVP Interpreter

## Project Structure

- **w1, w2, w3**: Three independent Rust crate implementations of the same wasm MVP interpreter
- **tests**: Differential test crate that compares outputs across all three implementations
- **spec/**: Reference spec documents (MVP.md, BinaryEncoding.md, Modules.md, Semantics.md, etc.)

## Current State (as of iteration 35)

**All binary decoding, runtime data structures, module instantiation, and execution of ALL ~172 MVP instruction variants are complete. WAT lexer/tokenizer added.** 439 differential tests pass across 35 iterations. Each crate (w1/w2/w3) has 40 source files. Every variant in the `Instruction` enum is dispatched in `execute_frame()` — the `_ =>` catch-all arm is unreachable for the current instruction set. Call stack depth guards, start function invocation, full import resolution (function, memory, table, global), host function callback support, and multi-module linking are now implemented and tested. The execution engine has been refactored: control flow dispatch (Block/Loop/If/Else/End/Br/BrIf/BrTable + helpers) now lives in `exec_control.rs`. Host functions are invoked via `HostFunc = Box<dyn Fn(&[Value]) -> Result<Vec<Value>, Trap>>` callbacks registered on the `Vm`. The `Vm::add_module()` API provides ergonomic multi-module linking by automatically resolving imports from previously-registered modules' exports. Randomized fuzz tests now exercise i32/i64 arithmetic and f32/f64 float ops with random and edge-case inputs, catching div-by-zero, MIN/-1 overflow, shift masking, NaN propagation, signed-zero semantics, infinity arithmetic, and min/max-with-NaN across all three implementations. Memory growth edge-case differential tests cover grow-to-max, grow-failure (-1), boundary access at exact page edges, and multi-page grow sequences. WAT text format support has begun: a full lexer/tokenizer (`tokenize()` function) produces `Token` variants (LParen, RParen, Keyword, UnsignedInt, SignedInt, Float, Inf, Nan, NanPayload, Str, Id, Reserved) from WAT source text. No parser exists yet — tokens cannot yet be parsed into a Module.

### Completed Iterations

| Iter | Description | Key Files | Tests |
|------|-------------|-----------|-------|
| 1 | Core types: ValueType, Value, BlockType, ElemType, FuncType, Limits, MemoryType, TableType, GlobalType, ExternalKind, Opcode | `types.rs`, `values.rs`, `opcode.rs` | 28 |
| 2 | Binary foundation: LEB128 encode/decode, module header validation, DecodeError | `binary.rs`, `error.rs`, `module_header.rs` | 66 |
| 3 | Section parsing: SectionId, RawSection, parse_sections() with ordering validation | `sections.rs` | 76 |
| 4 | Type section decoder (id=1): FuncType entries | `decode_type.rs` | 87 |
| 5 | Function (id=3) + Import (id=2) section decoders; ImportEntry, ImportKind, shared helpers | `decode_function.rs`, `decode_import.rs` | 104 |
| 6 | Table (id=4), Memory (id=5), Export (id=7), Start (id=8) decoders; ExportEntry | `decode_table.rs`, `decode_memory.rs`, `decode_export.rs`, `decode_start.rs` | 126 |
| 7 | Init expression decoder + Global section (id=6); InitExpr, GlobalEntry | `decode_init_expr.rs`, `decode_global.rs` | 154 |
| 8 | Element (id=9) + Data (id=11) section decoders; ElementSegment, DataSegment | `decode_element.rs`, `decode_data.rs` | 166 |
| 9 | Code section (id=10) decoder; FunctionBody (locals + raw bytecode) | `decode_code.rs` | 176 |
| 10 | Module struct + decode_module() integration (all sections aggregated) | `module.rs` | 187 |
| 11 | Instruction enum (~172 variants) + parse_instructions() parser; MemArg | `instruction.rs` | 203 |
| 12 | Trap enum (11 variants + Other) + Memory struct (page-based linear memory with typed LE read/write, grow, OOB traps) | `trap.rs`, `memory.rs` | 223 |
| 13 | Table struct (runtime table instance: Option<u32> elements, bounds-checked get/set, grow, OOB/uninit traps) | `table.rs` | 234 |
| 14 | GlobalInstance struct (Value + mutability flag, get/set with immutability guard & type mismatch trap) | `global.rs` | 247 |
| 15 | Store (memories/tables/globals/funcs vecs + add/get accessors), FuncInstance (Local/Host enum with type_index), ModuleInstance (addr indirection vecs, export_map, find_export) | `store.rs`, `func_instance.rs`, `module_instance.rs` | 274 |
| 16 | Module instantiation: `instantiate()` allocates memories/tables/globals/funcs into Store, evaluates init exprs, copies data & element segments, wires exports, records start func | `instantiate.rs` | 283 |
| 17 | Execution engine skeleton: `Vm` struct, `Frame`, `invoke()`, `execute_frame()` dispatch loop; handles Nop, Unreachable, const ops, Drop, Select, Return, End, GetLocal, SetLocal, TeeLocal | `exec.rs` | 298 |
| 18 | i32 arithmetic/comparison ops (29 ops) + GetGlobal/SetGlobal in `exec.rs`; wrapping arithmetic, div/rem traps, 5-bit shift masking, all comparisons | `exec_i32.rs`, `exec.rs` | 310 |
| 19 | i64 arithmetic/comparison ops (29 ops); 6-bit shift masking, i64 div/rem traps, comparisons return i32 | `exec_i64.rs`, `exec.rs` | 322 |
| 20 | f32 arithmetic/comparison ops (20 ops); IEEE 754, NaN propagation min/max, ties-to-even nearest, comparisons return i32 | `exec_f32.rs`, `exec.rs` | 331 |
| 21 | f64 arithmetic/comparison ops (20 ops); mirrors f32 pattern for 64-bit floats | `exec_f64.rs`, `exec.rs` | 340 |
| 22 | Conversion/reinterpret ops (25 ops); wrap, extend, trunc (NaN/overflow traps), convert, demote, promote, reinterpret via to_bits/from_bits | `exec_conv.rs`, `exec.rs` | 349 |
| 23 | Memory load/store (14 loads + 9 stores) + CurrentMemory + GrowMemory; effective_addr with overflow trap; delegated to `exec_mem.rs` | `exec_mem.rs`, `exec.rs` | 361 |
| 24 | Control flow: Block/Loop/If/Else/End with label stack + Br/BrIf branching; `LabelKind`, `Label` struct, `precompute_targets()`, `exec_br()` helper | `exec.rs` | 373 |
| 25 | Call/CallIndirect/BrTable: direct calls via `call_function()`, indirect calls with table lookup + type check + `Trap::IndirectCallTypeMismatch`, BrTable jump table; `FuncInstance::Local` gained `locals: Vec<(u32, ValueType)>` field; `instantiate()` takes `module_idx: u32` param | `exec.rs`, `func_instance.rs`, `instantiate.rs` | 383 |
| 26 | Call stack depth guard (`frames.len() >= 64` → `Trap::CallStackExhausted`) + `run_start()` method on Vm that invokes start function after instantiation; 3 new runtime tests (call_stack_exhausted, start_function_sets_global, no_start_function) | `exec.rs` | 386 |
| 27 | Function import resolution in `instantiate()`: accepts `imports: &[u32]` (pre-resolved store addrs for function imports), prepends imported func addrs before locally-defined funcs; 4 new tests (import_add_function, import_call_chain, import_missing_trap, import_mixed_multiple) | `instantiate.rs` | 390 |
| 28 | Refactored `exec.rs` → `exec.rs` + `exec_control.rs`: extracted control flow dispatch (Block/Loop/If/Else/End/Br/BrIf/BrTable), `exec_br()`, `precompute_targets()`, Label/LabelKind types into dedicated module. No new tests — pure structural refactor for maintainability. | `exec.rs`, `exec_control.rs` | 390 |
| 29 | Memory/table/global import resolution in `instantiate()`: accepts pre-resolved store addresses for all import kinds (memory, table, global) alongside existing function imports. 5 new tests covering imported memory read/write, imported table call_indirect, imported global get/set, and mixed multi-kind imports. | `instantiate.rs` | 395 |
| 30 | Host function call support: `HostFunc = Box<dyn Fn(&[Value]) -> Result<Vec<Value>, Trap>>` callback type; `Vm::register_host_func()` stores callbacks; `FuncInstance::Host` gained `host_index: u32` + `module_idx: u32` fields; `call_function()` dispatches Host variant by invoking the registered callback with args from the value stack. 4 new tests (host_func_basic, host_func_with_args, host_func_traps, host_func_called_from_wasm). | `exec.rs`, `func_instance.rs` | 399 |
| 31 | Multi-module linking API: `Vm::add_module()` instantiates a named module and automatically resolves imports from previously-registered modules' exports (function + memory). 4 new tests (test_two_module_function_link, test_cross_module_memory, test_missing_export_error, test_three_module_chain). | `exec.rs` | 403 |
| 32 | Randomized differential fuzz tests for i32/i64 ops: random inputs for div/rem (zero divisor, MIN/-1 overflow), shift (mask edge values), rotl/rotr, clz/ctz/popcnt across w1/w2/w3. 5 new tests. | `test_fuzz_int.rs` | 408 |
| 33 | Float edge-case + NaN differential fuzz tests: f32/f64 NaN propagation (add/mul/div/sqrt), min/max with NaN, signed-zero arithmetic, infinity edge cases, randomized f32 arithmetic with LFSR-generated inputs. 9 new tests. | `test_fuzz_float.rs` | 417 |
| 34 | Memory growth edge-case differential tests: grow-to-max pages, grow-failure returns -1, boundary access at exact page edges, multi-page grow sequences. 6 new tests. | `test_fuzz_memory.rs` | 423 |
| 35 | WAT lexer/tokenizer: `tokenize()` function producing Token enum (LParen, RParen, Keyword, UnsignedInt, SignedInt, Float, Inf, Nan, NanPayload, Str, Id, Reserved). Each crate splits helpers differently (w1: wat_lex_impl, w2: wat_lex_helpers, w3: wat_lex_num + wat_lex_str). 16 new tests. | `wat_lexer.rs`, `wat_lex_impl.rs` / `wat_lex_helpers.rs` / `wat_lex_num.rs` + `wat_lex_str.rs` | 439 |

### Module Structure per Crate (w1/w2/w3)

Each crate has 40–41 source files in `src/`:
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
- **WAT lexer**: `wat_lexer.rs` + helpers (w1: `wat_lex_impl.rs`, w2: `wat_lex_helpers.rs`, w3: `wat_lex_num.rs` + `wat_lex_str.rs`)
- **Entry point**: `lib.rs`

### Key Types

- `Value`: I32(i32), I64(i64), F32(f32), F64(f64) — with `value_type()`, `default_for()`
- `BlockType`: `Empty` | `Value(ValueType)` — has `fn arity(&self) -> usize` (0 or 1)
- `Module`: types, imports, functions, tables, memories, globals, exports, start, elements, code, data
- `FunctionBody`: locals (vec of LocalEntry {count, value_type}), code: Vec<u8>
- `Instruction`: ~172 variants covering all MVP opcodes; `MemArg { align: u32, offset: u32 }` for load/store immediates; `CallIndirect(u32)` takes type_idx only (reserved byte consumed during decode)
- `InitExpr`: I32Const, I64Const, F32Const, F64Const, GlobalGet
- `Trap`: Unreachable, IntegerOverflow, IntegerDivideByZero, InvalidConversionToInteger, UndefinedElement, UninitializedElement, IndirectCallTypeMismatch, MemoryAccessOutOfBounds, UndefinedMemory, CallStackExhausted, Other(String)
- `Memory`: page-based linear memory (64 KiB pages), with `new(min, max)`, `page_count()`, `grow(delta) -> i32`, `read_bytes(offset, len)`, `write_bytes(offset, data)`, typed LE readers/writers — all return `Result<_, Trap>` with `MemoryAccessOutOfBounds` on OOB
- `Table`: runtime table with `new()`, `size()`, `get()`, `set()`, `grow()`, OOB traps
- `GlobalInstance`: runtime global variable with `new()`, `get()`, `set()` (immutability guard + type mismatch trap), `is_mutable()`, `value_type()`
- `Store`: runtime container with `Vec<Memory>`, `Vec<Table>`, `Vec<GlobalInstance>`, `Vec<FuncInstance>`; `add_memory/table/global/func()` returning indices; `memory/table/global/func()` and `memory_mut/table_mut/global_mut()` accessors
- `FuncInstance`: enum — `Local { type_idx: u32, module_idx: u32, code: Vec<Instruction>, locals: Vec<(u32, ValueType)> }` | `Host { type_idx: u32, name: String }`; `type_index() -> u32` accessor
- `ModuleInstance`: holds `types: Vec<FuncType>`, `func_addrs/table_addrs/memory_addrs/global_addrs: Vec<u32>`, `export_map`, `start_func: Option<u32>`; `func_addr(idx)`, `table_addr(idx)`, `memory_addr(idx)`, `global_addr(idx)` → `Option<u32>`; `find_export(name)` → `Option<(ExternalKind, u32)>`
- `instantiate(module: &Module, store: &mut Store, module_idx: u32) -> Result<ModuleInstance, Trap>`: allocates all runtime entities, evaluates global init exprs, copies data/element segments, records start_func index (but does NOT invoke it)
- `Vm`: holds `stack: Vec<Value>`, `frames: Vec<Frame>`, `store: Store`, `modules: Vec<ModuleInstance>`; `new()`, `invoke(func_addr, args) -> Result<Vec<Value>, Trap>`, `execute_frame() -> Result<(), Trap>`, `call_function(func_addr) -> Result<(), Trap>`, `exec_br(label_idx) -> Result<(), Trap>`
- `Frame`: holds `locals: Vec<Value>`, `module_idx: u32`, `pc: usize`, `instructions: Vec<Instruction>`, `return_arity: usize`, `labels: Vec<Label>`
- `Label`: holds `kind: LabelKind`, `arity: usize`, `block_arity: usize`, `stack_height: usize`, `continuation: usize`
- `LabelKind`: `Block` | `Loop` | `If`
- `precompute_targets(&[Instruction]) -> (HashMap<usize, usize>, HashMap<usize, usize>)`: maps Block/Loop/If PC → End PC, and If PC → Else PC

## Full MVP Scope Checklist

### Decoding Layer (COMPLETE)
- [x] Core types (ValueType, BlockType, FuncType, Limits, etc.)
- [x] LEB128 encode/decode
- [x] Module header validation
- [x] Section parsing with ordering validation
- [x] All 11 section decoders
- [x] Module struct + decode_module()
- [x] Instruction enum + parse_instructions()

### Runtime Data Structures (COMPLETE)
- [x] **Trap enum**: 11 named variants + Other(String), Display impl
- [x] **Linear memory**: page-based (64 KiB pages), grow, OOB traps, typed LE read/write
- [x] **Table**: Vec<Option<u32>> of function indices, bounds-checked get/set, grow, OOB traps
- [x] **Global instance**: runtime global variable (Value + mutability, get/set with immutability guard)
- [x] **Store**: runtime container for memories, tables, globals, funcs with index-based alloc/access
- [x] **FuncInstance**: Local (wasm) and Host enum variants with type_index; Local includes `locals: Vec<(u32, ValueType)>` for declared locals
- [x] **ModuleInstance**: address indirection into Store, export lookup

### Module Instantiation (COMPLETE)
- [x] **instantiate()**: allocate memories, tables, globals, functions into Store; evaluate global init exprs; copy data segments into memory; copy element segments into table; wire up exports; record start function index

### Execution Engine — Instructions (COMPLETE)
- [x] **Execution skeleton**: `Vm`, `Frame`, `invoke()`, `execute_frame()` dispatch; Nop, Unreachable, End/Return, const ops, Drop, Select
- [x] **Variable ops**: GetLocal, SetLocal, TeeLocal, GetGlobal, SetGlobal
- [x] **i32 arithmetic + comparison** (29 ops)
- [x] **i64 arithmetic + comparison** (29 ops)
- [x] **f32 arithmetic + comparison** (20 ops)
- [x] **f64 arithmetic + comparison** (20 ops)
- [x] **Conversions + reinterpretations** (25 ops): wrap, extend, trunc, convert, demote, promote, reinterpret
- [x] **Memory load/store** (25 ops): 14 loads + 9 stores + CurrentMemory + GrowMemory
- [x] **Control flow**: Block/Loop/If/Else/End with label stack + Br/BrIf
- [x] **BrTable**: jump table selecting among branch targets by i32 index
- [x] **Call**: direct function call via `call_function()` helper
- [x] **CallIndirect**: indirect call via table lookup + FuncType signature check + `Trap::IndirectCallTypeMismatch`

### Execution Engine — Missing Non-Instruction Features
- [x] **Call stack depth limit**: `call_function()` checks `self.frames.len() >= 64` and returns `Trap::CallStackExhausted`. Added in iter 26.
- [x] **Start function invocation**: `Vm::run_start(module_idx)` invokes the start function after instantiation. Added in iter 26.

### Import Resolution (COMPLETE)
- [x] **Function import resolution**: `instantiate()` accepts pre-resolved store addresses for function imports. Imported func addrs are prepended before locally-defined funcs. Error on missing imports. Added in iter 27.
- [x] **Memory import resolution**: `instantiate()` accepts pre-resolved store addresses for memory imports. Imported memory addrs prepended before locally-defined memories. Added in iter 29.
- [x] **Table import resolution**: `instantiate()` accepts pre-resolved store addresses for table imports. Imported table addrs prepended before locally-defined tables. Added in iter 29.
- [x] **Global import resolution**: `instantiate()` accepts pre-resolved store addresses for global imports. Imported global addrs prepended before locally-defined globals. Added in iter 29.

### Validation (NOT STARTED)
- [ ] Single-pass type checking of instruction sequences

### WAT Text Format (IN PROGRESS)
- [x] **Lexer/tokenizer** (iter 35): `tokenize()` → `Vec<Token>` — LParen, RParen, Keyword, UnsignedInt, SignedInt, Float, Inf, Nan, NanPayload, Str, Id, Reserved
- [ ] **Type parser** (iter 36 — planned): parse value types (i32/i64/f32/f64), function types `(func (param ...) (result ...))`, limits, memory/table/global types from token streams
- [ ] **Instruction parser**: parse instruction sequences from tokens into `Vec<Instruction>`
- [ ] **Module parser**: parse full `(module ...)` WAT into `Module` struct

## Comprehensive Gap Analysis

### Bugs / Hardening
1. ~~**No call stack depth limit**~~ — FIXED in iter 26. Guard at top of `call_function()` (64-frame limit).
2. ~~**Start function not invoked**~~ — FIXED in iter 26. `Vm::run_start()` invokes the module's start function.
3. **Dead catch-all arm** — `exec.rs` has `_ => Trap::Other("unimplemented instruction")` which is unreachable. Harmless but could be replaced with `unreachable!()` or removed after adding `#[deny(unreachable_patterns)]`.

### Missing Features (beyond instruction dispatch)
4. ~~**Memory/table/global import resolution**~~ — FIXED in iter 29. All import kinds (function, memory, table, global) are now resolved during instantiation.
5. ~~**Host function calls**~~ — FIXED in iter 30. `FuncInstance::Host` now carries a `host_index` that dispatches to a registered `HostFunc` callback on the `Vm`.
6. **Validation / type checking** — no pre-execution validation pass.
7. ~~**Multi-module linking**~~ — FIXED in iter 31. `Vm::add_module()` provides ergonomic multi-module linking: instantiate + automatic import resolution from previously-registered modules' exports.

### Test Coverage Gaps
8. ~~**No test for call stack exhaustion**~~ — FIXED in iter 26. `test_call_stack_exhausted` exercises this.
9. ~~**No test for start function**~~ — FIXED in iter 26. `test_start_function_sets_global` and `test_no_start_function` cover this.
10. ~~**No import-related tests**~~ — FIXED in iter 27. Function import tests cover resolved calls, chaining, missing-import traps, and mixed imports.
11. **Edge-case coverage for control flow** — nested block/loop/if combinations, multi-value BrTable with many targets, deeply nested Br targeting outer labels could use more tests.
12. ~~**Edge-case coverage for memory**~~ — FIXED in iter 34. Grow-to-max, grow failure (-1), boundary access at page edges, multi-page grow sequences.
13. **Edge-case coverage for conversions** — trunc of float values near integer boundary limits (e.g., f64→i32 trunc of 2147483647.999...).

## Large File Analysis (files over 200 lines)

| File | Lines | Recommendation |
|------|-------|----------------|
| w2/src/exec.rs | 769 | Post-split + host func + multi-module linking. Main dispatch + call logic + add_module(). Large. |
| w1/src/exec.rs | 723 | Post-split + host func + multi-module linking. Same. |
| w3/src/exec.rs | 606 | Post-split + host func + multi-module linking. Same. |
| w3/src/instruction.rs | 522 | Mostly the enum definition + parser. Acceptable. |
| w2/src/instruction.rs | 511 | Same as w3. |
| w1/src/opcode.rs | 401 | Large but purely declarative (opcode constants). Fine as-is. |
| w2/src/opcode.rs | 404 | Same. |
| w3/src/opcode.rs | 400 | Same. |
| w1/src/instruction.rs | 391 | Smaller variant. Fine. |
| w3/src/exec_control.rs | 307 | Extracted control flow dispatch. Good size. |
| w2/src/exec_control.rs | 295 | Same. |
| w1/src/exec_control.rs | 279 | Same. |
| w2/src/exec_i32.rs | 244 | Borderline. Fine for now. |
| w3/src/exec_i32.rs | 216 | Fine. |

**Note**: The iter 28 split of `exec.rs` → `exec.rs` + `exec_control.rs` reduced exec.rs from ~726–769 lines to ~553–609 lines across crates. Iterations 30–31 (host functions + multi-module linking) grew exec.rs to 606–769 lines. Control flow dispatch is now in exec_control.rs (279–307 lines). w2/src/exec.rs is now at 769 lines; further extraction (e.g., host dispatch or module-linking logic) is warranted. Total source: ~15,339 lines across all three crates (grew ~1,118 lines in iter 35 for the WAT lexer).

## Next Steps Priority

1. **WAT type parser** (iter 36) — parse value types, function types `(func (param ...) (result ...))`, limits, memory/table/global types from token streams. New file: `wat_parse_types.rs` per crate.
2. **WAT instruction parser** (iter 37) — parse instruction sequences from tokens into `Vec<Instruction>`. New file: `wat_parse_instr.rs` per crate.
3. **WAT module parser** (iter 38-39) — parse full `(module ...)` WAT into `Module` struct. New file: `wat_parse_module.rs` per crate.
4. **Control flow depth/nesting tests** — deeply nested blocks (>10 levels), BrTable with many targets, Br targeting outer labels from nested loops, if/else with complex block types
5. **Validation / type checking pass** — single-pass pre-execution type checking of instruction sequences

