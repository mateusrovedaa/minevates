//! MINEVATES PATCH: the three chat channels (global, near, clan). Which one a player's plain chat
//! goes to, how each is marked, and the texts of `/g`, `/p`, `/cc` and `/chats`.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Canal {
    Global,
    Perto,
    Clan,
}

impl Canal {
    /// `default-channel` of config.toml. `None` (empty or unknown) = plain chat is global and
    /// carries no mark, as before the channels. The clan is no default: not everyone has one.
    pub fn padrao(config: &str) -> Option<Canal> {
        match config.trim().to_lowercase().as_str() {
            "global" => Some(Canal::Global),
            "perto" => Some(Canal::Perto),
            _ => None,
        }
    }

    /// The channel a command talks to.
    pub fn do_comando(comando: &str) -> Canal {
        match comando {
            "perto" => Canal::Perto,
            "cc" => Canal::Clan,
            _ => Canal::Global,
        }
    }

    pub fn marca(self) -> &'static str {
        match self {
            Canal::Global => "&a[G]",
            Canal::Perto => "&e[P]",
            Canal::Clan => "&b[C]",
        }
    }

    pub fn nome(self) -> &'static str {
        match self {
            Canal::Global => "Global",
            Canal::Perto => "Perto",
            Canal::Clan => "Clan",
        }
    }

    pub fn comando(self) -> &'static str {
        match self {
            Canal::Global => "/g",
            Canal::Perto => "/p",
            Canal::Clan => "/cc",
        }
    }

    fn alcance(self, raio: f64) -> String {
        match self {
            Canal::Global => "todo mundo no servidor".into(),
            Canal::Perto => format!("quem está no mesmo mundo, a até {} blocos", raio as u32),
            Canal::Clan => "só o seu clan, a qualquer distância".into(),
        }
    }

    /// What goes before a line of this channel. Global has a mark only when `default-channel` is
    /// set, so a server that does not use the channels keeps its chat as it was.
    pub fn prefixo(self, padrao: Option<Canal>) -> String {
        if self == Canal::Global && padrao.is_none() { String::new() } else { format!("{} &r", self.marca()) }
    }

    /// The answer to `/g`, `/p` or `/cc` without a message.
    pub fn trocou(self, raio: f64) -> String {
        format!("&7Agora você fala no canal {} {}&7: {}.", self.marca(), self.nome(), self.alcance(raio))
    }
}

/// How many plain messages after joining tell the player they are in the near channel.
pub const AVISOS: u32 = 3;

/// What the sender of a near message is told. Nobody heard it: always. Else only while `avisar`
/// (the first `AVISOS` messages of who did not pick a channel), so they know it before wondering.
pub fn aviso_perto(ouviram: usize, avisar: bool, raio: f64) -> Option<String> {
    let (marca, nome, raio) = (Canal::Perto.marca(), Canal::Perto.nome(), raio as u32);
    if ouviram == 0 {
        Some(format!("&7Você falou no {marca} {nome}&7 e ninguém a menos de {raio} blocos ouviu. Para falar com todos: &f/g&7. Canais: &f/chats"))
    } else if avisar {
        Some(format!("&7Você está falando no {marca} {nome}&7: só ouve quem está a até {raio} blocos. Para falar com todos: &f/g&7. Canais: &f/chats"))
    } else {
        None
    }
}

/// The lines of `/chats`.
pub fn ajuda(atual: Canal, padrao: Option<Canal>, raio: f64) -> Vec<String> {
    let mut out = vec![format!("&6&lCanais de chat &7(o seu agora: {} {}&7)", atual.marca(), atual.nome())];
    out.extend([Canal::Global, Canal::Perto, Canal::Clan].map(|c| format!("{} {} &f{}&7: {}.", c.marca(), c.nome(), c.comando(), c.alcance(raio))));
    out.push("&7O comando sozinho troca o seu canal. Com mensagem (&f/g oi&7), envia só aquela.".into());
    out.push(format!("&7Você recebe os três, seja qual for o seu. Ao entrar, você começa no {}.", padrao.unwrap_or(Canal::Global).nome()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sem_config_o_chat_continua_global_e_sem_marca() {
        for vazio in ["", "  ", "clan", "qualquer"] {
            assert_eq!(Canal::padrao(vazio), None, "{vazio:?}");
        }
        assert_eq!(Canal::Global.prefixo(None), "");
        assert_eq!(Canal::Perto.prefixo(None), "&e[P] &r");
    }

    #[test]
    fn padrao_vem_da_config() {
        assert_eq!(Canal::padrao(" Perto "), Some(Canal::Perto));
        assert_eq!(Canal::padrao("global"), Some(Canal::Global));
        assert_eq!(Canal::Global.prefixo(Some(Canal::Perto)), "&a[G] &r");
    }

    #[test]
    fn cada_comando_tem_o_seu_canal() {
        for (comando, canal) in [("global", Canal::Global), ("perto", Canal::Perto), ("cc", Canal::Clan)] {
            assert_eq!(Canal::do_comando(comando), canal);
        }
    }

    #[test]
    fn aviso_do_perto_diz_o_canal_e_o_comando() {
        for (ouviram, avisar) in [(0, true), (0, false), (2, true)] {
            let aviso = aviso_perto(ouviram, avisar, 80.0).unwrap();
            assert!(aviso.contains("&e[P] Perto&7") && aviso.contains("80 blocos") && aviso.contains("&f/g&7"), "{aviso}");
            assert_eq!(aviso.contains("ninguém"), ouviram == 0, "{aviso}");
        }
        assert_eq!(aviso_perto(2, false, 80.0), None);
    }

    #[test]
    fn textos_dizem_o_canal_o_comando_e_o_raio() {
        assert_eq!(Canal::Perto.trocou(80.0), "&7Agora você fala no canal &e[P] Perto&7: quem está no mesmo mundo, a até 80 blocos.");
        let linhas = ajuda(Canal::Clan, Some(Canal::Perto), 100.0);
        assert!(linhas[0].contains("&b[C] Clan"));
        for (i, (marca, comando)) in [("[G]", "/g"), ("[P]", "/p"), ("[C]", "/cc")].into_iter().enumerate() {
            assert!(linhas[i + 1].contains(marca) && linhas[i + 1].contains(&format!("&f{comando}&7")), "{}", linhas[i + 1]);
        }
        assert!(linhas[2].contains("100 blocos"));
        assert!(linhas.last().unwrap().contains("começa no Perto"));
    }
}
