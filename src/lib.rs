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
    ConfigReloadingEvent, EntityPlaceEvent, Flow, Hooks, Host, HostSide, InteractionResult,
    RegisterCommandsEvent, RegisterConfigsEvent, RightClickItemEvent, RunModCommandEvent,
    ServerHost, Text,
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

    /// `/bridgingmod last` (the diagnostic line), `/bridgingmod payload` (the last
    /// `entity_place` payload the listener heard), `/bridgingmod probe` (the
    /// placement-state query for the current click), `/bridgingmod state <pos>`
    /// (the world state at a position) and `/bridgingmod cansurvive <pos> <state>`
    /// (the survival query).
    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::new("bridgingmod last"));
        event.commands.push(Command::new("bridgingmod payload"));
        event.commands.push(Command::new("bridgingmod probe"));
        // These two look at any position: not for everybody on a server.
        event
            .commands
            .push(Command::op("bridgingmod state <pos:block_pos>", 2));
        event.commands.push(Command::op(
            "bridgingmod cansurvive <pos:block_pos> <state:text>",
            2,
        ));
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        if event.command.literals.first().map(String::as_str) != Some("bridgingmod") {
            return Flow::Continue;
        }
        let line = match event.command.literals.get(1).map(String::as_str) {
            Some("payload") => support::payload_recorded(),
            Some("probe") => support::probe_line(host, event.command),
            Some("state") => support::world_state_line(host, event.command),
            Some("cansurvive") => support::survival_line(host, event.command),
            // `last` is the diagnostic line, and the default.
            _ => support::last_line(),
        };
        let _ = host.commands().feedback(Text::literal(line));
        Flow::Cancel
    }

    /// A player right-clicked with `event.click.stack`: in the air, or on a block whose own use
    /// let the click through. Bridging fills the gap the player looks into and claims the use
    /// with `SuccessServer` (the server swings the hand); anything it cannot bridge lets the
    /// click continue, so vanilla's own use runs unchanged.
    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
        // The hook runs on both logical sides; only the server owns the world and the inventory.
        // The client predicts nothing, but ends the click where the server will.
        let config = self.config();
        let host = match host {
            HostSide::Server(host) => host,
            HostSide::Client(host) => {
                if !support::will_bridge(&*host, event.click, &config) {
                    return Flow::Continue;
                }
                *event.cancellation_result = InteractionResult::Consume;
                return Flow::Cancel;
            }
        };
        let Some(result) = support::on_right_click(host, event.click, &config) else {
            return Flow::Continue;
        };
        *event.cancellation_result = result;
        Flow::Cancel
    }

    /// The port's own `entity_place` listener. It records every payload it hears
    /// (`/bridgingmod payload`: pos, state, placed_against, placer) so the e2e can
    /// compare a bridged placement with vanilla's own for the same state, and with
    /// the diagnostic `cancelBridgedPlacement` on it cancels the placement the
    /// assist announces, which is how the e2e proves the notification is posted and
    /// honoured. Off by default, it cancels nothing.
    fn entity_place(&self, host: &mut dyn ServerHost, event: &mut EntityPlaceEvent) -> Flow {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let view: &dyn Host = &*host;
        support::record_placement(
            view,
            pos,
            event.state,
            event.placed_against,
            event.placer.is_some(),
            &event.placement,
        );
        if support::cancels_announced(
            self.config().cancel_placement,
            support::announcing_position(),
            pos,
        ) {
            return Flow::Cancel;
        }
        Flow::Continue
    }
}
