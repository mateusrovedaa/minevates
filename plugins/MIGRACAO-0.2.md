# Porting a Minevates plugin from plugin API v0.1 to v0.2

For agents porting the WASM plugins from Pumpkin 0.2.2 (plugin API v0.1, Minecraft 26.3) to
Pumpkin master 0.3.0 (plugin API v0.2, Minecraft 26.4). `common` (mcsv-common) and `oldpvp` are
already ported: read `oldpvp/src/plugin.rs` as the worked example and `common/src` for the helpers.

SDK source: `pumpkin-sdk/crates/pumpkin-plugin-api/src` (start with `lib.rs`, `events.rs`,
`commands.rs`, `scheduler.rs`, `persistent_data.rs`), WIT in `pumpkin-plugin-wit/v0.2`, and a full
v0.2 plugin in `pumpkin-plugin-api/tests/fixture/component.rs`. In the WIT, `async func` means the
Rust method returns a future you must `.await`; plain `func` stays synchronous.

## 1. Build: the target is now `wasm32-wasip3`

The 0.3 host links only WASI 0.3 (`wasmtime_wasi::p3`). A `wasm32-wasip2` build compiles but the
server refuses it:

```
ERROR Failed to load plugin from "./plugins/oldpvp.wasm": Wasm plugin initialization error: Plugin was
built against a different iteration of the API: component imports instance `wasi:io/poll@0.2.12`, but
a matching implementation was not found in the linker
```

```sh
rustup target add wasm32-wasip3        # once
cd mv-264/plugins
cargo build --release --target wasm32-wasip3 -p <crate> \
  --target-dir /private/tmp/claude-501/s/184655200095/scratchpad/mv-264-target
# -> mv-264-target/wasm32-wasip3/release/<crate>.wasm
cargo test -p <crate> --target-dir /private/tmp/claude-501/s/184655200095/scratchpad/mv-264-target   # host tests of the pure logic
```

Update the `# WASM component plugin: build with ...` comment in the plugin's `Cargo.toml` to `wasm32-wasip3`.
(README, `scripts/publish.sh` and `server/LEIA-ANTES-DE-ATUALIZAR.txt` still say wasip2; fix them
when the whole set is ported.)

Dependencies that do their own WASI calls must support p3. Known case: **login** uses
`getrandom = "0.3"`, which fails with `Unknown version of WASI (only previews 1 and 2 are supported)`;
bump it to `getrandom = "0.4"` (same `getrandom::fill(&mut buf)` API, has a p3 backend).

## 2. Plugin trait

```rust
// v0.1
impl Plugin for P {
    fn on_load(&self, context: Context) -> Result<(), String> { ... }
    fn on_unload(&self, _context: Context) -> Result<(), String> { ... }
    fn handle_ipc_message(&self, sender: String, message: Vec<u8>) -> Result<Vec<u8>, String> { ... }
}

// v0.2
impl Plugin for P {
    async fn on_load(&self, context: Context) -> Result<(), String> { ... }
    async fn on_unload(&self, _context: Context) -> Result<(), String> { ... }
    async fn handle_ipc_message(&self, sender: String, message: Vec<u8>) -> Result<Vec<u8>, String> { ... }
}
```

`new()` and `metadata()` stay sync, `PluginMetadata` is unchanged, `register_plugin!(P);` is unchanged.
`Plugin` is `Send + Sync + 'static` and only gets `&self`: keep state in statics (see 8).

## 3. Imports that moved or vanished

| v0.1 | v0.2 |
|---|---|
| `events::FromIntoEvent`, `type Data<E> = <E as FromIntoEvent>::Data` | gone: use `events::EventRef` (see 4) |
| `scheduler::SchedulerExt` (`context.schedule_*`, `server.schedule_*`) | free functions `pumpkin_plugin_api::scheduler::{schedule_delayed_task, schedule_repeating_task, cancel_task}` |
| `pumpkin_plugin_api::context::Server` | `pumpkin_plugin_api::Server` (or `server::Server`) |
| `events::TNTPrimeEvent` | `events::TntPrimeEvent` |
| `BlockType`, `Item` (generated enums), `ItemDisplayEntityExt` | gone (use registry keys as strings, `IntoBlockKey`/`IntoItemKey`) |
| `worldgen::{ChunkBuffer, GenerationPhase}` | top level `pumpkin_plugin_api::{ChunkBuffer, GenerationPhase}` |
| `particles::Particle::ItemSnowball` | gone (`mcsv_common::particles::particle("item_snowball")` is now `None`) |
| `server.broadcast(&str)` | gone: `server.broadcast_message(text, sender_name).await` (both `TextComponent`) or loop `p.send_system_message(..)` |

Everything else plugins import keeps its path: `command::{...}`, `commands::{CommandHandler,
CommandSuggestionHandler}`, `events::{EventHandler, EventPriority, PlayerJoinEvent, ...}` (event
names are the same except TNT), `permission::{Permission, PermissionDefault, PermissionLevel}`,
`permissions::{FS_READ_DATA, ...}`, `text::TextComponent`, `player::Player`, `ipc`,
`persistent_data::PersistentDataHolder`, `common::{GameMode, Hand, ...}`, `wit::pumpkin::plugin::*`.

## 4. Events

Handlers are async, get the event through `EventRef` and return nothing. Writes go through
`set`/`update`. Registration returns the handler id directly (no `Result`, drop the `?`).

```rust
// v0.1
type Data<E> = <E as FromIntoEvent>::Data;
impl EventHandler<PlayerChatEvent> for OnChat {
    fn handle(&self, server: Server, mut e: Data<PlayerChatEvent>) -> Data<PlayerChatEvent> {
        if e.cancelled { return e; }
        if blocked(&e.player) { e.cancelled = true; }
        e
    }
}
context.register_event_handler(OnChat, EventPriority::Normal, true)?;

// v0.2
use pumpkin_plugin_api::events::{EventHandler, EventPriority, EventRef, PlayerChatEvent};
impl EventHandler<PlayerChatEvent> for OnChat {
    async fn handle(&self, server: Server, ev: EventRef<'_, PlayerChatEvent>) {
        let Ok(mut e) = ev.get() else { return };   // read once, it rebuilds the record each call
        if e.cancelled { return; }
        if blocked(&e.player).await {
            e.cancelled = true;
            let _ = ev.set(e);                       // only blocking handlers may set
        }
    }
}
context.register_event_handler::<PlayerChatEvent, _>(OnChat, EventPriority::Normal, true);
// or, for a sync change: let _ = ev.update(|e| e.cancelled = true);
```

- `blocking = true`: the handler may edit the event and the server waits for it. Keep it fast: no
  HTTP, no long chains of awaits. `blocking = false` (notification): `set` returns `Err`.
- A handler that only edited `e` and returned it must now call `ev.set(e)`; forgetting it silently
  drops the change (the old code returned the data, so this is the easiest bug to introduce).
- The type annotation `::<E, _>` is needed when the handler type implements `EventHandler` for
  several events (like `common::deeds::Hook`); otherwise inference works.

## 5. Commands, permissions, suggestions

```rust
// v0.1
impl CommandHandler for Cmd {
    fn handle(&self, sender: CommandSender, server: Server, args: ConsumedArgs) -> Result<i32, CommandError> { .. }
}
context.register_command(cmd, "oldpvp:command");

// v0.2
impl CommandHandler for Cmd {
    async fn handle(&self, sender: CommandSender, server: Server, args: ConsumedArgs) -> Result<i32, CommandError> { .. }
}
context.register_command(cmd, "oldpvp:command".into()).await;   // async, takes String
```

- Building (`Command::new`, `.then`, `.execute`, `CommandNode::argument`) is unchanged and sync.
- `context.register_permission(&Permission { .. })` is unchanged (sync, `Result`).
- `CommandSuggestionHandler::suggest` is `async fn suggest(&self, sender, server, request) -> CommandSuggestions`.
- `sender.has_permission(String).await`, `player.has_permission(String).await` are async;
  `sender.send_message`, `get_command_sender_type`, `args.get_value` stay sync.

## 6. Scheduler

```rust
// v0.1
use pumpkin_plugin_api::scheduler::SchedulerExt;
fn on_tick(server: Server) { .. }
context.schedule_repeating_task(10, 10, on_tick);
context.schedule_delayed_task(20, move |server| { .. });

// v0.2
use pumpkin_plugin_api::scheduler::{schedule_delayed_task, schedule_repeating_task};
async fn on_tick(server: Server) { .. }
schedule_repeating_task(10, 10, on_tick);                           // async fn works directly
schedule_repeating_task(10, 10, |s| async move { sync_tick(s) });  // wrap a sync fn
schedule_delayed_task(20, move |server| async move { .. });        // FnOnce: may move captures
```

Tasks are spawned by the host (they do not block the tick), so a task is the right place for slow
awaits (HTTP). A repeating run can start while the previous one is still suspended: guard against
overlap if it matters (an `AtomicBool` "running" flag).

## 7. Which calls became async, and owned arguments

Rule of thumb: anything that changes the world, an inventory or an item, and every item-stack
getter, is async. Reads of players/entities/worlds/server stay sync. The compiler tells you: the
errors look like `no method named is_empty found for opaque type impl Future<...>` or `binary
operation == cannot be applied to impl Future<Output = u8>` -> add `.await`.

- Async: all `ItemStack` methods (`get_registry_key`, `get_count`, `set_count`, `get_max_count`,
  `get_custom_name`, `set_lore`, `get_custom_data`, `get_components`, `add_attribute_modifier`, ...),
  player `set_inventory_item`, `set_item_in_hand`, `teleport*`, `set_gamemode`, `has_permission`,
  `perform_command`, `kick`, `open_gui`, `close_inventory`, `drop_item`, `heal`, `damage`, `kill`,
  `add_effect`, `set_food_level`, experience setters, inventory mutators (`set_item`, `add_item`,
  `clear`, `set_item_in_hand`...), world `set_block*`, `break_block*`, `spawn_entity`, `drop_item*`,
  `create_explosion`, `strike_lightning`, entity `teleport`, `damage`, `heal`, `set_equipment`,
  `add_effect`, server `broadcast_message`, `execute_command`, `ban_*`, `op_player`, `save_all`,
  `ipc::send_ipc_message`, `context.register_command`, all `boss_bar` and `gui` methods.
- Sync: `get_name`, `get_id`, `get_world`, `get_dimension`, `get_position`, `get_all_players`,
  `get_player_by_*`, `get_all_worlds`, `get_entities`, `get_nearby_entities`,
  `get_inventory_item`, `get_selected_slot`, `get_inventory`, `get_gamemode`, `send_system_message`,
  `send_message`, `play_sound`, particles, `broadcast_tab_list_header_footer`, entity
  `get/set_custom_data`, `ItemStack::new`, `TextComponent` building, `context.get_data_folder`,
  `context.get_server`, `context.register_permission`, `context.register_event_handler`, scheduler.
- **Async functions take owned arguments**: `String` instead of `&str`, `Vec<u8>`/records by value
  instead of `&`. Sync ones keep borrowed args.

```rust
p.has_permission(node.into()).await;                         // was p.has_permission(node)
stack.get_custom_data("ns".into(), "key".into()).await;      // was get_custom_data("ns", "key")
stack.add_attribute_modifier(modifier(..)).await;            // was add_attribute_modifier(&modifier(..))
ipc::send_ipc_message(recipient.into(), bytes).await;       // was send_ipc_message(recipient, &bytes)
stack.set_component(kind, value.clone()).await;              // was set_component(kind, value)
```

Async does not fit inside closures of iterator adapters. Rewrite as loops:

```rust
// v0.1
(0u8..36).filter(|s| is_empty(&p.get_inventory_item(*s))).count()
// v0.2
let mut n = 0;
for s in 0u8..36 { if is_empty(&p.get_inventory_item(s)).await { n += 1; } }
```

Same for `Option::is_none_or(is_empty_stack)`, `.find(|x| ...)`, `.map(...)` with an async body.

## 8. Mutable plugin state and locks (the important part)

The existing `static STATE: Mutex<Option<State>>` + `try_lock()` pattern still works (the guest is
single threaded, `Mutex` is just interior mutability). What changed: while a callback is suspended
at an `.await`, **other callbacks of the same plugin can run** (events, tasks, commands, IPC). So:

1. **Never hold a `MutexGuard` across `.await`.** The compiler will not stop you (guest futures need
   not be `Send`). Run `cargo clippy -p <crate> --target wasm32-wasip3 -- -W clippy::await_holding_lock`.
   A guard held across an await makes every other callback's `try_lock` fail ("busy"), and a
   `lock()` there would deadlock the plugin.
2. Pattern: read/decide under the lock, drop it, then do the async host calls.

```rust
// v0.1 (sync, fine)
fn handle(&self, _s: Server, e: Data<PlayerDeathEvent>) -> Data<PlayerDeathEvent> {
    if let Some(st) = try_lock().as_mut().and_then(|g| g.as_mut()) {
        let items = st.take_items(&e.player);
        e.player.set_inventory_item(0, None);          // host call while locked
        st.graves.push(items);
    }
    e
}

// v0.2
async fn handle(&self, _s: Server, ev: EventRef<'_, PlayerDeathEvent>) {
    let Ok(e) = ev.get() else { return };
    let plan = {
        let Some(mut g) = try_lock() else { return };
        let Some(st) = g.as_mut() else { return };
        st.plan_grave(&e.player)                       // pure state work, returns what to do
    };                                                 // guard dropped here
    e.player.set_inventory_item(0, None).await;        // async effects after the lock
    if let Some(mut g) = try_lock() && let Some(st) = g.as_mut() {
        st.graves.push(plan);                          // re-lock to store the result
    }
}
```

3. If a helper needs `&mut State` and a host call in the middle, split it into "decide" (sync,
   under lock) and "apply" (async, no lock), or collect a `Vec<Effect>` under the lock and apply the
   effects afterwards.
4. Per-callback values (`Cell`, plain locals) are fine; shared counters can be atomics.

## 9. IPC

`mcsv_common::ipc(recipient, &json)` is now `async` (`.await` it). The other plugin's
`handle_ipc_message` runs while you are suspended, and it may call back into you: your
`handle_ipc_message` can run in the middle of your own command or event handler. With rule 8 (no
guard across await) that works; with a guard held it answers "busy". `handle_ipc_message` is
`async`; if it needs the state, take it with `try_lock`, answer, drop the guard before any await.

## 10. Persistent data (custom NBT)

`PersistentDataHolder` methods (`get_string`, `get_long`, `set_int`, ...) are `async` and take
`&str`. Under the hood only `ItemStack` really suspends; `Entity`, `World`, `Chunk`, `BlockEntity`
and `Player` (through `as_entity()`) are sync host calls. In sync code read a player's data with
`player.as_entity().get_custom_data(ns, key)` (sync, `&str`) instead of the trait. Inherent methods
win over the trait: `entity.get_custom_data(..)` is the sync WIT method; `stack.get_custom_data(..)`
is the async WIT method with `String` args.

## 11. Text, players, world

`TextComponent` is unchanged (chainable builder, `from_legacy_string_with_code`). Messages to a
player or sender (`send_system_message`, `send_message`) are sync. `mcsv_common::{color, reply, tell,
action_bar}` are unchanged. Logging (`tracing`, `mcsv_common::log_info`) is unchanged.

## 12. Escape hatch: `mcsv_common::block_on`

`mcsv_common::block_on(future)` (re-export of `wit_bindgen::block_on`) runs an async host call to the
end from sync code. Tested on the 26.4 host inside a command handler and a scheduler task
(`has_permission`, `broadcast_message`, `get_registry_key`). Use it only where making the caller
async is unreasonable (a sync trait such as the scripts engine's `Host`, a sort comparator): it
blocks the whole plugin while it waits, so never for HTTP or anything slow, and never inside a
future that holds a lock.

**Deadlock rule (found in the perms port):** `block_on` waits with the plugin blocked. If the host call fires an event, permission check or IPC back into the SAME plugin, nothing can answer and the plugin freezes; `stop` then hangs too. Example: perms doing `block_on(player.has_permission(..))` (perms answers permission checks itself), or blocklog doing `block_on(world.set_block_state(..))` (it listens to block events). Only `block_on` calls that cannot re-enter the caller (basics: permission checks go to perms, inventory/gamemode/XP fire no event basics handles). Anything that can re-enter: queue it and run it async after the state is released.

## 13. mcsv-common API after the port

Now `async` (add `.await` at call sites):
`has_perm`, `ipc`, `placeholders_many`, `placeholders`, `item_text`, `make_stack`;
`game::{button, is_empty_stack, is_empty, kind_of, customitem_of, is_plain, empty_slots,
give_game, give_stack, give_item, use_one_in_hand, string_data, may}`;
`game::money::{balance, deposit, withdraw}`; `deeds::Sink::deed` (implement it as `async fn`).

Unchanged and still sync: `color`, `reply`, `tell`, `action_bar`, `sender_player`, `sender_key`,
`words`, `suggest_last`, `typed_words`, config/json/data-dir helpers, `log_info`, `plain`,
`mark_running`, `mark_stopped`, `awaiting_login`, `perms_decor`, `hms`, `game::{key, key_of_uuid,
uuid_of_key, online, world_named, dist2, upright, string_tree, mark, leftover, run_mark, sweep,
sweep_near}`, `deeds::listen` (still returns `Result`), `particles`, `tables`, `names`, `items`.

New: `block_on`, `game::tree_string(&NbtTree) -> Option<String>`, `http::fetch`.

HTTP (`features = ["http"]`, used by eventos, perms, skins): rewritten on WASI 0.3 `wasi:http/client`.
`http::start(request) -> Result<Pending, String>` and `pending.poll()` keep their shape and
behaviour (start returns at once, poll never waits; `start` runs the request in a scheduler task).
New `http::fetch(request).await` returns the whole response; use it inside a scheduler task.
`Pending::wait` is gone (no ported plugin used it; discordlink does). Dropping a `Pending` ignores
the answer but no longer aborts the transfer. Tested against a local server: GET via start/poll and
POST via fetch both returned the right status and body.

## 14. Server config for tests

Copy `local264/pumpkin.toml`, change the Java port, and allow the plugin's permissions, or it is
skipped on a server without a TTY:

```
WARN No interactive console to confirm permissions for plugin "oldpvp"; pre-approve them with `allowed_permissions` in `[plugins.overrides."oldpvp"]`
WARN Permission denied for plugin "oldpvp", skipping loading.
```

Set `[plugins] allowed_permissions = ["fs.read.data", "fs.write.data", ...]` (add `http.outbound`,
`network.dns` for HTTP plugins). The production `server/pumpkin.toml` needs the same.

Boot loop used for oldpvp (fd 3 keeps the fifo open so stdin never hits EOF):

```sh
mkfifo console.in
nohup bash -c 'exec 3<>console.in; exec ../pumpkin-264-master < console.in > server.log 2>&1' &
echo "op Bot" > console.in
mcbot 127.0.0.1:25601 Bot "wait 3; cmd <command>; wait 2; quit"   # prints CHAT lines
echo stop > console.in
```

A plugin with commands logs on stop `WARN Plugin X: Loader error: Commands of the plugin stay in the
command tree, its library stays loaded until restart`; that is the host, not a plugin bug.

## 15. Checklist per plugin

1. `Cargo.toml` comment to wasip3; bump deps that lack p3 (getrandom 0.3 -> 0.4).
2. Fix imports (table in 3).
3. `on_load`/`on_unload`/`handle_ipc_message` -> `async fn`; `register_command(.., perm.into()).await`;
   drop `?` after `register_event_handler`; scheduler calls -> free functions with async closures.
4. Every `EventHandler`/`CommandHandler`/`CommandSuggestionHandler` -> `async fn`, events through
   `EventRef` (`get` once, `set` when changed).
5. `cargo check --target wasm32-wasip3`, add `.await`/owned args until clean; rewrite iterator
   closures that need awaits as loops; propagate `async` up through the plugin's own helpers.
6. Audit every `try_lock()` scope for an `.await` inside it (clippy `await_holding_lock`).
7. `cargo test`, release build, boot test, one command through mcbot.
