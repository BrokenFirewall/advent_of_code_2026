mod istruzioni;

use istruzioni::{leggi_istruzioni, Istruzione, PuntoIntero};
use std::collections::{BTreeMap, HashMap};
use std::error::Error;
use std::fs;

const BERSAGLIO: &str = "X";

struct Equazione<'a> {
    coefficienti: BTreeMap<&'a str, i128>,
    termine_noto: PuntoIntero,
}

impl<'a> Equazione<'a> {
    fn da_istruzione(nome: &'a str, istruzione: Istruzione<'a>) -> Self {
        let (termini, termine_noto) = match istruzione {
            Istruzione::Assoluta(punto) => (vec![(nome, 1)], punto),
            Istruzione::Relativa(spostamento, origine) => {
                (vec![(nome, 1), (origine, -1)], spostamento)
            }
            Istruzione::Intermedia(primo, secondo) => {
                (vec![(nome, 2), (primo, -1), (secondo, -1)], (0, 0))
            }
        };
        let mut coefficienti = BTreeMap::new();
        for (posizione, coefficiente) in termini {
            *coefficienti.entry(posizione).or_insert(0) += coefficiente;
        }
        coefficienti.retain(|_, coefficiente| *coefficiente != 0);
        Self {
            coefficienti,
            termine_noto,
        }
    }

    fn pivot(&self) -> Option<&'a str> {
        // Eliminiamo prima le altre variabili per isolare X se è determinabile.
        self.coefficienti
            .keys()
            .copied()
            .find(|&nome| nome != BERSAGLIO)
            .or_else(|| self.coefficienti.first_key_value().map(|(&nome, _)| nome))
    }

    fn elimina(&mut self, nome: &str, altra: &Self) -> Option<()> {
        let coefficiente = self.coefficienti[nome];
        let pivot = altra.coefficienti[nome];
        let divisore =
            i128::try_from(mcd(coefficiente.unsigned_abs(), pivot.unsigned_abs())).ok()?;
        let fattore = pivot / divisore;
        let fattore_altra = coefficiente / divisore;
        for valore in self.coefficienti.values_mut() {
            *valore = valore.checked_mul(fattore)?;
        }
        for (&posizione, &valore) in &altra.coefficienti {
            let coefficiente = self.coefficienti.entry(posizione).or_insert(0);
            *coefficiente = coefficiente.checked_sub(valore.checked_mul(fattore_altra)?)?;
        }
        self.coefficienti.retain(|_, valore| *valore != 0);

        let (x, y) = self.termine_noto;
        let (altra_x, altra_y) = altra.termine_noto;
        let combina = |valore: i128, valore_altra: i128| {
            valore
                .checked_mul(fattore)?
                .checked_sub(valore_altra.checked_mul(fattore_altra)?)
        };
        self.termine_noto = (combina(x, altra_x)?, combina(y, altra_y)?);
        self.riduci()
    }

    fn riduci(&mut self) -> Option<()> {
        let (x, y) = self.termine_noto;
        let divisore = self.coefficienti.values().fold(
            mcd(x.unsigned_abs(), y.unsigned_abs()),
            |divisore, coefficiente| mcd(divisore, coefficiente.unsigned_abs()),
        );
        if divisore > 1 {
            let divisore = i128::try_from(divisore).ok()?;
            for coefficiente in self.coefficienti.values_mut() {
                *coefficiente /= divisore;
            }
            self.termine_noto = (x / divisore, y / divisore);
        }
        Some(())
    }
}

fn mcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn formatta_coordinata(numeratore: i128, denominatore: i128) -> String {
    let divisore = mcd(numeratore.unsigned_abs(), denominatore.unsigned_abs());
    let valore = numeratore.unsigned_abs() / divisore;
    let denominatore_assoluto = denominatore.unsigned_abs() / divisore;
    let segno = if valore != 0 && (numeratore.is_negative() != denominatore.is_negative()) {
        "-"
    } else {
        ""
    };
    if denominatore_assoluto == 1 {
        format!("{segno}{valore}")
    } else {
        format!("{segno}{valore}/{denominatore_assoluto}")
    }
}

fn trova_x(input: &str) -> Result<(String, String), String> {
    let mut pivot = HashMap::new();
    for istruzione in leggi_istruzioni(input) {
        let (nome, istruzione) = istruzione?;
        let mut equazione = Equazione::da_istruzione(nome, istruzione);
        loop {
            let Some(nome) = equazione.pivot() else {
                if equazione.termine_noto != (0, 0) {
                    return Err("Istruzioni incompatibili".into());
                }
                break;
            };
            if let Some(altra) = pivot.get(nome) {
                equazione.elimina(nome, altra).ok_or_else(|| {
                    format!("Coefficienti fuori intervallo durante l'eliminazione di {nome}")
                })?;
            } else {
                pivot.insert(nome, equazione);
                break;
            }
        }
    }

    let equazione = pivot
        .get(BERSAGLIO)
        .ok_or("Coordinate di X non determinabili")?;
    let (x, y) = equazione.termine_noto;
    let denominatore = equazione.coefficienti[BERSAGLIO];
    Ok((
        formatta_coordinata(x, denominatore),
        formatta_coordinata(y, denominatore),
    ))
}

fn main() -> Result<(), Box<dyn Error>> {
    let percorso = concat!(env!("CARGO_MANIFEST_DIR"), "/day_7/puzzle_1.txt");
    let input = fs::read_to_string(percorso)?;
    let (x, y) = trova_x(&input)?;
    println!("{x},{y}");
    Ok(())
}
