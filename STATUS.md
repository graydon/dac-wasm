# STATUS — WebAssembly MVP Interpreter

## Project Structure

- **w1, w2, w3**: Three independent Rust crate implementations of the same wasm MVP interpreter
- **tests**: Differential test crate that compares outputs across all three implementations
- **spec/**: Reference spec documents (MVP.md, BinaryEncoding.md, Modules.md, Semantics.md, etc.)

## Current State (as of commit 4305566 on dev branch)

**All binary decoding, runtime data structures, module instantiation, and the execution engine for all arithmetic/comparison/conversion ops are complete.** 349 differential tests pass across 22 iterations. Each crate (w1/w2/w3) has 36 source files. The `Vm::execute_frame()` dispatch loop handles: Nop, Unreachable, End, Return, Drop, Select, const ops, Get/Set/TeeLocal, Get/SetGlobal, 29 i32 ops, 29 i64 ops, 20 f32 ops, 20 f64 ops, and 25 conversion/reinterpret ops. All unmatched instructions hit the `_ => Trap::Other("unimplemented instruction")` fallthrough. **Memory load/store (23 ops + CurrentMemory + GrowMemory), control flow (Block/Loop/If/Else/Br/BrIf/BrTable), and call ops (Call/CallIndirect) are not yet implemented.**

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

### Module Structure per Crate (w1/w2/w3)

Each crate has 36 source files in `src/`:
- **Types & values**: `types.rs`, `values.rs`, `opcode.rs`
- **Binary reader**: `binary.rs`, `error.rs`
- **Header & sections**: `module_header.rs`, `sections.rs`
- **Section decoders** (12): `decode_type.rs`, `decode_import.rs`, `decode_function.rs`, `decode_table.rs`, `decode_memory.rs`, `decode_global.rs`, `decode_export.rs`, `decode_start.rs`, `decode_element.rs`, `decode_code.rs`, `decode_data.rs`, `decode_init_expr.rs`
- **Instruction parsing**: `instruction.rs`
- **Module integration**: `module.rs`
- **Runtime data structures**: `trap.rs`, `memory.rs`, `table.rs`, `global.rs`
- **Runtime store & instances**: `store.rs`, `func_instance.rs`, `module_instance.rs`
- **Instantiation**: `instantiate.rs`
- **Execution engine**: `exec.rs`, `exec_i32.rs`, `exec_i64.rs`, `exec_f32.rs`, `exec_f64.rs`, `exec_conv.rs`
- **Entry point**: `lib.rs`

### Key Types Already Defined

- `Value`: I32(i32), I64(i64), F32(f32), F64(f64) — with `value_type()`, `default_for()`
- `Module`: types, imports, functions, tables, memories, globals, exports, start, elements, code, data
- `FunctionBody`: locals (vec of LocalEntry {count, value_type}), code: Vec<u8>
- `Instruction`: ~170 variants covering all MVP opcodes; `MemArg { align: u32, offset: u32 }` for load/store immediates
- `InitExpr`: I32Const, I64Const, F32Const, F64Const, GlobalGet
- `Trap`: Unreachable, IntegerOverflow, IntegerDivideByZero, InvalidConversionToInteger, UndefinedElement, UninitializedElement, IndirectCallTypeMismatch, MemoryAccessOutOfBounds, UndefinedMemory, CallStackExhausted, Other(String)
- `Memory`: page-based linear memory (64 KiB pages), with `new(min, max)`, `page_count()`, `grow(delta) -> i32`, `read_bytes(offset, len)`, `write_bytes(offset, data)`, typed LE readers: `read_u8/i8/u16_le/i16_le/u32_le/i32_le/u64_le/i64_le/f32_le/f64_le(offset)`, typed LE writers: `write_u8/i8/u16_le/i16_le/u32_le/i32_le/u64_le/i64_le/f32_le/f64_le(offset, value)` — all return `Result<_, Trap>` with `MemoryAccessOutOfBounds` on OOB
- `Table`: runtime table with `new()`, `size()`, `get()`, `set()`, `grow()`, OOB traps
- `GlobalInstance`: runtime global variable with `new()`, `get()`, `set()` (immutability guard + type mismatch trap), `is_mutable()`, `value_type()`
- `Store`: runtime container with `Vec<Memory>`, `Vec<Table>`, `Vec<GlobalInstance>`, `Vec<FuncInstance>`; `add_memory/table/global/func()` returning indices; `memory/table/global/func()` and `memory_mut/table_mut/global_mut()` accessors
- `FuncInstance`: enum with `Local { type_idx, module_idx, code: Vec<Instruction> }` and `Host { type_idx, name }`; `type_index()` accessor
- `ModuleInstance`: holds `types: Vec<FuncType>`, `func_addrs/table_addrs/memory_addrs/global_addrs: Vec<u32>`, `export_map`, `start_func: Option<u32>`; `func_addr(idx)`, `table_addr(idx)`, `memory_addr(idx)`, `global_addr(idx)` → `Option<u32>`; `find_export(name)` → `Option<(ExternalKind, u32)>`
- `instantiate(&Module, &mut Store) -> Result<ModuleInstance, Trap>`: allocates all runtime entities, evaluates global init exprs, copies data/element segments
- `Vm`: holds `stack: Vec<Value>`, `frames: Vec<Frame>`, `store: Store`, `modules: Vec<ModuleInstance>`; `new()`, `invoke(func_addr, args) -> Result<Vec<Value>, Trap>`, `execute_frame() -> Result<(), Trap>`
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
- [x] **Execution skeleton**: `Vm`, `Frame`, `invoke()`, `execute_frame()` dispatch; Nop, Unreachable, End/Return, const ops, Drop, Select
- [x] **Variable ops**: GetLocal, SetLocal, TeeLocal, GetGlobal, SetGlobal
- [x] **i32 arithmetic + comparison** (29 ops)
- [x] **i64 arithmetic + comparison** (29 ops)
- [x] **f32 arithmetic + comparison** (20 ops)
- [x] **f64 arithmetic + comparison** (20 ops)
- [x] **Conversions + reinterpretations** (25 ops): wrap, extend, trunc, convert, demote, promote, reinterpret
- [ ] **Memory load/store** (25 ops): 14 loads + 9 stores + CurrentMemory + GrowMemory
- [ ] **Control flow**: Block/Loop/If/Else/Br/BrIf/BrTable with label stack
- [ ] **Call ops**: Call, CallIndirect (signature check, trap on mismatch)

### Validation (NOT STARTED)
- [ ] Type checking (single-pass)

## Next Task: Iteration 23

**Goal**: Implement all 25 memory load/store ops plus `CurrentMemory` and `GrowMemory` in a new `exec_mem.rs` module across all three crates (w1/w2/w3), following the same exec module delegation pattern.

**Why memory before control flow**: Memory ops are pure stack-to-stack (pop address, push/pop value) with no new structural concepts; the `Memory` struct already exposes all needed typed LE readers/writers. Control flow requires a label stack, `Block`/`Loop`/`If` nesting tracking, and branch-target resolution — a larger conceptual change.

**Scope** (small, well-defined increment — no new data structures, wires existing `Memory` API into dispatch):
1. Create `exec_mem.rs` in each crate with `pub fn exec_mem(stack: &mut Vec<Value>, store: &mut Store, module: &ModuleInstance, instr: &Instruction) -> Result<(), Trap>` handling 25 ops:
   - **Loads** (14): I32Load, I64Load, F32Load, F64Load, I32Load8S, I32Load8U, I32Load16S, I32Load16U, I64Load8S, I64Load8U, I64Load16S, I64Load16U, I64Load32S, I64Load32U — pop i32 address, compute `effective_addr = address as u32 + memarg.offset` (trap on u32 overflow → OOB), call `Memory::read_*` method, push result as appropriate `Value`
   - **Stores** (9): I32Store, I64Store, F32Store, F64Store, I32Store8, I32Store16, I64Store8, I64Store16, I64Store32 — pop value then pop i32 address, compute effective_addr, call `Memory::write_*` method (no push)
   - **CurrentMemory** (1): push `i32` page count via `Memory::page_count()`
   - **GrowMemory** (1): pop i32 delta, call `Memory::grow(delta)`, push i32 result (previous page count or -1)
2. Helper inside `exec_mem.rs`: `fn get_memory<'a>(store: &'a mut Store, module: &ModuleInstance) -> Result<&'a mut Memory, Trap>` — resolves `module.memory_addr(0)` → `store.memory_mut(addr)`, returns `Trap::UndefinedMemory` on failure.
3. Helper: `fn effective_addr(base: u32, offset: u32) -> Result<u32, Trap>` — `base.checked_add(offset).ok_or(Trap::MemoryAccessOutOfBounds)`.
4. Add `pub mod exec_mem;` to each crate's `lib.rs`.
5. Wire memory instruction dispatch in `exec.rs` `execute_frame()` (match arm delegating to `exec_mem::exec_mem(&mut self.stack, &mut self.store, module, &instr)` — note: must extract `module_idx` from frame before the call to avoid borrow conflicts).
6. Write differential tests in `tests/src/test_exec_mem.rs` (add to `tests/src/lib.rs`).

**Key spec semantics** (from spec/Semantics.md §Linear Memory Accesses, §Addressing, §Out of Bounds, §Resizing):
- Effective address = `(address operand as u32) + (memarg.offset as u32)`; infinite-precision sum means OOB if addition overflows u32
- Load pops i32 address, pushes typed value; store pops value then i32 address, pushes nothing
- Integer sub-word loads: sign-extend (`load8_s`, `load16_s`, `load32_s`) or zero-extend (`load8_u`, `load16_u`, `load32_u`)
- Integer sub-word stores: wrap/truncate low bytes (`store8`, `store16`, `store32`)
- All accesses are little-endian; alignment hint is ignored for correctness (misaligned access is valid, just slower)
- Out of bounds access traps with `MemoryAccessOutOfBounds`
- `grow_memory`: operand is unsigned page delta; returns previous page count as i32, or -1 on failure
- `current_memory`: returns current page count as i32
- MVP: exactly one default memory (index 0)

**Existing Memory API to use** (all in `memory.rs`, all return `Result<_, Trap>`):
- Reads: `read_u8(off)`, `read_i8(off)`, `read_u16_le(off)`, `read_i16_le(off)`, `read_u32_le(off)`, `read_i32_le(off)`, `read_u64_le(off)`, `read_i64_le(off)`, `read_f32_le(off)`, `read_f64_le(off)`
- Writes: `write_u8(off,v)`, `write_i8(off,v)`, `write_u16_le(off,v)`, `write_i16_le(off,v)`, `write_u32_le(off,v)`, `write_i32_le(off,v)`, `write_u64_le(off,v)`, `write_i64_le(off,v)`, `write_f32_le(off,v)`, `write_f64_le(off,v)`
- `page_count() -> u32`, `grow(delta: u32) -> i32`

**Files to create**: `w1/src/exec_mem.rs`, `w2/src/exec_mem.rs`, `w3/src/exec_mem.rs`, `tests/src/test_exec_mem.rs`
**Files to modify**: `w1/src/lib.rs`, `w2/src/lib.rs`, `w3/src/lib.rs`, `w1/src/exec.rs`, `w2/src/exec.rs`, `w3/src/exec.rs`, `tests/src/lib.rs`

### Remaining After Iteration 23
- [ ] Control flow (Block/Loop/If/Else/Br/BrIf/BrTable with label stack — requires adding `Label` struct to `Frame` or `Vm`)
- [ ] Call ops (Call, CallIndirect)
- [ ] Validation (type checking)
