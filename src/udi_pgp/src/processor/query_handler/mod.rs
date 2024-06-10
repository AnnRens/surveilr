use pgwire::{
    api::{
        portal::Format,
        results::FieldInfo,
        results::{QueryResponse, Response},
        ClientInfo,
    },
    error::{ErrorInfo, PgWireError, PgWireResult},
};
use tracing::info;
use uuid::Uuid;

use crate::{
    introspection::IntrospectionBackend, processor::UdiPgpProcessor, rssd_storage::RSSDStorage,
};

use crate::parser::stmt::UdiPgpStatment;

pub mod extended;
pub mod simple;

fn row_desc_from_stmt(stmt: &UdiPgpStatment, format: &Format) -> PgWireResult<Vec<FieldInfo>> {
    stmt.columns
        .iter()
        .enumerate()
        .map(|(idx, col)| {
            let field_type = &col.r#type;
            Ok(FieldInfo::new(
                col.name.to_owned(),
                None,
                None,
                field_type.clone(),
                format.format_for(idx),
            ))
        })
        .collect()
}

impl UdiPgpProcessor {
    async fn handle_supplier<'a, C: ClientInfo + Unpin + Send + Sync>(
        &self,
        client: &mut C,
        statement: &mut UdiPgpStatment,
        session_id: &Uuid,
    ) -> PgWireResult<Response<'a>> {
        let metadata = client.metadata();
        let (supplier_id, _) =
            Self::extract_supplier_and_database(metadata.get("database").map(|x| x.as_str()))?;

        let exec_supplier = self.exec_supplier.read().await;
        let supplier = exec_supplier.supplier(&supplier_id).await?;
        let mut supplier = supplier.lock().await;
        supplier.add_session_id(*session_id)?;

        info!("Supplier: {supplier_id} currently in use.");
        let (schema, rows) = (
            supplier.schema(statement).await?,
            supplier.execute(statement).await?,
        );

        if let Some(rssd_config) = &statement.rssd_storage_config {
            let mut rssd_storage = RSSDStorage::new(rssd_config.clone())?;
            let raw_response = supplier.raw_response();
            rssd_storage.write_to_rssd(raw_response, schema.clone(), &rows)?;
        }

        let row_stream = self.encode_rows(schema.clone().into(), &rows);
        let response = Response::Query(QueryResponse::new(schema.into(), row_stream));

        Ok(response)
    }

    async fn handle_introspection<'a>(
        &self,
        stmt: &UdiPgpStatment,
        _session_id: &Uuid,
    ) -> PgWireResult<Response<'a>> {
        let config = self.read_config().await?;
        let introspection =
            IntrospectionBackend::new(&config.admin_state_fs_path).map_err(|err| {
                PgWireError::UserError(Box::new(ErrorInfo::new(
                    "FATAL".to_string(),
                    "INTROSPECTION".to_string(),
                    err.to_string(),
                )))
            })?;
        introspection.do_query(stmt)
    }
}
