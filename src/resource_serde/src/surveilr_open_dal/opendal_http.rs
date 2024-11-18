use opendal::{services::Http, Error as OpenDalError, Operator, Result as OpenDalResult};
use rusqlite::{
    ffi,
    vtab::{
        self, eponymous_only_module, CreateVTab, IndexConstraintOp, IndexInfo, VTab, VTabCursor,
        VTabKind,
    },
    Connection, Error, Result,
};
use tokio::{runtime::Handle, task};

#[repr(C)]
struct SurveilrDalHttpTable {
    base: ffi::sqlite3_vtab,
}

impl CreateVTab<'_> for SurveilrDalHttpTable {
    const KIND: VTabKind = VTabKind::EponymousOnly;
}

#[repr(C)]
struct SurveilrDalHttpCursor {
    base: ffi::sqlite3_vtab_cursor,
    current_row: usize,
    data: Vec<String>,
}

unsafe impl<'vtab> VTab<'vtab> for SurveilrDalHttpTable {
    type Aux = ();
    type Cursor = SurveilrDalHttpCursor;

    fn connect(
        _db: &mut vtab::VTabConnection,
        _aux: Option<&Self::Aux>,
        _args: &[&[u8]],
    ) -> Result<(String, Self)> {
        let schema = "
            CREATE TABLE x(
                res TEXT, 
                endpoint HIDDEN
            )
        ";
        Ok((
            schema.to_owned(),
            SurveilrDalHttpTable {
                base: ffi::sqlite3_vtab::default(),
            },
        ))
    }

    fn best_index(&self, info: &mut IndexInfo) -> Result<()> {
        let relevant_constraints: Vec<(usize, i32)> = info
            .constraints()
            .enumerate()
            .filter_map(|(i, constraint)| {
                if constraint.column() == 1
                    && constraint.is_usable()
                    && constraint.operator() == IndexConstraintOp::SQLITE_INDEX_CONSTRAINT_EQ
                {
                    Some((i, 1))
                } else {
                    None
                }
            })
            .collect();

        for (index, argv_index) in relevant_constraints {
            let mut usage = info.constraint_usage(index);
            usage.set_argv_index(argv_index);
            usage.set_omit(true);
        }

        info.set_estimated_cost(1.0);

        Ok(())
    }

    fn open(&mut self) -> Result<Self::Cursor> {
        Ok(SurveilrDalHttpCursor {
            base: ffi::sqlite3_vtab_cursor::default(),
            data: Vec::new(),
            current_row: 0,
        })
    }
}

async fn get_http_data(op: &Operator) -> OpenDalResult<Vec<String>> {
    let content = op.read("").await?;
    let res = String::from_utf8(content.to_vec())
        .map_err(|err| OpenDalError::new(opendal::ErrorKind::Unexpected, err.to_string()))?;
    println!("{res}");

    Ok(vec![String::new()])
}

unsafe impl VTabCursor for SurveilrDalHttpCursor {
    fn filter(
        &mut self,
        _idx_num: std::os::raw::c_int,
        _idx_str: Option<&str>,
        args: &vtab::Values<'_>,
    ) -> Result<()> {
        if args.is_empty() {
            return Err(Error::ModuleError(
                "Missing required path argument.".to_string(),
            ));
        }

        let endpoint: String = args.get::<String>(0)?.to_string();
        let http_builder = Http::default().endpoint(&endpoint);
        let operator = Operator::new(http_builder)
            .map_err(|err| Error::UserFunctionError(Box::new(err)))?
            .finish();

        let data = task::block_in_place(|| Handle::current().block_on(get_http_data(&operator)))
            .map_err(|err| Error::ModuleError(err.to_string()))?;

        self.data = data;
        self.current_row = 0;
        Ok(())
    }

    fn next(&mut self) -> Result<()> {
        self.current_row += 1;
        Ok(())
    }

    fn eof(&self) -> bool {
        self.current_row >= self.data.len()
    }

    fn column(&self, ctx: &mut vtab::Context, i: std::os::raw::c_int) -> Result<()> {
        let row = &self.data[self.current_row];
        match i {
            0 => ctx.set_result(&row),
            _ => Err(Error::ModuleError("Invalid column index".to_string())),
        }
    }

    fn rowid(&self) -> Result<i64> {
        Ok(self.current_row as i64)
    }
}

pub fn load_surveilr_udi_dal_http(conn: &Connection) -> Result<()> {
    conn.create_module(
        "surveilr_udi_dal_http",
        eponymous_only_module::<SurveilrDalHttpTable>(),
        None,
    )
}
