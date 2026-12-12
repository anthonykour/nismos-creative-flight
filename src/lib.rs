//! Nismo's Creative Flight by Nismo6921. Horizon 11cd443.
//! Server-authoritative Survival permissions and one protected descent per airborne flight exit.
use mod_api::{self, Command, Flow, GameMode, Hooks, LivingFallEvent, LoopContext, LoopSide, ServerStoppedEvent, PlayerRef, PlayerLoggedOutEvent,
    PlayerChangedDimensionEvent, PlayerRespawnedEvent, RegisterCommandsEvent,
    RegisteredPlayerCommandEvent, ServerHost, ServerTickEvent, ServerTickPhase, Text};
use std::{collections::BTreeMap, sync::Mutex};

#[derive(Default)]
struct Mod {
    // No host calls under the lock. Handles are resolved anew each tick.
    descents: Mutex<BTreeMap<u128, u32>>,
}

fn say(host: &mut dyn ServerHost, p: PlayerRef, msg: &str) {
    let _ = p.tell(host, Text::literal(format!("[Nismo's Creative Flight] {msg}")));
}

// Vertical speed in blocks per tick. Horizontal movement stays player-controlled.
const DESCENT_Y: f64 = -0.16;
const FAST_DESCENT_Y: f64 = -0.48;

fn descend(host: &mut dyn ServerHost, p: PlayerRef) -> bool {
    let entity = p.entity();
    let [x, _, z] = entity.velocity(host).unwrap_or([0.; 3]);
    // Sample the server's sneak flag each tick, including the initial descent.
    let y = match entity.is_shift_key_down(host) {
        Some(true) => FAST_DESCENT_Y,
        _ => DESCENT_Y,
    };
    entity.reset_fall_distance(host) && p.set_velocity(host, [x, y, z])
}

fn airborne(host: &dyn ServerHost, p: PlayerRef) -> bool {
    let e = p.entity();
    e.on_ground(host) == Some(false) && e.is_in_water(host) != Some(true)
        && e.is_in_lava(host) != Some(true) && e.is_passenger(host) != Some(true)
}

impl Mod {
    fn clear(&self, id: u128) {
        self.descents.lock().unwrap().remove(&id);
    }

    fn flight(&self, host: &mut dyn ServerHost, p: PlayerRef, requested: Option<bool>) {
        if p.game_mode(host) != Some(GameMode::Survival) {
            return say(host,p,"Flight commands are for Survival only.");
        }
        let Some(old) = p.abilities(host) else {
            return say(host,p,"Could not read flight permission.");
        };
        let enable = requested.unwrap_or(!old.may_fly);
        let active = self.descents.lock().unwrap().contains_key(&p.uuid());
        if !enable && !old.may_fly {
            return say(host,p,if active {"Fly mode off. Descending."} else {"Fly mode off."});
        }
        if !enable && p.entity().on_ground(host).is_none() {
            return say(host,p,"Could not check ground status. Fly mode unchanged.");
        }
        let mut abilities = old;
        abilities.may_fly = enable;
        if !enable { abilities.flying = false; }
        else if active { abilities.flying = true; }
        if abilities != old && !p.set_abilities(host,abilities) {
            return say(host,p,"Could not change fly mode.");
        }
        self.clear(p.uuid());
        if enable {
            if active {
                let _ = p.set_velocity(host,[0.;3]);
                let _ = p.entity().reset_fall_distance(host);
            }
            return say(host,p,"Fly mode on.");
        }
        if airborne(host,p) {
            if descend(host,p) {
                self.descents.lock().unwrap().insert(p.uuid(), p.entity().id());
                return say(host,p,"Fly mode off. Descending.");
            }
            if p.set_abilities(host,old) {
                return say(host,p,"Descent unavailable. Flight permission restored.");
            }
            return say(host,p,"Descent failed. Try /fly on.");
        }
        say(host,p,"Fly mode off.");
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in ["fly","fly on","fly off"] {
            event.commands.push(Command::new(usage));
        }
    }

    fn registered_player_command(&self, host: &mut dyn ServerHost, event: &mut RegisteredPlayerCommandEvent<'_>) -> Flow {
        let mut words = event.raw.split_whitespace();
        if words.next() != Some("fly") { return Flow::Continue; }
        match (words.next(),words.next()) {
            (None,None) => self.flight(host,event.player,None),
            (Some("on"),None) => self.flight(host,event.player,Some(true)),
            (Some("off"),None) => self.flight(host,event.player,Some(false)),
            _ => say(host,event.player,"Usage: /fly [on|off]"),
        }
        Flow::Cancel
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase,ServerTickPhase::ServerTickEnd { world_running:true, .. }) { return; }
        let pending = {
            let map = self.descents.lock().unwrap();
            if map.is_empty() { return; }
            map.clone()
        };
        for (id, entity_id) in pending {
            let Some(p) = host.player(id) else {
                self.clear(id);
                continue;
            };
            if p.entity().id() != entity_id
                || p.game_mode(host) != Some(GameMode::Survival)
                || p.abilities(host).map(|a| a.may_fly) != Some(false)
                || !airborne(host,p) {
                self.clear(id);
                continue;
            }
            // Keep the one-landing guard even if a velocity write fails.
            let _ = descend(host,p);
        }
    }

    fn living_fall(&self, context: &dyn LoopContext, event: &mut LivingFallEvent<'_>) -> Flow {
        if context.side() == LoopSide::Server {
            let mut map = self.descents.lock().unwrap();
            let owner = map.iter().find_map(|(&uuid,&entity)| (entity == event.entity).then_some(uuid));
            if let Some(uuid) = owner {
                // Consume the guard before damage resolves. Do not cancel block effects.
                map.remove(&uuid);
                event.multiplier = 0.0;
            }
        }
        Flow::Continue
    }

    fn server_stopped(&self, _host: &mut dyn ServerHost, _event: &mut ServerStoppedEvent) {
        self.descents.lock().unwrap().clear();
    }

    fn player_logged_out(&self, _host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        self.clear(event.player);
    }
    fn player_respawned(&self, _host: &mut dyn ServerHost, event: &mut PlayerRespawnedEvent<'_>) {
        self.clear(event.player);
    }
    fn player_changed_dimension(&self, _host: &mut dyn ServerHost, event: &mut PlayerChangedDimensionEvent<'_>) {
        self.clear(event.player);
    }
}
