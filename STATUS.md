# STATUS — WebAssembly MVP Interpreter

## Project Structure

- **w1, w2, w3**: Three independent Rust crate implementations of the same wasm MVP interpreter
- **tests**: Differential test crate that compares outputs across all three implementations
- **spec/**: Reference spec documents (MVP.md, BinaryEncoding.md, Modules.md, Semantics.md, etc.)

## Current State (as of commit 28b811c on dev branch)

**All binary decoding, runtime data structures, module instantiation, and the full execution engine for arithmetic/comparison/conversion/memory ops are complete.** 361 differential tests pass across 23 iterations. Each crate (w1/w2/w3) has 37 source files. The `Vm::execute_frame()` dispatch loop handles: Nop, Unreachable, End, Return, Drop, Select, const ops, Get/Set/TeeLocal, Get/SetGlobal, 29 i32 ops, 29 i64 ops, 20 f32 ops, 20 f64 ops, 25 conversion/reinterpret ops, 14 loads + 9 stores + CurrentMemory + GrowMemory. All unmatched instructions hit the `_ => Trap::Other("unimplemented instruction")` fallthrough. **Control flow (Block/Loop/If/Else/Br/BrIf/BrTable) and call ops (Call/CallIndirect) are not yet implemented.** The current `Frame` struct has no label stack; `End` is only handled as an implicit function return.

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
| 23 | Memory load/store (14 loads + 9 stores) + CurrentMemory + GrowMemory; effective_addr with overflow trap; delegated to `exec_mem.rs` | `exec_mem.rs`, `exec.rs` | 361 |

### Module Structure per Crate (w1/w2/w3)

Each crate has 37 source files in `src/`:
- **Types & values**: `types.rs`, `values.rs`, `opcode.rs`
- **Binary reader**: `binary.rs`, `error.rs`
- **Header & sections**: `module_header.rs`, `sections.rs`
- **Section decoders** (12): `decode_type.rs`, `decode_import.rs`, `decode_function.rs`, `decode_table.rs`, `decode_memory.rs`, `decode_global.rs`, `decode_export.rs`, `decode_start.rs`, `decode_element.rs`, `decode_code.rs`, `decode_data.rs`, `decode_init_expr.rs`
- **Instruction parsing**: `instruction.rs`
- **Module integration**: `module.rs`
- **Runtime data structures**: `trap.rs`, `memory.rs`, `table.rs`, `global.rs`
- **Runtime store & instances**: `store.rs`, `func_instance.rs`, `module_instance.rs`
- **Instantiation**: `instantiate.rs`
- **Execution engine**: `exec.rs`, `exec_i32.rs`, `exec_i64.rs`, `exec_f32.rs`, `exec_f64.rs`, `exec_conv.rs`, `exec_mem.rs`
- **Entry point**: `lib.rs`

### Key Types Already Defined

- `Value`: I32(i32), I64(i64), F32(f32), F64(f64) — with `value_type()`, `default_for()`
- `BlockType`: `Empty` | `Value(ValueType)` — used as type signature of `Block(BlockType)`, `Loop(BlockType)`, `If(BlockType)` instruction variants
- `Module`: types, imports, functions, tables, memories, globals, exports, start, elements, code, data
- `FunctionBody`: locals (vec of LocalEntry {count, value_type}), code: Vec<u8>
- `Instruction`: ~170 variants covering all MVP opcodes; control flow variants: `Block(BlockType)`, `Loop(BlockType)`, `If(BlockType)`, `Else`, `End`, `Br(u32)`, `BrIf(u32)`, `BrTable { targets: Vec<u32>, default: u32 }`, `Return`; `MemArg { align: u32, offset: u32 }` for load/store immediates
- `InitExpr`: I32Const, I64Const, F32Const, F64Const, GlobalGet
- `Trap`: Unreachable, IntegerOverflow, IntegerDivideByZero, InvalidConversionToInteger, UndefinedElement, UninitializedElement, IndirectCallTypeMismatch, MemoryAccessOutOfBounds, UndefinedMemory, CallStackExhausted, Other(String)
- `Memory`: page-based linear memory (64 KiB pages), with `new(min, max)`, `page_count()`, `grow(delta) -> i32`, `read_bytes(offset, len)`, `write_bytes(offset, data)`, typed LE readers/writers — all return `Result<_, Trap>` with `MemoryAccessOutOfBounds` on OOB
- `Table`: runtime table with `new()`, `size()`, `get()`, `set()`, `grow()`, OOB traps
- `GlobalInstance`: runtime global variable with `new()`, `get()`, `set()` (immutability guard + type mismatch trap), `is_mutable()`, `value_type()`
- `Store`: runtime container with `Vec<Memory>`, `Vec<Table>`, `Vec<GlobalInstance>`, `Vec<FuncInstance>`; `add_memory/table/global/func()` returning indices; `memory/table/global/func()` and `memory_mut/table_mut/global_mut()` accessors
- `FuncInstance`: enum with `Local { type_idx, module_idx, code: Vec<Instruction> }` and `Host { type_idx, name }`; `type_index()` accessor
- `ModuleInstance`: holds `types: Vec<FuncType>`, `func_addrs/table_addrs/memory_addrs/global_addrs: Vec<u32>`, `export_map`, `start_func: Option<u32>`; `func_addr(idx)`, `table_addr(idx)`, `memory_addr(idx)`, `global_addr(idx)` → `Option<u32>`; `find_export(name)` → `Option<(ExternalKind, u32)>`
- `instantiate(&Module, &mut Store) -> Result<ModuleInstance, Trap>`: allocates all runtime entities, evaluates global init exprs, copies data/element segments
- `Vm`: holds `stack: Vec<Value>`, `frames: Vec<Frame>`, `store: Store`, `modules: Vec<ModuleInstance>`; `new()`, `invoke(func_addr, args) -> Result<Vec<Value>, Trap>`, `execute_frame() -> Result<(), Trap>`
- `Frame`: holds `locals: Vec<Value>`, `module_idx: u32`, `pc: usize`, `instructions: Vec<Instruction>`, `return_arity: usize` — **no label stack yet**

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
- [x] **Memory load/store** (25 ops): 14 loads + 9 stores + CurrentMemory + GrowMemory
- [ ] **Control flow**: Block/Loop/If/Else/Br/BrIf/BrTable with label stack
- [ ] **Call ops**: Call, CallIndirect (signature check, trap on mismatch)

### Validation (NOT STARTED)
- [ ] Type checking (single-pass)

## Next Task: Iteration 24

**Goal**: Implement Block/Loop/If/Else/End with Br/BrIf control flow in `exec.rs` across all three crates (w1/w2/w3). Not including BrTable yet (deferred to iter25).

**Why this is the critical next step**: Every non-trivial wasm function uses blocks and branches. Without a label stack the engine can only execute straight-line code. This unlocks loops, conditionals, and early exits.

### Spec semantics (from spec/Semantics.md §Control constructs)

- **`block`**: pushes a label whose continuation is the matching `end`. Arity = block's result type (0 or 1 in MVP). Branching to a block label pops arity values, discards everything else pushed since block entry, pushes the arity values back, and jumps to the `end`.
- **`loop`**: pushes a label whose continuation is the *start* of the loop (the instruction after `loop`). Arity for a loop label is **0** (branches back to the top carry no values). Falling through the `end` of a loop does NOT branch; it just pops the label.
- **`if`**: pops an i32 condition. If non-zero, falls into the *then* body (pushes a label like block). If zero, jumps to the matching `else` (or `end` if no else). Arity = block type.
- **`else`**: unconditionally jumps to the matching `end` (pops then-label, pushes else-label with same arity).
- **`end`**: pops the top label. If the construct had arity 1, one value must be on the stack above the label's recorded stack height; that value is the construct's result.
- **`br N`**: branch to the Nth enclosing label (0-indexed). Pop arity values, unwind stack to label's stack height, push values back, jump to continuation.
- **`br_if N`**: pop i32 condition; if non-zero execute `br N`, otherwise continue.
- MVP restriction: all block arities are at most 1.

### Design

1. **New struct `Label`** in `exec.rs`:
   ```rust
   #[derive(Debug, Clone)]
   pub enum LabelKind { Block, Loop, If }

   #[derive(Debug, Clone)]
   pub struct Label {
       pub kind: LabelKind,
       pub arity: usize,          // 0 or 1 (from BlockType)
       pub stack_height: usize,   // value stack depth when label was pushed
       pub continuation: usize,   // PC to jump to (end+1 for block/if, loop start for loop)
   }
   ```

2. **Add `label_stack: Vec<Label>`** field to `Frame`.

3. **New helper `fn compute_label_targets(instructions: &[Instruction]) -> Vec<usize>`** — precompute, for each Block/Loop/If instruction index, the PC of its matching End (and for If, the optional Else). Returns a `Vec<usize>` of same length as instructions where `targets[i]` = matching End PC for Block/Loop/If at position `i`, and for If additionally store the Else PC. Simplest approach: a side `Vec<(usize, Option<usize>)>` or two parallel vecs. Called once in `invoke()` before pushing the frame. Alternatively, a `BranchTargets` struct with two `HashMap<usize, usize>` fields: `block_end: HashMap<usize, usize>` (Block/Loop/If PC → End PC) and `if_else: HashMap<usize, usize>` (If PC → Else PC, only if else present).

4. **Store `branch_targets: BranchTargets`** in `Frame` (computed once per function call).

5. **Handle new instructions in `execute_frame()` match**:
   - `Block(bt)` → push Label { kind: Block, arity: bt.arity(), stack_height: stack.len(), continuation: branch_targets.block_end[pc-1] + 1 }
   - `Loop(bt)` → push Label { kind: Loop, arity: 0, stack_height: stack.len(), continuation: pc } (pc is already past the Loop instruction)
   - `If(bt)` → pop i32 condition; if non-zero push Label { kind: If, arity: bt.arity(), … continuation: end+1 }; if zero jump to else+1 or end+1
   - `Else` → jump to matching end+1; pop current label, push new label for else block (same arity, same end continuation)
   - `End` → pop label; if label_stack is empty treat as function return (existing behavior); otherwise validate arity
   - `Br(n)` → look up label_stack[len-1-n]; if Block/If: pop arity values, truncate stack to label.stack_height, push values, set pc = continuation, pop n+1 labels; if Loop: truncate stack to label.stack_height, set pc = continuation, pop n labels (keep the loop label since we're re-entering)
   - `BrIf(n)` → pop i32 condition; if non-zero do Br(n) logic; else continue

6. **Helper on `BlockType`**: `fn arity(&self) -> usize` — returns 0 for `Empty`, 1 for `Value(_)`.

### Scope

- **No new source files** — changes are all in `exec.rs` (and `types.rs` for the `BlockType::arity()` helper).
- **Files to modify**: `w1/src/exec.rs`, `w2/src/exec.rs`, `w3/src/exec.rs`, `w1/src/types.rs`, `w2/src/types.rs`, `w3/src/types.rs`
- **Files to create**: `tests/src/test_exec_control.rs`
- **Files to also modify**: `tests/src/lib.rs` (add `mod test_exec_control;`)

### Test plan (differential tests in `test_exec_control.rs`)

1. **Block with no result**: `(block) (i32.const 42)` → returns 42
2. **Block with i32 result**: `(block (result i32) (i32.const 7))` → returns 7
3. **Nested blocks**: inner block result feeds outer
4. **Br 0 from block**: early exit with value `(block (result i32) (i32.const 5) (br 0) (i32.const 99))` → 5
5. **Br 1 from nested block**: skip outer `(block (result i32) (block (i32.const 3) (br 1)) (i32.const 99))` → 3
6. **Loop with br_if**: count down `(loop (local.get 0) (i32.const 1) (i32.sub) (local.tee 0) (br_if 0)) (local.get 0)` → 0
7. **If-then**: `(if (i32.const 1) (then (i32.const 10)))` with side effect via local
8. **If-then-else with result**: `(if (result i32) (i32.const 0) (then (i32.const 1)) (else (i32.const 2)))` → 2
9. **Br from if**: `(block (result i32) (if (i32.const 1) (then (i32.const 5) (br 1))) (i32.const 99))` → 5
10. **Br_if not taken**: condition is 0, falls through

### Remaining After Iteration 24
- [ ] BrTable (iter25 — straightforward extension of br logic with index lookup)
- [ ] Call ops: Call, CallIndirect (iter26)
- [ ] Validation: type checking (future)
