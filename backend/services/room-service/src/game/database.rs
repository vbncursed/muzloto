use super::{room::RoomState, store::Store};
use game_api::v1::Room;
use sha2::{Digest, Sha256};
use tokio::sync::{Mutex, MutexGuard};
use tokio_postgres::{Client, NoTls, Transaction, types::Json};
use tonic::Status;

type DbResult<T> = Result<T, tokio_postgres::Error>;

pub(super) enum Repository {
    Postgres {
        url: String,
        client: Mutex<Client>,
    },
    #[cfg(test)]
    Memory(Mutex<Store>),
}

fn unavailable(error: tokio_postgres::Error) -> Status {
    eprintln!("database operation failed: {error}");
    Status::unavailable("Room storage unavailable")
}

async fn connect(url: &str) -> DbResult<Client> {
    let (client, connection) = tokio_postgres::connect(url, NoTls).await?;
    tokio::spawn(async move {
        if let Err(error) = connection.await {
            eprintln!("database disconnected: {error}");
        }
    });
    Ok(client)
}

async fn migrate(client: &mut Client) -> DbResult<()> {
    let tx = client.transaction().await?;
    tx.batch_execute("SELECT pg_advisory_xact_lock(5068901)")
        .await?;
    tx.batch_execute(include_str!("../../migrations/001_rooms.sql"))
        .await?;
    for number in 1..=40 {
        tx.execute(
            "INSERT INTO bingo_cards (number, cells) VALUES ($1, $2)
             ON CONFLICT (number) DO UPDATE SET cells = EXCLUDED.cells
             WHERE bingo_cards.cells IS DISTINCT FROM EXCLUDED.cells",
            &[&(number as i32), &Json(game_api::card(number))],
        )
        .await?;
    }
    tx.commit().await
}

async fn connection<'a>(url: &str, client: &'a Mutex<Client>) -> DbResult<MutexGuard<'a, Client>> {
    let mut client = client.lock().await;
    if client.is_closed() {
        *client = connect(url).await?;
    }
    Ok(client)
}

async fn load(tx: &Transaction<'_>, code: &str) -> DbResult<Store> {
    let row = tx
        .query_opt(
            "SELECT snapshot FROM game_rooms WHERE code = $1 FOR UPDATE",
            &[&code],
        )
        .await?;
    decode(row)
}

async fn save(tx: &Transaction<'_>, code: &str, store: &Store) -> DbResult<()> {
    tx.execute(
        "UPDATE game_rooms SET snapshot = $2, updated_at = now() WHERE code = $1",
        &[&code, &Json(store)],
    )
    .await?;
    Ok(())
}

async fn allocate(
    tx: &Transaction<'_>,
    create: impl Fn(&mut Store) -> Result<Room, Status>,
) -> Result<Room, Status> {
    for _ in 0..32 {
        let mut store = Store::default();
        let room = create(&mut store)?;
        let rows = tx
            .execute(
                "INSERT INTO game_rooms (code, snapshot) VALUES ($1, $2)
             ON CONFLICT (code) DO NOTHING",
                &[&room.code, &Json(store)],
            )
            .await
            .map_err(unavailable)?;
        if rows == 1 {
            return Ok(room);
        }
    }
    Err(Status::resource_exhausted("Room codes unavailable"))
}

async fn session_room(tx: &Transaction<'_>, digest: &[u8]) -> DbResult<Option<String>> {
    // A row lock cannot protect the first use of a session, when there is no row yet.
    tx.query_one(
        "SELECT pg_advisory_xact_lock(hashtextextended(encode($1::bytea,'hex'),0))",
        &[&digest],
    )
    .await?;
    let row = tx
        .query_opt(
            "SELECT code FROM room_sessions WHERE token_digest = $1",
            &[&digest],
        )
        .await?;
    Ok(row.map(|row| row.get(0)))
}

impl Repository {
    pub async fn open(url: String) -> DbResult<Self> {
        let mut client = connect(&url).await?;
        migrate(&mut client).await?;
        Ok(Self::Postgres {
            url,
            client: Mutex::new(client),
        })
    }

    pub async fn ping(&self) -> Result<(), Status> {
        match self {
            #[cfg(test)]
            Self::Memory(_) => Ok(()),
            Self::Postgres { url, client } => {
                let client = connection(url, client).await.map_err(unavailable)?;
                client.simple_query("SELECT 1").await.map_err(unavailable)?;
                Ok(())
            }
        }
    }

    pub async fn read<T>(
        &self,
        code: &str,
        read: impl FnOnce(&RoomState) -> Result<T, Status>,
    ) -> Result<T, Status> {
        match self {
            #[cfg(test)]
            Self::Memory(memory) => read(memory.lock().await.room(code)?),
            Self::Postgres { url, client } => {
                let client = connection(url, client).await.map_err(unavailable)?;
                let mut store = snapshot(&client, code).await.map_err(unavailable)?;
                read(store.room(code)?)
            }
        }
    }

    // The transaction owns the only mutable snapshot. Cancelling an RPC before commit
    // drops the transaction. A lost commit acknowledgement is reconciled by request ID.
    pub async fn change<T>(
        &self,
        code: &str,
        apply: impl FnOnce(&mut Store) -> Result<T, Status>,
    ) -> Result<T, Status> {
        match self {
            #[cfg(test)]
            Self::Memory(memory) => apply(&mut *memory.lock().await),
            Self::Postgres { url, client } => {
                let mut client = connection(url, client).await.map_err(unavailable)?;
                let tx = client.transaction().await.map_err(unavailable)?;
                let mut store = load(&tx, code).await.map_err(unavailable)?;
                let result = apply(&mut store);
                // Failed recovery attempts consume a slot in the per-room rate limiter.
                if let Err(error) = &result
                    && !matches!(error.message(), "RETURN_DENIED" | "RETURN_EXISTS")
                {
                    return result;
                }
                save(&tx, code, &store).await.map_err(unavailable)?;
                tx.commit().await.map_err(unavailable)?;
                result
            }
        }
    }

    pub async fn enter(
        &self,
        token: &str,
        target: Option<&str>,
        apply: impl Fn(&mut Store) -> Result<Room, Status>,
    ) -> Result<Room, Status> {
        match self {
            #[cfg(test)]
            Self::Memory(memory) => apply(&mut *memory.lock().await),
            Self::Postgres { url, client } => {
                let mut client = connection(url, client).await.map_err(unavailable)?;
                let tx = client.transaction().await.map_err(unavailable)?;
                let digest = Sha256::digest(token);
                let room = enter_session(&tx, &digest, target, apply).await?;
                tx.commit().await.map_err(unavailable)?;
                Ok(room)
            }
        }
    }
}

async fn enter_session(
    tx: &Transaction<'_>,
    digest: &[u8],
    target: Option<&str>,
    apply: impl Fn(&mut Store) -> Result<Room, Status>,
) -> Result<Room, Status> {
    if let Some(code) = session_room(tx, digest).await.map_err(unavailable)? {
        let mut store = load(tx, &code).await.map_err(unavailable)?;
        // A join token from a retired room can never become a new host token.
        store.room(&code)?;
        return apply(&mut store);
    }
    let room = match target {
        Some(code) => join(tx, code, apply).await,
        None => allocate(tx, apply).await,
    }?;
    tx.execute(
        "INSERT INTO room_sessions (token_digest, code) VALUES ($1, $2)",
        &[&digest, &room.code],
    )
    .await
    .map_err(unavailable)?;
    Ok(room)
}

async fn join(
    tx: &Transaction<'_>,
    code: &str,
    apply: impl FnOnce(&mut Store) -> Result<Room, Status>,
) -> Result<Room, Status> {
    let mut store = load(tx, code).await.map_err(unavailable)?;
    let room = apply(&mut store)?;
    save(tx, code, &store).await.map_err(unavailable)?;
    Ok(room)
}

async fn snapshot(client: &Client, code: &str) -> DbResult<Store> {
    let row = client
        .query_opt("SELECT snapshot FROM game_rooms WHERE code = $1", &[&code])
        .await?;
    decode(row)
}

fn decode(row: Option<tokio_postgres::Row>) -> DbResult<Store> {
    match row {
        Some(row) => Ok(row.try_get::<_, Json<Store>>(0)?.0),
        None => Ok(Store::default()),
    }
}
