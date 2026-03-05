# STATUS — WebAssembly MVP Interpreter

## Project Structure

- **w1, w2, w3**: Three independent Rust crate implementations of the same wasm MVP interpreter
- **tests**: Differential test crate that compares outputs across all three implementations
- **spec/**: Reference spec documents (MVP.md, BinaryEncoding.md, Modules.md, Semantics.md, etc.)

## Current State (as of commit 14e85f1 on dev branch)

**All binary decoding is complete. Four runtime data structures — Trap, Memory, Table, GlobalInstance — are implemented.** 247 differential tests pass. Each crate (w1/w2/w3) has 26 source files. No execution engine, Store, ModuleInstance, or module instantiation exists yet.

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
| 13 | Table struct (runtime table instance: Option<u32> elements, bounds-checked get/set, grow, OOB/uninitialized traps) | `table.rs` | 234 |
| 14 | GlobalInstance struct (Value + mutability flag, get/set with immutability guard & type mismatch trap) | `global.rs` | 247 |

### Module Structure per Crate (w1/w2/w3)

Each crate has 26 source files in `src/`:
- **Types & values**: `types.rs`, `values.rs`, `opcode.rs`
- **Binary reader**: `binary.rs`, `error.rs`
- **Header & sections**: `module_header.rs`, `sections.rs`
- **Section decoders** (12): `decode_type.rs`, `decode_import.rs`, `decode_function.rs`, `decode_table.rs`, `decode_memory.rs`, `decode_global.rs`, `decode_export.rs`, `decode_start.rs`, `decode_element.rs`, `decode_code.rs`, `decode_data.rs`, `decode_init_expr.rs`
- **Instruction parsing**: `instruction.rs`
- **Module integration**: `module.rs`
- **Runtime**: `trap.rs`, `memory.rs`, `table.rs`, `global.rs`
- **Entry point**: `lib.rs`

### Key Types Already Defined

- `Value`: I32(i32), I64(i64), F32(f32), F64(f64) — with `value_type()`, `default_for()`
- `Module`: types, imports, functions, tables, memories, globals, exports, start, elements, code, data
- `FunctionBody`: locals: Vec<(u32, ValueType)>, code: Vec<u8>
- `Instruction`: ~170 variants covering all MVP opcodes with typed immediates
- `InitExpr`: I32Const, I64Const, F32Const, F64Const, GetGlobal
- `Trap`: Unreachable, IntegerOverflow, IntegerDivideByZero, InvalidConversionToInteger, UndefinedElement, UninitializedElement, IndirectCallTypeMismatch, MemoryAccessOutOfBounds, UndefinedMemory, CallStackExhausted, Other(String)
- `Memory`: page-based linear memory (64 KiB pages), with `new()`, `page_count()`, `grow()`, `read_bytes()`, `write_bytes()`, typed LE readers/writers (u8/i8/u16/i16/u32/i32/u64/i64/f32/f64)
- `Table`: runtime table with `new()`, `size()`, `get()`, `set()`, `grow()`, OOB traps via UndefinedElement, uninitialized traps via UninitializedElement
- `GlobalInstance`: runtime global variable with `new()`, `get()`, `set()` (immutability guard + type mismatch trap), `is_mutable()`, `value_type()`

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

### Execution Engine (NOT STARTED)
- [ ] **Store + ModuleInstance + FuncInstance**: runtime store holding memories, tables, globals, functions; ModuleInstance tying a decoded Module to its runtime instances; FuncInstance pairing a function body with its owning module's types
- [ ] **Module instantiation**: resolve imports, evaluate global init exprs, copy data/element segments into memory/table, call start function
- [ ] **Value stack + call frames**: operand stack, locals, call/return
- [ ] **Control flow**: block/loop/if-else/br/br_if/br_table/return with label stack
- [ ] **Integer arithmetic**: i32/i64 add/sub/mul/div/rem/and/or/xor/shl/shr/rotl/rotr/clz/ctz/popcnt/eqz
- [ ] **Integer comparison**: eq/ne/lt/gt/le/ge (signed + unsigned)
- [ ] **Floating point arithmetic**: f32/f64 add/sub/mul/div/sqrt/min/max/ceil/floor/trunc/nearest/abs/neg/copysign
- [ ] **Floating point comparison**: eq/ne/lt/gt/le/ge
- [ ] **Conversions + reinterpretations**: wrap, extend, trunc, convert, demote, promote, reinterpret (21 ops)
- [ ] **Memory load/store**: little-endian, alignment, sign/zero extension, OOB trap
- [ ] **Parametric ops**: drop, select
- [ ] **Variable ops**: get_local, set_local, tee_local, get_global, set_global
- [ ] **Call ops**: call, call_indirect (signature check, trap on mismatch)

### Validation (NOT STARTED)
- [ ] Type checking (single-pass)
- [ ] Structured control flow validation
- [ ] Function signature matching
- [ ] Memory/table limit constraints (max 1 each in MVP)
- [ ] Import/export constraints

---

## Next Task

**Iteration 15 — Store, ModuleInstance, and FuncInstance structs**

Now that all four individual runtime data structures (Trap, Memory, Table, GlobalInstance) exist, the next step is to define the **runtime store** and **module instance** types that compose them. This is the bridge between the decoded `Module` and the execution engine — no instructions can be executed until there is a `ModuleInstance` holding the runtime state.

### What to build

- **`Store`**: The top-level runtime state container. Holds `Vec<Memory>`, `Vec<Table>`, `Vec<GlobalInstance>`, and `Vec<FuncInstance>`. Provides allocation methods (`alloc_memory`, `alloc_table`, `alloc_global`, `alloc_func`) that push an instance and return its index.
- **`FuncInstance`**: Represents a callable function at runtime. Holds a reference to its `FuncType` (signature), the index of its owning module instance, and its `FunctionBody` (locals + code bytes). Distinguished from host/imported functions (which can be a separate variant or handled later).
- **`ModuleInstance`**: The instantiated view of a decoded `Module`. Holds index vectors into the Store: `func_addrs: Vec<u32>`, `table_addrs: Vec<u32>`, `mem_addrs: Vec<u32>`, `global_addrs: Vec<u32>`, plus the module's `types: Vec<FuncType>` and `exports`.

### New file per crate (w1, w2, w3)

- `store.rs` — Store, FuncInstance, ModuleInstance

### Scope constraints

- No instantiation logic yet (that's iteration 16) — just the struct definitions, constructors, and accessors.
- Tests: construct a Store, allocate memories/tables/globals/functions, read them back via ModuleInstance index indirection. ~10-15 differential tests.

### Design

```rust
use crate::values::Value;
use crate::types::ValueType;
use crate::trap::Trap;

/// A runtime global variable instance.
pub struct GlobalInstance {
    value: Value,
    mutable: bool,
}

impl GlobalInstance {
    /// Create a new global with the given initial value and mutability.
    pub fn new(value: Value, mutable: bool) -> Self;

    /// Get the current value.
    pub fn get(&self) -> Value;

    /// Set the value. Returns Err if the global is immutable or type mismatches.
    pub fn set(&mut self, value: Value) -> Result<(), Trap>;

    /// Whether this global is mutable.
    pub fn is_mutable(&self) -> bool;

    /// The value type of this global.
    pub fn value_type(&self) -> ValueType;
}
```

### Behavior

- `GlobalInstance::new(value, mutable)`: stores value and mutability flag.
- `GlobalInstance::get()`: returns the current value.
- `GlobalInstance::set(value)`: if immutable, return `Err(Trap::Other("immutable global".into()))`. If value's type doesn't match the global's type, return `Err(Trap::Other("type mismatch".into()))`. Otherwise update value.
- `GlobalInstance::is_mutable()`: returns the mutability flag.
- `GlobalInstance::value_type()`: returns `self.value.value_type()`.

### Differential test plan (~8–10 new tests in `test_global_instance.rs`)

**Creation & get:**
- Create i32 mutable global with value 42 → get returns I32(42)
- Create i64 immutable global → get returns correct value
- Create f32/f64 globals → get returns correct values

**Set:**
- Set mutable i32 global to new value → get returns new value
- Set immutable global → Err(Trap)
- Set mutable global with wrong type → Err(Trap)

**Mutability & type queries:**
- is_mutable() returns true/false correctly
- value_type() returns correct type for each variant

### Complexity

Very small increment. GlobalInstance is ~30–50 lines per crate, tests ~80–120 lines. Zero risk. Completes the standalone runtime data structures before Store/ModuleInstance composition.

### Why GlobalInstance next?

1. It's the last standalone runtime data structure needed before Store/ModuleInstance.
2. Memory and Table are done; GlobalInstance completes the trio of runtime instances that a Store holds.
3. Building blocks first, composition second — Store/ModuleInstance can then reference all three.
