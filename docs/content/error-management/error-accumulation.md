+++
title = "Error Accumulation"
weight = 8
+++

By default, work on a list stops at the first error. Validation usually wants the opposite: check everything, and report every problem at once, so a person fixes a form in one go and not one field per attempt.

## Stopping at the first error

Collecting an iterator of `Result`s into a `Result<Vec<_>, _>` stops at the first `Err` and returns it. This is the default, and it's right when a later step is pointless once an earlier one has failed.

```rust
# fn even(value: u32) -> Result<u32, String> {
#     if value % 2 == 0 { Ok(value) } else { Err(format!("{value} is not even")) }
# }
# fn main() {
let all: Result<Vec<u32>, String> = [2, 4, 6].into_iter().map(even).collect();
assert_eq!(all, Ok(vec![2, 4, 6]));

let first_problem: Result<Vec<u32>, String> = [1, 2, 3, 4].into_iter().map(even).collect();
assert_eq!(first_problem, Err("1 is not even".into())); // 3 was never checked
# }
```

## Every value, or every error

`validate` checks every element. If all pass, you get every value. If any fail, you get every error and no values.

```rust
/// Every value, or every error.
pub fn validate<T, E>(results: impl IntoIterator<Item = Result<T, E>>) -> Result<Vec<T>, Vec<E>> {
    let (values, errors) = partition(results);
    if errors.is_empty() { Ok(values) } else { Err(errors) }
}

/// The values and the errors, side by side.
pub fn partition<T, E>(results: impl IntoIterator<Item = Result<T, E>>) -> (Vec<T>, Vec<E>) {
    let (mut values, mut errors) = (Vec::new(), Vec::new());
    for result in results {
        match result {
            Ok(value) => values.push(value),
            Err(error) => errors.push(error),
        }
    }
    (values, errors)
}

# fn even(value: u32) -> Result<u32, String> {
#     if value % 2 == 0 { Ok(value) } else { Err(format!("{value} is not even")) }
# }
# fn main() {
let program = validate([1, 2, 3, 4].into_iter().map(even));

assert_eq!(program, Err(vec!["1 is not even".to_string(), "3 is not even".to_string()]));
# }
```

Two small functions, written once in a utility crate. (The `itertools` crate has the second as `partition_result`, if it's already a dependency.)

## Keeping both sides

`partition` also checks everything, and never fails: it returns the successes and the failures. Use it when part of the work succeeding is still worth having, like importing forty files of which two are damaged.

```rust
# pub fn partition<T, E>(results: impl IntoIterator<Item = Result<T, E>>) -> (Vec<T>, Vec<E>) {
#     let (mut values, mut errors) = (Vec::new(), Vec::new());
#     for result in results {
#         match result {
#             Ok(value) => values.push(value),
#             Err(error) => errors.push(error),
#         }
#     }
#     (values, errors)
# }
# fn even(value: u32) -> Result<u32, String> {
#     if value % 2 == 0 { Ok(value) } else { Err(format!("{value} is not even")) }
# }
# fn main() {
let (evens, problems) = partition([0, 1, 2, 3, 4].into_iter().map(even));

assert_eq!(evens, [0, 2, 4]);
assert_eq!(problems, ["1 is not even", "3 is not even"]);
# }
```

For work that runs at the same time, see [Parallel Errors](/error-management/parallel-errors/).

## Validating a form

The common case isn't a list of the same thing. It's one value with several fields, each with its own rule. Check them all, and return every problem with the field it belongs to:

```rust
# use thiserror::Error;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Name,
    Tempo,
    Length,
}

/// One thing wrong with one field.
#[derive(Debug, Error, PartialEq)]
pub enum Problem {
    #[error("give the song a name")]
    NameMissing,
    #[error("the tempo must be between 20 and 400 bpm")]
    TempoOutOfRange,
    #[error("a song is at least one bar long")]
    TooShort,
}

/// Everything wrong with a new song. Never empty.
#[derive(Debug, Error, PartialEq)]
#[error("the song has {} problem(s)", .0.len())]
pub struct InvalidSong(pub Vec<(Field, Problem)>);

#[derive(Debug, PartialEq)]
pub struct Song {
    pub name: String,
    pub bpm: f64,
    pub bars: u32,
}

pub fn new_song(name: &str, bpm: f64, bars: u32) -> Result<Song, InvalidSong> {
    let mut problems = Vec::new();
    if name.trim().is_empty() {
        problems.push((Field::Name, Problem::NameMissing));
    }
    if !(20.0..=400.0).contains(&bpm) {
        problems.push((Field::Tempo, Problem::TempoOutOfRange));
    }
    if bars == 0 {
        problems.push((Field::Length, Problem::TooShort));
    }
    if !problems.is_empty() {
        return Err(InvalidSong(problems));
    }
    Ok(Song { name: name.trim().to_string(), bpm, bars })
}

# fn main() {
let refused = new_song("  ", 900.0, 16).unwrap_err();

assert_eq!(refused.0, [(Field::Name, Problem::NameMissing), (Field::Tempo, Problem::TempoOutOfRange)]);
assert!(new_song("Intro", 120.0, 16).is_ok());
# }
```

`Field` is what lets the screen put each message next to the right input (see [Showing Errors in the UI](/error-management/showing-errors-in-the-ui/)). `new_song` is a pure function in the contract crate, so the form, the CLI and the server all refuse the same things for the same reasons.

## Which to use

| Situation | Behaviour | Type |
|---|---|---|
| Steps that depend on each other | stop at the first error | `Result<T, E>` with `?` |
| A list where one failure makes the rest pointless | stop at the first error | `collect::<Result<Vec<_>, _>>()` |
| Independent checks of someone's input | report all of them | `Result<T, Invalid…>` holding a `Vec` |
| A batch where part of it is still useful | keep both sides | `(Vec<T>, Vec<E>)` |

## Rules

- **Stop at the first error unless a person will read the result.** Then give them everything at once.
- **Several errors are a `Vec` inside a named error type**, not a bare `Vec<E>` in a signature.
- **Each accumulated error says what it's about**: the field, the row, the file.
- **Validation is a pure function in the contract crate**, shared by every front end.
