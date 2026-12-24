//! Pumpkin WASM glue for Eventos: relogio, sorteio, eventos do jogo, premios e Discord.
//!
//! Um evento por vez. A cada segundo: o evento atual anda (barra de chefe com o tempo) ou
//! termina (premios); senao a agenda dispara avisos e eventos agendados; senao o baralho sorteia
//! um relampago quando chega a hora. O Discord recebe por webhook, sem travar o servidor.
use std::collections::{HashSet, VecDeque};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use mcsv_common as c;
use mcsv_common::http::{self, Pending, Request};
use pumpkin_plugin_api::boss_bar::{BossBar, BossBarColor, BossBarDivision};
use pumpkin_plugin_api::command::{ArgumentType, Command, CommandError, CommandNode, CommandSender, ConsumedArgs, StringType};
use pumpkin_plugin_api::commands::CommandHandler;
use pumpkin_plugin_api::common::{EntityPose, GameMode, Hand};
use pumpkin_plugin_api::events::{BlockBreakEvent, BlockPlaceEvent, EventHandler, EventPriority, EventRef, PlayerChatEvent, PlayerInteractEntityEvent, PlayerInteractEvent};
use pumpkin_plugin_api::permission::{Permission, PermissionDefault, PermissionLevel};
use pumpkin_plugin_api::permissions::{FS_READ_DATA, FS_WRITE_DATA, HTTP_OUTBOUND, NETWORK_DNS};
use pumpkin_plugin_api::player::Player;
use pumpkin_plugin_api::scheduler::schedule_repeating_task;
use pumpkin_plugin_api::wit::pumpkin::plugin::enchantments::Enchantment;
use pumpkin_plugin_api::events_wit::{EntityInteractionAction, InteractAction};
use pumpkin_plugin_api::wit::pumpkin::plugin::server::CommandSender as ServerSender;
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::CustomStatistic;
use pumpkin_plugin_api::{Context, Plugin, PluginMetadata, Server, register_plugin};

use crate::*;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const NS: &str = "eventos";
const ADMIN: &str = "eventos:admin";
const P: &str = "&8[&6Eventos&8]&r ";
const FILA_MAX: usize = 20;
const OVERWORLD: &str = "minecraft:overworld";
/// `get_top_block_y` responde isto quando o chunk nao esta carregado.
const SEM_CHUNK: i32 = -64;

struct State {
    cfg: Config,
    agenda: Agenda,
    estado: Estado,
    rng: Rng,
    /// (webhook, corpo): o dos eventos ou o da administracao.
    fila: VecDeque<(String, String)>,
    /// Ultimo `pulso.json` gravado.
    pulso_em: u64,
    envio: Option<Pending>,
    falhas: u32,
    espera_discord: u64,
    /// `Arc`: a barra muda (async) depois de soltar o estado.
    bar: Option<Arc<BossBar>>,
    bar_players: Vec<String>,
    salvar: bool,
    /// Quem estava deitado no segundo anterior (aviso so de quem deitou agora).
    dormindo: Vec<String>,
    /// A regra de dormir ja foi posta neste boot.
    regra_dormir: bool,
    natal: natal::NatalEstado,
    /// A decoracao ja foi conferida neste boot (com alguem perto do spawn).
    natal_ok: bool,
    /// Ultimo segundo tratado da virada, ultimo `weather clear`, fim do show de teste.
    natal_seg: u64,
    natal_sol: u64,
    natal_show_ate: u64,
    natal_salvar: bool,
    /// Desde quando ha alguem perto do spawn (0 = ninguem); ultima conferencia dos bonecos.
    natal_perto: u64,
    natal_golem: u64,
    /// Sete ondas: fim da janela de teste e, por jogador, (ondas, esta na agua agora).
    natal_ondas_ate: u64,
    natal_ondas: std::collections::HashMap<String, (u8, bool)>,
    /// Ultimo clique no Papai Noel, por jogador.
    natal_noel_clique: std::collections::HashMap<String, u64>,
    /// Ponto do bau/meteorito ja conferido com o Claims (a pergunta e async, fora do estado) e
    /// quando foi conferido.
    livre: Option<((i32, i32), u64)>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);
/// O segundo anterior ainda esta rodando (ele espera comandos, premios e a barra).
static RODANDO: AtomicBool = AtomicBool::new(false);

/// Never blocks: WASM has one thread and Pumpkin calls handlers from inside host calls.
fn try_lock() -> Option<std::sync::MutexGuard<'static, Option<State>>> {
    match STATE.try_lock() {
        Ok(g) => Some(g),
        Err(std::sync::TryLockError::Poisoned(e)) => Some(e.into_inner()),
        Err(std::sync::TryLockError::WouldBlock) => None,
    }
}

/// `f` com o estado; `None` se ocupado ou nao carregado.
fn with<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    try_lock().as_mut().and_then(|g| g.as_mut()).map(f)
}

/// O que se faz depois de soltar o estado (mensagens e premios).
enum Efeito {
    Todos(String),
    Para(String, String),
    /// Comando do console (colocar e tirar o bau).
    Console(String),
    /// Item de premio: nome, item, quantidade.
    Dar(String, String, u32),
    /// A barra do evento que acabou sai da tela.
    TirarBarra(Arc<BossBar>),
    /// Estado de um bloco no Overworld (o pisca-pisca; pela API, sem linha no console).
    Bloco(BlockPos, u16),
    /// Item das sete ondas: nome do jogador, item e a chave da janela.
    Sorte(String, Pedido, String),
}

async fn aplicar(server: &Server, efeitos: Vec<Efeito>) {
    for e in efeitos {
        match e {
            Efeito::Todos(texto) => {
                for p in server.get_all_players() {
                    if !c::awaiting_login(&p) {
                        c::tell(&p, &format!("{P}{texto}"));
                    }
                }
                c::log_info(&sem_cor(&texto));
            }
            Efeito::Para(nome, texto) => {
                if let Some(p) = server.get_player_by_name(&nome) {
                    c::tell(&p, &format!("{P}{texto}"));
                }
            }
            Efeito::Console(cmd) => server.execute_command(cmd, ServerSender::Console).await,
            Efeito::TirarBarra(bar) => bar.remove_all().await,
            Efeito::Bloco(pos, estado) => {
                if let Some(w) = c::game::world_named(server, OVERWORLD) {
                    w.set_block_state(pos, estado, BlockFlags::NOTIFY_LISTENERS).await;
                }
            }
            Efeito::Sorte(nome, item, chave) => sorte(server, nome, item, chave).await,
            Efeito::Dar(nome, item, n) => match server.get_player_by_name(&nome) {
                Some(p) => {
                    c::game::give_game(&p, &item, n).await;
                }
                None => c::log_info(&format!("eventos: {nome} saiu antes de receber {n} {item}")),
            },
        }
    }
}

/// Paga o que der; devolve o que o Basics nao aceitou ainda (ocupado ou fora do ar).
async fn pagar(pendentes: Vec<Pagamento>) -> Vec<Pagamento> {
    let mut falta = vec![];
    for mut pg in pendentes {
        if c::game::money::deposit(&pg.nome, pg.valor).await.is_some() {
            c::log_info(&format!("eventos: {} recebeu {} pilas", pg.nome, pg.valor));
            continue;
        }
        pg.tentativas += 1;
        // Um segundo por tentativa: dez minutos sem o Basics aceitar e algo esta errado de vez
        if pg.tentativas >= 600 {
            c::log_info(&format!("eventos: desisti de pagar {} pilas a {} (Basics nao aceitou)", pg.valor, pg.nome));
        } else {
            falta.push(pg);
        }
    }
    falta
}

fn online(server: &Server) -> Vec<Player> {
    server.get_all_players().into_iter().filter(|p| !c::awaiting_login(p)).collect()
}

fn discord(st: &mut State, texto: &str) {
    if !st.cfg.webhook_ok() {
        return;
    }
    if st.fila.len() >= FILA_MAX {
        c::log_info("eventos: fila do Discord cheia, aviso perdido");
        return;
    }
    st.fila.push_back((st.cfg.discord_webhook.clone(), discord_json(&st.cfg.discord_nome, texto)));
}

/// So para o canal da administracao; nada se o webhook dela nao estiver configurado.
fn discord_admin(st: &mut State, texto: &str) {
    if st.cfg.admin_ok() && st.fila.len() < FILA_MAX {
        st.fila.push_back((st.cfg.discord_webhook_admin.clone(), discord_json("Minevates", texto)));
    }
}

/// Um envio por vez; o seguinte so depois da resposta.
fn andar_discord(st: &mut State, agora: u64) {
    if let Some(envio) = st.envio.as_mut() {
        let Some(resultado) = envio.poll() else { return };
        st.envio = None;
        match resultado {
            Ok(r) if r.status < 300 => {
                st.fila.pop_front();
                st.falhas = 0;
            }
            Ok(r) if r.status == 429 => {
                // Discord diz quanto esperar: no cabecalho ou no corpo (segundos, com fracao)
                let corpo = serde_json::from_slice::<serde_json::Value>(&r.body).ok().and_then(|v| v.get("retry_after").and_then(serde_json::Value::as_f64));
                let s = r.header("retry-after").and_then(|h| h.trim().parse::<f64>().ok()).or(corpo).unwrap_or(5.0);
                st.espera_discord = agora + (s.ceil() as u64).clamp(1, 600);
            }
            Ok(r) if r.status >= 500 => falhou(st, agora, &format!("HTTP {}", r.status)),
            Ok(r) => {
                // Recusado de vez (webhook apagado, URL errada): nao adianta repetir
                st.fila.pop_front();
                c::log_info(&format!("eventos: Discord recusou (HTTP {})", r.status));
                st.espera_discord = agora + if matches!(r.status, 401 | 403 | 404) { 60 } else { 2 };
            }
            Err(e) => falhou(st, agora, &e),
        }
        return;
    }
    if agora < st.espera_discord {
        return;
    }
    let Some((url, corpo)) = st.fila.front() else { return };
    match http::start(Request::post_json(url, corpo.clone()).header("user-agent", "Minevates-Eventos")) {
        Ok(p) => st.envio = Some(p),
        Err(e) => falhou(st, agora, &e),
    }
}

/// Falha que pode passar (rede, Discord fora): tenta de novo com espera crescente; na quinta
/// falha seguida a mensagem e descartada.
fn falhou(st: &mut State, agora: u64, erro: &str) {
    st.falhas += 1;
    c::log_info(&format!("eventos: Discord falhou ({}a vez): {erro}", st.falhas));
    st.espera_discord = agora + 5 * (1 << st.falhas.min(6));
    if st.falhas >= 5 {
        st.fila.pop_front();
        st.falhas = 0;
    }
}

fn intervalo(st: &mut State) -> u64 {
    let [a, b] = st.cfg.relampago_intervalo_min;
    st.rng.entre(u64::from(a), u64::from(b)) * 60
}

fn duracao_de(st: &State, t: Tipo, minutos: u32) -> u64 {
    u64::from(if minutos > 0 { minutos } else { st.cfg.evento(t).duracao_min.max(1) }) * 60
}

fn comecar(st: &mut State, tipo: Tipo, agendado: bool, segundos: u64, teste: Option<String>, ef: &mut Vec<Efeito>) {
    let agora = c::now_secs();
    let mut a = Atual::novo(tipo, agora, segundos, agendado, teste);
    let tempo = duracao(segundos);
    let texto = match tipo {
        Tipo::CorridaChat => {
            // Na temporada de Natal, palavras e perguntas de Natal (as contas continuam)
            let d = if em_natal() {
                let mut cfg = st.cfg.clone();
                cfg.palavras = st.cfg.natal.palavras.clone();
                cfg.perguntas = st.cfg.natal.perguntas.clone();
                desafio(&cfg, &mut st.rng)
            } else {
                desafio(&st.cfg, &mut st.rng)
            };
            let t = format!("&6&lCorrida do chat! &7{} &7- o primeiro a responder no chat ganha.", d.texto);
            a.desafio = Some(d);
            t
        }
        Tipo::FebreMinerio => {
            let m = st.rng.um_de(&st.cfg.minerios).cloned().unwrap_or_else(|| "coal_ore".into());
            let m = minerio(&m).unwrap_or(m);
            let t = format!("&6&lFebre do minerio! &7Quem minerar mais &f{} &7em {tempo} ganha (minérios na deepslate também contam).", nome_minerio(&m));
            a.minerio = Some(m);
            t
        }
        Tipo::DropDuplo => format!("&6&lDrop em dobro! &7Por {tempo}, minerios dao +1 (sem toque de seda)."),
        Tipo::Pescaria => format!("&6&lPescaria relampago! &7Quem pescar mais peixes em {tempo} ganha."),
        Tipo::PrimeiroAChegar => {
            let (x, z) = ponto_sorteado(&mut st.rng, st.cfg.centro, st.cfg.raio);
            a.ponto = Some((x, z, None));
            format!("&6&lPrimeiro a chegar! &7Corra ate &fX {x}, Z {z} &7no Overworld. Quem pisar la primeiro ganha.")
        }
        Tipo::Encomenda => {
            let pd = st.rng.um_de(&st.cfg.encomendas).cloned().unwrap_or(Pedido { item: "cake".into(), quantidade: 1, nome: "bolo".into() });
            let t = format!("&6&lEncomenda! &7Traga &f{} {} &7e use &e/evento entregar &7com eles na mao. O primeiro ganha.", pd.quantidade, pd.nome);
            a.pedido = Some(pd);
            t
        }
        Tipo::BauPerdido => {
            let (x, z) = ponto_livre(st);
            a.ponto = Some((x, z, None));
            let pista = pista(0, (x, z, None), st.cfg.centro);
            let (nome, bau) = if em_natal() { ("Presente perdido", "presente") } else { ("Bau perdido", "bau") };
            format!("&6&l{nome}! &7Um {bau} foi escondido no Overworld, {pista}. As pistas melhoram com o tempo; quem abrir primeiro ganha.")
        }
        Tipo::EstrelaCadente => {
            let (x, z) = ponto_livre(st);
            a.ponto = Some((x, z, None));
            let pista = pista(0, (x, z, None), st.cfg.centro);
            format!("&6&lEstrela cadente! &7Um meteorito caiu no Overworld, {pista}. Siga o brilho no ceu; quem minerar mais minerios dele ganha.")
        }
    };
    match &a.teste {
        Some(admin) => ef.push(Efeito::Para(admin.clone(), format!("&d[teste] &r{texto}"))),
        None => {
            ef.push(Efeito::Todos(texto.clone()));
            if agendado || st.cfg.discord_relampago {
                discord(st, &format!("🎉 Comecou: {}", sem_cor(&texto)));
            }
        }
    }
    st.bar = Some(Arc::new(nova_barra(tipo)));
    st.bar_players.clear();
    st.estado.atual = Some(a);
    st.salvar = true;
}

/// Ponto do bau: o ultimo conferido por `renovar_livre` se for recente, senao um sorteado.
fn ponto_livre(st: &mut State) -> (i32, i32) {
    match st.livre.take() {
        Some((p, em)) if c::now_secs() < em + 90 => p,
        _ => ponto_sorteado(&mut st.rng, st.cfg.centro, st.cfg.raio),
    }
}

/// Confere um ponto do bau fora de terreno com dono (o Claims responde; sem resposta, vale o
/// ponto) e guarda para `ponto_livre`. Refeito a cada minuto: um terreno novo pode surgir ali.
async fn renovar_livre() {
    let agora = c::now_secs();
    let Some(Some(mut p)) = with(|st| st.livre.is_none_or(|(_, em)| agora >= em + 60).then(|| ponto_sorteado(&mut st.rng, st.cfg.centro, st.cfg.raio))) else { return };
    for _ in 0..30 {
        let dono = c::ipc("claims", &serde_json::json!({ "kind": "may", "player": "", "name": "", "world": OVERWORLD, "x": p.0, "z": p.1, "need": "build" })).await;
        if dono.is_none_or(|v| v.get("allowed").and_then(serde_json::Value::as_bool) != Some(false)) {
            break;
        }
        let Some(q) = with(|st| ponto_sorteado(&mut st.rng, st.cfg.centro, st.cfg.raio)) else { return };
        p = q;
    }
    with(|st| st.livre = Some((p, agora)));
}

/// O que cada evento faz a cada segundo: pescaria conta peixes, primeiro a chegar olha quem
/// chegou, o bau aparece quando o chunk carrega e as pistas melhoram. `admins`: quem online tem
/// `eventos:admin` (perguntado antes de travar o estado).
fn andar(st: &mut State, server: &Server, agora: u64, admins: &HashSet<String>, ef: &mut Vec<Efeito>) {
    let Some(a) = st.estado.atual.as_mut() else { return };
    let jogadores: Vec<Player> = online(server).into_iter().filter(|p| a.teste.as_ref().is_none_or(|t| *t == p.get_name())).collect();
    match a.tipo {
        Tipo::Pescaria => {
            for p in &jogadores {
                let nome = p.get_name();
                let agora_n = p.get_custom_statistic(CustomStatistic::FishCaught);
                // O primeiro valor visto e a base; um valor menor (estatistica zerada) vira a nova base
                if let Some(antes) = a.pesca.insert(nome.clone(), agora_n)
                    && agora_n > antes
                {
                    a.placar.somar(&nome, (agora_n - antes) as u32);
                    if admins.contains(&nome) {
                        a.admins.insert(nome);
                    }
                    st.salvar = true;
                }
            }
        }
        Tipo::PrimeiroAChegar => {
            let Some((x, z, _)) = a.ponto else { return };
            let quem = jogadores.iter().find(|p| {
                let (px, _, pz) = p.get_position();
                matches!(p.get_gamemode(), GameMode::Survival | GameMode::Adventure) && p.get_world().get_dimension() == OVERWORLD && chegou((x, z), px, pz)
            });
            if let Some(p) = quem {
                if admins.contains(&p.get_name()) {
                    a.admins.insert(p.get_name());
                }
                a.vencedor = Some(p.get_name());
                st.salvar = true;
            }
        }
        Tipo::BauPerdido | Tipo::EstrelaCadente => {
            let Some((x, z, y)) = a.ponto else { return };
            if y.is_none()
                && let Some(w) = c::game::world_named(server, OVERWORLD)
            {
                let topo = w.get_top_block_y(x, z);
                // Chunk ainda nao carregado: o bau (ou meteorito) aparece quando alguem chegar perto
                if topo > SEM_CHUNK {
                    let chao = if w.get_block(pumpkin_plugin_api::common::BlockPos { x, y: topo, z }).name.ends_with("air") { topo - 1 } else { topo };
                    let y = chao + 1;
                    a.ponto = Some((x, z, Some(y)));
                    st.salvar = true;
                    let em = format!("execute in {OVERWORLD} run");
                    if a.tipo == Tipo::BauPerdido {
                        let bloco = if em_natal() { "red_shulker_box" } else { "chest" };
                        ef.push(Efeito::Console(format!("{em} setblock {x} {y} {z} minecraft:{bloco}")));
                    } else {
                        ef.push(Efeito::Console(format!("{em} fill {} {y} {} {} {} {} minecraft:blackstone", x - 1, z - 1, x + 1, y + 2, z + 1)));
                        for ((dx, dy, dz), m) in meteorito(&mut st.rng) {
                            ef.push(Efeito::Console(format!("{em} setblock {} {} {} minecraft:{m}", x + dx, y + dy, z + dz)));
                        }
                        ef.push(Efeito::Console(format!("{em} playsound minecraft:entity.generic.explode ambient @a {x} {y} {z} 8")));
                    }
                }
            }
            // Estrela cadente (a cada 4 s): coluna de brilho sobre o ponto e, no ceu de cada jogador
            // longe, um rastro na direcao dele (particula so chega a 512 blocos). Um comando por
            // jogador: cada um vira uma linha no console.
            if a.tipo == Tipo::EstrelaCadente && agora % 4 == 0 {
                let yy = y.unwrap_or(80);
                ef.push(Efeito::Console(format!("execute in {OVERWORLD} run particle minecraft:end_rod {x} {} {z} 0.3 12 0.3 0.01 80 force", yy + 14)));
                for p in jogadores.iter().filter(|p| p.get_world().get_dimension() == OVERWORLD) {
                    let (px, py, pz) = p.get_position();
                    if let Some(((cx, cy, cz), (sx, sy, sz))) = rastro(px, py, pz, (x, z)) {
                        ef.push(Efeito::Console(format!("execute in {OVERWORLD} run particle minecraft:end_rod {cx:.1} {cy:.1} {cz:.1} {sx:.1} {sy:.1} {sz:.1} 0.02 60 force {}", p.get_name())));
                    }
                }
                // Meteorito minerado inteiro: termina ja, com premio. So depois de alguem pontuar,
                // para um chunk descarregado (lido como ar) nao encerrar o evento.
                if let (Some((mx, mz, Some(my))), false) = (a.ponto, a.placar.top(1).is_empty())
                    && let Some(w) = c::game::world_named(server, OVERWORLD)
                {
                    let sobrou = (-1..=1).any(|dx| (0..=2).any(|dy| (-1..=1).any(|dz| minerio(&w.get_block(pumpkin_plugin_api::common::BlockPos { x: mx + dx, y: my + dy, z: mz + dz }).name).is_some())));
                    if !sobrou {
                        a.fim = agora;
                        st.salvar = true;
                    }
                }
            }
            let fase = fase_pista(a.inicio, a.fim, agora);
            if fase > a.fase {
                a.fase = fase;
                st.salvar = true;
                let texto = format!("&6{}: &7nova pista, &f{}", a.tipo.nome(), pista(fase, a.ponto.unwrap_or((x, z, y)), st.cfg.centro));
                match &a.teste {
                    Some(t) => ef.push(Efeito::Para(t.clone(), format!("&d[teste] &r{texto}"))),
                    None => ef.push(Efeito::Todos(texto)),
                }
            }
        }
        _ => {}
    }
}

fn nova_barra(tipo: Tipo) -> BossBar {
    BossBar::new(c::color(&format!("&6{}", tipo.nome())), BossBarColor::Yellow, BossBarDivision::NoDivision)
}

/// Fim do evento atual. `premiar` falso: cancelado por um admin. `admins`: como em `andar`.
fn terminar(st: &mut State, premiar: bool, admins: &HashSet<String>, ef: &mut Vec<Efeito>) {
    let Some(a) = st.estado.atual.take() else { return };
    st.salvar = true;
    if let Some(bar) = st.bar.take() {
        ef.push(Efeito::TirarBarra(bar));
    }
    st.bar_players.clear();
    let agora = c::now_secs();
    if !a.agendado && a.teste.is_none() {
        st.estado.proximo = agora + intervalo(st);
    }
    let avisar = |ef: &mut Vec<Efeito>, texto: String| match &a.teste {
        Some(admin) => ef.push(Efeito::Para(admin.clone(), format!("&d[teste] &r{texto}"))),
        None => ef.push(Efeito::Todos(texto)),
    };
    // O bau sai do mundo no fim, achado ou nao
    if let (Tipo::BauPerdido, Some((x, z, Some(y)))) = (a.tipo, a.ponto) {
        ef.push(Efeito::Console(format!("execute in {OVERWORLD} run setblock {x} {y} {z} minecraft:air")));
    }
    // O que sobrou do meteorito tambem sai
    if let (Tipo::EstrelaCadente, Some((x, z, Some(y)))) = (a.tipo, a.ponto) {
        ef.push(Efeito::Console(format!("execute in {OVERWORLD} run fill {} {y} {} {} {} {} minecraft:air", x - 1, z - 1, x + 1, y + 2, z + 1)));
    }
    if !premiar {
        avisar(ef, format!("&c{} cancelado.", a.tipo.nome()));
        return;
    }
    let vencedores: Vec<(String, u32)> = match a.tipo {
        t if t.de_um() => a.vencedor.iter().map(|n| (n.clone(), 0)).collect(),
        Tipo::DropDuplo => vec![],
        _ => a.placar.top(3),
    };
    let mut linhas = vec![];
    if vencedores.is_empty() {
        linhas.push(match (a.tipo, &a.desafio) {
            (Tipo::CorridaChat, Some(d)) => format!("&7Ninguem acertou. Resposta: &f{}", d.respostas.first().map_or("", String::as_str)),
            (Tipo::DropDuplo, _) => format!("&7{} acabou.", a.tipo.nome()),
            (Tipo::PrimeiroAChegar, _) => "&7Ninguem chegou a tempo.".into(),
            (Tipo::Encomenda, _) => "&7Ninguem entregou a encomenda.".into(),
            (Tipo::BauPerdido, _) => format!("&7Ninguem achou o {}. Ele estava em &f{}&7.", if em_natal() { "presente" } else { "bau" }, a.ponto.map(|p| pista(2, p, st.cfg.centro)).unwrap_or_default()),
            (Tipo::EstrelaCadente, _) => format!("&7Ninguem minerou o meteorito. Ele caiu em &f{}&7.", a.ponto.map(|p| pista(2, p, st.cfg.centro)).unwrap_or_default()),
            _ => format!("&7{} acabou sem ninguem pontuar.", a.tipo.nome()),
        });
    }
    let premios = st.cfg.evento(a.tipo).premios;
    let hoje = dia_local(agora, st.cfg.fuso_horas);
    for (i, (nome, pontos)) in vencedores.iter().enumerate() {
        let lugar = match a.tipo {
            Tipo::CorridaChat => "&a&lAcertou:".to_owned(),
            t if t.de_um() => "&a&lVencedor:".to_owned(),
            _ => format!("&e{}o", i + 1),
        };
        let mut linha = if *pontos > 0 { format!("{lugar} &f{nome} &7({pontos})") } else { format!("{lugar} &f{nome}") };
        let valor = premios.get(i).copied().unwrap_or(0.0);
        if valor > 0.0 && a.teste.is_none() {
            let admin = a.admins.contains(nome) || admins.contains(nome);
            if admin && !st.cfg.premiar_admin {
                linha.push_str(" &8(admin, sem premio)");
            } else if !a.agendado && !st.estado.contar_vitoria(nome, hoje, st.cfg.vitorias_relampago_por_dia) {
                linha.push_str(" &8(limite de premios de hoje)");
                st.salvar = true;
            } else {
                linha.push_str(&format!(" &a+{valor} pilas"));
                st.estado.pagar.push(Pagamento { nome: nome.clone(), valor, tentativas: 0 });
                st.salvar = true;
                if a.tipo == Tipo::BauPerdido
                    && let Some(item) = st.rng.um_de(&st.cfg.bau_itens).cloned()
                {
                    linha.push_str(&format!(" &a+{} {}", item.quantidade, item.nome));
                    ef.push(Efeito::Dar(nome.clone(), item.item, item.quantidade));
                }
            }
        }
        linhas.push(linha);
    }
    let titulo = format!("&6Fim: {}", a.tipo.nome());
    if a.teste.is_none() && (a.agendado || st.cfg.discord_relampago) {
        let corpo: Vec<String> = linhas.iter().map(|l| sem_cor(l)).collect();
        discord(st, &format!("🏁 {}\n{}", sem_cor(&titulo), corpo.join("\n")));
    }
    avisar(ef, titulo);
    for l in linhas {
        avisar(ef, l);
    }
}

/// O que mudar na barra, feito depois de soltar o estado (os metodos da barra sao async).
struct Barra {
    bar: Arc<BossBar>,
    titulo: TextComponent,
    vida: f32,
    por: Vec<Player>,
    tirar: Vec<Player>,
}

impl Barra {
    async fn fazer(self) {
        self.bar.set_title(self.titulo).await;
        self.bar.set_health(self.vida).await;
        for p in self.por {
            self.bar.add_player(p).await;
        }
        for p in self.tirar {
            self.bar.remove_player(p).await;
        }
    }
}

/// Barra com o nome e o tempo; aparece para todos (ou so para quem testa).
fn barra(st: &mut State, server: &Server, agora: u64) -> Option<Barra> {
    let (Some(a), Some(bar)) = (&st.estado.atual, &st.bar) else { return None };
    let resta = a.fim.saturating_sub(agora);
    let total = (a.fim - a.inicio).max(1);
    let extra = match (a.tipo, &a.minerio) {
        (Tipo::FebreMinerio, Some(m)) => {
            // O lider fica sempre visivel; a action bar so aparece para quem acabou de minerar
            let lider = a.placar.top(1).first().map(|(n, v)| format!(" &8| &7lider: &f{n} &e({v})")).unwrap_or_default();
            format!(" &7({}){lider}", nome_minerio(m))
        }
        // O desafio fica na barra: quem entrou depois do anuncio tambem ve
        (Tipo::CorridaChat, _) => a.desafio.as_ref().map(|d| format!(" &8| &f{}", d.texto)).unwrap_or_default(),
        (Tipo::DropDuplo, _) => " &8| &7cada minerio da +1".into(),
        (Tipo::Pescaria, _) => a.placar.top(1).first().map(|(n, v)| format!(" &8| &7lider: &f{n} &e({v})")).unwrap_or_default(),
        (Tipo::PrimeiroAChegar, _) => a.ponto.map(|(x, z, _)| format!(" &8| &fX {x}, Z {z}")).unwrap_or_default(),
        (Tipo::Encomenda, _) => a.pedido.as_ref().map(|p| format!(" &8| &f{} {} &7- /evento entregar", p.quantidade, p.nome)).unwrap_or_default(),
        (Tipo::BauPerdido, _) => a.ponto.map(|p| format!(" &8| &f{}", pista(a.fase, p, st.cfg.centro))).unwrap_or_default(),
        (Tipo::EstrelaCadente, _) => {
            let lider = a.placar.top(1).first().map(|(n, v)| format!(" &8| &7lider: &f{n} &e({v})")).unwrap_or_default();
            a.ponto.map(|p| format!(" &8| &f{}{lider}", pista(a.fase, p, st.cfg.centro))).unwrap_or_default()
        }
        _ => String::new(),
    };
    let titulo = c::color(&format!("&6{}{extra} &7- &f{:02}:{:02}", a.tipo.nome(), resta / 60, resta % 60));
    let vida = (resta as f32 / total as f32).clamp(0.0, 1.0);
    let quem: Vec<Player> = online(server).into_iter().filter(|p| a.teste.as_ref().is_none_or(|t| *t == p.get_name())).collect();
    let nomes: Vec<String> = quem.iter().map(Player::get_name).collect();
    let por: Vec<Player> = quem.into_iter().filter(|p| !st.bar_players.contains(&p.get_name())).collect();
    let tirar: Vec<Player> = st.bar_players.iter().filter(|n| !nomes.contains(n)).filter_map(|nome| server.get_player_by_name(nome)).collect();
    let feito = Barra { bar: bar.clone(), titulo, vida, por, tirar };
    st.bar_players = nomes;
    Some(feito)
}

/// Avisos e inicio dos agendados.
fn agenda(st: &mut State, agora: u64, ef: &mut Vec<Efeito>) {
    let fuso = st.cfg.fuso_horas;
    let maior = u64::from(st.cfg.avisos_min.iter().copied().max().unwrap_or(0));
    let entradas: Vec<Agendado> = st.agenda.evento.iter().filter(|e| e.problema().is_none()).cloned().collect();
    for e in entradas {
        let Some(tipo) = Tipo::de(&e.tipo) else { continue };
        // Comeca ate 10 min depois da hora (se outro evento ainda estava rolando, espera ele)
        for t in e.inicios(agora.saturating_sub(600), agora, fuso) {
            let chave = format!("{}@{t}", tipo.id());
            if st.estado.atual.is_none() && !st.estado.feitos.contains(&chave) {
                st.estado.feitos.insert(chave);
                st.salvar = true;
                let segundos = duracao_de(st, tipo, e.duracao_min).saturating_sub(agora - t).max(60);
                comecar(st, tipo, true, segundos, None, ef);
            }
        }
        for t in e.inicios(agora + 1, agora + maior * 60, fuso) {
            let Some((min, vencidos)) = aviso_devido(&st.cfg.avisos_min, t - agora) else { continue };
            let chave = |m: u32| format!("{}@{t}@{m}", tipo.id());
            if !st.estado.avisos.contains(&chave(min)) {
                let texto = format!("&e{} &7comeca em &f{} &7({}).", tipo.nome(), duracao(t - agora), quando(t, fuso));
                ef.push(Efeito::Todos(texto.clone()));
                discord(st, &format!("📅 {}", sem_cor(&texto)));
            }
            for m in vencidos {
                st.salvar |= st.estado.avisos.insert(chave(m));
            }
        }
    }
}

fn relampago(st: &mut State, agora: u64, jogadores: u32, noite: bool, ef: &mut Vec<Efeito>) {
    if !st.cfg.relampago_ligado || agora < st.estado.proximo {
        return;
    }
    let folga = u64::from(st.cfg.relampago_folga_agendado_min) * 60;
    let fuso = st.cfg.fuso_horas;
    if st.agenda.evento.iter().any(|e| !e.inicios(agora, agora + folga, fuso).is_empty()) {
        return;
    }
    let pesos: Vec<(String, u32)> = Tipo::TODOS.iter().map(|t| (t.id().to_owned(), st.cfg.evento(*t))).filter(|(_, c)| c.sorteio).map(|(id, c)| (id, c.peso)).collect();
    let cfg = st.cfg.clone();
    // Estrela cadente so a noite (no Overworld)
    let pode = |id: &str| Tipo::de(id).is_some_and(|t| jogadores >= cfg.evento(t).min_jogadores && (t != Tipo::EstrelaCadente || noite));
    let carta = st.estado.baralho.tirar(&pesos, pode, &mut st.rng);
    st.salvar = true;
    match carta.as_deref().and_then(Tipo::de) {
        Some(t) => {
            let s = duracao_de(st, t, 0);
            comecar(st, t, false, s, None, ef);
        }
        // Pouca gente para qualquer evento: olha de novo daqui a pouco
        None => st.estado.proximo = agora + 300,
    }
}

/// Quem deita na cama avisa o mundo normal, e enquanto houver alguem deitado a barra de acao mostra
/// quantos faltam. Quem passa a noite e o Pumpkin, pela regra `players_sleeping_percentage`.
fn dormir(st: &mut State, server: &Server, ef: &mut Vec<Efeito>) {
    if !st.regra_dormir {
        st.regra_dormir = true;
        ef.push(Efeito::Console(format!("gamerule players_sleeping_percentage {}", st.cfg.dormir_porcentagem.min(100))));
    }
    let aqui: Vec<Player> = online(server).into_iter().filter(|p| p.get_world().get_dimension() == OVERWORLD).collect();
    let deitados: Vec<String> =
        aqui.iter().filter(|p| matches!(p.as_entity().get_pose(), EntityPose::Sleeping)).map(Player::get_name).collect();
    let precisa = precisam_dormir(aqui.len(), st.cfg.dormir_porcentagem);
    for nome in deitados.iter().filter(|n| !st.dormindo.contains(n)) {
        for p in &aqui {
            c::tell(p, &format!("&e{nome} &7quer dormir &8({}/{precisa} para passar a noite)", deitados.len()));
        }
    }
    if !deitados.is_empty() {
        for p in &aqui {
            c::action_bar(p, &format!("&e{}/{precisa} &7dormindo para passar a noite", deitados.len()));
        }
    }
    st.dormindo = deitados;
}

async fn on_tick(server: Server) {
    let Some(_rodando) = c::Up::take(&RODANDO) else { return };
    segundo(server).await;
}

async fn segundo(server: Server) {
    renovar_livre().await;
    // Quem e admin, so com evento rolando (andar e terminar marcam; a pergunta e async)
    let mut admins = HashSet::new();
    if with(|st| st.estado.atual.is_some()).unwrap_or(false) {
        for p in online(&server) {
            if p.has_permission(ADMIN.into()).await {
                admins.insert(p.get_name());
            }
        }
    }
    let mut mudar_barra = None;
    let efeitos = {
        let Some(mut guard) = try_lock() else { return };
        let Some(st) = guard.as_mut() else { return };
        let agora = c::now_secs();
        let mut ef = vec![];
        andar_discord(st, agora);
        if agora >= st.pulso_em + 60 {
            st.pulso_em = agora;
            c::save_json("pulso.json", &agora);
        }
        dormir(st, &server, &mut ef);
        natal_tick(st, &server, agora, &mut ef);
        if let Some(a) = &st.estado.atual {
            if agora >= a.fim || a.vencedor.is_some() {
                terminar(st, true, &admins, &mut ef);
            } else {
                andar(st, &server, agora, &admins, &mut ef);
                mudar_barra = barra(st, &server, agora);
            }
        }
        st.estado.limpar(agora);
        agenda(st, agora, &mut ef);
        if st.estado.atual.is_none() {
            let n = online(&server).len() as u32;
            let e_noite = c::game::world_named(&server, OVERWORLD).is_some_and(|w| noite(w.get_time_of_day()));
            relampago(st, agora, n, e_noite, &mut ef);
        }
        if st.salvar {
            st.salvar = false;
            c::save_json("estado.json", &st.estado);
        }
        if st.natal_salvar {
            // falhou: tenta de novo no proximo segundo
            st.natal_salvar = !c::save_json("natal.json", &st.natal);
        }
        (ef, st.estado.pagar.clone())
    };
    let (efeitos, pendentes) = efeitos;
    if let Some(b) = mudar_barra {
        b.fazer().await;
    }
    aplicar(&server, efeitos).await;
    if pendentes.is_empty() {
        return;
    }
    // Fora do estado: o Basics responde por IPC. A fila so perde o que foi pago depois da resposta:
    // um save ou um descarregamento no meio nao esquece premio. O que sobrou fica no comeco dela.
    // ponytail: se o servidor cair entre um deposito aceito e o save abaixo, aquele premio e pago
    // de novo ao ligar; resolver com uma chave por pagamento guardada no Basics se acontecer.
    let enviados = pendentes.len();
    let falta = pagar(pendentes).await;
    if let Some(st) = try_lock().as_mut().and_then(|g| g.as_mut()) {
        crate::quitar(&mut st.estado.pagar, enviados, falta);
        c::save_json("estado.json", &st.estado);
    }
}

/// Basics cancela o evento de chat para mandar a linha ele mesmo, entao `cancelled` nao diz se
/// a mensagem apareceu. Mutado nao vale: pergunta ao Basics, e sem resposta conta como mutado
/// (quem acertou responde de novo). ponytail: outro filtro que cancele (chatguard, script) nao e
/// visto; ver quando houver um instalado.
async fn mutado(nome: &str) -> bool {
    c::ipc("basics", &serde_json::json!({ "kind": "placeholder", "params": "muted", "player": nome }))
        .await
        .is_none_or(|v| v.get("value").and_then(serde_json::Value::as_str) != Some("no"))
}

struct OnChat;
impl EventHandler<PlayerChatEvent> for OnChat {
    async fn handle(&self, _server: Server, ev: EventRef<'_, PlayerChatEvent>) {
        let Ok(e) = ev.get() else { return };
        if c::awaiting_login(&e.player) {
            return;
        }
        let nome = e.player.get_name();
        let acertou = {
            let Some(mut g) = try_lock() else { return };
            let Some(st) = g.as_mut() else { return };
            st.estado.atual.as_ref().is_some_and(|a| {
                a.tipo == Tipo::CorridaChat && a.vencedor.is_none() && a.teste.as_ref().is_none_or(|t| *t == nome) && a.desafio.as_ref().is_some_and(|d| d.acertou(&e.message))
            })
        };
        if !acertou || mutado(&nome).await {
            return;
        }
        let admin = e.player.has_permission(ADMIN.into()).await;
        if let Some(st) = try_lock().as_mut().and_then(|g| g.as_mut())
            && let Some(a) = st.estado.atual.as_mut().filter(|a| a.tipo == Tipo::CorridaChat && a.vencedor.is_none())
        {
            if admin {
                a.admins.insert(nome.clone());
            }
            a.vencedor = Some(nome);
            st.salvar = true;
        }
    }
}

/// Minerio colocado por jogador: guardado, para nao contar quando for quebrado.
/// ponytail: minerio empurrado por pistao ou colocado antes deste plugin nao esta na lista;
/// consultar o BlockLog se alguem explorar isso.
struct OnPlace;
impl EventHandler<BlockPlaceEvent> for OnPlace {
    async fn handle(&self, _server: Server, ev: EventRef<'_, BlockPlaceEvent>) {
        let Ok(e) = ev.get() else { return };
        if e.cancelled || minerio(&e.block_placed).is_none() {
            return;
        }
        let onde = lugar(&e.player.get_world().get_dimension(), e.block_pos.x, e.block_pos.y, e.block_pos.z);
        if let Some(st) = try_lock().as_mut().and_then(|g| g.as_mut()) {
            st.salvar |= st.estado.colocados.insert(onde);
        }
    }
}

/// O bau perdido foi achado neste bloco? Marca o vencedor (o bau nao abre nem quebra: o
/// premio vai direto para quem achou).
async fn achou_bau(p: &Player, x: i32, y: i32, z: i32) -> bool {
    if p.get_world().get_dimension() != OVERWORLD || !matches!(p.get_gamemode(), GameMode::Survival | GameMode::Adventure) {
        return false;
    }
    let nome = p.get_name();
    // So pergunta (async) com um bau perdido rolando
    if !with(|st| st.estado.atual.as_ref().is_some_and(|a| a.tipo == Tipo::BauPerdido)).unwrap_or(false) {
        return false;
    }
    let admin = p.has_permission(ADMIN.into()).await;
    let Some(mut g) = try_lock() else { return false };
    let Some(st) = g.as_mut() else { return false };
    let Some(a) = st.estado.atual.as_mut() else { return false };
    if a.tipo != Tipo::BauPerdido || a.vencedor.is_some() || a.ponto != Some((x, z, Some(y))) || a.teste.as_ref().is_some_and(|t| *t != nome) {
        return false;
    }
    if admin {
        a.admins.insert(nome.clone());
    }
    a.vencedor = Some(nome);
    st.salvar = true;
    true
}

/// O bloco e o bau perdido do evento atual (achado ou nao): ninguem abre nem quebra ate ele sair.
fn e_bau(p: &Player, x: i32, y: i32, z: i32) -> bool {
    p.get_world().get_dimension() == OVERWORLD
        && try_lock().is_some_and(|g| g.as_ref().and_then(|st| st.estado.atual.as_ref()).is_some_and(|a| a.tipo == Tipo::BauPerdido && a.ponto == Some((x, z, Some(y)))))
}

struct OnInteract;
impl EventHandler<PlayerInteractEvent> for OnInteract {
    async fn handle(&self, server: Server, ev: EventRef<'_, PlayerInteractEvent>) {
        let Ok(e) = ev.get() else { return };
        if e.cancelled || !matches!(e.action, InteractAction::RightClickBlock) || c::awaiting_login(&e.player) {
            return;
        }
        if let Some(b) = e.clicked_pos.as_ref()
            && {
                let pos = [b.x, b.y, b.z];
                let bau = achou_bau(&e.player, b.x, b.y, b.z).await || e_bau(&e.player, b.x, b.y, b.z);
                let caixa = !bau && e.player.get_world().get_dimension() == OVERWORLD && e_presente(pos);
                // Cancelado antes de dar o presente: a caixa nao abre
                if caixa {
                    let _ = ev.update(|e| e.cancelled = true);
                    presente(&server, &e.player, pos).await;
                }
                bau
            }
        {
            let _ = ev.update(|e| e.cancelled = true);
        }
    }
}

/// O bau perdido e os presentes nao quebram; quebrar o bau conta como acha-lo.
struct OnBreakGuarda;
impl EventHandler<BlockBreakEvent> for OnBreakGuarda {
    async fn handle(&self, _server: Server, ev: EventRef<'_, BlockBreakEvent>) {
        let Ok(e) = ev.get() else { return };
        let Some(p) = &e.player else { return };
        let (x, y, z) = (e.block_pos.x, e.block_pos.y, e.block_pos.z);
        if !e.cancelled && (achou_bau(p, x, y, z).await || e_bau(p, x, y, z) || (p.get_world().get_dimension() == OVERWORLD && e_presente([x, y, z]))) {
            let _ = ev.update(|e| e.cancelled = true);
        }
    }
}

struct OnBreak;
impl EventHandler<BlockBreakEvent> for OnBreak {
    async fn handle(&self, _server: Server, ev: EventRef<'_, BlockBreakEvent>) {
        let Ok(e) = ev.get() else { return };
        let Some(p) = &e.player else { return };
        if e.cancelled {
            return;
        }
        let Some(m) = minerio(&e.block) else { return };
        let onde = lugar(&p.get_world().get_dimension(), e.block_pos.x, e.block_pos.y, e.block_pos.z);
        let sobrevivencia = matches!(p.get_gamemode(), GameMode::Survival);
        let ferramenta = p.get_inventory().get_item_in_hand(Hand::Right);
        let (silk, tipo_ferramenta) = match &ferramenta {
            Some(t) => (t.get_enchantments().await.iter().any(|x| matches!(x.enchantment, Enchantment::SilkTouch)), c::game::kind_of(t).await),
            None => (false, String::new()),
        };
        let serve = picareta_serve(&m, &tipo_ferramenta);
        let admin = p.has_permission(ADMIN.into()).await;
        let nome = p.get_name();
        let mut dar = None;
        let mut barra_txt = None;
        if let Some(st) = try_lock().as_mut().and_then(|g| g.as_mut()) {
            // Colocado por alguem: sai da lista e nao conta
            if st.estado.colocados.remove(&onde) {
                st.salvar = true;
                return;
            }
            let Some(a) = st.estado.atual.as_mut() else { return };
            if !sobrevivencia || !serve || a.teste.as_ref().is_some_and(|t| *t != nome) {
                return;
            }
            if silk {
                return;
            }
            if admin {
                a.admins.insert(nome.clone());
            }
            match a.tipo {
                Tipo::FebreMinerio if a.minerio.as_deref() == Some(m.as_str()) => {
                    a.placar.somar(&nome, 1);
                    st.salvar = true;
                    let top = a.placar.top(1);
                    let lider = top.first().map(|(n, v)| format!(" &8| &7lider: &f{n} ({v})")).unwrap_or_default();
                    barra_txt = Some(format!("&6{} &7{}{lider}", a.placar.de(&nome), nome_minerio(&m)));
                }
                Tipo::DropDuplo => dar = drop_extra(&e.block),
                Tipo::EstrelaCadente
                    if p.get_world().get_dimension() == OVERWORLD
                        && a.ponto.and_then(|(x, z, y)| y.map(|y| (x, y, z))).is_some_and(|c| no_meteorito(c, e.block_pos.x, e.block_pos.y, e.block_pos.z)) =>
                {
                    a.placar.somar(&nome, 1);
                    st.salvar = true;
                    barra_txt = Some(format!("&6{} &7minerios do meteorito", a.placar.de(&nome)));
                }
                _ => {}
            }
        }
        if let Some(item) = dar {
            c::game::give_game(p, &item, 1).await;
        }
        if let Some(t) = barra_txt {
            c::action_bar(p, &t);
        }
    }
}

fn info(st: &State, quem: Option<&str>) -> Vec<String> {
    let agora = c::now_secs();
    let mut v = vec![];
    match &st.estado.atual {
        Some(a) if a.teste.is_none() || a.teste.as_deref() == quem => {
            v.push(format!("&eAgora: &f{} &7- faltam {}", a.tipo.nome(), duracao(a.fim.saturating_sub(agora))));
            match a.tipo {
                Tipo::CorridaChat => v.push(format!("&7{}", a.desafio.as_ref().map_or("", |d| d.texto.as_str()))),
                Tipo::FebreMinerio => {
                    v.push(format!("&7Minerio: &f{}", a.minerio.as_deref().map_or("?", nome_minerio)));
                    for (i, (n, p)) in a.placar.top(3).iter().enumerate() {
                        v.push(format!("&e{}o &f{n} &7({p})", i + 1));
                    }
                }
                Tipo::Pescaria => {
                    for (i, (n, p)) in a.placar.top(3).iter().enumerate() {
                        v.push(format!("&e{}o &f{n} &7({p})", i + 1));
                    }
                }
                Tipo::PrimeiroAChegar => v.push(a.ponto.map(|(x, z, _)| format!("&7Ponto: &fX {x}, Z {z} &7(Overworld)")).unwrap_or_default()),
                Tipo::Encomenda => v.push(a.pedido.as_ref().map(|p| format!("&7Pedido: &f{} {} &7- segure e use &e/evento entregar", p.quantidade, p.nome)).unwrap_or_default()),
                Tipo::BauPerdido => v.push(a.ponto.map(|p| format!("&7Pista: &f{}", pista(a.fase, p, st.cfg.centro))).unwrap_or_default()),
                Tipo::EstrelaCadente => {
                    v.push(a.ponto.map(|p| format!("&7Pista: &f{}", pista(a.fase, p, st.cfg.centro))).unwrap_or_default());
                    for (i, (n, p)) in a.placar.top(3).iter().enumerate() {
                        v.push(format!("&e{}o &f{n} &7({p})", i + 1));
                    }
                }
                Tipo::DropDuplo => {}
            }
        }
        _ => v.push("&7Nenhum evento agora. Os relampagos aparecem de surpresa!".into()),
    }
    let fuso = st.cfg.fuso_horas;
    let mut proximos: Vec<(u64, Tipo)> = st.agenda.evento.iter().filter(|e| e.problema().is_none()).flat_map(|e| e.inicios(agora + 1, agora + 7 * 86_400, fuso).into_iter().map(|t| (t, Tipo::de(&e.tipo).unwrap_or(Tipo::DropDuplo)))).collect();
    proximos.sort_by_key(|(t, _)| *t);
    if !proximos.is_empty() {
        v.push("&eAgenda:".into());
        for (t, tipo) in proximos.into_iter().take(5) {
            v.push(format!("&7- &f{} &7{} (em {})", tipo.nome(), quando(t, fuso), duracao(t - agora)));
        }
    }
    v
}

/// Encomenda: tira o pedido da mao de quem entregou e marca o vencedor. O estado fica solto
/// enquanto olha a mao (async); o vencedor e marcado antes de tirar os itens, entao duas entregas
/// ao mesmo tempo dao um vencedor so.
async fn entregar(sender: &CommandSender) -> Vec<String> {
    let Some(p) = c::sender_player(sender) else { return vec!["&cUse dentro do jogo.".into()] };
    let nome = p.get_name();
    let aberta = |st: &State| st.estado.atual.as_ref().filter(|a| a.tipo == Tipo::Encomenda && a.vencedor.is_none() && a.teste.as_ref().is_none_or(|t| *t == nome)).map(|a| a.pedido.clone());
    let Some(agora) = with(|st| aberta(st)) else { return vec![] };
    let Some(pedido) = agora else {
        return vec!["&7Nenhuma encomenda aberta agora.".into()];
    };
    let Some(pd) = pedido else { return vec![] };
    if !matches!(p.get_gamemode(), GameMode::Survival | GameMode::Adventure) {
        return vec!["&cSo vale no modo sobrevivencia.".into()];
    }
    // antes de ler a mao: entre a leitura e a escrita nao pode sobrar espera a toa
    let admin = p.has_permission(ADMIN.into()).await;
    let inv = p.get_inventory();
    let certo = match inv.get_item_in_hand(Hand::Right) {
        Some(s) if names::bare(&c::game::kind_of(&s).await) == names::bare(&pd.item) && c::game::is_plain(&s).await => Some(s),
        _ => None,
    };
    let Some(stack) = certo else { return vec![format!("&cSegure &f{} {} &cna mao.", pd.quantidade, pd.nome)] };
    let n = u32::from(stack.get_count().await);
    if n < pd.quantidade {
        return vec![format!("&cFaltam {} (voce tem {n}).", pd.quantidade - n)];
    }
    let ganhou = with(|st| {
        if aberta(st) != Some(Some(pd.clone())) {
            return false;
        }
        let Some(a) = st.estado.atual.as_mut() else { return false };
        if admin {
            a.admins.insert(nome.clone());
        }
        a.vencedor = Some(nome.clone());
        st.salvar = true;
        true
    });
    if ganhou != Some(true) {
        return vec!["&7Nenhuma encomenda aberta agora.".into()];
    }
    // tira o espaco da mao de uma vez (operacao unica do servidor) e confere o que saiu
    let tirado = inv.as_inventory().remove_item(u32::from(inv.get_selected_slot())).await;
    let tem = match &tirado {
        Some(s) if names::bare(&c::game::kind_of(s).await) == names::bare(&pd.item) && c::game::is_plain(s).await => u32::from(s.get_count().await),
        _ => 0,
    };
    let sobra = if tem >= pd.quantidade { tem - pd.quantidade } else { tem };
    if let Some(s) = tirado
        && (tem == 0 || sobra > 0)
    {
        if tem > 0 {
            s.set_count(sobra as u8).await;
        }
        // nunca sobrescreve: se o espaco ja encheu, vai para outro ou cai aos pes
        inv.give_item(s, true).await;
    }
    if tem < pd.quantidade {
        // a mao mudou no meio: a encomenda volta a ficar aberta
        with(|st| {
            if let Some(a) = st.estado.atual.as_mut().filter(|a| a.vencedor.as_ref() == Some(&nome)) {
                a.vencedor = None;
                a.admins.remove(&nome);
                st.salvar = true;
            }
        });
        return vec![format!("&cSegure &f{} {} &cna mao.", pd.quantidade, pd.nome)];
    }
    vec!["&aEncomenda entregue!".into()]
}

fn ajuda_admin() -> Vec<String> {
    vec![
        "&e/evento iniciar <tipo> [min] &7- comeca agora, para todos".into(),
        "&e/evento testar <tipo> [min] &7- so voce ve, sem premio nem Discord".into(),
        "&e/evento parar &7- cancela o atual, sem premio".into(),
        "&e/evento sortear &7- o proximo relampago sai ja".into(),
        "&e/evento status &7- sorteio, baralho e Discord".into(),
        "&e/evento discord &7- manda uma mensagem de teste ao webhook".into(),
        "&e/evento discord admin &7- teste no canal da administracao".into(),
        "&e/evento recarregar &7- le config.toml e agenda.toml de novo".into(),
        "&e/evento natal montar|desmontar|marcar|desmarcar|fogos|ondas|mapa &7- temporada de Natal".into(),
        format!("&7Tipos: {}", Tipo::TODOS.map(Tipo::id).join(", ")),
    ]
}

/// `admin`: perguntado antes de travar o estado. `entregar` e async e fica no `Cmd`.
fn run(st: &mut State, server: &Server, sender: &CommandSender, admin: bool, w: &[String], ef: &mut Vec<Efeito>) -> Vec<String> {
    let jogador = c::sender_player(sender).map(|p| p.get_name());
    let sub = w.first().map(|s| s.to_lowercase());
    let tipo_min = |w: &[String]| -> Result<(Tipo, u32), String> {
        let t = w.get(1).and_then(|s| Tipo::de(&s.to_lowercase())).ok_or_else(|| format!("&cTipo? {}", Tipo::TODOS.map(Tipo::id).join(", ")))?;
        let m = w.get(2).and_then(|s| s.parse().ok()).unwrap_or(0);
        Ok((t, m))
    };
    match sub.as_deref() {
        None | Some("info" | "agenda") => info(st, jogador.as_deref()),
        Some("natal") => natal_cmd(st, server, sender, &w[1..], admin, ef),
        Some(_) if !admin => info(st, jogador.as_deref()),
        Some(s @ ("iniciar" | "testar")) => {
            if let Some(a) = &st.estado.atual {
                return vec![format!("&cJa tem um evento rolando ({}). Use &e/evento parar&c.", a.tipo.nome())];
            }
            let teste = s == "testar";
            if teste && jogador.is_none() {
                return vec!["&cO teste e para um jogador: use dentro do jogo.".into()];
            }
            match tipo_min(w) {
                Ok((t, m)) => {
                    let seg = duracao_de(st, t, m);
                    comecar(st, t, false, seg, if teste { jogador } else { None }, ef);
                    vec![format!("&a{} comecou ({}).", t.nome(), duracao(seg))]
                }
                Err(e) => vec![e],
            }
        }
        Some("parar") => {
            if st.estado.atual.is_none() {
                return vec!["&7Nenhum evento rolando.".into()];
            }
            terminar(st, false, &HashSet::new(), ef);
            vec!["&7Cancelado, sem premio.".into()]
        }
        Some("sortear") => {
            st.estado.proximo = 0;
            vec!["&aO proximo relampago sai no proximo segundo (se houver jogadores o bastante).".into()]
        }
        Some("status") => {
            let agora = c::now_secs();
            vec![
                format!("&7Relampagos: {} &7- proximo em {}", if st.cfg.relampago_ligado { "&aligados" } else { "&cdesligados" }, duracao(st.estado.proximo.saturating_sub(agora))),
                format!("&7Baralho: {}", if st.estado.baralho.cartas.is_empty() { "(vazio, embaralha no proximo)".into() } else { st.estado.baralho.cartas.join(", ") }),
                format!("&7Discord: {} &7- administracao: {} &7- {} na fila", if st.cfg.webhook_ok() { "&aconfigurado" } else { "&cdesligado (sem webhook)" }, if st.cfg.admin_ok() { "&aconfigurada" } else { "&cdesligada" }, st.fila.len()),
                format!("&7Agenda: {} entradas", st.agenda.evento.len()),
            ]
        }
        Some("discord") if w.get(1).is_some_and(|a| a == "admin") => {
            if !st.cfg.admin_ok() {
                return vec!["&cSem webhook valido em plugins/data/eventos/config.toml (discord-webhook-admin).".into()];
            }
            discord_admin(st, "✅ Teste do aviso da administracao do Minevates.");
            vec!["&aMensagem de teste para a administracao na fila.".into()]
        }
        Some("discord") => {
            if !st.cfg.webhook_ok() {
                return vec!["&cSem webhook valido em plugins/data/eventos/config.toml (discord-webhook).".into()];
            }
            discord(st, "✅ Teste do plugin de eventos do Minevates.");
            vec!["&aMensagem de teste na fila.".into()]
        }
        Some("recarregar") => {
            st.cfg = c::load_config("config.toml");
            st.natal_ok = false;
            st.agenda = carregar_agenda();
            vec![format!("&aRecarregado: {} entradas na agenda.", st.agenda.evento.len())]
        }
        _ => ajuda_admin(),
    }
}

struct Cmd;
impl CommandHandler for Cmd {
    async fn handle(&self, sender: CommandSender, server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        let w = c::words(&args, "args");
        let sub = w.first().map(|s| s.to_lowercase());
        let admin = c::has_perm(&sender, ADMIN).await;
        let mut ef = vec![];
        let linhas = if sub.as_deref() == Some("entregar") {
            entregar(&sender).await
        } else {
            if admin && matches!(sub.as_deref(), Some("iniciar" | "testar")) {
                renovar_livre().await;
            }
            let Some(mut guard) = try_lock() else { return Ok(0) };
            let Some(st) = guard.as_mut() else { return Ok(0) };
            run(st, &server, &sender, admin, &w, &mut ef)
        };
        for l in linhas {
            c::reply(&sender, &format!("{P}{l}"));
        }
        aplicar(&server, ef).await;
        Ok(1)
    }
}

const AGENDA_EXEMPLO: &str = "# Eventos agendados do Minevates. Avisos saem antes (avisos-min no config.toml).
# dia: domingo, segunda, terca, quarta, quinta, sexta, sabado ou todo-dia
# hora: HH:MM no fuso do config.toml (padrao: Brasilia)
# tipo: corrida-chat, febre-minerio, drop-duplo, pescaria, primeiro-a-chegar, encomenda, bau-perdido, estrela-cadente
# duracao-min: 0 = a duracao do tipo no config.toml
# Depois de mudar: /evento recarregar
#
# [[evento]]
# tipo = \"drop-duplo\"
# dia = \"sexta\"
# hora = \"20:00\"
# duracao-min = 60
";

fn carregar_agenda() -> Agenda {
    let caminho = c::data_path("agenda.toml");
    if !caminho.exists() {
        let _ = std::fs::write(&caminho, AGENDA_EXEMPLO);
    }
    let texto = std::fs::read_to_string(&caminho).unwrap_or_default();
    match toml::from_str::<Agenda>(&texto) {
        Ok(a) => {
            for e in &a.evento {
                if let Some(p) = e.problema() {
                    c::log_info(&format!("eventos: agenda.toml: {p} (entrada ignorada)"));
                }
            }
            a
        }
        Err(e) => {
            c::log_info(&format!("eventos: agenda.toml com erro, agenda vazia: {e}"));
            Agenda::default()
        }
    }
}

struct Eventos;

impl Plugin for Eventos {
    fn new() -> Self {
        Eventos
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: NS.into(),
            version: VERSION.into(),
            authors: vec!["Minevates".into()],
            description: "Eventos aleatorios e agendados com avisos no Discord".into(),
            dependencies: vec![],
            permissions: vec![FS_READ_DATA.into(), FS_WRITE_DATA.into(), HTTP_OUTBOUND.into(), NETWORK_DNS.into()],
        }
    }

    async fn on_load(&self, context: Context) -> Result<(), String> {
        c::init_data_dir(context.get_data_folder());
        let _ = std::fs::create_dir_all(c::data_path(""));
        let _ = context.register_permission(&Permission { node: "eventos:usar".into(), description: "Ver os eventos".into(), default: PermissionDefault::Allow, children: vec![] });
        let _ = context.register_permission(&Permission { node: ADMIN.into(), description: "Comandar os eventos".into(), default: PermissionDefault::Op(PermissionLevel::Two), children: vec![] });
        let cfg: Config = c::load_config("config.toml");
        if !cfg.discord_webhook.is_empty() && !cfg.webhook_ok() {
            c::log_info("eventos: discord-webhook nao e um webhook do Discord; avisos so no jogo");
        }
        let agora = c::now_secs();
        // status.json some no desligamento do plugin: se ainda esta ai, o boot anterior nao desligou
        let sem_desligar = c::load_json::<serde_json::Value>("status.json").is_some();
        let pulso: Option<u64> = c::load_json("pulso.json");
        let mut st = State {
            agenda: carregar_agenda(),
            estado: c::load_json("estado.json").unwrap_or_default(),
            rng: Rng::new(agora ^ 0x5eed),
            fila: VecDeque::new(),
            pulso_em: 0,
            envio: None,
            falhas: 0,
            espera_discord: 0,
            bar: None,
            bar_players: vec![],
            salvar: false,
            dormindo: vec![],
            regra_dormir: false,
            natal: c::load_json("natal.json").unwrap_or_default(),
            natal_ok: false,
            natal_seg: 0,
            natal_sol: 0,
            natal_show_ate: 0,
            natal_salvar: false,
            natal_perto: 0,
            natal_golem: 0,
            natal_ondas_ate: 0,
            natal_ondas: Default::default(),
            natal_noel_clique: Default::default(),
            livre: None,
            cfg,
        };
        // Ligando: nada de relampago logo de cara (um proximo salvo que ainda nao venceu vale)
        if st.estado.proximo <= agora {
            st.estado.proximo = agora + intervalo(&mut st);
        }
        // Evento que estava rolando continua (ou termina no primeiro segundo, se ja passou da hora)
        if let Some(a) = &st.estado.atual {
            c::log_info(&format!("eventos: continuando {} depois do reinicio", a.tipo.nome()));
            st.bar = Some(Arc::new(nova_barra(a.tipo)));
        }
        let aviso = aviso_ligou(agora, pulso, sem_desligar, st.cfg.fuso_horas);
        c::log_info(&format!("eventos: {aviso}"));
        discord_admin(&mut st, &aviso);
        *STATE.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(st);
        // No `.suggest()`: Pumpkin 0.2.2 panics when a console that is a TTY asks a WASM plugin for suggestions
        let cmd = Command::new(&["evento".to_owned(), "eventos".to_owned()], "Eventos do servidor")
            .execute(Cmd)
            .then(CommandNode::argument("args", &ArgumentType::String(StringType::Greedy)).execute(Cmd));
        context.register_command(cmd, "eventos:usar".into()).await;
        context.register_event_handler(OnChat, EventPriority::Lowest, false);
        // MINEVATES PATCH: bloqueantes, senao o cancelamento e ignorado (o bau perdido e os
        // presentes abriam e quebravam). O OnBreak fica sem bloquear: ele ve o resultado final
        // (um minerio num terreno alheio, barrado pelo Claims, nao conta).
        context.register_event_handler(OnBreak, EventPriority::Lowest, false);
        context.register_event_handler(OnBreakGuarda, EventPriority::Lowest, true);
        context.register_event_handler(OnPlace, EventPriority::Lowest, false);
        context.register_event_handler(OnInteract, EventPriority::Lowest, true);
        context.register_event_handler(OnNoel, EventPriority::Lowest, true);
        schedule_repeating_task(20, 20, on_tick);
        c::mark_running(VERSION);
        Ok(())
    }

    /// Outros plugins nossos (clans, guerra) usam o webhook daqui: `{"kind":"discord","texto":...}`,
    /// e `"admin": true` manda para o canal da administracao.
    async fn handle_ipc_message(&self, _sender: String, message: Vec<u8>) -> Result<Vec<u8>, String> {
        let v: serde_json::Value = serde_json::from_slice(&message).map_err(|e| e.to_string())?;
        if v.get("kind").and_then(serde_json::Value::as_str) != Some("discord") {
            return Err("kind desconhecido".into());
        }
        let texto: String = v.get("texto").and_then(serde_json::Value::as_str).unwrap_or_default().chars().take(1900).collect();
        if texto.trim().is_empty() {
            return Err("texto vazio".into());
        }
        let mut guard = try_lock().ok_or("ocupado")?;
        let st = guard.as_mut().ok_or("nao carregado")?;
        // MINEVATES PATCH: `"admin": true` goes to the staff channel (griefing alerts, issue #103)
        if v.get("admin").and_then(serde_json::Value::as_bool) == Some(true) {
            discord_admin(st, &texto);
        } else {
            discord(st, &texto);
        }
        Ok(b"{\"ok\":true}".to_vec())
    }

    async fn on_unload(&self, _context: Context) -> Result<(), String> {
        let bar = with(|st| {
            c::save_json("estado.json", &st.estado);
            c::save_json("natal.json", &st.natal);
            st.bar.take()
        });
        if let Some(Some(bar)) = bar {
            bar.remove_all().await;
        }
        c::mark_stopped();
        Ok(())
    }
}

// ---- temporada de Natal e Ano Novo ----------------------------------------------------------

use pumpkin_plugin_api::common::BlockPos;
use pumpkin_plugin_api::world::World;
use pumpkin_plugin_api::wit::pumpkin::plugin::world::BlockFlags;
use pumpkin_plugin_api::wit::pumpkin::plugin::sounds::SoundCategory;

const PARTICULAS_FOGOS: [&str; 8] = ["firework", "totem_of_undying", "flame", "soul_fire_flame", "glow", "end_rod", "electric_spark", "wax_on"];

/// A temporada de Natal esta rolando (atualizado a cada segundo pelo `natal_tick`).
fn em_natal() -> bool {
    PRESENTE_PERDIDO.load(std::sync::atomic::Ordering::Relaxed)
}

fn bloco_em(w: &World, [x, y, z]: [i32; 3]) -> String {
    w.get_block(BlockPos { x, y, z }).name
}

fn e_ar(nome: &str) -> bool {
    nome.ends_with("air")
}

fn perto(p: &Player, [x, _, z]: [i32; 3], raio: f64) -> bool {
    let (px, _, pz) = p.get_position();
    (px - f64::from(x)).powi(2) + (pz - f64::from(z)).powi(2) <= raio * raio
}

/// Coloca o bloco se ali e ar (nunca por cima do que alguem construiu) e anota para tirar depois.
fn colocar(st: &mut State, w: &World, pos: [i32; 3], bloco: &str, ef: &mut Vec<Efeito>) {
    let k = natal::chave(pos);
    if st.natal.colocados.contains_key(&k) || !e_ar(&bloco_em(w, pos)) {
        return;
    }
    let [x, y, z] = pos;
    ef.push(Efeito::Console(format!("execute in {OVERWORLD} run setblock {x} {y} {z} {bloco}")));
    st.natal.colocados.insert(k, natal::sem_estado(bloco).to_owned());
    st.natal_salvar = true;
}

fn montar(st: &mut State, w: &World, ef: &mut Vec<Efeito>) {
    let cfg = st.cfg.natal.clone();
    for base in &cfg.arvores {
        for (pos, b) in natal::pinheiro(*base) {
            colocar(st, w, pos, b, ef);
        }
    }
    for (i, pos) in cfg.presentes.iter().enumerate() {
        colocar(st, w, *pos, natal::caixa(i), ef);
    }
    // Neve no chao dos cantinhos: uma camada onde ha ar em cima de algo firme
    for [x, y, z, r] in &cfg.neve {
        for dx in -r..=*r {
            for dz in -r..=*r {
                let pos = [x + dx, *y, z + dz];
                if dx * dx + dz * dz > r * r {
                    continue;
                }
                // So a ceu aberto (nada de neve dentro de casa): o topo da coluna e o chao
                let topo = w.get_top_block_y(pos[0], pos[2]);
                let chao = if e_ar(&bloco_em(w, [pos[0], topo, pos[2]])) { topo - 1 } else { topo };
                let baixo = bloco_em(w, [pos[0], y - 1, pos[2]]);
                if chao == y - 1 && !e_ar(&baixo) && !baixo.contains("leaves") && !baixo.contains("water") && !baixo.contains("snow") {
                    colocar(st, w, pos, "minecraft:snow[layers=1]", ef);
                }
            }
        }
    }
    // Pisca-pisca: so em cima de algo firme (nada de vela flutuando no vao do portao)
    for (i, pos) in natal::pisca_posicoes(&cfg.pisca).into_iter().enumerate() {
        if !e_ar(&bloco_em(w, [pos[0], pos[1] - 1, pos[2]])) {
            colocar(st, w, pos, &natal::vela(i), ef);
        }
    }
    if st.natal.noel.is_none() && cfg.noel.is_some() {
        st.natal.noel = cfg.noel;
        st.natal_salvar = true;
    }
    for g in &cfg.golems {
        if !st.natal.golems.contains(g) {
            st.natal.golems.push(*g);
            st.natal_salvar = true;
        }
    }
    golems(st, ef);
}

/// Poe cada boneco de neve que falta (o que ja esta ali fica): roda ao montar e a cada 5 min,
/// porque um boneco invocado antes de o chunk terminar de carregar se perde.
fn golems(st: &State, ef: &mut Vec<Efeito>) {
    let nome = st.cfg.natal.golem_nome.replace(['"', '\\'], "");
    for [x, y, z] in &st.natal.golems {
        ef.push(Efeito::Console(format!(
            "execute in {OVERWORLD} positioned {x}.5 {y}.125 {z}.5 unless entity @e[type=minecraft:snow_golem,distance=..1.5] run summon minecraft:snow_golem ~ ~ ~ {{CustomName:\"{nome}\",NoAI:1b,PersistenceRequired:1b,Invulnerable:1b}}"
        )));
    }
    if let Some([x, y, z]) = st.natal.noel {
        let olha = st.cfg.natal.noel_olha;
        ef.push(Efeito::Console(format!(
            "execute in {OVERWORLD} positioned {x}.5 {y} {z}.5 unless entity @e[type=minecraft:villager,distance=..1.5] run summon minecraft:villager ~ ~ ~ {{CustomName:\"{NOEL}\",NoAI:1b,PersistenceRequired:1b,Invulnerable:1b,Rotation:[{olha}f,0f],VillagerData:{{type:\"minecraft:snow\",profession:\"minecraft:nitwit\",level:1}}}}"
        )));
    }
}

const NOEL: &str = "Papai Noel";

/// Tira so o que ainda e o bloco que o plugin pos (o que alguem trocou fica).
fn desmontar(st: &mut State, w: &World, ef: &mut Vec<Efeito>) {
    for (k, b) in std::mem::take(&mut st.natal.colocados) {
        let v: Vec<i32> = k.split(' ').filter_map(|n| n.parse().ok()).collect();
        let [x, y, z] = v[..] else { continue };
        // o nome vem com ou sem `minecraft:`, conforme o caminho
        if names::bare(natal::sem_estado(&bloco_em(w, [x, y, z]))) == names::bare(&b) {
            ef.push(Efeito::Console(format!("execute in {OVERWORLD} run setblock {x} {y} {z} minecraft:air")));
        }
    }
    for [x, y, z] in std::mem::take(&mut st.natal.golems) {
        // as bolas de neve que ele solta ficam no chao (somem sozinhas): apagar os itens em volta
        // levaria junto o que for de algum jogador
        ef.push(Efeito::Console(format!("execute in {OVERWORLD} positioned {x}.5 {y} {z}.5 run kill @e[type=minecraft:snow_golem,distance=..1.5]")));
    }
    if let Some([x, y, z]) = st.natal.noel.take() {
        ef.push(Efeito::Console(format!("execute in {OVERWORLD} positioned {x}.5 {y} {z}.5 run kill @e[type=minecraft:villager,distance=..1.5]")));
    }
    st.natal_salvar = true;
}

/// Um segundo de fogos sobre o spawn. Particulas e sons pela API (pelo console, cada um seria
/// uma linha no log); so o foguete, que sobe e da o rastro, e um comando.
fn fogos(st: &mut State, w: &World, ef: &mut Vec<Efeito>) {
    let [fx, fy, fz] = st.cfg.natal.fogos;
    for i in 0..3 {
        let x = f64::from(fx) + st.rng.entre(0, 24) as f64 - 12.0;
        let z = f64::from(fz) + st.rng.entre(0, 24) as f64 - 12.0;
        let y = f64::from(fy) + 20.0 + st.rng.entre(0, 10) as f64;
        let cor = st.rng.um_de(&PARTICULAS_FOGOS).copied().unwrap_or("firework");
        if i == 0 {
            ef.push(Efeito::Console(format!("execute in {OVERWORLD} run summon minecraft:firework_rocket {x} {} {z}", fy + 1)));
        }
        if let Some(p) = c::particles::particle(cor) {
            w.spawn_particle(p, (x, y, z), (0.3, 0.3, 0.3), 0.35, 150);
        }
        if let Some(p) = c::particles::particle("firework") {
            w.spawn_particle(p, (x, y, z), (0.2, 0.2, 0.2), 0.15, 60);
        }
        w.play_custom_sound("minecraft:entity.firework_rocket.large_blast", SoundCategory::Ambient, (x, y, z), 6.0, 1.0);
    }
}

fn natal_tick(st: &mut State, server: &Server, agora: u64, ef: &mut Vec<Efeito>) {
    // O show de teste vale fora da temporada tambem
    if agora < st.natal_show_ate
        && let Some(w) = c::game::world_named(server, OVERWORLD)
    {
        fogos(st, &w, ef);
    }
    if !st.cfg.natal.ligado && !st.natal.montado() {
        PRESENTE_PERDIDO.store(false, std::sync::atomic::Ordering::Relaxed);
        return;
    }
    let dia = dia_local(agora, st.cfg.fuso_horas);
    let temporada = st.cfg.natal.na_temporada(dia);
    PRESENTE_PERDIDO.store(temporada, std::sync::atomic::Ordering::Relaxed);
    let Some(w) = c::game::world_named(server, OVERWORLD) else { return };
    let aqui: Vec<Player> = online(server).into_iter().filter(|p| p.get_world().get_dimension() == OVERWORLD).collect();
    let centro = st.cfg.natal.fogos;
    // Montar e desmontar so com alguem perto do spawn ha 5 s: os chunks ja carregaram
    if !aqui.iter().any(|p| perto(p, centro, 64.0)) {
        st.natal_perto = 0;
    } else if st.natal_perto == 0 {
        st.natal_perto = agora;
    } else if agora >= st.natal_perto + 5 {
        if temporada && !st.natal_ok {
            montar(st, &w, ef);
            st.natal_ok = true;
            st.natal_golem = agora;
        } else if temporada && agora >= st.natal_golem + 300 {
            st.natal_golem = agora;
            golems(st, ef);
        } else if !temporada && st.natal.montado() {
            desmontar(st, &w, ef);
            // a proxima temporada monta de novo, mesmo sem reiniciar
            st.natal_ok = false;
            c::log_info("eventos: fim da temporada de Natal, decoracao retirada");
        }
    }
    if !temporada {
        return;
    }
    if st.natal_ok && st.natal_perto > 0 && agora >= st.natal_perto + 5 && agora % 2 == 0 {
        piscar(st, &w, ef);
    }
    ondas(st, &aqui, agora, ef);
    if st.cfg.natal.sol && agora >= st.natal_sol + 600 {
        st.natal_sol = agora;
        ef.push(Efeito::Console(format!("execute in {OVERWORLD} run weather clear 15000")));
    }
    for [x, y, z, r] in st.cfg.natal.neve.clone() {
        if aqui.iter().any(|p| perto(p, [x, y, z], 40.0))
            && let Some(neve) = c::particles::particle("snowflake")
        {
            let r = f64::from(r);
            w.spawn_particle(neve, (f64::from(x) + 0.5, f64::from(y) + 8.0, f64::from(z) + 0.5), (r, 3.0, r), 0.0, (r * r).clamp(8.0, 60.0) as i32);
        }
    }
    // Saudacao, uma vez por dia por jogador, depois de montado (senao diria 0 presentes)
    if st.natal_ok {
        let hoje = format!("{dia} ");
        st.natal.saudados.retain(|k| k.starts_with(&hoje));
        let total = presentes_colocados(st);
        for p in &aqui {
            let nome = p.get_name();
            if st.natal.saudados.insert(format!("{hoje}{nome}")) {
                let achou = st.natal.achados.get(&nome).map_or(0, BTreeSet::len);
                ef.push(Efeito::Para(nome, format!("&aBoas festas! Natal no Minevates! &7Tem &f{total} presentes &7escondidos no spawn (voce achou &f{achou}&7). &e/evento natal")));
                st.natal_salvar = true;
            }
        }
    }
    if agora == st.natal_seg {
        return;
    }
    st.natal_seg = agora;
    match natal::virada(agora, st.cfg.fuso_horas) {
        Some(natal::Virada::Contagem(n)) => ef.push(Efeito::Console(format!("title @a title {{\"text\":\"{n}\",\"color\":\"gold\",\"bold\":true}}"))),
        Some(natal::Virada::Fogos { chave, texto }) => {
            if st.natal.anunciados.insert(chave.clone()) {
                st.natal_salvar = true;
                let (titulo, cor) = if chave.starts_with("ano") { ("Feliz Ano Novo!", "gold") } else { ("Feliz Natal!", "red") };
                ef.push(Efeito::Console(format!("title @a title {{\"text\":\"{titulo}\",\"color\":\"{cor}\",\"bold\":true}}")));
                ef.push(Efeito::Todos(texto.to_owned()));
                discord(st, &sem_cor(texto));
            }
            fogos(st, &w, ef);
        }
        None => {}
    }
}

/// Troca a vela acesa com a apagada de cada par (pela API: sem linha no log). So mexe se as duas
/// ainda sao velas.
fn piscar(st: &State, w: &World, ef: &mut Vec<Efeito>) {
    let postas: Vec<[i32; 3]> = natal::pisca_posicoes(&st.cfg.natal.pisca).into_iter().filter(|p| st.natal.colocados.contains_key(&natal::chave(*p))).collect();
    for par in postas.chunks_exact(2) {
        let (a, b) = (BlockPos { x: par[0][0], y: par[0][1], z: par[0][2] }, BlockPos { x: par[1][0], y: par[1][1], z: par[1][2] });
        if w.get_block(a).name.ends_with("candle") && w.get_block(b).name.ends_with("candle") {
            let (sa, sb) = (w.get_block_state_id(a), w.get_block_state_id(b));
            ef.push(Efeito::Bloco(a, sb));
            ef.push(Efeito::Bloco(b, sa));
        }
    }
}

/// Sete ondas: nos primeiros minutos de 1/1 (ou no teste), cada entrada na agua conta uma onda.
fn ondas(st: &mut State, aqui: &[Player], agora: u64, ef: &mut Vec<Efeito>) {
    let chave = match natal::janela_ondas(agora, st.cfg.fuso_horas, st.cfg.natal.ondas_min) {
        Some(k) => k,
        None if agora < st.natal_ondas_ate => format!("teste-{}", st.natal_ondas_ate),
        None => {
            st.natal_ondas.clear();
            return;
        }
    };
    if !chave.starts_with("teste") && st.natal.anunciados.insert(chave.clone()) {
        st.natal_salvar = true;
        ef.push(Efeito::Todos(format!("&b&lPule 7 ondas! &7Entre na agua 7 vezes nos proximos {} minutos e ganhe a sorte do ano.", st.cfg.natal.ondas_min)));
    }
    for p in aqui {
        let nome = p.get_name();
        let molhado = p.as_entity().is_in_water();
        let (n, dentro) = st.natal_ondas.entry(nome.clone()).or_insert((0, false));
        let entrou = molhado && !*dentro;
        *dentro = molhado;
        if !entrou || *n >= natal::ONDAS {
            continue;
        }
        *n += 1;
        let n = *n;
        if n < natal::ONDAS {
            c::action_bar(p, &format!("&bOnda {n}/{}", natal::ONDAS));
            continue;
        }
        if !st.natal.sorte.insert(format!("{chave} {nome}")) {
            continue;
        }
        st.natal_salvar = true;
        // O item e dado com o estado solto; se nao couber, `sorte` desfaz
        ef.push(Efeito::Sorte(nome, st.cfg.natal.sorte.clone(), chave.clone()));
    }
}

/// Da o item das sete ondas; inventario cheio: a entrada na agua conta de novo.
async fn sorte(server: &Server, nome: String, item: Pedido, chave: String) {
    let Some(p) = server.get_player_by_name(&nome) else {
        with(|st| st.natal.sorte.remove(&format!("{chave} {nome}")));
        return;
    };
    if dar_nomeado(&p, &item, "&7Sete ondas na virada do Minevates").await {
        for o in online(server) {
            c::tell(&o, &format!("{P}&b{nome} &7pulou as 7 ondas e ganhou &f{}&7!", item.nome));
        }
        return;
    }
    with(|st| {
        st.natal.sorte.remove(&format!("{chave} {nome}"));
        st.natal_salvar = true;
        if let Some(e) = st.natal_ondas.get_mut(&nome) {
            e.0 = natal::ONDAS - 1;
        }
    });
    c::action_bar(&p, "&cInventario cheio: libere um espaco e entre na agua de novo.");
}

/// Da o item com nome e uma linha de descricao. Falso: inventario cheio.
async fn dar_nomeado(p: &Player, item: &Pedido, lore: &str) -> bool {
    let stack = c::game::button(&format!("minecraft:{}", item.item), &format!("&f{}", item.nome), &[lore.into()]).await;
    stack.set_count(item.quantidade.clamp(1, 64) as u8).await;
    c::game::give_stack(p, stack).await
}

/// O Papai Noel: um item por dia por jogador.
async fn noel(p: &Player) {
    let nome = p.get_name();
    let item = {
        let Some(mut g) = try_lock() else { return };
        let Some(st) = g.as_mut() else { return };
        // o clique chega mais de uma vez (por mao, e "em" + "no" aldeao): os do mesmo segundo nao contam
        let agora = c::now_secs();
        if st.natal_noel_clique.insert(nome.clone(), agora) == Some(agora) {
            return;
        }
        let hoje = format!("{} ", dia_local(agora, st.cfg.fuso_horas));
        st.natal.noel_dados.retain(|k| k.starts_with(&hoje));
        if !st.natal.noel_dados.insert(format!("{hoje}{nome}")) {
            drop(g);
            c::tell(p, &format!("&c{NOEL}: &fHo ho ho! Hoje voce ja ganhou o seu. Volte amanha!"));
            return;
        }
        st.natal_salvar = true;
        let itens = st.cfg.natal.presente_itens.clone();
        st.rng.um_de(&itens).cloned()
    };
    let Some(item) = item else { return };
    if dar_nomeado(p, &item, "&7Presente do Papai Noel").await {
        c::tell(p, &format!("&c{NOEL}: &fHo ho ho! Feliz Natal, {nome}! &7Toma: &f{} {}&7. Volte amanha!", item.quantidade, item.nome));
    } else {
        if let Some(st) = try_lock().as_mut().and_then(|g| g.as_mut()) {
            st.natal.noel_dados.retain(|k| !k.ends_with(&format!(" {nome}")));
        }
        c::action_bar(p, "&cInventario cheio: libere um espaco e fale com ele de novo.");
    }
}

/// Clique no Papai Noel (o aldeao parado no lugar dele): nada de tela de troca, so o presente.
struct OnNoel;
impl EventHandler<PlayerInteractEntityEvent> for OnNoel {
    async fn handle(&self, _server: Server, ev: EventRef<'_, PlayerInteractEntityEvent>) {
        let Ok(e) = ev.get() else { return };
        let onde = with(|st| st.natal.noel).flatten();
        let Some([x, y, z]) = onde else { return };
        let p = &e.player;
        if p.get_world().get_dimension() != OVERWORLD || !perto(p, [x, y, z], 8.0) {
            return;
        }
        let alvo = p.as_entity().get_nearby_entities(8.0, 8.0, 8.0).into_iter().find(|n| n.get_id() as i32 == e.entity_id);
        let e_ele = alvo.is_some_and(|n| {
            let (nx, ny, nz) = n.get_position();
            format!("{:?}", n.get_type()).ends_with("Villager") && (nx - f64::from(x) - 0.5).abs() < 1.5 && (nz - f64::from(z) - 0.5).abs() < 1.5 && (ny - f64::from(y)).abs() < 2.0
        });
        if e_ele {
            let _ = ev.update(|e| e.cancelled = true);
            if !matches!(e.action, EntityInteractionAction::Attack) {
                noel(p).await;
            }
        }
    }
}

fn presentes_colocados(st: &State) -> usize {
    st.cfg.natal.presentes.iter().filter(|p| st.natal.colocados.contains_key(&natal::chave(**p))).count()
}

/// O bloco e uma caixa de presente posta pelo plugin? (Mesmo se a posicao saiu da lista ao
/// recarregar: a caixa continua protegida ate sair do mapa.)
fn e_presente(pos: [i32; 3]) -> bool {
    let Some(g) = try_lock() else { return false };
    g.as_ref().is_some_and(|st| st.natal.colocados.get(&natal::chave(pos)).is_some_and(|b| b.ends_with("shulker_box")))
}

/// Clique num presente: um item por presente por jogador. Verdadeiro = era um presente.
async fn presente(server: &Server, p: &Player, pos: [i32; 3]) -> bool {
    if p.get_world().get_dimension() != OVERWORLD || !e_presente(pos) {
        return false;
    }
    let nome = p.get_name();
    // Marca antes de dar: o clique chega uma vez por mao, e o segundo nao pode dar outro presente
    let (item, total, achou) = {
        let Some(mut g) = try_lock() else { return true };
        let Some(st) = g.as_mut() else { return true };
        // caixa fora da lista atual, ou lista de itens vazia: nao abre e nao conta
        if !st.cfg.natal.presentes.contains(&pos) || st.cfg.natal.presente_itens.is_empty() {
            return true;
        }
        if !st.natal.abrir(&nome, pos) {
            drop(g);
            c::action_bar(p, "&7Voce ja abriu este presente. Procure os outros!");
            return true;
        }
        let itens = st.cfg.natal.presente_itens.clone();
        let n = st.natal.achados.get(&nome).map_or(0, BTreeSet::len);
        (st.rng.um_de(&itens).cloned(), presentes_colocados(st), n)
    };
    let Some(item) = item else { return true };
    let dado = dar_nomeado(p, &item, "&7Presente de Natal do Minevates").await;
    if let Some(st) = try_lock().as_mut().and_then(|g| g.as_mut()) {
        if !dado && let Some(s) = st.natal.achados.get_mut(&nome) {
            s.remove(&natal::chave(pos));
        }
        st.natal_salvar = true;
    }
    if !dado {
        c::action_bar(p, "&cInventario cheio: libere um espaco e abra de novo.");
        return true;
    }
    let todos = achou == total;
    c::tell(p, &format!("{P}&aPresente! &f{} {} &7({achou}/{total})", item.quantidade, item.nome));
    if todos {
        for o in online(server) {
            c::tell(&o, &format!("{P}&6{nome} &eachou todos os {total} presentes de Natal do spawn!"));
        }
    }
    true
}

fn natal_cmd(st: &mut State, server: &Server, sender: &CommandSender, w: &[String], admin: bool, ef: &mut Vec<Efeito>) -> Vec<String> {
    let sub = w.first().map(|s| s.to_lowercase());
    if !admin || sub.is_none() {
        let dia = dia_local(c::now_secs(), st.cfg.fuso_horas);
        if !st.cfg.natal.na_temporada(dia) {
            return vec!["&7A temporada de Natal nao esta rolando agora.".into()];
        }
        let total = presentes_colocados(st);
        let mut v = vec![format!("&aNatal no Minevates! &7Tem &f{total} presentes &7escondidos no spawn; cada um da um presente para cada jogador.")];
        if let Some(n) = c::sender_player(sender).map(|p| p.get_name()) {
            v.push(format!("&7Voce achou &f{}&7 de {total}.", st.natal.achados.get(&n).map_or(0, BTreeSet::len)));
        }
        for (i, (n, q)) in st.natal.placar(5).iter().enumerate() {
            v.push(format!("&e{}o &f{n} &7({q})", i + 1));
        }
        return v;
    }
    let Some(mundo) = c::game::world_named(server, OVERWORLD) else { return vec!["&cSem o mundo normal.".into()] };
    // Sem ninguem perto, os chunks do spawn podem estar descarregados: os blocos parecem ar e a
    // decoracao seria esquecida sem sair do mapa
    let centro = st.cfg.natal.fogos;
    // ha 5 s, como na montagem automatica
    let carregado = st.natal_perto > 0 && c::now_secs() >= st.natal_perto + 5 && online(server).iter().any(|p| p.get_world().get_dimension() == OVERWORLD && perto(p, centro, 64.0));
    if !carregado && matches!(sub.as_deref(), Some("montar" | "desmontar" | "marcar" | "desmarcar")) {
        return vec!["&cPrecisa de alguem a menos de 64 blocos do spawn (os chunks carregados).".into()];
    }
    match sub.as_deref() {
        Some("montar") => {
            montar(st, &mundo, ef);
            st.natal_ok = true;
            vec![format!("&aMontado: {} blocos, {} bonecos de neve.", st.natal.colocados.len(), st.natal.golems.len())]
        }
        Some("desmontar") => {
            desmontar(st, &mundo, ef);
            // Na temporada, volta a montar so com /evento natal montar
            st.natal_ok = true;
            vec!["&aDecoracao retirada.".into()]
        }
        Some("fogos") => {
            st.natal_show_ate = c::now_secs() + 10;
            vec!["&aShow de fogos de teste por 10 s.".into()]
        }
        Some("ondas") => {
            st.natal_ondas_ate = c::now_secs() + 60;
            st.natal_ondas.clear();
            vec!["&aSete ondas de teste por 60 s: entre na agua 7 vezes.".into()]
        }
        Some("marcar" | "desmarcar") => {
            let Some(p) = c::sender_player(sender) else { return vec!["&cUse dentro do jogo.".into()] };
            let (x, y, z) = p.get_position();
            let aqui = [x.floor() as i32, y.floor() as i32, z.floor() as i32];
            let n = &mut st.cfg.natal;
            let msg = if sub.as_deref() == Some("desmarcar") {
                let longe = |q: &[i32; 3]| (q[0] - aqui[0]).abs() > 3 || (q[2] - aqui[2]).abs() > 3 || (q[1] - aqui[1]).abs() > 3;
                let antes = n.arvores.len() + n.presentes.len() + n.neve.len() + n.golems.len() + usize::from(n.noel.is_some());
                n.noel = n.noel.filter(|q| longe(q));
                n.arvores.retain(|q| longe(q));
                n.presentes.retain(|q| longe(q));
                n.golems.retain(|q| longe(q));
                n.neve.retain(|q| longe(&[q[0], q[1], q[2]]));
                let tirados = antes - (n.arvores.len() + n.presentes.len() + n.neve.len() + n.golems.len() + usize::from(n.noel.is_some()));
                format!("&a{tirados} ponto(s) tirado(s) daqui (ate 3 blocos).")
            } else {
                match w.get(1).map(|s| s.to_lowercase()).as_deref() {
                    Some("arvore") => n.arvores.push(aqui),
                    Some("presente") => n.presentes.push(aqui),
                    Some("golem") => n.golems.push(aqui),
                    Some("noel") => {
                        n.noel = Some(aqui);
                        // olha de volta para quem marcou
                        n.noel_olha = (p.get_yaw() + 180.0).rem_euclid(360.0);
                    }
                    Some("fogos") => n.fogos = aqui,
                    Some("neve") => n.neve.push([aqui[0], aqui[1], aqui[2], w.get(2).and_then(|r| r.parse().ok()).unwrap_or(4).clamp(1, 8)]),
                    _ => return vec!["&e/evento natal marcar <arvore|presente|golem|noel|neve [raio]|fogos> &7- no lugar onde voce esta".into()],
                }
                format!("&aMarcado em {} {} {}.", aqui[0], aqui[1], aqui[2])
            };
            c::save_config("config.toml", &st.cfg);
            // Desmonta tudo e monta de novo com a lista nova
            desmontar(st, &mundo, ef);
            st.natal_ok = false;
            vec![msg]
        }
        Some("mapa") => {
            let r: i32 = w.get(1).and_then(|s| s.parse().ok()).unwrap_or(40).clamp(5, 100);
            let [cx, _, cz] = st.cfg.natal.fogos;
            let mut txt = String::new();
            for x in cx - r..=cx + r {
                for z in cz - r..=cz + r {
                    let topo = mundo.get_top_block_y(x, z);
                    let b = bloco_em(&mundo, [x, topo, z]);
                    let (y, b) = if e_ar(&b) { (topo - 1, bloco_em(&mundo, [x, topo - 1, z])) } else { (topo, b) };
                    txt.push_str(&format!("{x} {z} {y} {}\n", b.trim_start_matches("minecraft:")));
                }
            }
            let _ = std::fs::write(c::data_path("natal-mapa.txt"), txt);
            vec![format!("&aMapa do topo ({}x{}) em plugins/data/eventos/natal-mapa.txt", 2 * r + 1, 2 * r + 1)]
        }
        _ => vec!["&e/evento natal montar|desmontar|fogos|ondas|mapa [raio] &7e &e/evento natal marcar|desmarcar ...".into()],
    }
}

register_plugin!(Eventos);
