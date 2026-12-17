# Yaguara

A language-design experiment for declaratively describing tabletop RPG mechanics: character attributes, resources, effects and state transformations.

**Maturity: Exploration.** The project is a partial Rust parser, not a playable RPG engine.

## Implemented

- A Pest grammar in [src/yaguara.pest](src/yaguara.pest).
- Conversion of an attribute declaration to an `Expr::Attribute` node.
- Parser tests in [tests/test_base.rs](tests/test_base.rs).

The current AST only represents attribute declarations. Other syntax is exploratory; the full-program parser contains a temporary shortcut for its combat fixture. Acceptance of that fixture is therefore not evidence of general parsing or execution.

## Small example

The attribute parser test uses:

```rust
use yaguara::parser::parse_expression;
use yaguara::dsl::Expr;

assert_eq!(
    parse_expression("attribute STR Int").unwrap(),
    Expr::Attribute("STR".to_string(), "Int".to_string())
);
```

Run `cargo test` to inspect the current parser tests.

## Intended language

Resource declarations, typed effects, conditional clauses, dice rolls and references to character state are design goals. See [the example program](docs/examples/examples.yag) and the [grammar](src/yaguara.pest). These are not claims of a completed interpreter or validated type system.

## License

The original source code, grammar and project documentation are licensed under the [Apache License 2.0](LICENSE). No rights in third-party game systems, trademarks or material are granted.
