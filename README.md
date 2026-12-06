# Advent of Code 2026

These are my [Advent of Code 2026][aoc] solutions. There might be much better solutions but these are mine.

Since Rust has been popular this year I decided I could use AoC as an opportunity to learn it. I use Claude as a tutor: it reviews my code and explains Rust concepts, and it helped build the tooling (some parts of the scaffolder and the day template), but the puzzle solutions are mine. See [CLAUDE.md](CLAUDE.md) for the rules it follows.

![Days Completed](https://img.shields.io/badge/days%20completed-6-red?style=for-the-badge) ![Stars](https://img.shields.io/badge/stars%20⭐-12-yellow?style=for-the-badge)

[aoc]: https://adventofcode.com/2026

## Inputs are not included

Advent of Code asks that puzzle inputs and text are not redistributed, so `input.txt` and `sample.txt` are gitignored. The scaffolder downloads your own.

## Setup

1. Clone the repository.
2. Log in to [adventofcode.com][aoc], open the browser's developer tools (F12) → **Application** (Chrome/Edge) or **Storage** (Firefox) → **Cookies** → `https://adventofcode.com`, and copy the value of the `session` cookie.
3. Save it in a file called `.aoc-session` in the repository root. It's gitignored; keep it private, since it logs in as you.

## Commands

| Command | What it does |
|---|---|
| `cargo run -p scaffold -- N` | Set up day `N`: creates `dayNN` from the `day00` template, downloads the input and extracts the sample. Without `N`, uses the latest unlocked day. |
| `cargo run -q -p dayNN` | Run a day on its input |
| `cargo run -q -p dayNN -- s` | Run a day on the sample (`s` or `sample`) |
| `cargo run --release -q -p dayNN` | Run an optimized build; use this for the printed timings |
| `cargo test -q -p dayNN` | Run a day's tests |
| `cargo clippy -p dayNN --tests` | Lint a day, including its tests |
| `cargo fmt` | Format all the code |

## Layout

- `scaffold/`: the day generator.
- `day00/`: the template each day starts from.
- `dayNN/`: one crate per day.

<details>
<summary>How the workspace was set up from scratch</summary>

1. Make the folder a git repository, so `cargo new` doesn't create nested ones: `git init`
2. Create the two crates: `cargo new scaffold` and `cargo new day00`
3. Give the template the empty input files its code will need: `New-Item day00\input.txt, day00\sample.txt`
4. Create the root `Cargo.toml`:
    ```toml
    [workspace]
    resolver = "3"
    members = ["scaffold", "day*"]
    ```
5. Create a root `.gitignore`:
    ```
    target/
    input.txt
    sample.txt
    .aoc-session
    !day00/*.txt
    ```
6. Check that it all works with `cargo build`.

</details>
