//! What the commands do. Each one writes its answer to `out`; notes about it go to
//! standard error.

mod generate;

use std::io::{self, Write};

use serde::Serialize;

use crate::error::CliError;

pub use generate::generate;

fn write_json(out: &mut impl Write, value: &impl Serialize) -> Result<(), CliError> {
    serde_json::to_writer(&mut *out, value).map_err(io::Error::from)?;
    writeln!(out)?;
    Ok(())
}
