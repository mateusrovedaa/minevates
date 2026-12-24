//! Player-facing text, Thai and English.

pub const PREFIX: &str = "&8[&bLogin&8]&r ";

/// Message for a key. Unknown keys come back as the key itself so a typo shows up in a test.
pub fn t(thai: bool, key: &'static str) -> &'static str {
    let (th, en) = match key {
        "ask-login" => ("&eพิมพ์ &f/login <รหัสผ่าน> &eเพื่อเข้าเล่น", "&eDigite &f/login <senha> &epara jogar"),
        "ask-register" => ("&eพิมพ์ &f/register <รหัสผ่าน> <รหัสผ่านอีกครั้ง> &eเพื่อสมัครก่อนเข้าเล่น", "&eDigite &f/register <senha> <senha de novo> &epara se cadastrar"),
        "ask-register-1" => ("&eพิมพ์ &f/register <รหัสผ่าน> &eเพื่อสมัครก่อนเข้าเล่น", "&eDigite &f/register <senha> &epara se cadastrar"),
        "title-login" => ("&e/login <รหัสผ่าน>", "&e/login <senha>"),
        "title-register" => ("&e/register <รหัสผ่าน>", "&e/register <senha>"),
        "bar-left" => ("&7เหลือเวลา &f{secs} &7วินาที", "&f{secs} &7segundos restantes"),
        "logged-in" => ("&aเข้าสู่ระบบแล้ว", "&aLogin feito"),
        "session" => ("&aเข้าสู่ระบบอัตโนมัติจากครั้งก่อน", "&aLogin feito pela sua ultima visita"),
        "registered" => ("&aสมัครเรียบร้อย ครั้งหน้าใช้ &f/login <รหัสผ่าน>", "&aCadastro feito. Na proxima vez use &f/login <senha>"),
        "optional" => ("&7เซิร์ฟนี้ตั้งรหัสผ่านกันคนอื่นใช้ชื่อคุณได้ด้วย &f/register <รหัสผ่าน> <รหัสผ่านอีกครั้ง>", "&7Voce pode proteger seu nome com &f/register <senha> <senha de novo>"),
        "wrong" => ("&cรหัสผ่านไม่ถูกต้อง เหลืออีก {left} ครั้ง", "&cSenha errada, restam {left} tentativas"),
        "wrong-old" => ("&cรหัสผ่านเดิมไม่ถูกต้อง", "&cA senha atual esta errada"),
        "already-in" => ("&7คุณเข้าสู่ระบบอยู่แล้ว", "&7Voce ja fez login"),
        "already-registered" => ("&cชื่อนี้สมัครไว้แล้ว ใช้ &f/login <รหัสผ่าน>", "&cEste nome ja esta cadastrado, use &f/login <senha>"),
        "not-registered" => ("&cยังไม่ได้สมัคร ใช้ &f/register", "&cVoce ainda nao se cadastrou, use &f/register"),
        "login-first" => ("&cเข้าสู่ระบบก่อนจึงจะทำสิ่งนี้ได้", "&cFaca login primeiro"),
        "usage-login" => ("&eวิธีใช้: &f/login <รหัสผ่าน>", "&eUso: &f/login <senha>"),
        "usage-register" => ("&eวิธีใช้: &f/register <รหัสผ่าน> <รหัสผ่านอีกครั้ง>", "&eUso: &f/register <senha> <senha de novo>"),
        "usage-register-1" => ("&eวิธีใช้: &f/register <รหัสผ่าน>", "&eUso: &f/register <senha>"),
        "usage-change" => ("&eวิธีใช้: &f/changepassword <รหัสผ่านเดิม> <รหัสผ่านใหม่>", "&eUso: &f/changepassword <atual> <nova>"),
        "usage-unregister" => ("&eวิธีใช้: &f/unregister <รหัสผ่าน>", "&eUso: &f/unregister <senha>"),
        "mismatch" => ("&cรหัสผ่านสองช่องไม่ตรงกัน", "&cAs duas senhas nao conferem"),
        "pw-short" => ("&cรหัสผ่านสั้นเกินไป ต้องมีอย่างน้อย {min} ตัว", "&cSenha curta demais, no minimo {min} caracteres"),
        "pw-long" => ("&cรหัสผ่านยาวเกินไป", "&cSenha longa demais"),
        "pw-chars" => ("&cรหัสผ่านห้ามมีช่องว่าง", "&cA senha nao pode ter espacos"),
        "pw-name" => ("&cห้ามใช้ชื่อตัวเองเป็นรหัสผ่าน", "&cNao use seu nome como senha"),
        "pw-weak" => ("&cรหัสผ่านนี้เดาง่ายเกินไป ลองใช้คำอื่น", "&cEssa senha e facil demais de adivinhar"),
        "ip-limit" => ("&cเครื่องนี้สมัครครบจำนวนบัญชีที่อนุญาตแล้ว", "&cContas demais neste endereco"),
        "slow" => ("&7ช้าลงหน่อย ลองใหม่ในอีกสักครู่", "&7Calma, tente de novo daqui a pouco"),
        "busy" => ("&7มีคนเข้าสู่ระบบพร้อมกันหลายคน ลองใหม่ในอีกสักครู่", "&7O servidor esta ocupado, tente de novo daqui a pouco"),
        "failed" => ("&cทำรายการไม่สำเร็จ ลองใหม่อีกครั้ง", "&cNao deu certo, tente de novo"),
        "changed" => ("&aเปลี่ยนรหัสผ่านแล้ว", "&aSenha alterada"),
        "logged-out" => ("&7ออกจากระบบแล้ว", "&7Logout feito"),
        "unregistered" => ("&7ลบบัญชีแล้ว", "&7Conta removida"),
        "ingame-only" => ("&cคำสั่งนี้ใช้ได้เฉพาะในเกม", "&cEste comando so funciona dentro do jogo"),
        "retry" => ("&7ลองพิมพ์คำสั่งอีกครั้ง", "&7Tente o comando de novo"),
        "inactive" => ("&7Login ไม่ทำงาน เพราะเซิร์ฟนี้เปิด online mode (Mojang ยืนยันตัวผู้เล่นให้แล้ว)", "&7Login inativo: este servidor esta em modo online (a Mojang ja verifica os jogadores)"),
        // Kick screens: plain text
        "busy-join" => ("เซิร์ฟเวอร์กำลังยุ่ง กรุณาเข้าใหม่อีกครั้ง", "Servidor ocupado, entre de novo"),
        "kick-timeout" => ("เข้าสู่ระบบไม่ทันเวลา เข้ามาใหม่แล้วลองอีกครั้ง", "Tempo de login esgotado. Entre de novo"),
        "kick-tries" => ("ใส่รหัสผ่านผิดหลายครั้งเกินไป", "Senhas erradas demais"),
        "kick-locked" => ("ใส่รหัสผ่านของชื่อนี้ผิดหลายครั้งเกินไป ลองใหม่ในอีก {mins} นาที", "Senhas erradas demais para este nome. Tente de novo em {mins} minutos"),
        "kick-name" => ("ชื่อผู้เล่นต้องยาว 3-16 ตัว ใช้ได้เฉพาะ A-Z a-z 0-9 และ _", "O nome deve ter 3-16 caracteres de A-Z a-z 0-9 e _"),
        "kick-case" => ("ชื่อนี้สมัครไว้เป็น {name} ให้เข้าด้วยชื่อที่สะกดแบบนั้น", "Este nome esta cadastrado como {name}. Entre com essa grafia exata"),
        "kick-online" => ("มีผู้เล่นชื่อนี้ออนไลน์อยู่แล้ว", "Ja tem um jogador com este nome online"),
        "kick-removed" => ("บัญชีของคุณถูกลบโดยผู้ดูแล", "Sua conta foi removida por um admin"),
        // Admin
        "a-help" => (
            "&eLogin: &f/auth info <ชื่อ> &7| &fregister <ชื่อ> <รหัสผ่าน> &7| &fsetpassword <ชื่อ> <รหัสผ่าน> &7| &funregister <ชื่อ> &7| &fforcelogin <ชื่อ> &7| &funlock <ชื่อ|all> &7| &fimport <ไฟล์> &7| &fpurge <วัน> &7| &fstatus &7| &freload &7| &fversion",
            "&eLogin: &f/auth info <nome> &7| &fregister <nome> <senha> &7| &fsetpassword <nome> <senha> &7| &funregister <nome> &7| &fforcelogin <nome> &7| &funlock <nome|all> &7| &fimport <arquivo> &7| &fpurge <dias> &7| &fstatus &7| &freload &7| &fversion",
        ),
        "a-reloaded" => ("&aโหลดไฟล์ตั้งค่าใหม่แล้ว", "&aConfiguracao recarregada"),
        "a-none" => ("&cไม่มีบัญชีชื่อ {name}", "&cNao existe conta com o nome {name}"),
        "a-exists" => ("&cมีบัญชีชื่อ {name} อยู่แล้ว", "&cJa existe uma conta com o nome {name}"),
        "a-info" => ("&f{name} &7สมัครเมื่อ {reg} จาก {regip} · เข้าล่าสุด {last} จาก {lastip} · ตอนนี้ {state}", "&f{name} &7cadastrou {reg} de {regip} · ultimo login {last} de {lastip} · agora {state}"),
        "a-set" => ("&aตั้งรหัสผ่านของ {name} แล้ว", "&aSenha de {name} definida"),
        "a-created" => ("&aสร้างบัญชี {name} แล้ว", "&aConta {name} criada"),
        "a-removed" => ("&aลบบัญชี {name} แล้ว", "&aConta {name} removida"),
        "a-forced" => ("&aให้ {name} เข้าสู่ระบบแล้ว", "&a{name} agora esta logado"),
        "a-not-waiting" => ("&7{name} ไม่ได้รอเข้าสู่ระบบอยู่", "&7{name} nao esta esperando login"),
        "a-unlocked" => ("&aปลดล็อกแล้ว {n} รายการ", "&aDesbloqueados {n}"),
        "a-purged" => ("&aลบบัญชีที่ไม่ได้เข้านานกว่า {days} วัน {n} บัญชี", "&aRemovidas {n} contas sem uso ha mais de {days} dias"),
        "a-purge-usage" => ("&eวิธีใช้: &f/auth purge <วัน> &7(อย่างน้อย 30)", "&eUso: &f/auth purge <dias> &7(30 ou mais)"),
        "a-status" => ("&7บัญชี &f{accounts} &7· กำลังรอเข้าสู่ระบบ &f{waiting} &7· เข้าสู่ระบบแล้ว &f{in} &7· ถูกล็อก &f{locked} &7· session &f{sessions}", "&7contas &f{accounts} &7· esperando &f{waiting} &7· logados &f{in} &7· bloqueados &f{locked} &7· sessoes &f{sessions}"),
        "a-import-usage" => ("&eวิธีใช้: วางไฟล์ไว้ใน plugins/data/login/ แล้วสั่ง &f/auth import <ชื่อไฟล์> &7(บรรทัดละ ชื่อ:hash แบบ $SHA$ ของ AuthMe)", "&eColoque o arquivo em plugins/data/login/ e use &f/auth import <nome do arquivo> &7(um nome:hash por linha, hashes $SHA$ do AuthMe)"),
        "a-import-missing" => ("&cอ่านไฟล์ {name} ใน plugins/data/login/ ไม่ได้", "&cNao foi possivel ler {name} em plugins/data/login/"),
        "a-imported" => ("&aนำเข้า {n} บัญชี &7(ข้าม {skipped} บรรทัดที่ชื่อไม่ถูกหรือ hash ไม่ใช่แบบ $SHA$ และข้ามชื่อที่มีอยู่แล้ว)", "&aImportadas {n} contas &7({skipped} linhas puladas: nome invalido ou hash que nao e $SHA$; nomes existentes ficam como estao)"),
        "a-bad-name" => ("&cชื่อนี้ใช้ไม่ได้", "&cEsse nome nao e valido"),
        "s-waiting" => ("รอเข้าสู่ระบบ", "esperando login"),
        "s-in" => ("เข้าสู่ระบบแล้ว", "logado"),
        "s-off" => ("ออฟไลน์", "offline"),
        "never" => ("ยังไม่เคย", "nunca"),
        "ago" => ("{t} ที่แล้ว", "ha {t}"),
        other => (other, other),
    };
    if thai { th } else { en }
}

/// `3 วัน` / `5 ชม.` / `12 นาที`, coarse on purpose.
pub fn span(thai: bool, secs: u64) -> String {
    let (n, th, en) = match secs {
        s if s >= 86_400 => (s / 86_400, "วัน", "d"),
        s if s >= 3_600 => (s / 3_600, "ชม.", "h"),
        s if s >= 60 => (s / 60, "นาที", "min"),
        s => (s, "วินาที", "s"),
    };
    format!("{n} {}", if thai { th } else { en })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_has_both_languages() {
        for key in [
            "ask-login", "ask-register", "ask-register-1", "title-login", "title-register", "bar-left", "logged-in", "session",
            "registered", "optional", "wrong", "wrong-old", "already-in", "already-registered", "not-registered", "login-first",
            "usage-login", "usage-register", "usage-register-1", "usage-change", "usage-unregister", "mismatch", "pw-short",
            "pw-long", "pw-chars", "pw-name", "pw-weak", "ip-limit", "slow", "busy", "failed", "changed", "logged-out",
            "unregistered", "ingame-only", "retry", "inactive", "kick-timeout", "kick-tries", "kick-locked", "kick-name",
            "kick-case", "kick-online", "kick-removed", "busy-join", "a-help", "a-reloaded", "a-none", "a-exists", "a-info", "a-set",
            "a-created", "a-removed", "a-forced", "a-not-waiting", "a-unlocked", "a-purged", "a-purge-usage", "a-status",
"a-bad-name", "a-import-usage", "a-import-missing", "a-imported", "s-waiting", "s-in", "s-off", "never", "ago",
        ] {
            // Thai text never equals its key; English may (the word "never")
            assert_ne!(t(true, key), key, "{key}");
            assert!(!t(false, key).is_empty(), "{key}");
            assert!(!t(true, key).contains('—') && !t(false, key).contains('—'));
        }
        assert_eq!(t(true, "nope"), "nope");
        assert_eq!(span(true, 200_000), "2 วัน");
        assert_eq!(span(false, 59), "59 s");
    }
}
