# AOC 2025

In advent of code, you solve 2 coding puzzle to advance and follow a story and reveal some ascii art.

A puzzle is made of:
- a short introduction
- an expose of the problem to solve with an example on a short input
- a larger text input

To solve the puzzle, you typically need to parse the input, process it
to compute a single output value that you enter in a text field.

If the output value is correct, you can move on to the next part and then the next problem.

## Project layout

### Structuring code

The 2 parts of a problem are (almost) always related. 
Solutions to problems sometimes can sometime be built on solutions to earlier problems.
So you need to keep your code nicely structured as you move on and produce 1 or 2 executable a day.

In rust, this means you might want to organize your project as follow:

```
.
  - Cargo.lock
  - Cargo.toml 
  - src/
    - lib.rs (1)
    - day1.rs (2)
  - example/
    - day1_1.rs (3)
  - data/
    - day1_input.txt
      ...
```

(1): `lib.rs` is the crate entry point for shared code. It declares a `pub mod day1;`.
(2): `day1.rs` is the code for the crate's module `day1`.
(3): `day1_1.rs` is the executable to solve 1st part of the 1st day puzzle. It uses `aoc2025::day1` module of the aoc2025 crate.

To run `day1_1`, uses:
```sh
$ cargo run --example day1_1
```

### Managing inputs

All input are text based. You can either read input from a file and use `include_str!()` macro to initialize a `&str` variable directly:

```rust
fn main() {
    let input_str = include_str!("../data/day1_input.txt");
    // process input_str
}

Initial puzzle input may contain simple lines of numbers or symbols (think gameboard). But subsequent input 
migth get a bit more complicated and trickier to parse. 
So it might be useful to invest some times in learning either `nom` or `pest`.

