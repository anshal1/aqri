# Aqri

A small, simple compiled language built in Rust to understand how programming
languages work. The compiler pipeline is built step by step:

```
source (.aqri) → lexer → parser → typechecker → AST → assembly → assembler/linker → binary
```

## Current status

- ✅ Lexer — tokenizes source text
- ✅ Parser — builds the AST from tokens
- ✅ AST — enum-based (`Expression`, `VarDeclaration`, `AST`)
- ✅ Typechecker — validates declared types against values, checks that variables
  are declared before use, and type-checks `prt()` calls
- ⬜ AST → Assembly — translating the AST into assembly code
- ⬜ Assembler/Linker — external tools that produce the final binary

**Current step:** The typechecker stage has been added; next is code generation
(assembly).

## Project layout

```
src/
  main.rs            Entry point: reads input.aqri, runs lexer + parser +
                     typechecker, prints the AST
  lexer.rs           Tokenizes source text into a stream of tokens
  parser.rs          Drives the statement parsers and builds the AST
  ast.rs             AST definitions: Types, Expression, VarDeclaration, AST
  utils.rs           Small helpers (e.g. error formatting)
  statement_parser/
    let_parser.rs    Parses `let <name> <type> = <value>` statements
    print_parser.rs  Parses `prt(<value>)` statements
  type_checker/
    checker.rs       Typechecker: declaration consistency + variable resolution +
                     prt() call validation
```

## Running

```sh
cargo run
```

It reads `./input.aqri` and prints the debug representation of the parsed AST,
then runs the typechecker.

## Example (`input.aqri`)

```
let x int = 100
let z str = "test"
let test str = z
let hello str = "2000"
let _hello_ int = p

prt(x)
prt("hello")
prt(z)
prt()
```

## How values and types work

The lexer classifies values by **syntax**, not by the declared type:

| Source | Token | Meaning |
|--------|-------|---------|
| `100` | `A_NUM` | numeric literal |
| `"test"` | `A_STR` | string literal |
| `z`, `p` | `A_IDEN` | variable reference |

The type keyword in a declaration (`int` / `str`) is tokenized as `A_TYP`.
The parser checks the statement shape (`let <name> <type> = <value>`), and the
typechecker verifies that:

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

| Source | Result | Reason |
|--------|--------|--------|
| `prt(100)` | ✅ | numeric literal |
| `prt("hi")` | ✅ | string literal |
| `prt(x)` after `let x int = 5` | ✅ | `x` is declared |
| `prt(y)` before `let y ...` | ❌ | `y` is undeclared |
| `prt()` | ✅ | empty call is allowed |

## Known limitations (lexer)

- Statements are lexed one line at a time and rely on end-of-input to emit an
  implicit statement end; an explicit terminator would be more robust.
- Unterminated strings loop forever; no escapes, negative numbers, floats, or
  comments yet.

## Design notes

1. **AST shape.** Resolved: the old flat bag of `Option<String>` fields was
   replaced with an enum (`AST::VarDeclaration`, `AST::FnDeclaration`) plus an
   `Expression` enum, which scales better to expressions and control flow.
2. **Error handling.** Still fail-fast: parse and type errors print and abort.
   Error recovery (collect all errors and continue) is a future option.