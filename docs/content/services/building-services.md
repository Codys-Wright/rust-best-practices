+++
title = "Building Services"
weight = 3
+++

[Defining and Using a Service](/services/defining-services/) covered code that *uses* a service. This page is about *building* one when it needs other services itself: a database that needs a logger and configuration, a cache that needs a file system.

**A service is built by its constructor.** `Database::new(deps: DatabaseDeps) -> Result<Database, DatabaseError>` says everything: what it needs, what it makes, and how building it can fail. Putting an app together is the assembly crate calling constructors in order and passing results along. The compiler checks the wiring, and there's no container or framework to learn.

| The part | In our code |
|---|---|
| what a service needs | the constructor's `Deps` struct (and config) |
| what gets built | the implementation, held as `Arc<dyn Trait>` |
| how building can fail | the constructor's error type |
| the real one and the fake | `ConsoleLogger::new(…)` and `DatabaseFake::new()`, in separate crates |
| wiring them together | plain code in the assembly crate |

## The example

A web app with three parts:

- `Config` provides configuration.
- `Logger` needs `Config`.
- `Database` needs `Config` and `Logger`.

One decision from the start: **configuration is data, not a service.** It's a struct parsed once in `main` and passed to the constructors that need it, because nothing needs to swap how configuration is *read* at run time, only *what* it says.

## Keep dependencies out of the trait

A service's own dependencies must not appear in its interface. The mistake is a trait method that takes them as parameters. It compiles. It's still wrong, because every caller, and every test, now has to supply a config and a logger to run one query:

```rust
# pub struct Config;
# pub trait Logger { fn log(&self, message: &str); }
pub trait Database {
    // ❌ Every caller must now find a Config and a Logger.
    fn query(&self, sql: &str, config: &Config, logger: &dyn Logger) -> Vec<String>;
}
# fn main() {}
```

The fix: the trait says only what a caller needs to know. The *implementation* gets its config and logger once, when it's constructed.

```rust
pub trait Database {
    // ✅ Callers need only the query.
    fn query(&self, sql: &str) -> Vec<String>;
}
# fn main() {}
```

## Constructors

A constructor's signature has three parts:

```rust
# pub struct Database; pub struct DatabaseDeps; #[derive(Debug)] pub struct DatabaseError;
# impl Database {
//                 what it needs             what it builds     how it can fail
//                 ▼                                  ▼         ▼
pub fn new(deps: DatabaseDeps) -> Result<Database, DatabaseError> {
#     let _ = deps;
#     Ok(Database)
}
# }
# fn main() { assert!(Database::new(DatabaseDeps).is_ok()); }
```

### Config

Configuration is a struct with a parser that can fail, with a typed error:

```rust
# use std::collections::HashMap;
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub log_level: String,
    pub connection: String,
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum ConfigError {
    #[error("{0} is not set")]
    Missing(&'static str),
}

impl Config {
    /// Read from the environment (in `main`), or any map in a test.
    pub fn from_vars(vars: &HashMap<String, String>) -> Result<Self, ConfigError> {
        let get = |key: &'static str| vars.get(key).cloned().ok_or(ConfigError::Missing(key));
        Ok(Self {
            log_level: get("LOG_LEVEL").unwrap_or_else(|_| "INFO".into()),
            connection: get("DATABASE_URL")?,
        })
    }
}

# fn main() {
let vars = HashMap::from([("DATABASE_URL".to_string(), "mysql://hostname/db".to_string())]);
let config = Config::from_vars(&vars).unwrap();
assert_eq!(config.log_level, "INFO");
assert_eq!(Config::from_vars(&HashMap::new()), Err(ConfigError::Missing("DATABASE_URL")));
# }
```

In `main` that's `Config::from_vars(&std::env::vars().collect())`.

### Logger

The logger takes what it needs from the config in its constructor:

```rust
# pub struct Config { pub log_level: String }
pub trait Logger: Send + Sync {
    fn log(&self, message: &str);
}

/// Needs a `Config`, and building it can't fail.
pub struct ConsoleLogger {
    level: String,
}

impl ConsoleLogger {
    pub fn new(config: &Config) -> Self {
        Self { level: config.log_level.clone() }
    }
}

impl Logger for ConsoleLogger {
    fn log(&self, message: &str) {
        println!("[{}] {message}", self.level);
    }
}

# fn main() {
let logger = ConsoleLogger::new(&Config { log_level: "INFO".into() });
logger.log("hello"); // [INFO] hello
# }
```

(A real logger is `tracing`, set up in `main`. `Logger` here is only the example's service.)

### Database

`Database` needs both. Its constructor takes a `Deps` struct with the logger, and the config:

```rust
# use std::sync::{Arc, Mutex};
# pub struct Config { pub connection: String }
# pub trait Logger: Send + Sync { fn log(&self, message: &str); }
# #[derive(Default)] pub struct MemoryLogger(pub Mutex<Vec<String>>);
# impl Logger for MemoryLogger { fn log(&self, m: &str) { self.0.lock().unwrap().push(m.into()) } }
pub trait Database: Send + Sync {
    fn query(&self, sql: &str) -> String;
}

/// What the database needs besides its config.
pub struct DatabaseDeps {
    pub logger: Arc<dyn Logger>,
}

pub struct SqlDatabase {
    deps: DatabaseDeps,
    connection: String,
}

impl SqlDatabase {
    pub fn new(deps: DatabaseDeps, config: &Config) -> Self {
        Self { deps, connection: config.connection.clone() }
    }
}

impl Database for SqlDatabase {
    fn query(&self, sql: &str) -> String {
        self.deps.logger.log(&format!("Executing query: {sql}"));
        format!("Results from {}", self.connection)
    }
}

# fn main() {
let logger = Arc::new(MemoryLogger::default());
let db = SqlDatabase::new(DatabaseDeps { logger: logger.clone() }, &Config { connection: "mysql://hostname/db".into() });
assert_eq!(db.query("SELECT * FROM users"), "Results from mysql://hostname/db");
assert_eq!(*logger.0.lock().unwrap(), ["Executing query: SELECT * FROM users"]);
# }
```

## Wiring it together

Putting services together is ordinary code in the assembly crate: build the logger, pass it to the database, keep whichever services the app needs.

```rust
# use std::sync::Arc;
# #[derive(Clone)] pub struct Config { pub log_level: String, pub connection: String }
# pub trait Logger: Send + Sync { fn log(&self, message: &str); }
# pub trait Database: Send + Sync { fn query(&self, sql: &str) -> String; }
# pub struct ConsoleLogger { level: String }
# impl ConsoleLogger { pub fn new(c: &Config) -> Self { Self { level: c.log_level.clone() } } }
# impl Logger for ConsoleLogger { fn log(&self, m: &str) { println!("[{}] {m}", self.level) } }
# pub struct DatabaseDeps { pub logger: Arc<dyn Logger> }
# pub struct SqlDatabase { deps: DatabaseDeps, connection: String }
# impl SqlDatabase { pub fn new(deps: DatabaseDeps, c: &Config) -> Self { Self { deps, connection: c.connection.clone() } } }
# impl Database for SqlDatabase { fn query(&self, sql: &str) -> String { self.deps.logger.log(&format!("Executing query: {sql}")); format!("Results from {}", self.connection) } }
/// What the app keeps.
pub struct Services {
    pub config: Config,
    pub database: Arc<dyn Database>,
}

/// The assembly crate's `build`.
pub fn build(config: Config) -> Services {
    // The logger is built from the config.
    let logger: Arc<dyn Logger> = Arc::new(ConsoleLogger::new(&config));
    // The database is built from the logger and the config.
    let database = Arc::new(SqlDatabase::new(DatabaseDeps { logger }, &config));
    Services { config, database }
}

# fn main() {
let services = build(Config { log_level: "INFO".into(), connection: "mysql://hostname/db".into() });
assert_eq!(services.config.log_level, "INFO");
assert_eq!(services.database.query("SELECT 1"), "Results from mysql://hostname/db");
# }
```

The type checker checks the wiring: leave out the logger and `DatabaseDeps` doesn't compile; pass a database where a logger is expected and it doesn't compile.

## Running the program

`main` builds the services and passes the program the one it needs:

```rust
# use std::sync::Arc;
# pub trait Database: Send + Sync { fn query(&self, sql: &str) -> String; }
# pub struct Services { pub database: Arc<dyn Database> }
# struct Fixed; impl Database for Fixed { fn query(&self, _: &str) -> String { "Results from mysql://hostname/db".into() } }
# fn build() -> Services { Services { database: Arc::new(Fixed) } }
//              ┌─── needs a Database
//              ▼
pub fn program(database: &dyn Database) -> String {
    database.query("SELECT * FROM users")
}

# fn main() {
// In main: build everything once, then run.
let services = build();
let result = program(services.database.as_ref());
# assert_eq!(result, "Results from mysql://hostname/db");
# }
```

## A service that is the app

Some apps *are* a long-running service, like an HTTP server. That's a server type whose `run` method serves until a shutdown signal:

```rust
# use std::future::Future;
pub struct Server {
    port: u16,
}

impl Server {
    pub fn new(port: u16) -> Self {
        Self { port }
    }

    /// Serve until `shutdown` completes.
    pub async fn run(self, shutdown: impl Future<Output = ()>) -> String {
        println!("Listening on http://localhost:{}", self.port);
        shutdown.await; // a real server selects between requests and this
        format!("stopped serving on {}", self.port)
    }
}

# #[tokio::main(flavor = "current_thread")]
# async fn main() {
let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
let server = tokio::spawn(Server::new(3000).run(async { stopped.await.ok(); }));
stop.send(()).unwrap(); // in main: on Ctrl-C (tokio::signal::ctrl_c)
assert_eq!(server.await.unwrap(), "stopped serving on 3000");
# }
```

## Logging whether it was built

A constructor returns a `Result`, so `inspect` and `inspect_err` can log how building it went:

```rust
# use std::collections::HashMap;
#[derive(Debug, thiserror::Error)]
#[error("HOST is not set")]
pub struct MissingHost;

pub struct Server {
    pub host: String,
}

impl Server {
    pub fn new(vars: &HashMap<String, String>) -> Result<Self, MissingHost> {
        Ok(Self { host: vars.get("HOST").cloned().ok_or(MissingHost)? })
    }
}

# fn main() {
let server = Server::new(&HashMap::new())
    .inspect(|s| tracing::info!(host = %s.host, "server built"))
    .inspect_err(|e| tracing::error!(error = %e, "server failed to build"));
assert!(server.is_err());
# }
```

## When building fails

A fallback for a service that can't be built is another implementation of the same trait, chosen with a `match`:

```rust
# use std::{collections::HashMap, sync::Arc};
pub trait Database: Send + Sync {
    fn name(&self) -> &str;
}

#[derive(Debug, thiserror::Error)]
#[error("CONNECTION_STRING is not set")]
pub struct ConnectError;

pub struct Postgres;
impl Postgres {
    pub fn connect(vars: &HashMap<String, String>) -> Result<Self, ConnectError> {
        vars.get("CONNECTION_STRING").map(|_| Postgres).ok_or(ConnectError)
    }
}
impl Database for Postgres {
    fn name(&self) -> &str { "postgres" }
}

#[derive(Default)]
pub struct InMemory;
impl Database for InMemory {
    fn name(&self) -> &str { "in-memory" }
}

pub fn database(vars: &HashMap<String, String>) -> Arc<dyn Database> {
    match Postgres::connect(vars) {
        Ok(db) => Arc::new(db),
        Err(error) => {
            tracing::warn!(%error, "falling back to the in-memory database");
            Arc::new(InMemory)
        }
    }
}

# fn main() {
assert_eq!(database(&HashMap::new()).name(), "in-memory");
# }
```

Fall back only where the fallback is really acceptable: a demo or a local tool. A production server that can't reach its database should fail to start, loudly.

## A full example: a service that needs a service

A trait, plus an implementation whose `new` takes its `Deps`, is all a service needs. The assembly crate calls `new` with the real dependencies, and a test calls it with fakes.

Here a `Cache` reads its entries through a `FileSystem` service:

```rust
# use std::{future::Future, io, pin::Pin, sync::Arc};
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

// ── the `fs` contract ──
pub trait FileSystem: Send + Sync {
    fn read_to_string(&self, path: String) -> BoxFuture<'_, io::Result<String>>;
}

// ── the `cache` contract ──
pub trait Cache: Send + Sync {
    fn lookup(&self, key: &str) -> BoxFuture<'_, io::Result<String>>;
}

// ── `cache-fs`: the implementation, with its dependencies ──
pub struct CacheDeps {
    pub fs: Arc<dyn FileSystem>,
}

pub struct FsCache {
    deps: CacheDeps,
}

impl FsCache {
    pub fn new(deps: CacheDeps) -> Self {
        Self { deps }
    }
}

impl Cache for FsCache {
    fn lookup(&self, key: &str) -> BoxFuture<'_, io::Result<String>> {
        self.deps.fs.read_to_string(format!("cache/{key}"))
    }
}
# fn main() {}
```

The assembly crate builds the real one with `FsCache::new(CacheDeps { fs: real_fs })`. Whoever needs a cache takes an `Arc<dyn Cache>` (see [Defining and Using a Service](/services/defining-services/)).

### Testing it with a fake dependency

To test `FsCache` without a real file system, construct it with a fake one:

```rust
# use std::{collections::HashMap, future::Future, io, pin::Pin, sync::Arc};
# pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
# pub trait FileSystem: Send + Sync { fn read_to_string(&self, path: String) -> BoxFuture<'_, io::Result<String>>; }
# pub trait Cache: Send + Sync { fn lookup(&self, key: &str) -> BoxFuture<'_, io::Result<String>>; }
# pub struct CacheDeps { pub fs: Arc<dyn FileSystem> }
# pub struct FsCache { deps: CacheDeps }
# impl FsCache { pub fn new(deps: CacheDeps) -> Self { Self { deps } } }
# impl Cache for FsCache { fn lookup(&self, key: &str) -> BoxFuture<'_, io::Result<String>> { self.deps.fs.read_to_string(format!("cache/{key}")) } }
/// The fake file system (in `fs-fake`).
pub struct MemoryFs(HashMap<String, String>);

impl FileSystem for MemoryFs {
    fn read_to_string(&self, path: String) -> BoxFuture<'_, io::Result<String>> {
        let found = self.0.get(&path).cloned().ok_or_else(|| io::Error::from(io::ErrorKind::NotFound));
        Box::pin(async move { found })
    }
}

# #[tokio::main(flavor = "current_thread")]
# async fn main() {
let fs = Arc::new(MemoryFs(HashMap::from([("cache/my-key".into(), "File Content...".into())])));
let cache = FsCache::new(CacheDeps { fs });
assert_eq!(cache.lookup("my-key").await.unwrap(), "File Content...");
assert_eq!(cache.lookup("other").await.unwrap_err().kind(), io::ErrorKind::NotFound);
# }
```

### Faking the service itself

Or skip the cache's dependencies entirely and give the code under test a fake `Cache`:

```rust
# use std::{future::Future, io, pin::Pin, sync::Arc};
# pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
# pub trait Cache: Send + Sync { fn lookup(&self, key: &str) -> BoxFuture<'_, io::Result<String>>; }
pub struct CacheFake;

impl Cache for CacheFake {
    fn lookup(&self, key: &str) -> BoxFuture<'_, io::Result<String>> {
        let value = format!("Cached by Mock: {key}");
        Box::pin(async move { Ok(value) })
    }
}

# #[tokio::main(flavor = "current_thread")]
# async fn main() {
let cache: Arc<dyn Cache> = Arc::new(CacheFake);
assert_eq!(cache.lookup("my-key").await.unwrap(), "Cached by Mock: my-key");
# }
```

Which to use: fake the *dependency* (`MemoryFs`) when the test is about `FsCache`; fake the *service* (`CacheFake`) when the test is about something that uses a cache.

Both fakes above are written by hand, to show there's nothing hidden in one. In our own crates a fake that only answers and records isn't written: `#[architect::service(fake)]` generates it (see [Testing Against a Fake](/services/testing-with-a-fake/)). `MemoryFs` is the kind still worth writing by hand, because it *behaves*: it really holds files.

## Rules

- **A service's dependencies are its constructor's `Deps`**, never its trait's method parameters.
- **Configuration is a typed struct**, parsed once in `main` with typed errors, and passed to the constructors that need it.
- **Constructors that can fail return a typed error.** The assembly decides what a failure means: stop, or fall back.
- **All wiring happens in the assembly crate**, in plain code, in dependency order. There's no container and nothing to register.
