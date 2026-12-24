//! Pumpkin WASM glue for OldPvP.
use std::sync::atomic::{AtomicBool, Ordering};

use mcsv_common as c;
use pumpkin_plugin_api::command::{ArgumentType, Command, CommandError, CommandNode, CommandSender, ConsumedArgs, StringType};
use pumpkin_plugin_api::commands::CommandHandler;
use pumpkin_plugin_api::enchantment::AttributeModifierSlot;
use pumpkin_plugin_api::permission::{Permission, PermissionDefault, PermissionLevel};
use pumpkin_plugin_api::permissions::{FS_READ_DATA, FS_WRITE_DATA};
use pumpkin_plugin_api::scheduler::schedule_repeating_task;
use pumpkin_plugin_api::{Attribute, AttributeModifier, Context, ItemAttributeModifier, ModifierOperation, Plugin, PluginMetadata, Server, register_plugin};

use crate::{FAST, axe_damage, needs_change, restore};

const ID: &str = "minecraft:base_attack_speed";
const DAMAGE_ID: &str = "minecraft:base_attack_damage";
const FILE: &str = "config.toml";
const PREFIX: &str = "&8[&bPvP antigo&8]&r ";

/// On: weapons lose the cooldown. Off: changed items get their vanilla values back.
static ON: AtomicBool = AtomicBool::new(true);

fn load_on() -> bool {
    match std::fs::read_to_string(c::data_path(FILE)) {
        Ok(text) => !text.lines().any(|l| l.replace(' ', "") == "ligado=false"),
        Err(_) => {
            save_on(true);
            true
        }
    }
}

fn save_on(on: bool) {
    let path = c::data_path(FILE);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let text = format!(
        "# PvP antigo (sem recarga do golpe, machado da 1.8).\n# Mude com /pvpantigo ligar ou /pvpantigo desligar.\n# Desligado, as armas voltam ao normal quando estao no inventario de alguem online.\nligado = {on}\n"
    );
    let _ = std::fs::write(path, text);
}

fn modifier(attribute: Attribute, id: &str, amount: f64, slot: AttributeModifierSlot) -> ItemAttributeModifier {
    ItemAttributeModifier { attribute, modifier: AttributeModifier { id: id.into(), amount, operation: ModifierOperation::Add }, slot }
}

/// Every half second. On: the item in each player's main hand. Off: the whole main inventory.
// ponytail: polls items; switch to the held-item and pickup events if many players
// make this show up in the tick time.
async fn on_tick(server: Server) {
    let on = ON.load(Ordering::Relaxed);
    for p in server.get_all_players() {
        let slots: Vec<u8> = if on { vec![p.get_selected_slot()] } else { (0..36).collect() };
        for slot in slots {
            let Some(stack) = p.get_inventory_item(slot) else { continue };
            let mods = stack.get_attribute_modifiers().await;
            let speed = mods.iter().find(|m| m.attribute == Attribute::AttackSpeed && m.modifier.id == ID).cloned();
            let damage = mods.iter().find(|m| m.attribute == Attribute::AttackDamage && m.modifier.id == DAMAGE_ID).cloned();
            let slot_kind = speed.as_ref().map_or(AttributeModifierSlot::MainHand, |m| m.slot);
            let item = stack.get_registry_key().await;
            let (new_speed, new_damage) = if on {
                let s = needs_change(speed.as_ref().map(|m| m.modifier.amount)).then_some(FAST);
                let d = axe_damage(&item).filter(|want| damage.as_ref().is_none_or(|m| (m.modifier.amount - want).abs() > 1e-6));
                (s, d)
            } else {
                restore(&item, speed.as_ref().map(|m| m.modifier.amount), damage.as_ref().map(|m| m.modifier.amount))
            };
            if new_speed.is_none() && new_damage.is_none() {
                continue;
            }
            // `stack` is a copy: what it was, to compare before writing it back
            let seen = (c::item_text(&stack, usize::MAX).await, stack.get_count().await);
            if let Some(amount) = new_speed {
                stack.add_attribute_modifier(modifier(Attribute::AttackSpeed, ID, amount, slot_kind)).await;
            }
            if let Some(amount) = new_damage {
                stack.add_attribute_modifier(modifier(Attribute::AttackDamage, DAMAGE_ID, amount, slot_kind)).await;
            }
            // The player keeps playing during the awaits: moved or dropped, leave it for the next round
            let Some(now) = p.get_inventory_item(slot) else { continue };
            if (c::item_text(&now, usize::MAX).await, now.get_count().await) == seen {
                p.set_inventory_item(slot, Some(stack)).await;
            }
        }
    }
}

struct Cmd;

impl CommandHandler for Cmd {
    async fn handle(&self, sender: CommandSender, _server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        let w = c::words(&args, "args");
        let text = match w.first().map(|s| s.to_lowercase()).as_deref() {
            Some("ligar" | "on") => {
                ON.store(true, Ordering::Relaxed);
                save_on(true);
                c::log_info("PvP antigo ligado");
                "&aLigado. &7As armas ficam sem recarga quando os jogadores seguram cada uma."
            }
            Some("desligar" | "off") => {
                ON.store(false, Ordering::Relaxed);
                save_on(false);
                c::log_info("PvP antigo desligado");
                "&cDesligado. &7As armas voltam ao normal no inventario de quem esta online (e de quem entrar)."
            }
            _ if ON.load(Ordering::Relaxed) => "&7Agora: &aligado&7. Use &b/pvpantigo desligar &7ou &b/pvpantigo ligar&7.",
            _ => "&7Agora: &cdesligado&7. Use &b/pvpantigo ligar &7ou &b/pvpantigo desligar&7.",
        };
        c::reply(&sender, &format!("{PREFIX}{text}"));
        Ok(1)
    }
}

struct OldPvp;

impl Plugin for OldPvp {
    fn new() -> Self {
        OldPvp
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "oldpvp".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: vec!["Minevates".into()],
            description: "Hits without the attack cooldown and 1.8 axe damage".into(),
            dependencies: vec![],
            permissions: vec![FS_READ_DATA.into(), FS_WRITE_DATA.into()],
        }
    }

    async fn on_load(&self, context: Context) -> Result<(), String> {
        c::init_data_dir(context.get_data_folder());
        ON.store(load_on(), Ordering::Relaxed);
        let _ = context.register_permission(&Permission {
            node: "oldpvp:command".into(),
            description: "Liga e desliga o PvP antigo".into(),
            default: PermissionDefault::Op(PermissionLevel::Two),
            children: vec![],
        });
        // No `.suggest()`: Pumpkin 0.2.2 panics when a console that is a TTY asks a WASM plugin for suggestions
        let cmd = Command::new(&["pvpantigo".to_owned(), "oldpvp".to_owned()], "Liga ou desliga o PvP antigo")
            .execute(Cmd)
            .then(CommandNode::argument("args", &ArgumentType::String(StringType::Greedy)).execute(Cmd));
        context.register_command(cmd, "oldpvp:command".into()).await;
        schedule_repeating_task(10, 10, on_tick);
        Ok(())
    }
}

register_plugin!(OldPvp);
