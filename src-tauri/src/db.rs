use rusqlite::{Connection, OptionalExtension};
use std::{fs, path::PathBuf, sync::Mutex};
use tauri::{AppHandle, Manager};

pub struct AppState {
    pub conn: Mutex<Connection>,
    pub db_path: PathBuf,
}

pub fn init(app: &AppHandle) -> Result<AppState, String> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|err| format!("failed to resolve app data directory: {err}"))?;

    fs::create_dir_all(&app_data_dir)
        .map_err(|err| format!("failed to create app data directory: {err}"))?;

    let db_path = app_data_dir.join("order-manager.sqlite");
    let conn =
        Connection::open(&db_path).map_err(|err| format!("failed to open database: {err}"))?;

    configure_connection(&conn)?;

    Ok(AppState {
        conn: Mutex::new(conn),
        db_path,
    })
}

pub fn configure_connection(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        "
        PRAGMA foreign_keys = ON;
        PRAGMA journal_mode = WAL;
        PRAGMA synchronous = NORMAL;
        ",
    )
    .map_err(|err| format!("failed to configure database: {err}"))?;

    conn.execute_batch(include_str!("db/migrations/001_init.sql"))
        .map_err(|err| format!("failed to run database migrations: {err}"))?;

    migrate_allow_empty_customer_batch_aluminum_price(conn)?;

    Ok(())
}

/// Older databases required a positive aluminum price on customer inventory
/// batches. The price may now stay empty until outbound delivery, where the
/// weekly average is entered, so rebuild the table with a >= 0 check.
fn migrate_allow_empty_customer_batch_aluminum_price(conn: &Connection) -> Result<(), String> {
    let table_sql: Option<String> = conn
        .query_row(
            "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'customer_inventory_batches'",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(|err| format!("failed to inspect customer inventory batches table: {err}"))?;

    let Some(table_sql) = table_sql else {
        return Ok(());
    };

    if !table_sql.contains("CHECK (aluminum_ingot_price_x100 > 0)") {
        return Ok(());
    }

    conn.execute_batch(
        "
        PRAGMA foreign_keys = OFF;
        BEGIN;
        CREATE TABLE customer_inventory_batches_new (
          id TEXT PRIMARY KEY,
          customer_id TEXT NOT NULL,
          customer_name TEXT NOT NULL,
          customer_address TEXT NOT NULL DEFAULT '',
          historical_order_date TEXT,
          historical_order_ref TEXT NOT NULL DEFAULT '',
          aluminum_ingot_price_x100 INTEGER NOT NULL DEFAULT 0 CHECK (aluminum_ingot_price_x100 >= 0),
          pricing_tax_included INTEGER NOT NULL DEFAULT 1 CHECK (pricing_tax_included IN (0, 1)),
          bridge_processing_fee_x100 INTEGER NOT NULL DEFAULT 0 CHECK (bridge_processing_fee_x100 >= 0),
          powder_processing_fee_x100 INTEGER NOT NULL DEFAULT 0 CHECK (powder_processing_fee_x100 >= 0),
          billet_processing_fee_x100 INTEGER NOT NULL DEFAULT 0 CHECK (billet_processing_fee_x100 >= 0),
          oxidation_processing_fee_x100 INTEGER NOT NULL DEFAULT 0 CHECK (oxidation_processing_fee_x100 >= 0),
          electrophoresis_processing_fee_x100 INTEGER NOT NULL DEFAULT 0 CHECK (electrophoresis_processing_fee_x100 >= 0),
          source_order_id TEXT,
          note TEXT NOT NULL DEFAULT '',
          created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
          updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
          FOREIGN KEY (customer_id) REFERENCES customers(id),
          FOREIGN KEY (source_order_id) REFERENCES orders(id)
        );
        INSERT INTO customer_inventory_batches_new (
          id, customer_id, customer_name, customer_address, historical_order_date,
          historical_order_ref, aluminum_ingot_price_x100, pricing_tax_included,
          bridge_processing_fee_x100, powder_processing_fee_x100,
          billet_processing_fee_x100, oxidation_processing_fee_x100,
          electrophoresis_processing_fee_x100, source_order_id, note,
          created_at, updated_at
        )
        SELECT
          id, customer_id, customer_name, customer_address, historical_order_date,
          historical_order_ref, aluminum_ingot_price_x100, pricing_tax_included,
          bridge_processing_fee_x100, powder_processing_fee_x100,
          billet_processing_fee_x100, oxidation_processing_fee_x100,
          electrophoresis_processing_fee_x100, source_order_id, note,
          created_at, updated_at
        FROM customer_inventory_batches;
        DROP TABLE customer_inventory_batches;
        ALTER TABLE customer_inventory_batches_new RENAME TO customer_inventory_batches;
        CREATE UNIQUE INDEX IF NOT EXISTS idx_customer_inventory_batches_source_order
          ON customer_inventory_batches(source_order_id)
          WHERE source_order_id IS NOT NULL;
        CREATE INDEX IF NOT EXISTS idx_customer_inventory_batches_customer_id
          ON customer_inventory_batches(customer_id);
        CREATE INDEX IF NOT EXISTS idx_customer_inventory_batches_historical_order_date
          ON customer_inventory_batches(historical_order_date DESC);
        COMMIT;
        PRAGMA foreign_keys = ON;
        ",
    )
    .map_err(|err| format!("failed to migrate customer inventory batches table: {err}"))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_customer_batch_table_to_allow_empty_aluminum_price() {
        let conn = Connection::open_in_memory().expect("open in-memory database");
        conn.execute_batch(
            "
            CREATE TABLE customers (id TEXT PRIMARY KEY);
            CREATE TABLE orders (id TEXT PRIMARY KEY);
            CREATE TABLE customer_inventory_batches (
              id TEXT PRIMARY KEY,
              customer_id TEXT NOT NULL,
              customer_name TEXT NOT NULL,
              customer_address TEXT NOT NULL DEFAULT '',
              historical_order_date TEXT,
              historical_order_ref TEXT NOT NULL DEFAULT '',
              aluminum_ingot_price_x100 INTEGER NOT NULL CHECK (aluminum_ingot_price_x100 > 0),
              pricing_tax_included INTEGER NOT NULL DEFAULT 1 CHECK (pricing_tax_included IN (0, 1)),
              bridge_processing_fee_x100 INTEGER NOT NULL DEFAULT 0 CHECK (bridge_processing_fee_x100 >= 0),
              powder_processing_fee_x100 INTEGER NOT NULL DEFAULT 0 CHECK (powder_processing_fee_x100 >= 0),
              billet_processing_fee_x100 INTEGER NOT NULL DEFAULT 0 CHECK (billet_processing_fee_x100 >= 0),
              oxidation_processing_fee_x100 INTEGER NOT NULL DEFAULT 0 CHECK (oxidation_processing_fee_x100 >= 0),
              electrophoresis_processing_fee_x100 INTEGER NOT NULL DEFAULT 0 CHECK (electrophoresis_processing_fee_x100 >= 0),
              source_order_id TEXT,
              note TEXT NOT NULL DEFAULT '',
              created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
              updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
              FOREIGN KEY (customer_id) REFERENCES customers(id),
              FOREIGN KEY (source_order_id) REFERENCES orders(id)
            );
            INSERT INTO customers (id) VALUES ('CUS-001');
            INSERT INTO customer_inventory_batches (
              id, customer_id, customer_name, aluminum_ingot_price_x100
            ) VALUES ('BATCH-001', 'CUS-001', '测试客户', 2000000);
            ",
        )
        .expect("create old schema");

        migrate_allow_empty_customer_batch_aluminum_price(&conn).expect("migrate table");
        // Running again is a no-op.
        migrate_allow_empty_customer_batch_aluminum_price(&conn).expect("migrate again");

        conn.execute(
            "INSERT INTO customer_inventory_batches (
               id, customer_id, customer_name, aluminum_ingot_price_x100
             ) VALUES ('BATCH-002', 'CUS-001', '测试客户', 0)",
            [],
        )
        .expect("empty aluminum price is allowed after migration");

        let preserved_price: i64 = conn
            .query_row(
                "SELECT aluminum_ingot_price_x100 FROM customer_inventory_batches WHERE id = 'BATCH-001'",
                [],
                |row| row.get(0),
            )
            .expect("read preserved batch");
        assert_eq!(preserved_price, 2000000);
    }
}

pub fn close_connection(state: &AppState) {
    if let Ok(mut conn) = state.conn.lock() {
        let _ = conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
        if let Ok(memory_conn) = Connection::open_in_memory() {
            *conn = memory_conn;
        }
    }
}
