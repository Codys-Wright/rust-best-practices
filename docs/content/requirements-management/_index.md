+++
title = "Requirements Management"
weight = 30
+++

The `R` in `Effect<A, E, R>`: what a piece of code needs before it can run, and how it's supplied. In Rust, a service is a trait, its requirements are a `Deps` struct, and the app supplies them all in one place.
