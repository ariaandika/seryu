pub use postgres::Postgres;

use crate::log;
use crate::pg::name::NameGen;
use crate::shared::Error;

// primitives
mod name;

// bytes
mod read;
mod write;

// connection
mod postgres;

// futures
pub mod startup;
mod query;

pub async fn example(conn: &mut Postgres) -> Result<(), Error> {
    // let mut conn = Postgres::connect_unix(c"/run/postgresql/.s.PGSQL.5432")?;
    let name = NameGen::new();

    let mut query = query::Query::new(name.next(), name.next(), "SELECT * FROM protocols");

    while let Some(cols) = query.fetch(conn).await? {
        log::info!("query 1: {cols:?}");
    }

    let mut query = query::Query::new(name.next(), name.next(), "SELECT *, 'nice' FROM protocols");

    while let Some(cols) = query.fetch(conn).await? {
        log::info!("query 2: {cols:?}");
    }

    let _res = query::insert;
    // log::info!("insert query: {res:?}");

    Ok(())
}
