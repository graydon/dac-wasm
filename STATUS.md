# STATUS — WebAssembly MVP Interpreter

## Project Structure

- **w1, w2, w3**: Three independent Rust crate implementations of the same wasm MVP interpreter
- **tests**: Differential test crate that compares outputs across all three implementations
- **spec/**: Reference spec documents (MVP.md, BinaryEncoding.md, Modules.md, Semantics.md, etc.)

## Current State (as of commit e690746 on dev branch)

**All binary decoding, runtime data structures, module instantiation, and full execution engine for arithmetic/comparison/conversion/memory/control-flow ops are complete.** 373 differential tests pass across 24 iterations. Each crate (w1/w2/w3) has 37 source files. The `Vm::execute_frame()` dispatch loop handles: Nop, Unreachable, Block, Loop, If, Else, End, Br, BrIf, Return, Drop, Select, const ops, Get/Set/TeeLocal, Get/SetGlobal, 29 i32 ops, 29 i64 ops, 20 f32 ops, 20 f64 ops, 25 conversion/reinterpret ops, 14 loads + 9 stores + CurrentMemory + GrowMemory. The `Frame` struct has a `labels: Vec<Label>` stack, and `precompute_targets()` builds `block_ends`/`if_elses` HashMaps per function entry. All unmatched instructions hit `_ => Trap::Other("unimplemented instruction")`.

**Remaining unimplemented instructions**: `BrTable`, `Call`, `CallIndirect`.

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
| 24 | Control flow: Block/Loop/If/Else/End with label stack + Br/BrIf branching; `LabelKind`, `Label` struct, `precompute_targets()`, `exec_br()` helper | `exec.rs` | 373 |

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
- `BlockType`: `Empty` | `Value(ValueType)` — has `fn arity(&self) -> usize` (0 or 1)
- `Module`: types, imports, functions, tables, memories, globals, exports, start, elements, code, data
- `FunctionBody`: locals (vec of LocalEntry {count, value_type}), code: Vec<u8>
- `Instruction`: ~170 variants covering all MVP opcodes; control flow variants: `Block(BlockType)`, `Loop(BlockType)`, `If(BlockType)`, `Else`, `End`, `Br(u32)`, `BrIf(u32)`, `BrTable { targets: Vec<u32>, default: u32 }`, `Return`, `Call(u32)`, `CallIndirect(u32, u8)`; `MemArg { align: u32, offset: u32 }` for load/store immediates
- `InitExpr`: I32Const, I64Const, F32Const, F64Const, GlobalGet
- `Trap`: Unreachable, IntegerOverflow, IntegerDivideByZero, InvalidConversionToInteger, UndefinedElement, UninitializedElement, IndirectCallTypeMismatch, MemoryAccessOutOfBounds, UndefinedMemory, CallStackExhausted, Other(String)
- `Memory`: page-based linear memory (64 KiB pages), with `new(min, max)`, `page_count()`, `grow(delta) -> i32`, `read_bytes(offset, len)`, `write_bytes(offset, data)`, typed LE readers/writers — all return `Result<_, Trap>` with `MemoryAccessOutOfBounds` on OOB
- `Table`: runtime table with `new()`, `size()`, `get()`, `set()`, `grow()`, OOB traps
- `GlobalInstance`: runtime global variable with `new()`, `get()`, `set()` (immutability guard + type mismatch trap), `is_mutable()`, `value_type()`
- `Store`: runtime container with `Vec<Memory>`, `Vec<Table>`, `Vec<GlobalInstance>`, `Vec<FuncInstance>`; `add_memory/table/global/func()` returning indices; `memory/table/global/func()` and `memory_mut/table_mut/global_mut()` accessors
- `FuncInstance`: enum — `Local { type_idx: u32, module_idx: u32, code: Vec<Instruction> }` | `Host { type_idx: u32, name: String }`; `type_index() -> u32` accessor. **Note: Local variant currently lacks local variable declarations (the `locals: Vec<LocalEntry>` from FunctionBody are not carried into FuncInstance); `invoke()` only passes args as locals without zero-initializing declared extra locals.**
- `ModuleInstance`: holds `types: Vec<FuncType>`, `func_addrs/table_addrs/memory_addrs/global_addrs: Vec<u32>`, `export_map`, `start_func: Option<u32>`; `func_addr(idx)`, `table_addr(idx)`, `memory_addr(idx)`, `global_addr(idx)` → `Option<u32>`; `find_export(name)` → `Option<(ExternalKind, u32)>`
- `instantiate(&Module, &mut Store) -> Result<ModuleInstance, Trap>`: allocates all runtime entities, evaluates global init exprs, copies data/element segments; **note: sets `FuncInstance::Local { module_idx: i }` where `i` is the body index, not the module's index in the VM — this is a bug that only works because current tests use one function per module**
- `Vm`: holds `stack: Vec<Value>`, `frames: Vec<Frame>`, `store: Store`, `modules: Vec<ModuleInstance>`; `new()`, `invoke(func_addr, args) -> Result<Vec<Value>, Trap>`, `execute_frame() -> Result<(), Trap>`
- `Frame`: holds `locals: Vec<Value>`, `module_idx: u32`, `pc: usize`, `instructions: Vec<Instruction>`, `return_arity: usize`, `labels: Vec<Label>`
- `Label`: holds `kind: LabelKind`, `arity: usize`, `block_arity: usize`, `stack_height: usize`, `continuation: usize`
- `LabelKind`: `Block` | `Loop` | `If`
- `precompute_targets(&[Instruction]) -> (HashMap<usize, usize>, HashMap<usize, usize>)`: maps Block/Loop/If PC → End PC, and If PC → Else PC
- `Vm::exec_br(&mut self, label_idx: u32) -> Result<(), Trap>`: branch helper used by Br and BrIf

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
- [x] **Control flow**: Block/Loop/If/Else/End with label stack + Br/BrIf
- [ ] **BrTable**: jump table selecting among branch targets by i32 index (trivial — index-select + `exec_br`)
- [ ] **Call**: direct function call (resolve func_addr from module, pop args, expand locals, push frame, recurse `execute_frame`)
- [ ] **CallIndirect**: indirect call via table (table lookup + signature check, trap `IndirectCallTypeMismatch` on mismatch)

### Validation (NOT STARTED)
- [ ] Type checking (single-pass)

## Next Task: Iteration 25

**Goal**: Implement `Call(func_idx: u32)` — direct function calls — in `exec.rs` across all three crates (w1/w2/w3), plus BrTable since it is trivial.

**Why Call is the critical next step**: Without Call, every test can only exercise a single function. Call unlocks multi-function programs, recursion, and is prerequisite for CallIndirect.

### Prerequisite fixes (all in scope for this iteration)

1. **Add `local_types` to `FuncInstance::Local`**: Currently `FuncInstance::Local { type_idx, module_idx, code }` lacks the local variable declarations from `FunctionBody.locals`. The Call arm needs to know how many extra locals to zero-initialize beyond the parameters. Add field `local_types: Vec<(u32, ValueType)>` (the count+type pairs from `FunctionBody`). Update `instantiate()` to copy `body.locals` into this field.

2. **Fix `module_idx` in `instantiate()`**: Currently `instantiate()` sets `module_idx: i as u32` where `i` is the function body index — this is wrong for modules with >1 function. It should be the module's index in the VM's `modules` vec. Options: (a) accept a `module_idx: u32` parameter in `instantiate()`, or (b) have `Vm` own a method `add_module(&mut self, module: &Module) -> Result<usize, Trap>` that calls `instantiate` and registers the module, passing the correct index. Simplest: add a `module_idx: u32` parameter to `instantiate()`.

### Spec semantics (from spec/Semantics.md §Calls)

- **`call func_idx`**: Look up the callee's store-level address via `module.func_addr(func_idx)`. Get its `FuncType` from the module's `types[type_idx]`. Pop `params.len()` values from the stack. Build locals = args ++ zero-initialized locals from `local_types`. Push a new `Frame`, call `execute_frame()` recursively. On return, the callee's result values are already on `self.stack`.
- **Call stack depth**: Implementations must limit call depth. On exceeding, trap with `Trap::CallStackExhausted`. A limit of 1024 frames is reasonable.
- **`return`**: Already implemented — pops the current frame and exits `execute_frame()`. Works correctly for recursive calls since each call has its own `execute_frame()` invocation.

### Design

1. **`FuncInstance::Local`** gains `local_types: Vec<(u32, ValueType)>`.

2. **`instantiate(module, store, module_idx)` signature change** — takes `module_idx: u32`. All three crates and tests updated.

3. **New dispatch arm in `execute_frame()`**:
   ```rust
   Instruction::Call(func_idx) => {
       let frame = self.frames.last().unwrap();
       let module = &self.modules[frame.module_idx as usize];
       let func_addr = module.func_addr(func_idx)
           .ok_or_else(|| Trap::Other("call: invalid function index".into()))?;
       self.call_function(func_addr)?;
   }
   ```

4. **New method `Vm::call_function(&mut self, func_addr: u32) -> Result<(), Trap>`**:
   - Check `self.frames.len() >= 1024` → `Trap::CallStackExhausted`
   - Clone `FuncInstance` from store
   - Match `Local { type_idx, module_idx, code, local_types }`:
     - Look up `FuncType` from `self.modules[module_idx].types[type_idx]`
     - Pop `func_type.params.len()` values from `self.stack` (in reverse order, then reverse)
     - Build `locals`: args followed by `default_for(vt)` for each `(count, vt)` in `local_types`
     - Push `Frame { locals, module_idx, pc: 0, instructions: code, return_arity: func_type.results.len(), labels: Vec::new() }`
     - Call `self.execute_frame()`
   - Match `Host { .. }` → `Trap::Other("host function not implemented")`

5. **BrTable dispatch arm** (trivial addition):
   ```rust
   Instruction::BrTable { targets, default } => {
       let idx = match self.stack.pop() { Some(Value::I32(v)) => v as u32, ... };
       let label_idx = if (idx as usize) < targets.len() { targets[idx as usize] } else { default };
       self.exec_br(label_idx)?;
   }
   ```

6. **Refactor `invoke()` to use `call_function()`** — the existing logic in `invoke()` duplicates what `call_function` will do; simplify `invoke()` to push args onto `self.stack`, then call `self.call_function(func_addr)`, then pop results.

### Scope

- **Files to modify**: `w1/src/func_instance.rs`, `w2/src/func_instance.rs`, `w3/src/func_instance.rs` (add `local_types` field), `w1/src/instantiate.rs`, `w2/src/instantiate.rs`, `w3/src/instantiate.rs` (pass `module_idx`, copy locals), `w1/src/exec.rs`, `w2/src/exec.rs`, `w3/src/exec.rs` (Call + BrTable arms, `call_function()` method, refactor `invoke()`)
- **Files to create**: `tests/src/test_exec_call.rs`
- **Files to also modify**: `tests/src/lib.rs` (add `mod test_exec_call;`), existing test helpers may need updating for new `instantiate()` signature

### Test plan (differential tests in `test_exec_call.rs`)

1. **Simple call**: func 0 calls func 1 which returns i32 const → correct value returned
2. **Call with args**: func 0 pushes two i32s, calls func 1 (i32, i32) → i32 that adds them
3. **Call with locals**: callee has declared locals beyond params, uses them
4. **Nested calls**: func 0 calls func 1 calls func 2, results propagate back
5. **Recursive call**: factorial or countdown via Call + BrIf
6. **Call stack overflow**: recursive function with no base case → Trap::CallStackExhausted
7. **BrTable basic**: index in range selects correct branch target
8. **BrTable default**: index out of range selects default label
9. **BrTable zero-length**: only default target, always taken
10. **Call + control flow**: callee uses Block/Loop/Br internally

### Remaining After Iteration 25
- [ ] CallIndirect (iter26 — table lookup + signature check + `Trap::IndirectCallTypeMismatch`)
- [ ] Validation: type checking (future)
