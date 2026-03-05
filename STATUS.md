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
- [ ] Import section (section 2) — function/table/memory/global imports
- [ ] Function section (section 3) — signature indices for internal functions
- [ ] Table section (section 4) — indirect call tables (max 1 in MVP)
- [ ] Memory section (section 5) — linear memory attributes (max 1 in MVP)
- [ ] Global section (section 6) — global variable declarations
- [ ] Export section (section 7) — exported definitions
- [ ] Start section (section 8) — start function index
- [ ] Element section (section 9) — table initialization segments
- [ ] Code section (section 10) — function bodies (locals + bytecode)
- [ ] Data section (section 11) — linear memory initialization segments
- [ ] Custom/Name section (section 0) — ignored by validation

### Binary Decoding
- [x] LEB128 encoding (varuint32, varint32, varint64, varuint7, varuint1)
- [x] Section parsing (id + payload_len + payload)
- [x] Type section decoding
- [ ] Import section decoding
- [ ] Function section decoding
- [ ] Table section decoding
- [ ] Memory section decoding
- [ ] Global section decoding
- [ ] Export section decoding
- [ ] Start section decoding
- [ ] Element section decoding
- [ ] Code section decoding (function bodies, local entries, bytecode)
- [ ] Data section decoding
- [ ] Initializer expressions (const + get_global + end)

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

## Next Task

**Iteration 5 — Function Section (id=3) + Import Section (id=2) Decoding**

These two sections are the next logical step: Function is trivial (vec of u32 indices), and Import is needed alongside Function to establish the full function index space.

### Function Section (id=3)

Add `decode_function_section(payload: &[u8]) → Result<Vec<u32>, DecodeError>` to each crate:

1. Read `count` (varuint32)
2. Read `count` type indices (each varuint32) — these are indices into the Type section
3. Validate payload fully consumed (no trailing bytes)

No semantic validation at this stage (index range checking belongs in a future validation pass).

### Import Section (id=2)

Add an `ImportEntry` struct and `decode_import_section(payload: &[u8]) → Result<Vec<ImportEntry>, DecodeError>` to each crate:

```
ImportEntry {
    module_name: String,
    field_name: String,
    kind: ImportKind,
}

ImportKind {
    Function(u32),       // type index
    Table(TableType),
    Memory(MemoryType),
    Global(GlobalType),
}
```

Decoding steps per entry:
1. Read `module_len` (varuint32), then `module_str` (module_len bytes, UTF-8)
2. Read `field_len` (varuint32), then `field_str` (field_len bytes, UTF-8)
3. Read `kind` byte (external_kind: 0=Function, 1=Table, 2=Memory, 3=Global)
4. Based on kind:
   - Function → read type index (varuint32)
   - Table → read elem_type (varint7, must be 0x70=anyfunc) + resizable_limits
   - Memory → read resizable_limits
   - Global → read value_type + mutability (varuint1)
5. Validate payload fully consumed after all entries

Helper needed: `decode_resizable_limits(reader) → Result<Limits, DecodeError>` — read flags (varuint32), initial (varuint32), optional maximum if flags & 0x1. This helper will be reused by Table/Memory section decoders later.

### Shared concerns

- Both decoders reuse existing `BinaryReader` / LEB128 primitives from `binary.rs`
- Both reuse existing types (`Limits`, `TableType`, `MemoryType`, `GlobalType`, `ExternalKind`) from `types.rs`
- New `ImportEntry` / `ImportKind` types go in `types.rs` (or a new `imports.rs`)
- UTF-8 validation on import strings: reject invalid UTF-8 with `DecodeError`

### Differential test plan (~15–20 new tests)

**Function section tests:**
- Empty function section (count=0) → empty vec
- Single type index
- Multiple type indices (various values)
- Truncated payload (count says N, fewer indices present)
- Extra trailing bytes → error

**Import section tests:**
- Empty import section (count=0) → empty vec
- Single function import: ("env", "print", Function(0))
- Single table import with limits
- Single memory import with limits (with and without maximum)
- Single global import (immutable i32)
- Multiple mixed imports
- Invalid external_kind byte → error
- Invalid elem_type in table import → error
- Truncated module name → error
- Truncated payload mid-entry → error
- Extra trailing bytes → error

### Where to put new code

- `w1/src/decode_type.rs` (or new `decode_func.rs` / `decode_import.rs`) — or extend existing `decode_type.rs` into a broader `decode.rs`
- Recommendation: keep each decoder in its own file for clarity — e.g. `decode_function.rs`, `decode_import.rs`
- `tests/src/test_function_section.rs`, `tests/src/test_import_section.rs`
