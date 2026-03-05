# STATUS — WebAssembly MVP Interpreter

## Project Structure

- **w1, w2, w3**: Three independent Rust crate implementations of the same wasm MVP interpreter
- **tests**: Differential test crate that compares outputs across all three implementations
- **spec/**: Reference spec documents (MVP.md, BinaryEncoding.md, Modules.md, Semantics.md, etc.)

## Current State (as of commit 0ae296f on dev branch)

**All binary decoding is complete. All runtime data structures are implemented. Module instantiation is working. The execution engine handles basic instructions plus all i32, i64, and f32 arithmetic/comparison ops and global variable access.** 331 differential tests pass. Each crate (w1/w2/w3) has 34 source files including `exec.rs`, `exec_i32.rs`, `exec_i64.rs`, and `exec_f32.rs`. The `Vm` struct dispatches instructions in `execute_frame()`. The `exec_i32` module handles all 29 i32 ops, `exec_i64` handles all 29 i64 ops, and `exec_f32` handles all 20 f32 ops (unary, rounding, binary arithmetic, min/max, comparison) with IEEE 754-2008 semantics, NaN propagation, and ties-to-even rounding. `GetGlobal`/`SetGlobal` are wired up in `exec.rs` using module address indirection into the Store. **No f64 arithmetic/comparison, conversions, control flow, memory load/store, or call instructions are implemented yet.**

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
| 19 | i64 arithmetic/comparison ops (29 ops) in separate `exec_i64.rs` module mirroring exec_i32 pattern; 6-bit shift masking, i64 div/rem traps, all comparisons return i32 | `exec_i64.rs`, `exec.rs` | 322 |
| 20 | f32 arithmetic/comparison ops (20 ops) in separate `exec_f32.rs` module; IEEE 754 semantics, NaN propagation for min/max, ties-to-even nearest, comparisons return i32 | `exec_f32.rs`, `exec.rs` | 331 |

### Module Structure per Crate (w1/w2/w3)

Each crate has 34 source files in `src/`:
- **Types & values**: `types.rs`, `values.rs`, `opcode.rs`
- **Binary reader**: `binary.rs`, `error.rs`
- **Header & sections**: `module_header.rs`, `sections.rs`
- **Section decoders** (12): `decode_type.rs`, `decode_import.rs`, `decode_function.rs`, `decode_table.rs`, `decode_memory.rs`, `decode_global.rs`, `decode_export.rs`, `decode_start.rs`, `decode_element.rs`, `decode_code.rs`, `decode_data.rs`, `decode_init_expr.rs`
- **Instruction parsing**: `instruction.rs`
- **Module integration**: `module.rs`
- **Runtime data structures**: `trap.rs`, `memory.rs`, `table.rs`, `global.rs`
- **Runtime store & instances**: `store.rs`, `func_instance.rs`, `module_instance.rs`
- **Instantiation**: `instantiate.rs`
- **Execution engine**: `exec.rs`, `exec_i32.rs`, `exec_i64.rs`, `exec_f32.rs`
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
- [x] **i32 arithmetic + comparison** (29 ops): I32Add, I32Sub, I32Mul, I32DivS, I32DivU, I32RemS, I32RemU, I32And, I32Or, I32Xor, I32Shl, I32ShrU, I32ShrS, I32Rotl, I32Rotr, I32Clz, I32Ctz, I32Popcnt, I32Eqz, I32Eq, I32Ne, I32LtS, I32LtU, I32GtS, I32GtU, I32LeS, I32LeU, I32GeS, I32GeU
- [x] **i64 arithmetic + comparison** (29 ops): I64Add, I64Sub, I64Mul, I64DivS, I64DivU, I64RemS, I64RemU, I64And, I64Or, I64Xor, I64Shl, I64ShrS, I64ShrU, I64Rotl, I64Rotr, I64Clz, I64Ctz, I64Popcnt, I64Eqz, I64Eq, I64Ne, I64LtS, I64LtU, I64GtS, I64GtU, I64LeS, I64LeU, I64GeS, I64GeU
- [x] **f32 arithmetic + comparison** (20 ops): F32Add, F32Sub, F32Mul, F32Div, F32Abs, F32Neg, F32Copysign, F32Ceil, F32Floor, F32Trunc, F32Nearest, F32Sqrt, F32Min, F32Max, F32Eq, F32Ne, F32Lt, F32Gt, F32Le, F32Ge
- [ ] **f64 arithmetic + comparison** (20 ops): F64Add, F64Sub, F64Mul, F64Div, F64Abs, F64Neg, F64Copysign, F64Ceil, F64Floor, F64Trunc, F64Nearest, F64Sqrt, F64Min, F64Max, F64Eq, F64Ne, F64Lt, F64Gt, F64Le, F64Ge
- [ ] **Conversions + reinterpretations** (24 ops): wrap, extend, trunc, convert, demote, promote, reinterpret
- [ ] **Control flow**: block/loop/if-else/br/br_if/br_table/return with label stack
- [ ] **Memory load/store**: little-endian, alignment, sign/zero extension, OOB trap
- [ ] **Call ops**: call, call_indirect (signature check, trap on mismatch)

### Validation (NOT STARTED)
- [ ] Type checking (single-pass)

## Next Task: Iteration 21

**Goal**: Implement f64 arithmetic and comparison operations in a new `exec_f64.rs` module across all three crates (w1/w2/w3), mirroring the `exec_f32.rs` pattern exactly but for 64-bit floats.

**Scope** (small, well-defined increment):
1. Create `exec_f64.rs` in each crate (w1/w2/w3) with a `pop_f64()` helper and `pub fn exec_f64(stack: &mut Vec<Value>, instr: &Instruction) -> Result<(), Trap>` that handles all 20 f64 ops:
   - **Unary** (3+1): F64Abs, F64Neg, F64Sqrt + F64Copysign (binary)
   - **Rounding** (4): F64Ceil, F64Floor, F64Trunc, F64Nearest
   - **Binary arithmetic** (4): F64Add, F64Sub, F64Mul, F64Div
   - **Min/Max** (2): F64Min, F64Max (NaN-propagating, -0.0 < 0.0)
   - **Comparison** (6): F64Eq, F64Ne, F64Lt, F64Gt, F64Le, F64Ge (all return i32; unordered comparisons with NaN)
2. Add `pub mod exec_f64;` to each crate's `lib.rs`.
3. Wire f64 instruction dispatch in `exec.rs` `execute_frame()` (match arm delegating to `exec_f64::exec_f64()`), mirroring the f32 pattern.
4. Write differential tests in `tests/src/test_exec_f64.rs` (add to `tests/src/lib.rs`).

**Key spec semantics to respect** (from spec/Semantics.md):
- IEEE 754-2008 arithmetic with round-to-nearest ties-to-even
- `f64.min`/`f64.max`: if either operand is NaN, return NaN; treat -0.0 < 0.0
- `f64.nearest`: round to nearest integer, ties to even (Rust `f64::round_ties_even()` or manual)
- All 6 comparison operators return **i32** (1 = true, 0 = false); NaN operands are "unordered" (eq→false, ne→true, lt/gt/le/ge→false)
- `f64.copysign`: binary op taking magnitude from first operand, sign from second
- `f64.abs`, `f64.neg`: bitwise operations (no NaN canonicalization needed)

**Files to create**: `w1/src/exec_f64.rs`, `w2/src/exec_f64.rs`, `w3/src/exec_f64.rs`, `tests/src/test_exec_f64.rs`
**Files to modify**: `w1/src/lib.rs`, `w2/src/lib.rs`, `w3/src/lib.rs`, `w1/src/exec.rs`, `w2/src/exec.rs`, `w3/src/exec.rs`, `tests/src/lib.rs`

### Remaining After Iteration 21
- [ ] Conversions + reinterpretations (24 ops)
- [ ] Control flow (block/loop/if-else/br/br_if/br_table with label stack)
- [ ] Memory load/store
- [ ] Call ops (call, call_indirect)
- [ ] Structured control flow validation
- [ ] Function signature matching
- [ ] Memory/table limit constraints (max 1 each in MVP)
- [ ] Import/export constraints
