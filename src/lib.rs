//! Nismo's Creative Flight by Nismo6921. Horizon 66610a2.
//! Server-authoritative Survival permissions and one protected descent per airborne flight exit.
use mod_api::{self, Command, PlayerLoggedInEvent, Tag, Flow, GameMode, Hooks, LivingFallEvent, LoopContext, LoopSide, ServerStoppedEvent, PlayerRef, PlayerLoggedOutEvent,
    PlayerChangedDimensionEvent, PlayerRespawnedEvent, RegisterCommandsEvent,
    RegisteredPlayerCommandEvent, ServerHost, ServerTickEvent, ServerTickPhase, Text};
use std::{collections::BTreeMap, sync::Mutex};

#[derive(Default)]
struct Mod {
    // No host calls under the lock. Handles are resolved anew each tick.
    saved: Mutex<BTreeMap<u128, i8>>,
    guard: Mutex<BTreeMap<u128,u32>>,
    joining: Mutex<BTreeMap<u128, (i8,u8)>>,
    descents: Mutex<BTreeMap<u128, u32>>,
}

fn say(host: &mut dyn ServerHost, p: PlayerRef, msg: &str) {
    let _ = p.tell(host, Text::literal(format!("[Nismo's Creative Flight] {msg}")));
}

mod speed;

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

const KEY: &str = "nismos_creative_flight:resume";
const FLY: i8 = 1;
const LAND: i8 = 2;

fn read_state(host: &dyn ServerHost, p: PlayerRef) -> Option<i8> {
    let mut data = p.persistent_data(host)?;
    Some(match data.entry(KEY.into()) {
        std::collections::btree_map::Entry::Occupied(entry) => match entry.get() {
            Tag::Byte(n) => *n,
            _ => 0,
        },
        _ => 0,
    })
}

impl Mod {
    fn save(&self, host: &mut dyn ServerHost, p: PlayerRef, state: i8) {
        if self.saved.lock().unwrap().get(&p.uuid()) == Some(&state) { return; }
        let Some(mut data) = p.persistent_data(host) else { return };
        if state == 0 {
            if let std::collections::btree_map::Entry::Occupied(e) = data.entry(KEY.into()) {
                e.remove();
            } else {
                self.saved.lock().unwrap().insert(p.uuid(),0);
                return;
            }
        } else {
            data.insert(KEY.into(),Tag::Byte(state));
        }
        if p.set_persistent_data(host,data).is_ok() {
            self.saved.lock().unwrap().insert(p.uuid(),state);
        }
    }

    fn forget(&self, id: u128) {
        self.clear(id);
        self.saved.lock().unwrap().remove(&id);
        self.guard.lock().unwrap().remove(&id);
        self.joining.lock().unwrap().remove(&id);
    }

    fn observe(&self, host: &mut dyn ServerHost, p: PlayerRef) {
        let id = p.uuid();
        let Some(mode) = p.game_mode(host) else { return };
        let Some(a) = p.abilities(host) else { return };
        let state = if mode != GameMode::Survival { 0 }
            else if self.descents.lock().unwrap().contains_key(&id) { LAND }
            else if a.may_fly && a.flying { FLY }
            else { 0 };
        self.save(host,p,state);
    }

    // Re-send abilities after the initial world sync. A manual command overrides retries.
    fn restore(&self, host: &mut dyn ServerHost, p: PlayerRef, state: i8, tick: u8) {
        let id = p.uuid();
        let e = p.entity();
        let Some(mode) = p.game_mode(host) else { return };
        if mode != GameMode::Survival {
            self.forget(id);
            self.save(host,p,0);
            return;
        }
        let Some(mut a) = p.abilities(host) else { return };
        if e.is_in_water(host)==Some(true) || e.is_in_lava(host)==Some(true)
            || e.is_passenger(host)==Some(true) || (tick>0 && e.on_ground(host)==Some(true)) {
            self.forget(id);
            self.save(host,p,0);
            return;
        }
        if state == FLY {
            self.guard.lock().unwrap().insert(id,e.id());
            a.may_fly = true;
            a.flying = true;
            if tick == 0 || tick == 1 || tick == 5 || tick == 10 {
                let _ = e.reset_fall_distance(host);
                let _ = p.set_velocity(host,[0.;3]);
                if p.set_abilities(host,a) { return; }
            } else if p.abilities(host).is_some_and(|x| x.flying && x.may_fly) { return; }
            else if p.set_abilities(host,a) { return; }
        }
        // If flight cannot be restored, start the existing protected descent.
        self.guard.lock().unwrap().remove(&id);
        self.joining.lock().unwrap().remove(&id);
        self.descents.lock().unwrap().insert(id,e.id());
        a.may_fly = false;
        a.fly_speed = speed::NORMAL;
        a.flying = false;
        let _ = p.set_abilities(host,a);
        let _ = descend(host,p);
        self.save(host,p,LAND);
    }

    fn resume_tick(&self, host: &mut dyn ServerHost, p: PlayerRef) -> bool {
        let id = p.uuid();
        let entry = self.joining.lock().unwrap().get(&id).copied();
        let Some((mut state,tick)) = entry else { return false };
        if state == -1 {
            let Some(stored) = read_state(host,p) else { return true };
            let Some(a) = p.abilities(host) else { return true };
            state = if stored == LAND { LAND }
                else if stored == FLY || (a.may_fly && a.flying) { FLY }
                else { 0 };
        }
        if state == 0 || tick > 10 {
            self.guard.lock().unwrap().remove(&id);
            self.joining.lock().unwrap().remove(&id);
            return false;
        }
        self.joining.lock().unwrap().insert(id,(state,tick+1));
        self.restore(host,p,state,tick);
        true
    }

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
        if !enable {
            abilities.flying = false;
            abilities.fly_speed = speed::NORMAL;
        }
        else if active { abilities.flying = true; }
        if abilities != old && !p.set_abilities(host,abilities) {
            return say(host,p,"Could not change fly mode.");
        }
        self.guard.lock().unwrap().remove(&p.uuid());
        self.joining.lock().unwrap().remove(&p.uuid());
        self.clear(p.uuid());
        self.save(host,p,if enable && abilities.flying { FLY } else { 0 });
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
                self.save(host,p,LAND);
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
        for usage in ["fly","fly on","fly off","speed","speed 0","speed 1","speed 2","speed 3","speed 4","speed 5",
                      "flyspeed","flyspeed 0","flyspeed 1","flyspeed 2","flyspeed 3","flyspeed 4","flyspeed 5"] {
            event.commands.push(Command::new(usage));
        }
    }

    fn registered_player_command(&self, host: &mut dyn ServerHost, event: &mut RegisteredPlayerCommandEvent<'_>) -> Flow {
        let mut words = event.raw.split_whitespace();
        match words.next() {
            Some("speed" | "flyspeed") => {
                let p = event.player;
                let message = match speed::parse(words) {
                    None => "Usage: /speed <0|1|2|3|4|5>",
                    Some(_) if p.game_mode(host) != Some(GameMode::Survival) =>
                        "Flight commands are for Survival only.",
                    Some((value, reply)) => match p.abilities(host) {
                        None => "Could not read flight abilities.",
                        Some(a) if !a.may_fly && value != speed::NORMAL =>
                            "Enable flight with /fly on first.",
                        Some(mut a) => {
                            a.fly_speed = value;
                            if !p.set_abilities(host, a) {
                                "Could not change flight speed."
                            } else if p.abilities(host).is_some_and(|now| (now.fly_speed - value).abs() < 1e-6) {
                                reply
                            } else {
                                "Could not verify the new flight speed."
                            }
                        }
                    }
                };
                say(host, p, message);
                return Flow::Cancel;
            }
            Some("fly") => {}
            _ => return Flow::Continue,
        }
        match (words.next(),words.next()) {
            (None,None) => self.flight(host,event.player,None),
            (Some("on"),None) => self.flight(host,event.player,Some(true)),
            (Some("off"),None) => self.flight(host,event.player,Some(false)),
            _ => say(host,event.player,"Usage: /fly [on|off]"),
        }
        Flow::Cancel
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        self.forget(event.player);
        self.joining.lock().unwrap().insert(event.player,(-1,0));
        if let Some(p) = host.player(event.player) {
            self.resume_tick(host,p);
        }
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase,ServerTickPhase::ServerTickEnd { world_running:true, .. }) { return; }
        let online = host.players().server_players();
        for &p in &online {
            let _ = self.resume_tick(host,p);
        }
        let pending = {
            let map = self.descents.lock().unwrap();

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
        for p in online {
            if !self.joining.lock().unwrap().contains_key(&p.uuid()) { self.observe(host,p); }
        }
    }

    fn living_fall(&self, context: &dyn LoopContext, event: &mut LivingFallEvent<'_>) -> Flow {
        if context.side() == LoopSide::Server {
            {
                let mut guards = self.guard.lock().unwrap();
                if let Some(id) = guards.iter().find_map(|(&k,&v)| (v==event.entity).then_some(k)) {
                    guards.remove(&id);
                    self.joining.lock().unwrap().remove(&id);
                    event.multiplier = 0.0;
                }
            }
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
        self.saved.lock().unwrap().clear();
        self.guard.lock().unwrap().clear();
        self.joining.lock().unwrap().clear();
        self.descents.lock().unwrap().clear();
    }

    fn player_logged_out(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        if let Some(p) = host.player(event.player) {
            if !self.joining.lock().unwrap().contains_key(&event.player) { self.observe(host,p); }
        }
        self.forget(event.player);
    }
    fn player_respawned(&self, _host: &mut dyn ServerHost, event: &mut PlayerRespawnedEvent<'_>) {
        self.forget(event.player);
    }
    fn player_changed_dimension(&self, _host: &mut dyn ServerHost, event: &mut PlayerChangedDimensionEvent<'_>) {
        self.forget(event.player);
    }
}
