+++
title = "Services"
weight = 30
+++

What a piece of code needs before it can run, and how it's supplied. A service is a trait, what a feature needs is a struct of service handles, and the app builds and supplies everything in one place.

The first four pages are the idea in plain Rust: traits, parameters, constructors. The last four are what [`#[architect::service]`](/services/defining-services/#async-services) writes for you: [subscriptions](/services/subscriptions/), [a fake for tests](/services/testing-with-a-fake/), [the struct of handles](/services/what-a-feature-needs/) and [a span round every call](/services/tracing-a-service/).
