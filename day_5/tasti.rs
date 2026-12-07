use std::error::Error;

pub enum Tasto<'a> {
    Accoda(&'a str),
    Moltiplica(u128),
    Dividi(u128),
    Sostituisci(&'a str, &'a str),
    Ottale,
    Cancella,
}

impl<'a> Tasto<'a> {
    fn leggi(tasto: &'a str) -> Result<Self, Box<dyn Error>> {
        let contenuto = tasto
            .strip_prefix('[')
            .and_then(|testo| testo.strip_suffix(']'))
            .ok_or_else(|| format!("Tasto non valido: {tasto}"))?;

        match contenuto {
            "oct" => return Ok(Self::Ottale),
            "bksp" => return Ok(Self::Cancella),
            _ => {}
        }

        if let Some(fattore) = contenuto.strip_prefix('*') {
            return Ok(Self::Moltiplica(fattore.parse()?));
        }
        if let Some(divisore) = contenuto.strip_prefix('/') {
            let divisore = divisore.parse()?;
            if divisore == 0 {
                return Err("Il divisore deve essere maggiore di zero".into());
            }
            return Ok(Self::Dividi(divisore));
        }

        let sono_cifre =
            |testo: &str| !testo.is_empty() && testo.bytes().all(|cifra| cifra.is_ascii_digit());
        match contenuto.split_once("->") {
            Some((da, a)) if sono_cifre(da) && sono_cifre(a) => Ok(Self::Sostituisci(da, a)),
            None if sono_cifre(contenuto) => Ok(Self::Accoda(contenuto)),
            _ => Err(format!("Tasto non valido: {tasto}").into()),
        }
    }

    pub fn premi(&self, valore: u128) -> Option<u128> {
        match self {
            Self::Accoda(cifre) => format!("{valore}{cifre}").parse().ok(),
            Self::Moltiplica(fattore) => valore.checked_mul(*fattore),
            Self::Dividi(divisore) => Some(valore / divisore),
            Self::Sostituisci(da, a) => valore.to_string().replace(da, a).parse().ok(),
            Self::Ottale => format!("{valore:o}").parse().ok(),
            Self::Cancella => Some(valore / 10),
        }
    }
}

pub fn leggi_tasti(input: &str) -> Result<Vec<Tasto<'_>>, Box<dyn Error>> {
    input.split_whitespace().map(Tasto::leggi).collect()
}
