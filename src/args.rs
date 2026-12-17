use anyhow::bail;
pub use clap::Parser;
use serde_yaml_ng::Value;
use std::{io::ErrorKind, path::Path};

#[derive(Parser, Debug, serde::Deserialize)]
#[command(
    version,
    after_help = "Values can be provided as environment variables on the command line or in args.toml."
)]
pub struct Args {
    #[arg(long, env = "DRY_RUN")]
    pub dry_run: bool,
    #[arg(long, env = "LOG_MQTT")]
    pub log_mqtt: bool,

    #[arg(long, env = "HOST")]
    pub host: String,
    #[arg(long, env = "PORT")]
    pub port: u16,
    #[arg(long, env = "USERNAME")]
    /// Username to authenticate to the MQTT broker with.
    pub username: String,
    #[arg(long="password-file", env="PASSWORD_FILE", value_parser=parse_file_contents)]
    /// Path to a file containing the MQTT broker password for the username.
    pub password: String,
}
impl Args {
    /// Parse arguments, reading unspecified values from the given file.
    /// Internally this uses environment variables, so there mustn't be any concurrent reads/writes
    /// to environment variables.
    pub fn parse_with_file_defaults<P: AsRef<Path>>(path: P) -> anyhow::Result<Args> {
        match std::fs::read_to_string(path) {
            Ok(contents) => set_env_vars(serde_yaml_ng::from_str(&contents)?)?,
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => Err(e)?,
        };
        Ok(Self::try_parse()?)
    }
}

fn parse_file_contents(value: &str) -> Result<String, clap::Error> {
    match std::fs::read_to_string(value) {
        Ok(c) => Ok(c.trim().to_string()),
        Err(e) => Err(e.into()),
    }
}

fn set_env_vars(yaml: serde_yaml_ng::Value) -> anyhow::Result<()> {
    let Value::Mapping(x) = yaml else {
        bail!("Requires Mapping, got: {:?}", yaml);
    };
    for (key, value) in x {
        let Value::String(key) = key else {
            bail!("Requires String, got: {:?}", key);
        };
        let key = key.to_uppercase().replace("-", "_");
        let value = match value {
            Value::String(s) => s,
            Value::Bool(b) => b.to_string(),
            Value::Number(n) => n.to_string(),
            v => bail!("Unexpected type: {:?}", v),
        };
        unsafe { std::env::set_var(key, value.to_string()) }
    }
    Ok(())
}
