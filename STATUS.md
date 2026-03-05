# STATUS — WebAssembly MVP Interpreter

## Project Structure

- **w1, w2, w3**: Three independent Rust crate implementations of the same wasm MVP interpreter
- **tests**: Differential test crate that compares outputs across all three implementations
- **spec/**: Reference spec documents (MVP.md, BinaryEncoding.md, Modules.md, Semantics.md, etc.)

## Current State (as of commit 5721374 on dev branch)

**All binary decoding is complete. All runtime data structures are implemented. Module instantiation is working. The execution engine handles basic instructions plus all i32 arithmetic/comparison and global variable access.** 310 differential tests pass. Each crate (w1/w2/w3) has 32 source files including `exec.rs` and `exec_i32.rs`. The `Vm` struct dispatches instructions in `execute_frame()`. The `exec_i32` module (separate file) handles all 29 i32 ops (unary, comparison, arithmetic, bitwise, shifts/rotates) with correct wrapping semantics, division/remainder traps, and 5-bit shift masking. `GetGlobal`/`SetGlobal` are wired up in `exec.rs` using module address indirection into the Store. **No i64, f32, f64 arithmetic/comparison, conversions, control flow, memory load/store, or call instructions are implemented yet.**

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
| 11 | Instruction enum (~170 variants) + parse_instructions() parser; MemArg | `instruction.rs` | 203 |
| 12 | Trap enum (11 variants + Other) + Memory struct (page-based linear memory with typed LE read/write, grow, OOB traps) | `trap.rs`, `memory.rs` | 223 |
| 13 | Table struct (runtime table instance: Option<u32> elements, bounds-checked get/set, grow, OOB/uninitraps) | `table.rs` | 234 |
| 14 | GlobalInstance struct (Value + mutability flag, get/set with immutability guard & type mismatch trap) | `global.rs` | 247 |
| 15 | Store (memories/tables/globals/funcs vecs + add/get accessors), FuncInstance (Local/Host enum with type_index), ModuleInstance (addr indirection vecs, export_map, find_export) | `store.rs`, `func_instance.rs`, `module_instance.rs` | 274 |
| 16 | Module instantiation: `instantiate()` allocates memories/tables/globals/funcs into Store, evaluates init exprs, copies data & element segments, wires exports, records start func | `instantiate.rs` | 283 |
| 17 | Execution engine skeleton: `Vm` struct, `Frame`, `invoke()`, `execute_frame()` dispatch loop; handles Nop, Unreachable, const ops, Drop, Select, Return, End, GetLocal, SetLocal, TeeLocal | `exec.rs` | 298 |
| 18 | i32 arithmetic/comparison ops (29 ops) in separate `exec_i32.rs` module + GetGlobal/SetGlobal in `exec.rs`; wrapping arithmetic, div/rem traps, 5-bit shift masking, all comparisons | `exec_i32.rs`, `exec.rs` | 310 |

### Module Structure per Crate (w1/w2/w3)

Each crate has 32 source files in `src/`:
- **Types & values**: `types.rs`, `values.rs`, `opcode.rs`
- **Binary reader**: `binary.rs`, `error.rs`
- **Header & sections**: `module_header.rs`, `sections.rs`
- **Section decoders** (12): `decode_type.rs`, `decode_import.rs`, `decode_function.rs`, `decode_table.rs`, `decode_memory.rs`, `decode_global.rs`, `decode_export.rs`, `decode_start.rs`, `decode_element.rs`, `decode_code.rs`, `decode_data.rs`, `decode_init_expr.rs`
- **Instruction parsing**: `instruction.rs`
- **Module integration**: `module.rs`
- **Runtime data structures**: `trap.rs`, `memory.rs`, `table.rs`, `global.rs`
- **Runtime store & instances**: `store.rs`, `func_instance.rs`, `module_instance.rs`
- **Instantiation**: `instantiate.rs`
- **Execution engine**: `exec.rs`, `exec_i32.rs`
- **Entry point**: `lib.rs`

### Key Types Already Defined

- `Value`: I32(i32), I64(i64), F32(f32), F64(f64) — with `value_type()`, `default_for()`
- `Module`: types, imports, functions, tables, memories, globals, exports, start, elements, code, data
- `FunctionBody`: locals (vec of LocalEntry {count, value_type}), code: Vec<u8>
- `Instruction`: ~170 variants covering all MVP opcodes with typed immediates
- `InitExpr`: I32Const, I64Const, F32Const, F64Const, GlobalGet
- `Trap`: Unreachable, IntegerOverflow, IntegerDivideByZero, InvalidConversionToInteger, UndefinedElement, UninitializedElement, IndirectCallTypeMismatch, MemoryAccessOutOfBounds, UndefinedMemory, CallStackExhausted, Other(String)
- `Memory`: page-based linear memory (64 KiB pages), with `new()`, `page_count()`, `grow()`, `read_bytes()`, `write_bytes()`, typed LE readers/writers
- `Table`: runtime table with `new()`, `size()`, `get()`, `set()`, `grow()`, OOB traps
- `GlobalInstance`: runtime global variable with `new()`, `get()`, `set()` (immutability guard + type mismatch trap), `is_mutable()`, `value_type()`
- `Store`: runtime container with `Vec<Memory>`, `Vec<Table>`, `Vec<GlobalInstance>`, `Vec<FuncInstance>`; `add_memory/table/global/func()` returning indices; `memory/table/global()` and `_mut()` accessors
- `FuncInstance`: enum with `Local { type_idx, module_idx, code: Vec<Instruction> }` and `Host { type_idx, name }`; `type_index()` accessor
- `ModuleInstance`: holds `types: Vec<FuncType>`, `func_addrs/table_addrs/memory_addrs/global_addrs: Vec<u32>`, `export_map: Vec<(String, ExternalKind, u32)>`, `start_func: Option<u32>`; add/lookup methods, `find_export()`
- `instantiate()`: takes `&Module` + `&mut Store`, returns `Result<ModuleInstance, Trap>`. Allocates all runtime entities, evaluates global init exprs, copies data/element segments. Currently stores `code: Vec::new()` (bytecode not yet parsed into instructions).
- `Vm`: holds `stack: Vec<Value>`, `frames: Vec<Frame>`, `store: Store`, `modules: Vec<ModuleInstance>`; `new()`, `invoke(func_addr, args)`, `execute_frame()`
- `Frame`: holds `locals: Vec<Value>`, `module_idx: u32`, `pc: usize`, `instructions: Vec<Instruction>`, `return_arity: usize`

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
- [x] **FuncInstance**: Local (wasm) and Host enum variants with type_index
- [x] **ModuleInstance**: address indirection into Store, export lookup

### Module Instantiation (COMPLETE)
- [x] **instantiate()**: allocate memories, tables, globals, functions into Store; evaluate global init exprs; copy data segments into memory; copy element segments into table; wire up exports; record start function index

### Execution Engine (IN PROGRESS)
- [x] **Execution skeleton**: `Vm` struct, `Frame`, `invoke()`, `execute_frame()` dispatch loop; Nop, Unreachable, End/Return, const instructions (I32Const, I64Const, F32Const, F64Const), Drop, Select
- [x] **Variable ops (local)**: GetLocal, SetLocal, TeeLocal
- [x] **Variable ops (global)**: GetGlobal, SetGlobal
- [x] **i32 arithmetic**: I32Add, I32Sub, I32Mul, I32DivS, I32DivU, I32RemS, I32RemU, I32And, I32Or, I32Xor, I32Shl, I32ShrU, I32ShrS, I32Rotl, I32Rotr, I32Clz, I32Ctz, I32Popcnt, I32Eqz
- [x] **i32 comparison**: I32Eq, I32Ne, I32LtS, I32LtU, I32GtS, I32GtU, I32LeS, I32LeU, I32GeS, I32GeU
- [ ] **i64 arithmetic + comparison**: (same ops as i32, for 64-bit)
- [ ] **Floating point arithmetic**: f32/f64 add/sub/mul/div/sqrt/min/max/ceil/floor/trunc/nearest/abs/neg/copysign
- [ ] **Floating point comparison**: f32/f64 eq/ne/lt/gt/le/ge
- [ ] **Conversions + reinterpretations**: wrap, extend, trunc, convert, demote, promote, reinterpret (21 ops)
- [ ] **Control flow**: block/loop/if-else/br/br_if/br_table/return with label stack
- [ ] **Memory load/store**: little-endian, alignment, sign/zero extension, OOB trap
- [ ] **Call ops**: call, call_indirect (signature check, trap on mismatch)

### Validation (NOT STARTED)
- [ ] Type checking (single-pass)

## Next Task: Iteration 19

**Goal**: Implement i64 arithmetic and comparison operations in a new `exec_i64.rs` module across all three crates (w1/w2/w3), mirroring the `exec_i32.rs` pattern.

**Scope** (small, well-defined increment):
1. Create `exec_i64.rs` in each crate (w1/w2/w3) with a `pop_i64()` helper and `pub fn exec_i64(stack, instr)` that handles all 29 i64 ops:
   - **Unary** (4): I64Eqz (returns i32!), I64Clz, I64Ctz, I64Popcnt
   - **Comparison** (10): I64Eq, I64Ne, I64LtS, I64LtU, I64GtS, I64GtU, I64LeS, I64LeU, I64GeS, I64GeU (all return i32)
   - **Arithmetic** (5): I64Add, I64Sub, I64Mul, I64DivS, I64DivU
   - **Remainder** (2): I64RemS, I64RemU
   - **Bitwise** (3): I64And, I64Or, I64Xor
   - **Shifts/Rotates** (5): I64Shl, I64ShrS, I64ShrU, I64Rotl, I64Rotr
2. Add `pub mod exec_i64;` to each crate's `lib.rs`.
3. Wire i64 instruction dispatch in `exec.rs` `execute_frame()` (match arm delegating to `exec_i64::exec_i64()`), mirroring the i32 pattern.
4. Write differential tests in `tests/src/test_exec_i64.rs` (add to `tests/src/lib.rs`).

**Key spec semantics to respect** (from spec/Semantics.md):
- Division/remainder by zero → `IntegerDivideByZero` trap
- Signed division overflow (i64::MIN / -1) → `IntegerOverflow` trap
- Signed remainder with non-zero denominator never traps (even when corresponding division would)
- Shifts: count masked to least 6 significant bits (mod 64)
- Rotates: count treated as unsigned, effectively masked to 6 bits
- All comparison operators and I64Eqz return **i32** (1 = true, 0 = false), not i64

**Files to create**: `w1/src/exec_i64.rs`, `w2/src/exec_i64.rs`, `w3/src/exec_i64.rs`, `tests/src/test_exec_i64.rs`
**Files to modify**: `w1/src/lib.rs`, `w2/src/lib.rs`, `w3/src/lib.rs`, `w1/src/exec.rs`, `w2/src/exec.rs`, `w3/src/exec.rs`, `tests/src/lib.rs`

- [ ] Structured control flow validation
- [ ] Function signature matching
- [ ] Memory/table limit constraints (max 1 each in MVP)
- [ ] Import/export constraints
