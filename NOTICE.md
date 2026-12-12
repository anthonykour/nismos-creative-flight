# Attribution and third-party notices

© 2026 Nismo6921 (anthonykour). The original mod code and documentation in this repository, including the author's contributions in the published mod, are available under [CC BY-NC-SA 4.0](LICENSE). See the [official terms](https://creativecommons.org/licenses/by-nc-sa/4.0/). Credit Nismo6921, link the original project and the license, and identify changes when sharing adaptations.

## Third-party components

The noncommercial restriction applies only to the author's original material. It does not change the licenses of Horizon, Rust, dependencies or other third-party components. You may modify and relink the LGPL components and reverse engineer the combined work for debugging those modifications.

The WebAssembly module uses the unmodified Horizon mod SDK, including horizon-mod-api, horizon-mod-vocab and horizon-mod-runtime, under LGPL-3.0-or-later. See [LGPL v3](LICENSE.LGPL-3.0.txt) and [GPL v3](LICENSE.GPL-3.0.txt). [Horizon source at the pinned revision](https://github.com/horizon-rust/horizon/tree/11cd4438f756aa5ed1fb90802dfde0cf7a9e38be).

The mod's Rust source and build instructions are included in this repository. The SDK path is set in Cargo.toml. The package also contains the source and Cargo.lock. Refer to [Cargo.lock](Cargo.lock) for the dependency versions, including build-time dependencies, and the respective crate distributions for their notices. Rust standard library components retain their [upstream licensing](https://github.com/rust-lang/rust/blob/1.99.1/COPYRIGHT).

This is an independent community project. It is not endorsed by Horizon, Mojang or Microsoft.


## SDK source and relinking

This package uses Horizon's LGPL-3.0-or-later mod runtime. The GNU LGPL v3
and GPL v3 are included at the root of this archive. The original mod license
does not restrict copying, modifying or redistributing the SDK under its own terms.

To rebuild with a modified SDK, extract this .hmod as a ZIP. Follow README.md
to install Rust 1.99.1 and the pinned build tool. Obtain the matching SDK source
from the Horizon source revision linked above. Use the matching SDK layout
under .horizon/sdk/api, apply your library changes there, and rebuild with
cargo horizon-mod build --wasm using the local modified SDK. If the pinned
tool restores the SDK, build the tool from the same revision with the changes
applied to its SDK inputs. The mod sources and lockfile are included.
