# Aqri

A small, simple compiled language built in Rust to understand how programming
languages work. The compiler pipeline is built step by step:

```
source (.aqri) → lexer → parser → typechecker → AST → assembly → object → executable
```

## Current status

- ✅ Lexer — tokenizes source text
- ✅ Parser — builds the AST from tokens
- ✅ AST — enum-based (`Expression`, `VarDeclaration`, `FnCall`, `AST`)
- ✅ Typechecker — validates declared types against values, checks that variables
  are declared before use, and type-checks `prt()` calls
- ✅ Code generation — compiles AST to assembly, assembles to object, links to
  executable

## Project layout

```
src/
  main.rs            Entry point: reads input.aqri, buffers characters up to `;`,
                     runs lexer + parser + typechecker + codegen
  lexer.rs           Tokenizes source text into a stream of tokens
  parser.rs          Drives the statement parsers and builds the AST
  ast.rs             AST definitions: Types, Expression, VarDeclaration, FnCall, AST
  codegen.rs         Code generation module entry point
  utils.rs           Small helpers (error formatting, string escaping)
  statement_parser.rs
    let_parser.rs    Parses `let <name> <type> = <value>;` statements
    print_parser.rs  Parses `prt(<value>);` statements
  type_checker.rs
    checker.rs       Typechecker: declaration consistency + variable resolution +
                     prt() call validation
  codegen/
    generate_asm.rs  Generates x86-64 assembly from the AST, writes aqri.s,
                     assembles with `as --64` to aqri.o, links with `ld` to aqri
    prebuilt_fn.rs   Prebuilt assembly functions: _exit, _str_len, _print
```

## Running

```sh
cargo run
```

It reads `./input.aqri`, runs the full pipeline (lexer → parser → typechecker →
codegen), and produces `aqri.s`, `aqri.o`, and an `aqri` executable.

## Example (`input.aqri`)

```
let test str = "Hello World";
let x int = 1000;
let y int = x;
prt(test);
```

## How values and types work

The lexer classifies values by **syntax**, not by the declared type:

| Source   | Token    | Meaning            |
| -------- | -------- | ------------------ |
| `100`    | `A_NUM`  | numeric literal    |
| `"test"` | `A_STR`  | string literal     |
| `z`, `p` | `A_IDEN` | variable reference |

The type keyword in a declaration (`int` / `str`) is tokenized as `A_TYP`.
Statements are terminated with `;`, which is tokenized as `A_SEMI_COLON`.

The parser checks the statement shape:

- `let <name> <type> = <value>;`
- `prt(<value>);` or `prt();`

The typechecker verifies that:

- the value's type matches the declared type (`let x int = 100` ✅,
  `let x int = "hi"` ❌),
- every identifier refers to a previously declared variable
  (`prt(y)` before `let y ...` ❌),
- no variable is declared twice.

So `"2000"` is a `str` because it is quoted, while `100` is an `int`.
`let hello str = "2000"` typechecks fine; `let _hello_ int = p` fails because
`p` was never declared.

This separation is intentional: the lexer does not know about declared types,
so it never rejects a value on its own — type mismatches are reported by the
typechecker.

### Type-checking `prt()` calls

The `prt` builtin is handled specially by the type checker. For each
`prt(...)` call the type checker:

1. Validates that every parameter is a well-formed expression — a numeric
   literal, a string literal, or an identifier.
2. If a parameter is an identifier, checks that the variable has been declared
   earlier in the program (looks it up in the variable type map).
3. Accepts any combination of `int` and `str` arguments — `prt` itself does not
   enforce a single parameter type.
4. Accepts an empty call `prt()` with no parameters.

**Examples:**

| Source                         | Result | Reason                |
| ------------------------------ | ------ | --------------------- |
| `prt(100)`                     | ✅     | numeric literal       |
| `prt("hi")`                    | ✅     | string literal        |
| `prt(x)` after `let x int = 5` | ✅     | `x` is declared       |
| `prt(y)` before `let y ...`    | ❌     | `y` is undeclared     |
| `prt()`                        | ✅     | empty call is allowed |

## Code generation

The codegen module walks the AST and produces x86-64 assembly (Intel syntax):

- `VarDeclaration` with `Types::STR` → emits `__<name>__: .string "<value>"`
- `VarDeclaration` with `Types::INT` → emits `__<name>__: .quad <value>`
- `FnCall` with name `"prt"` → emits calls to the `_print` prebuilt function;
  string literals and identifiers are loaded into `rdi` before calling `_print`

The generated assembly is written to `aqri.s`, then assembled with
`as --64 aqri.s -o aqri.o` and linked with `ld aqri.o -o aqri`.

Prebuilt functions (in `codegen/prebuilt_fn.rs`):

- `_exit` — exits with a given code (syscall 60)
- `_str_len` — computes the length of a null-terminated string in `rdi`
- `_print` — writes the string in `rdi` to stdout (syscall 1)

## Known limitations

- `prt()` number printing: the codegen handles `Expression::Number` by
  emitting `.quad` data and a `_print` call, but `_print` is designed for
  null-terminated strings, so number output is not correct.
- `read_num()` in the lexer consumes one extra character after the digit loop
  (a leftover `seek_and_consume()` with a misleading comment about double
  quotes).
- `is_letter()` has a duplicated `&& char != ")"` check.
- Unterminated strings may loop forever; no escapes, negative numbers, floats,
  or comments in the lexer.
- Error handling is fail-fast: parse and type errors print and abort.

## Design notes

1. **AST shape.** The AST is an enum (`AST::VarDeclaration`, `AST::FnDeclaration`,
   `AST::FnCall`) plus an `Expression` enum (`Number`, `String`, `Identifier`).
2. **Error handling.** Still fail-fast: parse and type errors print and abort.
