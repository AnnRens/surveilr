use anyhow::{anyhow, Context};
use rand::Rng;
use rusqlite::{functions::FunctionFlags, types::ValueRef, Connection};
use sha1::{Digest, Sha1};
use std::{cmp, io::Read, path::PathBuf};

#[derive(Clone, Debug)]
pub struct Deidentifier {
    pub db: PathBuf,
    pub sql: PathBuf,
}

impl Deidentifier {
    fn register_functions(&self, conn: &Connection) -> anyhow::Result<()> {
        conn.create_scalar_function("anonymize_name", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
            if let ValueRef::Null = ctx.get_raw(0) {
                return Ok(String::from("NULL"));
            };

            let pseudonym: String = rand::thread_rng()
                .sample_iter(&rand::distributions::Alphanumeric)
                .take(10)
                .map(char::from)
                .collect();
            Ok(pseudonym)
        })
        .map_err(|err| anyhow!("{err}"))
        .with_context(|| "[deidentification]: failed to register anonymize_name function")?;

        conn.create_scalar_function("mask", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
            if let ValueRef::Null = ctx.get_raw(0) {
                return Ok(String::from("NULL"));
            };
            Ok(String::from("*********"))
        })
        .map_err(|err| anyhow!("{err}"))
        .with_context(|| "[deidentification]: failed to register mask function")?;

        conn.create_scalar_function("generalize_age", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
            if let ValueRef::Null = ctx.get_raw(0) {
                return Ok(String::from("NULL"));
            };

            let input = ctx.get::<i32>(0)?;
            let generalized = match input {
                0..=18 => "0-18".to_string(),
                19..=35 => "19-35".to_string(),
                36..=50 => "36-50".to_string(),
                _ => "51+".to_string(),
            };
            Ok(generalized)
        })
        .map_err(|err| anyhow!("{err}"))
        .with_context(|| "[deidentification]: failed to register generalize_age function")?;

        conn.create_scalar_function("anonymize_email", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
            if let ValueRef::Null = ctx.get_raw(0) {
                return Ok(String::from("NULL"));
            };

            let input = ctx.get::<String>(0)?;
            let parts: Vec<&str> = input.split('@').collect();
            let pseudonym: String = rand::thread_rng()
                .sample_iter(&rand::distributions::Alphanumeric)
                .take(5)
                .map(char::from)
                .collect();
            Ok(format!("{}@{}", pseudonym, parts[1]))
        })
        .map_err(|err| anyhow!("{err}"))
        .with_context(|| "[deidentification]: failed to register anonymize_email function")?;

        conn.create_scalar_function("mask_financial", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
            if let ValueRef::Null = ctx.get_raw(0) {
                return Ok(String::from("NULL"));
            };

            let input = ctx.get::<String>(0)?;
            let masked = format!("**** **** **** {}", &input[input.len() - 4..]);
            Ok(masked)
        })
        .map_err(|err| anyhow!("{err}"))
        .with_context(|| "[deidentification]: failed to register mask_financial function")?;

        conn.create_scalar_function("anonymize_date", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
            if let ValueRef::Null = ctx.get_raw(0) {
                return Ok(String::from("NULL"));
            };

            let input = ctx.get::<String>(0)?;
            let parts: Vec<&str> = input.split('-').collect();
            let day: i32 = parts[2].parse().unwrap_or(1) + rand::thread_rng().gen_range(-5..=5);
            let day = cmp::max(1, cmp::min(day, 28)); // Keep day in range 1-28 to avoid invalid dates
            Ok(format!("{}-{}-{:02}", parts[0], parts[1], day))
        })
        .map_err(|err| anyhow!("{err}"))
        .with_context(|| "[deidentification]: failed to register anonymize_date function")?;

        conn.create_scalar_function("mask_phone", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
            if let ValueRef::Null = ctx.get_raw(0) {
                return Ok(String::from("NULL"));
            };

            let input = ctx.get::<String>(0)?;
            let masked = format!("{}-***-****", &input[..3]);
            Ok(masked)
        })
        .map_err(|err| anyhow!("{err}"))
        .with_context(|| "[deidentification]: failed to register mask_phone function")?;

        conn.create_scalar_function("mask_dob", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
            if let ValueRef::Null = ctx.get_raw(0) {
                return Ok(String::from("NULL"));
            };

            let input = ctx.get::<String>(0)?;
            let year: String = input.split('-').next().unwrap_or("").to_string();
            Ok(format!("{}-**-**", year))
        })
        .map_err(|err| anyhow!("{err}"))
        .with_context(|| "[deidentification]: failed to register mask_dob function")?;

        conn.create_scalar_function("mask_address", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
            if let ValueRef::Null = ctx.get_raw(0) {
                return Ok(String::from("NULL"));
            };

            let input = ctx.get::<String>(0)?;
            let masked = format!(
                "{}***, {}***",
                &input[..3],
                &input.split_whitespace().last().unwrap_or("")
            );
            Ok(masked)
        })
        .map_err(|err| anyhow!("{err}"))
        .with_context(|| "[deidentification]: failed to register mask_address function")?;

        conn.create_scalar_function("hash", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
            if let ValueRef::Null = ctx.get_raw(0) {
                return Ok(String::from("NULL"));
            };

            let input = ctx.get::<String>(0)?;
            let mut hasher = Sha1::new();
            hasher.update(input);
            let result = hasher.finalize();
            Ok(hex::encode(result))

        })
        .map_err(|err| anyhow!("{err}"))
        .with_context(|| "[deidentification]: failed to register hash function")?;


        Ok(())
    }

    pub fn deidentify(&self) -> anyhow::Result<()> {
        let conn = Connection::open(&self.db)?;
        self.register_functions(&conn)?;

        let mut sql_file = std::fs::File::open(&self.sql)?;
        let mut sql = String::new();
        sql_file.read_to_string(&mut sql)?;
        
        conn.execute_batch(&sql)
            .with_context(|| "[deidentification]: failed to execute SQL queries")?;
        Ok(())
    }
}
