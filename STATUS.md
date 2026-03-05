# STATUS — WebAssembly MVP Interpreter

## Project Structure

- **w1, w2, w3**: Three independent Rust crate implementations of the same wasm MVP interpreter
- **tests**: Differential test crate that compares outputs across all three implementations
- **spec/**: Reference spec documents (MVP.md, BinaryEncoding.md, Modules.md, Semantics.md, etc.)

## Current State (as of iteration 40)

**All binary decoding, runtime data structures, module instantiation, execution of ALL ~172 MVP instruction variants, and the full WAT text format pipeline (lexer → type parser → instruction parser → module parser → execution) are complete and working end-to-end.** 503 differential tests pass across 40 iterations. Each crate (w1/w2/w3) has 46–48 source files. The WAT→execution bridge was wired in iter 40: WAT-parsed modules now produce `FunctionBody` entries with populated instructions (via `parsed_instructions` field), and `instantiate()` uses them when present, falling back to binary `parse_instructions()` for `.wasm`-sourced bodies.

### Crate Sizes

| Crate | Files | Lines |
|-------|-------|-------|
| w1 | 47 | 5,851 |
| w2 | 46 | 5,943 |
| w3 | 48 | 5,990 |
| tests | 52 | 10,098 |
| **Total** | **193** | **27,882** |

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
| 26 | Call stack depth guard (`frames.len() >= 64` → `Trap::CallStackExhausted`) + `run_start()` method on Vm that invokes start function after instantiation; 3 new runtime tests | `exec.rs` | 386 |
| 27 | Function import resolution in `instantiate()`: accepts pre-resolved store addrs for function imports, prepends imported func addrs before locally-defined funcs; 4 new tests | `instantiate.rs` | 390 |
| 28 | Refactored `exec.rs` → `exec.rs` + `exec_control.rs`: extracted control flow dispatch (Block/Loop/If/Else/End/Br/BrIf/BrTable), `exec_br()`, `precompute_targets()`, Label/LabelKind types into dedicated module. Pure structural refactor. | `exec.rs`, `exec_control.rs` | 390 |
| 29 | Memory/table/global import resolution in `instantiate()`: pre-resolved store addresses for all import kinds. 5 new tests. | `instantiate.rs` | 395 |
| 30 | Host function call support: `HostFunc` callback type; `Vm::register_host_func()`; `FuncInstance::Host` with `host_index`; `call_function()` dispatches Host variant. 4 new tests. | `exec.rs`, `func_instance.rs` | 399 |
| 31 | Multi-module linking API: `Vm::add_module()` instantiates a named module and auto-resolves imports from previously-registered modules' exports. 4 new tests. | `exec.rs` | 403 |
| 32 | Randomized differential fuzz tests for i32/i64 ops. 5 new tests. | `test_fuzz_int.rs` | 408 |
| 33 | Float edge-case + NaN differential fuzz tests. 9 new tests. | `test_fuzz_float.rs` | 417 |
| 34 | Memory growth edge-case differential tests. 6 new tests. | `test_fuzz_memory.rs` | 423 |
| 35 | WAT lexer/tokenizer: `tokenize()` → `Vec<Token>`. Each crate splits helpers differently (w1: `wat_lex_impl`, w2: `wat_lex_helpers`, w3: `wat_lex_num` + `wat_lex_str`). 16 new tests. | `wat_lexer.rs` + helpers | 439 |
| 36 | WAT type parser: parse value types, function types, limits, memory/table/global types from token streams. New file per crate: `wat_parse_types.rs`. 12 new tests. | `wat_parse_types.rs` | 451 |
| 37 | WAT instruction parser: `parse_instruction()`/`parse_instructions()` + keyword-to-instruction mapping. Each crate splits numeric literal helpers into `wat_parse_instr_num.rs`. 18 new tests. | `wat_parse_instr.rs`, `wat_parse_instr_num.rs` | 469 |
| 38 | WAT module parser: `parse_module()` parses full `(module ...)` WAT text into `Module` struct, with field parsing in `wat_parse_fields.rs`. 24 new tests. | `wat_parse_module.rs`, `wat_parse_fields.rs` | 493 |
| 39 | Refactored `exec.rs` in all 3 crates: extracted `vm_link.rs` (add_module, host-func registration, import resolution) in w1/w2/w3; w3 also extracted `vm_dispatch.rs`. Pure structural refactor. | `vm_link.rs`, `vm_dispatch.rs` | 493 |
| 40 | WAT→execution bridge: wired `wat_parse_instr::parse_instructions()` into `parse_func_field()`; added `parsed_instructions: Option<Vec<Instruction>>` to `FunctionBody`; `instantiate()` prefers parsed instructions over binary decode. 10 new end-to-end WAT exec tests (`test_wat_exec.rs`). | `wat_parse_fields.rs`, `decode_code.rs`, `instantiate.rs`, `test_wat_exec.rs` | 503 |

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

### Key Types

- `Value`: I32(i32), I64(i64), F32(f32), F64(f64) — with `value_type()`, `default_for()`
- `BlockType`: `Empty` | `Value(ValueType)` — has `fn arity(&self) -> usize` (0 or 1)
- `Module`: types, imports, functions, tables, memories, globals, exports, start, elements, code, data
- `FunctionBody`: locals (vec of LocalEntry {count, value_type}), code: Vec<u8>, parsed_instructions: Option<Vec<Instruction>>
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

### Execution Engine — Runtime Features (COMPLETE)
- [x] **Call stack depth limit**: `call_function()` checks `self.frames.len() >= 64` and returns `Trap::CallStackExhausted`. Added in iter 26.
- [x] **Start function invocation**: `Vm::run_start(module_idx)` invokes the start function after instantiation. Added in iter 26.

### Import Resolution (COMPLETE)
- [x] **Function import resolution**: Added in iter 27.
- [x] **Memory import resolution**: Added in iter 29.
- [x] **Table import resolution**: Added in iter 29.
- [x] **Global import resolution**: Added in iter 29.
- [x] **Host function calls**: `HostFunc` callback type. Added in iter 30.
- [x] **Multi-module linking**: `Vm::add_module()`. Added in iter 31.

### WAT Text Format (COMPLETE)
- [x] **Lexer/tokenizer** (iter 35): `tokenize()` → `Vec<Token>`
- [x] **Type parser** (iter 36): parse value types, function types, limits, memory/table/global types from token streams
- [x] **Instruction parser** (iter 37): `parse_instruction()`/`parse_instructions()` + keyword mapping
- [x] **Module parser** (iter 38): `parse_module()` parses full `(module ...)` WAT into `Module` struct
- [x] **WAT→execution bridge** (iter 40): `parse_func_field()` calls `wat_parse_instr::parse_instructions()` to populate `FunctionBody.parsed_instructions`; `instantiate()` uses them when present. 10 end-to-end tests confirm the pipeline works.

### Validation (NOT STARTED)
- [ ] Single-pass type checking of instruction sequences

## WAT End-to-End Test Coverage Analysis

The 10 tests in `test_wat_exec.rs` cover a basic cross-section but leave many features untested via the WAT path:

**Covered:** i32.const, i32.add, i64.mul, local.get/set, if/else with result, block/loop with br_if, direct call, global.get/set, i32.store/load, f64.mul/const

**NOT covered via WAT end-to-end:**
- **Control flow edge cases**: br_table, nested blocks with multi-level br, if-without-else, deeply nested loops
- **call_indirect** (table + elem segment + type-checked indirect call)
- **select, drop, tee_local, unreachable** (basic stack ops)
- **memory.size / memory.grow** (runtime memory management)
- **f32 ops** (no f32 WAT tests at all)
- **Conversion ops** (i32.trunc_f64_s, f64.convert_i32_s, i32.wrap_i64, etc.)
- **Data segments** (WAT data section → memory initialization)
- **Element segments** (WAT elem section → table initialization)
- **Start function** via WAT
- **Multiple exports** from a single WAT module
- **Trap paths** via WAT (unreachable, div-by-zero, OOB memory, etc.)

## Comprehensive Gap Analysis

### Bugs / Hardening
1. ~~**No call stack depth limit**~~ — FIXED in iter 26.
2. ~~**Start function not invoked**~~ — FIXED in iter 26.
3. **Dead catch-all arm** — `exec.rs` has `_ => Trap::Other("unimplemented instruction")` which is unreachable. Harmless but could be replaced with `unreachable!()` or removed after adding `#[deny(unreachable_patterns)]`.

### Missing Features (beyond instruction dispatch)
4. ~~**Memory/table/global import resolution**~~ — FIXED in iter 29.
5. ~~**Host function calls**~~ — FIXED in iter 30.
6. **Validation / type checking** — no pre-execution validation pass.
7. ~~**Multi-module linking**~~ — FIXED in iter 31.
8. ~~**WAT→execution bridge**~~ — FIXED in iter 40.

### Test Coverage Gaps
9. **WAT end-to-end breadth** — Only 10 of the many MVP features are tested through WAT→exec. See the detailed list above. This is the #1 gap: the pipeline works but is lightly validated.
10. **Edge-case coverage for control flow** — nested block/loop/if combinations, multi-value BrTable with many targets, deeply nested Br targeting outer labels could use more tests (both binary and WAT paths).
11. **Edge-case coverage for conversions** — trunc of float values near integer boundary limits (e.g., f64→i32 trunc of 2147483647.999...).
12. **Trap-path WAT tests** — no WAT tests that intentionally trigger traps (unreachable, div-by-zero, OOB memory access, call_indirect type mismatch).

## Large File Analysis (source files over 200 lines)

| File | Lines | Notes |
|------|-------|-------|
| w3/src/instruction.rs | 522 | Declarative enum + parser. Acceptable. |
| w2/src/instruction.rs | 511 | Same. Acceptable. |
| w2/src/exec.rs | 494 | **Needs further splitting.** Still 2.5× the 200-line target. |
| w3/src/exec.rs | 494 | **Needs further splitting.** Same. |
| w1/src/exec.rs | 452 | **Needs further splitting.** Same. |
| w2/src/opcode.rs | 404 | Declarative constants. Acceptable. |
| w1/src/opcode.rs | 401 | Same. Acceptable. |
| w3/src/opcode.rs | 400 | Same. Acceptable. |
| w1/src/instruction.rs | 391 | Declarative. Acceptable. |
| w3/src/exec_control.rs | 307 | Control flow dispatch. Borderline. |
| w2/src/exec_control.rs | 295 | Same. Borderline. |
| w2/src/vm_link.rs | 285 | Over target. Could split import resolution helpers. |
| w1/src/wat_parse_fields.rs | 280 | WAT field parsing. Borderline. |
| w1/src/vm_link.rs | 280 | Over target. Same as w2. |
| w1/src/exec_control.rs | 279 | Borderline. |
| w3/src/wat_parse_fields.rs | 258 | Borderline. |
| w2/src/wat_lex_helpers.rs | 246 | WAT lexer helpers. Borderline. |
| w1/src/wat_parse_instr.rs | 246 | WAT instruction parser. Borderline. |
| w2/src/exec_i32.rs | 244 | i32 ops. Borderline. |
| w1/src/wat_lex_impl.rs | 241 | WAT lexer impl. Borderline. |
| w3/src/exec_i32.rs | 216 | Borderline. |
| w3/src/wat_parse_instr.rs | 211 | Borderline. |
| w3/src/exec_mem.rs | 209 | Borderline. |
| w3/src/exec_i64.rs | 203 | Borderline. |

## Next Steps Priority

1. **Expand WAT end-to-end differential tests** (iter 41) — The pipeline works but only 10 basic test cases exercise it. Add ~10–12 new WAT exec tests covering: br_table, call_indirect (with table+elem), select/drop/unreachable, memory.grow/memory.size, f32 ops, conversion ops, data segments initializing memory, nested control flow edge cases, and trap paths (div-by-zero, OOB store). This maximizes confidence in the pipeline with zero library-code changes.
2. **Further exec.rs splitting** — exec.rs is still 452–494 lines; extract `call_function()` + stack helpers into `exec_call_impl.rs` or similar. vm_link.rs (280–285 in w1/w2) could split import resolution logic.
3. **Validation / type checking pass** — single-pass pre-execution type checking of instruction sequences. The only remaining un-started MVP spec area.

