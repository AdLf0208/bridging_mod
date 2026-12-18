//! Bridging Mod for Horizon — the reach-around placement target model (pure) and its glue.
//!
//! A right click in the air with a placeable block item fills the gap the player looks into.
//! Upstream is a client-side aim assist; this is a clean-room server-side rewrite of its target
//! model, so the behaviour works without a client mod.
//!
//! [`runtime`] is the pre-migration target model, byte for byte, and is unit-tested on its own;
//! [`support`] is the glue that reads the world, the player and the held stack and places the
//! block. This file is the one `impl Hooks`: the click is `right_click_item`
//! (`PlayerInteractEvent.RightClickItem`, immediately before `Item.use`), which is the global
//! moment every item's use passes through — `use_item` is an item Part and would have to be
//! attached to every block item one by one.
use std::sync::{Arc, Mutex, PoisonError};

use mod_api::{
    self, Command, Config as ModConfig, ConfigFile, ConfigKind, ConfigLoadingEvent,
    ConfigReloadingEvent, Flow, Hooks, HostSide, RegisterCommandsEvent, RegisterConfigsEvent,
    RightClickItemEvent, RunModCommandEvent, ServerHost, Text,
};

pub mod runtime;
pub mod support;

/// The mod's only state: the parsed server config, handed back by the game at
/// `config_loading`/`config_reloading`. The target model stays in [`runtime`].
#[derive(Default)]
struct Mod {
    config: Arc<Mutex<support::AssistConfig>>,
}

impl Mod {
    fn config(&self) -> support::AssistConfig {
        *self.config.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// `ModConfigEvent.Loading`/`Reloading`: keep the text this mod's server
    /// file holds. Every mod hears every config, so the mod id decides.
    fn read_config(&self, file: &ConfigFile) {
        if file.mod_id != "bridgingmod" {
            return;
        }
        *self.config.lock().unwrap_or_else(PoisonError::into_inner) =
            support::parse_assist_config(&file.text);
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// The server settings live in `config/bridgingmod-server.toml`
    /// (`ConfigKind::Server`): the game writes the defaults when the file is
    /// missing and hands the text back at `config_loading`.
    fn register_configs(&self, _: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        event.configs.push(ModConfig::new(
            "bridgingmod",
            ConfigKind::Server,
            support::DEFAULT_CONFIG_TEXT,
        ));
    }

    fn config_loading(&self, _: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        self.read_config(event.config);
    }

    fn config_reloading(&self, _: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        self.read_config(event.config);
    }

    /// TEMPORARY diagnostic: `/bridgingmod last`.
    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::new("bridgingmod last"));
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        if event.command.literals.first().map(String::as_str) != Some("bridgingmod") {
            return Flow::Continue;
        }
        let _ = host
            .commands()
            .feedback(Text::literal(support::last_line()));
        Flow::Cancel
    }

    /// A player right-clicked with `event.click.stack`: in the air, or on a block whose own use
    /// let the click through. Bridging fills the gap the player looks into and claims the use
    /// with `SuccessServer` (the server swings the hand); anything it cannot bridge lets the
    /// click continue, so vanilla's own use runs unchanged.
    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
        // The hook runs on both logical sides; only the server owns the world and the inventory,
        // and a client answer would predict a placement the server decides.
        let HostSide::Server(host) = host else {
            return Flow::Continue;
        };
        let config = self.config();
        let Some(result) = support::on_right_click(host, event.click, &config) else {
            return Flow::Continue;
        };
        *event.cancellation_result = result;
        Flow::Cancel
    }
}
