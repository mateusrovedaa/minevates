use super::*;

// 2026-12-11 (sexta) 12:00 UTC = 09:00 em Brasilia
const SEXTA_9H: u64 = 1_796_990_400;

fn ag(dia: &str, hora: &str) -> Agendado {
    Agendado { tipo: "drop-duplo".into(), dia: dia.into(), hora: hora.into(), duracao_min: 0 }
}

#[test]
fn relogio_de_referencia() {
    assert_eq!(quando(SEXTA_9H, -3.0), "sexta 09:00");
    assert_eq!(quando(SEXTA_9H, 0.0), "sexta 12:00");
}

#[test]
fn agenda_acha_o_proximo_horario() {
    let semana = SEXTA_9H + 8 * 86_400;
    let v = ag("sexta", "20:00").inicios(SEXTA_9H, semana, -3.0);
    assert_eq!(v.len(), 2);
    assert_eq!(v[0], SEXTA_9H + 11 * 3600);
    assert_eq!(quando(v[0], -3.0), "sexta 20:00");
    // acentos e "-feira" valem
    assert_eq!(ag("Sábado", "19:30").inicios(SEXTA_9H, semana, -3.0).first().map(|t| quando(*t, -3.0)), Some("sabado 19:30".into()));
    assert_eq!(ag("terça-feira", "08:00").inicios(SEXTA_9H, semana, -3.0).len(), 1);
    assert_eq!(ag("todo-dia", "10:00").inicios(SEXTA_9H, SEXTA_9H + 3 * 86_400, -3.0).len(), 3);
    // ja passou hoje: so a da semana que vem
    assert_eq!(ag("sexta", "08:00").inicios(SEXTA_9H, SEXTA_9H + 7 * 86_400, -3.0), vec![SEXTA_9H - 3600 + 7 * 86_400]);
}

#[test]
fn agenda_aponta_erros() {
    assert!(ag("sexta", "20:00").problema().is_none());
    assert!(ag("sextou", "20:00").problema().is_some());
    assert!(ag("sexta", "25:00").problema().is_some());
    assert!(ag("sexta", "20h").problema().is_some());
    assert!(Agendado { tipo: "arena".into(), ..ag("sexta", "20:00") }.problema().is_some());
    assert!(ag("sextou", "20:00").inicios(0, u64::MAX / 2, -3.0).is_empty());
}

#[test]
fn avisos_nao_chegam_juntos() {
    let a = [1440, 60, 10];
    assert_eq!(aviso_devido(&a, 2 * 86_400), None);
    assert_eq!(aviso_devido(&a, 23 * 3600), Some((1440, vec![1440])));
    assert_eq!(aviso_devido(&a, 50 * 60), Some((60, vec![1440, 60])));
    // servidor ligou 5 min antes: so o de 10 min sai, os outros ficam como enviados
    assert_eq!(aviso_devido(&a, 5 * 60), Some((10, vec![1440, 60, 10])));
}

#[test]
fn baralho_mostra_todos_antes_de_repetir() {
    let pesos = vec![("a".to_string(), 1), ("b".to_string(), 2), ("c".to_string(), 1)];
    let mut b = Baralho::default();
    let mut rng = Rng::new(42);
    for volta in 0..50 {
        let mut tirados: Vec<String> = (0..4).map(|_| b.tirar(&pesos, |_| true, &mut rng).unwrap()).collect();
        tirados.sort();
        assert_eq!(tirados, ["a", "b", "b", "c"], "volta {volta}");
    }
}

#[test]
fn baralho_nao_repete_na_virada() {
    let pesos = vec![("a".to_string(), 1), ("b".to_string(), 1), ("c".to_string(), 1)];
    let mut b = Baralho::default();
    let mut rng = Rng::new(7);
    let mut antes = String::new();
    for _ in 0..300 {
        let c = b.tirar(&pesos, |_| true, &mut rng).unwrap();
        assert_ne!(c, antes);
        antes = c;
    }
}

#[test]
fn baralho_guarda_o_que_nao_pode_agora() {
    let pesos = vec![("a".to_string(), 1), ("b".to_string(), 1)];
    let mut b = Baralho::default();
    let mut rng = Rng::new(1);
    assert_eq!(b.tirar(&pesos, |c| c == "a", &mut rng).as_deref(), Some("a"));
    assert_eq!(b.cartas, ["b"]);
    // nada pode: nada sai, e o baralho nao se perde
    assert_eq!(b.tirar(&pesos, |_| false, &mut rng), None);
    assert!(b.cartas.contains(&"b".to_string()));
    // evento tirado do sorteio some do baralho
    assert_eq!(b.tirar(&[("a".to_string(), 1)], |_| true, &mut rng).as_deref(), Some("a"));
    assert!(!b.cartas.contains(&"b".to_string()));
}

#[test]
fn respostas_sem_frescura() {
    let d = Desafio { texto: String::new(), respostas: vec!["Porto Alegre".into()] };
    assert!(d.acertou("porto alegre"));
    assert!(d.acertou("  PORTO   ALEGRE! "));
    assert!(!d.acertou("porto"));
    assert!(!d.acertou(""));
    let d = Desafio { texto: String::new(), respostas: vec!["variavel".into()] };
    assert!(d.acertou("Variável"));
}

#[test]
fn desafios_tem_resposta() {
    let cfg = Config::default();
    let mut rng = Rng::new(3);
    for _ in 0..200 {
        let d = desafio(&cfg, &mut rng);
        assert!(!d.respostas.is_empty() && !d.texto.is_empty());
        assert!(d.acertou(&d.respostas[0]));
        if let Some(emb) = d.texto.strip_prefix("Desembaralhe: &e&l") {
            assert_ne!(emb.to_lowercase(), d.respostas[0]);
        }
    }
    // sem palavras e perguntas, sobra a conta
    let vazio = Config { palavras: vec![], perguntas: vec![], ..Config::default() };
    assert!(desafio(&vazio, &mut rng).respostas[0].parse::<u64>().is_ok());
}

#[test]
fn minerios() {
    assert_eq!(minerio("minecraft:deepslate_iron_ore").as_deref(), Some("iron_ore"));
    assert_eq!(minerio("coal_ore").as_deref(), Some("coal_ore"));
    assert_eq!(minerio("minecraft:stone"), None);
    assert_eq!(drop_extra("minecraft:deepslate_diamond_ore").as_deref(), Some("minecraft:diamond"));
    assert_eq!(drop_extra("iron_ore").as_deref(), Some("minecraft:raw_iron"));
    assert_eq!(drop_extra("minecraft:dirt"), None);
}

#[test]
fn placar_desempata_por_quem_chegou_antes() {
    let mut p = Placar::default();
    p.somar("ana", 1);
    p.somar("bia", 1);
    p.somar("bia", 1);
    p.somar("ana", 1);
    p.somar("caio", 1);
    assert_eq!(p.top(2), vec![("bia".to_string(), 2), ("ana".to_string(), 2)]);
    assert_eq!(p.top(9).len(), 3);
    assert_eq!(p.de("ze"), 0);
}

#[test]
fn limite_de_vitorias_por_dia() {
    let mut e = Estado::default();
    assert!(e.contar_vitoria("Ana", 10, 2));
    assert!(e.contar_vitoria("ana", 10, 2));
    assert!(!e.contar_vitoria("ANA", 10, 2));
    assert!(e.contar_vitoria("ana", 11, 2)); // virou o dia
}

#[test]
fn estado_esquece_o_velho() {
    let mut e = Estado::default();
    e.avisos.insert(format!("drop-duplo@{}@60", SEXTA_9H));
    e.feitos.insert(format!("drop-duplo@{}", SEXTA_9H + 86_400));
    e.limpar(SEXTA_9H + 3 * 86_400);
    assert!(e.avisos.is_empty());
    assert_eq!(e.feitos.len(), 1);
}

#[test]
fn discord_sem_cor_e_sem_mencao() {
    let j: serde_json::Value = serde_json::from_str(&discord_json("Eventos", "&aComeca &l@everyone &7agora")).unwrap();
    assert_eq!(j["content"], "Comeca @everyone agora");
    assert_eq!(j["allowed_mentions"]["parse"], serde_json::json!([]));
}

#[test]
fn webhook_so_do_discord() {
    let mut c = Config::default();
    assert!(!c.webhook_ok());
    c.discord_webhook = "https://discord.com/api/webhooks/1/abc".into();
    assert!(c.webhook_ok());
    c.discord_webhook = "https://evil.example/discord.com/api/webhooks/".into();
    assert!(!c.webhook_ok());
}

#[test]
fn config_padrao_ida_e_volta() {
    // O arquivo que o plugin escreve na primeira vez tem que ser lido de volta igual
    let c = Config::default();
    let texto = toml::to_string_pretty(&c).unwrap();
    assert_eq!(toml::from_str::<Config>(&texto).unwrap(), c);
    let agenda = Agenda { evento: vec![ag("sexta", "20:00")] };
    assert_eq!(toml::from_str::<Agenda>(&toml::to_string_pretty(&agenda).unwrap()).unwrap(), agenda);
    for t in Tipo::TODOS {
        assert!(c.eventos.contains_key(t.id()));
        assert_eq!(Tipo::de(t.id()), Some(t));
    }
}

#[test]
fn textos_de_tempo() {
    assert_eq!(duracao(3900), "1h05");
    assert_eq!(duracao(61), "2 min");
    assert_eq!(duracao(40), "40 s");
}

#[test]
fn picareta_certa() {
    assert!(picareta_serve("diamond_ore", "minecraft:iron_pickaxe"));
    assert!(!picareta_serve("diamond_ore", "minecraft:stone_pickaxe"));
    assert!(!picareta_serve("diamond_ore", "wooden_pickaxe"));
    assert!(picareta_serve("coal_ore", "wooden_pickaxe"));
    assert!(!picareta_serve("iron_ore", "golden_pickaxe"));
    assert!(picareta_serve("iron_ore", "copper_pickaxe"));
    assert!(!picareta_serve("coal_ore", "diamond_shovel"));
    assert!(!picareta_serve("coal_ore", ""));
}

#[test]
fn baralho_evita_repetir_dentro_da_volta() {
    // com peso 2, "b" so sai duas vezes seguidas quando nao sobra outra carta
    let pesos = vec![("a".to_string(), 1), ("b".to_string(), 2), ("c".to_string(), 1)];
    let mut b = Baralho { cartas: vec!["b".into(), "b".into(), "a".into(), "c".into()], ultimo: None };
    let mut rng = Rng::new(9);
    let tirados: Vec<String> = (0..4).map(|_| b.tirar(&pesos, |_| true, &mut rng).unwrap()).collect();
    assert_eq!(tirados, ["b", "a", "b", "c"]);
}

#[test]
fn estado_com_evento_volta_igual() {
    let mut a = Atual::novo(Tipo::FebreMinerio, SEXTA_9H, 600, true, None);
    a.placar.somar("ana", 3);
    a.minerio = Some("iron_ore".into());
    a.admins.insert("HUKERS".into());
    let e = Estado { atual: Some(a), proximo: SEXTA_9H + 60, pagar: vec![Pagamento { nome: "ana".into(), valor: 50.0, tentativas: 2 }], ..Estado::default() };
    let volta: Estado = serde_json::from_str(&serde_json::to_string(&e).unwrap()).unwrap();
    assert_eq!(volta, e);
    assert_eq!(volta.atual.unwrap().placar.top(1), vec![("ana".to_string(), 3)]);
    // estado.json de antes desta versao (sem os campos novos) ainda carrega
    let velho: Estado = serde_json::from_str(r#"{"dia":3,"vitorias":{"ana":1}}"#).unwrap();
    assert!(velho.atual.is_none() && velho.colocados.is_empty());
}

#[test]
fn pontos_e_pistas() {
    assert_eq!(direcao(0, -10), "norte");
    assert_eq!(direcao(10, 0), "leste");
    assert_eq!(direcao(10, 10), "sudeste");
    assert_eq!(direcao(-10, -10), "noroeste");
    let mut rng = Rng::new(7);
    for _ in 0..200 {
        let (x, z) = ponto_sorteado(&mut rng, [100, -50], [150, 600]);
        let d = f64::from(x - 100).hypot(f64::from(z + 50));
        assert!((149.0..=601.0).contains(&d), "{d}");
    }
    assert_eq!(fase_pista(0, 900, 0), 0);
    assert_eq!(fase_pista(0, 900, 300), 1);
    assert_eq!(fase_pista(0, 900, 899), 2);
    assert_eq!(fase_pista(0, 900, 5000), 2);
    assert_eq!(pista(0, (310, 20, None), [0, 0]), "a leste do spawn, uns 300 blocos");
    assert_eq!(pista(1, (312, -88, None), [0, 0]), "perto de X 300, Z -100");
    assert_eq!(pista(2, (312, -88, Some(70)), [0, 0]), "X 312, Y 70, Z -88");
    assert!(chegou((10, -5), 12.4, -4.0));
    assert!(!chegou((10, -5), 14.6, -5.0));
}

#[test]
fn eventos_novos_fora_do_sorteio_ate_testar() {
    let cfg: Config = toml::from_str("[eventos.febre-minerio]\nsorteio = true\n").unwrap();
    assert!(!cfg.evento(Tipo::BauPerdido).sorteio);
    assert!(cfg.evento(Tipo::CorridaChat).sorteio);
    assert!(Tipo::TODOS.iter().all(|t| Tipo::de(t.id()) == Some(*t)));
}

#[test]
fn estrela_cadente() {
    assert!(noite(18_000) && noite(24_000 * 5 + 13_000));
    assert!(!noite(6_000) && !noite(23_000) && !noite(24_000 + 1_000));
    let mut rng = Rng::new(7);
    let m = meteorito(&mut rng);
    assert_eq!(m[0], ((0, 1, 0), "diamond_ore"));
    assert_eq!(m.len(), 9);
    let pos: BTreeSet<_> = m.iter().map(|(p, _)| *p).collect();
    assert_eq!(pos.len(), 9, "sem minerio repetido no mesmo bloco");
    assert!(m.iter().all(|((dx, dy, dz), _)| no_meteorito((10, 64, -5), 10 + dx, 64 + dy, -5 + dz)));
    assert!(!no_meteorito((10, 64, -5), 12, 64, -5) && !no_meteorito((10, 64, -5), 10, 63, -5) && !no_meteorito((10, 64, -5), 10, 67, -5));
    assert!(!Config::default().evento(Tipo::EstrelaCadente).sorteio);
}

#[test]
fn rastro_aponta_para_a_estrela() {
    assert!(rastro(0.0, 64.0, 0.0, (10, 10)).is_none());
    let ((cx, cy, cz), (sx, _, sz)) = rastro(0.0, 64.0, 0.0, (1000, 0)).unwrap();
    assert!(cx > 30.0 && cy > 64.0 && cz.abs() < 1.0, "a frente, no ceu, na direcao +X");
    assert!(sx > sz, "esticado na direcao da estrela");
}

#[test]
fn quantos_precisam_dormir() {
    assert_eq!(precisam_dormir(1, 50), 1);
    assert_eq!(precisam_dormir(2, 50), 1);
    assert_eq!(precisam_dormir(3, 50), 2);
    assert_eq!(precisam_dormir(4, 50), 2);
    assert_eq!(precisam_dormir(5, 100), 5);
    assert_eq!(precisam_dormir(4, 0), 1);
    assert_eq!(precisam_dormir(4, 250), 4);
}

#[test]
fn aviso_ligou_diz_quanto_ficou_fora_e_se_caiu() {
    let t = aviso_ligou(SEXTA_9H, Some(SEXTA_9H - 600), true, -3.0);
    assert!(t.contains("09:00"), "{t}");
    assert!(t.contains("08:50"), "{t}");
    assert!(t.contains("10 min"), "{t}");
    assert!(t.contains("Nao desligou direito"), "{t}");
    let limpo = aviso_ligou(SEXTA_9H, None, false, -3.0);
    assert!(!limpo.contains("Fora do ar") && !limpo.contains("Nao desligou"), "{limpo}");
    assert!(webhook_valido("https://discord.com/api/webhooks/1/x") && !webhook_valido("https://exemplo.com/x"));
}

mod natal_testes {
    use crate::natal::*;

    // 2026-12-21 00:00 UTC, em dias desde 1970
    const DIA_21_12: i64 = 20_808;

    #[test]
    fn datas_e_temporada_que_vira_o_ano() {
        assert_eq!(mes_dia(0), (1, 1));
        assert_eq!(mes_dia(DIA_21_12), (12, 21));
        assert_eq!(mes_dia(DIA_21_12 + 11), (1, 1));
        let mut c = NatalCfg { ligado: true, ..NatalCfg::default() };
        assert!(!c.na_temporada(DIA_21_12 + 1)); // 22/12
        assert!(c.na_temporada(DIA_21_12 + 2)); // 23/12
        assert!(c.na_temporada(DIA_21_12 + 11)); // 1/1
        assert!(!c.na_temporada(DIA_21_12 + 12)); // 2/1
        c.ligado = false;
        assert!(!c.na_temporada(DIA_21_12 + 4));
    }

    #[test]
    fn contagem_e_fogos_da_virada() {
        let meia_noite_1_1 = ((DIA_21_12 + 11) * 86_400 + 3 * 3600) as u64; // 00:00 em Brasilia
        assert_eq!(virada(meia_noite_1_1 - 10, -3.0), Some(Virada::Contagem(10)));
        assert_eq!(virada(meia_noite_1_1 - 1, -3.0), Some(Virada::Contagem(1)));
        assert!(matches!(virada(meia_noite_1_1, -3.0), Some(Virada::Fogos { ref chave, .. }) if chave.starts_with("ano")));
        assert!(matches!(virada(meia_noite_1_1 + 59, -3.0), Some(Virada::Fogos { .. })));
        assert_eq!(virada(meia_noite_1_1 + 60, -3.0), None);
        assert_eq!(virada(meia_noite_1_1 - 11, -3.0), None);
        let natal = meia_noite_1_1 - 7 * 86_400;
        assert!(matches!(virada(natal, -3.0), Some(Virada::Fogos { ref chave, .. }) if chave.starts_with("natal")));
        assert_eq!(virada(natal - 5, -3.0), None); // 24/12 sem contagem
    }

    #[test]
    fn pinheiro_sem_bloco_repetido_e_com_estrela() {
        let v = pinheiro([10, 64, -5]);
        let mut pos: Vec<_> = v.iter().map(|(p, _)| *p).collect();
        pos.sort();
        let n = pos.len();
        pos.dedup();
        assert_eq!(n, pos.len());
        assert!(v.contains(&([10, 72, -5], "minecraft:glowstone")));
        assert!(v.iter().all(|(p, _)| p[1] >= 64 && p[1] <= 72));
        assert!(v.iter().any(|(_, b)| b.contains("wool")));
    }

    #[test]
    fn cada_presente_uma_vez_por_jogador() {
        let mut e = NatalEstado::default();
        assert!(e.abrir("Ana", [1, 2, 3]));
        assert!(!e.abrir("Ana", [1, 2, 3]));
        assert!(e.abrir("Bia", [1, 2, 3]));
        assert!(e.abrir("Bia", [4, 5, 6]));
        assert_eq!(e.placar(5), vec![("Bia".into(), 2), ("Ana".into(), 1)]);
        assert_eq!(sem_estado(FOLHA), "minecraft:spruce_leaves");
    }

    #[test]
    fn pisca_a_cada_dois_blocos_e_pares_da_mesma_cor() {
        let v = pisca_posicoes(&[[-4, 73, -31, 4, 73, -31], [4, 73, -31, 4, 73, -27]]);
        // 5 no primeiro trecho; o canto (4,-31) nao repete
        assert_eq!(v, vec![[-4, 73, -31], [-2, 73, -31], [0, 73, -31], [2, 73, -31], [4, 73, -31], [4, 73, -29], [4, 73, -27]]);
        assert_eq!(vela(0), "minecraft:red_candle[candles=4,lit=true]");
        assert_eq!(vela(1), "minecraft:red_candle[candles=4,lit=false]");
        assert_eq!(vela(2), "minecraft:lime_candle[candles=4,lit=true]");
    }

    #[test]
    fn sete_ondas_so_nos_primeiros_minutos_de_1_de_janeiro() {
        // 1/1/2027 00:00 em Brasilia (UTC-3) = 03:00 UTC
        let virada = (DIA_21_12 + 11) as u64 * 86_400 + 3 * 3600;
        assert_eq!(janela_ondas(virada, -3.0, 10), Some(format!("ondas-{}", DIA_21_12 + 11)));
        assert!(janela_ondas(virada + 599, -3.0, 10).is_some());
        assert!(janela_ondas(virada + 600, -3.0, 10).is_none());
        assert!(janela_ondas(virada - 1, -3.0, 10).is_none());
        // Natal nao tem ondas
        assert!(janela_ondas(virada - 7 * 86_400, -3.0, 10).is_none());
    }
}

#[test]
fn premio_que_entra_durante_o_pagamento_fica_na_fila() {
    let mut fila = vec!["a", "b"];
    let enviados = fila.len();
    fila.push("c"); // entrou enquanto o Basics respondia
    crate::quitar(&mut fila, enviados, vec!["b"]); // so "a" foi aceito
    assert_eq!(fila, ["b", "c"]);
}
