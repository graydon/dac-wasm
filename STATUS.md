# STATUS — WebAssembly MVP Interpreter

## Project Structure

- **w1, w2, w3**: Three independent Rust crate implementations of the same wasm MVP interpreter
- **tests**: Differential test crate that compares outputs across all three implementations
- **spec/**: Reference spec documents (MVP.md, BinaryEncoding.md, Modules.md, Semantics.md, etc.)

## Current State (as of commit 5cefe0b on dev branch)

**All binary decoding and instruction parsing is complete.** 203 differential tests pass. The project can parse any valid MVP wasm binary into a fully structured `Module` containing decoded `Instruction` sequences. No runtime/execution code exists yet.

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

### Module Structure per Crate (w1/w2/w3)

Each crate has 22 source files in `src/`:
- **Types & values**: `types.rs`, `values.rs`, `opcode.rs`
- **Binary reader**: `binary.rs`, `error.rs`
- **Header & sections**: `module_header.rs`, `sections.rs`
- **Section decoders** (10): `decode_type.rs`, `decode_import.rs`, `decode_function.rs`, `decode_table.rs`, `decode_memory.rs`, `decode_global.rs`, `decode_export.rs`, `decode_start.rs`, `decode_element.rs`, `decode_code.rs`, `decode_data.rs`, `decode_init_expr.rs`
- **Instruction parsing**: `instruction.rs`
- **Module integration**: `module.rs`
- **Entry point**: `lib.rs`

### Key Types Already Defined

- `Value`: I32(i32), I64(i64), F32(f32), F64(f64) — with `value_type()`, `default_for()`
- `Module`: types, imports, functions, tables, memories, globals, exports, start, elements, code, data
- `FunctionBody`: locals: Vec<(u32, ValueType)>, code: Vec<u8>
- `Instruction`: ~170 variants covering all MVP opcodes with typed immediates
- `InitExpr`: I32Const, I64Const, F32Const, F64Const, GetGlobal

## Full MVP Scope Checklist

### Decoding Layer (COMPLETE)
- [x] Core types (ValueType, BlockType, FuncType, Limits, etc.)
- [x] LEB128 encode/decode
- [x] Module header validation
- [x] Section parsing with ordering validation
- [x] All 11 section decoders
- [x] Module struct + decode_module()
- [x] Instruction enum + parse_instructions()

### Runtime / Execution Layer (NOT STARTED)
- [ ] **Runtime store types**: Store, ModuleInstance, FuncInstance, Memory, Table, GlobalInstance
- [ ] **Linear memory**: page-based (64KiB pages), grow_memory/current_memory, OOB traps
- [ ] **Table**: anyfunc elements, bounds-checked indirect calls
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
- [ ] **Trap handling**: unreachable, div-by-zero, OOB, stack overflow, signature mismatch

### Validation (NOT STARTED)
- [ ] Type checking (single-pass)
- [ ] Structured control flow validation
- [ ] Function signature matching
- [ ] Memory/table limit constraints (max 1 each in MVP)
- [ ] Import/export constraints

---

## Next Task

**Iteration 12 — Runtime Store Types + Linear Memory**

Define the core runtime data structures that the interpreter will operate on, and implement linear memory as the first concrete runtime component. This is the foundation for all execution.

### New files per crate (w1, w2, w3)

- `runtime.rs` — runtime store types and module instance

### Design: Runtime Types

```rust
/// A runtime Value on the operand stack (reuses existing Value enum from values.rs).

/// Trap error returned when execution fails.
pub enum Trap {
    Unreachable,
    IntegerDivideByZero,
    IntegerOverflow,
    InvalidConversionToInteger,
    MemoryOutOfBounds,
    TableOutOfBounds,
    IndirectCallTypeMismatch,
    StackOverflow,
    UndefinedElement,
    UninitializedElement,
}

/// A WebAssembly linear memory instance.
pub struct Memory {
    pub data: Vec<u8>,
    pub max_pages: Option<u32>,
}

const PAGE_SIZE: u32 = 65536; // 64 KiB

impl Memory {
    /// Create a new memory with `initial` pages and optional `max` page limit.
    pub fn new(initial: u32, max: Option<u32>) -> Result<Memory, Trap>;

    /// Current size in pages.
    pub fn page_count(&self) -> u32;

    /// Grow by `delta` pages. Returns previous page count, or -1 (as u32) on failure.
    pub fn grow(&mut self, delta: u32) -> u32;

    /// Read bytes from memory at effective address. Traps on OOB.
    pub fn read(&self, offset: u32, len: usize) -> Result<&[u8], Trap>;

    /// Write bytes to memory at effective address. Traps on OOB.
    pub fn write(&mut self, offset: u32, data: &[u8]) -> Result<(), Trap>;

    /// Convenience: read_u8, read_u16_le, read_u32_le, read_u64_le,
    ///              read_i8, read_i16_le, read_i32_le, read_i64_le,
    ///              read_f32_le, read_f64_le
    /// Convenience: write_u8, write_u16_le, write_u32_le, write_u64_le,
    ///              write_f32_le, write_f64_le
}
```

### Behavior

- `Memory::new(initial, max)`: allocates `initial * 65536` zero bytes. If `max` is Some and `initial > max`, error. Enforce a reasonable upper bound (e.g., 65536 pages = 4 GiB).
- `Memory::grow(delta)`: if `page_count + delta` exceeds `max_pages` (or implementation max), return `u32::MAX` (representing -1). Otherwise extend `data` with zeros, return old page count.
- `Memory::read(offset, len)`: if `offset + len > data.len()`, return `Err(Trap::MemoryOutOfBounds)`. Otherwise return slice.
- `Memory::write(offset, data)`: same bounds check, then copy bytes.
- Typed read/write helpers use little-endian byte order (from_le_bytes / to_le_bytes).

### Differential test plan (~12–15 new tests)

**Memory creation:**
- Create with 1 page → 65536 bytes, all zeros
- Create with 0 pages → 0 bytes
- Create with max equal to initial → ok
- Create with initial > max → error

**Memory grow:**
- Grow from 1 to 2 pages → returns 1, size is 131072
- Grow past max → returns u32::MAX, size unchanged
- Grow by 0 → returns current page count, no change

**Memory read/write:**
- Write 4 bytes at offset 0, read back → same bytes
- Write at end of page boundary → ok
- Read 1 byte past end → Trap::MemoryOutOfBounds
- Write 1 byte past end → Trap::MemoryOutOfBounds

**Typed access (little-endian):**
- Write u32 42 at offset 0, read back → 42
- Write f64 at offset 8, read back → same value
- Read i8 → sign extension correct (write 0xFF, read as i8 → -1)

### Complexity

Small-to-medium increment. Memory is self-contained — no dependency on other runtime components. The struct is ~100–150 lines per crate, tests ~150–200 lines. Low risk.
