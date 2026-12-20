use std::path::PathBuf;
#[allow(unused_imports, reason="when no features are enabled, this import is unused.")]
use toml::macros::Deserialize;
#[allow(unused_imports, reason="when no features are enabled, this import is unused.")]
use base::{Component, Config};

pub fn check(path_: &PathBuf) -> Result<(), ()> {
    let path = path_.to_string_lossy();
    let content = std::fs::read_to_string(path_)
        .map_err(|e| error!("couldn't read file `{path}` due to: {e}"))?;
    #[allow(unused_variables, reason="when no features are enabled, this variable goes unused.")]
    let toml: Config = toml::from_str(&content)
        .map_err(|e| error!("`{path}` contains invalid TOML: {e}"))?;

    #[allow(unused_mut, reason="when no features are enabled, this variable becomes mutable.")]
    let mut ok = true;
    macro_rules! component {
        (if $feature:literal: $crate_:ident::$component:ident) => {
            #[cfg(feature = $feature)]
            if let Some(config) = toml.configs.get(::$crate_::$component::ID) {
                match <::$crate_::$component as ::base::Component>::Config::deserialize(config.clone()) {
                    Ok(v) => {
                        info!("successfully parsed config for `{}`", ::$crate_::$component::ID);
                        debug!("config for component `{}` is: `{v:?}`", ::$crate_::$component::ID);
                    }
                    Err(e) => {
                        error!("Invalid config for `{}`: {e}", ::$crate_::$component::ID);
                        ok &= !toml.global.ignored.components.contains(::$crate_::$component::ID);
                    }
                }
            } else {
                info!("no config found for `{}`", ::$crate_::$component::ID);
            }
        };
    }
    component!(if "names": names::Names);
    component!(if "api": api::Api);
    component!(if "websockets": websockets::Websockets);
    component!(if "frontend": frontend::Frontend);

    component!(if "ntfy-notifications": ntfy::NtfyNotifications);
    component!(if "email-notifications": email::EmailNotifications);

    component!(if "dataminer-status": dataminer::DataminerStatus);
    component!(if "minecraft-status": minecraft::MinecraftStatus);
    component!(if "website-status": website::WebsiteStatus);
    component!(if "history": history::History);
    component!(if "auth": auth::Auth);
    if ok {
        info!("all config is OK");
        Ok(())
    } else { Err(()) }
}