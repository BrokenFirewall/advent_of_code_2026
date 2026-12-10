pub type PuntoIntero = (i128, i128);

pub enum Istruzione<'a> {
    Assoluta(PuntoIntero),
    Relativa(PuntoIntero, &'a str),
    Intermedia(&'a str, &'a str),
}

fn leggi_punto(testo: &str) -> Option<PuntoIntero> {
    let (x, y) = testo.split_once(',')?;
    Some((x.parse().ok()?, y.parse().ok()?))
}

fn leggi_istruzione(riga: &str) -> Option<(&str, Istruzione<'_>)> {
    let (nome, descrizione) = riga.split_once(" is ")?;
    let istruzione = if let Some(punto) = descrizione.strip_prefix("at ") {
        Istruzione::Assoluta(leggi_punto(punto)?)
    } else if let Some(riferimenti) = descrizione.strip_prefix("between ") {
        let (primo, secondo) = riferimenti.split_once(" and ")?;
        Istruzione::Intermedia(primo, secondo)
    } else {
        let (spostamento, origine) = descrizione.split_once(" from ")?;
        Istruzione::Relativa(leggi_punto(spostamento)?, origine)
    };
    Some((nome, istruzione))
}

pub fn leggi_istruzioni(
    input: &str,
) -> impl Iterator<Item = Result<(&str, Istruzione<'_>), String>> {
    input.lines().enumerate().filter_map(|(indice, riga)| {
        let riga = riga.trim();
        if riga.is_empty() {
            return None;
        }
        Some(
            leggi_istruzione(riga)
                .ok_or_else(|| format!("Istruzione non valida alla riga {}", indice + 1)),
        )
    })
}
