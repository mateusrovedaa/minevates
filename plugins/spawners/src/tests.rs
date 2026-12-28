use crate::book::{Active, Book, Break, Event, Issued, Leaving, Notice, Pending, Pos, REST, Refusal, SETUP_TRIES, Setup, Step, clock, piston_moves, setup};
use crate::disk;
use crate::defs::{AGAIN, BACK, Config, Mob, Pace, TIMES, clan_id, configured, merge_command, needs};

fn known(_: &str) -> bool {
    true
}

// ---- config ---------------------------------------------------------------------------------

#[test]
fn precos_da_tabela() {
    let cfg = Config::catalog();
    assert_eq!(cfg.price("zombie", 15), Some(500.0));
    assert_eq!(cfg.price("enderman", 30), Some(1900.0));
    assert_eq!(cfg.price("creeper", 45), Some(4725.0));
    assert_eq!(cfg.price("iron_golem", 15), Some(2500.0));
    assert_eq!(cfg.price("shulker", 60), Some(13600.0));
    assert_eq!(cfg.price("zombie", 20), None);
    assert_eq!(cfg.price("wither", 15), None);
    assert_eq!(cfg.mobs.len(), 21);
    assert_eq!(cfg.mob("evoker").map(|(_, c)| c.kills), Some(10));
}

#[test]
fn ritmo_do_mob_vence_o_da_classe() {
    let cfg = Config::catalog();
    assert_eq!(cfg.pace("zombie"), Some(Pace { min_seconds: 10, max_seconds: 40, count: 4 }));
    assert_eq!(cfg.pace("shulker"), Some(Pace { min_seconds: 30, max_seconds: 60, count: 1 }));
    assert_eq!(cfg.pace("evoker"), Some(Pace { min_seconds: 120, max_seconds: 240, count: 1 }));
}

#[test]
fn comando_do_bloco() {
    let cmd = merge_command("minecraft:the_nether", (1, -2, 3), "blaze", Pace { min_seconds: 30, max_seconds: 60, count: 1 });
    assert!(cmd.starts_with("execute in minecraft:the_nether run data merge block 1 -2 3 {"), "{cmd}");
    for part in ["id:\"minecraft:blaze\"", "MinSpawnDelay:600s", "MaxSpawnDelay:1200s", "SpawnCount:1s"] {
        assert!(cmd.contains(part), "{part} em {cmd}");
    }
}

#[test]
fn config_ruim_so_perde_o_que_esta_ruim() {
    let mut cfg = Config::catalog();
    let mob = |id: &str, class: &str, pace| Mob { id: id.into(), name: id.into(), class: class.into(), pace };
    cfg.mobs.push(mob("dragao_rosa", "comum", None));
    cfg.mobs.push(mob("bat", "inexistente", None));
    cfg.mobs.push(mob("zombie", "raro", None)); // repetido
    cfg.mobs.push(mob("squid", "comum", Some(Pace { min_seconds: 50, max_seconds: 10, count: 1 })));
    cfg.mobs.push(mob("cod", "comum", Some(Pace { min_seconds: 0, max_seconds: 10, count: 1 })));
    cfg.mobs.push(mob("salmon", "comum", Some(Pace { min_seconds: 10, max_seconds: 5000, count: 1 })));
    cfg.classes.get_mut("raro").unwrap().prices[2] = -1.0;
    cfg.classes.get_mut("epico").unwrap().prices[0] = f64::NAN;
    let (cfg, notes) = cfg.checked(&|id| id != "dragao_rosa");
    assert_eq!(cfg.price("zombie", 15), Some(500.0));
    for gone in ["dragao_rosa", "bat", "squid", "cod", "salmon", "enderman", "creeper"] {
        assert!(cfg.mob(gone).is_none(), "{gone}");
    }
    assert!(cfg.mob("shulker").is_some());
    assert!(notes.len() >= 8, "{notes:?}");
}

#[test]
fn chefes_nunca_sao_vendidos() {
    let mut cfg = Config::catalog();
    for id in ["wither", "ender_dragon", "warden", "elder_guardian"] {
        cfg.mobs.push(Mob { id: id.into(), name: id.into(), class: "comum".into(), pace: None });
    }
    let (cfg, notes) = cfg.checked(&known);
    assert_eq!((cfg.mobs.len(), notes.len()), (21, 4));
}

#[test]
fn arquivo_do_servidor_e_igual_ao_padrao() {
    let file: Config = toml::from_str(include_str!("../../../server/plugins/data/spawners/config.toml")).unwrap();
    assert_eq!(file, Config::default());
    let (checked, notes) = file.checked(&known);
    assert_eq!((checked, notes), (Config::default(), vec![]));
    // chaves que faltam ficam com o padrão
    let part: Config = toml::from_str("max-per-player = 2").unwrap();
    assert_eq!(part, Config { max_per_player: 2, ..Config::default() });
}

// ---- livro ----------------------------------------------------------------------------------

const DIM: &str = "minecraft:overworld";

fn issue(b: &mut Book, code: &str, owner: &str) {
    b.issued.insert(code.into(), Issued { owner: owner.into(), mob: "zombie".into(), minutes: 15 });
}

fn active(owner: &str, clan: Option<&str>, x: i32, left: u32) -> Active {
    Active { owner: owner.into(), owner_name: owner.into(), clan: clan.map(Into::into), mob: "zombie".into(), dim: DIM.into(), pos: (x, 64, 0), left, warned: false, notice: Notice::default() }
}

fn refusal(b: &Book, code: &str, owner: &str, clan: Option<&str>, x: i32) -> Option<Refusal> {
    b.can_place(code, owner, clan, DIM, (x, 64, 0), &Config::catalog()).err()
}

#[test]
fn item_serve_uma_vez_e_so_para_o_dono() {
    let mut b = Book::default();
    issue(&mut b, "c1", "ana");
    assert_eq!(refusal(&b, "c1", "bia", None, 0), Some(Refusal::NotOwner));
    assert_eq!(refusal(&b, "xx", "ana", None, 0), Some(Refusal::UnknownCode));
    assert_eq!(refusal(&b, "c1", "ana", None, 0), None);
    b.activate("c1", active("ana", None, 0, 900));
    b.active.clear();
    assert_eq!(refusal(&b, "c1", "ana", None, 5), Some(Refusal::UnknownCode), "a cópia do item não vale");
}

#[test]
fn limites_por_jogador_e_por_clan() {
    let mut b = Book::default();
    for who in ["ana", "bia", "caio", "duda"] {
        issue(&mut b, who, who);
    }
    issue(&mut b, "ana2", "ana");
    b.activate("ana", active("ana", Some("Lobos"), 0, 900));
    assert_eq!(refusal(&b, "ana2", "ana", Some("Lobos"), 9), Some(Refusal::PlayerLimit));
    b.activate("bia", active("bia", Some("Lobos"), 1, 900));
    assert_eq!(refusal(&b, "caio", "caio", Some("Lobos"), 9), None);
    b.activate("caio", active("caio", Some("Lobos"), 2, 900));
    assert_eq!(refusal(&b, "duda", "duda", Some("Lobos"), 9), Some(Refusal::ClanLimit));
    assert_eq!(refusal(&b, "duda", "duda", None, 9), None);
    assert_eq!(refusal(&b, "duda", "duda", Some("Ursos"), 9), None);
    assert_eq!(refusal(&b, "duda", "duda", None, 1), Some(Refusal::Occupied));
}

#[test]
fn tempo_avisa_uma_vez_e_termina() {
    let mut b = Book { active: vec![active("ana", None, 0, 61)], ..Book::default() };
    assert_eq!(b.tick(1), vec![Event::Minute(0)]);
    assert_eq!(b.tick(1), vec![]);
    assert_eq!(b.active[0].left, 59);
    b.active[0].left = 1;
    let events = b.tick(5);
    assert!(matches!(&events[..], [Event::Ended(a)] if a.owner == "ana" && a.left == 0), "{events:?}");
    assert!(b.active.is_empty());
    assert_eq!(b.removing.len(), 1, "fica para remover até o bloco sair");
    assert_eq!(refusal(&b, "x", "ana", None, 0), Some(Refusal::UnknownCode));
}

#[test]
fn indices_do_aviso_valem_depois_da_remocao() {
    let mut b = Book { active: vec![active("ana", None, 0, 1), active("bia", None, 1, 61)], ..Book::default() };
    for e in b.tick(1) {
        if let Event::Minute(i) = e {
            assert_eq!(b.active[i].owner, "bia");
        }
    }
}

#[test]
fn lugar_com_remocao_pendente_esta_ocupado() {
    let mut b = Book { removing: vec![Leaving { dim: DIM.into(), pos: (0, 64, 0), gone: 0 }], ..Book::default() };
    issue(&mut b, "c1", "bia");
    assert_eq!(refusal(&b, "c1", "bia", None, 0), Some(Refusal::Occupied));
    // o bloco saiu: o lugar está livre, e usar o lugar encerra a vigia
    b.removing[0].gone = 1;
    assert_eq!(refusal(&b, "c1", "bia", None, 0), None);
    b.activate("c1", active("bia", None, 0, 900));
    assert!(b.removing.is_empty());
}

#[test]
fn vigia_do_lugar_dura_15_minutos_depois_que_o_bloco_sai() {
    let leaving = |x, gone| Leaving { dim: DIM.into(), pos: (x, 64, 0), gone };
    let mut b = Book { removing: vec![leaving(0, 0), leaving(1, 1), leaving(2, 890)], ..Book::default() };
    b.tick(10);
    assert_eq!(b.removing, vec![leaving(0, 0), leaving(1, 11)]);
}

#[test]
fn encerrar_tira_os_do_dono() {
    let mut b = Book { active: vec![active("ana", None, 0, 9), active("bia", None, 1, 9)], ..Book::default() };
    assert_eq!((b.end("ana"), b.end("ana")), (1, 0));
    assert_eq!((b.active.len(), b.removing.len()), (1, 1));
}

#[test]
fn menu_tem_uma_linha_por_classe() {
    let cfg = Config::catalog();
    let at = |id: &str| cfg.layout().into_iter().find(|(_, i)| cfg.mobs[*i].id == id).map(|(slot, _)| slot);
    assert_eq!((at("zombie"), at("chicken"), at("enderman"), at("shulker")), (Some(0), Some(5), Some(9), Some(36)));
    assert_eq!(cfg.layout().len(), 21);
    // muitos mobs: passa para a linha seguinte e nunca invade a última linha da janela
    let mut many = Config::catalog();
    many.mobs = (0..60).map(|i| Mob { id: format!("m{i}"), name: String::new(), class: "comum".into(), pace: None }).collect();
    let slots: Vec<u32> = many.layout().into_iter().map(|(s, _)| s).collect();
    assert_eq!(slots, (0..45).collect::<Vec<u32>>());
}

#[test]
fn estado_sobrevive_ao_arquivo() {
    let mut b = Book { active: vec![active("ana", Some("Lobos"), 0, 777)], removing: vec![Leaving { dim: DIM.into(), pos: (1, 64, 0), gone: 3 }], ..Book::default() };
    issue(&mut b, "c1", "ana");
    let again: Book = serde_json::from_str(&serde_json::to_string(&b).unwrap()).unwrap();
    assert_eq!(again, b);
    assert_eq!(again.active[0].left, 777);
}

#[test]
fn quebra_pede_confirmacao_sem_valer_segurar_o_botao() {
    let mut b = Book { active: vec![active("ana", None, 0, 900)], ..Book::default() };
    let at = (0, 64, 0);
    assert_eq!(b.try_break(DIM, (9, 64, 0), "ana", None, 100), Break::NotOurs);
    assert_eq!(b.try_break("minecraft:the_end", at, "ana", None, 100), Break::NotOurs);
    assert_eq!(b.try_break(DIM, at, "bia", Some(95), 100), Break::NotOwner);
    assert_eq!(b.try_break(DIM, at, "ana", None, 100), Break::Confirm);
    // o jogo continua cavando com o botão apertado: só vale depois de uma pausa
    assert_eq!(b.try_break(DIM, at, "ana", Some(100), 101), Break::Confirm);
    assert_eq!(b.try_break(DIM, at, "ana", Some(100), 103), Break::Confirm);
    assert_eq!(b.try_break(DIM, at, "ana", Some(100), 104), Break::Yes);
    assert_eq!(b.try_break(DIM, at, "ana", Some(100), 115), Break::Yes);
    assert_eq!(b.try_break(DIM, at, "ana", Some(100), 116), Break::Confirm);
    // encerrado, o bloco ainda fica um instante: quebrar daria XP
    b.end_at(DIM, at);
    assert_eq!(b.try_break(DIM, at, "ana", None, 116), Break::Leaving);
    b.removing[0].gone = 1;
    assert_eq!(b.try_break(DIM, at, "ana", None, 116), Break::NotOurs);
}

#[test]
fn relogio() {
    assert_eq!((clock(845), clock(3600), clock(5)), ("14:05".into(), "60:00".into(), "0:05".into()));
}

#[test]
fn encerrar_um_lugar_so_tira_aquele() {
    let mut b = Book { active: vec![active("ana", None, 0, 9), active("ana", None, 1, 9)], ..Book::default() };
    b.end_at(DIM, (0, 64, 0));
    b.end_at(DIM, (7, 64, 0));
    assert_eq!(b.active, vec![active("ana", None, 1, 9)]);
    assert_eq!(b.removing, vec![Leaving { dim: DIM.into(), pos: (0, 64, 0), gone: 0 }]);
}

#[test]
fn menu_diz_o_que_o_mob_precisa() {
    assert!(needs("cow").unwrap().contains("luz"));
    assert!(needs("guardian").unwrap().contains("água"));
    for dark in ["zombie", "skeleton", "spider", "enderman", "creeper", "witch", "drowned", "evoker", "wither_skeleton"] {
        assert!(needs(dark).unwrap().contains("escuro"), "{dark}");
    }
    assert_eq!(needs("shulker"), None);
}

#[test]
fn ids_dos_abates_sao_os_do_jogo() {
    use pumpkin_data::entity::EntityType;
    for mob in Config::catalog().mobs {
        assert!(crate::ids::of(&mob.id).is_some(), "{}", mob.id);
    }
    let mut seen = 0;
    for id in 0..400u16 {
        let Some(kind) = EntityType::from_raw(id) else { continue };
        if let Some(ours) = crate::ids::of(kind.resource_name) {
            assert_eq!(ours, i32::from(id), "{}", kind.resource_name);
            seen += 1;
        }
    }
    assert!(seen > 80, "{seen}");
    assert_eq!(crate::ids::of("dragao_rosa"), None);
}

// ---- revisão final ----------------------------------------------------------------------------

#[test]
fn depois_de_religar_todo_lugar_e_conferido_de_novo() {
    let leaving = |gone| Leaving { dim: DIM.into(), pos: (0, 64, 0), gone };
    let mut b = Book { removing: vec![leaving(500)], ..Book::default() };
    b.restarted();
    b.tick(5000);
    assert_eq!(b.removing, vec![leaving(0)], "fica até o chunk carregar, por mais que demore");
}

#[test]
fn limite_do_clan_usa_o_clan_de_agora() {
    let mut b = Book::default();
    issue(&mut b, "duda", "duda");
    b.active = vec![active("ana", None, 0, 900), active("bia", Some("Ursos"), 1, 900), active("caio", Some("Lobos"), 2, 900)];
    assert_eq!(refusal(&b, "duda", "duda", Some("Lobos"), 9), None);
    b.reclan(&|_| Some("Lobos".into()));
    assert_eq!(refusal(&b, "duda", "duda", Some("Lobos"), 9), Some(Refusal::ClanLimit));
}

#[test]
fn mob_fora_da_config_fica_lento_e_nao_rapido() {
    let mut cfg = Config::catalog();
    assert_eq!(cfg.active_pace("zombie"), cfg.pace("zombie").unwrap());
    cfg.mobs.retain(|m| m.id != "evoker");
    assert_eq!(cfg.active_pace("evoker"), Pace { min_seconds: 120, max_seconds: 240, count: 1 });
}

#[test]
fn erro_de_tipo_na_config_so_perde_a_entrada() {
    let text = include_str!("../../../server/plugins/data/spawners/config.toml");
    let (same, notes) = Config::read(text).unwrap();
    assert_eq!((same, notes), (Config::default(), vec![]));
    let broken = text.replace("enabled = true", "enabled = false").replace("max-per-clan = 3", "max-per-clan = -3").replace("kills = 40", "kills = -5").replace("name = \"Vaca\"\n", "").replace("name = \"Vaca\"\r\n", "");
    let (cfg, notes) = Config::read(&broken).unwrap();
    assert!(!cfg.enabled);
    assert_eq!(cfg.max_per_clan, 3);
    assert!(!cfg.classes.contains_key("raro") && cfg.classes.contains_key("comum"));
    assert!(cfg.mob("cow").is_none() && cfg.mobs.iter().any(|m| m.id == "witch"));
    assert_eq!(notes.len(), 3, "{notes:?}");
    assert!(!Config::read("enabled = \"false\"").unwrap().0.enabled, "na dúvida, desligado");
    assert!(Config::read("enabled = = 1").is_err());
}

#[test]
fn pistao_que_moveria_um_spawner() {
    let east = (1, 0, 0);
    // fila de blocos a partir do pistão em x=0; `S` é slime e ` ` é ar
    // a fila começa na frente do pistão; `spot` é sempre um bloco
    let hits = |row: &str, push, spot: Pos| {
        let row: Vec<char> = row.chars().collect();
        let at = |p: Pos| if p == spot { '#' } else if p.1 == 0 && p.2 == 0 && p.0 >= 1 { row.get(p.0 as usize - 1).copied().unwrap_or(' ') } else { ' ' };
        piston_moves((0, 0, 0), east, push, spot, &|p| at(p) == ' ', &|p| at(p) == 'S')
    };
    assert!(hits("#", true, (1, 0, 0)));
    assert!(hits("###", true, (3, 0, 0)));
    assert!(!hits("# #", true, (3, 0, 0)), "o ar no meio para o empurrão");
    assert!(!hits("#", true, (-1, 0, 0)));
    assert!(!hits("#", true, (1, 1, 0)));
    assert!(hits("#S", true, (2, 1, 0)), "slime leva os vizinhos");
    assert!(hits("#S##", true, (4, 0, 0)));
    assert!(!hits("#S", true, (40, 1, 0)));
    for apart in [(2, 2, 0), (-1, 0, 0), (4, 0, 0), (1, 1, 0), (5, 3, 5)] {
        assert!(!hits("#S", true, apart), "slime sem ligação com o spawner: {apart:?}");
    }
    assert!(!hits("# S", true, (3, 1, 0)), "o slime depois do ar não se move");
    // ao recolher, o primeiro lugar é a cabeça do pistão, e só o segundo é puxado
    assert!(hits("H#", false, (2, 0, 0)));
    assert!(!hits("H##", false, (3, 0, 0)));
    assert!(hits("HS#", false, (3, 0, 0)));
    assert!(!hits("H S", false, (3, 1, 0)));
}

#[test]
fn os_botoes_nunca_ficam_no_lugar_de_um_mob() {
    // um mob no lugar de um botão da tela seguinte viraria compra num clique repetido
    let mut cfg = Config::catalog();
    let mob = cfg.mobs[0].clone();
    cfg.mobs.extend(std::iter::repeat_n(mob, 60));
    let taken: Vec<u32> = cfg.layout().into_iter().map(|(slot, _)| slot).collect();
    assert_eq!(taken.len(), 45, "lista cheia");
    for slot in TIMES.into_iter().chain([BACK, AGAIN]) {
        assert!(!taken.contains(&slot) && slot < 54, "{slot}");
    }
    assert!(!TIMES.contains(&BACK) && !TIMES.contains(&AGAIN));
}

#[test]
fn clan_e_a_tag_sem_a_estrela_do_campeao() {
    assert_eq!(clan_id("MVT"), "MVT");
    assert_eq!(clan_id("MVT&6★"), "MVT");
}

/// NBT de um spawner como o servidor escreve: tipo, tamanho do nome, nome e valor, em big-endian.
fn spawner_nbt(mob: &str, min: i16, max: i16, count: i16) -> Vec<u8> {
    let text = |t: &str| [&(t.len() as u16).to_be_bytes()[..], t.as_bytes()].concat();
    let tag = |kind: u8, name: &str, value: &[u8]| [&[kind][..], &text(name), value].concat();
    let id = tag(8, "id", &text(&format!("minecraft:{mob}")));
    [
        vec![10],
        tag(8, "id", &text("minecraft:mob_spawner")),
        tag(2, "MinSpawnDelay", &min.to_be_bytes()),
        tag(2, "MaxSpawnDelay", &max.to_be_bytes()),
        tag(2, "SpawnCount", &count.to_be_bytes()),
        tag(10, "SpawnData", &tag(10, "entity", &id)),
        vec![0, 0, 0],
    ]
    .concat()
}

#[test]
fn confere_o_mob_e_o_ritmo_exatos_do_bloco() {
    let pace = Pace { min_seconds: 10, max_seconds: 40, count: 4 };
    let right = spawner_nbt("zombie", 200, 800, 4);
    assert!(configured(&right, "zombie", pace));
    assert!(!configured(&spawner_nbt("zombie_villager", 200, 800, 4), "zombie", pace));
    assert!(!configured(&right, "zombie_villager", pace));
    assert!(!configured(&right, "zomb", pace));
    assert!(!configured(&spawner_nbt("mob_spawner", 200, 800, 4), "zombie", pace));
    for other in [(201, 800, 4), (200, 801, 4), (200, 800, 1)] {
        assert!(!configured(&spawner_nbt("zombie", other.0, other.1, other.2), "zombie", pace), "{other:?}");
    }
    assert!(!configured(&[], "zombie", pace));
}

#[test]
fn configuracao_do_bloco_se_repete_ate_dar_certo() {
    let go = |state, there, right| setup(state, there, &|| right);
    assert_eq!(go(None, true, true), Setup::Send(1), "manda pelo menos uma vez");
    assert_eq!(go(Some(Setup::Send(1)), true, true), Setup::Done);
    assert_eq!(go(Some(Setup::Send(1)), true, false), Setup::Send(2));
    assert_eq!(go(Some(Setup::Send(SETUP_TRIES)), true, true), Setup::Done);
    assert_eq!(go(Some(Setup::Done), true, false), Setup::Done, "pronto, não lê mais o bloco");
    assert_eq!(go(Some(Setup::Done), false, false), Setup::Send(1), "uma explosão levou o bloco");
}

#[test]
fn bloco_que_nunca_volta_nao_repete_sem_fim() {
    for there in [false, true] {
        let (mut state, mut sent, mut failures) = (None, 0, 0);
        for _ in 0..600 {
            let next = setup(state, there, &|| false);
            sent += u32::from(matches!(next, Setup::Send(_)));
            failures += u32::from(next == Setup::Rest(0));
            state = Some(next);
        }
        assert!(sent <= u32::from(SETUP_TRIES) + 10, "depois da falha, uma tentativa por minuto: {sent}");
        assert!(failures >= 1);
    }
    // e, se o problema passar, o spawner liga
    assert_eq!(setup(Some(Setup::Rest(REST)), false, &|| false), Setup::Send(SETUP_TRIES));
    assert_eq!(setup(Some(Setup::Rest(3)), true, &|| true), Setup::Done);
}

#[test]
fn falha_vai_para_o_log_uma_vez() {
    let mut n = Notice::default();
    assert!(!n.step(Setup::Send(SETUP_TRIES)));
    assert!(n.step(Setup::Rest(0)));
    for s in (1..=REST).map(Setup::Rest).chain([Setup::Send(SETUP_TRIES), Setup::Rest(0)]) {
        assert!(!n.step(s), "{s:?}");
    }
    n.step(Setup::Done);
    assert!(n.deliver(true), "quem passou por uma falha sabe quando liga");
    assert!(n.step(Setup::Rest(0)), "uma falha nova");
}

#[test]
fn so_o_spawner_novo_avisa_que_ligou() {
    let mut old = Notice::default();
    old.step(Setup::Done);
    assert!(!old.deliver(true), "ao religar o servidor, silêncio");
    let mut fresh = Notice::fresh();
    fresh.step(Setup::Send(1));
    assert!(!fresh.deliver(true));
    fresh.step(Setup::Done);
    fresh.step(Setup::Done);
    assert_eq!((fresh.deliver(false), fresh.deliver(true), fresh.deliver(true)), (false, true, false));
}

#[test]
fn nao_diz_que_ligou_se_parou_antes_de_avisar() {
    let stops: [fn(&mut Notice); 3] = [Notice::stopped, |n| assert!(!n.step(Setup::Send(1))), |n| assert!(n.step(Setup::Rest(0)))];
    for stop in stops {
        let mut n = Notice::fresh();
        n.step(Setup::Done);
        stop(&mut n);
        assert!(!n.deliver(true));
        n.step(Setup::Done);
        assert!(n.deliver(true), "voltou a funcionar");
    }
    // quem já foi avisado não ouve de novo a cada explosão
    let mut told = Notice::fresh();
    told.step(Setup::Done);
    assert!(told.deliver(true));
    told.step(Setup::Send(1));
    told.step(Setup::Done);
    assert!(!told.deliver(true));
}

#[test]
fn falha_espera_o_dono_mesmo_depois_do_fim() {
    let failed = || {
        let mut b = Book { active: vec![active("ana", None, 0, 9), active("bia", None, 1, 900)], ..Book::default() };
        let (ana, bia) = (b.active[0].clone(), b.active[1].clone());
        b.fail(&ana);
        b.fail(&ana);
        b.fail(&bia);
        assert_eq!(b.failures.len(), 2, "uma por spawner");
        b
    };
    let told = |b: &mut Book, who: &str| b.tell_failures(&|o| o == who).into_iter().map(|f| (f.owner, f.ended)).collect::<Vec<_>>();
    // ainda ativo
    assert_eq!(told(&mut failed(), "ana"), [("ana".to_owned(), false)]);
    // acabou com o dono fora, e o servidor ainda reiniciou
    let mut b = failed();
    b.tick(10);
    let mut b: Book = serde_json::from_str(&serde_json::to_string(&b).unwrap()).unwrap();
    b.restarted();
    assert_eq!(told(&mut b, "caio"), []);
    assert_eq!(told(&mut b, "ana"), [("ana".to_owned(), true)]);
    assert_eq!(told(&mut b, "ana"), [], "uma vez só");
    assert_eq!(b.failures.len(), 1, "a da Bia continua");
    // voltou a funcionar antes de o dono saber
    assert!(b.recovered(DIM, (1, 64, 0)) && !b.recovered(DIM, (1, 64, 0)));
    assert!(b.failures.is_empty());
    // o spawner seguinte no mesmo lugar não apaga a falha do que já acabou
    let mut b = failed();
    b.end("ana");
    assert!(!b.recovered(DIM, (0, 64, 0)));
    assert_eq!(told(&mut b, "ana"), [("ana".to_owned(), true)]);
}

/// O que sobra do estado depois de um reinício.
fn reboot(b: &Book) -> Book {
    let mut b: Book = serde_json::from_str(&serde_json::to_string(b).unwrap()).unwrap();
    b.restarted();
    b
}

#[test]
fn avisos_atravessam_um_reinicio() {
    let spot = (0, 64, 0);
    let everyone = |_: &str| true;
    let failing = || {
        let mut b = Book { active: vec![active("ana", None, 0, 900)], ..Book::default() };
        assert_eq!(b.step(DIM, spot, Setup::Rest(0)), Step { failed: true, changed: true });
        b
    };
    // a Ana soube da falha, antes ou depois do reinício; quando o spawner volta, ela sabe também
    for told_before in [true, false] {
        let mut b = failing();
        if told_before {
            assert_eq!(b.tell_failures(&everyone).len(), 1);
        }
        let mut b = reboot(&b);
        assert_eq!(b.tell_failures(&everyone).len(), usize::from(!told_before));
        // a mesma falha continua: nem log nem aviso de novo
        b.step(DIM, spot, Setup::Send(1));
        assert_eq!(b.step(DIM, spot, Setup::Rest(0)), Step { failed: false, changed: false });
        assert!(b.tell_failures(&everyone).is_empty());
        assert!(b.step(DIM, spot, Setup::Done).changed);
        // e mais um reinício antes de ela entrar
        let mut b = reboot(&b);
        assert!(b.tell_works(&|_| false).is_empty());
        assert_eq!(b.tell_works(&everyone).len(), 1);
        assert!(reboot(&b).tell_works(&everyone).is_empty(), "uma vez só");
    }
    // voltou antes de ela saber da falha: só a notícia mais nova
    let mut b = reboot(&failing());
    b.step(DIM, spot, Setup::Done);
    assert!(b.tell_failures(&everyone).is_empty());
    assert_eq!(b.tell_works(&everyone).len(), 1);
    // colocou, e o servidor caiu antes do aviso
    let mut b = Book { active: vec![Active { notice: Notice::fresh(), ..active("ana", None, 0, 900) }], ..Book::default() };
    b = reboot(&b);
    b.step(DIM, spot, Setup::Done);
    assert_eq!(b.tell_works(&everyone).len(), 1);
    // funcionando, nada muda: não grava à toa
    assert_eq!(b.step(DIM, spot, Setup::Done), Step::default());
    assert_eq!(b.step(DIM, (9, 9, 9), Setup::Done), Step::default());
}

// ---- dinheiro e arquivo -------------------------------------------------------------------------

#[test]
fn compra_interrompida_e_decidida_uma_a_uma() {
    let pending = |code: &str| Pending { code: code.into(), item: Issued { owner: "ana".into(), mob: "zombie".into(), minutes: 15 }, player: "Ana".into(), before: 800.0, price: 500.0 };
    let mut b = Book { pending: vec![pending("c1"), pending("c2"), pending("c3")], ..Book::default() };
    b.restarted();
    b.tick(5000);
    assert_eq!((b.pending.len(), b.issued.len()), (3, 0), "o saldo não prova nada: espera a administração");
    assert!(b.judge("C1", true) && b.judge("c2", false) && !b.judge("c1", true) && !b.judge("Ana", true));
    assert_eq!(b.issued.keys().collect::<Vec<_>>(), ["c1"]);
    assert_eq!(b.pending, vec![pending("c3")]);
}

#[test]
fn uso_do_item_vale_antes_de_o_bloco_aparecer_e_pode_ser_desfeito() {
    let mut b = Book::default();
    issue(&mut b, "c1", "ana");
    let item = b.issued["c1"].clone();
    b.activate("c1", active("ana", None, 0, 900));
    assert!(b.issued.is_empty() && b.active.len() == 1);
    b.undo("c1", item.clone(), DIM, (0, 64, 0));
    assert_eq!((b.issued.get("c1"), b.active.len(), b.removing.len()), (Some(&item), 0, 0));
}

#[test]
fn arquivo_corrompido_volta_pela_copia() {
    let dir = std::env::temp_dir().join(format!("spawners-teste-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let path = dir.join("spawners.json");
    assert_eq!(disk::load(&path), Ok(Book::default()), "primeira vez");
    let mut b = Book::default();
    issue(&mut b, "c1", "ana");
    assert!(disk::save(&path, &b));
    assert_eq!(disk::load(&path), Ok(b.clone()));
    for broken in ["", "{\"issued\": {", "{}", "{\"issued\": {}}", "{\"issued\": {}, \"active\": [], \"removing\": []}"] {
        std::fs::write(&path, broken).unwrap();
        assert_eq!(disk::load(&path), Ok(b.clone()));
    }
    std::fs::remove_file(&path).unwrap();
    assert_eq!(disk::load(&path), Ok(b.clone()), "sem o principal");
    // os dois ruins: não começa do zero por cima dos itens pagos
    std::fs::write(&path, "x").unwrap();
    std::fs::write(dir.join("spawners.copia.json"), "x").unwrap();
    assert!(disk::load(&path).is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "x");
    std::fs::remove_dir_all(&dir).unwrap();
    std::fs::write(&dir, "").unwrap();
    assert!(!disk::save(&path, &b), "a pasta não existe e não dá para criar");
    std::fs::remove_file(&dir).unwrap();
}

#[test]
fn gravacao_recusada_nao_fica_na_copia() {
    let dir = std::env::temp_dir().join(format!("spawners-parcial-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let path = dir.join("spawners.json");
    let mut confirmed = Book::default();
    issue(&mut confirmed, "c1", "ana");
    assert!(disk::save(&path, &confirmed));
    // o principal não pode ser trocado nem lido; a cópia, sim
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir_all(path.join("x")).unwrap();
    let mut refused = confirmed.clone();
    refused.activate("c1", active("ana", None, 0, 900));
    assert!(!disk::save(&path, &refused));
    assert_eq!(disk::load(&path), Ok(confirmed));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn mudanca_que_nao_grava_e_desfeita() {
    let mut b = Book { active: vec![active("ana", None, 0, 9)], ..Book::default() };
    let before = b.clone();
    assert_eq!(b.try_change(|_| false, |b| b.end("ana")), None);
    assert_eq!(b, before);
    assert_eq!(b.try_change(|saved| saved.active.is_empty(), |b| b.end("ana")), Some(1), "grava o estado já mudado");
    assert_eq!((b.active.len(), b.removing.len()), (0, 1));
}

#[cfg(unix)]
#[test]
fn copia_que_nao_da_para_ler_nao_e_trocada_nem_apagada() {
    use std::os::unix::fs::PermissionsExt;
    let dir = std::env::temp_dir().join(format!("spawners-ilegivel-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (path, copy) = (dir.join("spawners.json"), dir.join("spawners.copia.json"));
    let mut confirmed = Book::default();
    issue(&mut confirmed, "c1", "ana");
    assert!(disk::save(&path, &confirmed));
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir_all(path.join("x")).unwrap(); // o principal não pode ser trocado
    std::fs::set_permissions(&copy, std::fs::Permissions::from_mode(0o000)).unwrap();
    assert!(!disk::save(&path, &Book::default()));
    std::fs::set_permissions(&copy, std::fs::Permissions::from_mode(0o644)).expect("a cópia continua lá");
    assert_eq!(disk::load(&path), Ok(confirmed));
    std::fs::remove_dir_all(&dir).unwrap();
}

// ---- /spawners admin --------------------------------------------------------------------------

#[test]
fn primeira_versao_tem_um_mob_por_classe_e_sem_lendario() {
    let cfg = Config::default();
    let ids: Vec<&str> = cfg.mobs.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(ids, ["cow", "magma_cube", "creeper", "blaze", "witch", "slime", "drowned"]);
    assert!(!cfg.classes.contains_key("lendario"));
    assert_eq!(cfg.price("cow", 15), Some(150.0));
    assert_eq!(cfg.price("drowned", 60), Some(2040.0));
}

fn admin(cfg: &mut Config, cmd: &str) -> Result<String, String> {
    let w: Vec<&str> = cmd.split_whitespace().collect();
    cfg.admin(&w, &|id| crate::ids::of(id).is_some())
}

#[test]
fn admin_adiciona_e_remove_mob() {
    let mut cfg = Config::default();
    assert!(admin(&mut cfg, "adicionar minecraft:Zombie comum").is_ok());
    assert_eq!(cfg.mob("zombie").map(|(m, c)| (m.name.as_str(), c.kills)), Some(("Zumbi", 50)), "nome do catálogo");
    assert!(admin(&mut cfg, "adicionar pig comum Porquinho Rosa").is_ok());
    assert_eq!(cfg.mob("pig").map(|(m, _)| m.name.as_str()), Some("Porquinho Rosa"));
    assert!(admin(&mut cfg, "adicionar zombie raro").is_err(), "repetido");
    assert!(admin(&mut cfg, "adicionar skeleton lendario").is_err(), "classe fora");
    assert!(admin(&mut cfg, "adicionar dragao_rosa comum").is_err(), "mob que não existe");
    for chefe in ["wither", "ender_dragon", "warden", "elder_guardian"] {
        assert!(admin(&mut cfg, &format!("adicionar {chefe} mitico")).is_err(), "{chefe}");
    }
    assert!(admin(&mut cfg, "remover zombie").is_ok());
    assert!(cfg.mob("zombie").is_none());
    assert!(admin(&mut cfg, "remover zombie").is_err(), "já saiu");
    assert_eq!(cfg.mobs.len(), 8);
    admin(&mut cfg, "adicionar evoker epico").unwrap();
    assert_eq!(cfg.pace("evoker"), Some(Pace { min_seconds: 120, max_seconds: 240, count: 1 }), "o ritmo lento do catálogo vem junto");
}

#[test]
fn admin_ajusta_a_classe_e_recusa_valor_ruim() {
    let mut cfg = Config::default();
    let before = cfg.clone();
    assert!(admin(&mut cfg, "classe raro preco 30 2100,5").is_ok());
    assert_eq!(cfg.price("magma_cube", 30), Some(2100.5));
    assert!(admin(&mut cfg, "classe raro abates 12").is_ok());
    assert!(admin(&mut cfg, "classe raro ritmo 5 20 2").is_ok());
    assert_eq!(cfg.pace("magma_cube"), Some(Pace { min_seconds: 5, max_seconds: 20, count: 2 }));
    let good = cfg.clone();
    for bad in ["classe raro preco 20 100", "classe raro preco 15 -1", "classe raro preco 15 NaN", "classe raro preco 15 0", "classe raro preco 15 0,001", "classe raro abates -3", "classe raro ritmo 30 10 1", "classe raro ritmo 0 10 1", "classe raro ritmo 1 5000 1", "classe raro ritmo 1 10 17", "classe lendario abates 5", "classe", "qualquer coisa", ""] {
        assert!(admin(&mut cfg, bad).is_err(), "{bad}");
    }
    assert_eq!(cfg, good, "um erro não muda nada");
    // vaca + 17 = 18 comuns, duas linhas; com raro, épico e mítico, as 5 linhas cheias
    let mut cheio = Config::default();
    for m in ["zombie", "skeleton", "spider", "pig", "chicken", "enderman", "guardian", "phantom", "ghast", "iron_golem", "breeze", "shulker", "evoker", "wither_skeleton", "sheep Ovelha", "fox Raposa", "goat Cabra"] {
        let (id, name) = m.split_once(' ').unwrap_or((m, ""));
        admin(&mut cheio, &format!("adicionar {id} comum {name}")).unwrap();
    }
    assert_eq!(cheio.layout().len(), cheio.mobs.len());
    let err = admin(&mut cheio, "adicionar bat comum").unwrap_err();
    assert!(err.contains("não cabe no menu"), "{err}");
    // o mesmo vale para o arquivo editado à mão
    let mut file = cheio.clone();
    file.mobs.push(Mob { id: "bat".into(), name: "Morcego".into(), class: "comum".into(), pace: None });
    let (lido, notes) = file.checked(&known);
    assert_eq!((lido.mobs.len(), notes.len()), (cheio.mobs.len(), 1), "{notes:?}");
    let mut um = Config::default();
    for m in ["cow", "magma_cube", "creeper", "blaze", "witch", "slime"] {
        admin(&mut um, &format!("remover {m}")).unwrap();
    }
    assert!(admin(&mut um, "remover drowned").is_err(), "o último fica");
    assert_eq!(cheio.layout().len(), cheio.mobs.len(), "nenhum mob fica fora da tela");
    assert_ne!(cfg, before);
}

#[test]
fn admin_grava_um_arquivo_que_volta_igual() {
    let mut cfg = Config::default();
    admin(&mut cfg, "adicionar zombie comum").unwrap();
    admin(&mut cfg, "classe epico ritmo 7 9 3").unwrap();
    let text = cfg.to_file().unwrap();
    let (read, notes) = Config::read(&text).unwrap();
    assert_eq!((read, notes), (cfg.clone(), vec![]));
    let (checked, notes) = cfg.clone().checked(&known);
    assert_eq!((checked, notes), (cfg, vec![]));
}

#[test]
fn admin_listar_mostra_classes_e_mobs() {
    let lines = Config::default().describe();
    assert_eq!(lines.len(), 5);
    assert!(lines.iter().any(|l| l.contains("Vaca (cow)") && l.contains("150/285/405/510")));
}

#[test]
fn catalogo_dos_testes_com_bots_e_o_do_codigo() {
    let file: Config = toml::from_str(include_str!("../../../tests/bots/spawners-catalogo.toml")).unwrap();
    assert_eq!(file, Config::catalog());
}
