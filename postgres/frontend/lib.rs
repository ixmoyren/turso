#![deny(unsafe_code)]
#![recursion_limit = "256"]
mod acl;
mod attrdefs;
mod attributes;
mod auth_members;
mod backend_functions;
mod catalog;
mod catalog_array;
mod catalog_columns;
mod catalog_functions;
mod catalog_session;
mod catalog_table;
mod catalog_writer;
mod classes;
mod constraints;
mod copy;
mod depends;
mod descriptions;
mod environment;
mod error;
mod facts;
mod function_body;
mod function_catalog;
mod functions;
mod identifiers;
mod indexes;
mod namespace;
mod oids;
mod open;
mod policies;
mod refusal;
mod roles;
mod ruleutils;
mod runtime;
mod schema_init;
mod schema_state;
mod sequence_rows;
mod session;
mod settings;
mod sql_functions;
mod statement;
mod time_zone;
mod type_catalog;
#[cfg(test)]
#[path = "tests/type_differential/mod.rs"]
mod type_differential;
mod typer;
mod typing;
mod user_types;
mod values;

pub use catalog::PostgresDialect;
pub use copy::CopyTextEncoder;
pub use error::{Error, ErrorReport, Result, sql_parse_error, sqlstate_error};
pub use functions::SERVER_VERSION;
pub use open::{OpenDatabaseState, open_database_async};
pub use session::PgConnection as Connection;
pub use session::{
    PgConnection, PgQueryRunner, TransactionState, open_database, open_database_with_io,
    split_statements, tursopg_database_opts,
};
pub use statement::{Statement, StatementResultKind, Warning};
pub use time_zone::check_time_zone;
pub use turso_core::{
    Database, DatabaseOpts, Func, LimboError, Numeric, OpenFlags, PlatformIO, StepResult, types,
};
pub use values::{TextType, client_type, value_binary, value_text};

pub mod vtab {
    pub use turso_core::VirtualTable;
}
