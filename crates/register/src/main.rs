#![warn(clippy::indexing_slicing, clippy::arithmetic_side_effects)]

use std::{
    env,
    error::Error,
    fs,
    io::{self, ErrorKind},
};

use piston_proxy_commands::global_commands;
use piston_proxy_register::{parse_application_id, validate_development_environment};
use twilight_http::Client;
use twilight_model::id::{Id, marker::ApplicationMarker};

fn load_development_environment() -> Result<(), Box<dyn Error>> {
    let contents = match fs::read(".dev.vars") {
        Ok(contents) => contents,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.into()),
    };
    validate_development_environment(&contents)?;
    dotenvy::from_read(contents.as_slice())?;
    Ok(())
}

fn required_environment_variable(name: &str) -> Result<String, io::Error> {
    env::var(name).map_err(|error| match error {
        env::VarError::NotPresent => io::Error::new(
            ErrorKind::NotFound,
            format!("the {name} environment variable is required"),
        ),
        env::VarError::NotUnicode(_) => io::Error::new(
            ErrorKind::InvalidData,
            format!("the {name} environment variable contains invalid Unicode"),
        ),
    })
}

fn main() -> Result<(), Box<dyn Error>> {
    load_development_environment()?;

    let token = required_environment_variable("DISCORD_TOKEN")?;
    let application_id =
        parse_application_id(&required_environment_variable("DISCORD_APPLICATION_ID")?)?;
    register_commands(token, application_id)
}

#[tokio::main]
async fn register_commands(
    token: String,
    application_id: Id<ApplicationMarker>,
) -> Result<(), Box<dyn Error>> {
    let commands = global_commands();
    let client = Client::new(token);

    let registered_commands = client
        .interaction(application_id)
        .set_global_commands(&commands)
        .await?
        .models()
        .await?;

    println!(
        "Registered {} global Discord commands.",
        registered_commands.len()
    );

    Ok(())
}
