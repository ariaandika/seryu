use core::{pin, task};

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
mod startup;
mod query;

pub fn connect() -> Result<(), Error> {
    let mut cx = task::Context::from_waker(task::Waker::noop());
    let task::Poll::Ready(_) = pin::pin!(connect_inner()).poll(&mut cx) else {
        unreachable!("socket was set to non-blocking")
    };
    Err(Error)
}

async fn connect_inner() -> Result<(), Error> {
    // let mut conn = Postgres::connect_unix(c"/run/postgresql/.s.PGSQL.5432")?;

    let name = NameGen::new();
    let mut conn = Postgres::connect_default()?;

    startup::Startup::new("deuzo", None, None, &mut conn).await?;

    let mut query = query::Query::new(name.next(), name.next(), "SELECT * FROM protocols");

    while let Some(cols) = query.fetch(&mut conn).await? {
        log::info!("query 1: {cols:?}");
    }

    let mut query = query::Query::new(name.next(), name.next(), "SELECT *, 'nice' FROM protocols");

    while let Some(cols) = query.fetch(&mut conn).await? {
        log::info!("query 2: {cols:?}");
    }

    let res = query::insert(&mut conn);
    log::info!("insert query: {res:?}");

    Ok(())
}
