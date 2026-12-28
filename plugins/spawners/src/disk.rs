//! O arquivo do estado e a cópia dele. Nele estão itens pagos: nunca começa do zero por cima.
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use crate::book::Book;

/// Deixa o conteúdo pronto no disco, ao lado do arquivo, para a troca ser de uma vez só.
fn prepare(path: &Path, bytes: &[u8]) -> std::io::Result<PathBuf> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    let mut f = std::fs::File::create(&tmp)?;
    f.write_all(bytes)?;
    f.sync_all()?;
    Ok(tmp)
}

/// Grava a cópia antes do principal, e só vale com os dois: assim a cópia nunca é mais velha que ele, e
/// voltar por ela não revalida um item já usado.
pub fn save(path: &Path, book: &Book) -> bool {
    let Ok(bytes) = serde_json::to_vec_pretty(book) else { return false };
    let copy = path.with_extension("copia.json");
    // Sem conseguir ler a cópia atual, não dá para devolvê-la depois: melhor nem começar
    let before = match std::fs::read(&copy) {
        Ok(old) => Some(old),
        Err(e) if e.kind() == ErrorKind::NotFound => None,
        Err(_) => return false,
    };
    // Disco cheio ou protegido falha aqui, sem mudar nenhum dos dois
    let (Ok(new_copy), Ok(new_main)) = (prepare(&copy, &bytes), prepare(path, &bytes)) else { return false };
    if std::fs::rename(new_copy, &copy).is_err() {
        return false;
    }
    if std::fs::rename(new_main, path).is_ok() {
        return true;
    }
    // Quem chamou vai desfazer a operação: a cópia volta ao último estado confirmado
    let _ = match before {
        Some(old) => prepare(&copy, &old).and_then(|tmp| std::fs::rename(tmp, &copy)),
        None => std::fs::remove_file(&copy),
    };
    false
}

/// `Ok(None)` quando o arquivo não existe.
fn read(path: &Path) -> Result<Option<Book>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text).map(Some).map_err(|e| e.to_string()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

/// O estado, do arquivo ou da cópia. `Err` quando há arquivo e nenhum dos dois serve.
pub fn load(path: &Path) -> Result<Book, String> {
    let main = read(path);
    if let Ok(Some(book)) = main {
        return Ok(book);
    }
    match (main, read(&path.with_extension("copia.json"))) {
        (_, Ok(Some(book))) => Ok(book),
        (Ok(_), Ok(None)) => Ok(Book::default()),
        (Err(e), _) | (_, Err(e)) => Err(e),
    }
}

/// Troca o arquivo de uma vez só: quem lê nunca pega metade.
pub fn write_text(path: &Path, text: &str) -> bool {
    prepare(path, text.as_bytes()).and_then(|tmp| std::fs::rename(tmp, path)).is_ok()
}
