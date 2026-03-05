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
- [ ] Module preamble (magic `\0asm` + version)
- [ ] Type section (section 1) — function signature declarations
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
- [ ] LEB128 encoding (varuint32, varint32, varint64, varuint7, varuint1)
- [ ] Section parsing (id + payload_len + payload)
- [ ] Type section decoding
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

## Next Task

**Iteration 2 — Binary Decoding Foundation: LEB128 + Module Header**

Add a `binary.rs` module to each crate implementing:

1. **LEB128 decoding** — `decode_varuint32`, `decode_varint32`, `decode_varint64`, `decode_varuint7`, `decode_varuint1` (unsigned and signed variable-length integers per spec §Data Types). Each function takes `&[u8]` + offset, returns decoded value + new offset (or error).
2. **LEB128 encoding** (for test round-tripping) — matching encode functions.
3. **Module header validation** — read magic number (`0x6d736100` = `\0asm`) and version (`0x01`) from the first 8 bytes, returning an error for invalid magic or unsupported version.
4. **Section framing** — parse a section header (id as `varuint7`, payload_len as `varuint32`) without interpreting the payload. Return a `RawSection { id, payload: &[u8] }` or similar.

All three implementations must produce identical results for identical inputs. Differential tests should cover:
- LEB128 round-trip for edge cases (0, 1, max varuint32, negative varint32/64, multi-byte encodings)
- Valid module header acceptance
- Invalid magic / wrong version rejection
- Section header parsing from a byte sequence
