# Working on Bridging Mod for Horizon (native Horizon mod, SDK format)

> **Build/test is hosted only:** use `ports/tools/gh-slice.sh` (`test/github-actions-<mod>`);
> the workflow runs fmt/clippy/test, package x2 + check/fits + e2e and uploads `hmod-package-<runid>`;
> `mirror` deploys the `.hmod`. Do not run local cargo/build/test/e2e; see `../_shared/github-actions-pipeline.md`.

This repository is the port, not Horizon and not horizon-mixins. Never modify the original
checkout or player resources; do not commit `target/`, `.horizon/`, exported sources or Minecraft
assets.

**There is no staging step and no mixin plan.** One flat `.hmod` holds `horizon-mod.toml` (the only
identity, `api = "0.2"`, `[native]` pins), `Cargo.toml` (its only dependency is `horizon-mod-api`
from the fetched `.horizon/sdk/`), `src/lib.rs` (the one `#[mod_api::horizon_mod] impl Hooks`) and
`src/support.rs` (the game glue). The retired `.hnmod` layout is history:
`../_shared/evidence/bridgingmod/retired-hnmod-0.1.0/`.

Keep the target model and every number in `src/runtime.rs` with its test; the glue only reads the
game, calls `runtime`, and writes the result back. **`src/runtime.rs` is byte-identical to the
retired port's file — do not "tidy" it** (its sha256 is `fa82efe2…`). A test for a glue helper
belongs next to it in `src/support.rs`.

The one hook is `Hooks::right_click_item` (`PlayerInteractEvent.RightClickItem`, the moment every
item's use passes through). `use_item` is an **item Part**: it would have to be attached to every
block item one by one, so it is not the route here.
