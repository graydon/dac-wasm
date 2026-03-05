# STATUS — WebAssembly MVP Interpreter

## Project Structure

- **w1, w2, w3**: Three independent Rust crate implementations of the same wasm MVP interpreter
- **tests**: Differential test crate that compares outputs across all three implementations
- **spec/**: Reference spec documents (MVP.md, BinaryEncoding.md, Modules.md, Semantics.md, etc.)

## What Has Been Implemented

### Iteration 1 — Core Types (COMPLETE, commit 43ba7c8)
All three crates (w1, w2, w3) define the same set of core types, each in their own independent implementation:

- **ValueType** enum: I32, I64, F32, F64 — with `from_byte`/`to_byte` round-trip
- **Value** enum: I32(i32), I64(i64), F32(f32), F64(f64) — with `value_type()` and `default_for()`
- **BlockType** enum: Value(ValueType), Empty
- **ElemType** enum: AnyFunc
- **FuncType** struct: params (Vec<ValueType>), returns (Vec<ValueType>)
- **Limits** struct: initial (u32), maximum (Option<u32>)
- **MemoryType** struct: limits
- **TableType** struct: elem_type, limits
- **GlobalType** struct: value_type, mutable_
- **ExternalKind** enum: Function, Table, Memory, Global — with `from_byte`/`to_byte`
- **Opcode** enum: all ~200 MVP opcodes with `from_byte`/`to_byte` (byte encoding values)

Each crate has: `lib.rs` (re-exports modules), `types.rs`, `values.rs`, `opcode.rs`.

**Differential tests** (28 tests, all passing): `test_value_type.rs`, `test_values.rs`, `test_opcode.rs`, `test_external_kind.rs` — each test exercises the same operation across w1/w2/w3 and asserts identical results.

### Iteration 2 — Binary Decoding Foundation: LEB128 + Module Header (COMPLETE, commit bc00795)
All three crates (w1, w2, w3) implement `binary.rs` with:

- **LEB128 decoding**: `decode_varuint32`, `decode_varint32`, `decode_varint64`, `decode_varuint7`, `decode_varuint1`
- **LEB128 encoding**: matching encode functions for round-trip testing
- **Module header validation**: read magic `\0asm` + version `0x01`, reject invalid
- **Error types**: `error.rs` with `DecodeError` for binary reader failures
- **Module header struct**: `module_header.rs` with `ModuleHeader` and `validate_header`

Each crate has: `binary.rs`, `error.rs`, `module_header.rs` added.

**Differential tests** (66 tests total, all passing): `test_leb128.rs`, `test_module_header.rs` added — covering LEB128 round-trips (edge cases: 0, max, negative, multi-byte), valid/invalid headers.

## Full MVP Scope (from spec)

### Core Types
- [x] Value types: `i32`, `i64`, `f32`, `f64`
- [x] Block types (value_type or empty)
- [x] Function signatures (`func_type`: params + return)
- [x] Global type (value_type + mutability)
- [x] Table type (elem_type + limits) — MVP elem_type is always `anyfunc`
- [x] Memory type (limits: initial + optional max)
- [x] External kind (Function, Table, Memory, Global)
- [x] Resizable limits (flags, initial, optional maximum)

### Module Structure (12 sections)
- [x] Module preamble (magic `\0asm` + version)
- [x] Type section (section 1) — function signature declarations
- [x] Import section (section 2) — function/table/memory/global imports
- [x] Function section (section 3) — signature indices for internal functions
- [x] Table section (section 4) — indirect call tables (max 1 in MVP)
- [x] Memory section (section 5) — linear memory attributes (max 1 in MVP)
- [x] Global section (section 6) — global variable declarations
- [x] Export section (section 7) — exported definitions
- [x] Start section (section 8) — start function index
- [ ] Element section (section 9) — table initialization segments (next)
- [ ] Code section (section 10) — function bodies (locals + bytecode)
- [ ] Data section (section 11) — linear memory initialization segments (next)
- [ ] Custom/Name section (section 0) — ignored by validation

### Binary Decoding
- [x] LEB128 encoding (varuint32, varint32, varint64, varuint7, varuint1)
- [x] Section parsing (id + payload_len + payload)
- [x] Type section decoding
- [x] Import section decoding
- [x] Function section decoding
- [x] Table section decoding
- [x] Memory section decoding
- [x] Global section decoding
- [x] Export section decoding
- [x] Start section decoding
- [ ] Element section decoding (next)
- [ ] Code section decoding (function bodies, local entries, bytecode)
- [ ] Data section decoding (next)
- [x] Initializer expressions (const + get_global + end)

### Opcodes (~200 total)
- [ ] Control flow: `unreachable`, `nop`, `block`, `loop`, `if`, `else`, `end`, `br`, `br_if`, `br_table`, `return` (11)
- [ ] Calls: `call`, `call_indirect` (2)
- [ ] Parametric: `drop`, `select` (2)
- [ ] Variable access: `get_local`, `set_local`, `tee_local`, `get_global`, `set_global` (5)
- [ ] Memory: loads (14), stores (9), `current_memory`, `grow_memory` (25)
- [ ] Constants: `i32.const`, `i64.const`, `f32.const`, `f64.const` (4)
- [ ] Comparison: i32 (10), i64 (10), f32 (6), f64 (6) (32)
- [ ] Numeric: i32 (18), i64 (18), f32 (15), f64 (15) (66)
- [ ] Conversions + reinterpretations (21)

### Validation
- [ ] Type checking (single-pass)
- [ ] Structured control flow validation
- [ ] Function signature matching
- [ ] Memory/table limit validation (max 1 each in MVP)
- [ ] Import/export constraints (only immutable globals importable/exportable)

### Execution / Interpreter
- [ ] Value stack
- [ ] Call stack / frames
- [ ] Linear memory (page-based, 64KiB pages)
- [ ] Table (anyfunc elements)
- [ ] Global variables
- [ ] Local variables (params + locals, zero-initialized)
- [ ] Control flow (block/loop/if-else/br/br_if/br_table/return)
- [ ] Trap handling (div-by-zero, OOB memory, unreachable, stack overflow, indirect call signature mismatch)
- [ ] Integer arithmetic (i32 + i64, signed/unsigned)
- [ ] Floating point arithmetic (IEEE 754-2008 with wasm-specific NaN handling)
- [ ] Conversions and reinterpretations
- [ ] Memory load/store (little-endian, alignment, OOB trap)
- [ ] `grow_memory` / `current_memory`
- [ ] Module instantiation (start function, data/element segment initialization)

### Differential Testing
- [ ] Test harness comparing w1, w2, w3 outputs
- [ ] Minimal module round-trip tests
- [ ] Arithmetic operator tests
- [ ] Control flow tests
- [ ] Memory tests
- [ ] Trap behavior tests

### Iteration 3 — Section Parsing (COMPLETE, commit a771da9)
All three crates implement `sections.rs` with:

- **SectionId** enum: Custom=0, Type=1, Import=2, Function=3, Table=4, Memory=5, Global=6, Export=7, Start=8, Element=9, Code=10, Data=11
- **RawSection** struct: id + payload bytes
- **parse_sections()**: reads section headers (id + payload_len), extracts payload, validates ordering (known sections ascending, no duplicates, custom sections anywhere), bounds checking
- **parse_module()**: validates header then parses sections

**Differential tests** (76 tests total, all passing): `test_sections.rs` added — covering empty module, single/multiple sections, ordering violations, duplicates, custom sections, truncation, payload bounds.

### Iteration 4 — Type Section Decoding (COMPLETE, commit b89ed49)
All three crates implement `decode_type.rs` with:

- **decode_type_section(payload: &[u8]) → Result<Vec<FuncType>, DecodeError>** — reads count, then for each entry: form byte (0x60), param_count, param types, return_count (MVP ≤ 1), return types. Validates form byte, value types, return_count, full payload consumption.

**Differential tests** (87 tests total, all passing): `test_decode_type.rs` added — covering empty type section, single/multi function types, invalid form byte, invalid value types, return_count > 1, truncated payload, trailing bytes.

### Iteration 5 — Function Section (id=3) + Import Section (id=2) Decoding (COMPLETE, commit c32dc57)
All three crates implement `decode_function.rs` and `decode_import.rs` with:

- **decode_function_section(data: &[u8]) → Result<Vec<u32>, DecodeError>** — reads count, then count type indices (varuint32 each). Validates payload fully consumed.
- **decode_import_section(data: &[u8]) → Result<Vec<ImportEntry>, DecodeError>** — reads count, then per entry: module_name (len-prefixed UTF-8), field_name, kind byte, kind-specific payload (Function→type index, Table→table_type, Memory→memory_type, Global→global_type). Validates payload fully consumed.
- **ImportEntry** struct and **ImportKind** enum added to types.
- **Shared helpers** in each decode_import.rs: `decode_limits`, `decode_table_type`, `decode_memory_type`, `decode_global_type` — reusable by upcoming Table/Memory/Global section decoders.

**Differential tests** (104 tests total, all passing): `test_decode_function.rs`, `test_decode_import.rs` added.

### Iteration 6 — Table (id=4), Memory (id=5), Export (id=7), Start (id=8) Section Decoders (COMPLETE)
All three crates implement `decode_table.rs`, `decode_memory.rs`, `decode_export.rs`, `decode_start.rs` with:

- **decode_table_section** — reads count + table types using existing `decode_table_type` helper
- **decode_memory_section** — reads count + memory types using existing `decode_memory_type` helper
- **decode_export_section** — reads count + export entries (field_name, ExternalKind, index)
- **decode_start_section** — reads single varuint32 start function index
- **ExportEntry** struct added to types

**Differential tests** (126 tests total, all passing): `test_decode_table.rs`, `test_decode_memory.rs`, `test_decode_export.rs`, `test_decode_start.rs` added.

### Iteration 7 — Init Expression Decoder + Global Section (id=6) Decoder (COMPLETE)
All three crates implement `decode_init_expr.rs` and `decode_global.rs` with:

- **InitExpr** enum added to types: I32Const(i32), I64Const(i64), F32Const(f32), F64Const(f64), GetGlobal(u32)
- **decode_init_expr(reader) → Result<InitExpr, DecodeError>** — reads one const/get_global instruction + end byte. Validates only one instruction, valid opcode, end terminator.
- **GlobalEntry** struct added to types: global_type + init expr
- **decode_global_section(payload: &[u8]) → Result<Vec<GlobalEntry>, DecodeError>** — reads count, then per entry: global_type (value_type + mutability) + init_expr. Validates payload fully consumed.

**Differential tests** (154 tests total, all passing): `test_decode_init_expr.rs`, `test_decode_global.rs` added.

## Next Task

**Iteration 8 — Element Section (id=9) + Data Section (id=11) Decoders**

Both sections use init_expr (already implemented) for offset expressions. These are the last two straightforward section decoders before the complex Code section (id=10).

### Element Section (id=9)

Per spec (BinaryEncoding.md), the element section contains table initialization segments:

```
element_section: count(varuint32), then count entries of:
  table_index: varuint32  (MVP: must be 0)
  offset:      init_expr  (table offset to start filling)
  num_elem:    varuint32
  elems:       num_elem × varuint32 (function indices)
```

Add `ElementSegment` struct to types:
```
ElementSegment {
    table_index: u32,
    offset: InitExpr,
    func_indices: Vec<u32>,
}
```

Add `decode_element_section(payload: &[u8]) → Result<Vec<ElementSegment>, DecodeError>` in `decode_element.rs`.

### Data Section (id=11)

Per spec (BinaryEncoding.md), the data section contains linear memory initialization segments:

```
data_section: count(varuint32), then count entries of:
  memory_index: varuint32  (MVP: must be 0)
  offset:       init_expr  (memory offset to start filling)
  size:         varuint32
  data:         size bytes
```

Add `DataSegment` struct to types:
```
DataSegment {
    memory_index: u32,
    offset: InitExpr,
    data: Vec<u8>,
}
```

Add `decode_data_section(payload: &[u8]) → Result<Vec<DataSegment>, DecodeError>` in `decode_data.rs`.

### Where to put new code

- New files per crate (w1, w2, w3): `decode_element.rs`, `decode_data.rs`
- Updated files per crate: `types.rs` (add `ElementSegment`, `DataSegment`), `lib.rs` (re-exports)
- Both decoders reuse `decode_init_expr` from `decode_init_expr.rs`
- New test files: `tests/src/test_decode_element.rs`, `tests/src/test_decode_data.rs`
- Update `tests/src/lib.rs` to include new test modules

### Differential test plan (~14–18 new tests)

**Element section tests:**
- Empty element section (count=0) → empty vec
- Single segment: table_index=0, i32.const offset, one func index
- Single segment with multiple func indices
- Multiple segments
- Segment with get_global offset
- Truncated payload → error
- Trailing bytes → error

**Data section tests:**
- Empty data section (count=0) → empty vec
- Single segment: memory_index=0, i32.const offset, small data blob
- Single segment with empty data (size=0)
- Single segment with larger data blob
- Multiple segments
- Segment with get_global offset
- Truncated payload (missing data bytes) → error
- Trailing bytes → error

### Complexity

Both decoders follow the exact same pattern as existing section decoders: read count, loop entries, decode fields, validate payload consumed. The init_expr reuse is straightforward. Expect ~50–60 lines of decoder code per crate per section, plus ~150–200 lines of tests per test file. Low risk, no new patterns needed.
