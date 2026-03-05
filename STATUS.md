# STATUS — WebAssembly MVP Interpreter

## Project Structure

- **w1, w2, w3**: Three independent Rust crate implementations of the same wasm MVP interpreter
- **tests**: Differential test crate that compares outputs across all three implementations
- **spec/**: Reference spec documents (MVP.md, BinaryEncoding.md, Modules.md, Semantics.md, etc.)

## Current State (as of commit d211f0a on dev branch)

**All binary decoding is complete. The first two runtime components — `Trap` enum and `Memory` struct — are implemented.** 223 differential tests pass. Each crate (w1/w2/w3) has 24 source files. No execution engine, store, table, or module instantiation exists yet.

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

### Module Structure per Crate (w1/w2/w3)

Each crate has 24 source files in `src/`:
- **Types & values**: `types.rs`, `values.rs`, `opcode.rs`
- **Binary reader**: `binary.rs`, `error.rs`
- **Header & sections**: `module_header.rs`, `sections.rs`
- **Section decoders** (12): `decode_type.rs`, `decode_import.rs`, `decode_function.rs`, `decode_table.rs`, `decode_memory.rs`, `decode_global.rs`, `decode_export.rs`, `decode_start.rs`, `decode_element.rs`, `decode_code.rs`, `decode_data.rs`, `decode_init_expr.rs`
- **Instruction parsing**: `instruction.rs`
- **Module integration**: `module.rs`
- **Runtime**: `trap.rs`, `memory.rs`
- **Entry point**: `lib.rs`

### Key Types Already Defined

- `Value`: I32(i32), I64(i64), F32(f32), F64(f64) — with `value_type()`, `default_for()`
- `Module`: types, imports, functions, tables, memories, globals, exports, start, elements, code, data
- `FunctionBody`: locals: Vec<(u32, ValueType)>, code: Vec<u8>
- `Instruction`: ~170 variants covering all MVP opcodes with typed immediates
- `InitExpr`: I32Const, I64Const, F32Const, F64Const, GetGlobal
- `Trap`: Unreachable, IntegerOverflow, IntegerDivideByZero, InvalidConversionToInteger, UndefinedElement, UninitializedElement, IndirectCallTypeMismatch, MemoryAccessOutOfBounds, UndefinedMemory, CallStackExhausted, Other(String)
- `Memory`: page-based linear memory (64 KiB pages), with `new()`, `page_count()`, `grow()`, `read_bytes()`, `write_bytes()`, typed LE readers/writers (u8/i8/u16/i16/u32/i32/u64/i64/f32/f64)

## Full MVP Scope Checklist

### Decoding Layer (COMPLETE)
- [x] Core types (ValueType, BlockType, FuncType, Limits, etc.)
- [x] LEB128 encode/decode
- [x] Module header validation
- [x] Section parsing with ordering validation
- [x] All 11 section decoders
- [x] Module struct + decode_module()
- [x] Instruction enum + parse_instructions()

### Runtime / Execution Layer (IN PROGRESS)
- [x] **Trap enum**: 11 named variants + Other(String), Display impl
- [x] **Linear memory**: page-based (64 KiB pages), grow, OOB traps, typed LE read/write
- [ ] **Table**: Vec<Option<u32>> of function indices, bounds-checked get/set, grow, OOB traps
- [ ] **Runtime store types**: Store, ModuleInstance, FuncInstance, GlobalInstance
- [ ] **Module instantiation**: resolve imports, init globals, copy data/element segments, call start function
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

### Validation (NOT STARTED)
- [ ] Type checking (single-pass)
- [ ] Structured control flow validation
- [ ] Function signature matching
- [ ] Memory/table limit constraints (max 1 each in MVP)
- [ ] Import/export constraints

---

## Next Task

**Iteration 13 — Table (runtime table instance)**

Implement the runtime `Table` struct — the MVP analogue of `Memory` but for function references. In the MVP, a table holds `Option<u32>` entries (function indices); `None` represents an uninitialized slot. This is self-contained and parallels the Memory iteration.

### New file per crate (w1, w2, w3)

- `table.rs` — runtime table instance

### Design

```rust
use crate::trap::Trap;

/// WebAssembly table instance (MVP: anyfunc elements only).
/// Each slot holds an optional function index. None = uninitialized.
pub struct Table {
    elements: Vec<Option<u32>>,
    max: Option<u32>,
}

impl Table {
    /// Create a table with `initial` slots (all None) and optional max.
    pub fn new(initial: u32, max: Option<u32>) -> Self;

    /// Current number of elements.
    pub fn size(&self) -> u32;

    /// Get the function index at the given index. Traps on OOB or uninitialized.
    pub fn get(&self, index: u32) -> Result<u32, Trap>;

    /// Set the function index at the given index. Traps on OOB.
    pub fn set(&mut self, index: u32, func_index: Option<u32>) -> Result<(), Trap>;

    /// Grow by `delta` elements (initialized to None). Returns old size or -1 on failure.
    pub fn grow(&mut self, delta: u32) -> i32;
}
```

### Behavior

- `Table::new(initial, max)`: creates `initial` slots, all `None`. If `max` is Some and `initial > max`, clamp or return sensible default (match Memory pattern).
- `Table::get(index)`: if `index >= elements.len()`, return `Err(Trap::TableOutOfBounds)` (use existing `UndefinedElement` or add `TableAccessOutOfBounds` — match existing Trap variants). If slot is `None`, return `Err(Trap::UninitializedElement)`.
- `Table::set(index, value)`: if `index >= elements.len()`, return `Err(Trap::UndefinedElement)`. Otherwise set slot.
- `Table::grow(delta)`: if `size + delta > max` (or impl cap), return -1. Otherwise extend with `None`, return old size.

### Trap variant mapping

The existing `Trap` enum already has the needed variants:
- `UndefinedElement` — table index OOB
- `UninitializedElement` — slot is None

### Differential test plan (~10–12 new tests in `test_table.rs`)

**Table creation:**
- Create with 10 slots → size is 10, all get() return UninitializedElement
- Create with 0 slots → size is 0

**Table get/set:**
- Set index 3 to Some(42), get index 3 → Ok(42)
- Get index out of bounds → Err(UndefinedElement)
- Set index out of bounds → Err(UndefinedElement)
- Get uninitialized slot → Err(UninitializedElement)
- Set to None, then get → Err(UninitializedElement)

**Table grow:**
- Grow from 5 to 10 → returns 5, new size is 10, new slots uninitialized
- Grow past max → returns -1, size unchanged
- Grow by 0 → returns current size

**Interaction:**
- Set values, grow, old values preserved, new slots uninitialized

### Complexity

Small increment. Table is self-contained — no dependency on other runtime components. The struct is ~50–80 lines per crate, tests ~100–150 lines. Very low risk. Mirrors the Memory pattern closely.

### Why Table next?

1. It's the last standalone runtime data structure (Memory is done, Table is the other one).
2. After Table, the next step is Store/ModuleInstance which *contains* Memory + Table + globals.
3. Building blocks first, composition second — avoids forward references.
