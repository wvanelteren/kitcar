use kitcar_client::client::Registry;

pub const BUNDLE: &str = match option_env!("KITCAR_BUNDLE") {
    Some(name) => name,
    None => "default",
};

pub fn build() -> Result<Registry, String> {
    let mut registry = Registry::new();

    #[cfg(feature = "target-example")]
    registry.register(kitcar_client_example::registration())?;

    #[cfg(feature = "target-altcha")]
    registry.register(kitcar_client_altcha::registration())?;

    #[cfg(feature = "target-sensor")]
    registry.register(kitcar_client_sensor::registration())?;

    #[cfg(feature = "target-kasada")]
    registry.register(kitcar_client_kasada::registration())?;

    Ok(registry)
}
