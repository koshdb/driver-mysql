//! MySQL and MariaDB sessions for the Kosh driver protocol.
use anyhow::{Result, ensure};
use database_domain::{ConnectionProfile, EngineKind};
pub use database_drivers::{
    DatabaseSession, sample_playground_datasets, session_manager, spatial_and_type_codecs,
};
use std::sync::Arc;

pub mod mysql_mariadb_driver;

/// Reject unrelated profiles before opening a file or contacting a server.
pub async fn open(profile: &ConnectionProfile) -> Result<Arc<dyn DatabaseSession>> {
    ensure!(
        matches!(profile.engine, EngineKind::MySql | EngineKind::MariaDb),
        "Expected a MySQL and MariaDB profile"
    );
    session_manager::ensure_tls_crypto_provider();
    let session = mysql_mariadb_driver::MysqlSession::connect(profile).await?;
    Ok(Arc::new(session))
}
