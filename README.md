# Aqri

A small, simple compiled language built in Rust to understand how programming
languages work. The compiler pipeline is built step by step:

```
source (.aqri) → lexer → parser → typechecker → AST → assembly → object → executable
```

## Current status

- ✅ Lexer — tokenizes source text
- ✅ Parser — builds the AST from tokens
- ✅ AST — enum-based (`Expression`, `VarDeclaration`, `FnCall`, `IfStatement`, `AST`)
- ✅ Typechecker — scope-aware; validates declared types against values, checks that variables
  are declared before use, type-checks `prt()` calls and `if`/`else` conditions
- ✅ Code generation — compiles AST to assembly, assembles to object, links to
  executable

## Project layout

```
src/
  main.rs            Entry point: reads input.aqri, buffers characters up to `;`,
                     runs lexer + parser + typechecker + codegen
  lexer.rs           Tokenizes source text into a stream of tokens
  parser.rs          Drives the statement parsers and builds the AST; includes
                     parse_block() for `{ ... }` blocks
  ast.rs             AST definitions: Types, Expression, VarDeclaration, FnCall,
                     Condition, ComparisonOperator, IfStatement, AST
  codegen.rs         Code generation module entry point
  utils.rs           Small helpers (error formatting, string escaping,
                     if-condition value validation)
  scope.rs           Scope type-checker: enter/exit scope, declare, lookup
  statement_parser.rs
    let_parser.rs    Parses `let <name> <type> = <value>;` statements
    print_parser.rs  Parses `prt(<value>);` statements
    ifelse_parser.rs Parses `if <condition> { ... } else { ... };` statements
  type_checker.rs
    checker.rs       Typechecker: scope-based declaration consistency +
                     variable resolution + prt() + if/else validation
  codegen/
    generate_asm.rs  Generates x86-64 assembly from the AST, writes aqri.s,
                     assembles with `as --64` to aqri.o, links with `ld` to aqri
    prebuilt_fn.rs   Prebuilt assembly functions: _exit, _str_len, _print
    scope.rs         Codegen scope: maps source variable names to asm names
```

## Running

```sh
cargo run
```

It reads `./input.aqri`, runs the full pipeline (lexer → parser → typechecker →
codegen), and produces `aqri.s`, `aqri.o`, and an `aqri` executable.

## Example (`input.aqri`)

```
let z str = "Hello";
let t int = 200;
prt("Hello world");
prt("Hello world");

if 0 {
    prt("Inside if hello world");
} else {
    prt("Inside else hello world");
};

let x int = 100;

if x == 100 {prt("X is equal to 100");};
if x >= 10 {prt("x is greater than equal to 10");};
if x <= 100 {prt("x is less than equal to 100");};
if x < 1000 {prt("x is less than 1000");};
if x > 50 {prt("x is greater than 50");};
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
- `if <condition> { <statements> } else { <statements> };`

The typechecker verifies that:

- the value's type matches the declared type (`let x int = 100` ✅,
  `let x int = "hi"` ❌),
- every identifier refers to a previously declared variable
  (`prt(y)` before `let y ...` ❌),
- no variable is declared twice within the same scope,
- both sides of a comparison in an `if` condition are the same type.

So `"2000"` is a `str` because it is quoted, while `100` is an `int`.
`let hello str = "2000"` typechecks fine; `let _hello_ int = p` fails because
`p` was never declared.

This separation is intentional: the lexer does not know about declared types,
so it never rejects a value on its own — type mismatches are reported by the
typechecker.

## If / else feature

### Syntax

```
if <condition> { <statements> } else { <statements> };
```

The `else` block is optional. If omitted, the `else_body` is empty.

### Conditions

A condition can be:

- **Standalone truthiness:** `if 0 { ... }` or `if x { ... }` — uses
  `ComparisonOperator::SELF`, which jumps to the else block if the value is 0
  (for numbers).
- **Comparison:** `if x == 100 { ... }`, `if x >= 10 { ... }`, etc.

### Comparison operators

| Source | Operator | Meaning               |
| ------ | -------- | --------------------- |
| `==`   | `EQ`     | equal                 |
| `!=`   | `NEQ`    | not equal             |
| `>`    | `GT`     | greater than          |
| `>=`   | `GTE`    | greater than or equal |
| `<`    | `LT`     | less than             |
| `<=`   | `LTE`    | less than or equal    |

Multiple conditions can be chained (e.g. `if x == 100 { ... }`).

### Lexer tokens for if/else

| Source | Token          |
| ------ | -------------- |
| `if`   | `A_IF`         |
| `else` | `A_ELSE`       |
| `{`    | `A_CURL_OPEN`  |
| `}`    | `A_CURL_CLOSE` |
| `>`    | `A_GREATER`    |
| `<`    | `A_LESS`       |
| `!`    | `A_NOT`        |

### Typechecking if/else

The typechecker:

1. Validates each condition — both sides of a comparison must be the same type.
2. Enters a new scope, type-checks the `if` body, then exits the scope.
3. Enters a new scope, type-checks the `else` body, then exits the scope.

This means variables declared inside an `if` or `else` block are scoped to that
block.

### Code generation for if/else

The codegen module generates x86-64 assembly (Intel syntax) for if/else:

- Each condition is evaluated by loading both values into registers and
  comparing them (`cmp`), then jumping to the else label if the condition is
  false (`je`, `jne`, `jl`, `jg`, etc. depending on the operator).
- The `if` body is emitted under a label like `__if__<n>__`.
- If there is an `else` body, it is emitted under `__else__<n>__`.
- After both bodies, execution continues at `__if__exit__<n>__`.

### Type-checking `prt()` calls

The `prt` builtin is handled specially by the type checker. For each
`prt(...)` call the type checker:

1. Validates that every parameter is a well-formed expression — a numeric
   literal, a string literal, or an identifier.
2. If a parameter is an identifier, checks that the variable has been declared
   earlier in the program (looks it up in the scope).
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

- `VarDeclaration` with `Types::STR` → emits `__<name>__<n>: .string "<value>"`
- `VarDeclaration` with `Types::INT` → emits `__<name>__<n>: .quad <value>`
- `FnCall` with name `"prt"` → emits calls to the `_print` prebuilt function;
  string literals and identifiers are loaded into `rdi` before calling `_print`
- `IfStatement` → emits comparison-based conditional jumps with `__if__`, `__else__`,
  and `__if__exit__` labels

The generated assembly is written to `aqri.s`, then assembled with
`as --64 aqri.s -o aqri.o` and linked with `ld aqri.o -o aqri`.

Prebuilt functions (in `codegen/prebuilt_fn.rs`):

- `_exit` — exits with a given code (syscall 60)
- `_str_len` — computes the length of a null-terminated string in `rdi`
- `_print` — writes the string in `rdi` to stdout (syscall 1)

## Scope system

Two scope implementations are used:

- **Type-checker scope** (`src/scope.rs`): a stack of hash maps mapping variable
  names to their `Types`. Used for declaration consistency, duplicate detection,
  and variable lookup during type checking. `enter_scope`/`exit_scope` create
  nested scopes for `if`/`else` blocks.
- **Codegen scope** (`src/codegen/scope.rs`): a stack of hash maps mapping source
  variable names to their assembly-level names (e.g. `x` → `__x__3`). Used during
  assembly generation to resolve the correct label for each variable.

## Known limitations

- `prt()` number printing: the codegen handles `Expression::Number` by
  emitting `.quad` data and a `_print` call, but `_print` is designed for
  null-terminated strings, so number output is not correct.
- `read_num()` in the lexer consumes one extra character after the digit loop
  (a leftover `seek_and_consume()` with a misleading comment about double
  quotes).
- Unterminated strings may loop forever; no escapes, negative numbers, floats,
  or comments in the lexer.
- Error handling is fail-fast: parse and type errors print and abort.
- Currently if conditions only work with numbers
