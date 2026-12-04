# pql

[![crates.io](https://img.shields.io/crates/v/pql.svg)](https://crates.io/crates/pql)
[![docs.rs](https://img.shields.io/docsrs/pql)](https://docs.rs/pql)
[![license](https://img.shields.io/badge/license-MIT-blue.svg)](https://git.31c0.org/threadexio/pql-rs)
[![no_std](https://img.shields.io/badge/no__std-compatible-success.svg)](https://docs.rs/pql)

A SQL-like query language for Rust data structures, built from composable,
iterator-style combinators.

Queries in `pql` are ordinary values. They are built by combining smaller
queries, such as `all`, `keys` and `values`, with combinators, such as `union`,
`except` and `dedup`, and are executed against a target with `query`. The
entire query is described by its type, so it is checked at compile time and
carries no runtime interpretation overhead.

`pql` has no dependencies and supports `no_std` environments.

## Example

```rust
use pql::prelude::*;
use std::collections::BTreeMap;

// Every crate, mapped to the crate it depends on.
let deps: BTreeMap<&str, &str> = BTreeMap::from_iter([
    ("app", "serde"),
    ("serde", "core"),
    ("tokio", "core"),
    ("core", "libc"),
]);

// Every crate that is mentioned, without duplicates.
let crates: Vec<&str> = deps.query(dedup(union(keys, values))).copied().collect();
assert_eq!(crates, ["app", "core", "libc", "serde", "tokio"]);

// Crates that no other crate depends on.
let roots: Vec<&str> = deps.query(except(keys, values)).copied().collect();
assert_eq!(roots, ["app", "tokio"]);

// Several queries can be executed at once with a tuple.
let (count, leaves) = deps.query((
    |d: &BTreeMap<&str, &str>| d.len(),
    except(values, keys),
));
assert_eq!(count, 4);
assert_eq!(leaves.copied().collect::<Vec<_>>(), ["libc"]);
```

## Queries

A query is any type that implements the `Query` trait for a target. Queries are
executed with `target.query(query)`, or equivalently `query.execute(&target)`.

`pql` implements `Query` for:

- `all`, `keys` and `values`, for the standard collections. These correspond to
  the `iter`, `keys` and `values` methods of each collection.
- Closures and functions that take a reference to the target.
- `Option<Q>`, which executes the inner query if it is `Some`.
- Tuples of up to 32 queries, which execute each query in order and return a
  tuple of their outputs.
- The combinators below.

## Combinators

| Combinator                                    | SQL equivalent    | Description                                         |
| --------------------------------------------- | ----------------- | --------------------------------------------------- |
| `union(a, b)`                                 | `UNION ALL`       | The results of `a`, followed by the results of `b`. |
| `dedup(q)`, `dedup_unstable(q)`               | `SELECT DISTINCT` | The distinct results of `q`.                        |
| `except(a, b)`, `except_unstable(a, b)`       | `EXCEPT`          | The results of `a` that are not returned by `b`.    |
| `intersect(a, b)`, `intersect_unstable(a, b)` | `INTERSECT`       | The results of `a` that are also returned by `b`.   |
| `product(a, b)`                               | `CROSS JOIN`      | Every pair of a result of `a` and a result of `b`.  |
| `map(q, f)`                                   |                   | The output of `q`, transformed by `f`.              |

Combinators whose names end in `_unstable` return their results in an
unspecified order. In exchange, they require their items to implement `Eq` and
`Hash` instead of `Ord`. `except` and `intersect` retain duplicates from their
first query; see their documentation for the exact semantics.

## Custom targets

Queries can be executed against any type by implementing `Query` for it.

```rust
use pql::prelude::*;

struct Playlist {
    songs: Vec<&'static str>,
}

impl<'a> Query<'a, Playlist> for all {
    type Output = std::slice::Iter<'a, &'static str>;

    fn execute(self, target: &'a Playlist) -> Self::Output {
        target.songs.iter()
    }
}

let playlist = Playlist {
    songs: vec!["crab rave", "rusty", "crab rave"],
};

let songs: Vec<&str> = playlist.query(dedup(all)).copied().collect();
assert_eq!(songs, ["crab rave", "rusty"]);
```

## Updates

The `Update` trait is the mutable counterpart of `Query`. An update has
exclusive access to its target, and is executed with `target.update(update)`.
Tuples of updates execute each update in order, and each update observes the
modifications made by the updates before it.

```rust
use pql::prelude::*;

struct Push(i32);

impl Update<Vec<i32>> for Push {
    type Output = ();

    fn execute(self, target: &mut Vec<i32>) -> Self::Output {
        target.push(self.0);
    }
}

struct Pop;

impl Update<Vec<i32>> for Pop {
    type Output = Option<i32>;

    fn execute(self, target: &mut Vec<i32>) -> Self::Output {
        target.pop()
    }
}

let mut stack = vec![1, 2, 3];

let ((), popped) = stack.update((Push(4), Pop));
assert_eq!(popped, Some(4));
assert_eq!(stack, [1, 2, 3]);
```

## Features

| Feature | Default | Description                                                                                     |
| ------- | ------- | ----------------------------------------------------------------------------------------------- |
| `alloc` | No      | Enables `dedup`, `except`, `intersect` and `product`, and queries on the `alloc` collections.   |
| `std`   | Yes     | Enables the `_unstable` combinators and queries on `HashMap` and `HashSet`. Implies `alloc`.    |

To use `pql` in a `no_std` environment, disable the default features:

```toml
[dependencies]
pql = { version = "0.1", default-features = false }
```

## License

Licensed under the [MIT license](https://git.31c0.org/threadexio/pql-rs).
