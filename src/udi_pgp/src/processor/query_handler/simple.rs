use async_trait::async_trait;
use pgwire::{
    api::{query::SimpleQueryHandler, results::Response, ClientInfo},
    error::PgWireResult,
};
use tracing::{debug, debug_span, info_span, Instrument};
use uuid::Uuid;

use crate::{
    parser::{stmt::StmtType, UdiPgpQueryParser},
    processor::UdiPgpProcessor,
};

#[async_trait]
impl SimpleQueryHandler for UdiPgpProcessor {
    async fn do_query<'a, C>(
        &self,
        client: &mut C,
        query: &'a str,
    ) -> PgWireResult<Vec<Response<'a>>>
    where
        C: ClientInfo + Unpin + Send + Sync,
    {
        let config = self.read_config().await?;
        let query_id = Uuid::new_v4();

        let span = if config.verbose {
            debug_span!("simple query handler", query_text = query, query_id = ?query_id)
        } else {
            info_span!("simple query handler", query_text = query, query_id = ?query_id)
        };

        async {
            let mut statement = UdiPgpQueryParser::parse(query, false)?;
            debug!("Executing query: {query}");
            debug!("Parsed statement: {:#?}", statement);

            let response = match statement.stmt_type {
                StmtType::Config => self.handle_config(&statement, &query_id).await?,
                StmtType::Driver => self.handle_driver(query.to_string())?,
                StmtType::Supplier => {
                    self.handle_supplier(client, &mut statement, &query_id)
                        .await?
                }
                StmtType::Introspection => self.handle_introspection(&statement, &query_id).await?,
            };
            Ok(vec![response])
        }
        .instrument(span)
        .await
    }
}
