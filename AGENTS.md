# Rust conventions

## Layout

- Run `cargo fmt` with the repository's `rustfmt.toml`. Wrap long string literals manually with `\` when needed.
  Preserve the rendered text, including spaces and line breaks.
- Use exactly one blank line between groups and between functions. Keep attributes, documentation, and comments
  attached to the code they describe. Omit blank lines immediately inside opening and closing braces.
- Group related single-line declarations of the same kind. Keep `const`, `let`, and `let mut` in separate groups.
- Declare independent variables with separate `let` statements. Use tuple destructuring when an operation returns
  a pair, such as `let (width, height) = dimensions();`, or when a pattern checks multiple results together.
- Give each struct literal and each multiline initializer its own block, with a blank line on either side when
  adjacent to other statements. This includes single-line struct literals, multiline call chains, and `let ... else`.
- Separate declarations from subsequent calls. Start a new group when switching between a free or associated
  function call, a method call, a state update, and a macro such as an assertion. Keep related calls of the same
  kind together. Use the operation and its purpose as the cue, independent of editor colors.

```rust
let start = 0;
let end = items.len();

let range = Range { start, end };

let mut buffer = Vec::new();
let mut count = 0;

collect_items(range, &mut buffer);

buffer.sort();
buffer.dedup();

count += buffer.len();

assert_eq!(count, expected);
```

## Control flow

- Use braces for control-flow bodies, even for one statement. Keep simple `match` arms as expressions; use a braced block
  for an arm with multiple statements.
- Prefer opening `{` on the same line as the condition or signature. Accept `rustfmt`'s line breaks for multiline
  conditions and `let` chains. Preserve short-circuit evaluation and the order of side effects.
- Leave one blank line after a complete `if`/`else`, `match`, `for`, `while`, or `loop` when another statement or
  tail expression follows in the same block. Keep `else` attached to its `if`. Apply the same spacing after `let ... else`.
- Bind conditional arguments to descriptive local variables before a call or builder chain.

```rust
let label = if enabled { "On" } else { "Off" };

if visible {
    display(label);
}

refresh();
```

## Closures and returns

- Use `|item| item.active` for a simple expression. Use a braced body for complex or multiline logic.
  Keep struct literals in their natural form, such as `|id| Record { id }`.
- Name parameters for their role. Use `_` for an ignored argument and `||` for a closure with no arguments.
- In functions and closures, return the final value as a tail expression without a semicolon.
  Leave one blank line before it when earlier statements share the block. Reserve `return` for early exits.

```rust
let selected = items.iter().filter(|item| item.active);

let labels = selected.map(|item| {
    if item.hidden {
        return String::from("Hidden");
    }

    let name = item.name.trim();

    format!("{name} ({})", item.id)
});
```

After formatting, review grouping and blank lines manually. Run the checks in the README's Development section.
