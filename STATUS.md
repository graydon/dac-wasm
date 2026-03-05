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
- [x] Element section (section 9) — table initialization segments
- [ ] Code section (section 10) — function bodies (locals + bytecode) **(next)**
- [x] Data section (section 11) — linear memory initialization segments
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
- [x] Element section decoding
- [ ] Code section decoding (function bodies: locals + raw bytecode) **(next)**
- [x] Data section decoding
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

### Iteration 8 — Element Section (id=9) + Data Section (id=11) Decoders (COMPLETE)
All three crates implement `decode_element.rs` and `decode_data.rs` with:

- **ElementSegment** struct: table_index, offset (InitExpr), func_indices (Vec<u32>)
- **decode_element_section** — reads count, then per entry: table_index, init_expr offset, num_elem, func_indices
- **DataSegment** struct: memory_index, offset (InitExpr), data (Vec<u8>)
- **decode_data_section** — reads count, then per entry: memory_index, init_expr offset, size, raw bytes

**Differential tests** (166 tests total, all passing): `test_decode_element.rs`, `test_decode_data.rs` added.

## Next Task

**Iteration 9 — Code Section (id=10) Decoder: Function Bodies (locals + raw bytecode)**

The Code section is the largest and most complex section. This iteration keeps the scope minimal: decode each function body into structured locals + raw bytecode bytes. Individual instruction parsing is deferred to a later iteration.

### Spec (BinaryEncoding.md — Code Section + Function Bodies)

```
code_section:
  count:  varuint32        — number of function bodies
  bodies: function_body*   — sequence of function bodies

function_body:
  body_size:    varuint32      — size of body to follow, in bytes
  local_count:  varuint32      — number of local entries
  locals:       local_entry*   — local variable declarations
  code:         byte*          — bytecode instructions
  end:          byte (0x0B)    — end opcode terminating the body

local_entry:
  count:  varuint32     — number of locals of this type
  type:   value_type    — type byte (0x7f..0x7c)
```

Key constraints:
- The `body_size` covers everything after itself (local_count + locals + code + end byte)
- Bytes consumed for locals are subtracted from body_size to determine code length
- The last byte of the body must be `0x0B` (End opcode)
- The count of bodies must match the count from the Function section (id=3), but this is a module-level validation concern — the section decoder just decodes what's in the payload

### New type

Add `FunctionBody` to `types.rs` in each crate:
```rust
#[derive(Debug, Clone, PartialEq)]
pub struct FunctionBody {
    pub locals: Vec<(u32, ValueType)>,
    pub code: Vec<u8>,
}
```

`locals` is a vec of `(count, type)` pairs from the local entries. `code` is the raw bytecode bytes (the slice between the end of locals and the `0x0B` end byte, inclusive of `0x0B`).

### New decoder

Add `decode_code.rs` to each crate with:
```
decode_code_section(payload: &[u8]) → Result<Vec<FunctionBody>, DecodeError>
```

Algorithm per body:
1. Read `body_size` (varuint32) — record reader position
2. Read `local_count` (varuint32)
3. For each local entry: read `count` (varuint32), read `type` (value_type byte)
4. Compute code_len = body_size - (bytes consumed since step 1)
5. Read `code_len` raw bytes → `code`
6. Validate last byte == 0x0B, error otherwise
7. After all bodies, validate payload fully consumed

### Where to put new code

- New file per crate (w1, w2, w3): `decode_code.rs`
- Updated files per crate: `types.rs` (add `FunctionBody`), `lib.rs` (add `pub mod decode_code`)
- New test file: `tests/src/test_decode_code.rs`
- Update `tests/src/lib.rs` to include `test_decode_code`

### Differential test plan (~12–16 new tests)

- Empty code section (count=0) → empty vec
- Single function body with no locals, minimal code (just `0x0B`)
- Single function body with one local entry (e.g., 3 × i32)
- Single function body with multiple local entries
- Single function body with nontrivial bytecode (a few real opcodes + end)
- Multiple function bodies
- Invalid: missing end byte (last byte ≠ 0x0B) → error
- Invalid: body_size too small (truncated within locals) → error
- Invalid: body_size too large (extends past payload) → error
- Invalid: bad value_type in local entry → error
- Invalid: trailing bytes after all bodies → error
- Invalid: truncated body_size → error
- Edge: function body where body_size accounts for multi-byte LEB128 local counts

### Complexity

Follows the same pattern as other decoders (count + loop + validate consumed), with minor added complexity for `body_size` framing. The `body_size` field means we need to track byte offsets within the reader to compute how many code bytes remain. The `BinaryReader` already exposes `.position()` which makes this straightforward. Expect ~50–70 lines of decoder code per crate, ~200–250 lines of tests. Low-medium risk; the byte-offset arithmetic is the only non-trivial part.
