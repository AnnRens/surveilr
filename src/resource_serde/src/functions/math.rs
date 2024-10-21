use rusqlite::{functions::FunctionFlags, Connection, Result};
use std::f64::consts::PI;

fn deg_to_rad(x: f64) -> f64 {
    x * (PI / 180.0)
}

fn rad_to_deg(x: f64) -> f64 {
    x * (180.0 / PI)
}

fn round(value: f64, digits: i32) -> f64 {
    let multiplier = 10_f64.powi(digits);
    (value * multiplier).round() / multiplier
}

fn ceiling(x: f64) -> f64 {
    x.ceil()
}

pub fn register_math_functions(conn: &Connection) -> Result<()> {
    conn.create_scalar_function("math_round", 2, FunctionFlags::SQLITE_UTF8, move |ctx| {
        let value = ctx.get::<f64>(0)?;
        let digits = ctx.get::<i32>(1)?;
        Ok(round(value, digits))
    })?;

    conn.create_scalar_function("math_ceil", 1, FunctionFlags::SQLITE_UTF8, move |ctx| {
        let value = ctx.get::<f64>(0)?;
        Ok(ceiling(value))
    })?;

    conn.create_scalar_function("math_degrees", 1, FunctionFlags::SQLITE_UTF8, move |ctx| {
        let value = ctx.get::<f64>(0)?;
        Ok(rad_to_deg(value))
    })?;

    conn.create_scalar_function("math_radians", 1, FunctionFlags::SQLITE_UTF8, move |ctx| {
        let value = ctx.get::<f64>(0)?;
        Ok(deg_to_rad(value))
    })?;

    conn.create_scalar_function("math_ln", 1, FunctionFlags::SQLITE_UTF8, move|ctx| {
        let value = ctx.get::<f64>(0)?;
        Ok(value.ln())
    })?;

    conn.create_scalar_function("math_exp", 1, FunctionFlags::SQLITE_UTF8, move|ctx| {
        let value = ctx.get::<f64>(0)?;
        Ok(value.exp())
    })?;

    conn.create_scalar_function("math_pow", 2, FunctionFlags::SQLITE_UTF8, move|ctx| {
        let base = ctx.get::<f64>(0)?;
        let exponent = ctx.get::<f64>(1)?;
        Ok(base.powf(exponent))
    })?;
        

    Ok(())
}
