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
- [x] Code section (section 10) — function bodies (locals + bytecode)
- [x] Data section (section 11) — linear memory initialization segments
- [x] Module struct + decode_module() — aggregate all sections into a single parsed module
- [x] Custom/Name section (section 0) — skipped in decode_module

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
- [x] Code section decoding (function bodies: locals + raw bytecode)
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

### Iteration 9 — Code Section (id=10) Decoder (COMPLETE, commit 08ab7f8)
All three crates implement `decode_code.rs` with:

- **FunctionBody** struct: locals (Vec<(u32, ValueType)>), code (Vec<u8>)
- **decode_code_section(payload: &[u8]) → Result<Vec<FunctionBody>, DecodeError>** — reads count, then per body: body_size (varuint32), local_count + local entries (count, value_type), raw bytecode bytes, validates end byte (0x0B), validates payload fully consumed.

**Differential tests** (176 tests total, all passing): `test_decode_code.rs` added — covering empty section, minimal body, locals, multi-body, invalid end byte, truncation, bad value_type, trailing bytes.

---

### Iteration 10 — Module Struct + `decode_module()` Integration (COMPLETE, commit 4f15d63)
All three crates implement `module.rs` with:

- **Module** struct: aggregates all decoded sections (types, imports, functions, tables, memories, globals, exports, start, elements, code, data)
- **decode_module(bytes: &[u8]) → Result<Module, DecodeError>** — validates header, parses sections, dispatches each section's payload to its decoder, skips custom sections

**Differential tests** (187 tests total, all passing): `test_module.rs` added — 11 tests covering empty module, individual sections, all sections combined, start section, imports/exports, data/element segments, invalid magic/version, section decode failures, custom section skipping, ordering violations.

---

## Current State

**Full module decoding is complete.** All 11 section decoders + Module struct + `decode_module()` are implemented. 187 differential tests passing across w1/w2/w3. The decoding layer can parse any valid MVP wasm binary into structured Rust types.

Currently, `FunctionBody.code` stores raw bytecode as `Vec<u8>`. The next step is to parse those bytes into structured `Instruction` values, which is the prerequisite for execution.

Remaining work toward a full MVP interpreter:
1. **Instruction parsing** — decode raw bytecode into structured Instruction enum
2. **Validation** — type checking, control flow, limits
3. **Runtime / execution** — stack machine, memory, tables, calls, traps

---

## Next Task

**Iteration 11 — Instruction Enum + `parse_instructions()` Parser**

Parse raw bytecode (from `FunctionBody.code`) into structured `Vec<Instruction>`, where each variant captures the opcode plus its immediates. This is the bridge between decoding and execution.

### Design: Instruction enum

A flat enum (~170 variants) where each variant embeds its immediates directly. Grouped by immediate shape:

**No immediates** (~140 variants): `Unreachable`, `Nop`, `Return`, `Else`, `End`, `Drop`, `Select`, all comparison/numeric/conversion operators. These are one-to-one with the opcode byte.

**block_type immediate** (3 variants):
```
Block { block_type: BlockType }
Loop  { block_type: BlockType }
If    { block_type: BlockType }
```
`block_type` is decoded as a `varint7`: `0x40` → Empty, `0x7F`..`0x7C` → Value(I32/I64/F32/F64).

**varuint32 index/depth** (7 variants):
```
Br        { relative_depth: u32 }
BrIf      { relative_depth: u32 }
Call      { function_index: u32 }
GetLocal  { local_index: u32 }
SetLocal  { local_index: u32 }
TeeLocal  { local_index: u32 }
GetGlobal { global_index: u32 }
SetGlobal { global_index: u32 }
```

**br_table** (1 variant):
```
BrTable { targets: Vec<u32>, default_target: u32 }
```
Reads `target_count` (varuint32), then `target_count` target entries (varuint32 each), then `default_target` (varuint32).

**call_indirect** (1 variant):
```
CallIndirect { type_index: u32 }
```
Reads `type_index` (varuint32) + reserved byte (must be 0x00, error otherwise).

**memory_immediate** (23 variants — 14 loads + 9 stores):
```
I32Load   { align: u32, offset: u32 }
I64Load   { align: u32, offset: u32 }
...
I64Store32 { align: u32, offset: u32 }
```
Each reads `flags` (varuint32, this is `log2(alignment)`) + `offset` (varuint32).

**reserved byte** (2 variants):
```
CurrentMemory
GrowMemory
```
Each reads a reserved byte (must be 0x00, error otherwise). No data stored in the variant.

**constants** (4 variants):
```
I32Const { value: i32 }    // varint32
I64Const { value: i64 }    // varint64
F32Const { value: f32 }    // 4 bytes little-endian
F64Const { value: f64 }    // 8 bytes little-endian
```

### Parser function

```
pub fn parse_instructions(code: &[u8]) -> Result<Vec<Instruction>, DecodeError>
```

Algorithm:
1. Create a `BinaryReader` over the bytecode
2. While there are bytes remaining:
   a. Read one byte, convert via `Opcode::from_byte()` (error on unknown)
   b. Match on the opcode to determine what immediates to read
   c. Read immediates using existing `BinaryReader` methods
   d. Construct the corresponding `Instruction` variant
   e. Push to the output vec
3. Return the vec

The function does NOT strip the trailing `0x0B` end byte — it should appear as `Instruction::End` in the output (it's a real instruction). The function consumes ALL bytes in the input.

### Where to put new code

- **New file per crate (w1, w2, w3)**: `instruction.rs` — contains `Instruction` enum + `MemoryArg` struct (if desired) + `parse_instructions()` function
- **Updated files per crate**: `lib.rs` (add `pub mod instruction;`)
- **New test file**: `tests/src/test_instruction.rs`
- **Updated test file**: `tests/src/lib.rs` (add `mod test_instruction;`)

### Helper struct (optional)

A `MemoryArg { align: u32, offset: u32 }` struct could reduce repetition across 23 memory variants, but a flat `{ align: u32, offset: u32 }` on each variant is also fine. Implementer's choice per crate.

### Differential test plan (~15–20 new tests)

**Basic / no-immediate instructions:**
- Single `nop` → `[Nop]`
- Single `unreachable` → `[Unreachable]`
- `end` byte → `[End]`
- Sequence: `nop, nop, end` → `[Nop, Nop, End]`

**Block-type instructions:**
- `block` with empty block_type (0x40) → `Block { block_type: Empty }`
- `block` with i32 result (0x7F) → `Block { block_type: Value(I32) }`
- `loop` with empty block_type
- `if` with value block_type

**Branch instructions:**
- `br 0` → `Br { relative_depth: 0 }`
- `br_if 2` → `BrIf { relative_depth: 2 }`
- `br_table` with 3 targets + default

**Call instructions:**
- `call 5` → `Call { function_index: 5 }`
- `call_indirect` with type_index + reserved=0
- `call_indirect` with reserved != 0 → error

**Variable instructions:**
- `get_local 0`, `set_local 1`, `tee_local 2`, `get_global 3`, `set_global 4`

**Memory instructions:**
- `i32.load` with align=2, offset=0 → `I32Load { align: 2, offset: 0 }`
- `i32.store` with align=2, offset=8
- `current_memory` with reserved=0
- `grow_memory` with reserved=0
- `current_memory` with reserved != 0 → error

**Constant instructions:**
- `i32.const 42` → `I32Const { value: 42 }`
- `i32.const -1` (signed) → `I32Const { value: -1 }`
- `i64.const` with large value
- `f32.const` + `f64.const` with specific bit patterns

**Arithmetic / comparison (spot check):**
- `i32.add, i32.sub, end` → `[I32Add, I32Sub, End]`

**Error cases:**
- Invalid opcode byte (e.g., 0x06) → error
- Truncated immediate (e.g., `br` with no depth bytes) → error
- Empty input → empty vec (or just `[]`)

**Realistic body:**
- A small function body: `get_local 0, get_local 1, i32.add, end` — tests a realistic instruction sequence

### Complexity

This is a medium-sized increment. The `Instruction` enum has ~170 variants but most are trivially no-immediate. The match in `parse_instructions` similarly groups by immediate shape:
- ~140 opcodes → direct variant, no read
- 3 block-type opcodes → read varint7
- 8 variable/branch/call opcodes → read varuint32
- 1 br_table → read count + targets
- 1 call_indirect → read varuint32 + reserved
- 23 memory ops → read varuint32 + varuint32
- 2 memory size → read reserved byte
- 4 constants → read typed immediate

Expect ~250–350 lines of code per crate (mostly the enum definition), ~200–300 lines of tests. Moderate effort but low-risk — all binary reading primitives exist. The main work is defining the enum variants and writing the match arms.
