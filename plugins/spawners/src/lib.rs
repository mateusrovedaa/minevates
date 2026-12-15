//! Spawners (Minevates): spawners temporários comprados com pilas por quem já matou o mob o
//! bastante (issue #47). `defs` e `book` não conhecem o servidor e são testados com
//! `cargo test -p spawners`; a ligação com o Pumpkin fica em `plugin.rs` e `menu.rs`.
pub mod book;
pub mod defs;
pub mod disk;
pub mod ids;

#[cfg(target_family = "wasm")]
mod menu;
#[cfg(target_family = "wasm")]
mod plugin;

#[cfg(test)]
mod tests;
