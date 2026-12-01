Setup

1. Make the folder a git repository, so cargo new doesn't create nested ones:
    `git init`

2. Create the two crates:
    `cargo new scaffold`
    `cargo new day00`

3. Give the template the empty input files its code will need:
    `New-Item day00\input.txt, day00\sample.txt`

4. Create the root Cargo.toml:
    ```
    [workspace]
    resolver = "3"
    members = ["scaffold", "day*"]
    ```

5. Create a root .gitignore:
    ```
    target/
    input.txt
    sample.txt
    .aoc-session
    !day00/*.txt
    ```

6. Check that it all works:
    `cargo build` -> compiles the two members
    `cargo run -p scaffold` -> prints `Hello, world!`
    `cargo run -p day00` -> prints `Hello, world!`

7. Create `day00/src/main.rs`

8. Test with:
    `cargo test -p day00`

9. Run with:
    `cargo run -p day00`

9. Run Clippy with tests:
    `cargo clippy -p day00 --tests`

10. Run release build with:
    `cargo run --release -q -p day00`

11. Reformat code with:
    `cargo fmt`

---

```
cargo fmt
cargo test -q -p day01
cargo run -q -p day01
cargo run --release -p day01
```
