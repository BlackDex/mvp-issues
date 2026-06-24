#[macro_use]
extern crate diesel;

mod schema {
    table! {
        __diesel_schema_migrations (version) {
            version -> Text,
            run_on -> Timestamp,
        }
    }
}

mod models {
    use crate::schema::__diesel_schema_migrations;

    #[derive(Debug, Queryable, Selectable, QueryableByName)]
    #[diesel(table_name = __diesel_schema_migrations)]
    #[diesel(primary_key(version))]
    #[allow(dead_code)]
    pub struct DieselSchemaMigrations {
        pub version: String,
        pub run_on: chrono::NaiveDateTime,
    }

    #[derive(Debug, Queryable, Selectable, QueryableByName)]
    #[diesel(table_name = __diesel_schema_migrations)]
    #[diesel(primary_key(version))]
    #[allow(dead_code)]
    pub struct DieselSchemaMigrationsVersionOnly {
        pub version: String,
    }
}

mod query_logger {
    use diesel::connection::{Instrumentation, InstrumentationEvent};
    pub fn simple_logger() -> Option<Box<dyn Instrumentation>> {
        Some(Box::new(|event: InstrumentationEvent<'_>| match event {
            InstrumentationEvent::FinishEstablishConnection {
                url,
                error,
                ..
            } => {
                if let Some(e) = error {
                    eprintln!("\n[ERROR] Error during establishing a connection with {url}: {e:?}\n");
                } else {
                    println!("\n[INFO] Connection established: {url}\n");
                }
            }
            InstrumentationEvent::StartQuery {
                query,
                ..
            } => {
                println!("\n[QUERY] {query:?}");
            }
            _ => {}
        }))
    }
}

use diesel::mysql::MysqlConnection;
use diesel::{Connection, RunQueryDsl, prelude::*};
use diesel_migrations::{embed_migrations, EmbeddedMigrations, MigrationHarness};

pub fn establish_connection() -> MysqlConnection {
    let database_url = std::env::var("MYSQL_DATABASE_URL")
        .or_else(|_| std::env::var("DATABASE_URL"))
        .expect("DATABASE_URL must be set");
    MysqlConnection::establish(&database_url)
        .unwrap_or_else(|e| panic!("Failed to connect, error: {e}"))
}


fn main() {
    pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations/example");

    use models::*;
    use schema::__diesel_schema_migrations::dsl::*;

    let lib_version = unsafe { mysqlclient_sys::mysql_get_client_version() };
    println!("mysql/mariadb lib version: {lib_version:?}");

    let srv_version = std::str::from_utf8(mysqlclient_sys::MYSQL_SERVER_VERSION).ok().unwrap();
    println!("mysql/mariadb srv version: {srv_version}");

    let version_id = mysqlclient_sys::MYSQL_VERSION_ID;
    println!("mysql/mariadb version id: {version_id}");

    drop(diesel::connection::set_default_instrumentation(query_logger::simple_logger));
    let connection = &mut establish_connection();

    // Disable Foreign Key Checks for migrations
    diesel::sql_query("SET FOREIGN_KEY_CHECKS = 0")
        .execute(connection)
        .expect("Failed to disable Foreign Key Checks during migrations");

    if let Err(e) = connection.run_pending_migrations(MIGRATIONS) {
        eprintln!("\n[ERROR] Error running migrations: {e:?}\n");
    }

    // Enable Foreign Key Checks again
    diesel::sql_query("SET FOREIGN_KEY_CHECKS = 1")
        .execute(connection)
        .expect("Failed to disable Foreign Key Checks during migrations");

    // Get all the migration rows
    let rows = __diesel_schema_migrations
        .select(DieselSchemaMigrations::as_select())
        .load(connection)
        .expect("Error loading");

    println!("Schema select rows seen: {}", rows.len());
    println!("First row element: {:?}", rows.first());
    println!("Last row element: {:?}", rows.last());

    // Now use the min/max select features
    // These will result in an empty string with a broken version
    use diesel::dsl::{max, min};
    let min_version: Option<String> = __diesel_schema_migrations
        .select(min(version))
        .first(connection)
        .expect("Failed to get min(version)");
    println!("Min version: {min_version:?}");

    let max_version: Option<String> = __diesel_schema_migrations
        .select(max(version))
        .first(connection)
        .expect("Failed to get max(version)");
    println!("Max version: {max_version:?}");
}
