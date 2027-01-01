# Phase 4: Abstraction

**For every item of this phase:** what is lowered to new Core IR instructions is also added to `core-ir.md`'s list in `docs/as-built.md`, to the validator, to the interpreter (`crates/ice_core/src/interpret/`) and to `crates/ice_clif`, and gets a run test in `tests/run/`. These files are allowed even if the card does not name them.

### 4.1
**Read** language.md section 7. **Files** `ice_types/src/generics.rs`.
**Do** Type parameters on functions and types, bounds, inference of type arguments, checking a body using only its bounds. `E0406`, `E0407`.
**Test** Use of an operation that no bound allows, inference from arguments and from the expected type, unused type parameter, generic method on a generic type. **Traps** `f[a](b)` is decided here, see compiler.md section 3. Unused generic functions are checked too.

### 4.2
**Read** compiler.md section 2, reference.md sections 1 and 6. **Files** `ice_core/src/specialise.rs`.
**Do** Make concrete copies of only what the program reaches. `E0408` at depth 128. Merge copies with identical code.
**Test** Recursion through growing types, the same type arguments from two modules give one copy, symbol names are stable. **Traps** Ownership was checked on the generic version, and must hold for every copy: run the validator on all of them in tests.

### 4.3
**Read** language.md section 7. **Files** `ice_types/src/traits.rs`, `std/compare.icy`, `std/text.icy`, `std/ops.icy` (only the traits, operators for own types come in 8.1).
**Do** Traits, associated types, default methods, bounds on traits, and method lookup in the fixed order. `E0210`, `E0401`, `E0404`, `E0405`.
The traits of `std.compare`, `std.text` and `From`, with their implementations for numbers, `Bool`, `Char`, `Str` and tuples. Printing numbers as std.md says, and `"${x}"`, which needs `Show` (`E0401`).
**Test** Text of floats at every limit in std.md. Own method against trait method, two traits with one name, default method that calls a required one, associated type in a signature, circular bounds. **Traps** A trait must be in scope for its methods to be found. The help text names the missing `use`.

### 4.4
**Read** language.md section 7. **Files** `ice_types/src/coherence.rs`.
**Do** `E0402` for overlap and `E0403` for foreign trait and foreign type.
**Test** `impl[T] A for T` with `impl A for Int`, `List[T]` with `List[Int]`, different associated types only. **Traps** Two `impl` blocks overlap if any types fit both, even if no program uses them.

### 4.5
**Read** language.md sections 5 and 7. **Files** `ice_types/src/generics.rs`.
**Do** `const N: Int` parameters and `Array[T, N]`. Only whole values as arguments, no arithmetic between parameters in 1.0.
**Test** Size 0, inference of `N` from an array, mismatch 3 against 4. **Traps** Say clearly that `N + 1` is not possible, instead of a confusing mismatch.

### 4.6
**Read** language.md section 5, memory.md section 4 (plain closures). **Files** `ice_types/src/closures.rs`, `ice_own/src/calls.rs`, `ice_core/src/lower/closures.rs`.
**Do** All rows of the closure table in memory.md section 4: plain, `mut`, `take`, and `once fn` parameters, with `E0314`. A plain or `mut` one may only be an argument for a parameter without `take`. What it uses joins the overlap check. Finish the test left open in 3.11.
**Test** Every attack about closures in memory.md section 12. A closure that reads, one that changes, one in another closure, a named function as an argument. **Traps** A function that receives a plain closure cannot store it, not even in a local.

### 4.7
**Read** language.md section 8. **Files** `ice_types/src/errors.rs`, `ice_core/src/lower/errors.rs`.
**Do** `T ! E`, `fail`, `?`, conversion with `From`, `E0214`, `E0410`. `main` that fails prints and exits with 1.
**Test** `?` inside closures and each functions, conversion to `Error`, an ignored result, drops on the way out, `fail` and `?` inside the body of a `for` over an each function, `fail` with `defer`. **Traps** `?` leaves the nearest function or `take` closure, not the block.

### 4.8
**Read** std.md. **Files** `std/core/{option,result,error,box}.icy`, `std/core/{str,list,array}.icy`, `std/core/{int,float,char}.icy`, `std/time.icy`.
**Do** Every member listed in std.md for `Option`, `Result`, `Error`, `Box`, `Str`, `Array` and `List` that 3.5 did not build, all of "Numbers", and `std.time`. `debug` with `E0220`. The traits of 4.3 for `Option`, `Result`, `Box`, `List` and `Array`. Text functions that need Unicode tables, number parsing and sorting wait for 7.1 and 7.2. Null-pointer form of `Option`.
**Test** Every member. A view inside an `Option` is rejected. Sizes of `Option[Box[T]]`, `Option[List[T]]`, `Option[Int]`, `Option[Option[Str]]`. **Traps** `Option[Option[Str]]` needs a tag, because the null form is already used.

### 4.9
**Read** language.md section 4, std.md. **Files** `ice_types/src/derive.rs`.
**Do** Six derives that build typed trees directly, not text. Bounds are added for each type parameter. `E0409` names the field that lacks the trait. `assert(a == b)` now shows both sides of every type with `Show`.
**Test** Each derive on a struct, an enum, a generic type, an empty type. `Order` compares the case first, then fields in order. **Traps** `Equal` and `Hash` must agree. `Hash` cannot be derived with a float field.

### 4.10
**Read** language.md section 10, memory.md section 9. **Files** `ice_types/src/unsafe_code.rs`, `ice_driver`.
**Do** `unsafe`, `Pointer[T]` with the functions in std.md, `extern "c"`, `E0601` to `E0603`, `W0004`. The comment must be directly above the block and hold more than the word `SAFETY`.
**Test** Call `strlen` on each system, missing comment, package without permission, pointer reads in the interpreter. The interpreter runs no C code except `strlen`, and stops at others with `E0501`. **Traps** On Windows some C types have other sizes. Only types with a fixed size may appear in `extern`.

### 4.11
**Read** std.md, reference.md section 4 (Map). **Files** `std/collections/{map,set}.icy`, `std/core/hash.icy`.
**Do** The exact design in reference.md. A random key at start-up, and zero in `ice test`.
**Test** 100,000 random operations compared with a simple list, keys that all have one hash, remove during growth, insertion order. Published SipHash test values. **Traps** Look up the SipHash-1-3 details, do not recall them. Removed marks must not fill the table for ever.

### 4.12
**Read** language.md section 9, std.md (`std.system`). **Files** `std/system/*.icy`, `ice_rt/src/system/`.
**Do** The capabilities named in the item, with in-memory versions, enough for `examples/`. `Files.within` cannot be left through `..`, absolute paths or links.
**Test** One test suite that runs on both the real and the in-memory version. Attacks on `within`. Programs that read input (`.stdin` files) and all exit codes. All run tests moved from `test_print` to `sys.out.line`, and `test_print` removed. **Traps** Error texts differ between systems, so map them to `FileError` cases: `NotFound`, `Denied`, `Exists`, `NotAFolder`, `IsAFolder`, `Full`, `Other(Int)`.

### 4.13
**Read** acceptance.md. **Files** `docs/reviews/4.13.toml`.
**Do** Run `errors.icy` and `generics.icy`. The auditor writes 10 wrong uses of generic functions and checks that each error points at the caller. **Test** As described. **Traps** An error with a place in `std/` is a failure.
