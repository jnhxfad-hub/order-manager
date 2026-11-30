use rusqlite::Connection;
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

    migrate_allow_unknown_thickness(conn)?;

    Ok(())
}

fn table_sql(conn: &Connection, table_name: &str) -> Option<String> {
    conn.query_row(
        "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = ?1",
        [table_name],
        |row| row.get::<_, String>(0),
    )
    .ok()
}

fn table_requires_positive_thickness(conn: &Connection, table_name: &str) -> bool {
    table_sql(conn, table_name)
        .map(|sql| sql.replace(' ', "").contains("thickness_mm_x100>0"))
        .unwrap_or(false)
}

fn migrate_allow_unknown_thickness(conn: &Connection) -> Result<(), String> {
    let rebuild_products = table_requires_positive_thickness(conn, "products");
    let rebuild_order_items = table_requires_positive_thickness(conn, "order_items");

    if !rebuild_products && !rebuild_order_items {
        return Ok(());
    }

    let mut sql = String::from("PRAGMA foreign_keys = OFF;\nBEGIN;\n");

    if rebuild_products {
        sql.push_str(
            "
            CREATE TABLE products_new (
              id TEXT PRIMARY KEY,
              product_name TEXT NOT NULL,
              mold_code TEXT NOT NULL,
              thickness_mm_x100 INTEGER NOT NULL CHECK (thickness_mm_x100 >= 0),
              weight_per_meter_kg_x1000 INTEGER NOT NULL CHECK (weight_per_meter_kg_x1000 > 0),
              deleted_at TEXT,
              created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
              updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
            );
            INSERT INTO products_new (
              id, product_name, mold_code, thickness_mm_x100, weight_per_meter_kg_x1000, deleted_at, created_at, updated_at
            )
            SELECT id, product_name, mold_code, thickness_mm_x100, weight_per_meter_kg_x1000, deleted_at, created_at, updated_at
            FROM products;
            DROP TABLE products;
            ALTER TABLE products_new RENAME TO products;
            CREATE UNIQUE INDEX IF NOT EXISTS idx_products_product_name_unique ON products(product_name);
            CREATE UNIQUE INDEX IF NOT EXISTS idx_products_mold_code_unique ON products(mold_code);
            ",
        );
    }

    if rebuild_order_items {
        sql.push_str(
            "
            CREATE TABLE order_items_new (
              id TEXT PRIMARY KEY,
              order_id TEXT NOT NULL,
              product_id TEXT,
              product_name TEXT NOT NULL,
              product_mold_code TEXT NOT NULL,
              thickness_mm_x100 INTEGER NOT NULL CHECK (thickness_mm_x100 >= 0),
              weight_per_meter_kg_x1000 INTEGER NOT NULL CHECK (weight_per_meter_kg_x1000 > 0),
              length_mm INTEGER NOT NULL CHECK (length_mm > 0),
              color TEXT NOT NULL,
              quantity INTEGER NOT NULL CHECK (quantity > 0),
              theoretical_weight_kg_x100 INTEGER NOT NULL CHECK (theoretical_weight_kg_x100 > 0),
              note TEXT,
              created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
              updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
              FOREIGN KEY (order_id) REFERENCES orders(id) ON DELETE CASCADE,
              FOREIGN KEY (product_id) REFERENCES products(id)
            );
            INSERT INTO order_items_new (
              id, order_id, product_id, product_name, product_mold_code, thickness_mm_x100, weight_per_meter_kg_x1000, length_mm, color, quantity, theoretical_weight_kg_x100, note, created_at, updated_at
            )
            SELECT id, order_id, product_id, product_name, product_mold_code, thickness_mm_x100, weight_per_meter_kg_x1000, length_mm, color, quantity, theoretical_weight_kg_x100, note, created_at, updated_at
            FROM order_items;
            DROP TABLE order_items;
            ALTER TABLE order_items_new RENAME TO order_items;
            CREATE INDEX IF NOT EXISTS idx_order_items_order_id ON order_items(order_id);
            CREATE INDEX IF NOT EXISTS idx_order_items_product_id ON order_items(product_id);
            ",
        );
    }

    sql.push_str("COMMIT;\nPRAGMA foreign_keys = ON;\n");

    conn.execute_batch(&sql)
        .map_err(|err| format!("failed to migrate unknown thickness support: {err}"))
}
