mod istruzioni;

use istruzioni::{leggi_istruzioni, Istruzione};
use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::{fmt, fs};

#[derive(Clone, Copy)]
struct Coordinata {
    valore: i128,
    decimali: u32,
}

impl From<i128> for Coordinata {
    fn from(valore: i128) -> Self {
        Self {
            valore,
            decimali: 0,
        }
    }
}

impl Coordinata {
    fn somma(self, altra: Self) -> Option<Self> {
        let decimali = self.decimali.max(altra.decimali);
        let scala = |coordinata: Self| {
            coordinata
                .valore
                .checked_mul(10_i128.checked_pow(decimali - coordinata.decimali)?)
        };
        Some(Self {
            valore: scala(self)?.checked_add(scala(altra)?)?,
            decimali,
        })
    }

    fn meta(mut self) -> Option<Self> {
        // Dividere per due un valore dispari richiede una cifra decimale in più.
        if self.valore % 2 == 0 {
            self.valore /= 2;
        } else {
            self.valore = self.valore.checked_mul(5)?;
            self.decimali += 1;
        }
        while self.decimali > 0 && self.valore % 10 == 0 {
            self.valore /= 10;
            self.decimali -= 1;
        }
        Some(self)
    }
}

impl fmt::Display for Coordinata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.decimali == 0 {
            return write!(f, "{}", self.valore);
        }
        let decimali = self.decimali as usize;
        let cifre = format!(
            "{:0width$}",
            self.valore.unsigned_abs(),
            width = decimali + 1
        );
        let (intera, frazionaria) = cifre.split_at(cifre.len() - decimali);
        let segno = if self.valore < 0 { "-" } else { "" };
        write!(f, "{segno}{intera}.{frazionaria}")
    }
}

type Punto = (Coordinata, Coordinata);

fn risolvi<'a>(
    nome: &'a str,
    istruzioni: &HashMap<&'a str, Option<Istruzione<'a>>>,
    posizioni: &mut HashMap<&'a str, Punto>,
    in_calcolo: &mut HashSet<&'a str>,
) -> Result<Punto, String> {
    if let Some(&punto) = posizioni.get(nome) {
        return Ok(punto);
    }
    if !in_calcolo.insert(nome) {
        return Err(format!("Dipendenza ciclica per {nome}"));
    }
    let istruzione = match istruzioni.get(nome) {
        Some(Some(istruzione)) => istruzione,
        Some(None) => return Err(format!("Istruzione duplicata per {nome}")),
        None => return Err(format!("Istruzione mancante per {nome}")),
    };
    let punto = match *istruzione {
        Istruzione::Assoluta((x, y)) => Some((x.into(), y.into())),
        Istruzione::Relativa((dx, dy), origine) => {
            let (x, y) = risolvi(origine, istruzioni, posizioni, in_calcolo)?;
            x.somma(dx.into()).zip(y.somma(dy.into()))
        }
        Istruzione::Intermedia(primo, secondo) => {
            let (x1, y1) = risolvi(primo, istruzioni, posizioni, in_calcolo)?;
            let (x2, y2) = risolvi(secondo, istruzioni, posizioni, in_calcolo)?;
            x1.somma(x2)
                .and_then(Coordinata::meta)
                .zip(y1.somma(y2).and_then(Coordinata::meta))
        }
    }
    .ok_or_else(|| format!("Coordinate fuori intervallo per {nome}"))?;
    in_calcolo.remove(nome);
    posizioni.insert(nome, punto);
    Ok(punto)
}

fn trova_shovel(input: &str) -> Result<Punto, String> {
    let mut istruzioni = HashMap::new();
    for istruzione in leggi_istruzioni(input) {
        let (nome, istruzione) = istruzione?;
        istruzioni
            .entry(nome)
            .and_modify(|definizione| *definizione = None)
            .or_insert(Some(istruzione));
    }

    risolvi(
        "SHOVEL",
        &istruzioni,
        &mut HashMap::new(),
        &mut HashSet::new(),
    )
}

fn main() -> Result<(), Box<dyn Error>> {
    let percorso = concat!(env!("CARGO_MANIFEST_DIR"), "/day_7/puzzle_1.txt");
    let input = fs::read_to_string(percorso)?;
    let (x, y) = trova_shovel(&input)?;
    println!("{x},{y}");
    Ok(())
}
