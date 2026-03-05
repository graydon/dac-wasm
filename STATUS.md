# STATUS — WebAssembly MVP Interpreter

## Project Structure

- **w1, w2, w3**: Three independent Rust crate implementations of the same wasm MVP interpreter
- **tests**: Differential test crate that compares outputs across all three implementations
- **spec/**: Reference spec documents (MVP.md, BinaryEncoding.md, Modules.md, Semantics.md, etc.)

## Current State (as of commit cfaff63 on dev branch)

**All binary decoding is complete. All runtime data structures are implemented. Module instantiation is working. A basic execution engine skeleton exists.** 298 differential tests pass. Each crate (w1/w2/w3) has 31 source files (30 + exec.rs). The `Vm` struct has a value stack, frame stack, store, and module instances. `invoke()` pushes a frame and calls `execute_frame()`, which dispatches instructions in a loop. Currently implemented instructions: `Nop`, `Unreachable`, `I32Const`, `I64Const`, `F32Const`, `F64Const`, `Drop`, `Select`, `Return`, `End`, `GetLocal`, `SetLocal`, `TeeLocal`. All other instructions hit the `_ => unimplemented` catch-all and trap. **No arithmetic, comparison, bitwise, or global variable operations are wired up yet.**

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

### Module Structure per Crate (w1/w2/w3)

Each crate has 31 source files in `src/`:
- **Types & values**: `types.rs`, `values.rs`, `opcode.rs`
- **Binary reader**: `binary.rs`, `error.rs`
- **Header & sections**: `module_header.rs`, `sections.rs`
- **Section decoders** (12): `decode_type.rs`, `decode_import.rs`, `decode_function.rs`, `decode_table.rs`, `decode_memory.rs`, `decode_global.rs`, `decode_export.rs`, `decode_start.rs`, `decode_element.rs`, `decode_code.rs`, `decode_data.rs`, `decode_init_expr.rs`
- **Instruction parsing**: `instruction.rs`
- **Module integration**: `module.rs`
- **Runtime data structures**: `trap.rs`, `memory.rs`, `table.rs`, `global.rs`
- **Runtime store & instances**: `store.rs`, `func_instance.rs`, `module_instance.rs`
- **Instantiation**: `instantiate.rs`
- **Execution engine**: `exec.rs`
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
- [ ] **Variable ops (global)**: GetGlobal, SetGlobal
- [ ] **i32 arithmetic**: I32Add, I32Sub, I32Mul, I32DivS, I32DivU, I32RemS, I32RemU, I32And, I32Or, I32Xor, I32Shl, I32ShrU, I32ShrS, I32Rotl, I32Rotr, I32Clz, I32Ctz, I32Popcnt, I32Eqz
- [ ] **i32 comparison**: I32Eq, I32Ne, I32LtS, I32LtU, I32GtS, I32GtU, I32LeS, I32LeU, I32GeS, I32GeU
- [ ] **i64 arithmetic + comparison**: (same ops as i32, for 64-bit)
- [ ] **Floating point arithmetic**: f32/f64 add/sub/mul/div/sqrt/min/max/ceil/floor/trunc/nearest/abs/neg/copysign
- [ ] **Floating point comparison**: f32/f64 eq/ne/lt/gt/le/ge
- [ ] **Conversions + reinterpretations**: wrap, extend, trunc, convert, demote, promote, reinterpret (21 ops)
- [ ] **Control flow**: block/loop/if-else/br/br_if/br_table/return with label stack
- [ ] **Memory load/store**: little-endian, alignment, sign/zero extension, OOB trap
- [ ] **Call ops**: call, call_indirect (signature check, trap on mismatch)

### Validation (NOT STARTED)
- [ ] Type checking (single-pass)

## Next Task: Iteration 18

**Goal**: Implement i32 arithmetic and comparison operations in `exec.rs` across all three crates (w1/w2/w3), plus `GetGlobal`/`SetGlobal`.

**Scope** (small, well-defined increment):
1. Add `GetGlobal(idx)` and `SetGlobal(idx)` dispatch arms in `execute_frame()` — look up the global in the store via the module's `global_addrs` indirection, call `get()`/`set()` on `GlobalInstance`.
2. Add all **i32 arithmetic** dispatch arms (19 ops): I32Add, I32Sub, I32Mul, I32DivS, I32DivU, I32RemS, I32RemU, I32And, I32Or, I32Xor, I32Shl, I32ShrU, I32ShrS, I32Rotl, I32Rotr, I32Clz, I32Ctz, I32Popcnt, I32Eqz. Use wrapping arithmetic for sign-agnostic ops; trap on div/rem by zero and signed overflow (INT32_MIN / -1). Shifts mask count to 5 bits. Comparisons return i32 (0 or 1).
3. Add all **i32 comparison** dispatch arms (10 ops): I32Eq, I32Ne, I32LtS, I32LtU, I32GtS, I32GtU, I32LeS, I32LeU, I32GeS, I32GeU.
4. Write differential tests covering: basic add/sub/mul, division by zero trap, signed overflow trap, rem edge cases, all comparison ops, shifts/rotates, clz/ctz/popcnt/eqz, GetGlobal/SetGlobal.

**Key spec semantics to respect** (from spec/Semantics.md):
- Division/remainder by zero → `IntegerDivideByZero` trap
- Signed division overflow (i32::MIN / -1) → `IntegerOverflow` trap
- Signed remainder with non-zero denominator never traps (even when corresponding division would)
- Shifts: count masked to least 5 significant bits
- Rotates: count treated as unsigned, effectively masked to 5 bits
- All comparison operators return i32 (1 = true, 0 = false)

**Files to modify**: `w1/src/exec.rs`, `w2/src/exec.rs`, `w3/src/exec.rs`, `tests/src/test_exec.rs`, `tests/src/lib.rs` (if needed)
- [ ] Structured control flow validation
- [ ] Function signature matching
- [ ] Memory/table limit constraints (max 1 each in MVP)
- [ ] Import/export constraints

## Next Task: Iteration 17

**Execution engine skeleton** — Add an `execute.rs` module to each crate (w1/w2/w3) containing:

1. A `Frame` struct holding: `locals: Vec<Value>`, `instructions: Vec<Instruction>` (or a reference/slice), `pc: usize` (program counter), `return_arity: usize` (0 or 1 in MVP).
2. A public `execute(store: &mut Store, instance: &ModuleInstance, func_addr: u32, args: Vec<Value>) -> Result<Option<Value>, Trap>` function that:
   - Looks up the `FuncInstance::Local` from the Store
   - Resolves the `FuncType` from the ModuleInstance types
   - Initializes locals (args + zero-initialized declared locals)
   - Runs an instruction dispatch loop over the function's instruction list
   - Handles: `Unreachable` (trap), `Nop` (no-op), `I32Const`/`I64Const`/`F32Const`/`F64Const` (push), `Drop` (pop), `Select` (ternary), `End`/`Return` (pop return value if arity=1, return)
3. **Wire up instantiation**: change `instantiate()` to parse each `FunctionBody.code` bytecode through `parse_instructions()` and store the resulting `Vec<Instruction>` in `FuncInstance::Local.code` instead of `Vec::new()`.
4. Differential tests: invoke simple functions through `execute()` and compare results across w1/w2/w3. Test cases: empty void function, function returning i32 const, drop+const, select, unreachable trap.

---

## Next Task

**Iteration 16 — Module instantiation (no imports, no start call)**

The bridge between the decoded `Module` and a live runtime. Given a decoded `Module` and a `&mut Store`, produce a `ModuleInstance` with all runtime instances allocated.

### What to build

Add an `instantiate(module: &Module, store: &mut Store) -> Result<ModuleInstance, Trap>` function (new file `instantiate.rs` per crate) that:

1. **Add FuncInstance to Store** (prerequisite): add `funcs: Vec<FuncInstance>` to Store with `add_func()` / `func()` / `func_mut()` accessors, mirroring the existing memory/table/global pattern.
2. **Allocate functions**: for each code body in `module.code`, create a `FuncInstance::Local` with the corresponding type index from `module.functions[i]` and parsed instructions, add to Store.
3. **Allocate memories**: for each memory type in `module.memories`, create `Memory::new(min, max)` and `store.add_memory()`.
4. **Allocate tables**: for each table type in `module.tables`, create `Table::new(min, max)` and `store.add_table()`.
5. **Allocate globals**: for each `GlobalEntry` in `module.globals`, evaluate its `InitExpr` to get the initial `Value` (only const ops — I32Const/I64Const/F32Const/F64Const), create `GlobalInstance::new(value, mutable)`, and `store.add_global()`.
6. **Copy data segments**: for each `DataSegment`, evaluate its offset `InitExpr` to get an i32 offset, then write bytes into the appropriate memory.
7. **Copy element segments**: for each `ElementSegment`, evaluate its offset `InitExpr` to get an i32 offset, then set table entries for each function index.
8. **Wire exports**: copy `module.exports` into `ModuleInstance.export_map`.
9. **Record start**: copy `module.start` into `ModuleInstance.start_func` (but do NOT execute it).

### Scope constraints

- No import resolution (modules with imports return an error).
- No start function execution (just record it).
- Init expression evaluation limited to const ops (I32Const, I64Const, F32Const, F64Const). GetGlobal deferred.
- ~15–20 new differential tests: instantiate minimal modules, verify memories/tables/globals/data/elements are correctly populated in the Store.
