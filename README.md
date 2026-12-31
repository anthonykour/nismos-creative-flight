# Nismo's Creative Flight

**Version 1.1.0** adds six flight speeds. Use `/speed` or `/flyspeed` in Survival.

**By Nismo6921** · Horizon Nightly 2026-12-30 (`66610a2`) · Minecraft 26.4.1

Fly in Survival with a double tap of Jump. Turn flight off in midair to descend at a steady pace. Hold Sneak (Shift by default) to descend three times faster, then release it to slow down.

[Previous published release](https://github.com/anthonykour/nismos-creative-flight/releases/latest) · [Report a problem](https://github.com/anthonykour/nismos-creative-flight/issues/new)

## Install

1. Close Horizon. For 1.1.0, follow the [build instructions](#build) and use `target/horizon-mod/nismos_creative_flight.hmod`.
2. Put it in the instance's `horizon-mods` folder beside your other mods. Replace any earlier copy.
3. Open `horizon-mods.txt` beside `options.txt`. Add or update the line `mod.nismos_creative_flight:true`.
4. Restart Horizon, enter a Survival world and type `/fly on`. Double-tap Jump to take off.

On Linux the default instance used for testing was `~/.local/share/horizon/`. If the command is missing, check the enabled line and the mod's load status under **Options → Mods**.

## Commands

| Command | Effect |
| --- | --- |
| `/fly` | Toggle your own flight permission |
| `/fly on` | Enable flight or resume flying during a controlled descent |
| `/fly off` | Disable flight and begin a protected descent if airborne |
| `/speed 0` | Restore normal flight speed |
| `/speed 1` | 1.25× normal flight speed |
| `/speed 2` | 1.5× normal flight speed |
| `/speed 3` | 1.75× normal flight speed |
| `/speed 4` | 2.0× normal flight speed |
| `/speed 5` | 2.5× normal flight speed |

Use `/fly on` first in Survival. `/flyspeed` is an alias for `/speed`. Each level sets your own speed relative to normal, so repeating a command never stacks boosts. Walking and controlled descent are unchanged. Turning flight permission off resets the boost.

Thanks to [@tizianoluziramos](https://github.com/anthonykour/nismos-creative-flight/pull/1) for contributing the original `/flyspeed` implementation. Version 1.1.0 expands it to six levels and adds `/speed` as a shortcut.

Normal descent targets 0.16 blocks per tick. Holding Sneak changes that to 0.48. The landing protection applies only during this descent. It ends on landing, entering water or lava, mounting, changing dimensions, respawning or turning flight back on. 

## Rejoining a world

Version 1.0.1 saves active Survival flight in player data and restores it when you rejoin. Start flying with 1.0.1 before relying on recovery. Older saves may lack the new state. If you log out during a protected descent, the controlled descent resumes when you rejoin. Both mid-flight and mid-descent reconnects were tested in-game on Nightly 2026-12-06. Land before removing the mod. Flight permission can persist in player data, so use `/fly off` on the ground before uninstalling.

## Multiplayer

The server handles the commands. **Every Survival player can use them** on a host running this mod. There is no operator check. Installing it on your client alone cannot grant flight on another server. Dedicated server behavior is unverified.

## Build

Use Rust 1.99.1 with rust-src and the Horizon tooling from the SDK revision pinned in Cargo.toml. From the repository root in fish:

```fish
rustup toolchain install 1.99.1 --component rust-src --target wasm32-unknown-unknown
rustup override set 1.99.1
set sdk 66610a21ef0f07dd79a9c333f58d96a10c3b4186
cargo install --locked --git https://github.com/horizon-rust/horizon --rev $sdk cargo-horizon-mod
set -e HORIZON_SDK_BASE
cargo horizon-mod build --wasm
cargo horizon-mod fits target/horizon-mod/nismos_creative_flight.hmod --build $sdk
```

The SDK is downloaded during the build. Other Horizon nightlies may require a rebuild.

## Multiplayer notice

The server must install this mod to grant Survival flight. Installation enables the command for every Survival player, with no operator check. Flight permission may persist in player data. Turn it off on the ground before removing the mod. Some servers may disallow this feature or flag it through anti-cheat. Check the server rules before use.

## License

© 2026 Nismo6921 · [CC BY-NC-SA 4.0](LICENSE) for the original mod code and documentation. Third-party components retain their own licenses. See [NOTICE.md](NOTICE.md).
