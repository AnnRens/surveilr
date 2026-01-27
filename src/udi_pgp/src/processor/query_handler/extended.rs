use std::sync::Arc;

use async_trait::async_trait;
use pgwire::{
    api::{
        portal::{Format, Portal},
        query::ExtendedQueryHandler,
        results::{DescribePortalResponse, DescribeResponse, DescribeStatementResponse, Response},
        stmt::StoredStatement,
        ClientInfo,
    },
    error::{ErrorInfo, PgWireError, PgWireResult},
};
use tracing::debug;
use uuid::Uuid;

use crate::{
    introspection::IntrospectionBackend,
    parser::{
        stmt::{StmtType, UdiPgpStatment},
        UdiPgpQueryParser,
    },
    processor::UdiPgpProcessor,
};

use super::row_desc_from_stmt;

#[async_trait]
impl ExtendedQueryHandler for UdiPgpProcessor {
    type Statement = UdiPgpStatment;
    type QueryParser = UdiPgpQueryParser;

    fn query_parser(&self) -> Arc<Self::QueryParser> {
        self.query_parser.clone().into()
    }

    async fn do_query<C>(
        &self,
        client: &mut C,
        portal: &Portal<Self::Statement>,
        _max_rows: usize,
    ) -> PgWireResult<Response>
    where
        C: ClientInfo + Unpin + Send + Sync,
    {
        let mut stmt = portal.statement.statement.clone();
        let query = stmt.query.clone();

        debug!("Executing query: {}", &query);
        debug!("Parsed statement: {:#?}", stmt);

        let query_id = Uuid::new_v4();

        Ok(match stmt.stmt_type {
            StmtType::Config => self.handle_config(&stmt, &query_id).await?,
            StmtType::Driver => self.handle_driver(query)?,
            StmtType::Supplier => self.handle_supplier(client, &mut stmt, &query_id).await?,
            StmtType::Introspection => self.handle_introspection(&stmt, &query_id).await?,
        })
    }

    async fn do_describe_statement<C>(
        &self,
        _client: &mut C,
        stmt: &StoredStatement<Self::Statement>,
    ) -> PgWireResult<DescribeStatementResponse>
    where
        C: ClientInfo + Unpin + Send + Sync,
    {
        let param_types: Vec<_> = stmt.parameter_types.iter().filter_map(|t| t.clone()).collect();
        let stmt = &stmt.statement;

        match stmt.stmt_type {
            StmtType::Config => Ok(DescribeStatementResponse::no_data()),
            StmtType::Driver => {
                let query = stmt.query.clone();
                match self.handle_driver(query)? {
                    Response::Query(res) => {
                        let fields = res.row_schema();
                        Ok(DescribeStatementResponse::new(param_types, fields.to_vec()))
                    }
                    _ => Ok(DescribeStatementResponse::no_data()),
                }
            }
            StmtType::Introspection => {
                let config = self.read_config().await?;
                let introspection = IntrospectionBackend::new(&config.admin_state_fs_path)
                    .map_err(|err| {
                        PgWireError::UserError(Box::new(ErrorInfo::new(
                            "FATAL".to_string(),
                            "INTROSPECTION".to_string(),
                            err.to_string(),
                        )))
                    })?;
                introspection.do_describe_statement(stmt, param_types)
            }
            _ => row_desc_from_stmt(stmt, &Format::UnifiedBinary)
                .map(|fields| DescribeStatementResponse::new(param_types, fields)),
        }
    }

    async fn do_describe_portal<C>(
        &self,
        _client: &mut C,
        portal: &Portal<Self::Statement>,
    ) -> PgWireResult<DescribePortalResponse>
    where
        C: ClientInfo + Unpin + Send + Sync,
    {
        let stmt = &portal.statement.statement;
        match stmt.stmt_type {
            StmtType::Config => Ok(DescribePortalResponse::no_data()),
            StmtType::Driver => {
                let query = stmt.query.clone();
                match self.handle_driver(query)? {
                    Response::Query(res) => {
                        let fields = res.row_schema();
                        Ok(DescribePortalResponse::new(fields.to_vec()))
                    }
                    _ => Ok(DescribePortalResponse::no_data()),
                }
            }
            StmtType::Introspection => {
                let config = self.read_config().await?;
                let introspection = IntrospectionBackend::new(&config.admin_state_fs_path)
                    .map_err(|err| {
                        PgWireError::UserError(Box::new(ErrorInfo::new(
                            "FATAL".to_string(),
                            "INTROSPECTION".to_string(),
                            err.to_string(),
                        )))
                    })?;
                introspection.do_describe_portal(stmt, &portal.result_column_format)
            }
            _ => row_desc_from_stmt(stmt, &portal.result_column_format)
                .map(DescribePortalResponse::new),
        }
    }
}
